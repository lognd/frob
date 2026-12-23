//! Run the Rust crunk for a captured case and judge the result against the golden and the divergence list.

use std::collections::BTreeMap;
use std::path::Path;

use gob_cli::run_for_test;
use serde_json::Value;

use super::common::RUST_ONLY_RULES;
use super::corpus::Case;
use super::divergences::{Divergence, Field};

/// The comparable part of one run's standard output.
#[derive(Debug, Clone, PartialEq)]
pub enum Body {
    /// Structured output (compared as data, so key order and whitespace do not matter).
    Json(Value),
    /// Human output (compared with trailing whitespace trimmed).
    Text(String),
}

impl Body {
    fn short(&self) -> String {
        let full = match self {
            Self::Json(v) => v.to_string(),
            Self::Text(t) => t.clone(),
        };
        let cut: String = full.chars().take(160).collect();
        format!("{cut:?}")
    }
}

/// An exit code and the projected stdout.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    /// The process exit code.
    pub exit: i64,
    /// The projected standard output.
    pub body: Body,
}

/// The Python golden as an outcome: JSON when the capture parses as JSON, else text.
pub fn golden(case: &Case, work: &Path) -> Outcome {
    let text = case.stdout.replace("<WORK>", &quoted(work));
    let body = match body_of(&text) {
        Body::Json(mut v) => {
            // The Python `version` marker is replaced by the envelope's `schema_version`.
            if let Some(o) = v.as_object_mut() {
                o.remove("version");
            }
            Body::Json(if is_check(&case.argv) {
                check_view(&v, true)
            } else {
                v
            })
        }
        text @ Body::Text(_) => text,
    };
    Outcome {
        exit: case.exit,
        body,
    }
}

fn quoted(path: &Path) -> String {
    #[expect(
        clippy::disallowed_methods,
        reason = "the work dir is matched against raw subprocess output"
    )]
    path.to_string_lossy().into_owned()
}

/// JSON when `text` parses as JSON (so layout never matters), else text with trailing whitespace trimmed.
fn body_of(text: &str) -> Body {
    serde_json::from_str(text).map_or_else(|_| Body::Text(text.trim_end().to_owned()), Body::Json)
}

fn is_check(argv: &[String]) -> bool {
    argv.first().is_some_and(|a| a == "check")
}

/// The comparable core of a check report: sorted `rule severity path` triples of the findings.
///
/// `python` selects the Python shape (`violations[].path`) over the Rust one (`findings[].file`).
fn check_view(report: &Value, python: bool) -> Value {
    let (list, path) = if python {
        ("violations", "path")
    } else {
        ("findings", "file")
    };
    let mut rows: Vec<String> = report[list]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| !RUST_ONLY_RULES.contains(&f["rule"].as_str().unwrap_or_default()))
        .map(|f| {
            format!(
                "{} {} {}",
                f["rule"].as_str().unwrap_or_default(),
                f["severity"].as_str().unwrap_or_default(),
                f[path].as_str().unwrap_or_default()
            )
        })
        .collect();
    rows.sort();
    serde_json::json!({ "findings": rows })
}

/// The Rust argv for a Python argv: `query --rule X` is `--only X`; `tokens --format X` is `--target X` (`--format` is the global output format).
///
/// The retired Python verb `fix [--dry-run]` is `check --fix [--dry-run]`, observed through its `fix` section.
pub fn translate(argv: &[String]) -> Vec<String> {
    if argv.first().is_some_and(|a| a == "fix") {
        let mut full = vec!["check".to_owned(), "--fix".to_owned()];
        full.extend(argv.iter().skip(1).cloned());
        return full;
    }
    // The Python spellings of verbs that moved under a noun (verb-cohesion.md section 4).
    for (old, new) in [
        ("diff", &["tokens", "diff"][..]),
        ("rename", &["tokens", "rename"][..]),
        ("edit", &["design", "edit"][..]),
        ("new", &["design", "new"][..]),
        ("outline", &["design", "show"][..]),
        ("map", &["design", "list", "stylesheets"][..]),
        ("preview", &["design", "show", "--sheet"][..]),
        ("stamp", &["handoff", "stamp"][..]),
        ("review", &["design", "list", "reviews"][..]),
    ] {
        if argv.first().is_some_and(|a| a == old) {
            let mut full: Vec<String> = new.iter().map(|w| (*w).to_owned()).collect();
            full.extend(argv.iter().skip(1).cloned());
            return full;
        }
    }
    let tokens = argv.first().is_some_and(|a| a == "tokens");
    let query = argv.first().is_some_and(|a| a == "query");
    let mapped = argv.iter().map(|a| {
        if tokens && a == "--format" {
            "--target".to_owned()
        } else if query && a == "--rule" {
            "--only".to_owned()
        } else {
            a.clone()
        }
    });
    if query {
        // `query KIND` is `design list KIND` (verb-cohesion.md section 8.1).
        return ["design", "list"]
            .iter()
            .map(|w| (*w).to_owned())
            .chain(mapped.skip(1))
            .collect();
    }
    mapped.collect()
}

/// Run the Rust crunk for `case` in `work`, projected to the shape of `want`.
pub fn observe(case: &Case, work: &Path, want: &Body) -> Outcome {
    let is_fix = case.argv.first().is_some_and(|a| a == "fix");
    let mut full = translate(&case.argv);
    if matches!(want, Body::Text(_)) && !is_fix {
        full.push("--text".to_owned());
    } else if is_fix {
        full.push("--json".to_owned());
    }
    let args: Vec<&str> = full.iter().map(String::as_str).collect();
    let (code, out, _err) = run_for_test(&crunk::cli(), &args, &work.join(&case.project));
    let out = out.replace(&quoted(work), "<WORK>");
    if is_fix {
        return fix_outcome(want, code, &out);
    }
    let body = match want {
        Body::Text(_) => Body::Text(out.trim_end().to_owned()),
        Body::Json(_) => {
            let env: Value = serde_json::from_str(&out).unwrap_or(Value::Null);
            let data = env["data"].clone();
            if is_check(&case.argv) {
                Body::Json(check_view(&data, false))
            } else if case.argv.first().is_some_and(|a| a == "tokens")
                && case.argv.iter().any(|a| a == "--check")
            {
                Body::Text(format!(
                    "tokens: {}",
                    data["status"].as_str().unwrap_or_default()
                ))
            } else if let Some(content) = data.get("content").and_then(Value::as_str) {
                // A previewed token target carries the raw file text.
                body_of(content)
            } else {
                Body::Json(data)
            }
        }
    };
    Outcome {
        exit: i64::from(code),
        body,
    }
}

/// The outcome of the fix pass of `check --fix`: the check verdict (exit 1) is not the pass's, and the
/// text view is the diff lines the retired `fix` verb printed.
fn fix_outcome(want: &Body, code: i32, out: &str) -> Outcome {
    let env: Value = serde_json::from_str(out).unwrap_or(Value::Null);
    let fix = env["data"]["fix"].clone();
    let body = match want {
        Body::Json(_) => Body::Json(fix),
        Body::Text(_) => {
            let mut lines: Vec<String> = fix["files"]
                .as_array()
                .into_iter()
                .flatten()
                .flat_map(|f| {
                    f["diff"]
                        .as_str()
                        .unwrap_or_default()
                        .lines()
                        .map(str::to_owned)
                })
                .collect();
            if lines.is_empty() {
                lines.push("no fixes to apply".to_owned());
            }
            Body::Text(lines.join("\n"))
        }
    };
    Outcome {
        exit: if code == 1 { 0 } else { i64::from(code) },
        body,
    }
}

fn differences(want: &Outcome, got: &Outcome) -> BTreeMap<&'static str, String> {
    let mut d = BTreeMap::new();
    if want.exit != got.exit {
        d.insert("exit", format!("python {} rust {}", want.exit, got.exit));
    }
    if want.body != got.body {
        d.insert(
            "stdout",
            format!("python {} rust {}", want.body.short(), got.body.short()),
        );
    }
    d
}

const fn name(f: Field) -> &'static str {
    match f {
        Field::Exit => "exit",
        Field::Stdout => "stdout",
    }
}

/// Judge one case: failures for an unlisted difference or a listed one that no longer differs.
pub fn judge(
    case: &Case,
    want: &Outcome,
    got: &Outcome,
    listed: Option<&Divergence>,
) -> Vec<String> {
    let diff = differences(want, got);
    let mut failures = Vec::new();
    let allowed: Vec<&str> = listed
        .map(|d| d.fields.iter().map(|f| name(*f)).collect())
        .unwrap_or_default();
    for (field, what) in &diff {
        if !allowed.contains(field) {
            failures.push(format!("{}: unlisted {field} difference: {what}", case.id));
        }
    }
    if let Some(d) = listed {
        for field in &allowed {
            if !diff.contains_key(field) {
                failures.push(format!(
                    "{}: divergence `{}` lists {field} but {} no longer differs",
                    case.id, d.id, case.id
                ));
            }
        }
    }
    failures
}
