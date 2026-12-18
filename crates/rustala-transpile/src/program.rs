//! Literate Catala files: law text, code blocks and `>` directives, and how
//! files make up a program (`> Include:` inlines a file; `> Using M` brings a
//! module, which Rustala does not have yet, so its code is inlined too).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::lang::Lang;
use crate::lexer::{self, Tok};

/// A piece of a Catala file, in order.
#[derive(Debug)]
pub enum Chunk {
    /// A line of law text (headings included).
    Prose(String),
    /// A `>` directive line, as written.
    Directive(String),
    /// A ```catala or ```catala-metadata block (`true`), lexed.
    Code(Vec<Tok>, bool),
    Include(PathBuf),
    Using {
        module: String,
        alias: Option<String>,
    },
}

#[derive(Debug)]
pub struct File {
    pub path: PathBuf,
    pub lang: Lang,
    pub module: Option<(String, bool)>,
    pub chunks: Vec<Chunk>,
}

#[derive(Debug)]
pub struct Error {
    pub path: PathBuf,
    pub line: usize,
    pub message: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.path.display(), self.line, self.message)
    }
}

pub fn read_file(path: &Path) -> Result<File, Error> {
    let err = |line, message: String| Error {
        path: path.to_path_buf(),
        line,
        message,
    };
    let lang = Lang::of_path(path)
        .ok_or_else(|| err(0, "not a .catala_en, .catala_fr or .catala_pl file".into()))?;
    let text = std::fs::read_to_string(path).map_err(|e| err(0, e.to_string()))?;
    parse_file(path, lang, &text)
}

pub fn parse_file(path: &Path, lang: Lang, text: &str) -> Result<File, Error> {
    let spec = lang.spec();
    let err = |line, message: String| Error {
        path: path.to_path_buf(),
        line,
        message,
    };
    let mut chunks = Vec::new();
    let mut module = None;
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i].trim_end_matches('\r');
        let fence = line.trim();
        if fence == "```catala" || fence == "```catala-metadata" {
            let start = i + 1;
            let mut end = start;
            while end < lines.len() && lines[end].trim() != "```" {
                end += 1;
            }
            let code = lines[start..end].join("\n");
            let toks = lexer::lex(&code, lang).map_err(|e| err(start + e.line, e.text))?;
            chunks.push(Chunk::Code(toks, fence == "```catala-metadata"));
            i = end + 1;
            continue;
        }
        if fence.starts_with("```") {
            // Other blocks (`catala-test-cli` expected outputs, examples):
            // kept as text.
            chunks.push(Chunk::Prose(line.to_string()));
            i += 1;
            while i < lines.len() && lines[i].trim() != "```" {
                chunks.push(Chunk::Prose(lines[i].trim_end_matches('\r').to_string()));
                i += 1;
            }
            if i < lines.len() {
                chunks.push(Chunk::Prose(lines[i].to_string()));
            }
            i += 1;
            continue;
        }
        if let Some(directive) = line.strip_prefix('>') {
            let d = directive.trim();
            if let Some(rest) = d.strip_prefix(spec.include) {
                let file = rest.trim_start().trim_start_matches(':').trim();
                let dir = path.parent().unwrap_or(Path::new("."));
                chunks.push(Chunk::Include(dir.join(file)));
            } else if let Some(rest) = d.strip_prefix("Module") {
                let mut words = rest.split_whitespace();
                if let Some(name) = words.next() {
                    module = Some((name.to_string(), words.next() == Some(spec.external)));
                }
            } else if let Some(rest) = d.strip_prefix(spec.module_use) {
                let rest = rest.trim();
                let (m, alias) = match rest.split_once(&format!(" {} ", spec.module_alias)) {
                    Some((m, a)) => (m.trim().to_string(), Some(a.trim().to_string())),
                    None => (rest.to_string(), None),
                };
                chunks.push(Chunk::Using { module: m, alias });
            }
            chunks.push(Chunk::Directive(line.to_string()));
            i += 1;
            continue;
        }
        chunks.push(Chunk::Prose(line.to_string()));
        i += 1;
    }
    Ok(File {
        path: path.to_path_buf(),
        lang,
        module,
        chunks,
    })
}

/// Modules of Catala's standard library, which Rustala provides itself.
pub fn is_stdlib_module(name: &str) -> bool {
    let base = name.trim_end_matches("_en").trim_end_matches("_fr");
    [
        "Stdlib",
        "Date",
        "Duration",
        "MonthYear",
        "Period",
        "Money",
        "Integer",
        "Decimal",
        "List",
    ]
    .contains(&base)
}

/// All Catala files under a directory, and which modules they define.
pub struct Corpus {
    pub files: BTreeMap<PathBuf, File>,
    pub errors: Vec<Error>,
    /// Module name to the file that declares it.
    pub modules: BTreeMap<String, PathBuf>,
}

impl Corpus {
    pub fn load(paths: &[PathBuf]) -> Corpus {
        let mut files = BTreeMap::new();
        let mut errors = Vec::new();
        for path in paths {
            match read_file(path) {
                Ok(f) => {
                    files.insert(path.clone(), f);
                }
                Err(e) => errors.push(e),
            }
        }
        let modules = files
            .values()
            .filter_map(|f: &File| f.module.as_ref().map(|(m, _)| (m.clone(), f.path.clone())))
            .collect();
        Corpus {
            files,
            errors,
            modules,
        }
    }

    /// Files that no other file includes: each one is a program.
    pub fn roots(&self) -> Vec<PathBuf> {
        let included: BTreeSet<PathBuf> = self
            .files
            .values()
            .flat_map(|f| f.chunks.iter())
            .filter_map(|c| match c {
                Chunk::Include(p) => Some(normalize(p)),
                _ => None,
            })
            .collect();
        self.files
            .keys()
            .filter(|p| !included.contains(&normalize(p)))
            .cloned()
            .collect()
    }
}

fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            c => out.push(c),
        }
    }
    out
}

/// A program: its files' chunks in order, with includes inlined and used
/// modules' code placed before the code that uses them.
pub struct Program {
    pub root: PathBuf,
    /// (language, chunk) in order.
    pub parts: Vec<Part>,
    pub files: Vec<PathBuf>,
    /// Names by which code refers to modules that are inlined: `M.x` is
    /// written `x`.
    pub module_names: BTreeSet<String>,
    /// Modules that are `external` (implemented in OCaml), and modules that
    /// are not found.
    pub external_modules: Vec<String>,
    pub missing: Vec<String>,
    /// Whether used modules stay modules (Rustala with modules) instead of
    /// being inlined.
    pub modules_mode: bool,
    /// The module this program defines, if any (modules mode), and whether
    /// it is `external`.
    pub module: Option<String>,
    pub module_external: bool,
    /// The modules this program uses directly, with their aliases (modules
    /// mode).
    pub uses: Vec<(String, Option<String>)>,
}

pub enum Part {
    /// A new file starts (prose and code are kept apart across files).
    FileStart(PathBuf),
    Prose(String),
    Comment(String),
    /// Code, and whether it is a `catala-metadata` block.
    Code(Lang, Vec<Tok>, bool),
}

impl Program {
    pub fn assemble(corpus: &Corpus, root: &Path) -> Result<Program, Error> {
        Self::assemble_in(corpus, root, false)
    }

    /// The program at `root` and every module it uses, directly or not, each
    /// as its own program: used modules first, `root` last.
    pub fn assemble_modules(corpus: &Corpus, root: &Path) -> Result<Vec<Program>, Error> {
        let mut out: Vec<Program> = Vec::new();
        let mut seen = BTreeSet::new();
        fn visit(
            corpus: &Corpus,
            path: &Path,
            seen: &mut BTreeSet<PathBuf>,
            out: &mut Vec<Program>,
        ) -> Result<(), Error> {
            if !seen.insert(normalize(path)) {
                return Ok(());
            }
            let p = Program::assemble_in(corpus, path, true)?;
            for (m, _) in &p.uses {
                if let Some(mpath) = corpus.modules.get(m) {
                    visit(corpus, mpath, seen, out)?;
                }
            }
            out.push(p);
            Ok(())
        }
        visit(corpus, root, &mut seen, &mut out)?;
        Ok(out)
    }

    fn assemble_in(corpus: &Corpus, root: &Path, modules_mode: bool) -> Result<Program, Error> {
        let mut p = Program {
            root: root.to_path_buf(),
            parts: Vec::new(),
            files: Vec::new(),
            module_names: BTreeSet::new(),
            external_modules: Vec::new(),
            missing: Vec::new(),
            modules_mode,
            module: None,
            module_external: false,
            uses: Vec::new(),
        };
        let mut done_modules = BTreeSet::new();
        let mut stack = Vec::new();
        p.add_file(corpus, root, &mut done_modules, &mut stack)?;
        Ok(p)
    }

    fn add_file(
        &mut self,
        corpus: &Corpus,
        path: &Path,
        done: &mut BTreeSet<String>,
        stack: &mut Vec<PathBuf>,
    ) -> Result<(), Error> {
        let key = normalize(path);
        if stack.contains(&key) {
            return Err(Error {
                path: path.into(),
                line: 0,
                message: "include cycle".into(),
            });
        }
        let Some(file) = corpus
            .files
            .iter()
            .find(|(k, _)| normalize(k) == key)
            .map(|(_, f)| f)
        else {
            return Err(Error {
                path: path.into(),
                line: 0,
                message: "included file not found".into(),
            });
        };
        if let Some((m, external)) = &file.module {
            done.insert(m.clone());
            if self.module.is_none() && stack.is_empty() {
                self.module = Some(m.clone());
                self.module_external = *external;
            }
        }
        stack.push(key);
        // Modules first, so their declarations come before their uses.
        for chunk in &file.chunks {
            if let Chunk::Using { module, alias } = chunk {
                if is_stdlib_module(module) {
                    continue;
                }
                if self.modules_mode {
                    let external = corpus
                        .modules
                        .get(module)
                        .map(|mp| corpus.files[mp].module.as_ref().is_some_and(|(_, e)| *e));
                    match external {
                        Some(true) => self.external_modules.push(module.clone()),
                        Some(false) => {}
                        None => self.missing.push(module.clone()),
                    }
                    if !self.uses.iter().any(|(m, _)| m == module) {
                        self.uses.push((module.clone(), alias.clone()));
                    }
                    continue;
                }
                self.module_names.insert(module.clone());
                if let Some(a) = alias {
                    self.module_names.insert(a.clone());
                }
                if done.contains(module) {
                    continue;
                }
                done.insert(module.clone());
                match corpus.modules.get(module) {
                    Some(mpath) => {
                        let external = corpus.files[mpath].module.as_ref().is_some_and(|(_, e)| *e);
                        if external {
                            self.external_modules.push(module.clone());
                        } else {
                            self.add_file(corpus, mpath, done, stack)?;
                        }
                    }
                    None => self.missing.push(module.clone()),
                }
            }
        }
        self.parts.push(Part::FileStart(file.path.clone()));
        self.files.push(file.path.clone());
        for chunk in &file.chunks {
            match chunk {
                Chunk::Prose(line) => self.parts.push(Part::Prose(line.clone())),
                Chunk::Directive(line) => self.parts.push(Part::Comment(line.clone())),
                Chunk::Code(toks, meta) => {
                    self.parts.push(Part::Code(file.lang, toks.clone(), *meta))
                }
                Chunk::Include(inc) => {
                    self.add_file(corpus, inc, done, stack)?;
                    self.parts.push(Part::FileStart(file.path.clone()));
                }
                Chunk::Using { .. } => {}
            }
        }
        stack.pop();
        Ok(())
    }
}
