//! Transpiles every program in a set of Catala directories, compiles the
//! results against `rustala`, and reports which compile and what blocks the
//! others.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::features::{self, Usage};
use crate::program::{Corpus, Program};

pub struct Options {
    pub inputs: Vec<PathBuf>,
    pub out: PathBuf,
    /// The `rustala` crate to compile against.
    pub rustala: PathBuf,
    /// Features the `rustala` being tested supports, so they are not counted
    /// as blockers.
    pub supported: BTreeSet<String>,
    pub title: String,
    /// Keep used modules as Rustala modules instead of inlining them.
    pub modules: bool,
    /// Hand-written Rust for external modules, by Rust module name (see
    /// `emit::read_externals`). Used only with `modules`.
    pub externals: BTreeMap<String, String>,
}

#[derive(Debug)]
pub enum Status {
    TranspileError(String),
    CompileError {
        message: String,
        line: Option<usize>,
        source: String,
    },
    Ok,
}

pub struct Entry {
    pub slug: String,
    pub path: PathBuf,
    pub files: usize,
    pub lines: usize,
    pub usage: Usage,
    pub status: Status,
    /// `#[test]` scopes that run without inputs.
    pub tests: usize,
    /// After running them: how many failed, and the output.
    pub run: Option<(usize, String)>,
    /// Catala itself rejects this program before running it (see
    /// [`catala_rejects`]), so a compile error agrees with Catala.
    pub catala_rejects: bool,
}

impl Entry {
    /// A compile error where Catala compiles the program.
    pub fn fails(&self) -> bool {
        matches!(self.status, Status::CompileError { .. }) && !self.catala_rejects
    }

    /// A compile error where Catala also rejects the program.
    pub fn rejected_as_by_catala(&self) -> bool {
        matches!(self.status, Status::CompileError { .. }) && self.catala_rejects
    }

    /// Compiles, where Catala should, or doesn't reject it.
    pub fn compiles(&self) -> bool {
        matches!(self.status, Status::Ok) && !self.catala_rejects
    }

    /// Features this program uses that the tested `rustala` lacks.
    fn blockers(&self, supported: &BTreeSet<String>) -> BTreeSet<String> {
        self.usage
            .counts
            .keys()
            .filter(|f| !supported.contains(*f))
            .cloned()
            .collect()
    }
}

/// Whether a `catala-test-cli` block of a Catala file expects Catala to
/// reject the program before running it: a non-zero `#return code` after a
/// command other than `interpret` or `test-scope`, which run the program and
/// can fail at run time instead (`modules/good/test_case_bool`).
pub fn catala_rejects(text: &str) -> bool {
    let mut in_block = false;
    let mut static_command = false;
    for line in text.lines() {
        let line = line.trim();
        if !in_block {
            in_block = line == "```catala-test-cli";
            continue;
        }
        if line == "```" {
            in_block = false;
        } else if let Some(cmd) = line.strip_prefix("$ catala ") {
            let sub = cmd.split_whitespace().next().unwrap_or("");
            static_command = !sub.eq_ignore_ascii_case("interpret") && sub != "test-scope";
        } else if let Some(code) = line
            .strip_prefix("#return code ")
            .and_then(|r| r.strip_suffix('#'))
        {
            if static_command && code.trim() != "0" {
                return true;
            }
        }
    }
    false
}

fn catala_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            catala_files(&p, out);
        } else if crate::lang::Lang::of_path(&p).is_some() {
            out.push(p);
        }
    }
}

fn slug(base: &str, rel: &Path) -> String {
    let raw = format!("{base}/{}", rel.with_extension("").display());
    let mut s = String::new();
    for c in raw.chars() {
        let c = match c {
            'é' | 'è' | 'ê' | 'ë' | 'É' => 'e',
            'à' | 'â' => 'a',
            'ô' => 'o',
            'î' | 'ï' => 'i',
            'û' | 'ù' => 'u',
            'ç' => 'c',
            c => c,
        };
        s.push(if c.is_ascii_alphanumeric() {
            c.to_ascii_lowercase()
        } else {
            '_'
        });
    }
    s
}

pub fn run(opts: &Options) -> std::io::Result<Vec<Entry>> {
    let examples = opts.out.join("examples");
    let _ = std::fs::remove_dir_all(&examples);
    std::fs::create_dir_all(&examples)?;
    let mut entries = Vec::new();
    let mut all = Vec::new();
    let mut bases = Vec::new();
    for input in &opts.inputs {
        let mut files = Vec::new();
        catala_files(input, &mut files);
        let base = input
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        for f in &files {
            bases.push((f.clone(), input.clone(), base.clone()));
        }
        all.extend(files);
    }
    let corpus = Corpus::load(&all);
    for (path, input, base) in &bases {
        let rel = path.strip_prefix(input).unwrap_or(path);
        let slug = slug(base, rel);
        if let Some(e) = corpus.errors.iter().find(|e| &e.path == path) {
            entries.push(Entry {
                slug,
                path: rel.to_path_buf(),
                files: 1,
                lines: 0,
                usage: Usage::default(),
                status: Status::TranspileError(e.to_string()),
                tests: 0,
                run: None,
                catala_rejects: false,
            });
            continue;
        }
    }
    let roots = corpus.roots();
    for (path, input, base) in &bases {
        if !roots.contains(path) {
            continue;
        }
        let rel = path.strip_prefix(input).unwrap_or(path);
        let slug = slug(base, rel);
        let programs = if opts.modules {
            Program::assemble_modules(&corpus, path)
        } else {
            Program::assemble(&corpus, path).map(|p| vec![p])
        };
        let programs = match programs {
            Ok(p) => p,
            Err(e) => {
                entries.push(Entry {
                    slug,
                    path: rel.to_path_buf(),
                    files: 1,
                    lines: 0,
                    usage: Usage::default(),
                    status: Status::TranspileError(e.to_string()),
                    tests: 0,
                    run: None,
                    catala_rejects: false,
                });
                continue;
            }
        };
        let files: usize = programs.iter().map(|p| p.files.len()).sum();
        let header = format!(
            "//! Transpiled by catala2rustala from {}{}.\n#![allow(warnings)]\n\n",
            rel.display(),
            if files > 1 {
                format!(" and {} more files", files - 1)
            } else {
                String::new()
            }
        );
        let (mut text, sigs, prefix) = if opts.modules {
            let (text, sigs, root) =
                crate::emit::emit_modules(&programs, &header, "program", &opts.externals);
            (text, sigs, format!("{root}::"))
        } else {
            let (text, sig) = crate::emit::emit(&programs[0], &header);
            (text, vec![sig], String::new())
        };
        let tests = crate::emit::test_scopes(sigs.last().unwrap());
        text.push('\n');
        text.push_str(&crate::emit::test_main(&tests, &prefix));
        // A module implemented outside Catala only declares its functions.
        let own_external = corpus.files[path]
            .module
            .as_ref()
            .is_some_and(|(_, external)| *external);
        let external = own_external || programs.iter().any(|p| !p.external_modules.is_empty());
        let missing = programs.iter().any(|p| !p.missing.is_empty());
        let usage = features::scan(&sigs.concat(), external, missing);
        std::fs::write(examples.join(format!("{slug}.rs")), &text)?;
        entries.push(Entry {
            slug,
            path: rel.to_path_buf(),
            files,
            lines: text.lines().count(),
            usage,
            status: Status::Ok,
            tests: tests.len(),
            run: None,
            catala_rejects: std::fs::read_to_string(path).is_ok_and(|t| catala_rejects(&t)),
        });
    }
    let rustala = std::fs::canonicalize(&opts.rustala)?;
    std::fs::write(
        opts.out.join("Cargo.toml"),
        format!(
            "[package]\nname = \"rustala-survey\"\nversion = \"0.0.0\"\nedition = \"2021\"\npublish = false\n\n[dependencies]\nrustala = {{ path = {:?} }}\n\n[workspace]\n",
            rustala.display().to_string()
        ),
    )?;
    std::fs::create_dir_all(opts.out.join("src"))?;
    std::fs::write(opts.out.join("src/lib.rs"), "")?;
    let output = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .current_dir(&opts.out)
        .args([
            "check",
            "--examples",
            "--keep-going",
            "--message-format=json",
            "--quiet",
        ])
        .output()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut first_error: BTreeMap<String, (String, Option<usize>)> = BTreeMap::new();
    for line in stdout.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if v["reason"] != "compiler-message" || v["message"]["level"] != "error" {
            continue;
        }
        let Some(target) = v["target"]["name"].as_str() else {
            continue;
        };
        let message = v["message"]["message"].as_str().unwrap_or("").to_string();
        if message.starts_with("aborting due to") {
            continue;
        }
        let line_no = v["message"]["spans"]
            .as_array()
            .and_then(|spans| spans.iter().find(|s| s["is_primary"] == true))
            .and_then(|s| s["line_start"].as_u64())
            .map(|l| l as usize);
        first_error
            .entry(target.to_string())
            .or_insert((message, line_no));
    }
    if !output.status.success() && first_error.is_empty() {
        eprintln!("{}", String::from_utf8_lossy(&output.stderr));
    }
    for e in &mut entries {
        if let (Status::Ok, Some((message, line))) = (&e.status, first_error.get(&e.slug)) {
            let source = line
                .and_then(|l| {
                    let text =
                        std::fs::read_to_string(examples.join(format!("{}.rs", e.slug))).ok()?;
                    text.lines().nth(l - 1).map(|s| s.trim().to_string())
                })
                .unwrap_or_default();
            e.status = Status::CompileError {
                message: message.clone(),
                line: *line,
                source,
            };
        }
    }
    // Run the Catala tests of the programs that compile.
    let runnable: Vec<String> = entries
        .iter()
        .filter(|e| matches!(e.status, Status::Ok) && e.tests > 0)
        .map(|e| e.slug.clone())
        .collect();
    if !runnable.is_empty() {
        let mut build = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
        build.current_dir(&opts.out).args(["build", "--quiet"]);
        for slug in &runnable {
            build.args(["--example", slug]);
        }
        let built = build.output()?;
        for e in entries.iter_mut().filter(|e| runnable.contains(&e.slug)) {
            if !built.status.success() {
                e.run = Some((e.tests, "build failed".into()));
                continue;
            }
            let exe = opts.out.join("target/debug/examples").join(&e.slug);
            let run = Command::new(exe).output()?;
            let out = String::from_utf8_lossy(&run.stdout).to_string();
            let failed = out.lines().filter(|l| l.starts_with("FAILED")).count();
            e.run = Some((failed, out));
        }
    }
    entries.sort_by(|a, b| a.slug.cmp(&b.slug));
    std::fs::write(opts.out.join("report.md"), report(&entries, opts))?;
    Ok(entries)
}

/// Features in the order that unblocks the most programs first: each step
/// picks the feature after which the most failing programs have no
/// unsupported feature left.
fn greedy_order(failing: &[BTreeSet<String>]) -> Vec<(String, usize, usize)> {
    let mut chosen: BTreeSet<String> = BTreeSet::new();
    let mut order = Vec::new();
    let all: BTreeSet<String> = failing.iter().flatten().cloned().collect();
    let unblocked = |chosen: &BTreeSet<String>| {
        failing
            .iter()
            .filter(|b| !b.is_empty() && b.is_subset(chosen))
            .count()
    };
    while chosen.len() < all.len() {
        let before = unblocked(&chosen);
        let best = all
            .iter()
            .filter(|f| !chosen.contains(*f))
            .map(|f| {
                let mut c = chosen.clone();
                c.insert(f.clone());
                let users = failing.iter().filter(|b| b.contains(f)).count();
                (unblocked(&c) - before, users, f.clone())
            })
            .max_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(b.2.cmp(&a.2)))
            .unwrap();
        chosen.insert(best.2.clone());
        let total = unblocked(&chosen);
        order.push((best.2, best.0, total));
    }
    order
}

fn report(entries: &[Entry], opts: &Options) -> String {
    let mut r = String::new();
    let ok = entries.iter().filter(|e| e.compiles()).count();
    let te = entries
        .iter()
        .filter(|e| matches!(e.status, Status::TranspileError(_)))
        .count();
    let ce = entries.iter().filter(|e| e.fails()).count();
    let rejected = entries.iter().filter(|e| e.rejected_as_by_catala()).count();
    let accepted = entries
        .iter()
        .filter(|e| e.catala_rejects && matches!(e.status, Status::Ok))
        .count();
    let _ = writeln!(r, "# {}\n", opts.title);
    let _ = writeln!(
        r,
        "{} programs: {ok} compile, {ce} fail to compile, {te} fail to transpile.\n",
        entries.len() - rejected - accepted
    );
    if rejected + accepted > 0 {
        let _ = writeln!(
            r,
            "Catala rejects {} more (its `catala-test-cli` output expects an error before the program runs): {rejected} fail to compile here too, and {accepted} compile. Whether rustala's error is the same as Catala's is not checked: compare the first error below with the program's expected output.\n",
            rejected + accepted
        );
    }
    let ran: Vec<&Entry> = entries.iter().filter(|e| e.run.is_some()).collect();
    if !ran.is_empty() {
        let scopes: usize = ran.iter().map(|e| e.tests).sum();
        let failed: usize = ran.iter().map(|e| e.run.as_ref().unwrap().0).sum();
        let _ = writeln!(
            r,
            "Of the programs that compile, {} have `#[test]` scopes that need no inputs; running their {scopes} test scopes, {} pass and {failed} fail (an assertion that does not hold, or another error).\n",
            ran.len(),
            scopes - failed
        );
    }
    if !opts.externals.is_empty() {
        let s: Vec<_> = opts.externals.keys().map(|k| format!("`{k}`")).collect();
        let _ = writeln!(
            r,
            "External modules are implemented by hand-written Rust, not transpiled from Catala: {}. A program that uses them compiles only with that Rust.\n",
            s.join(", ")
        );
    }
    if !opts.supported.is_empty() {
        let s: Vec<_> = opts.supported.iter().map(String::as_str).collect();
        let _ = writeln!(r, "Counted as supported: {}.\n", s.join(", "));
    }
    // Ranking.
    let failing: Vec<BTreeSet<String>> = entries
        .iter()
        .filter(|e| e.fails())
        .map(|e| e.blockers(&opts.supported))
        .collect();
    let failing_entries: Vec<&Entry> = entries.iter().filter(|e| e.fails()).collect();
    let project = |e: &Entry| {
        e.path
            .components()
            .next()
            .map(|c| c.as_os_str().to_string_lossy().to_string())
            .unwrap_or_default()
    };
    let _ = writeln!(r, "## Blocking features\n");
    let _ = writeln!(
        r,
        "Features found in the code of failing programs that this `rustala` lacks, by the number of failing programs that use them. Many programs share code (the tests of a project inline its module), so the number of projects (top-level directories) is given too. \"Only blocker\": failing programs for which it is the only such feature.\n"
    );
    let _ = writeln!(r, "| Feature | Programs | Projects | Only blocker | What |");
    let _ = writeln!(r, "|---|---|---|---|---|");
    let all: BTreeSet<String> = failing.iter().flatten().cloned().collect();
    let mut rows: Vec<(usize, usize, usize, String)> = all
        .into_iter()
        .map(|f| {
            let users: Vec<&&Entry> = failing_entries
                .iter()
                .filter(|e| e.blockers(&opts.supported).contains(&f))
                .collect();
            let projects: BTreeSet<String> = users.iter().map(|e| project(e)).collect();
            let only = failing
                .iter()
                .filter(|b| b.len() == 1 && b.contains(&f))
                .count();
            (users.len(), projects.len(), only, f)
        })
        .collect();
    rows.sort_by(|a, b| (b.0, b.1, b.2).cmp(&(a.0, a.1, a.2)).then(a.3.cmp(&b.3)));
    for (n, p, only, f) in &rows {
        let _ = writeln!(
            r,
            "| `{f}` | {n} | {p} | {only} | {} |",
            features::describe(f)
        );
    }
    let _ = writeln!(
        r,
        "\nAn order that frees the most programs soonest (as far as the features found tell; a program may still hit an error no feature here explains):\n"
    );
    for (i, (f, gain, total)) in greedy_order(&failing)
        .into_iter()
        .filter(|(_, gain, _)| *gain > 0)
        .enumerate()
    {
        let _ = writeln!(r, "{}. `{f}`: {gain} more ({total} in all)", i + 1);
    }
    let unexplained: Vec<&Entry> = entries
        .iter()
        .filter(|e| e.fails() && e.blockers(&opts.supported).is_empty())
        .collect();
    let _ = writeln!(
        r,
        "\n{} failing programs use none of these features; see their first errors below.\n",
        unexplained.len()
    );
    let _ = writeln!(r, "## Programs\n");
    let _ = writeln!(r, "| Program | Files | Rust lines | Result | Catala tests | Unsupported features | First error |");
    let _ = writeln!(r, "|---|---|---|---|---|---|---|");
    for e in entries {
        let blockers: Vec<String> = e
            .blockers(&opts.supported)
            .into_iter()
            .map(|b| format!("`{b}`"))
            .collect();
        let (result, err) = match &e.status {
            Status::Ok if e.catala_rejects => {
                ("compiles, but Catala rejects it".to_string(), String::new())
            }
            Status::Ok => ("compiles".to_string(), String::new()),
            Status::TranspileError(m) => ("transpile error".to_string(), m.clone()),
            Status::CompileError {
                message,
                line,
                source,
            } => (
                if e.catala_rejects {
                    "compile error, as in Catala".to_string()
                } else {
                    "compile error".to_string()
                },
                format!(
                    "line {}: {} — `{}`",
                    line.unwrap_or(0),
                    message,
                    source.chars().take(80).collect::<String>()
                ),
            ),
        };
        let tests = match &e.run {
            Some((0, _)) => format!("{} pass", e.tests),
            Some((failed, out)) => {
                let first = out
                    .lines()
                    .find(|l| l.starts_with("FAILED"))
                    .unwrap_or(out.as_str());
                format!(
                    "{failed} of {} fail: {}",
                    e.tests,
                    first.chars().take(120).collect::<String>()
                )
            }
            None if e.tests > 0 => format!("{} not run", e.tests),
            None => String::new(),
        };
        let _ = writeln!(
            r,
            "| `{}` | {} | {} | {} | {} | {} | {} |",
            e.path.display(),
            e.files,
            e.lines,
            result,
            tests.replace('|', "\\|"),
            blockers.join(", "),
            err.replace('|', "\\|").replace('\n', " ")
        );
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From Catala's tests/typing/good/poly_letin.catala_en: Catala types
    /// `let` without generalising it, so it rejects the program.
    const POLY_LETIN: &str = "```catala
declaration identity content anything of type a
  depends on x content anything of type a
  equals x

declaration foo content money
  equals
  let y equals identity of 12 in
  y
```

```catala-test-cli
$ catala lcalc
┌─[ERROR]─
│  Incompatible types:
│    got      integer,
│    expected money
└─
#return code 123#
```
";

    #[test]
    fn catala_rejects_reads_expected_output() {
        assert!(catala_rejects(POLY_LETIN));
        // An error at run time (modules/good/test_case_bool): the program
        // compiles.
        assert!(!catala_rejects(
            "```catala-test-cli\n$ catala interpret -s A_test\n┌─[ERROR]─\n#return code 123#\n```\n"
        ));
        assert!(!catala_rejects(
            "```catala-test-cli\n$ catala test-scope A\n#return code 123#\n```\n"
        ));
        assert!(!catala_rejects(
            "```catala-test-cli\n$ catala typecheck\n#return code 0#\n```\n"
        ));
        // Outside a `catala-test-cli` block.
        assert!(!catala_rejects("$ catala lcalc\n#return code 123#\n"));
    }

    fn entry(status: Status, catala_rejects: bool) -> Entry {
        Entry {
            slug: "s".into(),
            path: "typing/good/poly_letin.catala_en".into(),
            files: 1,
            lines: 1,
            usage: Usage::default(),
            status,
            tests: 0,
            run: None,
            catala_rejects,
        }
    }

    fn options() -> Options {
        Options {
            inputs: Vec::new(),
            out: PathBuf::new(),
            rustala: PathBuf::new(),
            supported: BTreeSet::new(),
            title: "t".into(),
            modules: false,
            externals: BTreeMap::new(),
        }
    }

    #[test]
    fn report_counts_programs_catala_rejects_apart() {
        let error = || Status::CompileError {
            message: "mismatched types".into(),
            line: Some(9),
            source: "rustala! {".into(),
        };
        let r = report(&[entry(error(), true)], &options());
        assert!(
            r.contains("0 programs: 0 compile, 0 fail to compile"),
            "{r}"
        );
        assert!(r.contains("Catala rejects 1 more"), "{r}");
        assert!(
            r.contains("1 fail to compile here too, and 0 compile"),
            "{r}"
        );
        assert!(r.contains("| compile error, as in Catala |"), "{r}");
        assert!(r.contains("\n0 failing programs use none"), "{r}");

        let r = report(&[entry(Status::Ok, true)], &options());
        assert!(
            r.contains("0 fail to compile here too, and 1 compile"),
            "{r}"
        );
        assert!(r.contains("| compiles, but Catala rejects it |"), "{r}");

        let r = report(&[entry(error(), false)], &options());
        assert!(
            r.contains("1 programs: 0 compile, 1 fail to compile"),
            "{r}"
        );
        assert!(!r.contains("Catala rejects"), "{r}");
    }
}
