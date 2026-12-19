(* This file is part of libre-paie's Catala → Rust backend.
   Copyright (C) 2026 Nudibranches Technologies.

   Licensed under the Apache License, Version 2.0 (the "License"); you may not
   use this file except in compliance with the License. You may obtain a copy of
   the License at

   http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS, WITHOUT
   WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied. See the
   License for the specific language governing permissions and limitations under
   the License. *)

(** Traduction de l'IR [scalc] de Catala en Rust sûr.

    Choix de traduction :
    - chaque fonction et chaque champ d'application devient une fonction Rust
      qui renvoie [Result<T>] ; les erreurs Catala remontent par [?] ;
    - les valeurs de première classe de type fonction sont des
      [Rc<dyn Fn(..) -> Result<R>>] ;
    - les variables sont clonées à chaque lecture : pas de durée de vie ;
    - les structures et énumérations sont des [struct] et [enum] Rust qui
      implémentent [CatalaValue] ;
    - les définitions globales sont des fonctions sans argument, recalculées
      à chaque lecture (elles sont pures). *)

open Catala_utils
open Shared_ast
open Scalc.Ast
module Runtime = Catala_runtime

let unsupported pos fmt =
  Message.error ~pos ("Backend Rust : construction non prise en charge : " ^^ fmt)

let rust_keywords =
  [
    "as"; "break"; "const"; "continue"; "crate"; "else"; "enum"; "extern";
    "false"; "fn"; "for"; "if"; "impl"; "in"; "let"; "loop"; "match"; "mod";
    "move"; "mut"; "pub"; "ref"; "return"; "self"; "Self"; "static"; "struct";
    "super"; "trait"; "true"; "type"; "unsafe"; "use"; "where"; "while";
    "async"; "await"; "dyn"; "abstract"; "become"; "box"; "do"; "final";
    "macro"; "override"; "priv"; "typeof"; "unsized"; "virtual"; "yield";
    "try"; "gen"; "union";
    (* Noms utilisés par le code engendré *)
    "rt"; "std"; "core"; "alloc"; "catala_runtime"; "catala_stdlib"; "Rc";
    "Result"; "Ok"; "Err"; "Option"; "Some"; "None"; "Box"; "Vec"; "String";
    "Integer"; "Decimal"; "Money"; "Date"; "Duration"; "Array";
    "SourcePosition"; "CatalaValue"; "Value"; "Fn"; "Clone"; "main";
    "run_tests"; "embed"; "clone"; "drop"; "Copy"; "Send"; "Sync"; "Sized";
    "Default"; "Debug"; "Eq"; "PartialEq"; "Ord"; "PartialOrd"; "Hash";
    "Iterator"; "From"; "Into"; "ToString"; "bool"; "str"; "char"; "u8";
    "u16"; "u32"; "u64"; "u128"; "usize"; "i8"; "i16"; "i32"; "i64"; "i128";
    "isize"; "f32"; "f64";
  ]

(* Opérateurs qui reçoivent la position de l'expression : toutes les
   comparaisons, comme le backend C, et tout ce qui peut échouer. *)
let op_needs_pos (type a) (op : a Op.t) _ty =
  match op with
  | Div_int_int | Div_rat_rat | Div_mon_mon | Div_mon_int | Div_mon_rat
  | Div_dur_dur | Add_dat_dur _ | Sub_dat_dur _ | Map2 | Eq | Lt | Lte | Gt
  | Gte | Sort _ | ValueFromJson _
  (* Opérations sur des entiers machine bornés : un débordement est une
     erreur Catala, qui doit porter sa position. *)
  | Minus_dur | Add_dur_dur | Sub_dur_dur | Mult_dur_int | Sub_dat_dat ->
    true
  | _ -> false

let renaming =
  let snake s = String.to_snake_case (String.to_id s) in
  let camel s =
    let s = String.to_camel_case (String.to_id s) in
    if s = "" then "X" else String.capitalize_ascii s
  in
  Renaming.program () ~reserved:rust_keywords ~skip_constant_binders:false
    ~constant_binder_name:None ~namespaced_fields:true ~namespaced_constrs:true
    ~prefix_module:false ~modnames_conflict:false ~f_var:snake
    ~f_struct:camel ~f_field:snake ~f_enum:camel ~f_constr:camel
    ~f_abstract_type:camel

(* Nom canonique du module Rust d'un module Catala : en minuscules. *)
let module_file_name (m : ModuleName.t) =
  String.lowercase_ascii (String.to_id (ModuleName.to_string m))

let rust_string (s : string) : string =
  let b = Buffer.create (String.length s + 2) in
  Buffer.add_char b '"';
  String.iter
    (fun c ->
      match c with
      | '"' -> Buffer.add_string b "\\\""
      | '\\' -> Buffer.add_string b "\\\\"
      | '\n' -> Buffer.add_string b "\\n"
      | '\r' -> Buffer.add_string b "\\r"
      | '\t' -> Buffer.add_string b "\\t"
      | c when Char.code c < 0x20 ->
        Buffer.add_string b (Printf.sprintf "\\u{%x}" (Char.code c))
      | c -> Buffer.add_char b c)
    s;
  Buffer.add_char b '"';
  Buffer.contents b

(** {1 Contexte de génération} *)

type env = {
  ctx : ctx;
  globals : VarName.Set.t;  (** définitions globales : [nom()?] *)
  pos_arrays : int VarName.Map.t;
      (** tableaux de positions levés par [Lift_positions] : constantes *)
  funcs : func FuncName.Map.t;
  unit_vars : VarName.Set.t ref;
      (** variables de type unité, jamais déclarées en Rust *)
}

(** {1 Types} *)

let tvar_name (v : naked_typ Bindlib.var) =
  let n = String.to_id (Bindlib.name_of v) in
  Printf.sprintf "T%s" (String.capitalize_ascii n)

let current_generics : string list ref = ref []

let format_qualified
    (type id)
    (module Id : Uid.Qualified with type t = id)
    ctx
    ppf
    (s : id) =
  let rec shorten_rpath = function
    | m :: _ when ModuleName.Map.mem m ctx.modules -> [m]
    | m :: r -> m :: shorten_rpath r
    | [] -> []
  in
  let path = List.rev (shorten_rpath (List.rev (Id.path s))) in
  List.iter
    (fun m ->
      VarName.format ppf (ModuleName.Map.find m ctx.modules);
      Format.pp_print_string ppf "::")
    path;
  Format.pp_print_string ppf (Id.base s)

(** [~local:true] : annotation de variable locale, où [_] est permis pour les
    variables de type. *)
let rec format_typ ~local ctx ppf (typ : typ) : unit =
  let ft = format_typ ~local ctx in
  match Mark.remove typ with
  | TLit TUnit -> Format.pp_print_string ppf "()"
  | TLit TMoney -> Format.pp_print_string ppf "Money"
  | TLit TInt -> Format.pp_print_string ppf "Integer"
  | TLit TRat -> Format.pp_print_string ppf "Decimal"
  | TLit TDate -> Format.pp_print_string ppf "Date"
  | TLit TDuration -> Format.pp_print_string ppf "Duration"
  | TLit TBool -> Format.pp_print_string ppf "bool"
  | TLit TPos -> Format.pp_print_string ppf "SourcePosition"
  | TTuple ts ->
    Format.fprintf ppf "(%a,)"
      (Format.pp_print_list
         ~pp_sep:(fun ppf () -> Format.pp_print_string ppf ", ")
         ft)
      ts
  | TStruct s -> format_qualified (module StructName) ctx ppf s
  | TOption t -> Format.fprintf ppf "Option<%a>" ft t
  | TDefault t -> ft ppf t
  | TEnum e when EnumName.equal e ConstantNames.option_enum -> (
    match
      EnumConstructor.Map.find_opt ConstantNames.some_constr
        (EnumName.Map.find e ctx.decl_ctx.ctx_enums)
    with
    | Some t -> Format.fprintf ppf "Option<%a>" ft t
    | None -> Format.pp_print_string ppf "Option<_>")
  | TEnum e -> format_qualified (module EnumName) ctx ppf e
  | TAbstract t ->
    unsupported (Mark.get typ) "type abstrait %a" AbstractType.format t
  | TArrow (args, ret) ->
    Format.fprintf ppf "Rc<dyn Fn(%a) -> Result<%a>>"
      (Format.pp_print_list
         ~pp_sep:(fun ppf () -> Format.pp_print_string ppf ", ")
         ft)
      args ft ret
  | TArray t -> Format.fprintf ppf "Array<%a>" ft t
  | TVar v ->
    if local && not (List.mem (tvar_name v) !current_generics) then
      (* Variable de type libre hors d'une fonction générique : aucune
         contrainte ne la fixe, la valeur n'est jamais inspectée. *)
      Format.pp_print_string ppf "()"
    else Format.pp_print_string ppf (tvar_name v)
  | TForAll tb ->
    let _, t = Bindlib.unmbind tb in
    ft ppf t
  | TClosureEnv -> unsupported (Mark.get typ) "environnement de clôture"
  | TError -> assert false

let rec typ_has_var (typ : typ) =
  match Mark.remove typ with
  | TVar v -> not (List.mem (tvar_name v) !current_generics)
  | TLit _ | TStruct _ | TEnum _ | TAbstract _ | TClosureEnv | TError -> false
  | TTuple ts -> List.exists typ_has_var ts
  | TOption t | TDefault t | TArray t -> typ_has_var t
  | TArrow (args, r) -> List.exists typ_has_var (r :: args)
  | TForAll tb ->
    let _, t = Bindlib.unmbind tb in
    typ_has_var t

let rec typ_vars acc (typ : typ) =
  match Mark.remove typ with
  | TVar v -> if List.mem (tvar_name v) acc then acc else acc @ [tvar_name v]
  | TLit _ | TStruct _ | TEnum _ | TAbstract _ | TClosureEnv | TError -> acc
  | TTuple ts -> List.fold_left typ_vars acc ts
  | TOption t | TDefault t | TArray t -> typ_vars acc t
  | TArrow (args, r) -> List.fold_left typ_vars acc (args @ [r])
  | TForAll tb ->
    let _, t = Bindlib.unmbind tb in
    typ_vars acc t

let is_unit_typ (typ : typ) =
  match Mark.remove typ with TLit TUnit -> true | _ -> false

(** {1 Expressions} *)

let format_pos ppf (pos : Pos.t) =
  let file =
    let f = Pos.get_file pos in
    if Filename.is_relative f then f else Filename.basename f
  in
  Format.fprintf ppf "SourcePosition::new(%s, %d, %d, %d, %d, &[%a])"
    (rust_string file) (Pos.get_start_line pos) (Pos.get_start_column pos)
    (Pos.get_end_line pos) (Pos.get_end_column pos)
    (Format.pp_print_list
       ~pp_sep:(fun ppf () -> Format.pp_print_string ppf ", ")
       (fun ppf s -> Format.pp_print_string ppf (rust_string s)))
    (Pos.get_law_info pos)

let pos_const_name v i =
  Printf.sprintf "%s_POS_%d"
    (String.uppercase_ascii (VarName.to_string v))
    i

let format_lit ppf (l : lit Mark.pos) =
  match Mark.remove l with
  | LBool true -> Format.pp_print_string ppf "true"
  | LBool false -> Format.pp_print_string ppf "false"
  | LUnit -> Format.pp_print_string ppf "()"
  | LInt i ->
    if Z.fits_int64 i then
      Format.fprintf ppf "rt::integer_of_i64(%si64)" (Z.to_string i)
    else Format.fprintf ppf "rt::integer_of_str(%S)?" (Z.to_string i)
  | LRat q ->
    Format.fprintf ppf "rt::decimal_of_str(%S, %S)?"
      (Z.to_string (Q.num q))
      (Z.to_string (Q.den q))
  | LMoney m ->
    let c = Runtime.money_to_cents m in
    if Z.fits_int64 c then
      Format.fprintf ppf "rt::money_of_cents_i64(%si64)" (Z.to_string c)
    else Format.fprintf ppf "rt::money_of_cents_str(%S)?" (Z.to_string c)
  | LDate d ->
    let y, m, dd = Runtime.date_to_years_months_days d in
    Format.fprintf ppf "Date::literal(%d, %d, %d, %a)?" y m dd format_pos
      (Mark.get l)
  | LDuration d ->
    let y, m, dd = Runtime.duration_to_years_months_days d in
    Format.fprintf ppf "Duration::new(%d, %d, %d)" y m dd

let is_wildcard v =
  let s = VarName.to_string v in
  s = "_" || s = ""

(* Une « place » : variable locale ou accès à un champ d'une place ; on peut
   l'emprunter et ne cloner que le résultat. *)
let rec is_place env (e : expr) =
  match Mark.remove e with
  | EVar v ->
    (not (VarName.Set.mem v env.globals))
    && not (VarName.Set.mem v !(env.unit_vars))
  | EStructFieldAccess { e1; _ } | ETupleAccess { e1; _ } -> is_place env e1
  | _ -> false

let rec format_place env ppf (e : expr) =
  match Mark.remove e with
  | EVar v -> VarName.format ppf v
  | EStructFieldAccess { e1; field; _ } ->
    Format.fprintf ppf "%a.%a" (format_place env) e1 StructField.format field
  | ETupleAccess { e1; index; _ } ->
    Format.fprintf ppf "%a.%d" (format_place env) e1 index
  | _ -> assert false

let comma_list f ppf l =
  Format.pp_print_list
    ~pp_sep:(fun ppf () -> Format.pp_print_string ppf ", ")
    f ppf l

let rec format_expr env ppf (e : expr) : unit =
  let fe = format_expr env in
  match Mark.remove e with
  | EVar v when VarName.Set.mem v !(env.unit_vars) ->
    Format.pp_print_string ppf "()"
  | EVar v when VarName.Set.mem v env.globals ->
    Format.fprintf ppf "%a()?" VarName.format v
  | (EVar _ | EStructFieldAccess _ | ETupleAccess _) when is_place env e ->
    Format.fprintf ppf "%a.clone()" (format_place env) e
  | EVar _ -> assert false
  | EFunc f -> (
    match FuncName.Map.find_opt f env.funcs with
    | Some func when not (List.exists (fun (_, t) -> typ_has_var t) func.func_params
                          || typ_has_var func.func_return_typ) ->
      Format.fprintf ppf "{ let f: Rc<dyn Fn(%a) -> Result<%a>> = Rc::new(%a); f }"
        (comma_list (fun ppf (_, t) -> format_typ ~local:true env.ctx ppf t))
        func.func_params
        (format_typ ~local:true env.ctx)
        func.func_return_typ FuncName.format f
    | _ ->
      Format.fprintf ppf "{ let f: Rc<dyn Fn(_) -> Result<_>> = Rc::new(%a); f }"
        FuncName.format f)
  | EStruct { fields; name } ->
    Format.fprintf ppf "%a { %a }"
      (format_qualified (module StructName) env.ctx)
      name
      (comma_list (fun ppf (f, e) ->
           Format.fprintf ppf "%a: %a" StructField.format f fe e))
      (StructField.Map.bindings fields)
  | EStructFieldAccess { e1; field; _ } ->
    Format.fprintf ppf "(%a).%a" fe e1 StructField.format field
  | ETuple es -> Format.fprintf ppf "(%a,)" (comma_list fe) es
  | ETupleAccess { e1; index; _ } -> Format.fprintf ppf "(%a).%d" fe e1 index
  | EInj { cons; name; _ }
    when EnumName.equal name ConstantNames.option_enum
         && EnumConstructor.equal cons ConstantNames.none_constr ->
    Format.pp_print_string ppf "None"
  | EInj { e1; cons; name; _ } when EnumName.equal name ConstantNames.option_enum ->
    ignore cons;
    Format.fprintf ppf "Some(%a)" fe e1
  | EInj { e1; cons; name; _ } ->
    Format.fprintf ppf "%a::%a(%a)"
      (format_qualified (module EnumName) env.ctx)
      name EnumConstructor.format cons fe e1
  | EArray { elts; ty } ->
      Format.fprintf ppf "rt::array::<%a>(vec![%a])"
        (format_typ ~local:true env.ctx)
        ty (comma_list fe) elts
  | ELit l -> format_lit ppf (Mark.copy e l)
  | EPosLit -> format_pos ppf (Mark.get e)
  | EApp { f; args; _ } -> (
    match Mark.remove f with
    | EFunc fn ->
      Format.fprintf ppf "%a(%a)?" FuncName.format fn (comma_list fe) args
    | EExternal { modname; name } ->
      Format.fprintf ppf "%a::%s(%a)?" VarName.format (Mark.remove modname)
        (Mark.remove name) (comma_list fe) args
    | _ when is_place env f ->
      Format.fprintf ppf "(%a)(%a)?" (format_place env) f (comma_list fe) args
    | _ -> Format.fprintf ppf "(%a)(%a)?" fe f (comma_list fe) args)
  | EExternal { modname; name } ->
    (* Valeur d'un autre module : chaque définition globale y a un
       accesseur [<nom>__valeur], fonction ou non. *)
    Format.fprintf ppf "%a::%s__valeur()?" VarName.format (Mark.remove modname)
      (Mark.remove name)
  | EAppOp { op; args; tys } -> format_op env ppf (Mark.get e) op args tys

(* Argument fonctionnel d'un opérateur d'ordre supérieur : le runtime attend
   un [impl Fn]. *)
and format_fun_arg env ppf (e : expr) =
  match Mark.remove e with
  | EFunc f -> FuncName.format ppf f
  | EExternal { modname; name } ->
    Format.fprintf ppf "%a::%s" VarName.format (Mark.remove modname)
      (Mark.remove name)
  | _ when is_place env e -> Format.fprintf ppf "&*%a" (format_place env) e
  | _ -> Format.fprintf ppf "&*(%a)" (format_expr env) e

and format_op env ppf pos (op : operator Mark.pos) args _tys =
  let fe = format_expr env in
  let ff = format_fun_arg env in
  let call name args =
    Format.fprintf ppf "rt::%s(%a)?" name (comma_list (fun ppf f -> f ppf)) args
  in
  let ex e ppf = fe ppf e in
  let fn e ppf = ff ppf e in
  match Mark.remove op, args with
  | And, [a; b] -> Format.fprintf ppf "(%a && %a)" fe a fe b
  | Or, [a; b] -> Format.fprintf ppf "(%a || %a)" fe a fe b
  | Not, [a] -> Format.fprintf ppf "(!%a)" fe a
  | Tag _, [a] -> fe ppf a
  | ArrayAccess n, [(EVar v, _)] when VarName.Map.mem v env.pos_arrays ->
    Format.pp_print_string ppf (pos_const_name v n)
  | ArrayAccess n, [a] -> Format.fprintf ppf "rt::o_array_nth(%a, %d)?" fe a n
  | ConstructorCheck (en, c), [a] ->
    if EnumName.equal en ConstantNames.option_enum then
      if EnumConstructor.equal c ConstantNames.none_constr then
        Format.fprintf ppf "(%a).is_none()" fe a
      else Format.fprintf ppf "(%a).is_some()" fe a
    else
      Format.fprintf ppf "matches!(%a, %a::%a(_))" fe a
        (format_qualified (module EnumName) env.ctx)
        en EnumConstructor.format c
  | DebugPrint s, [a] ->
    Format.fprintf ppf "rt::debug_print(__puits, %s, &%a)" (rust_string s) fe a
  | (Add_dat_dur r | Sub_dat_dur r), [p; d; dur] ->
    let rnd =
      match r with
      | RoundUp -> "rt::DateRounding::RoundUp"
      | RoundDown -> "rt::DateRounding::RoundDown"
      | AbortOnRound -> "rt::DateRounding::AbortOnRound"
    in
    let name =
      match Mark.remove op with Add_dat_dur _ -> "o_add_dat_dur" | _ -> "o_sub_dat_dur"
    in
    call name [(fun ppf -> Format.pp_print_string ppf rnd); ex p; ex d; ex dur]
  | HandleExceptions, [arr] -> call "handle_exceptions" [ex arr]
  | (Map | Filter | Find | Reduce), [f; l] ->
    call (Operator.name (Mark.remove op)) [fn f; ex l]
  | Fold, [f; init; l] -> call "o_fold" [fn f; ex init; ex l]
  | Map2, [p; f; l1; l2] -> call "o_map2" [ex p; fn f; ex l1; ex l2]
  | Sort _, [p; f; l] -> call (Operator.name (Mark.remove op)) [ex p; fn f; ex l]
  | (Eq | Lt | Lte | Gt | Gte), [a; b] ->
    call (Operator.name (Mark.remove op))
      [(fun ppf -> Format.pp_print_string ppf "SourcePosition::UNKNOWN"); ex a; ex b]
  | ValueFromJson _, _ -> unsupported pos "lecture de JSON"
  | (ToClosureEnv | FromClosureEnv), _ -> unsupported pos "conversion de clôture"
  | ( ( Length | Minus_int | Minus_rat | Minus_mon | Minus_dur | ToInt_rat
      | ToInt_mon | ToRat_int | ToRat_mon | ToMoney_rat | ToMoney_int
      | Round_mon | Round_rat | Xor | Eq | Lt | Lte | Gt | Gte | Concat
      | Add_int_int | Add_rat_rat | Add_mon_mon | Add_dur_dur | Sub_int_int
      | Sub_rat_rat | Sub_mon_mon | Sub_dat_dat | Sub_dur_dur | Mult_int_int
      | Mult_rat_rat | Mult_mon_int | Mult_mon_rat | Mult_dur_int | Div_int_int
      | Div_rat_rat | Div_mon_mon | Div_mon_int | Div_mon_rat | Div_dur_dur ),
      args ) ->
    call (Operator.name (Mark.remove op)) (List.map ex args)
  | _ ->
    unsupported pos "opérateur %s/%d"
      (Operator.name (Mark.remove op))
      (List.length args)

(** {1 Instructions} *)

(* Variables libres d'un bloc : capturées par clonage dans les clôtures. *)
let rec free_vars_expr acc (e : expr) =
  match Mark.remove e with
  | EVar v -> VarName.Set.add v acc
  | EFunc _ | ELit _ | EPosLit | EExternal _ -> acc
  | EStruct { fields; _ } ->
    StructField.Map.fold (fun _ e acc -> free_vars_expr acc e) fields acc
  | EStructFieldAccess { e1; _ } | ETupleAccess { e1; _ } | EInj { e1; _ } ->
    free_vars_expr acc e1
  | ETuple es | EArray { elts = es; _ } -> List.fold_left free_vars_expr acc es
  | EApp { f; args; _ } -> List.fold_left free_vars_expr acc (f :: args)
  | EAppOp { args; _ } -> List.fold_left free_vars_expr acc args

let rec free_vars_block (used, bound) (b : block) =
  List.fold_left
    (fun (used, bound) (s, _) ->
      match s with
      | SInnerFuncDef { name; func } ->
        let used, bound = free_vars_block (used, bound) func.func_body in
        let bound =
          List.fold_left
            (fun b (v, _) -> VarName.Set.add (Mark.remove v) b)
            bound func.func_params
        in
        used, VarName.Set.add (Mark.remove name) bound
      | SLocalDecl { name; _ } -> used, VarName.Set.add (Mark.remove name) bound
      | SLocalInit { name; expr; _ } ->
        free_vars_expr used expr, VarName.Set.add (Mark.remove name) bound
      | SLocalDef { name; expr; _ } ->
        free_vars_expr (VarName.Set.add (Mark.remove name) used) expr, bound
      | SFatalError { pos_expr; _ } -> free_vars_expr used pos_expr, bound
      | SIfThenElse { if_expr; then_block; else_block } ->
        let acc = free_vars_expr used if_expr, bound in
        free_vars_block (free_vars_block acc then_block) else_block
      | SSwitch { switch_var; switch_cases; _ } ->
        List.fold_left
          (fun (u, b) c ->
            free_vars_block (u, VarName.Set.add c.payload_var_name b) c.case_block)
          (VarName.Set.add switch_var used, bound)
          switch_cases
      | SReturn e -> free_vars_expr used e, bound
      | SSpecialOp _ | SBeginTrace _ | SEndTrace _ -> used, bound)
    (used, bound) b

let is_unit_return (b : block) =
  match b with
  | [(SReturn (ELit LUnit, _), _)] | [(SLocalDef { expr = ELit LUnit, _; _ }, _)]
    ->
    true
  | [] -> true
  | _ -> false

let format_error_kind ppf (err : Runtime.error) =
  match err with
  | AssertionFailed -> Format.pp_print_string ppf "AssertionFailed"
  | NoValue -> Format.pp_print_string ppf "NoValue"
  | Conflict -> Format.pp_print_string ppf "Conflict"
  | DivisionByZero -> Format.pp_print_string ppf "DivisionByZero"
  | ListEmpty -> Format.pp_print_string ppf "ListEmpty"
  | NotSameLength -> Format.pp_print_string ppf "NotSameLength"
  | UncomparableValues -> Format.pp_print_string ppf "UncomparableValues"
  | DateError s -> Format.fprintf ppf "DateError(%s.to_owned())" (rust_string s)
  | Impossible -> Format.pp_print_string ppf "Impossible"

let rec format_stmt env ppf (s : stmt Mark.pos) : unit =
  let fe = format_expr env in
  match Mark.remove s with
  | SInnerFuncDef { name; func } ->
    let used, bound =
      free_vars_block (VarName.Set.empty, VarName.Set.empty) func.func_body
    in
    let params =
      List.fold_left
        (fun b (v, _) -> VarName.Set.add (Mark.remove v) b)
        VarName.Set.empty func.func_params
    in
    let captured =
      VarName.Set.filter
        (fun v ->
          (not (VarName.Set.mem v bound))
          && (not (VarName.Set.mem v params))
          && (not (VarName.Set.mem v env.globals))
          && (not (VarName.Map.mem v env.pos_arrays))
          && not (VarName.Set.mem v !(env.unit_vars)))
        used
    in
    List.iter
      (fun (v, t) ->
        if is_unit_typ t then env.unit_vars := VarName.Set.add (Mark.remove v) !(env.unit_vars))
      func.func_params;
    Format.fprintf ppf
      "@\nlet %a: Rc<dyn Fn(%a) -> Result<%a>> = {@\n%aRc::new(move |%a| -> Result<%a> {%a@\n})@\n};"
      VarName.format (Mark.remove name)
      (comma_list (fun ppf (_, t) -> format_typ ~local:true env.ctx ppf t))
      func.func_params
      (format_typ ~local:true env.ctx)
      func.func_return_typ
      (fun ppf ->
        VarName.Set.iter (fun v ->
            Format.fprintf ppf "let %a = %a.clone();@\n" VarName.format v
              VarName.format v))
      captured
      (comma_list (fun ppf (v, t) ->
           Format.fprintf ppf "%a: %a" VarName.format (Mark.remove v)
             (format_typ ~local:true env.ctx)
             t))
      func.func_params
      (format_typ ~local:true env.ctx)
      func.func_return_typ (format_block env) func.func_body
  | SLocalDecl { name; typ } ->
    if is_unit_typ typ then
      env.unit_vars := VarName.Set.add (Mark.remove name) !(env.unit_vars)
    else if is_wildcard (Mark.remove name) then ()
    else
      Format.fprintf ppf "@\nlet mut %a: %a;" VarName.format (Mark.remove name)
        (format_typ ~local:true env.ctx)
        typ
  | SLocalInit { name; typ; expr } ->
    if is_unit_typ typ || is_wildcard (Mark.remove name) then (
      if is_unit_typ typ then
        env.unit_vars := VarName.Set.add (Mark.remove name) !(env.unit_vars);
      Format.fprintf ppf "@\nlet _ = %a;" fe expr)
    else
      Format.fprintf ppf "@\nlet mut %a: %a = %a;" VarName.format
        (Mark.remove name)
        (format_typ ~local:true env.ctx)
        typ fe expr
  | SLocalDef { name; typ; expr } ->
    if
      is_unit_typ typ
      || VarName.Set.mem (Mark.remove name) !(env.unit_vars)
      || is_wildcard (Mark.remove name)
    then Format.fprintf ppf "@\nlet _ = %a;" fe expr
    else
      Format.fprintf ppf "@\n%a = %a;" VarName.format (Mark.remove name) fe expr
  | SFatalError { pos_expr; error } ->
    let note =
      Pos.get_attr (Mark.get s) (function ErrorMessage m -> Some m | _ -> None)
    in
    Format.fprintf ppf
      "@\nreturn Err(rt::Error::new(rt::ErrorKind::%a, vec![%a], %s));"
      format_error_kind error fe pos_expr
      (match note with
      | None -> "None"
      | Some m -> Printf.sprintf "Some(%s.to_owned())" (rust_string m))
  | SIfThenElse { if_expr; then_block; else_block } ->
    Format.fprintf ppf "@\nif %a {%a@\n}" fe if_expr (format_block env)
      then_block;
    if not (is_unit_return else_block) then
      Format.fprintf ppf " else {%a@\n}" (format_block env) else_block
  | SSwitch { switch_var; enum_name; switch_cases; _ }
    when EnumName.equal enum_name ConstantNames.option_enum -> (
    match switch_cases with
    | [none_case; some_case] ->
      Format.fprintf ppf "@\nmatch &%a {@\nNone => {%a@\n}@\nSome(%a) => {%a%a@\n}@\n}"
        VarName.format switch_var (format_block env) none_case.case_block
        (format_payload env) some_case
        (format_payload_clone env) some_case
        (format_block env) some_case.case_block
    | _ -> assert false)
  | SSwitch { switch_var; enum_name; switch_cases; _ } ->
    let cons_map = EnumName.Map.find enum_name env.ctx.decl_ctx.ctx_enums in
    let cases =
      List.map2
        (fun c (cons, _) -> c, cons)
        switch_cases
        (EnumConstructor.Map.bindings cons_map)
    in
    Format.fprintf ppf "@\nmatch &%a {" VarName.format switch_var;
    List.iter
      (fun (c, cons) ->
        Format.fprintf ppf "@\n%a::%a(%a) => {%a%a@\n}"
          (format_qualified (module EnumName) env.ctx)
          enum_name EnumConstructor.format cons (format_payload env) c
          (format_payload_clone env) c (format_block env) c.case_block)
      cases;
    Format.fprintf ppf "@\n}"
  | SReturn e -> Format.fprintf ppf "@\nreturn Ok(%a);" fe e
  | SSpecialOp _ -> .
  | SBeginTrace _ | SEndTrace _ -> ()

and format_payload env ppf c =
  if is_unit_typ c.payload_var_typ then (
    env.unit_vars := VarName.Set.add c.payload_var_name !(env.unit_vars);
    Format.pp_print_string ppf "_")
  else if is_wildcard c.payload_var_name then Format.pp_print_string ppf "_"
  else VarName.format ppf c.payload_var_name

and format_payload_clone _env ppf c =
  if is_unit_typ c.payload_var_typ || is_wildcard c.payload_var_name then ()
  else
    Format.fprintf ppf "@\nlet %a = %a.clone();" VarName.format
      c.payload_var_name VarName.format c.payload_var_name

and format_block env ppf (b : block) =
  List.iter (format_stmt env ppf) b

(** {1 Déclarations de types} *)

let format_struct_decl env ppf (name, fields) =
  let fields = StructField.Map.bindings fields in
  Format.fprintf ppf "@\n@\n#[derive(Clone)]@\npub struct %a {" StructName.format
    name;
  List.iter
    (fun (f, t) ->
      Format.fprintf ppf "@\npub %a: %a," StructField.format f
        (format_typ ~local:false env.ctx)
        t)
    fields;
  Format.fprintf ppf "@\n}";
  Format.fprintf ppf
    "@\n@\nimpl CatalaValue for %a {@\nfn embed(&self) -> Value {@\nValue::Struct { name: %s, fields: vec![%a] }@\n}@\n}"
    StructName.format name
    (rust_string (StructName.original_base name))
    (comma_list (fun ppf (f, _) ->
         Format.fprintf ppf "(%s, self.%a.embed())"
           (rust_string (StructField.original_string f))
           StructField.format f))
    fields

let format_enum_decl env ppf (name, conss) =
  let conss = EnumConstructor.Map.bindings conss in
  Format.fprintf ppf "@\n@\n#[derive(Clone)]@\npub enum %a {" EnumName.format name;
  List.iter
    (fun (c, t) ->
      Format.fprintf ppf "@\n%a(%a)," EnumConstructor.format c
        (format_typ ~local:false env.ctx)
        t)
    conss;
  Format.fprintf ppf "@\n}";
  Format.fprintf ppf
    "@\n@\nimpl CatalaValue for %a {@\nfn embed(&self) -> Value {@\nmatch self {"
    EnumName.format name;
  List.iteri
    (fun i (c, t) ->
      Format.fprintf ppf
        "@\n%a::%a(x) => Value::Enum { name: %s, index: %d, constructor: %s, payload: %s },"
        EnumName.format name EnumConstructor.format c
        (rust_string (EnumName.original_base name))
        i
        (rust_string (EnumConstructor.original_string c))
        (if is_unit_typ t then "{ let _ = x; None }"
         else "Some(Box::new(x.embed()))"))
    conss;
  Format.fprintf ppf "@\n}@\n}@\n}"

(** {1 Éléments de premier niveau} *)

let format_generics ppf vars =
  if vars <> [] then
    Format.fprintf ppf "<%a>"
      (comma_list (fun ppf v ->
           Format.fprintf ppf "%s: CatalaValue + 'static" v))
      vars

let format_func env ppf (name : FuncName.t) (func : func) =
  let vars =
    List.fold_left typ_vars [] (List.map snd func.func_params @ [func.func_return_typ])
  in
  List.iter
    (fun (v, t) ->
      if is_unit_typ t then env.unit_vars := VarName.Set.add (Mark.remove v) !(env.unit_vars))
    func.func_params;
  current_generics := vars;
  let params ppf () =
    comma_list (fun ppf (v, t) ->
        Format.fprintf ppf "%a: %a"
          (fun ppf v ->
            if is_unit_typ t then Format.pp_print_string ppf "_"
            else VarName.format ppf v)
          (Mark.remove v)
          (format_typ ~local:false env.ctx)
          t)
      ppf func.func_params
  in
  let corps = Format.asprintf "%a" (format_block env) func.func_body in
  let rec contient i =
    let motif = "__puits" in
    i + String.length motif <= String.length corps
    && (String.sub corps i (String.length motif) = motif || contient (i + 1))
  in
  if contient 0 then begin
    (* Le corps trace des valeurs (opérateur debug_print, émis avant l'échec d'une assertion) :
       on engendre une variante qui reçoit le puits de trace, et la fonction ordinaire l'appelle
       avec le puits muet. Aucun état global, aucune E/S par défaut. *)
    Format.fprintf ppf
      "@\n@\npub fn %a%a(%a) -> Result<%a> {@\n%a__trace(%a, &rt::PuitsMuet)@\n}"
      FuncName.format name format_generics vars params ()
      (format_typ ~local:false env.ctx)
      func.func_return_typ FuncName.format name
      (comma_list (fun ppf (v, t) ->
           if is_unit_typ t then Format.pp_print_string ppf "()"
           else VarName.format ppf (Mark.remove v)))
      func.func_params;
    Format.fprintf ppf
      "@\n@\n/// Variante de [%a] qui envoie ses traces (debug_print) au puits donné.@\npub fn %a__trace%a(%a, __puits: &dyn rt::PuitsTrace) -> Result<%a> {%s@\n}"
      FuncName.format name FuncName.format name format_generics vars params ()
      (format_typ ~local:false env.ctx)
      func.func_return_typ corps
  end
  else
    Format.fprintf ppf "@\n@\npub fn %a%a(%a) -> Result<%a> {%s@\n}"
      FuncName.format name format_generics vars params ()
      (format_typ ~local:false env.ctx)
      func.func_return_typ corps;
  Format.fprintf ppf
    "@\n@\n/// Accesseur de [%a] comme valeur de première classe.@\npub fn %a__valeur%a() -> Result<Rc<dyn Fn(%a) -> Result<%a>>> {@\nOk(Rc::new(%a))@\n}"
    FuncName.format name FuncName.format name format_generics vars
    (comma_list (fun ppf (_, t) -> format_typ ~local:false env.ctx ppf t))
    func.func_params
    (format_typ ~local:false env.ctx)
    func.func_return_typ FuncName.format name;
  current_generics := []

let pos_array_size (e : expr) =
  match Mark.remove e with
  | EArray { elts; _ }
    when elts <> [] && List.for_all (function EPosLit, _ -> true | _ -> false) elts ->
    Some (List.length elts)
  | _ -> None

let format_code_item env ppf = function
  | SVar { var; expr; typ; _ } -> (
    match pos_array_size expr, Mark.remove expr with
    | Some _, EArray { elts; _ } ->
      List.iteri
        (fun i e ->
          Format.fprintf ppf "@\n@\nconst %s: SourcePosition = %a;"
            (pos_const_name var i) format_pos (Mark.get e))
        elts
    | _ ->
      Format.fprintf ppf
        "@\n@\npub fn %a() -> Result<%a> {@\nOk(%a)@\n}@\n@\n/// Accesseur uniforme de [%a].@\npub fn %a__valeur() -> Result<%a> {@\n%a()@\n}"
        VarName.format var
        (format_typ ~local:false env.ctx)
        typ (format_expr env) expr VarName.format var VarName.format var
        (format_typ ~local:false env.ctx)
        typ VarName.format var)
  | SFunc { var; func; _ } -> format_func env ppf var func
  | SScope { scope_body_var; scope_body_func; _ } ->
    format_func env ppf scope_body_var scope_body_func

let format_tests env ppf (p : program) =
  let _, tests = p.tests in
  if tests <> [] then begin
    let scope_ret name =
      List.find_map
        (function
          | SScope { scope_body_name; scope_body_func; _ }
            when ScopeName.equal scope_body_name name ->
            Some scope_body_func.func_return_typ
          | _ -> None)
        p.code_items
    in
    List.iteri
      (fun i (name, var, block) ->
        Format.fprintf ppf "@\n@\nfn test_%d() -> Result<Value> {" i;
        (* Les tests engendrés (--autotest) gardent le comportement de l'interpréteur : en cas
           d'échec, les valeurs sont écrites sur la sortie d'erreur, par un puits explicite. *)
        Format.fprintf ppf
          "@\nlet __puits: &dyn rt::PuitsTrace = &rt::PuitsSortieErreur;@\nlet _ = __puits;";
        (match scope_ret name with
        | Some t ->
          Format.fprintf ppf "@\nlet %a: %a;" VarName.format var
            (format_typ ~local:true env.ctx)
            t
        | None -> ());
        format_block env ppf block;
        Format.fprintf ppf "@\nOk(%a.embed())@\n}" VarName.format var)
      tests;
    Format.fprintf ppf
      "@\n@\n/// Exécute les champs d'application de test de ce module.@\npub fn run_tests(args: &[String]) -> i32 {@\nrt::test_harness::run_tests(rt::Lang::%s, &[%a], args)@\n}"
      (match Cli.language_code p.lang with "fr" -> "Fr" | "pl" -> "Pl" | _ -> "En")
      (fun ppf ->
        List.iteri (fun i (name, _, _) ->
            Format.fprintf ppf
              "rt::test_harness::TestScope { name: %s, run: test_%d },"
              (rust_string (ScopeName.original_base name))
              i))
      tests
  end

let format_program (fmt : Format.formatter) (p : program) : unit =
  Format.pp_set_geometry fmt ~max_indent:999_990 ~margin:1_000_000;
  let globals, pos_arrays, funcs =
    List.fold_left
      (fun (g, pa, fs) -> function
        | SVar { var; expr; _ } -> (
          match pos_array_size expr with
          | Some n -> g, VarName.Map.add var n pa, fs
          | None -> VarName.Set.add var g, pa, fs)
        | SFunc { var; func; _ } -> g, pa, FuncName.Map.add var func fs
        | SScope { scope_body_var; scope_body_func; _ } ->
          g, pa, FuncName.Map.add scope_body_var scope_body_func fs)
      (VarName.Set.empty, VarName.Map.empty, FuncName.Map.empty)
      p.code_items
  in
  let env =
    {
      ctx = p.ctx;
      globals;
      pos_arrays;
      funcs;
      unit_vars = ref VarName.Set.empty;
    }
  in
  Format.fprintf fmt
    "//! Code engendré par le backend Catala → Rust de libre-paie.@\n\
     //! Ne pas modifier : modifier le source Catala et recompiler.@\n\
     #![allow(@\n\
    \    unused,@\n\
    \    non_snake_case,@\n\
    \    non_camel_case_types,@\n\
    \    non_upper_case_globals,@\n\
    \    unreachable_code,@\n\
    \    clippy::needless_return,@\n\
    \    clippy::redundant_clone,@\n\
    \    clippy::clone_on_copy,@\n\
    \    clippy::let_unit_value,@\n\
    \    clippy::unit_arg,@\n\
    \    clippy::type_complexity,@\n\
    \    clippy::too_many_arguments,@\n\
    \    clippy::needless_late_init,@\n\
    \    clippy::collapsible_else_if,@\n\
    \    clippy::collapsible_if,@\n\
    \    clippy::match_single_binding,@\n\
    \    clippy::redundant_field_names,@\n\
    \    clippy::bool_comparison,@\n\
    \    clippy::nonminimal_bool,@\n\
    \    clippy::double_parens,@\n\
    \    clippy::unused_unit,@\n\
    \    clippy::just_underscores_and_digits,@\n\
    \    clippy::redundant_closure,@\n\
    \    clippy::module_name_repetitions,@\n\
    \    clippy::upper_case_acronyms,@\n\
    \    clippy::needless_question_mark,@\n\
    \    clippy::needless_bool,@\n\
    \    clippy::needless_bool_assign,@\n\
    \    clippy::disallowed_names,@\n\
    \    clippy::enum_variant_names@\n\
     )]@\n@\n\
     use std::rc::Rc;@\n\
     use catala_runtime as rt;@\n\
     use catala_runtime::{Array, CatalaValue, Date, Decimal, Duration, Integer, Money, Result, SourcePosition, Value};";
  List.iter
    (fun (m, (intf : module_intf_id)) ->
      Format.fprintf fmt "@\nuse %s::%s as %a;"
        (if intf.is_stdlib then "catala_stdlib" else "crate")
        (module_file_name m) VarName.format
        (ModuleName.Map.find m p.ctx.modules))
    (Program.modules_to_list ~trim_stdlib:true p.ctx.decl_ctx.ctx_modules);
  StructName.Map.iter
    (fun s fields ->
      if StructName.path s = [] then format_struct_decl env fmt (s, fields))
    p.ctx.decl_ctx.ctx_structs;
  EnumName.Map.iter
    (fun e conss ->
      if EnumName.path e = [] && not (EnumName.equal e ConstantNames.option_enum) then
        format_enum_decl env fmt (e, conss))
    p.ctx.decl_ctx.ctx_enums;
  List.iter (format_code_item env fmt) p.code_items;
  format_tests env fmt p;
  Format.fprintf fmt "@\n";
  Format.pp_print_flush fmt ()
