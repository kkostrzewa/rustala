//! Writes a program as Rustala: a Rust file holding one `rustala!` block.
//!
//! The code keeps the Catala layout token for token; keywords become English,
//! literals take Rustala's (English) spelling, and law text becomes `///`
//! doc comments on the item that follows it, as in Rustala's README.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::lang::Lang;
use crate::lexer::Tok;
use crate::program::{Part, Program};

/// Rust keywords, and words that `rustala!` reserves, which Catala allows
/// as names.
const RESERVED: &[&str] = &[
    "as",
    "break",
    "const",
    "continue",
    "crate",
    "dyn",
    "else",
    "enum",
    "extern",
    "false",
    "fn",
    "for",
    "if",
    "impl",
    "in",
    "let",
    "loop",
    "match",
    "mod",
    "move",
    "mut",
    "pub",
    "ref",
    "return",
    "self",
    "static",
    "struct",
    "super",
    "trait",
    "true",
    "type",
    "unsafe",
    "use",
    "where",
    "while",
    "async",
    "await",
    "abstract",
    "become",
    "box",
    "do",
    "final",
    "macro",
    "override",
    "priv",
    "typeof",
    "unsized",
    "virtual",
    "yield",
    "try",
    "gen",
    "union",
    // rustala!'s keywords
    "declaration",
    "structure",
    "scope",
    "data",
    "content",
    "input",
    "internal",
    "output",
    "context",
    "label",
    "exception",
    "definition",
    "rule",
    "under",
    "condition",
    "consequence",
    "equals",
    "fulfilled",
    "and",
    "or",
    "not",
    "enumeration",
    "with",
    "pattern",
    "anything",
    "impossible",
    "of",
    "depends",
    "year",
    "month",
    "day",
    "on",
    "then",
    "sum",
    "list",
    "optional",
    "state",
    "assertion",
    "among",
    "such",
    "that",
    "is",
    "maximum",
    "minimum",
    "exists",
    "all",
    "we",
    "have",
    "contains",
    "combine",
    "map",
    "each",
    "sort",
    "xor",
    "initially",
    "but",
    "replace",
    "to",
    "number",
    "decimal",
    "integer",
    "money",
    "round",
    "boolean",
    "date",
    "duration",
];

/// A name as Rust can read it: `'` is not allowed, and a name that is a
/// keyword in English Rustala or in Rust gets a trailing `_`.
pub fn mangle(name: &str) -> String {
    let mut s = name.replace('\'', "_");
    if s == "Self" || RESERVED.contains(&s.as_str()) {
        s.push('_');
    }
    s
}

fn money_text(negative: bool, units: &str, cents: &str) -> String {
    let mut grouped = String::new();
    for (i, c) in units.chars().enumerate() {
        if i > 0 && (units.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(c);
    }
    // Always with cents: `rustala!` reads a comma after whole units followed
    // by three digits as a thousands separator, so `($1, 200)` would be
    // misread, while `($1.00, 200)` is not.
    let sign = if negative { "-" } else { "" };
    format!("{sign}${grouped}.{cents}")
}

/// One piece of output, before comments are placed.
enum Out {
    /// Law text or a `##` docstring: a doc comment when an item follows.
    /// `inline` when it comes from a code block, whose own whitespace
    /// already puts it on its own line.
    DocLine(String, bool),
    /// A plain `//` comment line.
    CommentLine(String, bool),
    /// Code text; `item` when it starts a top-level item.
    Code {
        text: String,
        significant: bool,
        item: bool,
    },
    /// Doc comments may not cross this point.
    Barrier,
}

/// Rewrites the tokens of one code block.
/// Whether an attribute is `json = "..."`, a JSON value.
fn is_json_value(attr: &str) -> bool {
    attr.trim()
        .strip_prefix("json")
        .is_some_and(|rest| rest.trim_start().starts_with('='))
}

/// The fields of the standard library's structures in French.
const FR_STDLIB_FIELDS: &[&str] = &["début", "fin", "nom_mois", "année"];

/// The standard library's types in French that a program may write without
/// their module.
const FR_STDLIB_TYPES: &[(&str, &str)] = &[("Période", "Period"), ("MoisAnnée", "MonthYear")];

/// The names of the fields and types that a program and the modules it
/// uses declare.
pub struct Declared {
    fields: BTreeSet<String>,
    types: BTreeSet<String>,
}

impl Declared {
    fn of(programs: &[Program]) -> Declared {
        let mut d = Declared {
            fields: BTreeSet::new(),
            types: BTreeSet::new(),
        };
        for p in programs {
            for part in &p.parts {
                let Part::Code(_, toks, _) = part else {
                    continue;
                };
                let sig: Vec<&Tok> = toks
                    .iter()
                    .filter(|t| !matches!(t, Tok::Ws(_) | Tok::Comment(_) | Tok::Doc(_) | Tok::Attr(_)))
                    .collect();
                for w in sig.windows(3) {
                    match w {
                        [Tok::Kw("data"), Tok::Lident(x), _] => {
                            d.fields.insert(x.clone());
                        }
                        [Tok::Kw("declaration"), Tok::Kw("structure" | "enumeration"), Tok::Uident(x)] => {
                            d.types.insert(x.clone());
                        }
                        _ => {}
                    }
                }
            }
        }
        d
    }
}

fn code(
    lang: Lang,
    toks: &[Tok],
    program: &Program,
    declared: &Declared,
    out: &mut Vec<Out>,
    sig: &mut Vec<String>,
) {
    let mut prev_sig: Option<&Tok> = None;
    let mut i = 0;
    while i < toks.len() {
        let tok = &toks[i];
        let mut item = false;
        let text = match tok {
            Tok::Ws(w) => {
                out.push(Out::Code {
                    text: w.clone(),
                    significant: false,
                    item: false,
                });
                i += 1;
                continue;
            }
            Tok::Comment(c) => {
                out.push(Out::CommentLine(c.trim().to_string(), true));
                i += 1;
                continue;
            }
            Tok::Doc(d) => {
                out.push(Out::DocLine(d.clone(), true));
                i += 1;
                continue;
            }
            // `#[json = "..."] T`: a value written in JSON, which `rustala!`
            // reads the same way. Catala's string escapes are Rust's.
            Tok::Attr(a) if is_json_value(a) => format!("#[{}]", a.trim()),
            // `#[implicit_position_argument]` on a parameter: `rustala!`
            // passes the call's position to it, as Catala does.
            Tok::Attr(a) if a.trim() == "implicit_position_argument" => {
                "#[implicit_position_argument]".to_string()
            }
            Tok::Attr(a) => {
                if a.trim() == "test" {
                    sig.push("#[test]".into());
                }
                // `#[test]` may share its line with code: a block comment.
                out.push(Out::Code {
                    text: format!("/* #[{}] */", a.replace("*/", "* /")),
                    significant: false,
                    item: false,
                });
                i += 1;
                continue;
            }
            Tok::Kw(k) => {
                // `declaration` always starts an item; `scope` does unless it
                // follows a sub-scope's name (`x scope Callee`).
                item = *k == "declaration"
                    || (*k == "scope"
                        && !matches!(
                            prev_sig,
                            Some(Tok::Lident(_))
                                | Some(Tok::Kw("output" | "input" | "internal" | "context"))
                        ));
                k.to_string()
            }
            Tok::Lident(x) => {
                // Types and builtin functions (`integer`, `round`) are
                // identifiers to Catala's lexer; they keep their English name.
                let builtin = lang
                    .spec()
                    .builtins
                    .iter()
                    .find(|(native, _)| native == x)
                    .map(|(_, en)| en.to_string());
                // A field of the standard library's structures, in French
                // (`p.début`, `-- début:`), unless the program declares a
                // field of that name: Catala tells them apart by type.
                let stdlib_field = (lang == Lang::Fr
                    && FR_STDLIB_FIELDS.contains(&x.as_str())
                    && !declared.fields.contains(x)
                    && matches!(prev_sig, Some(Tok::Punct(p)) if p == "." || p == "--"))
                .then(|| lang.stdlib_member(x))
                .flatten()
                .map(str::to_string);
                builtin.or(stdlib_field).unwrap_or_else(|| mangle(x))
            }
            Tok::Uident(m) => {
                let dot_next = toks.get(i + 1) == Some(&Tok::Punct(".".into()));
                // A member may be spelled like a keyword (`Décimal.somme`).
                let member = toks.get(i + 2).and_then(|t| match t {
                    Tok::Lident(x) | Tok::Uident(x) => Some(x.clone()),
                    Tok::Kw(k) if !k.contains(' ') => Some(k.to_string()),
                    _ => None,
                });
                if dot_next && member.is_some() && program.module_names.contains(m) {
                    // `M.x`, for a module whose code is inlined: `x`.
                    i += 2;
                    continue;
                }
                if let (true, Some(member), Some(module)) =
                    (dot_next, &member, lang.stdlib_module(m))
                {
                    let member = lang
                        .stdlib_member(member)
                        .map(str::to_string)
                        .unwrap_or_else(|| {
                            if matches!(toks[i + 2], Tok::Kw(_)) {
                                member.clone()
                            } else {
                                mangle(member)
                            }
                        });
                    let text = format!("{module}.{member}");
                    sig.push(text.clone());
                    out.push(Out::Code {
                        text,
                        significant: true,
                        item: false,
                    });
                    prev_sig = Some(tok);
                    i += 3;
                    continue;
                }
                // `Période` alone is the type `Période.Période`, as Catala
                // exposes a standard library module's type of the same name.
                let stdlib_type = (lang == Lang::Fr && !dot_next && !declared.types.contains(m))
                    .then(|| FR_STDLIB_TYPES.iter().find(|(fr, _)| fr == m))
                    .flatten()
                    .map(|(_, en)| en.to_string());
                lang.spec()
                    .constructors
                    .iter()
                    .find(|(native, _)| native == m)
                    .map(|(_, en)| en.to_string())
                    .or(stdlib_type)
                    .unwrap_or_else(|| mangle(m))
            }
            Tok::Int(n) => n.clone(),
            Tok::Decimal(a, b) => format!("{a}.{b}"),
            Tok::Money {
                negative,
                units,
                cents,
            } => money_text(*negative, units, cents),
            Tok::Date(d) => d.clone(),
            Tok::Str(s) => format!("\"{s}\""),
            Tok::Punct(p) => p.clone(),
        };
        // Rust would read `2x` as a number with a suffix.
        let needs_space = matches!(tok, Tok::Int(_) | Tok::Decimal(..) | Tok::Money { .. })
            && matches!(
                toks.get(i + 1),
                Some(Tok::Lident(_) | Tok::Uident(_) | Tok::Kw(_))
            );
        sig.push(text.clone());
        out.push(Out::Code {
            text,
            significant: true,
            item,
        });
        if needs_space {
            out.push(Out::Code {
                text: " ".into(),
                significant: false,
                item: false,
            });
        }
        prev_sig = Some(tok);
        i += 1;
    }
}

/// The Rust source of a program, and its code's tokens as written (for
/// [`crate::features::scan`]).
pub fn emit(program: &Program, header: &str) -> (String, Vec<String>) {
    let (body, sig) = emit_body(program, &Declared::of(std::slice::from_ref(program)));
    (
        format!("{header}use rustala::rustala;\n\nrustala! {{\n{body}}}\n"),
        sig,
    )
}

/// Rustala's name for the Rust module that holds Catala module `name`.
pub fn module_dir(name: &str) -> String {
    mangle(&module_name(name).to_lowercase())
}

/// A module name as Rust can read it: Catala allows `-` (`Conflicts-module`).
fn module_name(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    mangle(&s)
}

/// The Rust source of a program and the modules it uses, each module in its
/// own `mod` (as Rustala's modules require: a module `M` sits in the Rust
/// module `m`, a sibling of those that use it); the program itself is in
/// `mod {root_mod}` unless it is a module. Returns the source, the tokens of
/// each (the program's last), and the Rust module of the program.
/// `externals` maps a Rust module name (as `module_dir` gives it) to
/// hand-written Rust for that module, placed before its `rustala!` block;
/// it is used only for modules declared `external`.
pub fn emit_modules(
    programs: &[Program],
    header: &str,
    root_mod: &str,
    externals: &BTreeMap<String, String>,
) -> (String, Vec<Vec<String>>, String) {
    let mut text = header.to_string();
    let mut all_sig = Vec::new();
    let mut root = String::new();
    let declared = Declared::of(programs);
    for p in programs {
        let (body, sig) = emit_body(p, &declared);
        all_sig.push(sig);
        let name = p
            .module
            .as_deref()
            .map(module_dir)
            .unwrap_or_else(|| root_mod.to_string());
        let body = indent(&body);
        let hand_written = externals
            .get(&name)
            .filter(|_| p.module_external)
            .map(|code| format!("{}\n", indent(code)))
            .unwrap_or_default();
        text.push_str(&format!(
            "\n/// {}\npub mod {name} {{\n    use rustala::rustala;\n\n{hand_written}    rustala! {{\n{body}    }}\n}}\n",
            p.root.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
        ));
        root = name;
    }
    (text, all_sig, root)
}

/// `text` indented by four spaces, leaving empty lines empty.
fn indent(text: &str) -> String {
    text.lines()
        .map(|l| {
            if l.is_empty() {
                "\n".to_string()
            } else {
                format!("    {l}\n")
            }
        })
        .collect()
}

/// Reads `DIR/<module>.rs` files: hand-written Rust for external modules,
/// keyed by the Rust module name (`logarithme` for `> Module Logarithme`).
pub fn read_externals(dir: &Path) -> std::io::Result<BTreeMap<String, String>> {
    let mut map = BTreeMap::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "rs") {
            if let Some(stem) = path.file_stem() {
                map.insert(
                    stem.to_string_lossy().to_string(),
                    std::fs::read_to_string(&path)?,
                );
            }
        }
    }
    Ok(map)
}

/// The inside of a program's `rustala!` block, indented by two spaces.
fn emit_body(program: &Program, declared: &Declared) -> (String, Vec<String>) {
    let mut out = Vec::new();
    let mut sig = Vec::new();
    if program.modules_mode {
        let mut directives = Vec::new();
        if let Some(m) = &program.module {
            let external = if program.module_external {
                " external"
            } else {
                ""
            };
            directives.push(format!("> Module {}{external}", module_name(m)));
        }
        for (m, alias) in &program.uses {
            if program.missing.contains(m) {
                continue;
            }
            directives.push(match alias {
                Some(a) => format!("> Using {} as {}", module_name(m), module_name(a)),
                None => format!("> Using {}", module_name(m)),
            });
        }
        for d in directives {
            out.push(Out::Code {
                text: format!("{d}\n"),
                significant: true,
                item: false,
            });
        }
    }
    let mut first_file = true;
    for part in &program.parts {
        match part {
            Part::FileStart(path) => {
                out.push(Out::Barrier);
                if !first_file {
                    out.push(Out::CommentLine(
                        format!("---- {} ----", path.display()),
                        false,
                    ));
                }
                first_file = false;
            }
            Part::Prose(line) => out.push(Out::DocLine(line.clone(), false)),
            Part::Comment(line) => out.push(Out::CommentLine(line.clone(), false)),
            Part::Code(lang, toks, metadata) => {
                // A module exports what its `catala-metadata` blocks declare.
                let wrap = *metadata && program.modules_mode;
                out.push(Out::Code {
                    text: if wrap {
                        "\nmetadata {\n".into()
                    } else {
                        "\n".into()
                    },
                    significant: wrap,
                    item: false,
                });
                code(*lang, toks, program, declared, &mut out, &mut sig);
                out.push(Out::Code {
                    text: if wrap { "\n}\n".into() } else { "\n".into() },
                    significant: false,
                    item: false,
                });
            }
        }
    }
    // Doc lines become `///` when the next significant code starts an item
    // and no barrier comes first.
    let mut is_doc = vec![false; out.len()];
    let mut pending: Vec<usize> = Vec::new();
    for (i, o) in out.iter().enumerate() {
        match o {
            Out::DocLine(..) => pending.push(i),
            Out::Barrier => pending.clear(),
            Out::Code {
                significant: true,
                item,
                ..
            } => {
                if *item {
                    for &j in &pending {
                        is_doc[j] = true;
                    }
                }
                pending.clear();
            }
            _ => {}
        }
    }
    let mut body = String::new();
    let mut at_line_start = true;
    let mut blank_run = 0;
    for (i, o) in out.iter().enumerate() {
        let line = match o {
            Out::DocLine(text, inline) => Some((
                if is_doc[i] { "///" } else { "//" },
                text.trim_end(),
                *inline,
            )),
            Out::CommentLine(text, inline) => Some(("//", text.as_str(), *inline)),
            Out::Code { text, .. } => {
                body.push_str(text);
                if !text.is_empty() {
                    at_line_start = text.ends_with('\n');
                }
                if text.trim().is_empty() && text.contains('\n') {
                    // counted below
                } else if !text.trim().is_empty() {
                    blank_run = 0;
                }
                None
            }
            Out::Barrier => None,
        };
        if let Some((prefix, text, inline)) = line {
            if inline {
                body.push_str(prefix);
                if !text.is_empty() {
                    body.push(' ');
                    body.push_str(text);
                }
                at_line_start = false;
                continue;
            }
            if text.is_empty() {
                blank_run += 1;
                if blank_run > 1 {
                    continue;
                }
            } else {
                blank_run = 0;
            }
            if !at_line_start {
                body.push('\n');
            }
            body.push_str(prefix);
            if !text.is_empty() {
                body.push(' ');
                body.push_str(text);
            }
            body.push('\n');
            at_line_start = true;
        }
    }
    // Collapse runs of blank lines and indent.
    let mut indented = String::new();
    let mut blanks = 0;
    for line in body.lines() {
        if line.trim().is_empty() {
            blanks += 1;
            if blanks > 1 {
                continue;
            }
            indented.push('\n');
        } else {
            blanks = 0;
            indented.push_str("  ");
            indented.push_str(line.trim_end());
            indented.push('\n');
        }
    }
    (indented.trim_start_matches('\n').to_string(), sig)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::{parse_file, Corpus};
    use std::path::Path;

    fn transpile(src: &str, ext: &str) -> String {
        // One directory per test: tests run in parallel.
        let test = std::thread::current().name().unwrap_or("test").replace("::", "-");
        let dir = std::env::temp_dir().join(format!("c2r-test-{}-{test}-{ext}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("a.{ext}"));
        std::fs::write(&path, src).unwrap();
        let corpus = Corpus::load(&[path.clone()]);
        let _ = parse_file(Path::new("x"), Lang::En, "");
        let program = Program::assemble(&corpus, &path).unwrap();
        emit(&program, "").0
    }

    #[test]
    fn english() {
        let out = transpile(
            "# Article 1\n\nThe tax is 10%.\n\n```catala\ndeclaration scope A:\n  output x content money\n\nscope A:\n  # base\n  definition x equals $1,000 * 10%\n```\n",
            "catala_en",
        );
        assert!(out.contains("/// # Article 1"), "{out}");
        assert!(out.contains("/// The tax is 10%."), "{out}");
        assert!(out.contains("definition x equals $1,000.00 * 10%"), "{out}");
        assert!(out.contains("// base"), "{out}");
    }

    #[test]
    fn modules() {
        let dir = std::env::temp_dir().join(format!("c2r-mod-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let m = dir.join("m.catala_fr");
        let u = dir.join("u.catala_fr");
        std::fs::write(
            &m,
            "> Module Mod\n\n```catala-metadata\ndéclaration x contenu entier égal à 1\n```\n",
        )
        .unwrap();
        std::fs::write(&u, "> Usage de Mod en tant que M\n\n```catala\ndéclaration y contenu entier égal à M.x\n```\n").unwrap();
        let corpus = Corpus::load(&[m.clone(), u.clone()]);
        let programs = Program::assemble_modules(&corpus, &u).unwrap();
        let (text, _, root) = emit_modules(&programs, "", "program", &BTreeMap::new());
        assert_eq!(root, "program");
        assert!(
            text.contains("pub mod mod_ {") || text.contains("pub mod mod {"),
            "{text}"
        );
        assert!(text.contains("> Module Mod"), "{text}");
        assert!(text.contains("metadata {"), "{text}");
        assert!(text.contains("> Using Mod as M"), "{text}");
        assert!(
            text.contains("declaration y content integer equals M.x"),
            "{text}"
        );
        // Inlined instead: `M.x` is `x`.
        let inlined = emit(&Program::assemble(&corpus, &u).unwrap(), "").0;
        assert!(inlined.contains("equals x"), "{inlined}");
    }

    #[test]
    fn externals() {
        let dir = std::env::temp_dir().join(format!("c2r-ext-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let e = dir.join("ext.catala_en");
        let u = dir.join("use.catala_en");
        std::fs::write(
            &e,
            "> Module Ext external

```catala-metadata
declaration f content integer
  depends on x content integer
```
",
        )
        .unwrap();
        std::fs::write(
            &u,
            "> Using Ext

```catala
declaration y content integer equals Ext.f of 1
```
",
        )
        .unwrap();
        let corpus = Corpus::load(&[e.clone(), u.clone()]);
        let programs = Program::assemble_modules(&corpus, &u).unwrap();
        let code = BTreeMap::from([
            (
                "ext".to_string(),
                "pub fn f(x: Integer) -> Result<Integer, Error> {\n    Ok(x)\n}\n".to_string(),
            ),
            ("program".to_string(), "fn not_external() {}\n".to_string()),
        ]);
        let (text, _, _) = emit_modules(&programs, "", "program", &code);
        let ext = text.find("pub mod ext {").expect(&text);
        let f = text.find("    pub fn f(x: Integer)").expect(&text);
        let block = text[ext..].find("rustala! {").unwrap() + ext;
        assert!(ext < f && f < block, "{text}");
        // Only modules declared `external` get hand-written code.
        assert!(!text.contains("not_external"), "{text}");
    }

    #[test]
    fn french() {
        let out = transpile(
            "```catala\ndéclaration champ d'application A:\n  résultat montant contenu argent\n  résultat d'âge contenu entier\n\nchamp d'application A:\n  définition montant égal à 1 000,50 € *€ 0,5\n  définition d'âge égal à Date.accès_année de |2024-01-01|\n```\n",
            "catala_fr",
        );
        assert!(out.contains("declaration scope A:"), "{out}");
        assert!(out.contains("output montant content money"), "{out}");
        assert!(
            out.contains("definition montant equals $1,000.50 *$ 0.5"),
            "{out}"
        );
        assert!(
            out.contains("definition d_âge equals Date.get_year of |2024-01-01|"),
            "{out}"
        );
    }

    #[test]
    fn json_value() {
        // `#[json = ...] T` is a value; other attributes stay comments.
        let out = transpile(
            "```catala\n#[test]\ndeclaration scope A:\n  output x content integer\n\nscope A:\n  definition x equals #[json = \"\\\"2\\\"\"]integer\n```\n",
            "catala_en",
        );
        assert!(out.contains(r#"definition x equals #[json = "\"2\""]integer"#), "{out}");
        assert!(out.contains("/* #[test] */"), "{out}");
    }

    #[test]
    fn implicit_position_argument() {
        // Kept, so that callers pass one argument fewer.
        let out = transpile(
            "```catala\ndeclaration f content code_location\n  depends on #[implicit_position_argument] pos content code_location, x content integer\n  equals pos\n```\n",
            "catala_en",
        );
        assert!(
            out.contains("depends on #[implicit_position_argument] pos content code_location"),
            "{out}"
        );
    }

    #[test]
    fn french_period() {
        let out = transpile(
            "```catala\ndéclaration structure S:\n  donnée p contenu Période\n  donnée m contenu MoisAnnée\n\ndéclaration champ d'application A:\n  résultat d contenu date\n  résultat n contenu Date.Mois\n\nchamp d'application A:\n  définition d égal à (Période { -- début: |2024-01-01| -- fin: |2024-12-31| }).fin\n  définition n égal à (MoisAnnée.MoisAnnée { -- nom_mois: Date.Janvier -- année: 2024 }).nom_mois\n```\n",
            "catala_fr",
        );
        assert!(out.contains("data p content Period"), "{out}");
        assert!(out.contains("data m content MonthYear"), "{out}");
        assert!(
            out.contains("(Period { -- begin: |2024-01-01| -- end: |2024-12-31| }).end"),
            "{out}"
        );
        assert!(
            out.contains("-- month_name: Date.January -- year_number: 2024 }).month_name"),
            "{out}"
        );
    }

    #[test]
    fn french_own_field_named_like_period_s() {
        // The program's own `année` is not `MonthYear.year_number`, nor its
        // own `Période` the standard library's.
        let out = transpile(
            "```catala\ndéclaration structure Période:\n  donnée année contenu entier\n\ndéclaration champ d'application A:\n  résultat a contenu entier\n\nchamp d'application A:\n  définition a égal à (Période { -- année: 2020 }).année\n```\n",
            "catala_fr",
        );
        assert!(out.contains("(Période { -- année: 2020 }).année"), "{out}");
    }
}

/// A scope marked `#[test]` that needs no inputs, and its `context`
/// variables (all left to the scope's own definitions).
pub struct TestScope {
    pub name: String,
    pub context: Vec<String>,
}

/// The `#[test]` scopes of a program that can be run without inputs, from
/// the tokens [`emit`] returns.
pub fn test_scopes(sig: &[String]) -> Vec<TestScope> {
    let at = |i: usize| sig.get(i).map(String::as_str).unwrap_or("");
    let mut tests = Vec::new();
    for i in 0..sig.len() {
        if at(i) != "#[test]" || at(i + 1) != "declaration" || at(i + 2) != "scope" {
            continue;
        }
        let name = at(i + 3).to_string();
        let mut context = Vec::new();
        let mut has_input = false;
        let mut j = i + 5;
        while j < sig.len()
            && !(at(j) == "declaration"
                || at(j) == "#[test]"
                || (at(j) == "scope"
                    && !matches!(sig.get(j - 1), Some(t) if t.chars().next().is_some_and(char::is_lowercase))))
        {
            if matches!(at(j), "input" | "context" | "internal" | "output") {
                let mut quals = Vec::new();
                while matches!(at(j), "input" | "context" | "internal" | "output") {
                    quals.push(at(j));
                    j += 1;
                }
                if quals.contains(&"input") {
                    has_input = true;
                } else if quals.contains(&"context") {
                    context.push(at(j).to_string());
                }
            }
            j += 1;
        }
        if !has_input {
            tests.push(TestScope { name, context });
        }
    }
    tests
}

/// Rustala's name for a scope's function (`TestFoo` is `test_foo`).
pub fn snake_case(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// A `main` that runs the test scopes and exits with failure if one fails.
pub fn test_main(tests: &[TestScope], path: &str) -> String {
    let mut m = String::from("fn main() {\n    let mut failed = 0;\n");
    for t in tests {
        let fields: Vec<String> = t.context.iter().map(|c| format!("{c}: None")).collect();
        m.push_str(&format!(
            "    match {path}{}(&{path}{}In {{ {} }}) {{\n        Ok(_) => println!(\"ok {}\"),\n        Err(e) => {{ failed += 1; println!(\"FAILED {}: {{e:?}}\"); }}\n    }}\n",
            snake_case(&t.name),
            t.name,
            fields.join(", "),
            t.name,
            t.name
        ));
    }
    m.push_str("    std::process::exit(if failed > 0 { 1 } else { 0 });\n}\n");
    m
}
