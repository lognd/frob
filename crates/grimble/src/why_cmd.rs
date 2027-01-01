//! `why`: why a call site is allowed or denied by the capability model.
//!
//! The answer is read from the CAP001 findings of the `gob.sibling/1` document: a finding names the
//! atom, every call site (`file:line callee`) and the narrowest grant that would allow it, so a
//! target matching a finding's text is denied (error) or unknown (unresolved); a target that no
//! finding names is allowed. CAP001 exceptions are listed beside the verdict.

// frob:ticket 01M5XNNJXHY369P16NZJMQ3SX6

use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use grimble_check::{CheckOptions, exceptions_json, sibling_document};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;

use crate::workspace::{check_error, locate_root};

/// Explain why a call site (`file:line`) or symbol (`file::symbol`) is allowed or denied.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "why",
    next = "check",
    topic = "capabilities",
    example = "why src/main.rs:10",
    product = "grimble",
    idempotent = true,
    exits(ok, usage, internal)
)]
pub struct Why {
    target: String,
}

/// `Why` arguments.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct WhyArgs {
    #[arg(help = "A call site `file:line` or a symbol `file::symbol`")]
    target: String,
}

/// The verdict on one target.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct WhyData {
    /// The target as given.
    pub target: String,
    /// `allowed`, `denied` or `unknown`.
    pub verdict: String,
    /// The CAP001 findings that name the target: atom, sites and the narrowest grant.
    pub findings: Vec<String>,
    /// CAP001 exceptions in the model (`accept CAP001 ...`), which may silence the atom.
    pub exceptions: Vec<String>,
    /// The nodes that own the target's file or symbol, so an `allowed` verdict names where it comes from.
    #[serde(default)]
    pub owners: Vec<String>,
}

impl Command for Why {
    type Data = WhyData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<WhyArgs>(cmd)
    }

    fn from_matches(matches: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<WhyArgs>(matches)?;
        Ok(Self { target: a.target })
    }

    // frob:ticket 01M9KTG9EXWBVMJMMQXVA410WG
    // frob:ticket 01M9PV5ZVRKCVKYK3B9J6C84MV
    fn run(&self, ctx: &Context) -> Outcome<WhyData> {
        let root = locate_root(&ctx.cwd);
        let file = target_file(&self.target);
        if !root.join(file).is_file() {
            return Err(CliError::Usage(format!(
                "`{}` names no file under the repository (`{file}`); give `file:line` or `file::symbol`",
                self.target
            )));
        }
        check_target_exists(&root, &self.target)?;
        // Read-only view: leave no telemetry or precision history behind.
        let options = CheckOptions {
            skip_telemetry: true,
            ..CheckOptions::default()
        };
        let run = grimble_check::run(&root, &options).map_err(check_error)?;
        let mut data = why_of(
            &sibling_document(&run),
            &exceptions_json(&run),
            &self.target,
        );
        data.owners = owners_of(&run.bindings, &self.target);
        tracing::info!(target = %data.target, verdict = %data.verdict, "why answered");
        let mut lines = vec![format!("{}: {}", data.target, data.verdict)];
        lines.extend(data.findings.iter().map(|f| format!("  finding: {f}")));
        lines.extend(data.owners.iter().map(|o| format!("  owner: {o}")));
        lines.extend(data.exceptions.iter().map(|e| format!("  exception: {e}")));
        if data.verdict == "allowed" && data.owners.is_empty() {
            lines.push("  no CAP001 finding names it and no node owns it".to_owned());
        }
        Ok(Payload::new(data).with_rendered(lines))
    }
}

// frob:ticket 01M9KTG9EXWBVMJMMQXVA410WG
/// The file part of a `file:line` or `file::symbol` target (the whole text when it has neither).
fn target_file(target: &str) -> &str {
    if let Some((file, _)) = target.split_once("::") {
        return file;
    }
    match target.rsplit_once(':') {
        Some((file, line)) if !line.is_empty() && line.bytes().all(|b| b.is_ascii_digit()) => file,
        _ => target,
    }
}

/// True when `message` names `target` at a token boundary (`a.py:3` must not match `a.py:30`).
fn names(message: &str, target: &str) -> bool {
    message.match_indices(target).any(|(at, _)| {
        message[at + target.len()..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric() && c != '_')
    })
}

/// The verdict on `target` from the document's CAP001 findings and the model's exceptions.
pub fn why_of(doc: &Value, exceptions: &[Value], target: &str) -> WhyData {
    let mut verdict = "allowed";
    let mut findings = Vec::new();
    for f in doc["findings"].as_array().into_iter().flatten() {
        let message = f["message"].as_str().unwrap_or_default();
        if f["rule"] != "CAP001" || !names(message, target) {
            continue;
        }
        if f["severity"] == "error" {
            verdict = "denied";
        } else if verdict == "allowed" {
            verdict = "unknown";
        }
        findings.push(message.to_owned());
    }
    let exceptions = exceptions
        .iter()
        .filter(|e| e["rule"] == "CAP001")
        .map(|e| {
            format!(
                "{} {} ({}:{})",
                e["kind"].as_str().unwrap_or("accept"),
                e["on"].as_str().unwrap_or_default(),
                e["file"].as_str().unwrap_or_default(),
                e["line"]
            )
        })
        .collect();
    WhyData {
        target: target.to_owned(),
        verdict: verdict.to_owned(),
        findings,
        exceptions,
        owners: Vec::new(),
    }
}

// frob:ticket 01M9PV5ZVRKCVKYK3B9J6C84MV
/// Refuses a `file::symbol` the file does not define and a `file:line` past its last line.
///
/// The symbol check reads the file's parsed symbols, and only when it parsed completely: a file
/// with no adapter or with parse holes cannot prove a symbol absent, so it is let through.
fn check_target_exists(root: &std::path::Path, target: &str) -> Result<(), CliError> {
    let file = target_file(target);
    let Some(rest) = target.get(file.len()..).filter(|r| !r.is_empty()) else {
        return Ok(());
    };
    let Ok(text) = std::fs::read_to_string(root.join(file)) else {
        return Ok(());
    };
    if let Some(symbol) = rest.strip_prefix("::") {
        let entry = gob_walk::FileEntry {
            path: file.to_owned(),
            size: text.len() as u64,
            digest: gob_walk::Digest::of(text.as_bytes()),
            language: gob_walk::LanguageHint::from_path(file),
        };
        let parsed = gob_symbols::extract_file(&entry, &text);
        if !matches!(parsed.parse_status, gob_symbols::ParseStatus::Complete) {
            return Ok(());
        }
        let want = gob_symbols::Symref::parse(target)
            .unwrap_or_else(|_| gob_symbols::Symref::symbol(file, vec![symbol.to_owned()]));
        let found = parsed
            .symbols
            .iter()
            .any(|s| s.symref.segments().ends_with(want.segments()));
        if !found {
            return Err(CliError::Usage(format!(
                "`{target}` names no symbol: `{file}` defines no `{symbol}`; give `file:line` or `file::symbol`"
            )));
        }
    } else if let Some(line) = rest.strip_prefix(':').and_then(|l| l.parse::<usize>().ok()) {
        let lines = text.lines().count();
        if line == 0 || line > lines {
            return Err(CliError::Usage(format!(
                "`{target}` names line {line}, but `{file}` has {lines} line(s)"
            )));
        }
    }
    Ok(())
}

// frob:ticket 01M9PV5ZVRKCVKYK3B9J6C84MV
/// The `owns` rows of the binding that cover `target`: the whole file, or the named symbol.
// frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
fn owners_of(bindings: &[Value], target: &str) -> Vec<String> {
    let file = target_file(target);
    let symbol = target.contains("::");
    let mut out: Vec<String> = bindings
        .iter()
        .filter(|r| r["role"] == "owns")
        .filter_map(|r| {
            let id = r["identity"].as_str()?;
            let covers = if symbol {
                id == target || id == file
            } else {
                id.split("::").next() == Some(file)
            };
            covers.then(|| format!("{} owns {id}", r["item"].as_str().unwrap_or("?")))
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn doc() -> Value {
        json!({"findings": [
            {"rule": "CAP001", "severity": "error",
             "message": "`node/a` uses `fs.write` with no grant (1 use(s)): src/x.py:3 open; narrowest grant: may fs.write(\"o\") at \"src/x.py::f\";"},
            {"rule": "CAP001", "severity": "unresolved", "message": "`net.connect` may be used: src/y.py:7 get"}
        ]})
    }

    // frob:tests crates/grimble/src/why_cmd.rs::why_of
    #[test]
    fn denied_site_names_the_grant() {
        let d = why_of(&doc(), &[], "src/x.py:3");
        assert_eq!(d.verdict, "denied");
        assert!(d.findings[0].contains("narrowest grant: may fs.write"));
    }

    // frob:tests crates/grimble/src/why_cmd.rs::target_file
    #[test]
    fn target_file_strips_line_and_symbol() {
        assert_eq!(target_file("src/x.py:30"), "src/x.py");
        assert_eq!(target_file("src/x.py::f"), "src/x.py");
        assert_eq!(target_file("bad"), "bad");
    }

    // frob:tests crates/grimble/src/why_cmd.rs::why_of
    #[test]
    fn unknown_allowed_and_boundary() {
        assert_eq!(why_of(&doc(), &[], "src/y.py:7").verdict, "unknown");
        assert_eq!(why_of(&doc(), &[], "src/x.py:30").verdict, "allowed");
        assert_eq!(why_of(&doc(), &[], "src/z.py:1").verdict, "allowed");
    }

    // frob:tests crates/grimble/src/why_cmd.rs::check_target_exists
    #[test]
    fn missing_symbol_and_past_end_line_are_usage_errors() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.py"), "def f():\n    pass\n").unwrap();
        let err = |t: &str| check_target_exists(dir.path(), t).unwrap_err().to_string();
        assert!(err("a.py::nonexistent").contains("defines no `nonexistent`"));
        assert!(err("a.py:9999").contains("2 line(s)"));
        assert!(err("a.py:0").contains("line 0"));
        assert!(check_target_exists(dir.path(), "a.py::f").is_ok());
        assert!(check_target_exists(dir.path(), "a.py:2").is_ok());
        assert!(check_target_exists(dir.path(), "a.py").is_ok());
    }

    // frob:tests crates/grimble/src/why_cmd.rs::owners_of
    #[test]
    fn allowed_names_the_owner() {
        let rows = vec![json!({"role": "owns", "item": "node/api", "identity": "src/a.py"})];
        assert_eq!(
            owners_of(&rows, "src/a.py:3"),
            vec!["node/api owns src/a.py"]
        );
        assert_eq!(
            owners_of(&rows, "src/a.py::f"),
            vec!["node/api owns src/a.py"]
        );
        assert!(owners_of(&rows, "src/b.py:3").is_empty());
    }
}
