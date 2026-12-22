//! Compile-to-replace benchmark (grl-v2 06-parity.md section 7): native `TODO001` against the GRL
//! `TODO001` plan, compiled by cost class, over the repository's own Rust files. Reports only; it
//! gates nothing. Run with `cargo bench -p frob-check --bench grl_vs_native`.
// frob:ticket 01MADZH6318A3GJQQ393GVDBC9
#![allow(missing_docs, reason = "a bench binary")]
#![allow(clippy::print_stdout, reason = "a bench reports on stdout")]
#![allow(
    clippy::disallowed_methods,
    reason = "a bench reads the corpus directly"
)]

use std::hint::black_box;
use std::path::Path;
use std::time::{Duration, Instant};

use gob_plan::codegen::compiled::Compiled;
use gob_plan::exec::Input;
use gob_plan::exec::relations::Relations;
use gob_plan::lower::lower_rule;
use gob_plan::plan::Provenance;
use gob_text::FileInterner;

const RULE: &str = include_str!("../../../packs/std/rules/TODO001.grl");
const ROUNDS: usize = 5;

// frob:ticket 01MAESSC4ZKSVBE332MBTZK6CA
/// Whether a directory named `name` is searched: build output and dot directories are not.
fn searched(name: &str) -> bool {
    name != "target" && !name.starts_with('.')
}

// frob:ticket 01MAESSC4ZKSVBE332MBTZK6CA
/// Whether a corpus file's text is kept: files that carry `frob:todo` directives are not.
fn kept(text: &str) -> bool {
    !text.contains("frob:todo")
}

// frob:ticket 01MAESSC4ZKSVBE332MBTZK6CA
/// Whether a (path, text) corpus entry is used.
fn wanted((path, text): &(String, String)) -> bool {
    kept(text)
        && path
            .split(['/', '\\'])
            .all(|c| c == "." || c == ".." || searched(c))
}

/// Every `.rs` path under `dir`, listing directories only.
// frob:ticket 01MAF0KRKE9TF89MB3C01RNT7A
fn rust_paths(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(rd) = gob_fs::dir_entries(dir) else {
        return;
    };
    for e in rd {
        let p = e.path();
        if p.is_dir() {
            rust_paths(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Every Rust file under `dir` as (path, text), reading only; `searched` and `kept` decide.
// frob:ticket 01MAF0KRKE9TF89MB3C01RNT7A
fn read_all(dir: &Path, out: &mut Vec<(String, String)>) {
    let mut paths = Vec::new();
    rust_paths(dir, &mut paths);
    out.extend(paths.into_iter().filter_map(|p| {
        let text = std::fs::read_to_string(&p).ok()?;
        Some((p.display().to_string(), text))
    }));
}

/// Best of `ROUNDS` wall times of `f`.
fn best(mut f: impl FnMut()) -> Duration {
    (0..ROUNDS)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed()
        })
        .min()
        .unwrap_or_default()
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates");
    let mut files = Vec::new();
    read_all(&root, &mut files);
    files.retain(wanted);
    files.sort();
    let n = files.len();
    let parsed = gob_plan::grl::parse(FileInterner::new().intern("TODO001.grl"), RULE);
    let plan = lower_rule(&parsed.file.rules[0], Provenance::Std).expect("TODO001 lowers");
    let compiled = Compiled::new(plan);
    let mut interner = FileInterner::new();
    let ids: Vec<_> = files.iter().map(|(p, _)| interner.intern(p)).collect();

    let native = || {
        let mut found = 0;
        for ((p, t), id) in files.iter().zip(&ids) {
            found += black_box(frob_obligations::evaluate_todo001(*id, p, t)).len();
        }
        found
    };
    let models: Vec<_> = files
        .iter()
        .map(|(p, t)| {
            let m = gob_symbols::model_of_source_checked(p, t).ok();
            let s = gob_text::SourceText::new(t.clone()).ok();
            (m, s)
        })
        .collect();
    let rels = Relations::new();
    let plan_only = || {
        let mut found = 0;
        for (m, s) in &models {
            let Some(m) = m else { continue };
            let input = Input {
                model: m,
                source: s.as_ref(),
            };
            if let Ok(gob_plan::exec::prefilter::Filtered::Ran(o)) = compiled.run(&input, &rels) {
                found += black_box(o).findings.len();
            }
        }
        found
    };
    let end_to_end = || {
        let mut found = 0;
        for (p, t) in &files {
            let Ok(m) = gob_symbols::model_of_source_checked(p, t) else {
                continue;
            };
            let Ok(s) = gob_text::SourceText::new(t.clone()) else {
                continue;
            };
            let input = Input {
                model: &m,
                source: Some(&s),
            };
            if let Ok(gob_plan::exec::prefilter::Filtered::Ran(o)) = compiled.run(&input, &rels) {
                found += black_box(o).findings.len();
            }
        }
        found
    };

    println!(
        "TODO001 class {} strategy {:?} over {n} files",
        compiled.class().name(),
        compiled.strategy()
    );
    println!(
        "findings: native {} plan-only {} end-to-end {}",
        native(),
        plan_only(),
        end_to_end()
    );
    let tn = best(|| {
        black_box(native());
    });
    let tp = best(|| {
        black_box(plan_only());
    });
    let te = best(|| {
        black_box(end_to_end());
    });
    let per_file_ms = |d: Duration| {
        d.as_secs_f64() * 1000.0 / f64::from(u32::try_from(n.max(1)).unwrap_or(u32::MAX))
    };
    for (name, d) in [
        ("native", tn),
        ("grl plan-only (model prebuilt)", tp),
        ("grl end-to-end (model built)", te),
    ] {
        let ratio = d.as_secs_f64() / tn.as_secs_f64().max(f64::MIN_POSITIVE);
        let holds = ratio <= 1.5 || per_file_ms(d) <= 5.0;
        println!(
            "{name:32} total {:9.2} ms  per file {:8.4} ms  ratio {ratio:7.2}x  1.5x-or-5ms holds: {}",
            d.as_secs_f64() * 1000.0,
            per_file_ms(d),
            if holds { "yes" } else { "no" }
        );
    }
}
