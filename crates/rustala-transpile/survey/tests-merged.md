# Catala's tests/*/good (a7142e88) on main after PRs 10–40 merged (abeb367), with --modules and hand-written externals

178 programs: 170 compile, 8 fail to compile, 0 fail to transpile.

Of the programs that compile, 133 have `#[test]` scopes that need no inputs; running their 189 test scopes, 189 pass and 0 fail (an assertion that does not hold, or another error).

External modules are implemented by hand-written Rust, not transpiled from Catala: `dictionnary_ext`, `prorata_external`, `text`, `text_dict`. A program that uses them compiles only with that Rust.

Counted as supported: Decimal.round_by_default, Decimal.sum, Duration.sum, List.first_element, Money.max, Money.sum, Period.Period, Period.intersection, Period.is_contained, assertion, code-location, conversions, external-module, external-type, list-aggregate, list-arg-extremum, list-comprehension, list-type, optional, polymorphic, scope-condition, state, struct-replace, topdef-signature, typed-operators, xor.

## Blocking features

Features found in the code of failing programs that this `rustala` lacks, by the number of failing programs that use them. Many programs share code (the tests of a project inline its module), so the number of projects (top-level directories) is given too. "Only blocker": failing programs for which it is the only such feature.

| Feature | Programs | Projects | Only blocker | What |
|---|---|---|---|---|

An order that frees the most programs soonest (as far as the features found tell; a program may still hit an error no feature here explains):


8 failing programs use none of these features; see their first errors below.

## Programs

| Program | Files | Rust lines | Result | Catala tests | Unsupported features | First error |
|---|---|---|---|---|---|---|
| `arithmetic/good/priorities.catala_en` | 1 | 55 | compiles | 1 pass |  |  |
| `arithmetic/good/rounding.catala_en` | 1 | 75 | compiles | 1 pass |  |  |
| `arithmetic/good/trivial.catala_en` | 1 | 45 | compiles | 1 pass |  |  |
| `array/good/aggregation.catala_en` | 1 | 113 | compiles | 2 pass |  |  |
| `array/good/aggregation_2.catala_en` | 1 | 98 | compiles | 2 pass |  |  |
| `array/good/aggregation_3.catala_en` | 1 | 193 | compiles | 1 pass | `Integer.sum` |  |
| `array/good/aggregation_4.catala_en` | 1 | 181 | compiles |  |  |  |
| `array/good/arg_extremum.catala_en` | 1 | 122 | compiles | 2 pass |  |  |
| `array/good/big.catala_en` | 1 | 662 | compiles | 1 pass |  |  |
| `array/good/concatenation.catala_en` | 1 | 68 | compiles | 1 pass |  |  |
| `array/good/exists.catala_en` | 1 | 48 | compiles | 1 pass |  |  |
| `array/good/filter.catala_en` | 1 | 70 | compiles | 2 pass |  |  |
| `array/good/filter_map.catala_en` | 1 | 77 | compiles | 2 pass |  |  |
| `array/good/find.catala_en` | 1 | 71 | compiles | 1 pass |  |  |
| `array/good/fold.catala_en` | 1 | 175 | compiles | 2 pass |  |  |
| `array/good/map.catala_en` | 1 | 54 | compiles | 1 pass |  |  |
| `array/good/omit_empty.catala_en` | 1 | 71 | compiles | 2 pass |  |  |
| `array/good/simple.catala_en` | 1 | 76 | compiles | 2 pass |  |  |
| `array/good/simpler.catala_en` | 1 | 52 | compiles | 1 pass |  |  |
| `array/good/simplest.catala_en` | 1 | 49 | compiles | 1 pass |  |  |
| `array/good/sort.catala_en` | 1 | 541 | compiles | 5 pass |  |  |
| `array/good/sort2.catala_en` | 1 | 81 | compile error | 1 not run |  | line 44: type annotations needed — `// │ 22 │     let bla equals` |
| `assertions/good/ignored.catala_en` | 1 | 49 | compiles |  |  |  |
| `assertions/good/inline.catala_en` | 1 | 39 | compiles | 1 pass |  |  |
| `assertions/good/simple.catala_en` | 1 | 36 | compiles | 1 pass |  |  |
| `attributes/good/debug_print.catala_en` | 1 | 78 | compiles | 1 pass |  |  |
| `attributes/good/implicit_pos.catala_en` | 1 | 67 | compile error | 1 not run |  | line 38: mismatched types — `need_position of 33` |
| `attributes/good/java_doc.catala_en` | 1 | 345 | compiles |  |  |  |
| `attributes/good/parser_conflict.catala_en` | 1 | 88 | compiles | 1 pass |  |  |
| `attributes/good/simple.catala_en` | 1 | 181 | compiles |  |  |  |
| `bool/good/test_bool.catala_en` | 1 | 92 | compiles | 1 pass |  |  |
| `bool/good/test_precedence.catala_en` | 1 | 45 | compiles | 1 pass |  |  |
| `bool/good/test_xor.catala_en` | 1 | 54 | compiles | 1 pass |  |  |
| `date/good/durations.catala_en` | 1 | 70 | compiles | 1 pass |  |  |
| `date/good/jour_de_la_semaine.catala_fr` | 1 | 47 | compiles | 1 pass | `Date.Day_of_week`, `Date.day_of_week` |  |
| `date/good/lib_use_en.catala_en` | 1 | 53 | compiles | 1 pass |  |  |
| `date/good/rounding_option_en.catala_en` | 1 | 58 | compiles | 1 pass |  |  |
| `date/good/rounding_option_fr.catala_fr` | 1 | 57 | compiles | 1 pass |  |  |
| `date/good/simple.catala_en` | 1 | 54 | compiles | 1 pass |  |  |
| `dec/good/infinite_precision.catala_en` | 1 | 54 | compiles | 1 pass |  |  |
| `dec/good/rounding.catala_en` | 1 | 54 | compiles | 1 pass |  |  |
| `dec/good/simple.catala_en` | 1 | 54 | compiles | 1 pass |  |  |
| `dec/good/zero_after_comma.catala_en` | 1 | 49 | compiles | 1 pass |  |  |
| `default/good/multiple_definitions.catala_en` | 1 | 75 | compiles | 1 pass |  |  |
| `default/good/no_conflict.catala_en` | 1 | 46 | compiles |  |  |  |
| `default/good/undef_internal.catala_en` | 1 | 66 | compiles | 1 pass |  |  |
| `enum/good/disambiguated_cases.catala_en` | 1 | 60 | compiles | 1 pass |  |  |
| `enum/good/impossible.catala_en` | 1 | 54 | compiles | 1 pass |  |  |
| `enum/good/match_params.catala_en` | 1 | 222 | compiles | 4 pass |  |  |
| `enum/good/or_pattern.catala_en` | 1 | 107 | compiles | 1 pass |  |  |
| `enum/good/or_pattern_fr.catala_fr` | 1 | 65 | compiles | 1 pass |  |  |
| `enum/good/quick_pattern_check.catala_en` | 1 | 55 | compiles | 1 pass |  |  |
| `enum/good/simple.catala_en` | 1 | 54 | compiles | 1 pass |  |  |
| `enum/good/wildcard.catala_en` | 1 | 86 | compiles | 2 pass |  |  |
| `exception/good/context_with_default.catala_en` | 1 | 56 | compiles | 2 pass |  |  |
| `exception/good/double_definition.catala_en` | 1 | 110 | compiles | 1 pass |  |  |
| `exception/good/duplicate_labels.catala_en` | 1 | 56 | compiles | 1 pass |  |  |
| `exception/good/exception.catala_en` | 1 | 49 | compiles | 1 pass |  |  |
| `exception/good/exceptions_squared.catala_en` | 1 | 53 | compiles | 1 pass |  |  |
| `exception/good/grouped_exceptions.catala_en` | 1 | 84 | compiles | 1 pass |  |  |
| `exception/good/groups_of_exceptions.catala_en` | 1 | 201 | compiles | 1 pass |  |  |
| `exception/good/same_label_two_variables.catala_en` | 1 | 58 | compiles | 1 pass |  |  |
| `exception/good/split_unlabeled_exception.catala_en` | 1 | 50 | compiles | 1 pass |  |  |
| `exception/good/two_exceptions_same_outcome.catala_en` | 1 | 57 | compiles | 1 pass |  |  |
| `exception/good/two_unlabeled_exceptions.catala_en` | 1 | 55 | compiles | 1 pass |  |  |
| `exception/good/unlabeled_exception.catala_en` | 1 | 48 | compiles | 1 pass |  |  |
| `exception/good/unsorted_unlabeled_exceptions.catala_en` | 1 | 55 | compiles | 1 pass |  |  |
| `exception/good/utf8_conditions.catala_fr` | 1 | 119 | compiles |  |  |  |
| `func/good/closure_conversion.catala_en` | 1 | 105 | compiles | 1 pass |  |  |
| `func/good/closure_conversion2.catala_en` | 1 | 97 | compiles | 1 pass |  |  |
| `func/good/closure_conversion_reduce.catala_en` | 1 | 101 | compiles |  |  |  |
| `func/good/closure_return.catala_en` | 1 | 55 | compiles |  |  |  |
| `func/good/closure_through_scope.catala_en` | 1 | 70 | compiles | 1 pass |  |  |
| `func/good/context_func.catala_en` | 1 | 121 | compiles | 1 pass |  |  |
| `func/good/func.catala_en` | 1 | 58 | compiles | 1 pass |  |  |
| `func/good/param_consistency.catala_en` | 1 | 102 | compiles | 3 pass |  |  |
| `func/good/scope_call_func_struct_closure.catala_en` | 1 | 186 | compiles | 1 pass |  |  |
| `introspection/good/cmp.catala_en` | 1 | 260 | compiles | 5 pass |  |  |
| `introspection/good/eq.catala_en` | 1 | 299 | compiles | 5 pass |  |  |
| `io/good/all_io.catala_en` | 1 | 71 | compiles |  |  |  |
| `io/good/condition_only_input.catala_en` | 1 | 66 | compiles | 1 pass |  |  |
| `io/good/subscope.catala_en` | 1 | 71 | compiles | 1 pass |  |  |
| `json/good/alltypes_en.catala_en` | 1 | 58 | compiles | 1 pass |  |  |
| `json/good/alltypes_fr.catala_fr` | 1 | 56 | compile error | 1 not run |  | line 24: cannot find type `Période` in this scope — `data f_ôô content (optional of Période, optional of Période)` |
| `json/good/dates.catala_en` | 1 | 59 | compiles |  |  |  |
| `json/good/enums.catala_en` | 1 | 138 | compiles |  |  |  |
| `json/good/locations.catala_en` | 1 | 37 | compile error |  |  | line 24: mismatched types — `definition r equals f of 3` |
| `json/good/more_optionals.catala_en` | 1 | 55 | compiles |  |  |  |
| `json/good/nested.catala_en` | 1 | 160 | compiles |  |  |  |
| `json/good/optionals.catala_en` | 1 | 42 | compiles |  |  |  |
| `json/good/simple.catala_en` | 1 | 62 | compiles |  |  |  |
| `json/good/tuples.catala_en` | 1 | 30 | compiles |  |  |  |
| `metadata/good/test_markup_refactoring.catala_en` | 1 | 77 | compiles | 2 pass |  |  |
| `modules/good/bool.catala_en` | 1 | 38 | compiles |  |  |  |
| `modules/good/dictionnary_ext.catala_en` | 1 | 69 | compiles |  |  |  |
| `modules/good/dictionnary_use.catala_en` | 2 | 108 | compiles | 1 pass |  |  |
| `modules/good/external_use.catala_en` | 2 | 145 | compiles | 1 pass |  |  |
| `modules/good/mod_def.catala_en` | 1 | 229 | compiles | 1 pass |  |  |
| `modules/good/mod_def2.catala_en` | 1 | 40 | compiles |  |  |  |
| `modules/good/mod_def_context.catala_en` | 1 | 204 | compiles | 3 pass |  |  |
| `modules/good/mod_middle.catala_en` | 2 | 270 | compiles |  |  |  |
| `modules/good/mod_use2.catala_en` | 4 | 393 | compiles | 2 pass |  |  |
| `modules/good/mod_use3.catala_en` | 3 | 325 | compiles | 1 pass |  |  |
| `modules/good/mod_use4.catala_en` | 2 | 80 | compiles | 1 pass |  |  |
| `modules/good/mod_use_context.catala_en` | 2 | 341 | compiles | 3 pass |  |  |
| `modules/good/prorata_external.catala_en` | 1 | 74 | compiles |  |  |  |
| `modules/good/prorata_syntax.catala_en` | 2 | 160 | compiles | 1 pass |  |  |
| `modules/good/spaced dir/spaced_mod.catala_en` | 1 | 28 | compiles |  |  |  |
| `modules/good/spaced dir/spaced_use.catala_en` | 2 | 58 | compiles | 1 pass |  |  |
| `modules/good/test_case_bool.catala_en` | 2 | 76 | compiles |  |  |  |
| `modules/good/text.catala_en` | 1 | 80 | compiles |  |  |  |
| `modules/good/text_dict.catala_en` | 3 | 367 | compiles |  |  |  |
| `modules/good/text_dict_use.catala_en` | 4 | 410 | compile error | 1 not run |  | line 390: expected `.` — `(/* #[json="\"1\""] */Text, Mod_def.Yes);` |
| `modules/good/text_use.catala_en` | 2 | 137 | compile error | 2 not run |  | line 116: The name of this constructor has not been defined before (it's probably a typographical error). — `definition n1 equals /* #[json = "\"2243\""] */Text` |
| `modules/good/topdef_private_signature.catala_en` | 1 | 72 | compiles |  |  |  |
| `modules/good/using_çedille.catala_fr` | 2 | 48 | compiles | 1 pass |  |  |
| `modules/good/utf_çédille.catala_fr` | 1 | 26 | compiles |  |  |  |
| `money/good/literal_parsing.catala_en` | 1 | 50 | compiles | 1 pass |  |  |
| `money/good/literal_parsing_fr.catala_fr` | 1 | 50 | compiles | 1 pass |  |  |
| `money/good/simple.catala_en` | 1 | 51 | compiles | 1 pass |  |  |
| `monomorphisation/good/context_var.catala_en` | 1 | 100 | compiles | 2 pass |  |  |
| `name_resolution/good/ambiguous_constr.catala_en` | 3 | 75 | compile error | 1 not run |  | line 56: This constructor name is ambiguous, it can belong to Mod_enum__Mod_Enum or Mod_sub_enum__Mod_sub_enum. Disambiguate it by prefixing it with the enum name. — `-- A : 3` |
| `name_resolution/good/conflicts.catala_en` | 1 | 323 | compiles | 1 pass |  |  |
| `name_resolution/good/conflicts-module.catala_en` | 1 | 318 | compiles |  |  |  |
| `name_resolution/good/cyrillic.catala_en` | 1 | 40 | compiles | 1 pass |  |  |
| `name_resolution/good/greek.catala_en` | 1 | 59 | compiles | 1 pass |  |  |
| `name_resolution/good/keywords.catala_en` | 1 | 196 | compiles | 1 pass |  |  |
| `name_resolution/good/let_in.catala_en` | 1 | 105 | compiles | 2 pass |  |  |
| `name_resolution/good/let_in2.catala_en` | 1 | 179 | compiles | 2 pass |  |  |
| `name_resolution/good/mod_enum.catala_en` | 2 | 42 | compiles |  |  |  |
| `name_resolution/good/mod_sub_enum.catala_en` | 1 | 24 | compiles |  |  |  |
| `name_resolution/good/out_of_order.catala_en` | 1 | 65 | compiles | 1 pass |  |  |
| `name_resolution/good/toplevel_defs.catala_en` | 1 | 421 | compiles | 4 pass |  |  |
| `name_resolution/good/toplevel_defs_simple.catala_en` | 1 | 47 | compiles | 1 pass |  |  |
| `name_resolution/good/unused_let_in.catala_en` | 1 | 86 | compiles | 1 pass |  |  |
| `scope/good/art191_fix_record_name_confusion.catala_en` | 1 | 153 | compiles | 2 pass |  |  |
| `scope/good/dependency_graph_topdef.catala_en` | 1 | 44 | compiles | 2 pass |  |  |
| `scope/good/grand_parent_caller.catala_en` | 1 | 89 | compiles | 3 pass |  |  |
| `scope/good/local_capture_subscope.catala_en` | 1 | 82 | compiles | 3 pass |  |  |
| `scope/good/out_sub_scope.catala_en` | 1 | 49 | compiles | 1 pass |  |  |
| `scope/good/scope_call.catala_en` | 1 | 56 | compiles | 1 pass |  |  |
| `scope/good/scope_call2.catala_en` | 1 | 88 | compiles | 2 pass |  |  |
| `scope/good/scope_call3.catala_en` | 1 | 203 | compiles | 2 pass |  |  |
| `scope/good/scope_call4.catala_en` | 1 | 153 | compiles | 2 pass |  |  |
| `scope/good/scope_struct.catala_en` | 1 | 60 | compiles | 1 pass |  |  |
| `scope/good/simple.catala_en` | 1 | 49 | compiles | 1 pass |  |  |
| `scope/good/sub_scope.catala_en` | 1 | 74 | compiles | 2 pass |  |  |
| `scope/good/sub_sub_scope.catala_en` | 1 | 170 | compiles | 3 pass |  |  |
| `scope/good/subscope_function_arg_not_defined.catala_en` | 1 | 58 | compiles | 2 pass |  |  |
| `scope/good/subscope_function_arg_not_defined2.catala_en` | 1 | 55 | compiles | 1 pass |  |  |
| `struct/good/ambiguous_fields.catala_en` | 1 | 71 | compiles | 1 pass |  |  |
| `struct/good/nested3.catala_en` | 1 | 103 | compiles | 2 pass |  |  |
| `struct/good/same_name_fields.catala_en` | 1 | 74 | compiles | 1 pass |  |  |
| `struct/good/simple.catala_en` | 1 | 58 | compiles | 1 pass |  |  |
| `struct/good/struct_update.catala_en` | 1 | 89 | compiles | 1 pass |  |  |
| `trace/good/bit_of_everything.catala_en` | 1 | 296 | compiles | 1 pass |  |  |
| `trace/good/exceptions.catala_en` | 1 | 125 | compiles | 1 pass |  |  |
| `trace/good/funcall.catala_en` | 1 | 81 | compiles | 1 pass |  |  |
| `trace/good/let_in.catala_en` | 1 | 31 | compiles | 1 pass |  |  |
| `trace/good/matching.catala_en` | 1 | 98 | compiles | 1 pass |  |  |
| `trace/good/scopecall.catala_en` | 1 | 114 | compiles | 1 pass |  |  |
| `trace/good/var_context.catala_en` | 1 | 470 | compiles | 2 pass |  |  |
| `tuples/good/letin.catala_en` | 1 | 35 | compiles |  |  |  |
| `tuples/good/tuples.catala_en` | 1 | 106 | compiles | 1 pass |  |  |
| `tuples/good/tuplists.catala_en` | 1 | 213 | compiles | 1 pass |  |  |
| `typing/good/abstract.catala_en` | 2 | 98 | compiles |  |  |  |
| `typing/good/common.catala_en` | 1 | 97 | compiles |  |  |  |
| `typing/good/option.catala_en` | 1 | 82 | compiles | 2 pass |  |  |
| `typing/good/overload.catala_en` | 1 | 98 | compiles | 1 pass |  |  |
| `typing/good/poly_letin.catala_en` | 1 | 53 | compile error |  |  | line 9: mismatched types — `rustala! {` |
| `typing/good/polymorphism.catala_en` | 1 | 166 | compiles |  |  |  |
| `typing/good/type_tokens.catala_fr` | 1 | 36 | compiles |  |  |  |
| `typing/good/var_loop.catala_en` | 1 | 46 | compiles |  |  |  |
| `variable_state/good/exceptions_on_state.catala_en` | 1 | 76 | compiles |  |  |  |
| `variable_state/good/simple.catala_en` | 1 | 52 | compiles | 1 pass |  |  |
| `variable_state/good/state_access.catala_en` | 1 | 50 | compiles | 1 pass |  |  |
| `variable_state/good/state_ignores_previous.catala_en` | 1 | 48 | compiles | 1 pass |  |  |
| `variable_state/good/subscope.catala_en` | 1 | 85 | compiles | 2 pass |  |  |
