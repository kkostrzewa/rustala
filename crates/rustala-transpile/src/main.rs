//! `catala2rustala FILE` prints the Rustala for a Catala program.
//! `catala2rustala survey --out DIR [--rustala CRATE] [--supported a,b] [--title T] INPUT_DIR...`
//! transpiles every program under the inputs, compiles them and writes
//! `DIR/report.md`.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::ExitCode;

use rustala_transpile::{emit, program, survey};

fn usage() -> ExitCode {
    eprintln!("usage: catala2rustala FILE.catala_en [--modules] [-o OUT.rs]");
    eprintln!("       catala2rustala survey --out DIR [--rustala CRATE_DIR] [--supported f1,f2] [--modules] [--title T] INPUT_DIR...");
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
        };
        let mut it = args.into_iter().skip(1);
        while let Some(a) = it.next() {
            match a.as_str() {
                "--out" => opts.out = it.next().map(PathBuf::from).unwrap_or(opts.out),
                "--rustala" => opts.rustala = it.next().map(PathBuf::from).unwrap_or(opts.rustala),
                "--title" => opts.title = it.next().unwrap_or(opts.title),
                "--modules" => opts.modules = true,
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
        if opts.inputs.is_empty() {
            return usage();
        }
        return match survey::run(&opts) {
            Ok(entries) => {
                let ok = entries
                    .iter()
                    .filter(|e| matches!(e.status, survey::Status::Ok))
                    .count();
                println!(
                    "{ok}/{} programs compile; report in {}",
                    entries.len(),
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
    let (mut file, mut out, mut modules) = (None, None, false);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-o" => out = it.next(),
            "--modules" => modules = true,
            _ if a.starts_with('-') => return usage(),
            _ => file = Some(PathBuf::from(a)),
        }
    }
    let Some(file) = file else { return usage() };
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
            .map(|ps| emit::emit_modules(&ps, &header, "program").0)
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
