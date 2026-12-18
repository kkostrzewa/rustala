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
| `crates/rustala/tests/compile_fail/` | Programs the macro must reject, with expected errors | Passing |
| `transpiler/` | Catala → Rustala, planned as an OCaml backend plugin for Catala | Not started |

## What `rustala!` supports

- `declaration structure` with `data` fields
- `declaration scope` with `input`, `internal` and `output` variables
- Types `integer`, `decimal`, `money`, `boolean` and declared structures
- `scope` blocks, several per scope, with `label`, `exception`,
  `definition x equals e` and `definition x under condition c consequence equals e`
- Expressions: `+ - * /`, `= != < <= > >=`, `and or not`, `if then else`,
  field access, and literals such as `2`, `0.5`, `30%`, `$20,000.50`, `true`

It generates `struct ScopeIn`, `struct ScopeOut` and `fn scope(&ScopeIn) -> Result<ScopeOut, Error>`.

Checked at compile time: unknown scopes, variables and labels; a definition of
an input; an output or internal variable with no definition; a label on two
variables; cycles between exceptions and between variables; money with more
than 2 decimal places; `==`. Rust's type checker catches type errors
(`integer * decimal`), and the error points at the operator, but the message
names Rust types such as `BigInt`.

Not supported yet: `context` variables, `rule`, `assertion`, enumerations
and `match`, lists, dates and durations, calling one scope from another,
`decimal of` and other conversions.

## Differences from Catala syntax

Everything inside a `rustala!` block is Catala syntax except:

| Catala | Rustala | Why |
|---|---|---|
| Markdown prose and ` ```catala ` fences | `///` and `//!` doc comments | Backticks are not Rust tokens |
| `# comment` | `// comment` | Apostrophes and quotes in comments break Rust's tokenizer |
| `100 €` | to be decided | `€` is not a Rust token |

`$20,000.50` reaches the macro as `$`, `20`, `,`, `000.50`. A comma followed by
exactly three digits is read as a thousands separator, so a list such as
`[$1, 200]` would be misread once lists exist.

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
