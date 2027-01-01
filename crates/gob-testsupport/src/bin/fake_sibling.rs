//! A stand-in sibling binary for the sibling-stage tests.
//!
//! It ignores its argv except to echo it into a finding message, and reads its
//! behaviour from `.fake-sibling` in the working directory (the repository root):
//! `valid <ticket> [counter]` (with a counter path, one line is appended to it per `check` run), `build <id>` (a valid document at frob's own version that reports build id `<id>`), `incompatible`, `baddigest`, `flood`, `big [bytes]`, `badproduct`, `malformed`, `nomark`, `slow <secs>`, `hang`,
//! `exit3` or `failenv`.
//!
//! It answers as `crunk` when its executable is named `crunk` (a test copies it there),
//! and as `grimble` under any other name.

#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a fake CLI fixture: stdout/stderr is the protocol under test"
)]

use serde_json::{Value, json};

// frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
fn finding(
    rule: &str,
    severity: &str,
    file: &str,
    message: &str,
    fp: char,
    required: &Value,
) -> Value {
    json!({
        "rule": rule, "slug": null, "severity": severity, "polarity": "P+",
        "subjects_examined": 3, "reason": null, "maybe": [], "required": required,
        "file": file, "line": 1, "column": 1, "range": {"start": 0, "end": 3},
        "anchor": null, "item": null, "message": message, "remedy": null,
        "fix": null, "fingerprint": fp.to_string().repeat(64),
    })
}

/// The product this copy answers as: `crunk` when run under that name, else `grimble`.
fn product() -> &'static str {
    let exe = std::env::current_exe().unwrap_or_default();
    if exe.file_stem().is_some_and(|n| n == "crunk") {
        "crunk"
    } else {
        "grimble"
    }
}

/// The digest of the `[compute]` knobs the repository's config files resolve to.
fn own_digest() -> String {
    let (table, _) =
        gob_config::ComputeTable::load_for_product(std::path::Path::new("."), product())
            .expect("compute knobs load");
    gob_config::compute_digest(&table)
}

fn valid(ticket: &Value, args: &str) -> Value {
    let required = json!({"kind": "annotation_required", "code": "x", "public_surface": false});
    let mut unresolved = finding(
        "SYS003",
        "unresolved",
        "a.txt",
        "opaque cone",
        'b',
        &required,
    );
    unresolved["reason"] = json!("annotation-required");
    json!({
        "schema_version": "gob.sibling/1", "product": product(), "product_version": "0.0.0",
        "compute_digest": own_digest(),
        "compute": {}, "invocation": {"verb": "check", "root": ".", "ticket_scope": null, "base": null},
        "fidelity": [{"language": "grmb", "adapter": "grimble", "adapter_version": "0", "level": "F3",
                      "capabilities": {}, "not_applicable_rules": ["SYS009"]}],
        "rules": [
            {"rule": "SYS006", "polarity": "P+", "subjects_examined": 3, "findings": 1, "suppressed": 1, "unresolved": 0},
            {"rule": "SYS003", "polarity": "P+", "subjects_examined": 3, "findings": 1, "suppressed": 0, "unresolved": 1}
        ],
        "findings": [finding("SYS006", "warning", "a.txt", &format!("two owners ({args})"), 'a', &Value::Null), unresolved],
        "suppressed": [{"finding": finding("SYS006", "warning", "b.txt", "parked", 'c', &Value::Null), "exception": "ex1"}],
        "exceptions": [{"id": "ex1", "kind": "defer", "rule": "SYS006", "on": "node/x", "file": "model/a.grmb",
                        "line": 1, "because": "waiting on the split", "until": null, "ticket": ticket,
                        "exit_state": "unresolved_exit", "status": null, "suppresses": 1}],
        "entities": [], "bindings": [], "timing": {"elapsed_ms": 1},
    })
}

fn envelope(data: &Value) -> String {
    json!({"verb": "check", "already": false, "ok": true, "data": data, "findings": [],
           "warnings": [], "error": null, "schema_version": 1})
    .to_string()
}

/// The `slow` mode: sleep `secs` on a `check` run (not the version probe), then print a valid document.
fn slow(args: &[String], secs: Option<&str>) {
    if args.first().is_some_and(|a| a == "check") {
        let secs: u64 = secs.and_then(|w| w.parse().ok()).unwrap_or(1);
        std::thread::sleep(std::time::Duration::from_secs(secs));
    }
    println!("{}", envelope(&valid(&Value::Null, &args.join(" "))));
}

// frob:ticket 01MAFY8J81GSF02B94AZ5XZ8EV
/// `vouch [reason]`: an accept parks an Unresolved finding, carrying `reason` (`-` for none).
fn vouch(reason: Option<&str>) {
    let mut doc = valid(&Value::Null, "");
    doc["suppressed"][0]["finding"]["severity"] = json!("unresolved");
    doc["exceptions"][0]["kind"] = json!("accept");
    doc["exceptions"][0]["exit_state"] = json!("evaluated");
    doc["exceptions"][0]["reason"] = reason
        .filter(|r| *r != "-")
        .map_or(Value::Null, Value::from);
    println!("{}", envelope(&doc));
}

/// Behave per the `.fake-sibling` mode file and return the process exit code.
fn run() -> i32 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = std::fs::read_to_string(".fake-sibling").unwrap_or_default();
    let mut words = mode.split_whitespace();
    match words.next().unwrap_or("") {
        "valid" => {
            let ticket = words
                .next()
                .filter(|t| *t != "-")
                .map_or(Value::Null, Value::from);
            // frob:ticket 01MA0KCFEF38XHNK7M3XZ08D7A
            // An optional third word names a file outside the repository that gets one line per
            // `check` run (the `--version` probe is not counted).
            if let Some(count) = words
                .next()
                .filter(|_| args.first().is_some_and(|a| a == "check"))
            {
                let mut f = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(count)
                    .expect("open the run counter");
                std::io::Write::write_all(&mut f, b"run\n").expect("count the run");
            }
            println!("{}", envelope(&valid(&ticket, &args.join(" "))));
        }
        "vouch" => vouch(words.next()),
        "incompatible" => {
            let mut doc = valid(&Value::Null, "");
            doc["schema_version"] = json!("gob.sibling/9");
            println!("{}", envelope(&doc));
        }
        "baddigest" => {
            let mut doc = valid(&Value::Null, "");
            doc["compute_digest"] = json!(format!("blake3:{}", "0".repeat(64)));
            println!("{}", envelope(&doc));
        }
        "badproduct" => {
            let mut doc = valid(&Value::Null, "");
            doc["product"] = json!(if product() == "crunk" {
                "grimble"
            } else {
                "crunk"
            });
            println!("{}", envelope(&doc));
        }
        "build" => {
            // frob:ticket 01M6BNZXEFBGVYDGB19VK378CC
            let id = words.next().unwrap_or_default();
            let mut doc = valid(&Value::Null, "");
            doc["product_version"] = json!(env!("CARGO_PKG_VERSION"));
            doc["build_id"] = json!(id);
            println!("{}", envelope(&doc));
        }
        "secretish" => {
            // frob:ticket 01M9PBFHB6C980H137F22KCZ5T
            // A message that merely looks like a secret assignment: masking it would break the JSON.
            let mut doc = valid(&Value::Null, "");
            doc["findings"][0]["message"] = json!(r#"set key="a b" in the config"#);
            println!("{}", envelope(&doc));
        }
        "big" => {
            // frob:ticket 01M9PFW87TDN39B2V2H3X2C22G
            // A valid document padded to `<bytes>` (default 9 MB), written in small pieces like a real tool's stream.
            let bytes: usize = words
                .next()
                .and_then(|n| n.parse().ok())
                .unwrap_or(9_000_000);
            let mut doc = valid(&Value::Null, "");
            doc["findings"][0]["message"] = json!("p".repeat(bytes));
            let text = envelope(&doc);
            let mut out = std::io::stdout().lock();
            for piece in text.as_bytes().chunks(997) {
                std::io::Write::write_all(&mut out, piece).expect("write");
            }
            std::io::Write::write_all(&mut out, b"\n").expect("write");
        }
        "nomark" => {
            let mut doc = valid(&Value::Null, "");
            doc["findings"][0]
                .as_object_mut()
                .expect("object")
                .remove("required");
            println!("{}", envelope(&doc));
        }
        "flood" => {
            let line = "x".repeat(1023);
            for _ in 0..4096 {
                println!("{line}");
            }
        }
        "malformed" => println!("this is not json"),
        // `slow <secs>`: a `check` run takes that long, then prints a valid document.
        "slow" => slow(&args, words.next()),
        "hang" => std::thread::sleep(std::time::Duration::from_secs(60)),
        "failenv" => {
            println!(
                "{}",
                json!({"verb": "check", "already": false, "ok": false, "data": null, "findings": [],
                       "warnings": [], "error": {"code": "E-X", "message": "model unreadable",
                       "remedy": "grimble fmt --check", "retryable": false}, "schema_version": 1})
            );
            return 4;
        }
        _ => return 3,
    }
    0
}

fn main() {
    std::process::exit(run());
}
