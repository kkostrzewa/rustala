# Catala's tests/*/good on main (a7142e887b2e3d72ea75768249263248944abc54)

178 programs: 89 compile, 89 fail to compile, 0 fail to transpile.

Of the programs that compile, 71 have `#[test]` scopes that need no inputs; running their 98 test scopes, 98 pass and 0 fail (an assertion that does not hold, or another error).

## Blocking features

Features found in the code of failing programs that this `rustala` lacks, by the number of failing programs that use them. Many programs share code (the tests of a project inline its module), so the number of projects (top-level directories) is given too. "Only blocker": failing programs for which it is the only such feature.

| Feature | Programs | Projects | Only blocker | What |
|---|---|---|---|---|
| `list-type` | 44 | 9 | 5 | `list of t` types and `[a; b]` literals |
| `list-comprehension` | 25 | 8 | 0 | `map each x among l to e`, `list of x among l such that c`, `exists`, `for all`, `combine`, `sort` |
| `assertion` | 24 | 15 | 15 | `assertion e` |
| `optional` | 15 | 7 | 1 | `optional of t`, `Present`, `Absent` |
| `list-aggregate` | 13 | 4 | 0 | `sum t of l`, `number of l`, `l contains x`, `++`, `maximum of l` / `minimum of l` |
| `external-module` | 10 | 2 | 0 | a module implemented outside Catala (`> Module M external`) |
| `topdef-signature` | 10 | 1 | 4 | a top-level declaration without `equals` (a module interface's signature, or an external function) |
| `conversions` | 7 | 5 | 1 | `round of`, `integer of`, `money of` |
| `polymorphic` | 6 | 3 | 1 | `anything of type t` (polymorphic types) |
| `list-arg-extremum` | 6 | 3 | 0 | `content of x among l such that e is maximum` (argmax/argmin, find) |
| `state` | 5 | 1 | 5 | variable states (`state s`, `definition x state s`) |
| `external-type` | 3 | 1 | 0 | `declaration type T: external` |
| `code-location` | 2 | 2 | 2 | `code_location` (`position`) values |
| `typed-operators` | 2 | 2 | 0 | operators with a type suffix (`+$`, `*!`, `<@`, ...) |
| `struct-replace` | 1 | 1 | 1 | `s but replace { -- f: e }` |
| `xor` | 1 | 1 | 1 | `xor` |
| `Date.Day_of_week` | 1 | 1 | 0 | standard library: `Date.Day_of_week` |
| `Date.day_of_week` | 1 | 1 | 0 | standard library: `Date.day_of_week` |
| `Integer.sum` | 1 | 1 | 0 | standard library: `Integer.sum` |

An order that frees the most programs soonest (as far as the features found tell; a program may still hit an error no feature here explains):

1. `assertion`: 15 more (15 in all)
2. `list-type`: 5 more (20 in all)
3. `list-comprehension`: 10 more (30 in all)
4. `optional`: 9 more (39 in all)
5. `topdef-signature`: 5 more (44 in all)
6. `external-module`: 6 more (50 in all)
7. `state`: 5 more (55 in all)
8. `list-aggregate`: 4 more (59 in all)
9. `conversions`: 5 more (64 in all)
10. `polymorphic`: 4 more (68 in all)
11. `list-arg-extremum`: 5 more (73 in all)
12. `external-type`: 3 more (76 in all)
13. `code-location`: 2 more (78 in all)
14. `typed-operators`: 2 more (80 in all)
15. `Integer.sum`: 1 more (81 in all)
16. `struct-replace`: 1 more (82 in all)
17. `xor`: 1 more (83 in all)
18. `Date.day_of_week`: 1 more (84 in all)

5 failing programs use none of these features; see their first errors below.

## Programs

| Program | Files | Rust lines | Result | Catala tests | Unsupported features | First error |
|---|---|---|---|---|---|---|
| `arithmetic/good/priorities.catala_en` | 1 | 51 | compile error | 1 not run | `assertion` | line 20: `assertion` is not supported yet — `assertion v = 3` |
| `arithmetic/good/rounding.catala_en` | 1 | 71 | compile error | 1 not run | `assertion`, `conversions`, `typed-operators` | line 11: `assertion` is not supported yet — `assertion (money of -0.015 = -$$0.02)` |
| `arithmetic/good/trivial.catala_en` | 1 | 41 | compiles | 1 pass |  |  |
| `array/good/aggregation.catala_en` | 1 | 109 | compile error | 2 not run | `conversions`, `list-aggregate`, `list-comprehension`, `list-type` | line 11: expected `declaration` or `scope` — `output x content list of money` |
| `array/good/aggregation_2.catala_en` | 1 | 94 | compile error | 2 not run | `list-aggregate`, `list-arg-extremum`, `list-type` | line 15: expected `declaration` or `scope` — `context output x content list of S` |
| `array/good/aggregation_3.catala_en` | 1 | 189 | compile error | 1 not run | `Integer.sum`, `assertion`, `conversions`, `list-aggregate`, `list-arg-extremum`, `list-comprehension`, `list-type` | line 14: `assertion` is not supported yet — `assertion (map each i among [1; 2; 3] to (i + 2))  = [3; 4; 5]` |
| `array/good/aggregation_4.catala_en` | 1 | 177 | compile error |  | `list-aggregate`, `list-comprehension`, `list-type` | line 16: expected `declaration` or `scope` — `input property_ownage content list of Period` |
| `array/good/arg_extremum.catala_en` | 1 | 116 | compile error | 2 not run | `list-aggregate`, `list-arg-extremum`, `list-type`, `polymorphic` | line 15: expected `declaration` or `scope` — `context output x content list of S` |
| `array/good/big.catala_en` | 1 | 656 | compile error | 1 not run | `list-type` | line 11: expected `declaration` or `scope` — `output a content list of integer` |
| `array/good/concatenation.catala_en` | 1 | 64 | compile error | 1 not run | `list-aggregate`, `list-type` | line 11: expected `declaration` or `scope` — `output x content list of integer` |
| `array/good/exists.catala_en` | 1 | 44 | compile error | 1 not run | `list-comprehension`, `list-type` | line 9: expected `declaration` or `scope` — `internal pixels content list of (integer, money)` |
| `array/good/filter.catala_en` | 1 | 66 | compile error | 2 not run | `list-comprehension`, `list-type` | line 11: expected `declaration` or `scope` — `output x content list of money` |
| `array/good/filter_map.catala_en` | 1 | 73 | compile error | 2 not run | `list-comprehension`, `list-type` | line 11: expected `declaration` or `scope` — `output x content list of money` |
| `array/good/find.catala_en` | 1 | 65 | compile error | 1 not run | `list-type`, `optional` | line 7: expected `equals` — `declaration lst content list of (money, decimal) equals [` |
| `array/good/fold.catala_en` | 1 | 171 | compile error | 2 not run | `list-aggregate`, `list-comprehension`, `list-type` | line 11: expected `declaration` or `scope` — `output x content list of money` |
| `array/good/map.catala_en` | 1 | 50 | compile error | 1 not run | `list-comprehension`, `list-type` | line 11: expected `declaration` or `scope` — `output x content list of money` |
| `array/good/omit_empty.catala_en` | 1 | 67 | compile error | 2 not run | `list-aggregate`, `list-arg-extremum`, `list-comprehension`, `list-type` | line 15: expected `declaration` or `scope` — `context output x content list of S` |
| `array/good/simple.catala_en` | 1 | 72 | compile error | 2 not run | `list-aggregate`, `list-comprehension`, `list-type` | line 11: expected `declaration` or `scope` — `output x content list of integer` |
| `array/good/simpler.catala_en` | 1 | 48 | compile error | 1 not run | `list-comprehension`, `list-type` | line 11: expected `declaration` or `scope` — `output x content list of integer` |
| `array/good/simplest.catala_en` | 1 | 45 | compile error | 1 not run | `list-type` | line 11: expected `declaration` or `scope` — `output x content list of integer` |
| `array/good/sort.catala_en` | 1 | 537 | compile error | 5 not run | `list-comprehension`, `list-type` | line 7: expected `equals` — `declaration l1 content list of (Period, integer) equals` |
| `array/good/sort2.catala_en` | 1 | 77 | compile error | 1 not run | `list-comprehension`, `list-type`, `optional` | line 12: expected `declaration` or `scope` — `output o1 content list of (optional of money, integer)` |
| `assertions/good/ignored.catala_en` | 1 | 45 | compile error |  | `assertion` | line 12: `assertion` is not supported yet — `assertion w < 6` |
| `assertions/good/inline.catala_en` | 1 | 35 | compile error | 1 not run | `assertion` | line 14: expected `declaration` or `scope` — `assertion a = 3 in` |
| `assertions/good/simple.catala_en` | 1 | 32 | compile error | 1 not run | `assertion` | line 13: `assertion` is not supported yet — `assertion w = 6` |
| `attributes/good/debug_print.catala_en` | 1 | 74 | compiles | 1 pass |  |  |
| `attributes/good/implicit_pos.catala_en` | 1 | 61 | compile error | 1 not run | `code-location` | line 41: expected a variable name — `let (xx, pos) equals explicit_pos of pos44 in` |
| `attributes/good/java_doc.catala_en` | 1 | 339 | compiles |  |  |  |
| `attributes/good/parser_conflict.catala_en` | 1 | 84 | compiles | 1 pass |  |  |
| `attributes/good/simple.catala_en` | 1 | 177 | compile error |  |  | line 20: `x` is declared in scope `S` but never defined, so computing the scope would always fail — `output x content money` |
| `bool/good/test_bool.catala_en` | 1 | 88 | compiles | 1 pass |  |  |
| `bool/good/test_precedence.catala_en` | 1 | 41 | compiles | 1 pass |  |  |
| `bool/good/test_xor.catala_en` | 1 | 50 | compile error | 1 not run | `xor` | line 17: expected `declaration` or `scope` — `definition t_xor_t equals true xor true` |
| `date/good/durations.catala_en` | 1 | 66 | compiles | 1 pass |  |  |
| `date/good/jour_de_la_semaine.catala_fr` | 1 | 43 | compile error | 1 not run | `Date.Day_of_week`, `Date.day_of_week` | line 11: expected `declaration` or `scope` — `output lundi content Date.Day_of_week` |
| `date/good/lib_use_en.catala_en` | 1 | 49 | compiles | 1 pass |  |  |
| `date/good/rounding_option_en.catala_en` | 1 | 54 | compile error | 1 not run | `assertion` | line 16: `assertion` is not supported yet — `assertion \|2018-05-31\| - 1 month = \|2018-05-01\|` |
| `date/good/rounding_option_fr.catala_fr` | 1 | 53 | compile error | 1 not run | `assertion` | line 25: `assertion` is not supported yet — `assertion r` |
| `date/good/simple.catala_en` | 1 | 50 | compiles | 1 pass |  |  |
| `dec/good/infinite_precision.catala_en` | 1 | 50 | compiles | 1 pass |  |  |
| `dec/good/rounding.catala_en` | 1 | 50 | compile error | 1 not run | `conversions` | line 19: unknown variable `round` — `definition x1 equals round of x` |
| `dec/good/simple.catala_en` | 1 | 50 | compiles | 1 pass |  |  |
| `dec/good/zero_after_comma.catala_en` | 1 | 45 | compile error | 1 not run | `assertion` | line 17: `assertion` is not supported yet — `assertion y = 1.04` |
| `default/good/multiple_definitions.catala_en` | 1 | 71 | compiles | 1 pass |  |  |
| `default/good/no_conflict.catala_en` | 1 | 42 | compiles |  |  |  |
| `default/good/undef_internal.catala_en` | 1 | 60 | compiles | 1 pass |  |  |
| `enum/good/disambiguated_cases.catala_en` | 1 | 56 | compiles | 1 pass |  |  |
| `enum/good/impossible.catala_en` | 1 | 50 | compiles | 1 pass |  |  |
| `enum/good/match_params.catala_en` | 1 | 210 | compile error | 4 not run | `conversions`, `list-type`, `optional` | line 55: expected `declaration` or `scope` — `output o1 content list of boolean` |
| `enum/good/or_pattern.catala_en` | 1 | 101 | compile error | 1 not run | `conversions`, `list-comprehension`, `list-type` | line 20: expected `declaration` or `scope` — `internal values content list of E` |
| `enum/good/or_pattern_fr.catala_fr` | 1 | 59 | compile error | 1 not run | `list-comprehension`, `list-type` | line 17: expected `declaration` or `scope` — `internal valeurs content list of E` |
| `enum/good/quick_pattern_check.catala_en` | 1 | 51 | compiles | 1 pass |  |  |
| `enum/good/simple.catala_en` | 1 | 50 | compiles | 1 pass |  |  |
| `enum/good/wildcard.catala_en` | 1 | 80 | compiles | 2 pass |  |  |
| `exception/good/context_with_default.catala_en` | 1 | 52 | compile error | 2 not run | `assertion` | line 21: `assertion` is not supported yet — `assertion foo.x` |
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
| `func/good/closure_conversion2.catala_en` | 1 | 91 | compile error | 1 not run | `list-aggregate`, `list-comprehension`, `list-type`, `polymorphic` | line 10: expected `equals` — `content list of (integer, anything of type t)` |
| `func/good/closure_conversion_reduce.catala_en` | 1 | 97 | compile error |  | `list-aggregate`, `list-arg-extremum`, `list-type` | line 12: expected `declaration` or `scope` — `input x content list of integer` |
| `func/good/closure_return.catala_en` | 1 | 51 | compiles |  |  |  |
| `func/good/closure_through_scope.catala_en` | 1 | 66 | compiles | 1 pass |  |  |
| `func/good/context_func.catala_en` | 1 | 117 | compiles | 1 pass |  |  |
| `func/good/func.catala_en` | 1 | 54 | compiles | 1 pass |  |  |
| `func/good/param_consistency.catala_en` | 1 | 98 | compiles | 3 pass |  |  |
| `func/good/scope_call_func_struct_closure.catala_en` | 1 | 182 | compiles | 1 pass |  |  |
| `introspection/good/cmp.catala_en` | 1 | 246 | compile error | 5 not run | `assertion`, `list-comprehension`, `list-type`, `optional` | line 14: expected `declaration` or `scope` — `output x content list of boolean` |
| `introspection/good/eq.catala_en` | 1 | 285 | compile error | 5 not run | `assertion`, `list-comprehension`, `list-type`, `optional` | line 14: expected `declaration` or `scope` — `output x content list of boolean` |
| `io/good/all_io.catala_en` | 1 | 67 | compiles |  |  |  |
| `io/good/condition_only_input.catala_en` | 1 | 62 | compile error | 1 not run | `assertion` | line 21: `assertion` is not supported yet — `assertion a.y = 1` |
| `io/good/subscope.catala_en` | 1 | 67 | compile error | 1 not run | `assertion` | line 26: `assertion` is not supported yet — `assertion a.c = 3` |
| `json/good/alltypes_en.catala_en` | 1 | 52 | compile error | 1 not run | `list-type`, `optional` | line 18: expected `declaration` or `scope` — `data f_ê content list of Tenûm` |
| `json/good/alltypes_fr.catala_fr` | 1 | 50 | compile error | 1 not run | `list-type`, `optional` | line 18: expected `declaration` or `scope` — `data f_ê content list of Tenûm` |
| `json/good/dates.catala_en` | 1 | 53 | compiles |  |  |  |
| `json/good/enums.catala_en` | 1 | 132 | compiles |  |  |  |
| `json/good/locations.catala_en` | 1 | 31 | compile error |  | `code-location` | line 20: this function takes 2 argument(s) but is given 1 — `definition r equals f of 3` |
| `json/good/more_optionals.catala_en` | 1 | 49 | compile error |  | `list-type`, `optional` | line 8: expected `declaration` or `scope` — `data share content optional of decimal` |
| `json/good/nested.catala_en` | 1 | 154 | compiles |  |  |  |
| `json/good/optionals.catala_en` | 1 | 36 | compile error |  | `optional` | line 9: expected `declaration` or `scope` — `input y content optional of boolean` |
| `json/good/simple.catala_en` | 1 | 56 | compiles |  |  |  |
| `json/good/tuples.catala_en` | 1 | 24 | compiles |  |  |  |
| `metadata/good/test_markup_refactoring.catala_en` | 1 | 69 | compiles | 2 pass |  |  |
| `modules/good/bool.catala_en` | 1 | 31 | compiles |  |  |  |
| `modules/good/dictionnary_ext.catala_en` | 1 | 27 | compile error |  | `external-module`, `external-type`, `optional`, `topdef-signature` | line 10: expected `content` — `declaration type Dictionnary: external` |
| `modules/good/dictionnary_use.catala_en` | 1 | 42 | compile error | 1 not run | `external-module`, `list-comprehension`, `list-type`, `optional` | line 13: expected `,` or `)` — `output o content (optional of money, optional of money, optional of money)` |
| `modules/good/external_use.catala_en` | 1 | 74 | compile error | 1 not run | `assertion`, `conversions`, `external-module`, `list-aggregate`, `list-type` | line 11: expected `declaration` or `scope` — `internal weights content list of money` |
| `modules/good/mod_def.catala_en` | 1 | 222 | compile error | 1 not run | `topdef-signature` | line 32: expected `equals` — `///` |
| `modules/good/mod_def2.catala_en` | 1 | 33 | compile error |  | `list-type` | line 14: expected `declaration` or `scope` — `output x content list of Si` |
| `modules/good/mod_def_context.catala_en` | 1 | 195 | compiles | 3 pass |  |  |
| `modules/good/mod_middle.catala_en` | 2 | 256 | compile error | 1 not run | `topdef-signature` | line 32: expected `equals` — `///` |
| `modules/good/mod_use2.catala_en` | 4 | 370 | compile error | 3 not run | `assertion`, `topdef-signature` | line 32: expected `equals` — `///` |
| `modules/good/mod_use3.catala_en` | 3 | 302 | compile error | 2 not run | `topdef-signature` | line 32: expected `equals` — `///` |
| `modules/good/mod_use4.catala_en` | 2 | 65 | compile error | 1 not run | `list-type` | line 14: expected `declaration` or `scope` — `output x content list of Si` |
| `modules/good/mod_use_context.catala_en` | 2 | 336 | compile error | 6 not run |  | line 184: `third` is declared twice — `declaration third content decimal` |
| `modules/good/prorata_external.catala_en` | 1 | 26 | compile error |  | `external-module`, `list-type`, `topdef-signature` | line 13: expected `equals` — `declaration prorata content list of money` |
| `modules/good/prorata_syntax.catala_en` | 1 | 89 | compile error | 1 not run | `external-module`, `list-comprehension`, `list-type` | line 18: expected `equals` — `declaration individual_tax_amount content list of HouseholdMemberTaxed` |
| `modules/good/spaced dir/spaced_mod.catala_en` | 1 | 21 | compiles |  |  |  |
| `modules/good/spaced dir/spaced_use.catala_en` | 2 | 43 | compiles | 1 pass |  |  |
| `modules/good/test_case_bool.catala_en` | 2 | 61 | compiles |  |  |  |
| `modules/good/text.catala_en` | 1 | 23 | compile error |  | `external-module`, `external-type`, `topdef-signature` | line 12: expected `content` — `declaration type Text: external` |
| `modules/good/text_dict.catala_en` | 2 | 241 | compile error | 1 not run | `external-module`, `external-type`, `optional`, `topdef-signature` | line 32: expected `equals` — `///` |
| `modules/good/text_dict_use.catala_en` | 2 | 255 | compile error | 2 not run | `external-module`, `list-comprehension`, `list-type`, `optional`, `topdef-signature` | line 32: expected `equals` — `///` |
| `modules/good/text_use.catala_en` | 1 | 56 | compile error | 2 not run | `assertion`, `external-module` | line 39: `assertion` is not supported yet — `assertion n1 = n2` |
| `modules/good/topdef_private_signature.catala_en` | 1 | 65 | compile error |  | `topdef-signature` | line 11: expected `equals` — `///` |
| `modules/good/using_çedille.catala_fr` | 2 | 33 | compiles | 1 pass |  |  |
| `modules/good/utf_çédille.catala_fr` | 1 | 19 | compiles |  |  |  |
| `money/good/literal_parsing.catala_en` | 1 | 46 | compile error | 1 not run | `assertion` | line 18: `assertion` is not supported yet — `assertion x = -y` |
| `money/good/literal_parsing_fr.catala_fr` | 1 | 46 | compile error | 1 not run | `assertion` | line 18: `assertion` is not supported yet — `assertion x = -y` |
| `money/good/simple.catala_en` | 1 | 47 | compiles | 1 pass |  |  |
| `monomorphisation/good/context_var.catala_en` | 1 | 96 | compiles | 2 pass |  |  |
| `name_resolution/good/ambiguous_constr.catala_en` | 3 | 47 | compile error | 1 not run |  | line 30: This constructor name is ambiguous, it can belong to Mod_sub_enum or Mod_Enum. Disambiguate it by prefixing it with the enum name. — `-- A : 3` |
| `name_resolution/good/conflicts.catala_en` | 1 | 319 | compile error | 1 not run | `list-comprehension`, `list-type` | line 28: expected `in` — `let assert equals map each x among [0] to (x+1) in false` |
| `name_resolution/good/conflicts-module.catala_en` | 1 | 311 | compile error |  | `list-comprehension`, `list-type` | line 146: expected `consequence` — `rule scoppe under condition for all x among [ 5; 6; 7 ] we have x > 2` |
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
| `name_resolution/good/unused_let_in.catala_en` | 1 | 82 | compile error | 1 not run | `assertion` | line 30: expected a variable name — `let (kept, dropped) equals (1, 2) in` |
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
| `scope/good/subscope_function_arg_not_defined2.catala_en` | 1 | 51 | compile error | 1 not run | `assertion` | line 24: `assertion` is not supported yet — `assertion callee.output_v` |
| `struct/good/ambiguous_fields.catala_en` | 1 | 67 | compiles | 1 pass |  |  |
| `struct/good/nested3.catala_en` | 1 | 99 | compiles | 2 pass |  |  |
| `struct/good/same_name_fields.catala_en` | 1 | 70 | compile error | 1 not run |  | line 22: no field `Foo` on type `Foo` — `definition y equals x.Foo.f` |
| `struct/good/simple.catala_en` | 1 | 54 | compiles | 1 pass |  |  |
| `struct/good/struct_update.catala_en` | 1 | 85 | compile error | 1 not run | `struct-replace` | line 28: expected `declaration` or `scope` — `definition s1 equals s0 but replace { -- fld1: 99 }` |
| `trace/good/bit_of_everything.catala_en` | 1 | 292 | compile error | 1 not run | `assertion`, `optional` | line 58: `assertion` is not supported yet — `assertion 42 = 42` |
| `trace/good/exceptions.catala_en` | 1 | 119 | compiles | 1 pass |  |  |
| `trace/good/funcall.catala_en` | 1 | 75 | compiles | 1 pass |  |  |
| `trace/good/let_in.catala_en` | 1 | 25 | compile error | 1 not run |  | line 14: expected a variable name — `let (y, z, a, b) equals (1, 2, 3, 4) in` |
| `trace/good/matching.catala_en` | 1 | 92 | compiles | 1 pass |  |  |
| `trace/good/scopecall.catala_en` | 1 | 108 | compiles | 1 pass |  |  |
| `trace/good/var_context.catala_en` | 1 | 464 | compiles | 2 pass |  |  |
| `tuples/good/letin.catala_en` | 1 | 31 | compiles |  |  |  |
| `tuples/good/tuples.catala_en` | 1 | 102 | compile error | 1 not run | `assertion` | line 26: expected a variable name — `let (b, w) equals str1.x1 in` |
| `tuples/good/tuplists.catala_en` | 1 | 209 | compile error | 1 not run | `list-comprehension`, `list-type` | line 9: expected `equals` — `declaration lis1 content list of decimal equals` |
| `typing/good/abstract.catala_en` | 1 | 30 | compile error |  | `external-module`, `list-type` | line 11: expected `declaration` or `scope` — `context output foo content list of Dictionnary` |
| `typing/good/common.catala_en` | 1 | 91 | compile error |  | `list-type` | line 19: expected `declaration` or `scope` — `output z content list of Structure` |
| `typing/good/option.catala_en` | 1 | 78 | compile error | 2 not run | `list-type`, `optional`, `polymorphic` | line 9: expected `declaration` or `scope` — `output o content optional of (integer, money)` |
| `typing/good/overload.catala_en` | 1 | 94 | compile error | 1 not run | `assertion`, `typed-operators` | line 50: `assertion` is not supported yet — `assertion o_i = -i1 +! i2 -! i1 *! i2 *! (i1 +! i2)` |
| `typing/good/poly_letin.catala_en` | 1 | 49 | compile error |  | `polymorphic` | line 7: expected a type, found the keyword `anything` — `declaration identity content anything of type a` |
| `typing/good/polymorphism.catala_en` | 1 | 162 | compile error |  | `list-aggregate`, `list-arg-extremum`, `list-type`, `polymorphic` | line 7: expected `equals` — `declaration empty content list of anything of type t depends on x content intege` |
| `typing/good/type_tokens.catala_fr` | 1 | 32 | compiles |  |  |  |
| `typing/good/var_loop.catala_en` | 1 | 42 | compile error |  | `list-comprehension`, `list-type`, `polymorphic` | line 11: expected `equals` — `content list of (integer, anything of type t)` |
| `variable_state/good/exceptions_on_state.catala_en` | 1 | 72 | compile error |  | `state` | line 12: expected `declaration` or `scope` — `state bar` |
| `variable_state/good/simple.catala_en` | 1 | 48 | compile error | 1 not run | `state` | line 12: expected `declaration` or `scope` — `state bar` |
| `variable_state/good/state_access.catala_en` | 1 | 46 | compile error | 1 not run | `state` | line 12: expected `declaration` or `scope` — `state s1` |
| `variable_state/good/state_ignores_previous.catala_en` | 1 | 44 | compile error | 1 not run | `state` | line 9: expected `declaration` or `scope` — `state s1` |
| `variable_state/good/subscope.catala_en` | 1 | 81 | compile error | 2 not run | `state` | line 12: expected `declaration` or `scope` — `state bar` |
