# Catala programs through catala2rustala

Run on 2026-12-18 with `survey.sh`: catala-examples at `39006e63`, Catala's
`tests/*/good` at `a7142e88`. "Stack" is rustala with the open PRs #10
(assertions), #11 (lists) and #12 (conversions, typed operators) applied
(`claude/project-thread-crxt7b-conversions` at `bb9ce32`).

| Corpus | Programs | Compile on main | Compile on the stack | Catala test scopes run on the stack |
|---|---|---|---|---|
| [catala-examples](https://github.com/CatalaLang/catala-examples) | 59 | 5 | 23 | 38 of 38 pass |
| Catala's `tests/*/good` | 178 | 89 | 130 | 142 of 142 pass |

The table above is from before PRs 13–31. A program is a file no other file includes; a project's tests inline its
module, so the 10 `aides_logement` and 7 `impot_revenu` programs share most
of their code. Every file transpiles; failures are all `rustala!` errors.
Test scopes are the `#[test]` scopes that need no input: each is called and
its assertions must hold (one mutated assertion was checked to fail).

## What blocks catala-examples after the stack

| Feature | Programs | Projects | Notes |
|---|---|---|---|
| `scope S under condition c:` | 23 | 4 | Only blocker of `allocations_familiales` (3 programs); with `Money.max`, all that blocks `us_tax_code` (3) |
| Variable states (`state`) | 23 | 3 | `aides_logement`, `impot_revenu`, `asp` |
| External modules | 16 | 3 | `> Module M external`: functions implemented in OCaml (`dotation_globale_fonctionnement`, `impot_revenu`, `asp/aide_fibre`) |
| `optional` | 10 | 2 | `impot_revenu`, `asp/bcae7` |
| `Decimal.round_by_default` | 10 | 1 | `aides_logement` |
| `Money.max`, `List.first_element`, `Period.*` | 3, 2, 2 | 1 each | |
| `but replace` | 2 | 1 | `asp/fonpeps` |

Freeing the most programs first: external modules (+4,
`dotation_globale_fonctionnement`), scope conditions (+3,
`allocations_familiales`), `Money.max` (+3, `us_tax_code`), `state` (+2), then
`Decimal.round_by_default` (+10, all of `aides_logement`) and `optional`
(+7). With all of them, 36 more would get past the features found here; they
may still hit errors nothing here names.

On main the same list is led by `assertion` (46 programs, the only blocker
of 16), then lists (29) and `Money.sum`, which the stack provides.

## What blocks Catala's tests after the stack

`optional` (15 programs, only blocker of 10), external modules (10),
top-level declarations without `equals` (module interfaces, 10),
polymorphic `anything of type t` (6), `state` (5), external types (3),
`code_location` (2), `but replace` (1), `xor` (1), `Date.day_of_week` (1).

Seven failures name no missing feature:

- `attributes/good/simple`, `typing/good/common`: an output that is never
  defined. Catala accepts it with a warning; `rustala!` rejects it, which
  goes against the README's rule of accepting what Catala runs.
- `name_resolution/good/conflicts`: scope `Assert` and top-level `assert`
  share a Rust name (known).
- `struct/good/same_name_fields`: field access qualified by the structure,
  `x.Foo.f`.
- `array/good/sort`: the standard library's `Period` used unqualified.
- `modules/good/mod_use_context`, `name_resolution/good/ambiguous_constr`:
  inlining modules puts two modules' names in one scope.

## On all open PRs combined

PRs 10–31 restacked into one line (tip: PR 31, scope conditions), merged
with main and this PR, transpiled with `--modules`, every feature above
counted as supported:

| Corpus | Programs | Compile | Catala test scopes |
|---|---|---|---|
| catala-examples | 59 | 28 | 39 of 39 pass |
| Catala's `tests/*/good` | 178 | 162 | 176 of 176 pass |

What still fails, by first error:

| Cause | Examples | Tests |
|---|---|---|
| Constructor wrongly reported ambiguous between a local enumeration and a used module's enumeration of the same name (`SituationObligationScolaire`) | 13 (`aides_logement`, `allocations_familiales`) | 1 |
| External modules: their functions must be written in Rust by hand | 13 (`impot_revenu`, `dotation_globale_fonctionnement`, `asp/aide_fibre`) | 5 |
| Ordering on the standard library's `Period` ("cannot order values of type `Period`") | 5 (`us_tax_code`, `asp/bcae7`) | 2 |
| `optional` type inference ("type annotations needed" on `Absent`) | | 2 |
| `code_location` | | 2 |
| French stdlib type unqualified (`Période`) | | 1 |
| Polymorphic `let` (`poly_letin`: mismatched types) | | 1 |
| External `Text` used in an expression (follows from external modules) | | 2 |

So the next fixes, by programs freed: constructor resolution across
modules (13 examples), external modules for the examples (13, needing Rust
code or stubs), then ordering `Period` (5).

The per-program tables, with each program's first error, are in
[survey/](survey/).
