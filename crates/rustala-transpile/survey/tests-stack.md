# Catala's tests/*/good on the PR 10–12 stack (a7142e887b2e3d72ea75768249263248944abc54)

178 programs: 130 compile, 48 fail to compile, 0 fail to transpile.

Of the programs that compile, 107 have `#[test]` scopes that need no inputs; running their 142 test scopes, 142 pass and 0 fail (an assertion that does not hold, or another error).

Counted as supported: Decimal.sum, Duration.sum, Integer.sum, List.remove_first_element, List.remove_last_element, List.remove_nth_element, List.reverse, List.sequence, Money.sum, assertion, conversions, list-aggregate, list-arg-extremum, list-comprehension, list-type, typed-operators.

## Blocking features

Features found in the code of failing programs that this `rustala` lacks, by the number of failing programs that use them. Many programs share code (the tests of a project inline its module), so the number of projects (top-level directories) is given too. "Only blocker": failing programs for which it is the only such feature.

| Feature | Programs | Projects | Only blocker | What |
|---|---|---|---|---|
| `optional` | 15 | 7 | 10 | `optional of t`, `Present`, `Absent` |
| `external-module` | 10 | 2 | 4 | a module implemented outside Catala (`> Module M external`) |
| `topdef-signature` | 10 | 1 | 5 | a top-level declaration without `equals` (a module interface's signature, or an external function) |
| `polymorphic` | 6 | 3 | 5 | `anything of type t` (polymorphic types) |
| `state` | 5 | 1 | 5 | variable states (`state s`, `definition x state s`) |
| `external-type` | 3 | 1 | 0 | `declaration type T: external` |
| `code-location` | 2 | 2 | 2 | `code_location` (`position`) values |
| `struct-replace` | 1 | 1 | 1 | `s but replace { -- f: e }` |
| `xor` | 1 | 1 | 1 | `xor` |
| `Date.Day_of_week` | 1 | 1 | 0 | standard library: `Date.Day_of_week` |
| `Date.day_of_week` | 1 | 1 | 0 | standard library: `Date.day_of_week` |

An order that frees the most programs soonest (as far as the features found tell; a program may still hit an error no feature here explains):

1. `optional`: 10 more (10 in all)
2. `polymorphic`: 6 more (16 in all)
3. `external-module`: 5 more (21 in all)
4. `topdef-signature`: 7 more (28 in all)
5. `state`: 5 more (33 in all)
6. `external-type`: 3 more (36 in all)
7. `code-location`: 2 more (38 in all)
8. `struct-replace`: 1 more (39 in all)
9. `xor`: 1 more (40 in all)
10. `Date.day_of_week`: 1 more (41 in all)

7 failing programs use none of these features; see their first errors below.

## Programs

| Program | Files | Rust lines | Result | Catala tests | Unsupported features | First error |
|---|---|---|---|---|---|---|
| `arithmetic/good/priorities.catala_en` | 1 | 51 | compiles | 1 pass |  |  |
| `arithmetic/good/rounding.catala_en` | 1 | 71 | compiles | 1 pass |  |  |
| `arithmetic/good/trivial.catala_en` | 1 | 41 | compiles | 1 pass |  |  |
| `array/good/aggregation.catala_en` | 1 | 109 | compiles | 2 pass |  |  |
| `array/good/aggregation_2.catala_en` | 1 | 94 | compiles | 2 pass |  |  |
| `array/good/aggregation_3.catala_en` | 1 | 189 | compiles | 1 pass |  |  |
| `array/good/aggregation_4.catala_en` | 1 | 177 | compiles |  |  |  |
| `array/good/arg_extremum.catala_en` | 1 | 116 | compile error | 2 not run | `polymorphic` | line 80: expected a type, found the keyword `anything` — `content (integer, anything of type t)` |
| `array/good/big.catala_en` | 1 | 656 | compiles | 1 pass |  |  |
| `array/good/concatenation.catala_en` | 1 | 64 | compiles | 1 pass |  |  |
| `array/good/exists.catala_en` | 1 | 44 | compiles | 1 pass |  |  |
| `array/good/filter.catala_en` | 1 | 66 | compiles | 2 pass |  |  |
| `array/good/filter_map.catala_en` | 1 | 73 | compiles | 2 pass |  |  |
| `array/good/find.catala_en` | 1 | 65 | compile error | 1 not run | `optional` | line 26: expected `declaration` or `scope` — `output o1 content optional of (money, decimal)` |
| `array/good/fold.catala_en` | 1 | 171 | compiles | 2 pass |  |  |
| `array/good/map.catala_en` | 1 | 50 | compiles | 1 pass |  |  |
| `array/good/omit_empty.catala_en` | 1 | 67 | compiles | 2 pass |  |  |
| `array/good/simple.catala_en` | 1 | 72 | compiles | 2 pass |  |  |
| `array/good/simpler.catala_en` | 1 | 48 | compiles | 1 pass |  |  |
| `array/good/simplest.catala_en` | 1 | 45 | compiles | 1 pass |  |  |
| `array/good/sort.catala_en` | 1 | 537 | compile error | 5 not run |  | line 7: cannot find type `Period` in this scope — `declaration l1 content list of (Period, integer) equals` |
| `array/good/sort2.catala_en` | 1 | 77 | compile error | 1 not run | `optional` | line 12: expected `,` or `)` — `output o1 content list of (optional of money, integer)` |
| `assertions/good/ignored.catala_en` | 1 | 45 | compiles |  |  |  |
| `assertions/good/inline.catala_en` | 1 | 35 | compiles | 1 pass |  |  |
| `assertions/good/simple.catala_en` | 1 | 32 | compiles | 1 pass |  |  |
| `attributes/good/debug_print.catala_en` | 1 | 74 | compiles | 1 pass |  |  |
| `attributes/good/implicit_pos.catala_en` | 1 | 61 | compile error | 1 not run | `code-location` | line 11: cannot find type `code_location` in this scope — `pos content code_location,` |
| `attributes/good/java_doc.catala_en` | 1 | 339 | compiles |  |  |  |
| `attributes/good/parser_conflict.catala_en` | 1 | 84 | compiles | 1 pass |  |  |
| `attributes/good/simple.catala_en` | 1 | 177 | compile error |  |  | line 20: `x` is declared in scope `S` but never defined, so computing the scope would always fail — `output x content money` |
| `bool/good/test_bool.catala_en` | 1 | 88 | compiles | 1 pass |  |  |
| `bool/good/test_precedence.catala_en` | 1 | 41 | compiles | 1 pass |  |  |
| `bool/good/test_xor.catala_en` | 1 | 50 | compile error | 1 not run | `xor` | line 17: expected `declaration` or `scope` — `definition t_xor_t equals true xor true` |
| `date/good/durations.catala_en` | 1 | 66 | compiles | 1 pass |  |  |
| `date/good/jour_de_la_semaine.catala_fr` | 1 | 43 | compile error | 1 not run | `Date.Day_of_week`, `Date.day_of_week` | line 11: expected `declaration` or `scope` — `output lundi content Date.Day_of_week` |
| `date/good/lib_use_en.catala_en` | 1 | 49 | compiles | 1 pass |  |  |
| `date/good/rounding_option_en.catala_en` | 1 | 54 | compiles | 1 pass |  |  |
| `date/good/rounding_option_fr.catala_fr` | 1 | 53 | compiles | 1 pass |  |  |
| `date/good/simple.catala_en` | 1 | 50 | compiles | 1 pass |  |  |
| `dec/good/infinite_precision.catala_en` | 1 | 50 | compiles | 1 pass |  |  |
| `dec/good/rounding.catala_en` | 1 | 50 | compiles | 1 pass |  |  |
| `dec/good/simple.catala_en` | 1 | 50 | compiles | 1 pass |  |  |
| `dec/good/zero_after_comma.catala_en` | 1 | 45 | compiles | 1 pass |  |  |
| `default/good/multiple_definitions.catala_en` | 1 | 71 | compiles | 1 pass |  |  |
| `default/good/no_conflict.catala_en` | 1 | 42 | compiles |  |  |  |
| `default/good/undef_internal.catala_en` | 1 | 60 | compiles | 1 pass |  |  |
| `enum/good/disambiguated_cases.catala_en` | 1 | 56 | compiles | 1 pass |  |  |
| `enum/good/impossible.catala_en` | 1 | 50 | compiles | 1 pass |  |  |
| `enum/good/match_params.catala_en` | 1 | 210 | compile error | 4 not run | `optional` | line 92: expected `declaration` or `scope` — `internal opt0 content optional of integer` |
| `enum/good/or_pattern.catala_en` | 1 | 101 | compiles | 1 pass |  |  |
| `enum/good/or_pattern_fr.catala_fr` | 1 | 59 | compiles | 1 pass |  |  |
| `enum/good/quick_pattern_check.catala_en` | 1 | 51 | compiles | 1 pass |  |  |
| `enum/good/simple.catala_en` | 1 | 50 | compiles | 1 pass |  |  |
| `enum/good/wildcard.catala_en` | 1 | 80 | compiles | 2 pass |  |  |
| `exception/good/context_with_default.catala_en` | 1 | 52 | compiles | 2 pass |  |  |
| `exception/good/double_definition.catala_en` | 1 | 106 | compiles | 1 pass |  |  |
| `exception/good/duplicate_labels.catala_en` | 1 | 52 | compiles | 1 pass |  |  |
| `exception/good/exception.catala_en` | 1 | 45 | compiles | 1 pass |  |  |
| `exception/good/exceptions_squared.catala_en` | 1 | 49 | compiles | 1 pass |  |  |
| `exception/good/grouped_exceptions.catala_en` | 1 | 78 | compiles | 1 pass |  |  |
| `exception/good/groups_of_exceptions.catala_en` | 1 | 197 | compiles | 1 pass |  |  |
| `exception/good/same_label_two_variables.catala_en` | 1 | 54 | compiles | 1 pass |  |  |
| `exception/good/split_unlabeled_exception.catala_en` | 1 | 46 | compiles | 1 pass |  |  |
| `exception/good/two_exceptions_same_outcome.catala_en` | 1 | 53 | compiles | 1 pass |  |  |
| `exception/good/two_unlabeled_exceptions.catala_en` | 1 | 51 | compiles | 1 pass |  |  |
| `exception/good/unlabeled_exception.catala_en` | 1 | 44 | compiles | 1 pass |  |  |
| `exception/good/unsorted_unlabeled_exceptions.catala_en` | 1 | 51 | compiles | 1 pass |  |  |
| `exception/good/utf8_conditions.catala_fr` | 1 | 115 | compiles |  |  |  |
| `func/good/closure_conversion.catala_en` | 1 | 101 | compiles | 1 pass |  |  |
| `func/good/closure_conversion2.catala_en` | 1 | 91 | compile error | 1 not run | `polymorphic` | line 10: expected a type, found the keyword `anything` — `content list of (integer, anything of type t)` |
| `func/good/closure_conversion_reduce.catala_en` | 1 | 97 | compiles |  |  |  |
| `func/good/closure_return.catala_en` | 1 | 51 | compiles |  |  |  |
| `func/good/closure_through_scope.catala_en` | 1 | 66 | compiles | 1 pass |  |  |
| `func/good/context_func.catala_en` | 1 | 117 | compiles | 1 pass |  |  |
| `func/good/func.catala_en` | 1 | 54 | compiles | 1 pass |  |  |
| `func/good/param_consistency.catala_en` | 1 | 98 | compiles | 3 pass |  |  |
| `func/good/scope_call_func_struct_closure.catala_en` | 1 | 182 | compiles | 1 pass |  |  |
| `introspection/good/cmp.catala_en` | 1 | 246 | compile error | 5 not run | `optional` | line 97: The name of this constructor has not been defined before (it's probably a typographical error). — `Absent < Present content $12.00;` |
| `introspection/good/eq.catala_en` | 1 | 285 | compile error | 5 not run | `optional` | line 73: The name of this constructor has not been defined before (it's probably a typographical error). — `Present content $12.00 = Present content $12.00;` |
| `io/good/all_io.catala_en` | 1 | 67 | compiles |  |  |  |
| `io/good/condition_only_input.catala_en` | 1 | 62 | compiles | 1 pass |  |  |
| `io/good/subscope.catala_en` | 1 | 67 | compiles | 1 pass |  |  |
| `json/good/alltypes_en.catala_en` | 1 | 52 | compile error | 1 not run | `optional` | line 20: expected `,` or `)` — `data f_ôô content (optional of Period, optional of Period)` |
| `json/good/alltypes_fr.catala_fr` | 1 | 50 | compile error | 1 not run | `optional` | line 20: expected `,` or `)` — `data f_ôô content (optional of Période, optional of Période)` |
| `json/good/dates.catala_en` | 1 | 53 | compiles |  |  |  |
| `json/good/enums.catala_en` | 1 | 132 | compiles |  |  |  |
| `json/good/locations.catala_en` | 1 | 31 | compile error |  | `code-location` | line 11: cannot find type `code_location` in this scope — `pos content code_location,` |
| `json/good/more_optionals.catala_en` | 1 | 49 | compile error |  | `optional` | line 8: expected `declaration` or `scope` — `data share content optional of decimal` |
| `json/good/nested.catala_en` | 1 | 154 | compiles |  |  |  |
| `json/good/optionals.catala_en` | 1 | 36 | compile error |  | `optional` | line 9: expected `declaration` or `scope` — `input y content optional of boolean` |
| `json/good/simple.catala_en` | 1 | 56 | compiles |  |  |  |
| `json/good/tuples.catala_en` | 1 | 24 | compiles |  |  |  |
| `metadata/good/test_markup_refactoring.catala_en` | 1 | 69 | compiles | 2 pass |  |  |
| `modules/good/bool.catala_en` | 1 | 31 | compiles |  |  |  |
| `modules/good/dictionnary_ext.catala_en` | 1 | 27 | compile error |  | `external-module`, `external-type`, `optional`, `topdef-signature` | line 10: expected `content` — `declaration type Dictionnary: external` |
| `modules/good/dictionnary_use.catala_en` | 1 | 42 | compile error | 1 not run | `external-module`, `optional` | line 13: expected `,` or `)` — `output o content (optional of money, optional of money, optional of money)` |
| `modules/good/external_use.catala_en` | 1 | 74 | compile error | 1 not run | `external-module` | line 17: unknown variable `prorata` — `definition result1 equals prorata of $10.00, weights` |
| `modules/good/mod_def.catala_en` | 1 | 222 | compile error | 1 not run | `topdef-signature` | line 32: expected `equals` — `///` |
| `modules/good/mod_def2.catala_en` | 1 | 33 | compiles |  |  |  |
| `modules/good/mod_def_context.catala_en` | 1 | 195 | compiles | 3 pass |  |  |
| `modules/good/mod_middle.catala_en` | 2 | 256 | compile error | 1 not run | `topdef-signature` | line 32: expected `equals` — `///` |
| `modules/good/mod_use2.catala_en` | 4 | 370 | compile error | 3 not run | `topdef-signature` | line 32: expected `equals` — `///` |
| `modules/good/mod_use3.catala_en` | 3 | 302 | compile error | 2 not run | `topdef-signature` | line 32: expected `equals` — `///` |
| `modules/good/mod_use4.catala_en` | 2 | 65 | compiles | 1 pass |  |  |
| `modules/good/mod_use_context.catala_en` | 2 | 336 | compile error | 6 not run |  | line 184: `third` is declared twice — `declaration third content decimal` |
| `modules/good/prorata_external.catala_en` | 1 | 26 | compile error |  | `external-module`, `topdef-signature` | line 18: expected `equals` — `declaration prorata2 content list of money` |
| `modules/good/prorata_syntax.catala_en` | 1 | 89 | compile error | 1 not run | `external-module` | line 23: unknown variable `prorata` — `let distributed_tax equals prorata of tax_to_distribute, revenues in` |
| `modules/good/spaced dir/spaced_mod.catala_en` | 1 | 21 | compiles |  |  |  |
| `modules/good/spaced dir/spaced_use.catala_en` | 2 | 43 | compiles | 1 pass |  |  |
| `modules/good/test_case_bool.catala_en` | 2 | 61 | compiles |  |  |  |
| `modules/good/text.catala_en` | 1 | 23 | compile error |  | `external-module`, `external-type`, `topdef-signature` | line 12: expected `content` — `declaration type Text: external` |
| `modules/good/text_dict.catala_en` | 2 | 241 | compile error | 1 not run | `external-module`, `external-type`, `optional`, `topdef-signature` | line 32: expected `equals` — `///` |
| `modules/good/text_dict_use.catala_en` | 2 | 255 | compile error | 2 not run | `external-module`, `optional`, `topdef-signature` | line 32: expected `equals` — `///` |
| `modules/good/text_use.catala_en` | 1 | 56 | compile error | 2 not run | `external-module` | line 23: The variable bar is used in one of its definitions (Catala doesn't support recursion). — `definition bar equals bar` |
| `modules/good/topdef_private_signature.catala_en` | 1 | 65 | compile error |  | `topdef-signature` | line 11: expected `equals` — `///` |
| `modules/good/using_çedille.catala_fr` | 2 | 33 | compiles | 1 pass |  |  |
| `modules/good/utf_çédille.catala_fr` | 1 | 19 | compiles |  |  |  |
| `money/good/literal_parsing.catala_en` | 1 | 46 | compiles | 1 pass |  |  |
| `money/good/literal_parsing_fr.catala_fr` | 1 | 46 | compiles | 1 pass |  |  |
| `money/good/simple.catala_en` | 1 | 47 | compiles | 1 pass |  |  |
| `monomorphisation/good/context_var.catala_en` | 1 | 96 | compiles | 2 pass |  |  |
| `name_resolution/good/ambiguous_constr.catala_en` | 3 | 47 | compile error | 1 not run |  | line 30: This constructor name is ambiguous, it can belong to Mod_sub_enum or Mod_Enum. Disambiguate it by prefixing it with the enum name. — `-- A : 3` |
| `name_resolution/good/conflicts.catala_en` | 1 | 319 | compile error | 1 not run |  | line 17: `assert` is also the name of the function that computes scope `Assert` — `declaration assert content integer depends on assert__1 content integer` |
| `name_resolution/good/conflicts-module.catala_en` | 1 | 311 | compiles |  |  |  |
| `name_resolution/good/cyrillic.catala_en` | 1 | 36 | compiles | 1 pass |  |  |
| `name_resolution/good/greek.catala_en` | 1 | 53 | compiles | 1 pass |  |  |
| `name_resolution/good/keywords.catala_en` | 1 | 190 | compiles | 1 pass |  |  |
| `name_resolution/good/let_in.catala_en` | 1 | 101 | compiles | 2 pass |  |  |
| `name_resolution/good/let_in2.catala_en` | 1 | 174 | compiles | 2 pass |  |  |
| `name_resolution/good/mod_enum.catala_en` | 2 | 24 | compiles |  |  |  |
| `name_resolution/good/mod_sub_enum.catala_en` | 1 | 17 | compiles |  |  |  |
| `name_resolution/good/out_of_order.catala_en` | 1 | 61 | compiles | 1 pass |  |  |
| `name_resolution/good/toplevel_defs.catala_en` | 1 | 417 | compiles | 4 pass |  |  |
| `name_resolution/good/toplevel_defs_simple.catala_en` | 1 | 43 | compiles | 1 pass |  |  |
| `name_resolution/good/unused_let_in.catala_en` | 1 | 82 | compiles | 1 pass |  |  |
| `scope/good/art191_fix_record_name_confusion.catala_en` | 1 | 149 | compiles | 2 pass |  |  |
| `scope/good/dependency_graph_topdef.catala_en` | 1 | 40 | compiles | 2 pass |  |  |
| `scope/good/grand_parent_caller.catala_en` | 1 | 85 | compiles | 3 pass |  |  |
| `scope/good/local_capture_subscope.catala_en` | 1 | 78 | compiles | 3 pass |  |  |
| `scope/good/out_sub_scope.catala_en` | 1 | 45 | compiles | 1 pass |  |  |
| `scope/good/scope_call.catala_en` | 1 | 52 | compiles | 1 pass |  |  |
| `scope/good/scope_call2.catala_en` | 1 | 84 | compiles | 2 pass |  |  |
| `scope/good/scope_call3.catala_en` | 1 | 199 | compiles | 2 pass |  |  |
| `scope/good/scope_call4.catala_en` | 1 | 149 | compiles | 2 pass |  |  |
| `scope/good/scope_struct.catala_en` | 1 | 56 | compiles | 1 pass |  |  |
| `scope/good/simple.catala_en` | 1 | 45 | compiles | 1 pass |  |  |
| `scope/good/sub_scope.catala_en` | 1 | 70 | compiles | 2 pass |  |  |
| `scope/good/sub_sub_scope.catala_en` | 1 | 166 | compiles | 3 pass |  |  |
| `scope/good/subscope_function_arg_not_defined.catala_en` | 1 | 54 | compiles | 2 pass |  |  |
| `scope/good/subscope_function_arg_not_defined2.catala_en` | 1 | 51 | compiles | 1 pass |  |  |
| `struct/good/ambiguous_fields.catala_en` | 1 | 67 | compiles | 1 pass |  |  |
| `struct/good/nested3.catala_en` | 1 | 99 | compiles | 2 pass |  |  |
| `struct/good/same_name_fields.catala_en` | 1 | 70 | compile error | 1 not run |  | line 22: no field `Foo` on type `Foo` — `definition y equals x.Foo.f` |
| `struct/good/simple.catala_en` | 1 | 54 | compiles | 1 pass |  |  |
| `struct/good/struct_update.catala_en` | 1 | 85 | compile error | 1 not run | `struct-replace` | line 28: expected `declaration` or `scope` — `definition s1 equals s0 but replace { -- fld1: 99 }` |
| `trace/good/bit_of_everything.catala_en` | 1 | 292 | compile error | 1 not run | `optional` | line 21: The name of this constructor has not been defined before (it's probably a typographical error). — `-- Absent : false` |
| `trace/good/exceptions.catala_en` | 1 | 119 | compiles | 1 pass |  |  |
| `trace/good/funcall.catala_en` | 1 | 75 | compiles | 1 pass |  |  |
| `trace/good/let_in.catala_en` | 1 | 25 | compiles | 1 pass |  |  |
| `trace/good/matching.catala_en` | 1 | 92 | compiles | 1 pass |  |  |
| `trace/good/scopecall.catala_en` | 1 | 108 | compiles | 1 pass |  |  |
| `trace/good/var_context.catala_en` | 1 | 464 | compiles | 2 pass |  |  |
| `tuples/good/letin.catala_en` | 1 | 31 | compiles |  |  |  |
| `tuples/good/tuples.catala_en` | 1 | 102 | compiles | 1 pass |  |  |
| `tuples/good/tuplists.catala_en` | 1 | 209 | compiles | 1 pass |  |  |
| `typing/good/abstract.catala_en` | 1 | 30 | compile error |  | `external-module` | line 11: cannot find type `Dictionnary` in this scope — `context output foo content list of Dictionnary` |
| `typing/good/common.catala_en` | 1 | 91 | compile error |  |  | line 19: `z` is declared in scope `S` but never defined, so computing the scope would always fail — `output z content list of Structure` |
| `typing/good/option.catala_en` | 1 | 78 | compile error | 2 not run | `optional`, `polymorphic` | line 9: expected `declaration` or `scope` — `output o content optional of (integer, money)` |
| `typing/good/overload.catala_en` | 1 | 94 | compiles | 1 pass |  |  |
| `typing/good/poly_letin.catala_en` | 1 | 49 | compile error |  | `polymorphic` | line 7: expected a type, found the keyword `anything` — `declaration identity content anything of type a` |
| `typing/good/polymorphism.catala_en` | 1 | 162 | compile error |  | `polymorphic` | line 7: expected a type, found the keyword `anything` — `declaration empty content list of anything of type t depends on x content intege` |
| `typing/good/type_tokens.catala_fr` | 1 | 32 | compiles |  |  |  |
| `typing/good/var_loop.catala_en` | 1 | 42 | compile error |  | `polymorphic` | line 11: expected a type, found the keyword `anything` — `content list of (integer, anything of type t)` |
| `variable_state/good/exceptions_on_state.catala_en` | 1 | 72 | compile error |  | `state` | line 12: expected `declaration` or `scope` — `state bar` |
| `variable_state/good/simple.catala_en` | 1 | 48 | compile error | 1 not run | `state` | line 12: expected `declaration` or `scope` — `state bar` |
| `variable_state/good/state_access.catala_en` | 1 | 46 | compile error | 1 not run | `state` | line 12: expected `declaration` or `scope` — `state s1` |
| `variable_state/good/state_ignores_previous.catala_en` | 1 | 44 | compile error | 1 not run | `state` | line 9: expected `declaration` or `scope` — `state s1` |
| `variable_state/good/subscope.catala_en` | 1 | 81 | compile error | 2 not run | `state` | line 12: expected `declaration` or `scope` — `state bar` |
