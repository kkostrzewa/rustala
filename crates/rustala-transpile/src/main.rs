//! `catala2rustala FILE` prints the Rustala for a Catala program.
//! `catala2rustala survey --out DIR [--rustala CRATE] [--supported a,b] [--modules [--externals DIR]] [--title T] INPUT_DIR...`
//! transpiles every program under the inputs, compiles them and writes
//! `DIR/report.md`.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::ExitCode;

use rustala_transpile::{emit, program, survey};

fn usage() -> ExitCode {
    eprintln!("usage: catala2rustala FILE.catala_en [--modules [--externals DIR]] [-o OUT.rs]");
    eprintln!("       catala2rustala survey --out DIR [--rustala CRATE_DIR] [--supported f1,f2] [--modules [--externals DIR]] [--title T] INPUT_DIR...");
    eprintln!(
        "       --externals DIR: DIR/<module>.rs holds hand-written Rust for an external module"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("survey") {
        let mut opts = survey::Options {
            inputs: Vec::new(),
            out: PathBuf::from("target/catala-survey"),
            rustala: PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../rustala")),
            supported: BTreeSet::new(),
            title: "Catala programs transpiled to Rustala".into(),
            modules: false,
            externals: Default::default(),
        };
        let mut externals_dir = None;
        let mut it = args.into_iter().skip(1);
        while let Some(a) = it.next() {
            match a.as_str() {
                "--out" => opts.out = it.next().map(PathBuf::from).unwrap_or(opts.out),
                "--rustala" => opts.rustala = it.next().map(PathBuf::from).unwrap_or(opts.rustala),
                "--title" => opts.title = it.next().unwrap_or(opts.title),
                "--modules" => opts.modules = true,
                "--externals" => externals_dir = it.next().map(PathBuf::from),
                "--supported" => {
                    opts.supported = it
                        .next()
                        .unwrap_or_default()
                        .split(',')
                        .filter(|s| !s.is_empty())
                        .map(String::from)
                        .collect()
                }
                _ if a.starts_with("--") => return usage(),
                _ => opts.inputs.push(PathBuf::from(a)),
            }
        }
        if opts.inputs.is_empty() || (externals_dir.is_some() && !opts.modules) {
            return usage();
        }
        if let Some(dir) = externals_dir {
            match emit::read_externals(&dir) {
                Ok(map) => opts.externals = map,
                Err(e) => {
                    eprintln!("error: {}: {e}", dir.display());
                    return ExitCode::FAILURE;
                }
            }
        }
        return match survey::run(&opts) {
            Ok(entries) => {
                let ok = entries.iter().filter(|e| e.compiles()).count();
                let rejects = entries.iter().filter(|e| e.catala_rejects).count();
                let rejected = entries.iter().filter(|e| e.rejected_as_by_catala()).count();
                let also = if rejects > 0 {
                    format!(" ({rejected}/{rejects} that Catala rejects fail to compile)")
                } else {
                    String::new()
                };
                println!(
                    "{ok}/{} programs compile{also}; report in {}",
                    entries.len() - rejects,
                    opts.out.join("report.md").display()
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let (mut file, mut out, mut modules, mut externals_dir) = (None, None, false, None);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-o" => out = it.next(),
            "--modules" => modules = true,
            "--externals" => externals_dir = it.next().map(PathBuf::from),
            _ if a.starts_with('-') => return usage(),
            _ => file = Some(PathBuf::from(a)),
        }
    }
    let Some(file) = file else { return usage() };
    if externals_dir.is_some() && !modules {
        return usage();
    }
    let externals = match externals_dir.map(|d| emit::read_externals(&d).map_err(|e| (d, e))) {
        None => Default::default(),
        Some(Ok(map)) => map,
        Some(Err((d, e))) => {
            eprintln!("error: {}: {e}", d.display());
            return ExitCode::FAILURE;
        }
    };
    // The file's directory is searched for the files and modules it uses.
    let dir = file.parent().map(PathBuf::from).unwrap_or_default();
    let mut files = Vec::new();
    for d in [dir.clone(), dir.join("..")] {
        if let Ok(rd) = std::fs::read_dir(&d) {
            for e in rd.flatten() {
                let p = e.path();
                if rustala_transpile::lang::Lang::of_path(&p).is_some() && !files.contains(&p) {
                    files.push(p);
                }
            }
        }
    }
    if !files.contains(&file) {
        files.push(file.clone());
    }
    let corpus = program::Corpus::load(&files);
    if let Some(e) = corpus.errors.iter().find(|e| e.path == file) {
        eprintln!("error: {e}");
        return ExitCode::FAILURE;
    }
    let header = format!(
        "//! Transpiled by catala2rustala from {}.\n\n",
        file.display()
    );
    let result = if modules {
        program::Program::assemble_modules(&corpus, &file)
            .map(|ps| emit::emit_modules(&ps, &header, "program", &externals).0)
    } else {
        program::Program::assemble(&corpus, &file).map(|p| emit::emit(&p, &header).0)
    };
    let text = match result {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    match out {
        Some(o) => {
            if let Err(e) = std::fs::write(&o, text) {
                eprintln!("error: {o}: {e}");
                return ExitCode::FAILURE;
            }
        }
        None => print!("{text}"),
    }
    ExitCode::SUCCESS
}
