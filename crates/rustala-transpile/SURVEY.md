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
for the scope's output structure) compiles (PR 44); an unqualified
constructor is looked up first in the modules a program names in `> Using`,
before those they use (PR 45), so all 10 `aides_logement` programs compile;
and the standard library's French names `Période`, `début` and `fin`, and
`nom_mois` and `année` of `MoisAnnée`, translate when written without their
module (PR 46). The transpiler now emits `#[json = "..."] T` values instead
of commenting them out, and `rustala!` accepts a constructor qualified by
its module only (`Mod_def.Yes`) (PR 47). The transpiler also keeps
`#[implicit_position_argument]` (PR 48). Types a program declares in
`metadata { ... }`, and those in a used module's interface, now hide the
standard library's eponymous types (`Period`), as top-level declarations
already did, so `us_tax_code/tests/test_section_121`
compiles and its 6 test scopes pass. catala-examples gives 59 of 59, with
130 of 130 test scopes passing, and Catala's tests 176 of 178, with 195 of
195.

`typing/good/poly_letin` is in a `good` folder, but Catala rejects it: its
expected output is a type error ("got integer, expected money"), because
Catala types `let x equals e1 in e2` as an application of `e2`'s abstraction
to `e1`, with fresh type variables and no generalisation
(`compiler/shared_ast/typing.ml`, the `EApp { f = (EAbs _, _) as e1; ... }`
case; only top-level definitions are generalised, by `get_ty_quantified`).
`rustala!` rejects it the same way ("expected `Money`, found `BigInt`"; it
was already ported as `compile_fail/catala_typing_poly_letin.rs`). The
survey now reads each program's `catala-test-cli` output and reports a
program whose static command (anything but `interpret` or `test-scope`)
expects a non-zero return code apart from the others, as "compile error, as
in Catala", or "compiles, but Catala rejects it". It does not check that the
two errors are the same. So Catala's tests give 176 of the 177 programs
Catala accepts, and the 1 it rejects is rejected. `attributes/good/implicit_pos` has no assertions, so its pass checks
only that it runs: its `code_location` values name the generated `.rs`
file and positions in it, not in the `.catala_en` file (see
[docs/catala-differences.md](../../docs/catala-differences.md)).
What is left, by programs each would unblock. `rustala!` stops at its first
error, so a fix may uncover more behind it.

| Programs | Cause | Programs failing |
|---|---|---|
| 1 | A type variable nothing determines (fixed by the experimental PR 41) | `array/good/sort2` |

## History

| When | Corpus | Compile | Reports |
|---|---|---|---|
| Before PR 10 | examples, tests | 5, 89 | [examples](survey/examples-main.md), [tests](survey/tests-main.md) |
| PRs 10–12 | examples, tests | 23, 130 | [examples](survey/examples-stack.md), [tests](survey/tests-stack.md) |
| PRs 10–31, `--modules` | examples, tests | 28, 162 | [examples](survey/examples-all.md), [tests](survey/tests-all.md) |
| Main after PRs 10–40, `--modules` + externals | examples, tests | 46, 170 | [examples](survey/examples-merged.md), [tests](survey/tests-merged.md) |
