# catala2rustala

Translates Catala programs (`.catala_en`, `.catala_fr`, `.catala_pl`) into
Rustala: a Rust file holding one `rustala!` block.

```bash
cargo run -p rustala-transpile -- path/to/program.catala_en > program.rs
crates/rustala-transpile/survey.sh   # every Catala example, compiled and tested
```

## How it works

It is deliberately thin, so it never lags behind `rustala!`: it does not
parse Catala, it re-spells it.

- Code blocks are lexed the way Catala's own lexer does
  (`compiler/surface/lexer.cppo.ml`): multi-word keywords, longest match,
  keyword before identifier. The token layout is kept as written.
- French and Polish keywords, type names, `Present`/`Absent` and the French
  names of the standard library (`Date.accès_année`, `Argent.somme`) become
  the English ones (`src/tables.rs`, generated from Catala's
  `languages/*.json` and `stdlib/*_fr.catala_fr`).
- Literals take Rustala's spelling: `1 000,50 €` and `$1,000.5` become
  `$1,000.50` (always with cents, so `($1, 200)` cannot be misread as one
  amount), `0,5` becomes `0.5`, typed operators such as `+€` become `+$`.
- Names Rust cannot take are adjusted: `'` becomes `_`, and a name that is a
  Rust keyword or a word `rustala!` reserves gets a trailing `_`.
- Law text and `##` docstrings become `///` doc comments on the item that
  follows them; elsewhere, and for `#` comments and `>` directives, `//`
  comments. `#[...]` attributes become `/* ... */` comments.
- `> Include:` inlines the file. By default `> Using M` inlines module
  `M`'s file once, before the code that uses it, and `M.x` is written `x`,
  for a `rustala!` without modules. With `--modules` (for Rustala's modules,
  PRs 23 and 26), each module becomes `pub mod m { rustala! { > Module M ... } }`,
  a sibling of the program's own `pub mod program`, `> Using M as A` is kept,
  and `catala-metadata` blocks become `metadata { ... }`. Standard-library
  modules stay qualified.

Whether the result is valid Rustala is left to `rustala!`.

## Survey

`catala2rustala survey --out DIR INPUT_DIR...` transpiles every program under
the inputs (a program is a file no other file includes), checks them with
`cargo check --keep-going`, runs the `#[test]` scopes that need no input of
the ones that compile, and writes `DIR/report.md`. It finds the Catala
constructs each program uses that `rustala!` may lack (`src/features.rs`) and
ranks them by the failing programs that use them. `--modules` emits modules, `--rustala` compiles
against another checkout and `--supported` tells it which features that
checkout has. `--externals DIR` (with `--modules`) implements Catala's
external modules with hand-written Rust: `DIR/<module>.rs` is placed in that
module's `mod`, before its `rustala!` block; [externals/](externals/) holds
it for both corpora (`EXTERNALS=1` in `survey.sh`). The single-file mode takes
`--externals` too. `survey.sh` runs it on
[catala-examples](https://github.com/CatalaLang/catala-examples) and on the
`good` programs of Catala's `tests/`, at pinned commits. The results are in
[SURVEY.md](SURVEY.md).

## Limits

- Feature detection is by keyword, so a program can fail for a reason it
  does not name; such programs are listed with their first error.
- `rustala!` stops at its first error, so "compiles once these features
  exist" is an estimate.
- Without `--modules`, inlining can clash names that Catala keeps apart
  (two modules defining `third`).
