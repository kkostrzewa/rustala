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
| `crates/rustala-macros` | The `rustala!` macro | Placeholder: accepts any tokens, generates nothing |
| `crates/rustala` | Crate that users depend on: re-exports the runtime and the macro | |
| `crates/rustala/tests/income_tax.rs` | First example, with the expected macro output written by hand | Passing |
| `transpiler/` | Catala → Rustala, planned as an OCaml backend plugin for Catala | Not started |

## Differences from Catala syntax

Everything inside a `rustala!` block is Catala syntax except:

| Catala | Rustala | Why |
|---|---|---|
| Markdown prose and ` ```catala ` fences | `///` and `//!` doc comments | Backticks are not Rust tokens |
| `# comment` | `// comment` | Apostrophes and quotes in comments break Rust's tokenizer |
| `100 €` | to be decided | `€` is not a Rust token |

## Open questions

- Can one scope be split across several `rustala!` blocks or files? (Catala allows it across a file.)
- Money rounding: implemented as round to the cent, halves away from zero. Check against the Catala reference.
- Dates and durations: not implemented. Catala's month arithmetic has explicit rounding modes.
- Generated Rustala is meant to be read-only (regenerate, don't edit); CI should check that regenerating gives the same output.

## Build

```bash
cargo test
```
