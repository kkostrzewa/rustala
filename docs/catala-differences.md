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

Status as of 2026-12-18, covering PRs up to #39. PRs #2–#9 are merged
into `main`. Everything from #10 on is open, in stacks. An entry marked
*(open)* describes behaviour once that PR merges.

## Programs Catala runs and Rustala rejects

These break the rule above. Each is narrow, and each is documented where it
happens.

| Program | Why Rustala rejects it | Where |
|---|---|---|
| A value whose type nothing determines, such as `[]` passed to a polymorphic sort key | Rust must choose a concrete type for every value, and Catala doesn't need to | [#13](https://github.com/kkostrzewa/rustala/pull/13) *(open)*: `array/good/sort2` `o4` is adapted. An `Absent` that is only tested (`Absent with pattern Absent`) or bound by an unused `let` now compiles, as `optional of` the unit type ([#40](https://github.com/kkostrzewa/rustala/pull/40) *(open)*) |
| A polymorphic call whose result has a type variable nothing determines, in a part of the result that is read (`number of (f of x).1`) | Same reason. Variables that only *unread* parts mention are set to `()` | [#17](https://github.com/kkostrzewa/rustala/pull/17), [#24](https://github.com/kkostrzewa/rustala/pull/24) *(open)*: `compile_fail/poly_undetermined_read.rs` |
| `stdlib/multilang.catala_fr`: a module of its own named `MonthYear`, used together with the standard library's `MoisAnnée` | `rustala_fr!` translates `MoisAnnée` to `MonthYear`, so the two names collide | [#37](https://github.com/kkostrzewa/rustala/pull/37) *(open)*: not ported, noted in the README |
| A constructor qualified by its module only (`Mod_def.Yes`, for a case of `Mod_def.Mod_def`) | Rustala's modules resolve `Module.Enum.Case` but not `Module.Case` | [#38](https://github.com/kkostrzewa/rustala/pull/38) *(open)*: `modules/good/text_use` is ported with `Mod_def.Mod_def.Yes` |
| A scope `Assert` together with a top-level definition `assert` | Both become the Rust function `assert` | `name_resolution/good/conflicts`, noted in [#25](https://github.com/kkostrzewa/rustala/pull/25) |

## Programs Rustala accepts and Catala rejects

| Program | Rustala | Catala | Where |
|---|---|---|---|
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
| `Oracles.prorata_arrondi_euro_branchement` (catala-examples `impot_revenu`, an external function) | The Rust port splits the result back into the nine lists as intended | The OCaml implementation copies `liste_9` a second time, past the end of its array, so it fails whenever that list is not empty. A bug in catala-examples, not in Catala | [#36](https://github.com/kkostrzewa/rustala/pull/36) *(open)*: `tests/example_impot_revenu_prorata.rs` |
| `code_location` values | `file` is the Rust source file (a `.rs` path), and the end column is the start column plus the length of the function's name | The `.catala_*` file, and the span of the whole call | [#39](https://github.com/kkostrzewa/rustala/pull/39) *(open)*: `tests/catala_locations.rs` |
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
- **`rustala_fr!` errors use English keywords**: the French source is
  translated to English tokens before parsing, so a parse error names the
  English keyword, at the French token's position.
  [#33](https://github.com/kkostrzewa/rustala/pull/33) *(open)*.
- **JSON input errors**: `json/bad/simple`'s third message reads "expected
  an integer, found \"bla\"". Catala's reads "no case matched: Unexpected
  string…". The other messages follow Catala's.
  [#38](https://github.com/kkostrzewa/rustala/pull/38) *(open)*.
- **Comparing a function inside a structure or enumeration** at run time
  returns `Error::UncomparableValues`, with Catala's message "attempting to
  compare values with uncomparable types". Comparing two functions directly
  (`f = f`) is rejected at compile time, which the rule above allows, since
  Catala always fails on it. [#32](https://github.com/kkostrzewa/rustala/pull/32) *(open)*.
- **Standard library type names** appear as Catala writes them
  (`Date.Month`), although the macro names them `Date_Month` internally.
  [#15](https://github.com/kkostrzewa/rustala/pull/15) *(open)*.

## Missing features

| Feature | Status |
|---|---|
| French syntax (`.catala_fr`) | `rustala_fr!` in [#33](https://github.com/kkostrzewa/rustala/pull/33) *(open)*, with French standard library names in [#37](https://github.com/kkostrzewa/rustala/pull/37) *(open)*. Rust's tokenizer forces three spellings: `champ_d_application` and `n_importe_quel` (Rust 2021 reserves the prefixes `d'` and `n'`), and `100 EUR` for `100 €`. A decimal comma counts only when it touches digits on both sides, so `(0, 5)` is still a pair |
| Polish syntax (`.catala_pl`) | Not in a macro. The transpiler in [#25](https://github.com/kkostrzewa/rustala/pull/25) *(open)* rewrites it into English Rustala |
| `100 €` money literals | `€` is not a Rust token. `rustala_fr!` takes `100 EUR`; `rustala!` takes `$100` |
| The `catala test-scope` / interpreter CLI | None: a scope's inputs are a Rust struct (`ScopeIn`), and its results are `ScopeOut`. JSON inputs and outputs in Catala's encoding (`--input {...} -F json`), and `#[json = "..."] T` literals, are `rustala::runtime::json::run` in [#38](https://github.com/kkostrzewa/rustala/pull/38) *(open)*; `catala json-schema` is not ported |
| JSON for external types | A structure, enumeration or scope that holds a module's external (hand-written) type gets no JSON impls, as the external type may not have them. [#38](https://github.com/kkostrzewa/rustala/pull/38) *(open)*. `json/good/alltypes_fr` (French) and the `json-schema` output are not ported |
| Catala backends (OCaml, Python, C, Java) | Not applicable: Rustala generates Rust |
| External modules (`> Module M external`) and external types | Supported in [#26](https://github.com/kkostrzewa/rustala/pull/26) *(open)*, with the implementation written by hand in Rust instead of OCaml, C, Python or Java. [#36](https://github.com/kkostrzewa/rustala/pull/36) *(open)* ports the externals of three catala-examples projects (`dotation_globale_fonctionnement`, `aide_fibre`, `impot_revenu`), so their test programs run |
| `scope S under condition c:` | Supported in [#31](https://github.com/kkostrzewa/rustala/pull/31) *(open)*, following Catala's desugaring |
| `code_location` / `#[implicit_position_argument]` | Supported in [#39](https://github.com/kkostrzewa/rustala/pull/39) *(open)* for direct calls of top-level functions. A function with an implicit parameter that is passed as a value, or is a scope variable, needs the position passed explicitly. The standard library's own implicit positions are not exposed |
| Module-file checks (`mod_badname`, `mod_bad_include`), `modules/good/conflicts-module`, and the French module files with `ç` in their names | Not ported ([#26](https://github.com/kkostrzewa/rustala/pull/26)) |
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
- **Module privacy.** `metadata { ... }` blocks stand for Catala's
  `catala-metadata` blocks. Only names declared inside one are exported,
  and using another module's private name is a compile error with Catala's
  wording ([#26](https://github.com/kkostrzewa/rustala/pull/26)).
- **External modules.** A `> Module M external` block holds only
  signatures. Its functions are written in Rust in the same module, as
  `pub fn f(a: A, ...) -> Result<R, Error>`. A `declaration type T:
  external` is a Rust type that implements `Clone`, `Debug`, `PartialEq`,
  `Equal` and `Compare` ([#26](https://github.com/kkostrzewa/rustala/pull/26)).
- **Constructor resolution** follows Catala's `get_possible_c_uids`: the
  program's own enumerations first, then those of the modules it names in
  `> Using`, then those of modules loaded only because a used module uses
  them, then the standard library's. A case name shared by two modules of
  the same rank, and by none of the program's own enumerations, is
  ambiguous ([#34](https://github.com/kkostrzewa/rustala/pull/34)). Like
  Catala, `rustala!` does not use the type a constructor is expected to
  have to choose its enumeration.
- **Scope conditions** (`scope S under condition c:`) follow Catala's
  desugaring: each definition gets `c and` its own condition, and each
  assertion becomes `if c then ... else true` ([#31](https://github.com/kkostrzewa/rustala/pull/31)).
- **French syntax** is a translation of tokens into English (from Catala's
  `languages/french.json`), followed by the usual parser ([#33](https://github.com/kkostrzewa/rustala/pull/33)).
  The standard library's French names have no types to go by: a field
  `début`, `fin`, `nom_mois` or `année` after `.` or `--` is `Period`'s or
  `MonthYear`'s unless the program declares a field of that name, and
  `Période` or `MoisAnnée` alone is the standard library's type unless the
  program declares one. Catala tells them apart by type, so a program that
  declares a field `début` and also uses `Période`'s cannot be written.
- **Ordering of standard library types**: `Period` by `begin` then `end`,
  `MonthYear` by year then month, and `Month` and `Day_of_week` in
  declaration order, as Catala orders structures and enumerations
  ([#35](https://github.com/kkostrzewa/rustala/pull/35)).
- **Syntax.** Within a `rustala!` block, `$20,000.50` reaches the macro as
  separate tokens. A comma with no space on either side, followed by exactly
  three digits, is read as a thousands separator, so `($1, 200)` is two
  values ([#13](https://github.com/kkostrzewa/rustala/pull/13)). Since
  [#19](https://github.com/kkostrzewa/rustala/pull/19), `and`, `or` and
  `xor` share one precedence level, and mixing them without parentheses is a
  compile error, as in Catala.

## Expected values not checked against Catala

Catala could not be installed where these PRs were written: the network
blocks opam and the release downloads. Most ports compare against the
results in Catala's own test files. The values below were instead worked
out by hand from Catala's rules and have not been run through Catala:

- `depends on` tests of [#7](https://github.com/kkostrzewa/rustala/pull/7).
- Variable states beyond Catala's own tests ([#16](https://github.com/kkostrzewa/rustala/pull/16), `tests/variable_states.rs`).
- Module tests written for [#23](https://github.com/kkostrzewa/rustala/pull/23) and [#26](https://github.com/kkostrzewa/rustala/pull/26) beyond `tests/modules`.
- Scope conditions ([#31](https://github.com/kkostrzewa/rustala/pull/31), `tests/scope_conditions.rs`): Catala's test
  suite has no scope-condition program, so every value there is
  hand-derived.
- Ordering of `Period`, `MonthYear`, `Month` and `Day_of_week`
  ([#35](https://github.com/kkostrzewa/rustala/pull/35), `tests/stdlib.rs::ordering`).
- Direct tests of the Rust `Oracles` functions ([#36](https://github.com/kkostrzewa/rustala/pull/36)), derived from the
  OCaml code. The catala-examples test programs themselves are checked
  against the results printed in their sources: every euro amount in
  `impot_revenu`'s 24 RESULT blocks matches. Decimals and integers there
  are not compared.

Anyone with Catala installed can check these by running the same programs
with `catala interpret`.
