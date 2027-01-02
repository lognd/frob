//! The golden runner of comptime.md CT0: every `tests/corpus/load_time/X.error` is a described error whose
//! source is `X.grmb`; it renders to `X.expected` (text), `X.verbose` (text with `--verbose`, when present)
//! and `X.json`, byte for byte. `GRMB_BLESS=1` rewrites the goldens; review the diff.

// frob:ticket 01MBAGMJFXEEH3M4B271Y49SF0

use std::path::{Path, PathBuf};

use grimble_model::load_time::{Label, LoadTimeError};

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus/load_time")
}

/// The `key: value` lines of a description, in order.
fn pairs(text: &str) -> Vec<(&str, &str)> {
    text.lines().filter_map(|l| l.split_once(": ")).collect()
}

/// `LINE:COL` as numbers.
fn place(s: &str) -> (usize, usize) {
    let (l, c) = s.split_once(':').expect("LINE:COL");
    (l.parse().expect("line"), c.parse().expect("column"))
}

/// The label a description key stands for, for the plain keys.
fn plain_label(key: &str) -> Option<Label> {
    [
        Label::First,
        Label::Wants,
        Label::Got,
        Label::Missing,
        Label::Has,
        Label::Where,
        Label::Values,
        Label::Cost,
        Label::Step,
        Label::Note,
        Label::Closest,
        Label::Why,
        Label::Fix,
        Label::Or,
        Label::Blocks,
    ]
    .into_iter()
    .find(|l| l.word() == key)
}

/// Add one described line to the error.
fn apply(
    e: LoadTimeError,
    source: &str,
    frames: &mut usize,
    (k, v): (&str, &str),
) -> LoadTimeError {
    let quoted = |label: Label, v: &str| {
        let (at, len) = v.split_once(' ').expect("LINE:COL LEN");
        let (line, col) = place(at);
        e.clone()
            .quoting(label, source, line, (col, len.parse().expect("len")))
    };
    match k {
        "here" => quoted(Label::Here, v),
        "and" => quoted(Label::And, v),
        "frame" => {
            let label = if *frames == 0 { Label::In } else { Label::Via };
            *frames += 1;
            e.with(label, v)
        }
        _ => match plain_label(k) {
            Some(label) => e.with(label, &v.replace("\\n", "\n")),
            None => e,
        },
    }
}

/// Build the error a description names, quoting its source.
fn build(desc: &str, source: &str) -> LoadTimeError {
    let all = pairs(desc);
    let get = |k: &str| all.iter().find(|(key, _)| *key == k).expect(k).1;
    let mut e = LoadTimeError::new(get("code"), get("file"), place(get("at")), get("says"))
        .expect("a listed code");
    let mut frames = 0;
    for p in &all {
        e = apply(e, source, &mut frames, *p);
    }
    e
}

/// Compare `got` with the golden at `path`, or write it when blessing.
fn settle(path: &Path, got: &str, problems: &mut Vec<String>) {
    if std::env::var_os("GRMB_BLESS").is_some() {
        std::fs::write(path, got).expect("bless");
        return;
    }
    let want = std::fs::read_to_string(path)
        .unwrap_or_default()
        .replace('\r', "");
    if want != got {
        problems.push(format!(
            "{} differs (GRMB_BLESS=1 rewrites it)\n--- want\n{want}--- got\n{got}",
            gob_path::Shown::of(path)
        ));
    }
}

/// `v` with every object's keys in sorted order, whatever the `preserve_order` feature of a sibling
/// crate in the build does to `serde_json::Map`.
// frob:ticket 01MBAGMJFXEEH3M4B271Y49SF0
fn sorted(v: serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match v {
        Value::Object(m) => {
            let mut pairs: Vec<(String, Value)> = m.into_iter().collect();
            pairs.sort_by(|a, b| a.0.cmp(&b.0));
            Value::Object(pairs.into_iter().map(|(k, v)| (k, sorted(v))).collect())
        }
        Value::Array(a) => Value::Array(a.into_iter().map(sorted).collect()),
        other => other,
    }
}

/// Every golden of one case.
fn run_case(stem: &Path, problems: &mut Vec<String>) {
    let desc = std::fs::read_to_string(stem.with_extension("error")).expect("error");
    let source = std::fs::read_to_string(stem.with_extension("grmb")).expect("grmb");
    let e = build(&desc, &source);
    settle(
        &stem.with_extension("expected"),
        &format!("{}\n", e.render(false)),
        problems,
    );
    let verbose = stem.with_extension("verbose");
    if verbose.exists() || std::env::var_os("GRMB_BLESS_VERBOSE").is_some() {
        settle(&verbose, &format!("{}\n", e.render(true)), problems);
    }
    let json = serde_json::to_string_pretty(&sorted(e.to_json())).expect("json");
    settle(&stem.with_extension("json"), &format!("{json}\n"), problems);
}

// frob:ticket 01MBAGMJFXEEH3M4B271Y49SF0
#[test]
fn every_fixture_renders_byte_for_byte() {
    let mut stems: Vec<PathBuf> = gob_fs::dir_entries(&dir())
        .expect("corpus dir")
        .into_iter()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "error"))
        .map(|p| p.with_extension(""))
        .collect();
    stems.sort();
    assert!(
        stems.len() >= 6,
        "the load_time corpus lost cases: {}",
        stems.len()
    );
    let mut problems = Vec::new();
    for s in &stems {
        run_case(s, &mut problems);
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
