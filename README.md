# Rustala

Catala-style rules written inside Rust, and readable by a Catala programmer.

```rust
rustala! {
  /// ## Article 3
  /// If the individual is in charge of 2 or more children, then the
  /// fixed percentage mentioned at article 2 is equal to 20%.
  scope IncomeTaxComputation:
    exception article_2
    definition fixed_percentage
      under condition individual.number_of_children >= 2
      consequence equals 20%
}
```

## Pipeline

```
.catala_en ──transpiler──▶ Rustala (rustala! macro) ──expand──▶ Rust using rustala-runtime
```

People read the generated Rustala, so its syntax follows Catala's
construct for construct.

## Layout

| Path | What | Status |
|---|---|---|
| `crates/rustala-runtime` | Default logic (exceptions, conflicts) and the `integer`, `decimal`, `money` types | Works, tested |
| `crates/rustala-macros` | The `rustala!` macro: parser, compile-time checks, code generation | Works for the subset below |
| `crates/rustala` | Crate that users depend on: re-exports the runtime and the macro | |
| `crates/rustala/tests/income_tax.rs` | Catala tutorial's income tax example | Passing |
| `crates/rustala/tests/semantics.rs` | Exceptions, nested exceptions, conflicts, evaluation order, literals | Passing |
| `crates/rustala/tests/catala_conformance.rs` | Catala's own `tests/exception`, `tests/default`, `tests/enum`, `tests/arithmetic`, `tests/dec` and `tests/money` programs, ported (some of them) | Passing |
| `crates/rustala/tests/compile_fail/` | Programs the macro must reject, with expected errors (`catala_*` are ported from Catala) | Passing |
| `transpiler/` | Catala → Rustala, planned as an OCaml backend plugin for Catala | Not started |

## What `rustala!` supports

- `declaration structure` with `data` fields
- `declaration enumeration` with `-- Case` and `-- Case content <type>` cases
- `declaration scope` with `input`, `internal`, `output`, `context` and
  `context output` variables, declared with `content <type>` or `condition`
- Types `integer`, `decimal`, `money`, `boolean`, tuples such as `(money, integer)`,
  and declared structures and enumerations
- `scope` blocks, several per scope, with `label`, `exception <label>`,
  `exception` alone (an exception to the variable's only unlabelled definition),
  `definition x equals e`, `definition x under condition c consequence equals e`
  and `rule x [under condition c consequence] [not] fulfilled`
- Expressions: `+ - * /`, `= != < <= > >=`, `and or not`, `if then else`,
  field access, and literals such as `2`, `0.5`, `30%`, `$20,000.50`, `true`
- Enumerations: constructors `Case`, `Enum.Case`, `Case content e`;
  `match e with pattern -- Case content x : ... -- A or B : ... -- anything : ...`;
  `e with pattern Case content x and <condition on x>`, also with `(A or B)`;
  `impossible`; tuples `(a, b)` and `t.1`

It generates `struct ScopeIn`, `struct ScopeOut` and `fn scope(&ScopeIn) -> Result<ScopeOut, Error>`.
`ScopeIn` holds the inputs, and each `context` variable as an `Option`: `Some`
overrides the scope's definitions, `None` uses them.
An enumeration becomes a Rust `enum` whose cases hold their content as one
value: `-- Two content (money, integer)` is `Two((Money, Integer))`.
Reaching `impossible` returns `Error::Impossible`.

## Semantics

These follow Catala and are checked against Catala's own tests
(`tests/catala_conformance.rs`):

- Labels belong to one variable; the same label name can be used on several variables.
- Definitions in the same group whose consequences are the same expression do not
  conflict (Catala merges them). Different consequences that apply together conflict.
- A `condition` is false unless a rule applies.
- An internal variable that is never defined and never read is accepted.
- `integer / integer` is an exact `decimal` (`10 / 3` is 10/3, not 3), as are
  `decimal / decimal` and `money / money`.
- Division by zero returns `Error::DivisionByZero` with the line of the division.

Rule for compile-time checks: Rustala may reject at compile time a program that
Catala would always reject when run, but must accept every program Catala runs
successfully. Catala's warnings (such as identical definitions) are not reported,
because a macro cannot emit warnings on stable Rust.

Checked at compile time: unknown scopes, variables and labels; a definition of
an input; an exception to itself, to an unknown label, or `exception` with zero
or several unlabelled definitions; cycles between exceptions and between
variables; an output, or an internal variable that is read, with no definition;
money with more than 2 decimal places; `==`. For enumerations, the checks
Catala makes before running (each tested in `compile_fail/catala_enum_*.rs`):
an enumeration with no cases or a case declared twice; an unknown or ambiguous
constructor; a constructor of one enumeration in a `match` or `with pattern`
on a variable of another; cases from two enumerations in one `match`; a case
matched twice; a missing case without `anything`; `anything` that is not the
last case or is the only one; a pattern binding the wrong number of
variables, the same variable twice, or different variables (or types) in the
alternatives of an or-pattern. Rust's type checker catches type errors
(`integer * decimal`), and the error points at the operator, but the message
names Rust types such as `BigInt`.

Not supported yet: `assertion`, structure literals, lists, `optional`
(`Present`/`Absent`), dates and durations, calling one scope from another,
`decimal of`, `integer of` and other conversions, and attributes such as
`#[error.message = "..."]` on `impossible`.

## Differences from Catala syntax

Everything inside a `rustala!` block is Catala syntax except:

| Catala | Rustala | Why |
|---|---|---|
| Markdown prose and ` ```catala ` fences | `///` and `//!` doc comments | Backticks are not Rust tokens |
| `# comment` | `// comment` | Apostrophes and quotes in comments break Rust's tokenizer |
| `100 €` | to be decided | `€` is not a Rust token |

`$20,000.50` reaches the macro as `$`, `20`, `,`, `000.50`. A comma followed by
exactly three digits is read as a thousands separator, so a list such as
`[$1, 200]` would be misread once lists exist. The tuple `($1, 200)` is
already misread the same way.

## Open questions

- Can one scope be split across several `rustala!` blocks or files? Today a scope's blocks must all be in one `rustala!` call.
- Division by zero panics; Catala reports it as an error.
- `integer` is `BigInt` directly, so type errors mention `BigInt`. A newtype would read better.
- Money rounding: implemented as round to the cent, halves away from zero. Check against the Catala reference.
- Dates and durations: not implemented. Catala's month arithmetic has explicit rounding modes.
- Generated Rustala is meant to be read-only (regenerate, don't edit); CI should check that regenerating gives the same output.

## Build

```bash
cargo test
```
