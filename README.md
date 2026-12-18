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
| `crates/rustala-runtime` | Default logic (exceptions, conflicts), the `integer`, `decimal`, `money`, `date` and `duration` types, Catala's operators and the `Date`/`Duration` standard library functions | Works, tested |
| `crates/rustala-macros` | The `rustala!` macro: parser, compile-time checks, code generation | Works for the subset below |
| `crates/rustala` | Crate that users depend on: re-exports the runtime and the macro | |
| `crates/rustala/tests/income_tax.rs` | Catala tutorial's income tax example | Passing |
| `crates/rustala/tests/semantics.rs` | Exceptions, nested exceptions, conflicts, evaluation order, literals | Passing |
| `crates/rustala/tests/catala_conformance.rs` | Catala's own `tests/exception`, `tests/default`, `tests/enum`, `tests/scope`, `tests/func`, `tests/arithmetic`, `tests/dec` (with their rounding tests), `tests/money`, `tests/date`, `tests/assertions` and `tests/array` programs, `tests/tuples`, and the sub-scope, `let` and top-level definition tests of `tests/io`, `tests/struct`, `tests/trace` and `tests/name_resolution`, `tests/typing/good/overload`, the polymorphism tests of `tests/typing`, `tests/stdlib/date`, `tests/stdlib/monthyear`, `tests/stdlib/period`, `tests/stdlib/money`, `tests/stdlib/rational` and part of `tests/stdlib/list`, ported (some of them) | Passing |
| `crates/rustala/tests/catala_modules.rs` | Catala's own `tests/modules` programs without external code, and the module tests of `tests/name_resolution`, ported | Passing |
| `crates/rustala/tests/catala_variable_state.rs` | Catala's own `tests/variable_state` programs, ported | Passing |
| `crates/rustala/tests/catala_basics.rs` | Catala tests of booleans, literals, input/output kinds, structures, `let`, name resolution (Greek and Cyrillic names), and the programs of some backend and IR tests, ported; their rejected programs (`tests/typing/bad`, `tests/parsing/bad`, `tests/struct/bad` and others) are in `compile_fail/` | Passing |
| `crates/rustala/tests/variable_states.rs` | Variable states beyond Catala's tests | Passing |
| `crates/rustala/tests/scope_conditions.rs` | `scope S under condition c:` (Catala has no test of it) | Passing |
| `crates/rustala/tests/scope_calls.rs` | Sub-scopes and `output of` beyond Catala's tests | Passing |
| `crates/rustala/tests/functions.rs` | Functions (`depends on`) beyond Catala's tests | Passing |
| `crates/rustala/tests/toplevel.rs` | Top-level definitions beyond Catala's tests | Passing |
| `crates/rustala/tests/dates.rs` | Dates and durations beyond Catala's tests | Passing |
| `crates/rustala/tests/catala_locations.rs` | Catala's `code_location` tests | Passing |
| `crates/rustala/tests/catala_undefined.rs` | Catala's tests of variables declared but never defined | Passing |
| `crates/rustala/tests/stdlib.rs` | `Integer`, `Decimal` and `Money` standard library functions beyond Catala's tests | Passing |
| `crates/rustala/tests/assertions.rs` | Assertions beyond Catala's tests | Passing |
| `crates/rustala/tests/lists.rs` | Lists beyond Catala's tests | Passing |
| `crates/rustala/tests/polymorphism.rs` | Polymorphic top-level definitions beyond Catala's tests | Passing |
| `crates/rustala/tests/catala_attributes.rs` | Catala's `tests/attributes` and `tests/name_resolution/good/conflicts` | Passing |
| `crates/rustala/tests/catala_json.rs` | Catala's `tests/json` (JSON input and output), and `tests/modules/good/text_use` and `text_dict_use` (`#[json = ...]` literals) | Passing |
| `crates/rustala/tests/compile_fail/` | Programs the macro must reject, with expected errors (`catala_*` are ported from Catala) | Passing |
| `crates/rustala-transpile` | `catala2rustala`: Catala (English, French, Polish) → Rustala, token by token; `survey.sh` runs it on Catala's examples and tests ([results](crates/rustala-transpile/SURVEY.md)) | Works; what fails is what `rustala!` lacks |

## What `rustala!` supports

- `declaration structure` with `data` fields
- `declaration enumeration` with `-- Case` and `-- Case content <type>` cases
- `declaration scope` with `input`, `input output`, `internal`, `output`, `context` and
  `context output` variables, declared with `content <type>` or `condition`
- Functions: a scope variable or structure field declared with
  `content <type> depends on x content <type>[, y content <type>]` (or
  `condition depends on ...`, or the parameters in parentheses), defined with
  `definition f of x[, y] ...` or `rule f of x ...` (labels, exceptions and
  conditions work as for any variable, and `definition sub.f of x ...` defines
  a sub-scope's function), and called with `f of a[, b]`
- Top-level definitions: `declaration x content <type> equals e`, and functions
  `declaration f content <type> depends on x content <type>[, ...] equals e`,
  usable from every scope and from each other (not in a cycle, and without
  scope calls, as in Catala). A scope variable, parameter or `let` of the same
  name hides one
- Polymorphic top-level definitions: `anything of type t` in the types of a
  top-level definition's parameters and result, as in
  `declaration identity content anything of type t depends on x content anything of type t equals x`;
  each bare `anything` is a type of its own. Values of such a type can be
  passed around, put in lists and tuples, and returned, but not compared or
  computed with, as in Catala. Structures, enumerations and scope variables
  cannot use `anything`
- Scope calls: sub-scopes declared with `sub scope Callee` (or `output sub scope Callee`),
  given inputs with `definition sub.x ...` (labels, exceptions and conditions work as for
  any variable) and read with `sub.y`; and the expression
  `output of Callee [with { -- x: e -- y: e }]`
- Types `integer`, `decimal`, `money`, `boolean`, `date`, `duration`, tuples such as `(money, integer)`,
  lists such as `list of money`,
  declared structures and enumerations, and a scope's name for the type of its result
- Modules: `> Module Name` at the top of a block makes it a module, which
  must sit in the Rust module `name` (the name in lower case); `> Using Name`
  or `> Using Name as Alias` in a sibling block lets it use the module's
  structures, enumerations, scopes and top-level definitions as `Alias.x`
  (also `Alias.Inner.x` through modules that module uses, and a type's name
  alone when no type of the block has it). As in Catala, a module exports
  only what it declares inside `metadata { ... }` (Catala's ```catala-metadata
  blocks); a top-level definition can be exported as a signature alone,
  `declaration x content t`, with its `equals` outside the metadata. `> Module Name external` declares only signatures, and the
  functions are written by hand in Rust next to the block:
  `pub fn f(a: A, b: B) -> Result<R, rustala::Error>`, and an abstract type
  `declaration type Name: external` is a Rust type written by hand
  (with `Clone`, `Debug`, `PartialEq` and rustala's `Equal` and `Compare`)
- Variable states: a scope variable declared with `state a state b ...` after
  its type, each state defined with `definition x state a ...` (or `rule x
  state a ...`). In a definition of a later state, `x` is the previous state;
  elsewhere `x` is the last state and `x state a` a given one. The first
  state takes the `input`/`context` side (a caller sets it as `x`), the last
  the `output` side, as in Catala
- Assertions: `assertion e` in a scope block, and `assertion e in body` in
  an expression, each optionally preceded by `#[error.message = "..."]`
  (which `impossible` also takes)
- `scope S under condition c:` blocks, whose definitions all also require `c`
  and whose assertions are checked only where `c` holds, as in Catala
- `scope` blocks, several per scope, with `label`, `exception <label>`,
  `exception` alone (an exception to the variable's only unlabelled definition),
  `definition x equals e`, `definition x under condition c consequence equals e`
  and `rule x [under condition c consequence] [not] fulfilled`, and
  `date round up` or `date round down` (once per scope)
- Expressions: `+ - * /`, `= != < <= > >=`, `and or not`, `if then else`,
  `let x equals e in e` and `let (x, y) equals e in e`, field access, function calls `f of a, b`, the conversions `decimal of e`
  (of an `integer` or `money`), `integer of e` (of a `decimal`, towards zero,
  or `money`, to the nearest unit), `money of e` (of a `decimal`, to the
  nearest cent, or an `integer`) and `round of e` (of a `decimal` or `money`,
  to the nearest whole number; all roundings take halves away from zero),
  typed operators such as `+!`, `*$`, `<=^` and `-@` (the mark is accepted and
  Rust checks the types), `a xor b`, structures `S { -- a: e -- b: e }`,
  `s but replace { -- a: e }`, `s.S.a` (the field `a` of `s`, a structure
  `S`), and literals such as `2`, `0.5`, `30%`, `$20,000.50`, `true`,
  `|2019-01-31|`, `3 year`, `2 month`, `5 day`
- Dates and durations: `date + duration`, `date - duration`, `date - date`
  (in days), `duration + duration`, `duration - duration`, `-duration`,
  `duration * integer`, `duration / duration` (a `decimal`), and `=`, `!=`,
  `<`, `<=`, `>`, `>=` on both
- Functions of Catala's standard library: `Date.of_year_month_day`,
  `Date.to_year_month_day`, `Date.get_year`, `Date.get_month`, `Date.get_day`,
  `Date.first_day_of_month`, `Date.last_day_of_month`,
  `Date.first_day_of_year`, `Date.last_day_of_year`, `Date.min`, `Date.max`,
  `Date.add_round_down`, `Date.add_round_up`, `Date.sub_round_down`,
  `Date.sub_round_up`, `Date.is_old_enough_rounding_down` (and `_up`),
  `Date.is_young_enough_rounding_down` (and `_up`), `Duration.positive`,
  `Integer.sum`, `Decimal.sum`, `Money.sum`, `Duration.sum`, `Integer.min`
  (and `max`, `ceiling`, `floor`, `positive`), the same for `Decimal` and
  `Money` plus `truncate`, `round_by_excess`, `round_by_default` and
  `round_to_decimal`, `Money.in_excess`, `Money.in_default`, `List.sequence`,
  `List.reverse`, `List.remove_nth_element`, `List.remove_first_element`,
  `List.remove_last_element`, `List.nth_element`, `List.first_element`,
  `List.last_element`, and the enumerations `Date.Month` and
  `Date.Day_of_week` (Rust `rustala::runtime::stdlib::date::Month` and
  `DayOfWeek`) with `Date.month_to_integer`, `Date.integer_to_month` and
  `Date.day_of_week`. Their cases can be written `January` or
  `Date.Month.January`; a program's own enumeration with a case of the same
  name takes precedence over the standard library's
- The standard library's `MonthYear` module (`MonthYear.from_date`,
  `first_day_of_month`, `last_day_of_month`, `is_before_the_month`,
  `is_after_the_month`, `is_in_the_month`, `is_before_or_during_month`,
  `is_during_or_after_month`) and `Period` module (`of_month_and_year`,
  `of_year`, `valid`, `duration`, `are_adjacent`, `join`, `intersection`,
  `overlaps`, `covers`, `is_contained`, `is_before`, `is_after`,
  `find_period`, `sort_by_date`, `split_by_month`, `split_by_year`), with
  their structures `MonthYear.MonthYear` and `Period.Period` (Rust
  `rustala::runtime::stdlib::monthyear::MonthYear` and
  `rustala::runtime::stdlib::period::Period`). As in Catala, `Period` alone
  names `Period.Period` unless the program declares its own `Period`. These
  types have `=` and are ordered as Catala orders structures and
  enumerations: field by field (`begin`, then `end`), and by case
- `code_location` (Rust `rustala::CodeLocation`), and parameters marked
  `#[implicit_position_argument]` in a top-level function: callers don't
  pass them, and each call passes its own position (the Rust file, and the
  line and columns of the function's name, printed as Catala does,
  `file:line.start-end`)
- Lists: `[a; b; c]`, `l1 ++ l2`, `l contains e`, `number of l`,
  `exists x among l such that p`, `for all x among l we have p`,
  `map each x among l [such that p] to e`, `list of x among l such that p`,
  `combine all x among l in acc initially e with e`, `sum integer of l` (and
  `decimal`, `money`, `duration`), `maximum of l [or if list empty then d]`
  (and `minimum`), `content of x among l such that e is maximum [or if list
  empty then d]` (and `minimum`), `content of x among l such that p` (the
  first match, as an `optional`), `sort l in increasing order` (or
  `decreasing`) and `sort all x among l in increasing order of e [and then
  e]`; `(x, y) among l` binds the parts of each element, and
  `(x, y) among (l1, l2)` takes the lists side by side (up to four)
- `optional of T`: `Absent`, `Present content e`, matched like an enumeration
- `money * integer`, `money / integer` and `money / decimal` (rounded to the cent)
- Enumerations: constructors `Case`, `Enum.Case`, `Case content e`;
  `match e with pattern -- Case content x : ... -- A or B : ... -- anything : ...`;
  `e with pattern Case content x and <condition on x>`, also with `(A or B)`;
  `impossible`; tuples `(a, b)` and `t.1`

JSON input and output, as `catala test-scope S --input {...} -F json`:
`rustala::runtime::json::run(s, r#"{"x": 1}"#)` reads `SIn` from JSON,
runs the scope and returns its outputs as JSON, in Catala's encoding
(integers as strings such as `"2"`, decimals as fractions such as `"1/2"`,
money as `"12.50"`, dates as `"2025-01-31"`, durations as
`{"years":..,"months":..,"days":..}`, cases as `"Case"` or
`{"Case": content}`, `optional` as `"Absent"` or `{"Present": x}`). Every
generated structure, enumeration, `ScopeIn` and `ScopeOut` implements
`json::FromJson` and `json::ToJson`, except those holding a module's external
types. A `context` variable missing from the input is `None`; an
`optional` one is `Absent`; any other missing field, an unknown field or a
function in the input is an error (`RunError::Input`), whose message
follows Catala's (`At /s, missing object field x`).
A literal `#[json = "\"2243\""] Text` is the value of type `Text` that
the JSON encodes, for types such as a module's external ones that have no
other literals; JSON that does not fit the type is `Error::InvalidJson` when
evaluated.

A `list of T` is a `Vec<T>`. `maximum`, `minimum` and `content of ... is
maximum` of an empty list without `or if list empty` return
`Error::ListEmpty`; lists of different lengths taken side by side return
`Error::NotSameLength`. An `optional of T` is an `Option<T>`: `Absent` is
`None` and `Present content x` is `Some(x)`.

`<`, `<=`, `>`, `>=`, `maximum`, `is maximum` and `sort` order every type
without functions, as in Catala: `false < true`; `Absent < Present`; lists
element by element, a prefix first; tuples and structures component by
component, in declaration order; enumerations by case, in declaration order,
then by content.

A top-level definition becomes a Rust function: `fn x() -> Result<T, Error>`
for a value, `fn f(x: A, y: B) -> Result<R, Error>` for a function.
When a scope's function has the same name (a definition `assert` next to
scope `Assert`), the definition's function is named with a trailing `_`
(`assert_`).
A polymorphic one is generic: `anything of type t` is a type parameter
`t: Clone + 'static`, in the order the variables first appear in the
parameters, then the result (a bare `anything` is named `anything_<n>`).
Rust must determine every type parameter at each use. Where a call's result
is bound by `let` or indexed (`(f of x).2`), a type variable that only the
parts of the result never read mention (and no parameter) is fixed to `()`,
so `many_vars of 0` in Catala's `tests/typing/good/polymorphism` works. A
type variable that nothing fixes in a part that is read, such as
`number of (f of x).1` where `f` returns a `list of anything of type a`, is
fixed to `()` by an experimental inference pass (`infer.rs`): a small
Hindley-Milner unification over the program that fixes a type variable, of a
polymorphic call, `[]` or `Absent`, only when nothing in the program
constrains it and it never reaches a construct the pass does not model.
It generates `struct ScopeIn`, `struct ScopeOut`, `type Scope = ScopeOut` (Catala's
name for a scope's result) and `fn scope(&ScopeIn) -> Result<ScopeOut, Error>`.
Scope calls call that function as `self::scope`, so a program that uses them
must be expanded at module level, not inside a function body.
`ScopeIn` holds the inputs, and each `context` variable as an `Option`: `Some`
overrides the scope's definitions, `None` uses them.
An enumeration becomes a Rust `enum` whose cases hold their content as one
value: `-- Two content (money, integer)` is `Two((Money, Integer))`.
Reaching `impossible` returns `Error::Impossible`, and an assertion that
does not hold returns `Error::AssertionFailed`; both carry the line and the
`#[error.message]`, if any.
A function is a `rustala::Func<A, R>`, called from Rust with
`f.call(argument)`, which returns `Result<R, Error>`; a function of several
parameters takes them as a tuple, `f.call((a, b))`. In `ScopeIn`, a `context`
function is `Option<Func<A, Option<R>>>`: the caller's function returns `None`
for the arguments it leaves to the scope's own definitions.

## Semantics

These follow Catala and are checked against Catala's own tests
(`tests/catala_conformance.rs`):

- Labels belong to one variable; the same label name can be used on several variables.
- Definitions in the same group whose consequences are the same expression do not
  conflict (Catala merges them). Different consequences that apply together conflict.
- A `condition` is false unless a rule applies.
- A variable that is declared but never defined is accepted, as in Catala
  (which warns). If the scope computes it (an output, or a variable
  something reads) the scope returns `Error::NoDefinitionApplies`, unless
  it is a `context` variable the caller supplies or a `condition` (false by
  default); an undefined function fails when called. The program's other
  scopes are unaffected.
- `integer / integer` is an exact `decimal` (`10 / 3` is 10/3, not 3), as are
  `decimal / decimal` and `money / money`.
- Division by zero returns `Error::DivisionByZero` with the line of the division.
- A sub-scope is called once, after the definitions of its inputs and before
  anything reads its outputs, whether or not its outputs are used. Its
  `context` variables take the caller's definition when one applies and the
  callee's own definitions otherwise. An `input` condition the caller does
  not define is false; any other `input` must be defined by the caller.
  Errors in the callee, such as a conflict, are returned to the caller.
- A function's definitions are evaluated when it is called, for that
  argument: a conflict, a division by zero or no applicable definition is an
  error of the call, not of the scope that defines the function. A caller's
  definitions of a sub-scope's `context` function override the sub-scope's
  own for the arguments where one of them applies, and only those. A function
  passed with `output of S with { -- f: g }` applies to every argument.
- A `condition` can also be defined with `definition c equals e`.
- A scope's assertions are checked in source order once all its variables
  are computed; the first that does not hold is the scope's error (Catala
  reports all of them). A variable read by an assertion is computed, so it
  must be defined. `assertion e in body` checks `e` before evaluating `body`.
  Other attributes, and `#[error.message]` before a definition, are ignored,
  as Catala does (with a warning).
- Attributes such as `#[test]`, `#[debug.print]` or `#[doc = "..."]` are
  accepted, and ignored, wherever Catala takes them: before a declaration or
  a scope block, a structure field, an enumeration case, a scope variable, a
  definition, a type or any operand. `#[debug.print]` prints nothing.
  `///` comments (Catala's `##`) document the declaration that follows.
- A date is a day of the Gregorian calendar; a duration keeps its years,
  months and days apart (`1 month` is not `30 day`). `date + duration` adds
  years and months first, then days. If the years and months land on a day
  the month lacks (`|2024-01-31| + 1 month`), `date round down` gives the
  month's last day, `date round up` the next month's first day, and with
  neither the result is `Error::AmbiguousDateComputation`. The rounding mode is
  the scope's, set in any of its blocks, and covers its functions; top-level
  definitions have none.
- Durations compare when both are in days, or both in years and months (a
  year is 12 months). `1 month < 30 day` and `1 month = 30 day` are
  `Error::UncomparableDurations`; `1 year = 12 month` is true. Dividing
  durations with months or years is `Error::DurationsNotInDays`.
  `Date.of_year_month_day` of a day that does not exist is `Error::InvalidDate`.
- List operations follow Catala's definitions: `exists` and `for all` stop
  at the first element that decides them (so a later element's error is not
  raised), `map`, `list of` and `combine` evaluate every element in order,
  `sort` is stable, and among equal maxima (or minima) `maximum` and
  `content of ... is maximum` return the last. A function of several
  parameters may be given one tuple, as in `f of (x, y)`.
- `=` on structures, enumerations, tuples and lists compares their contents with
  these rules. `<` and the other orderings work on numbers, money, dates,
  durations and tuples of them. Comparing functions directly (`f = f`) is
  rejected at compile time; comparing structures or enumerations that hold
  a function works until it reaches one, which is
  `Error::UncomparableValues`, as in Catala (so `A = A` is true on an
  enumeration whose other case holds a function).

Rule for compile-time checks: Rustala may reject at compile time a program that
Catala would always reject when run, but must accept every program Catala runs
successfully. Catala's warnings (such as identical definitions) are not reported,
because a macro cannot emit warnings on stable Rust.

Checked at compile time: unknown scopes, variables and labels; a definition of
an input; an exception to itself, to an unknown label, or `exception` with zero
or several unlabelled definitions; cycles between exceptions and between
variables;
money with more than 2 decimal places; `==`; a date literal that is not a
calendar day; a decimal number of days, months or years; two rounding modes
in one scope; and an unknown `Date.` or `Duration.` function. For scope calls (each tested
in `compile_fail/catala_scope_*.rs` and `catala_io_*.rs`): unknown,
duplicate, missing or non-input arguments to `output of`; a sub-scope input
with no definition, or a definition of a sub-scope variable that is not an
input or `context`; reading a variable that is not an output; a sub-scope
used in the definition of its own inputs; a scope with the name of a structure
or enumeration (its name is also its result type); and scopes that call each other in
a cycle. For functions (tested in `compile_fail/catala_func_*.rs` and
`func_*.rs`): a definition whose parameter names differ from the
declaration's, a function used in its own definition (also checked for other
variables), a function defined without `of` or a variable with it, and
calling something that is not a function or with the wrong number of
arguments. For enumerations, the checks
Catala makes before running (each tested in `compile_fail/catala_enum_*.rs`):
an enumeration with no cases or a case declared twice; an unknown or ambiguous
constructor; a constructor of one enumeration in a `match` or `with pattern`
on a variable of another; cases from two enumerations in one `match`; a case
matched twice; a missing case without `anything`; `anything` that is not the
last case or is the only one; a pattern binding the wrong number of
variables, the same variable twice, or different variables (or types) in the
alternatives of an or-pattern. Rust's type checker catches type errors
(`integer * decimal`, `date < duration`), and the error points at the
operator, but the message names Rust types such as `BigInt`.

Not supported yet: Catala's `--no-fail-on-assert` mode.
A value whose type Catala leaves open, such as `Absent` or `[]` that nothing
else constrains, or a polymorphic definition's type variable that nothing
fixes in a part of a call's result that is read, is rejected because Rust must pick a type for it.

## Differences from Catala syntax

Every known difference from Catala, not only syntax, is listed in
[docs/catala-differences.md](docs/catala-differences.md).

Everything inside a `rustala!` block is Catala syntax except:

| Catala | Rustala | Why |
|---|---|---|
| Markdown prose and ` ```catala ` fences | `///` and `//!` doc comments | Backticks are not Rust tokens |
| `# comment` | `// comment` | Apostrophes and quotes in comments break Rust's tokenizer |
| `100 €` | `100 EUR` (in `rustala_fr!`) | `€` is not a Rust token |
| `champ d'application`, `n'importe quel` | `champ_d_application`, `n_importe_quel` | Rust 2021 reserves the `d'` and `n'` prefixes |

### French

`rustala_fr!` takes Catala's French syntax (`déclaration champ_d_application
Test:`, `définition x égal à 0,5`, `selon e sous forme -- A contenu x : ...`)
and translates its keywords, from Catala's `languages/french.json`, into
the English ones before parsing. A comma that touches a digit on each side
is a decimal comma (`0,5`); `(0, 5)` is a tuple. Money is written with
`EUR` after the amount, with spaces between thousands if you like:
`1 234,56 EUR`. Error messages still name the English keywords. The French
names of the standard library are translated too: modules (`MoisAnnée`,
`Période`, `Argent`, ...), their functions (`Date.jour_de_la_semaine`),
the month and weekday constructors (`Mars`, `Lundi`), and the fields of
its structures (`p.début`, `ma.nom_mois`) unless the program declares a
field of that name. A program can't use both a module of its own named
like an English stdlib module and the French name of that stdlib module
(Catala's `stdlib/multilang` test), since both become the same name.

`if` and `let` can be the right operand of an operator and extend as far
right as they can: `x + if c then 1 else 0`.

As in Catala, `and`, `or` and `xor` have the same precedence, so mixing them
needs parentheses: `a and b or c` is rejected, `(a and b) or c` is not.

`$20,000.50` reaches the macro as `$`, `20`, `,`, `000.50`. A comma with no
space on either side, followed by exactly three digits, is read as a
thousands separator, so the tuple `($1, 200)` is two values.

## Open questions

- Can one scope be split across several `rustala!` blocks or files? Today a scope's blocks must all be in one `rustala!` call.
- `integer` is `BigInt` directly, so type errors mention `BigInt`. A newtype would read better.
- Generated Rustala is meant to be read-only (regenerate, don't edit); CI should check that regenerating gives the same output.

## Build

```bash
cargo test
```
