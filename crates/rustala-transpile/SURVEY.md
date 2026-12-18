# Catala programs through catala2rustala

Run with `survey.sh`: catala-examples at `39006e63`, Catala's `tests/*/good`
at `a7142e88`. A program is a file no other file includes; a project's tests
inline its module, so the 10 `aides_logement` and 8 `impot_revenu` programs
share most of their code. Every file transpiles; failures are all `rustala!`
errors. Test scopes are the `#[test]` scopes that need no input: each is
called and its assertions must hold.

## Main after PRs 10–40 (2026-12-18, `abeb367`)

| Corpus | Programs | Compile | `--modules` | `--modules` + externals | Test scopes run (last column) |
|---|---|---|---|---|---|
| [catala-examples](https://github.com/CatalaLang/catala-examples) | 59 | 28 | 33 | **46** | 86 of 86 pass |
| Catala's `tests/*/good` | 178 | 158 | 165 | **170** | 189 of 189 pass |

"Externals" (`MODULES=1 EXTERNALS=1`) implements Catala's external modules
with the hand-written Rust in [externals/](externals/) instead of the OCaml
that Catala links: `logarithme`, `eligibilite_commune` and `oracles` for the
examples; `prorata_external`, `dictionnary_ext`, `text` and `text_dict` for
the tests. That Rust is a port, not transpiled, so those programs test
`rustala!`'s handling of external modules and of the Catala that uses them,
not the externals themselves. The column without it is what Catala source
alone gives.

Reports: [examples](survey/examples-merged.md), [tests](survey/tests-merged.md),
run as

```bash
SUPPORTED=assertion,list-type,list-aggregate,list-comprehension,list-arg-extremum,optional,state,typed-operators,conversions,struct-replace,xor,polymorphic,external-type,external-module,scope-condition,topdef-signature,code-location,Decimal.round_by_default,Decimal.sum,Duration.sum,List.first_element,Money.max,Money.sum,Period.Period,Period.intersection,Period.is_contained MODULES=1 EXTERNALS=1 crates/rustala-transpile/survey.sh
```

`SUPPORTED` lists what main has, as the survey's own list of the standard
library on main (`STDLIB_ON_MAIN` in `src/features.rs`) predates PRs 10–40.
With it, no failing program uses a feature the survey detects: every failure
left is a bug or a construct it does not detect.

## What fails, with externals

Since the main run above, a field qualified by a scope's name (`x.Scope.f`,
for the scope's output structure) compiles: 8 of the 10 `aides_logement`
programs now do, and catala-examples gives 54 of 59, with 114 of 114 test
scopes passing. What is left, by programs each would unblock. `rustala!` stops at its first error, so a fix
may uncover more behind it, above all in the 28,000-line `aides_logement`.

| Programs | Cause | Programs failing |
|---|---|---|
| 3 | A constructor that two enumerations define, chosen by its expected type (a structure field's type, a match's subject) | `aides_logement` (2: `SituationObligationScolaire` in both `Allocations_familiales` and `Prestations_familiales`), probably `name_resolution/good/ambiguous_constr` (its two enumerations come from a module and its sub-module; not checked against Catala's resolution rules) |
| 3 | French standard library names of `Period`: its fields `début`/`fin`, the type `Période` | `asp/bcae7` (2), `json/good/alltypes_fr` |
| 2 | The transpiler writes `#[json = ...]` as a comment instead of emitting it | `modules/good/text_use`, `text_dict_use` |
| 2 | `code_location` and implicit position arguments: mismatched types | `attributes/good/implicit_pos`, `json/good/locations` |
| 1 | A module's own `Period` does not shadow the standard library's | `us_tax_code/tests/test_section_121` |
| 1 | `let` polymorphism: mismatched types | `typing/good/poly_letin` |
| 1 | A type variable nothing determines (fixed by the experimental PR 41) | `array/good/sort2` |

## History

| When | Corpus | Compile | Reports |
|---|---|---|---|
| Before PR 10 | examples, tests | 5, 89 | [examples](survey/examples-main.md), [tests](survey/tests-main.md) |
| PRs 10–12 | examples, tests | 23, 130 | [examples](survey/examples-stack.md), [tests](survey/tests-stack.md) |
| PRs 10–31, `--modules` | examples, tests | 28, 162 | [examples](survey/examples-all.md), [tests](survey/tests-all.md) |
| Main after PRs 10–40, `--modules` + externals | examples, tests | 46, 170 | [examples](survey/examples-merged.md), [tests](survey/tests-merged.md) |
