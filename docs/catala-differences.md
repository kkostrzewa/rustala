# How Rustala differs from Catala

Every known way Rustala behaves differently from
[Catala](https://github.com/CatalaLang/catala). "Catala" means the compiler
at commit `a7142e88`, whose own tests Rustala is checked against
(`crates/rustala/tests/catala_conformance.rs` and
`crates/rustala/tests/compile_fail/catala_*.rs`).

The rule Rustala follows ([#2](https://github.com/kkostrzewa/rustala/pull/2)):
**Rustala may reject at compile time a program that Catala would always
reject when run, but it must accept every program Catala runs.** Breaks of
this rule are listed under [Programs Catala runs and Rustala
rejects](#programs-catala-runs-and-rustala-rejects).

Status as of 2026-12-18. PRs #2–#9 are merged into `main`. Everything
from #10 on is open, in stacks. An entry marked *(open)* describes
behaviour once that PR merges.

## Programs Catala runs and Rustala rejects

These break the rule above. Each is narrow, and each is documented where it
happens.

| Program | Why Rustala rejects it | Where |
|---|---|---|
| A value whose type nothing determines, such as `[]` passed to a polymorphic sort key | Rust must choose a concrete type for every value, and Catala doesn't need to | [#13](https://github.com/kkostrzewa/rustala/pull/13) *(open)*: `array/good/sort2` `o4` is adapted. An `Absent` that is only tested (`Absent with pattern Absent`) or bound by an unused `let` now compiles, as `optional of` the unit type ([#40](https://github.com/kkostrzewa/rustala/pull/40) *(open)*) |
| A polymorphic call whose result has a type variable nothing determines, in a part of the result that is read (`number of (f of x).1`) | Same reason. Variables that only *unread* parts mention are set to `()` | [#17](https://github.com/kkostrzewa/rustala/pull/17), [#24](https://github.com/kkostrzewa/rustala/pull/24) *(open)*: `compile_fail/poly_undetermined_read.rs` |
| `=` on an enumeration that has a function in another case (`A = A`) | Rustala generates `=` only for types that contain no function anywhere | [#21](https://github.com/kkostrzewa/rustala/pull/21) *(open)*: `introspection/bad/functions` scope S3a is left out |
| A scope `Assert` together with a top-level definition `assert` | Both become the Rust function `assert` | `name_resolution/good/conflicts`, noted in [#25](https://github.com/kkostrzewa/rustala/pull/25) |

## Programs Rustala accepts and Catala rejects

| Program | Rustala | Catala | Where |
|---|---|---|---|
| A module's private declarations (`catala-metadata` blocks) used from outside | Accepted: Rustala has no metadata blocks, so everything is public | Rejected | [#23](https://github.com/kkostrzewa/rustala/pull/23) *(open)*: `modules/bad/mod_use*` not ported |
| A program's own enumeration with a case named like a standard library case (`January`), used unqualified | The program's own enumeration wins | Not checked: Catala may report an ambiguity | [#15](https://github.com/kkostrzewa/rustala/pull/15) *(open)*: `tests/dates.rs::own_month` |
| `Period` (or `MonthYear`) unqualified as a type or structure literal | Means `Period.Period`, unless the program declares its own `Period` | Catala's tests use it unqualified too. Whether Catala's name resolution agrees with Rustala's rule in every case hasn't been checked | [#18](https://github.com/kkostrzewa/rustala/pull/18) *(open)*: `tests/dates.rs::own_period` |
| File-name checks (`mod_badname`, names with spaces or `ç`) | No such check: Rustala has no files, only `rustala!` blocks | Rejected | [#23](https://github.com/kkostrzewa/rustala/pull/23) *(open)* |

## Same programs, different results

| Case | Rustala | Catala | Where |
|---|---|---|---|
| Several failed assertions in one scope | Returns the first, in source order | Reports all of them | [#10](https://github.com/kkostrzewa/rustala/pull/10) *(open)* |
| `--no-fail-on-assert` | No such mode | Runs on and reports | [#10](https://github.com/kkostrzewa/rustala/pull/10) *(open)*: `assertions/good/ignored` is ported as a failing run |
| A variable declared but never defined | Compiles. Computing it returns `Error::NoDefinitionApplies` and the program's other scopes run. Until [#30](https://github.com/kkostrzewa/rustala/pull/30), the whole `rustala!` block was rejected | Warns, then fails at run time with "no applicable rule". Same behaviour apart from the warning | [#30](https://github.com/kkostrzewa/rustala/pull/30) *(open)*: `tests/catala_undefined.rs` |
| Sub-scope evaluation | A sub-scope always runs, even if nothing reads its outputs, so its errors surface | Compiled to strict `let`s. Believed to be the same, about 75% confident | [#6](https://github.com/kkostrzewa/rustala/pull/6) |
| Several errors at compile time | One at a time (for example, the four duplicate constructors in `enum/bad/duplicate_constructor`) | All at once | [#3](https://github.com/kkostrzewa/rustala/pull/3) / [#4](https://github.com/kkostrzewa/rustala/pull/4) |
| `Date.day_of_week` of a date before year 1 | From the day count (proleptic Gregorian calendar) | Sakamoto's method with `integer of (year / 4)`, which truncates toward zero and may differ for negative years. Not tested | [#15](https://github.com/kkostrzewa/rustala/pull/15) *(open)* |

## Error wording

Rustala keeps Catala's messages for the checks the macro performs itself,
such as unknown or duplicate constructors and missing match cases (in
`compile_fail/catala_*.stderr`). The differences:

- **Type errors come from rustc.** `integer * decimal` and `date < duration`
  are rejected by Rust's type checker, which names Rust types: "Catala
  cannot multiply `BigInt` by `Decimal`", or `expected &[Date], found
  &Vec<BigInt>`. The error points at the operator.
  [#9](https://github.com/kkostrzewa/rustala/pull/9),
  [#21](https://github.com/kkostrzewa/rustala/pull/21) (`typing/bad/err1`–`err6`
  give the same types as Catala, in rustc's words).
- **`content integer equals 10 / 3`** is rejected by both, but in Rustala
  as a Rust type mismatch. [#5](https://github.com/kkostrzewa/rustala/pull/5).
- **Some structure errors come from rustc** (`struct/bad/nested`, `nested2`,
  `struct_duplicate_def`): [#21](https://github.com/kkostrzewa/rustala/pull/21).
  [#19](https://github.com/kkostrzewa/rustala/pull/19) moves the duplicate-field
  error into the macro.
- **Failed assertions** give the line and the `#[error.message]`, but not
  the operands. Catala prints, for example, `6 ≮ 6`.
  [#10](https://github.com/kkostrzewa/rustala/pull/10).
- **Runtime errors are Rust values** (`Error::Conflict`,
  `Error::DivisionByZero`, `Error::AssertionFailed`, ...), each with the
  file and line of the `rustala!` source, rather than Catala's formatted
  report.
- **"Too many cases"**: Catala's message has the two enumeration names
  swapped, and Rustala's names them correctly.
  [#3](https://github.com/kkostrzewa/rustala/pull/3).
- **Standard library type names** appear as Catala writes them
  (`Date.Month`), although the macro names them `Date_Month` internally.
  [#15](https://github.com/kkostrzewa/rustala/pull/15) *(open)*.

## Missing features

| Feature | Status |
|---|---|
| French and Polish syntax (`.catala_fr`, `.catala_pl`), and French standard library names (`Date.jour_de_la_semaine`) | Not in `rustala!`. The transpiler in [#25](https://github.com/kkostrzewa/rustala/pull/25) *(open)* rewrites them into English Rustala |
| `100 €` money literals | Not decided: `€` is not a Rust token (README) |
| The `catala test-scope` / interpreter CLI | None: a scope's inputs are a Rust struct (`ScopeIn`), and its results are `ScopeOut`. JSON inputs and outputs in Catala's encoding (`--input {...} -F json`), and `#[json = "..."] T` literals, are `rustala::runtime::json::run` in [#38](https://github.com/kkostrzewa/rustala/pull/38) *(open)*; `catala json-schema` is not ported |
| Catala backends (OCaml, Python, C, Java) | Not applicable: Rustala generates Rust |
| External modules (`> Module M external`, implemented in OCaml/C/Python/Java), external types, top-level declarations without `equals` (module interfaces) | Not supported. The [#25](https://github.com/kkostrzewa/rustala/pull/25) survey counts 16 catala-examples programs blocked by these |
| `scope S under condition c:` | Not supported. It blocks 23 catala-examples programs in the [#25](https://github.com/kkostrzewa/rustala/pull/25) survey |
| `code_location` / `#[implicit_position_argument]` | Not supported (2 Catala tests) |
| Warnings (identical definitions, unused constructors, a state that ignores the previous one, ...) | None: a proc macro cannot emit warnings on stable Rust. Unused enumeration cases get Rust's `dead_code` warning instead. [#2](https://github.com/kkostrzewa/rustala/pull/2), [#3](https://github.com/kkostrzewa/rustala/pull/3), [#16](https://github.com/kkostrzewa/rustala/pull/16) |
| Literate programming: Markdown prose, ` ```catala ` fences, `> Include:` | Prose is written as `///` / `//!` doc comments, and `# comment` as `// comment` (backticks and apostrophes break Rust's tokenizer). The transpiler in #25 converts both and inlines includes |
| Traces (`--trace`) | None. `trace/*` tests are ported for their results only. [#8](https://github.com/kkostrzewa/rustala/pull/8) |
| Digit grouping in decimal output (`0.142,857…`) | Prints `0.142857…`. [#12](https://github.com/kkostrzewa/rustala/pull/12) *(open)* |

## Design choices

- **A macro, not a compiler.** Catala programs live inside `rustala!` in
  Rust source and expand to ordinary Rust that calls `rustala-runtime`.
  Each scope becomes `fn scope(&ScopeIn) -> Result<ScopeOut, Error>`, and
  each top-level definition becomes a `pub fn`. Scope calls use
  `self::scope`, so a block with scope calls must be expanded at module
  level (README).
- **Numbers.** `integer` is `BigInt`, with no limit, as in Catala.
  `decimal` is an exact rational (`BigRational`), as in Catala (which uses
  GMP rationals): `integer / integer` is exact, and `10 / 3` is 10/3
  ([#5](https://github.com/kkostrzewa/rustala/pull/5)). `money` is a whole
  number of cents. Rounding takes halves away from zero, as in Catala's
  OCaml runtime ([#12](https://github.com/kkostrzewa/rustala/pull/12)).
  Outside the macro, plain Rust `/` on `Integer` still truncates.
- **Dates** are `i64` years with `u8` months and days, and the arithmetic
  works on day numbers. Durations keep years, months and days apart, as in
  Catala's `dates_calc` ([#9](https://github.com/kkostrzewa/rustala/pull/9)).
- **Operators go through fallible traits** (`Plus`, `Compare`, `Equal`,
  ...) that take the source site, so runtime errors carry a line number,
  and the scope's date rounding mode reaches every operation
  ([#9](https://github.com/kkostrzewa/rustala/pull/9)). Typed operators
  (`+!`, `*$`) are accepted, and the type mark is dropped because Rust
  checks the operand types anyway
  ([#12](https://github.com/kkostrzewa/rustala/pull/12)).
- **Context variables are `Option`s** in `ScopeIn`. A context function is
  `Option<Func<A, Option<R>>>`, so the caller's definitions apply argument
  by argument ([#2](https://github.com/kkostrzewa/rustala/pull/2),
  [#7](https://github.com/kkostrzewa/rustala/pull/7)).
- **Polymorphism uses Rust generics.** `anything of type t` becomes a type
  parameter `t: Clone + 'static`, so Rust's type checker rejects `=`, `<`
  and arithmetic on `t`, as Catala does
  ([#17](https://github.com/kkostrzewa/rustala/pull/17)). The cost is that
  Rust must determine every parameter at each call (see the first table, and
  [#24](https://github.com/kkostrzewa/rustala/pull/24)).
- **`optional` is `Option<T>`**, and `list of T` is `Vec<T>`
  ([#11](https://github.com/kkostrzewa/rustala/pull/11),
  [#13](https://github.com/kkostrzewa/rustala/pull/13)). Standard library
  enumerations and structures are real Rust types in
  `rustala::runtime::stdlib` (`Month`, `DayOfWeek`, `Period`, `MonthYear`)
  ([#15](https://github.com/kkostrzewa/rustala/pull/15),
  [#18](https://github.com/kkostrzewa/rustala/pull/18)).
- **Variable states** are lowered to one scope variable per state before
  code generation ([#16](https://github.com/kkostrzewa/rustala/pull/16)).
- **Modules** are passed between `rustala!` blocks by generated
  `macro_rules!` interfaces, because a proc macro cannot read another
  macro's input. Each Catala module lives in a sibling Rust module with a
  lowercase name ([#23](https://github.com/kkostrzewa/rustala/pull/23)).
- **Syntax.** Within a `rustala!` block, `$20,000.50` reaches the macro as
  separate tokens. A comma with no space on either side, followed by exactly
  three digits, is read as a thousands separator, so `($1, 200)` is two
  values ([#13](https://github.com/kkostrzewa/rustala/pull/13)). Since
  [#19](https://github.com/kkostrzewa/rustala/pull/19), `and`, `or` and
  `xor` share one precedence level, and mixing them without parentheses is a
  compile error, as in Catala.
