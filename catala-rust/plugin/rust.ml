(* This file is part of libre-paie's Catala → Rust backend.
   Copyright (C) 2026 Nudibranches Technologies.
   Licensed under the Apache License, Version 2.0. *)

(** Greffon [catala rust] : traduit un programme Catala en Rust sûr. *)

open Catala_utils

let run includes stdlib output optimize check_invariants autotest options =
  let open Driver.Commands in
  let prg, _type_ordering, _ =
    Driver.Passes.scalc options ~includes ~stdlib ~optimize ~check_invariants
      ~autotest ~closure_conversion:false ~keep_special_ops:false
      ~dead_value_assignment:false ~no_struct_literals:false
      ~keep_module_names:false ~monomorphize_types:false
      ~renaming:(Some To_rust.renaming)
      ~lift_pos:(Some To_rust.op_needs_pos) ~split_threshold:None
      ~split_scope_var_defs:false
  in
  Message.debug "Traduction du programme en Rust...";
  get_output_format options ~ext:"rs" output
  @@ fun _file fmt -> To_rust.format_program fmt prg

let term =
  let open Cmdliner.Term in
  const run
  $ Cli.Flags.include_dirs
  $ Cli.Flags.stdlib_dir
  $ Cli.Flags.output
  $ Cli.Flags.optimize
  $ Cli.Flags.check_invariants
  $ Cli.Flags.autotest

let () =
  Driver.Plugin.register "rust" term
    ~doc:"Traduit le programme Catala en Rust sûr (backend de libre-paie)."
