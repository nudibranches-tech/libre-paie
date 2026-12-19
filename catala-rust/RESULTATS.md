# Résultats du banc différentiel sur la suite de tests de Catala

Commande : `scripts/clerk_rust.py --test-scope <catala>/tests` (Catala 1.3.2, dépôt Inria au commit a7142e8), le 2026-12-19, avec un répertoire cible vierge.

Fichiers avec des tests : 231 ; champs d'application de test : 307
- accord, succès des deux côtés : 214
- accord, même erreur des deux côtés : 26
- désaccord : 0
- non engendré ou non compilé en Rust : 6
- fichier refusé par l'interpréteur Catala 1.3.2 lui-même (hors périmètre du backend) : 61

| Fichier | Test | Origine | Interpréteur | Rust | Verdict | Détail |
|---|---|---|---|---|---|---|
| tests/arithmetic/bad/division_by_zero.catala_en | Dec | test-scope | erreur | erreur | OK | échec attendu (DivisionByZero) |
| tests/arithmetic/bad/division_by_zero.catala_en | Int | test-scope | erreur | erreur | OK | échec attendu (DivisionByZero) |
| tests/arithmetic/bad/division_by_zero.catala_en | Money | test-scope | erreur | erreur | OK | échec attendu (DivisionByZero) |
| tests/arithmetic/good/priorities.catala_en | A | #[test] | ok | ok | OK |  |
| tests/arithmetic/good/rounding.catala_en | A | #[test] | ok | ok | OK |  |
| tests/arithmetic/good/trivial.catala_en | A | #[test] | ok | ok | OK |  |
| tests/array/bad/fold_error.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | Incompatible types: |
| tests/array/bad/map2.catala_en | A | test-scope | erreur | erreur | OK | échec attendu (NotSameLength) |
| tests/array/bad/omit_empty.catala_en | B | test-scope | erreur | erreur | OK | échec attendu (ListEmpty) |
| tests/array/bad/type_error_in_filter.catala_en | Test | test-scope | erreur | - | REJETÉ PAR CATALA | Incompatible types: |
| tests/array/good/aggregation.catala_en | A | #[test] | ok | ok | OK |  |
| tests/array/good/aggregation.catala_en | B | #[test] | ok | ok | OK |  |
| tests/array/good/aggregation_2.catala_en | A | #[test] | ok | ok | OK |  |
| tests/array/good/aggregation_2.catala_en | B | #[test] | ok | ok | OK |  |
| tests/array/good/aggregation_3.catala_en | S | #[test] | ok | ok | OK |  |
| tests/array/good/arg_extremum.catala_en | B | #[test] | ok | ok | OK |  |
| tests/array/good/arg_extremum.catala_en | C | #[test] | ok | ok | OK |  |
| tests/array/good/big.catala_en | S | #[test] | ok | ok | OK |  |
| tests/array/good/concatenation.catala_en | A | #[test] | ok | ok | OK |  |
| tests/array/good/exists.catala_en | ConditionnalitéBCAE7 | #[test] | ok | ok | OK |  |
| tests/array/good/filter.catala_en | A | #[test] | ok | ok | OK |  |
| tests/array/good/filter.catala_en | B | #[test] | ok | ok | OK |  |
| tests/array/good/filter_map.catala_en | A | #[test] | ok | ok | OK |  |
| tests/array/good/filter_map.catala_en | B | #[test] | ok | ok | OK |  |
| tests/array/good/find.catala_en | S | #[test] | ok | ok | OK |  |
| tests/array/good/fold.catala_en | A | #[test] | ok | ok | OK |  |
| tests/array/good/fold.catala_en | B | #[test] | ok | ok | OK |  |
| tests/array/good/map.catala_en | B | #[test] | ok | ok | OK |  |
| tests/array/good/omit_empty.catala_en | A | #[test] | ok | ok | OK |  |
| tests/array/good/omit_empty.catala_en | B | #[test] | ok | ok | OK |  |
| tests/array/good/simple.catala_en | A | #[test] | ok | ok | OK |  |
| tests/array/good/simple.catala_en | B | #[test] | ok | ok | OK |  |
| tests/array/good/simpler.catala_en | A | #[test] | ok | ok | OK |  |
| tests/array/good/simplest.catala_en | A | #[test] | ok | ok | OK |  |
| tests/array/good/sort.catala_en | Tsort1 | #[test] | ok | ok | OK |  |
| tests/array/good/sort.catala_en | Tsort2 | #[test] | ok | ok | OK |  |
| tests/array/good/sort.catala_en | Tsort3 | #[test] | ok | ok | OK |  |
| tests/array/good/sort.catala_en | Tsort4 | #[test] | ok | ok | OK |  |
| tests/array/good/sort.catala_en | Tsort5 | #[test] | ok | ok | OK |  |
| tests/array/good/sort2.catala_en | Tsort1 | #[test] | ok | ok | OK |  |
| tests/assertions/bad/boolean.catala_en | A | test-scope | erreur | erreur | OK | échec attendu (AssertionFailed) |
| tests/assertions/bad/inline.catala_en | A | test-scope | erreur | erreur | OK | échec attendu (AssertionFailed) |
| tests/assertions/bad/simple.catala_en | A | test-scope | erreur | erreur | OK | échec attendu (AssertionFailed) |
| tests/assertions/good/ignored.catala_en | A | test-scope | erreur | erreur | OK | échec attendu (AssertionFailed) |
| tests/assertions/good/inline.catala_en | A | #[test] | ok | ok | OK |  |
| tests/assertions/good/simple.catala_en | A | #[test] | ok | ok | OK |  |
| tests/attributes/good/debug_print.catala_en | A | #[test] | ok | ok | OK |  |
| tests/attributes/good/implicit_pos.catala_en | S | #[test] | ok | ok | OK |  |
| tests/attributes/good/parser_conflict.catala_en | S | #[test] | ok | ok | OK |  |
| tests/backends/nested_options.catala_en | Test | #[test] | ok | ok | OK |  |
| tests/backends/python_enum.catala_en | S | #[test] | ok | ok | OK |  |
| tests/backends/python_name_clash.catala_en | B | #[test] | ok | ok | OK |  |
| tests/backends/simple.catala_en | Baz | #[test] | ok | ok | OK |  |
| tests/bool/bad/bad_assert.catala_en | Foo | test-scope | erreur | - | REJETÉ PAR CATALA | Incompatible types: |
| tests/bool/good/test_bool.catala_en | TestBool | #[test] | ok | ok | OK |  |
| tests/bool/good/test_precedence.catala_en | TestBool | #[test] | ok | ok | OK |  |
| tests/bool/good/test_xor.catala_en | TestXor | #[test] | ok | ok | OK |  |
| tests/date/bad/lib_exn.catala_en | S | test-scope | erreur | erreur | OK | échec attendu (DateError) |
| tests/date/bad/rounding_option_conflict.catala_en | Test | test-scope | erreur | - | REJETÉ PAR CATALA | You cannot set multiple date rounding modes. |
| tests/date/bad/rounding_option_en.catala_en | Test | test-scope | erreur | erreur | OK | échec attendu (DateError) |
| tests/date/bad/rounding_option_fr.catala_fr | Test | test-scope | erreur | erreur | OK | échec attendu (DateError) |
| tests/date/bad/substraction.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | Incompatible types: |
| tests/date/bad/uncomparable_duration.catala_en | Ge | test-scope | erreur | erreur | OK | échec attendu (DateError) |
| tests/date/bad/uncomparable_duration.catala_en | Gt | test-scope | erreur | erreur | OK | échec attendu (DateError) |
| tests/date/bad/uncomparable_duration.catala_en | Le | test-scope | erreur | erreur | OK | échec attendu (DateError) |
| tests/date/bad/uncomparable_duration.catala_en | Lt | test-scope | erreur | erreur | OK | échec attendu (DateError) |
| tests/date/good/durations.catala_en | A | #[test] | ok | ok | OK |  |
| tests/date/good/jour_de_la_semaine.catala_fr | S | #[test] | ok | ok | OK |  |
| tests/date/good/lib_use_en.catala_en | S | #[test] | ok | ok | OK |  |
| tests/date/good/rounding_option_en.catala_en | Test | #[test] | ok | ok | OK |  |
| tests/date/good/rounding_option_fr.catala_fr | Test | #[test] | ok | ok | OK |  |
| tests/date/good/simple.catala_en | A | #[test] | ok | ok | OK |  |
| tests/dec/good/infinite_precision.catala_en | A | #[test] | ok | ok | OK |  |
| tests/dec/good/rounding.catala_en | A | #[test] | ok | ok | OK |  |
| tests/dec/good/simple.catala_en | A | #[test] | ok | ok | OK |  |
| tests/dec/good/zero_after_comma.catala_en | A | #[test] | ok | ok | OK |  |
| tests/default/bad/empty.catala_en | A | test-scope | erreur | erreur | OK | échec attendu (NoValue) |
| tests/default/bad/empty_with_rules.catala_en | A | test-scope | erreur | erreur | OK | échec attendu (NoValue) |
| tests/default/bad/typing_or_logical_error.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | Syntax error at "=": |
| tests/default/bad/verbose_errors.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | Field "field20" does not belong to structure "S". |
| tests/default/good/multiple_definitions.catala_en | A | #[test] | ok | ok | OK |  |
| tests/default/good/no_conflict.catala_en | B | test-scope | ok | ok | OK |  |
| tests/default/good/undef_internal.catala_en | Test | #[test] | ok | ok | OK |  |
| tests/enum/bad/ambiguous_cases.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | This constructor name is ambiguous, it can belong to E or F. |
| tests/enum/bad/ambiguous_wildcard.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | Couldn't infer the enumeration name from lonely wildcard (wildcard cannot |
| tests/enum/bad/arity.catala_en | S | test-scope | erreur | - | REJETÉ PAR CATALA | This pattern has 3 arguments, while 2 are expected by constructor Two. |
| tests/enum/bad/duplicate_case.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | The constructor Case3 has been matched twice. |
| tests/enum/bad/impossible.catala_en | A | test-scope | erreur | erreur | OK | échec attendu (Impossible) |
| tests/enum/bad/missing_case.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | ┌─[WARNING]─ |
| tests/enum/bad/not_ending_wildcard.catala_en | First_case | test-scope | erreur | - | REJETÉ PAR CATALA | Wildcard must be the last match case. |
| tests/enum/bad/not_ending_wildcard.catala_en | Middle_case | test-scope | erreur | - | REJETÉ PAR CATALA | Wildcard must be the last match case. |
| tests/enum/bad/or_pattern_different_vars.catala_en | S | test-scope | erreur | - | REJETÉ PAR CATALA | Syntax error at "or": |
| tests/enum/bad/or_pattern_duplicate_case.catala_en | S | test-scope | erreur | - | REJETÉ PAR CATALA | Syntax error at "or": |
| tests/enum/bad/or_pattern_duplicate_var.catala_en | S | test-scope | erreur | - | REJETÉ PAR CATALA | Syntax error at "or": |
| tests/enum/bad/or_pattern_tuple_mismatch.catala_en | S | test-scope | erreur | - | REJETÉ PAR CATALA | Syntax error at "or": |
| tests/enum/bad/quick_pattern_2.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | Incompatible types: |
| tests/enum/bad/quick_pattern_3.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | Incompatible types: |
| tests/enum/bad/quick_pattern_4.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | Incompatible types: |
| tests/enum/bad/quick_pattern_fail.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | The name of this constructor has not been defined before |
| tests/enum/bad/too_many_cases.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | This case matches a constructor of enumeration E but previous cases were |
| tests/enum/bad/useless_wildcard.catala_en | A | test-scope | ok | ok | OK |  |
| tests/enum/good/disambiguated_cases.catala_en | A | #[test] | ok | ok | OK |  |
| tests/enum/good/impossible.catala_en | A | #[test] | ok | ok | OK |  |
| tests/enum/good/match_params.catala_en | S | #[test] | ok | ok | OK |  |
| tests/enum/good/match_params.catala_en | S2 | #[test] | ok | ok | OK |  |
| tests/enum/good/match_params.catala_en | S3 | #[test] | ok | ok | OK |  |
| tests/enum/good/match_params.catala_en | S4 | #[test] | ok | ok | OK |  |
| tests/enum/good/or_pattern.catala_en | S | #[test] | erreur | - | REJETÉ PAR CATALA | Syntax error at "or": |
| tests/enum/good/or_pattern_fr.catala_fr | S | #[test] | erreur | - | REJETÉ PAR CATALA | Syntax error at "ou": |
| tests/enum/good/quick_pattern_check.catala_en | A | #[test] | ok | ok | OK |  |
| tests/enum/good/simple.catala_en | A | #[test] | ok | ok | OK |  |
| tests/enum/good/wildcard.catala_en | Simple_case | #[test] | ok | ok | OK |  |
| tests/enum/good/wildcard.catala_en | Simple_case_2 | #[test] | ok | ok | OK |  |
| tests/exception/bad/ambiguous_unlabeled_exception.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | This exception can refer to several definitions. Try using labels to |
| tests/exception/bad/dangling_exception.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | Unknown label for the scope variable x: "base_y". |
| tests/exception/bad/exceptions_cycle.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | Exception cycle detected when defining x: |
| tests/exception/bad/missing_unlabeled_definition.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | This exception does not have a corresponding definition. |
| tests/exception/bad/one_ambiguous_exception.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | This exception can refer to several definitions. Try using labels to |
| tests/exception/bad/self_exception.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | Cannot define rule as an exception to itself |
| tests/exception/bad/two_exceptions.catala_en | A | test-scope | erreur | erreur | OK | échec attendu (Conflict) |
| tests/exception/good/context_with_default.catala_en | Foo | #[test] | ok | ok | OK |  |
| tests/exception/good/context_with_default.catala_en | Bar | #[test] | ok | ok | OK |  |
| tests/exception/good/double_definition.catala_en | Foo | #[test] | ok | ok | OK |  |
| tests/exception/good/duplicate_labels.catala_en | A | #[test] | ok | ok | OK |  |
| tests/exception/good/exception.catala_en | A | #[test] | ok | ok | OK |  |
| tests/exception/good/exceptions_squared.catala_en | A | #[test] | ok | ok | OK |  |
| tests/exception/good/grouped_exceptions.catala_en | Benefit | #[test] | ok | ok | OK |  |
| tests/exception/good/groups_of_exceptions.catala_en | Test | #[test] | ok | ok | OK |  |
| tests/exception/good/same_label_two_variables.catala_en | A | #[test] | ok | ok | OK |  |
| tests/exception/good/split_unlabeled_exception.catala_en | A | #[test] | ok | ok | OK |  |
| tests/exception/good/two_exceptions_same_outcome.catala_en | A | #[test] | ok | ok | OK |  |
| tests/exception/good/two_unlabeled_exceptions.catala_en | A | #[test] | ok | ok | OK |  |
| tests/exception/good/unlabeled_exception.catala_en | A | #[test] | ok | ok | OK |  |
| tests/exception/good/unsorted_unlabeled_exceptions.catala_en | A | #[test] | ok | ok | OK |  |
| tests/func/bad/bad_func.catala_en | R | test-scope | ok | ok | OK |  |
| tests/func/bad/bad_func.catala_en | S | test-scope | erreur | erreur | OK | échec attendu (Conflict) |
| tests/func/bad/recursive.catala_en | RecursiveFunc | test-scope | erreur | - | REJETÉ PAR CATALA | The variable f is used in one of its definitions |
| tests/func/good/closure_conversion.catala_en | S2Use | #[test] | ok | ok | OK |  |
| tests/func/good/closure_conversion2.catala_en | Test | #[test] | ok | ok | OK |  |
| tests/func/good/closure_through_scope.catala_en | T | #[test] | ok | ok | OK |  |
| tests/func/good/context_func.catala_en | A | #[test] | ok | ok | OK |  |
| tests/func/good/func.catala_en | R | #[test] | ok | ok | OK |  |
| tests/func/good/param_consistency.catala_en | T1 | #[test] | ok | ok | OK |  |
| tests/func/good/param_consistency.catala_en | S2 | #[test] | ok | ok | OK |  |
| tests/func/good/param_consistency.catala_en | T2 | #[test] | ok | ok | OK |  |
| tests/func/good/scope_call_func_struct_closure.catala_en | Foo | #[test] | ok | ok | OK |  |
| tests/introspection/bad/durations.catala_en | S1 | test-scope | ok | ok | OK |  |
| tests/introspection/bad/durations.catala_en | S2 | test-scope | ok | ok | OK |  |
| tests/introspection/bad/durations.catala_en | S3 | test-scope | ok | ok | OK |  |
| tests/introspection/bad/durations.catala_en | S4 | test-scope | erreur | erreur | OK | échec attendu (DateError) |
| tests/introspection/bad/functions.catala_en | S1 | test-scope | erreur | erreur | OK | échec attendu (UncomparableValues) |
| tests/introspection/bad/functions.catala_en | S2 | test-scope | erreur | erreur | OK | échec attendu (UncomparableValues) |
| tests/introspection/bad/functions.catala_en | S3a | test-scope | ok | ok | OK |  |
| tests/introspection/bad/functions.catala_en | S3b | test-scope | erreur | erreur | OK | échec attendu (UncomparableValues) |
| tests/introspection/good/cmp.catala_en | TBase | #[test] | ok | ok | OK |  |
| tests/introspection/good/cmp.catala_en | TPoly | #[test] | ok | ok | OK |  |
| tests/introspection/good/cmp.catala_en | TTuple | #[test] | ok | ok | OK |  |
| tests/introspection/good/cmp.catala_en | TStruct | #[test] | ok | ok | OK |  |
| tests/introspection/good/cmp.catala_en | TEnum | #[test] | ok | ok | OK |  |
| tests/introspection/good/eq.catala_en | TBase | #[test] | ok | ok | OK |  |
| tests/introspection/good/eq.catala_en | TPoly | #[test] | ok | ok | OK |  |
| tests/introspection/good/eq.catala_en | TTuple | #[test] | ok | ok | OK |  |
| tests/introspection/good/eq.catala_en | TStruct | #[test] | ok | ok | OK |  |
| tests/introspection/good/eq.catala_en | TEnum | #[test] | ok | ok | OK |  |
| tests/io/good/condition_only_input.catala_en | B | #[test] | ok | ok | OK |  |
| tests/io/good/subscope.catala_en | B | #[test] | ok | ok | OK |  |
| tests/json/bad/lambdas.catala_en | S | test-scope | erreur | - | REJETÉ PAR CATALA | Incompatible types: |
| tests/json/bad/simple.catala_en | S | test-scope | erreur | - | REJETÉ PAR CATALA | Invalid scope for execution or testing: it defines input variables. Use a |
| tests/json/good/alltypes_en.catala_en | Ŝ | #[test] | ok | ok | OK |  |
| tests/json/good/alltypes_fr.catala_fr | Ŝ | #[test] | ok | ok | OK |  |
| tests/json/good/dates.catala_en | S | test-scope | erreur | - | REJETÉ PAR CATALA | Invalid scope for execution or testing: it defines input variables. Use a |
| tests/json/good/enums.catala_en | T | test-scope | erreur | - | REJETÉ PAR CATALA | Invalid scope for execution or testing: it defines input variables. Use a |
| tests/json/good/locations.catala_en | S | test-scope | ok | ok | OK |  |
| tests/json/good/more_optionals.catala_en | S | test-scope | erreur | - | REJETÉ PAR CATALA | ┌─[WARNING]─ |
| tests/json/good/nested.catala_en | T | test-scope | erreur | - | REJETÉ PAR CATALA | Invalid scope for execution or testing: it defines input variables. Use a |
| tests/json/good/optionals.catala_en | S | test-scope | erreur | - | REJETÉ PAR CATALA | Invalid scope for execution or testing: it defines input variables. Use a |
| tests/json/good/simple.catala_en | S | test-scope | erreur | - | REJETÉ PAR CATALA | Invalid scope for execution or testing: it defines input variables. Use a |
| tests/json/good/tuples.catala_en | S | test-scope | erreur | - | REJETÉ PAR CATALA | Invalid scope for execution or testing: it defines input variables. Use a |
| tests/metadata/good/test_markup_refactoring.catala_en | S | #[test] | ok | ok | OK |  |
| tests/metadata/good/test_markup_refactoring.catala_en | S2 | #[test] | ok | ok | OK |  |
| tests/modules/bad/mod_use.catala_en | Test | test-scope | erreur | - | REJETÉ PAR CATALA | Type Mod_def1.E is private and cannot be used here. |
| tests/modules/bad/mod_use2.catala_en | Test | test-scope | erreur | - | REJETÉ PAR CATALA | Type Mod_def1 is private and cannot be used here. |
| tests/modules/good/dictionnary_use.catala_en | S | #[test] | ok | génération | ÉCHEC | Backend Rust : construction non prise en charge : module externe Dictionnary_ext (implémentation OCaml/C/Python seulement) |
| tests/modules/good/external_use.catala_en | S | #[test] | ok | génération | ÉCHEC | Backend Rust : construction non prise en charge : module externe Prorata_external (implémentation OCaml/C/Python seulement) |
| tests/modules/good/mod_def.catala_en | S | #[test] | ok | ok | OK |  |
| tests/modules/good/mod_def_context.catala_en | Stest | #[test] | ok | ok | OK |  |
| tests/modules/good/mod_def_context.catala_en | TestSubDefault | #[test] | ok | ok | OK |  |
| tests/modules/good/mod_def_context.catala_en | TestSubOverride | #[test] | ok | ok | OK |  |
| tests/modules/good/mod_use.catala_en | T2 | #[test] | ok | ok | OK |  |
| tests/modules/good/mod_use2.catala_en | T | #[test] | ok | ok | OK |  |
| tests/modules/good/mod_use2.catala_en | T2 | test-scope | ok | ok | OK |  |
| tests/modules/good/mod_use3.catala_en | T | #[test] | ok | ok | OK |  |
| tests/modules/good/mod_use4.catala_en | T | #[test] | erreur | - | REJETÉ PAR CATALA | Type Mod_def2 is private and cannot be used here. |
| tests/modules/good/mod_use_context.catala_en | TestCall | #[test] | ok | ok | OK |  |
| tests/modules/good/mod_use_context.catala_en | TestSubDefault | #[test] | ok | ok | OK |  |
| tests/modules/good/mod_use_context.catala_en | TestSubOverride | #[test] | ok | ok | OK |  |
| tests/modules/good/prorata_syntax.catala_en | S | #[test] | ok | génération | ÉCHEC | Backend Rust : construction non prise en charge : module externe Prorata_external (implémentation OCaml/C/Python seulement) |
| tests/modules/good/spaced dir/spaced_use.catala_en | T | #[test] | ok | ok | OK |  |
| tests/modules/good/text_dict_use.catala_en | S | #[test] | ok | génération | ÉCHEC | Backend Rust : construction non prise en charge : module externe Text_dict (implémentation OCaml/C/Python seulement) |
| tests/modules/good/text_use.catala_en | S | #[test] | ok | génération | ÉCHEC | Backend Rust : construction non prise en charge : module externe Text (implémentation OCaml/C/Python seulement) |
| tests/modules/good/text_use.catala_en | S2 | #[test] | ok | génération | ÉCHEC | Backend Rust : construction non prise en charge : module externe Text (implémentation OCaml/C/Python seulement) |
| tests/modules/good/using_çedille.catala_fr | Test | #[test] | erreur | - | REJETÉ PAR CATALA | ┌─[WARNING]─ |
| tests/money/bad/no_mingle.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | I don't know how to apply operator * on types money and money |
| tests/money/good/literal_parsing.catala_en | A | #[test] | ok | ok | OK |  |
| tests/money/good/literal_parsing_fr.catala_fr | A | #[test] | ok | ok | OK |  |
| tests/money/good/simple.catala_en | A | #[test] | ok | ok | OK |  |
| tests/monomorphisation/good/context_var.catala_en | TestXor | #[test] | ok | ok | OK |  |
| tests/monomorphisation/good/context_var.catala_en | TestXor2 | #[test] | ok | ok | OK |  |
| tests/name_resolution/good/ambiguous_constr.catala_en | S | #[test] | ok | ok | OK |  |
| tests/name_resolution/good/conflicts.catala_en | Assert | #[test] | ok | ok | OK |  |
| tests/name_resolution/good/cyrillic.catala_en | IncomeTax2 | #[test] | ok | ok | OK |  |
| tests/name_resolution/good/greek.catala_en | S | #[test] | ok | ok | OK |  |
| tests/name_resolution/good/keywords.catala_en | Test | #[test] | ok | ok | OK |  |
| tests/name_resolution/good/let_in.catala_en | S | #[test] | ok | ok | OK |  |
| tests/name_resolution/good/let_in.catala_en | S2 | #[test] | ok | ok | OK |  |
| tests/name_resolution/good/let_in2.catala_en | S | #[test] | ok | ok | OK |  |
| tests/name_resolution/good/let_in2.catala_en | Stest | #[test] | ok | ok | OK |  |
| tests/name_resolution/good/out_of_order.catala_en | S | #[test] | ok | ok | OK |  |
| tests/name_resolution/good/toplevel_defs.catala_en | S | #[test] | ok | ok | OK |  |
| tests/name_resolution/good/toplevel_defs.catala_en | S2 | #[test] | ok | ok | OK |  |
| tests/name_resolution/good/toplevel_defs.catala_en | S3 | #[test] | ok | ok | OK |  |
| tests/name_resolution/good/toplevel_defs.catala_en | S4 | #[test] | ok | ok | OK |  |
| tests/name_resolution/good/toplevel_defs_simple.catala_en | S | #[test] | ok | ok | OK |  |
| tests/name_resolution/good/unused_let_in.catala_en | A | #[test] | ok | ok | OK |  |
| tests/parsing/bad/multiple_errors.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | Syntax error at "definitoin": |
| tests/parsing/bad/single_error.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | Syntax error at "contents": |
| tests/parsing/bad/unrecoverable_error.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | Syntax error at "x": unexpected token. |
| tests/scope/bad/cycle_in_scope.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | Cyclic dependency detected between the following variables of scope A: |
| tests/scope/bad/cyclic_scopes.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | Cyclic dependency detected between the following scopes: B → A → B |
| tests/scope/bad/scope.catala_en | A | test-scope | erreur | erreur | OK | échec attendu (Conflict) |
| tests/scope/bad/sub_vars_in_sub_var.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | The subscope a is used in the definition of its own input a.y |
| tests/scope/good/art191_fix_record_name_confusion.catala_en | ScopeA | #[test] | ok | ok | OK |  |
| tests/scope/good/art191_fix_record_name_confusion.catala_en | ScopeB | #[test] | ok | ok | OK |  |
| tests/scope/good/dependency_graph_topdef.catala_en | A | #[test] | ok | ok | OK |  |
| tests/scope/good/dependency_graph_topdef.catala_en | B | #[test] | ok | ok | OK |  |
| tests/scope/good/grand_parent_caller.catala_en | A | #[test] | ok | ok | OK |  |
| tests/scope/good/grand_parent_caller.catala_en | B | #[test] | ok | ok | OK |  |
| tests/scope/good/grand_parent_caller.catala_en | C | #[test] | ok | ok | OK |  |
| tests/scope/good/local_capture_subscope.catala_en | A | #[test] | ok | ok | OK |  |
| tests/scope/good/local_capture_subscope.catala_en | S | #[test] | ok | ok | OK |  |
| tests/scope/good/local_capture_subscope.catala_en | S2 | #[test] | ok | ok | OK |  |
| tests/scope/good/out_sub_scope.catala_en | B | #[test] | ok | ok | OK |  |
| tests/scope/good/scope_call.catala_en | Foo | #[test] | ok | ok | OK |  |
| tests/scope/good/scope_call2.catala_en | Toto | #[test] | ok | ok | OK |  |
| tests/scope/good/scope_call2.catala_en | Titi | #[test] | ok | ok | OK |  |
| tests/scope/good/scope_call3.catala_en | HousingComputation | #[test] | ok | ok | OK |  |
| tests/scope/good/scope_call3.catala_en | RentComputation | #[test] | ok | ok | OK |  |
| tests/scope/good/scope_call4.catala_en | HousingComputation | #[test] | ok | ok | OK |  |
| tests/scope/good/scope_call4.catala_en | RentComputation | #[test] | ok | ok | OK |  |
| tests/scope/good/scope_struct.catala_en | Foo | #[test] | ok | ok | OK |  |
| tests/scope/good/simple.catala_en | Foo | #[test] | ok | ok | OK |  |
| tests/scope/good/sub_scope.catala_en | A | #[test] | ok | ok | OK |  |
| tests/scope/good/sub_scope.catala_en | B | #[test] | ok | ok | OK |  |
| tests/scope/good/sub_sub_scope.catala_en | A | #[test] | ok | ok | OK |  |
| tests/scope/good/sub_sub_scope.catala_en | B | #[test] | ok | ok | OK |  |
| tests/scope/good/sub_sub_scope.catala_en | C | #[test] | ok | ok | OK |  |
| tests/scope/good/subscope_function_arg_not_defined.catala_en | Callee | #[test] | ok | ok | OK |  |
| tests/scope/good/subscope_function_arg_not_defined.catala_en | Caller | #[test] | ok | ok | OK |  |
| tests/scope/good/subscope_function_arg_not_defined2.catala_en | Caller | #[test] | ok | ok | OK |  |
| tests/stdlib/date.catala_en | Tunit | #[test] | ok | ok | OK |  |
| tests/stdlib/list.catala_en | Tsequence | #[test] | ok | ok | OK |  |
| tests/stdlib/list.catala_en | Tnth_element | #[test] | ok | ok | OK |  |
| tests/stdlib/list.catala_en | Tremove_nth_element | #[test] | ok | ok | OK |  |
| tests/stdlib/list.catala_en | Treverse | #[test] | ok | ok | OK |  |
| tests/stdlib/money.catala_en | A | #[test] | ok | ok | OK |  |
| tests/stdlib/monthyear.catala_en | Tunit | #[test] | ok | ok | OK |  |
| tests/stdlib/multilang.catala_fr | S | #[test] | ok | ok | OK |  |
| tests/stdlib/period.catala_en | Tunit | #[test] | ok | ok | OK |  |
| tests/stdlib/period.catala_en | Tsort | #[test] | ok | ok | OK |  |
| tests/stdlib/period.catala_en | Tsplit_by_month | #[test] | ok | ok | OK |  |
| tests/stdlib/period.catala_en | Tsplit_by_year | #[test] | ok | ok | OK |  |
| tests/stdlib/rational.catala_en | A | #[test] | ok | ok | OK |  |
| tests/struct/bad/bug_107.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | struct name "S" already defined |
| tests/struct/bad/nested.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | ┌─[WARNING]─ |
| tests/struct/bad/nested2.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | ┌─[WARNING]─ |
| tests/struct/bad/nonexisting_struct.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | No struct named Fo found |
| tests/struct/bad/struct_duplicate.catala_en | S2 | test-scope | erreur | - | REJETÉ PAR CATALA | Duplicate redefinition of field fld1. |
| tests/struct/bad/struct_duplicate_def.catala_en | S2 | test-scope | erreur | - | REJETÉ PAR CATALA | Duplicate field fld1 in enumeration Str |
| tests/struct/bad/struct_update.catala_en | S | test-scope | erreur | - | REJETÉ PAR CATALA | Field flx1 does not belong to structure Str |
| tests/struct/bad/wrong_qualified_field.catala_en | A | test-scope | erreur | - | REJETÉ PAR CATALA | Field g does not belong to structure Foo (however, structure Bar defines |
| tests/struct/good/ambiguous_fields.catala_en | A | #[test] | ok | ok | OK |  |
| tests/struct/good/nested3.catala_en | A | #[test] | ok | ok | OK |  |
| tests/struct/good/nested3.catala_en | B | #[test] | ok | ok | OK |  |
| tests/struct/good/same_name_fields.catala_en | A | #[test] | ok | ok | OK |  |
| tests/struct/good/simple.catala_en | A | #[test] | ok | ok | OK |  |
| tests/struct/good/struct_update.catala_en | S | #[test] | ok | ok | OK |  |
| tests/trace/good/bit_of_everything.catala_en | T | #[test] | ok | ok | OK |  |
| tests/trace/good/exceptions.catala_en | T | #[test] | ok | ok | OK |  |
| tests/trace/good/funcall.catala_en | T | #[test] | ok | ok | OK |  |
| tests/trace/good/let_in.catala_en | T | #[test] | ok | ok | OK |  |
| tests/trace/good/matching.catala_en | T | #[test] | ok | ok | OK |  |
| tests/trace/good/scopecall.catala_en | T | #[test] | ok | ok | OK |  |
| tests/trace/good/var_context.catala_en | T | #[test] | ok | ok | OK |  |
| tests/trace/good/var_context.catala_en | T2 | #[test] | ok | ok | OK |  |
| tests/tuples/good/tuples.catala_en | Test | #[test] | ok | ok | OK |  |
| tests/tuples/good/tuplists.catala_en | S | #[test] | ok | ok | OK |  |
| tests/typing/good/abstract.catala_en | S | test-scope | erreur | - | REJETÉ PAR CATALA | Required module not found: Dictionnary_ext |
| tests/typing/good/option.catala_en | S | #[test] | ok | ok | OK |  |
| tests/typing/good/option.catala_en | S2 | #[test] | ok | ok | OK |  |
| tests/typing/good/overload.catala_en | S | #[test] | ok | ok | OK |  |
| tests/typing/good/polymorphism.catala_en | S | test-scope | ok | ok | OK |  |
| tests/variable_state/good/exceptions_on_state.catala_en | A | test-scope | ok | ok | OK |  |
| tests/variable_state/good/simple.catala_en | A | #[test] | ok | ok | OK |  |
| tests/variable_state/good/state_access.catala_en | A | #[test] | ok | ok | OK |  |
| tests/variable_state/good/state_ignores_previous.catala_en | A | #[test] | ok | ok | OK |  |
| tests/variable_state/good/subscope.catala_en | A | #[test] | ok | ok | OK |  |
| tests/variable_state/good/subscope.catala_en | B | #[test] | ok | ok | OK |  |
