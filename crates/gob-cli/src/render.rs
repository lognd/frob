//! Rendering and the single place that writes to stdout and stderr.

use std::fmt::Write as _;

use gob_diagnostics::{
    ColorChoice, Envelope, EnvelopeError, ExitCode, FindingRecord, MemorySources, Report,
    TextOptions, TextOrigin, escape_text, render_text,
};
use gob_rules::Registry;
use gob_term::{Capabilities, EnvSnapshot, Palette, Role, StreamFacts};
use serde::Serialize;
use serde_json::Value;

use crate::command::Erased;
use crate::error::{CliError, FindingsFailure};
use crate::next_command::{FailureCrumbs, fill};

/// The finished result of one invocation, not yet written anywhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Execution {
    pub exit: i32,
    pub stdout: String,
    pub stderr: String,
    /// Set by `serve`: run the MCP loop in this directory instead of writing.
    pub serve_cwd: Option<std::path::PathBuf>,
}

impl Execution {
    /// Stdout only, exit 0.
    pub(crate) fn out(stdout: String) -> Self {
        Self {
            exit: ExitCode::Ok.code(),
            stdout,
            stderr: String::new(),
            serve_cwd: None,
        }
    }

    /// Hand control to the MCP loop rooted at `cwd`.
    pub(crate) fn serving(cwd: std::path::PathBuf) -> Self {
        Self {
            serve_cwd: Some(cwd),
            ..Self::out(String::new())
        }
    }
}

/// Which standard stream a styled rendering is destined for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stream {
    Stdout,
    Stderr,
}

/// Colour for the gob-cli text views: paints only on a colour-capable terminal stream.
#[derive(Debug, Clone)]
struct Style {
    palette: Palette,
}

impl Style {
    /// No colour: every paint is the identity.
    fn plain() -> Self {
        Self {
            palette: Palette::plain(),
        }
    }

    /// Full colour, regardless of the environment (tests).
    #[cfg(test)]
    fn colored() -> Self {
        Self {
            palette: Palette::colored(),
        }
    }

    /// Decide from an environment and terminal facts whether `stream` gets colour (pure).
    fn detect(env: &EnvSnapshot, stdout_tty: bool, stderr_tty: bool, stream: Stream) -> Self {
        let caps = Capabilities::detect(
            env,
            StreamFacts {
                stdout_tty,
                stderr_tty,
                width: None,
            },
        );
        let color = match stream {
            Stream::Stdout => caps.stdout.color,
            Stream::Stderr => caps.stderr.color,
        };
        tracing::debug!(?stream, color, "gob-cli style detected");
        if color {
            Self {
                palette: Palette::colored(),
            }
        } else {
            Self::plain()
        }
    }

    /// Detect from the live process environment and terminals.
    fn for_stream(stream: Stream) -> Self {
        use std::io::IsTerminal as _;
        Self::detect(
            &EnvSnapshot::from_process(),
            std::io::stdout().is_terminal(),
            std::io::stderr().is_terminal(),
            stream,
        )
    }

    /// Wrap `text` in the style of `role` (plain text without colour).
    fn paint(&self, role: Role, text: &str) -> String {
        self.palette.paint(role, text)
    }
}

/// The envelope plus the verb name and `already` marker (docs/design/shared/cli-contract.md section 2).
#[derive(Serialize)]
struct Wire<'a> {
    verb: Option<&'a str>,
    already: bool,
    #[serde(flatten)]
    envelope: Envelope<Value>,
}

fn to_json(wire: &Wire<'_>) -> String {
    let mut out = serde_json::to_string(wire).unwrap_or_else(|e| {
        unreachable!("string-keyed derived data serializes: {e}");
    });
    out.push('\n');
    out
}

/// Append `line` to `text` as its own final line, adding a newline first when `text` lacks one.
pub(crate) fn append_line(text: &mut String, line: &str) {
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(line);
    text.push('\n');
}

/// Render a successful verb.
// frob:ticket 01M9NHZRAFWTE6E93KQWTCV0TK
pub(crate) fn success(
    verb: &str,
    erased: Erased,
    json: bool,
    quiet: bool,
    color: ColorChoice,
    audience: gob_rules::Audience,
) -> Execution {
    let registry = Registry::global();
    let sources = MemorySources::new();
    if json {
        let records = erased
            .findings
            .iter()
            .map(|f| FindingRecord::from_finding_for(f, &sources, registry, audience))
            .collect();
        let mut envelope = Envelope::success(erased.data, records)
            .with_freshness(erased.freshness)
            .with_next_command(erased.next_command);
        envelope.warnings = erased.warnings;
        let wire = Wire {
            verb: Some(verb),
            already: erased.already,
            envelope,
        };
        return Execution::out(to_json(&wire));
    }
    if quiet {
        tracing::debug!(verb, "quiet: text output suppressed");
        return Execution::out(String::new());
    }
    let mut out = if let Some(rows) = &erased.rendered {
        tracing::debug!(verb, rows = rows.len(), "text view: pre-rendered rows, raw");
        rows.iter().fold(String::new(), |mut acc, row| {
            acc.push_str(row);
            acc.push('\n');
            acc
        })
    } else {
        let style = Style::for_stream(Stream::Stdout);
        let mut head = format!(
            "{verb}: {}{}\n",
            style.paint(Role::Ok, "ok"),
            if erased.already { " (already)" } else { "" }
        );
        value_lines_styled(&erased.data, 1, &mut head, &style);
        head
    };
    for w in &erased.warnings {
        writeln!(out, "warning: {}", escape_text(w)).ok();
    }
    if !erased.findings.is_empty() {
        out.push('\n');
        let report = Report {
            findings: &erased.findings,
            sources: &sources,
        };
        out.push_str(&render_text(
            &report,
            &TextOptions {
                color,
                snippets: false,
            },
        ));
    }
    // frob:ticket 01MA5Z0TQ3KWF0HWQNKS2EGF67
    if let Some(next) = &erased.next_command {
        append_line(&mut out, &format!("next: {}", escape_text(&next.render())));
    }
    Execution::out(out)
}

/// Render a failure: JSON envelope on stdout, plain text on stderr; `crumbs` fill in `next_command`.
pub(crate) fn failure(
    verb: Option<&str>,
    err: &CliError,
    json: bool,
    crumbs: &FailureCrumbs,
) -> Execution {
    let style = if json {
        Style::plain()
    } else {
        Style::for_stream(Stream::Stderr)
    };
    failure_styled(verb, err, json, &style, crumbs)
}

/// [`failure`] with an explicit style, so the layout is testable without a terminal.
fn failure_styled(
    verb: Option<&str>,
    err: &CliError,
    json: bool,
    style: &Style,
    crumbs: &FailureCrumbs,
) -> Execution {
    let exit = err.exit_code().code();
    if let (CliError::Gate { data, warnings, .. }, true) = (err, json) {
        let mut envelope = Envelope::success(data.clone(), Vec::new());
        envelope.warnings.clone_from(warnings);
        return json_execution(verb, envelope, exit);
    }
    let body = envelope_error(err, crumbs);
    if json {
        json_failure(verb, err, body, exit)
    } else {
        text_failure(err, &body, style, exit)
    }
}

/// An execution whose stdout is the JSON wire form of `envelope`.
fn json_execution(verb: Option<&str>, envelope: Envelope<Value>, exit: i32) -> Execution {
    let wire = Wire {
        verb,
        already: false,
        envelope,
    };
    Execution {
        exit,
        stdout: to_json(&wire),
        stderr: String::new(),
        serve_cwd: None,
    }
}

/// The JSON failure envelope for `err`, carrying its findings when it has any.
fn json_failure(verb: Option<&str>, err: &CliError, body: EnvelopeError, exit: i32) -> Execution {
    let mut envelope = Envelope::failure(body);
    if let CliError::Findings(f) = err {
        let FindingsFailure {
            data,
            findings,
            warnings,
            ..
        } = &**f;
        tracing::debug!(
            findings = findings.len(),
            "failure envelope carries findings"
        );
        envelope.data = Some(data.clone());
        envelope.findings.clone_from(findings);
        envelope.warnings.clone_from(warnings);
    }
    json_execution(verb, envelope, exit)
}

/// The human failure text on stderr: code and message, findings detail, remedy, human-only note.
///
/// Every string here can carry text other people wrote (a config key, a tracked file name, a parse source
/// line), so each goes through [`escape_text`] once, at this boundary: control, bidi and invisible characters
/// become visible escapes and only newlines stay. JSON failure output keeps the exact strings.
// frob:ticket 01M91ZHG4G0D1VSY0FCX3CNNZ3
fn text_failure(err: &CliError, body: &EnvelopeError, style: &Style, exit: i32) -> Execution {
    let mut text = format!(
        "{}: {}\n",
        style.paint(Role::Error, &format!("error[{}]", escape_text(&body.code))),
        escape_text(&body.message)
    );
    let mut report = String::new();
    if let CliError::Findings(f) = err {
        // frob:ticket 01M96D340GVHZPT9MFQ89MSV0S
        let target = if f.detail_on_stdout {
            &mut report
        } else {
            &mut text
        };
        target.push_str(&escape_text(&f.detail));
        target.push('\n');
    }
    // frob:ticket 01M8MRTDGQ0B11WWQ45XJB9SY4
    // A failed gate keeps its warnings (a weakened-policy header must not vanish on the run that fails).
    let warnings = match err {
        CliError::Gate { warnings, .. } => warnings.as_slice(),
        CliError::Findings(f) => f.warnings.as_slice(),
        _ => &[],
    };
    for w in warnings {
        writeln!(text, "warning: {}", escape_text(w)).ok();
    }
    if let Some(remedy) = &body.remedy {
        writeln!(text, "  remedy: {}", escape_text(remedy)).ok();
    }
    // frob:ticket 01MA5Z0TQ3KWF0HWQNKS2EGF67
    if let Some(line) = next_line(body) {
        writeln!(text, "  {line}").ok();
    }
    if body.requires_human {
        text.push_str(
            "  requires_human: a person must do this; an agent must stop and tell the user\n",
        );
    }
    Execution {
        exit,
        stdout: report,
        stderr: text,
        serve_cwd: None,
    }
}

// frob:ticket 01MA5Z0TQ3KWF0HWQNKS2EGF67
/// The text failure's pointer beyond `remedy`: a usage error's `example:`, else `next:` when the
/// error has a next command but no remedy text already naming it.
fn next_line(body: &EnvelopeError) -> Option<String> {
    if let Some(example) = &body.example {
        return Some(format!("example: {}", escape_text(example)));
    }
    let next = body
        .next_command
        .as_ref()
        .filter(|_| body.remedy.is_none())?;
    Some(format!("next: {}", escape_text(&next.render())))
}

// frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
/// The agent view of a text failure: one `code, next command, topic` line, then a one-line `why:`.
///
/// No paragraph and no human-only advice: the next command is the structured remedy, else the
/// remedy text, else `<product> next` (the verb that never fails); a step only a person can take
/// says so instead of naming a command. Findings detail is kept on its stream, since it is data.
pub(crate) fn agent_failure(product: &str, err: &CliError, crumbs: &FailureCrumbs) -> Execution {
    let body = envelope_error(err, crumbs);
    let next = if body.requires_human {
        "none: a person must act; stop and tell the user".to_owned()
    } else if let Some(c) = &body.next_command {
        c.render()
    } else {
        body.remedy
            .clone()
            .unwrap_or_else(|| format!("{product} next"))
    };
    let mut stderr = String::new();
    writeln!(
        stderr,
        "{}, {}, {product} tutorial first",
        escape_text(&body.code),
        escape_text(&next)
    )
    .ok();
    let why = body.message.lines().next().unwrap_or_default();
    writeln!(stderr, "why: {}", escape_text(why)).ok();
    let mut stdout = String::new();
    if let CliError::Findings(f) = err {
        let target = if f.detail_on_stdout {
            &mut stdout
        } else {
            &mut stderr
        };
        target.push_str(&escape_text(&f.detail));
        target.push('\n');
    }
    tracing::debug!(code = %body.code, "agent failure line");
    Execution {
        exit: err.exit_code().code(),
        stdout,
        stderr,
        serve_cwd: None,
    }
}

/// The envelope error body for any [`CliError`], its `next_command` filled in from `crumbs`.
pub(crate) fn envelope_error(err: &CliError, crumbs: &FailureCrumbs) -> EnvelopeError {
    let mut body = match err {
        CliError::Refusal(r) => EnvelopeError::from(r),
        CliError::Usage(m) => plain("E-USAGE", m.clone()),
        CliError::Negative(m) | CliError::Gate { message: m, .. } => plain("E-NEGATIVE", m.clone()),
        CliError::Findings(f) => EnvelopeError {
            next_command: f.next_command.clone(),
            ..plain("E-NEGATIVE", f.summary.clone())
        },
        CliError::Internal(e) => plain("E-INTERNAL", e.to_string()),
    };
    fill(&mut body, is_usage(err), crumbs);
    body
}

// frob:ticket 01MA5Z0TQ3KWF0HWQNKS2EGF67
/// True for a usage error: bad flags or input, whose next command is the verb's example.
pub(crate) fn is_usage(err: &CliError) -> bool {
    match err {
        CliError::Usage(_) => true,
        CliError::Refusal(r) => r.class == gob_diagnostics::RefusalClass::UsageError,
        _ => false,
    }
}

fn plain(code: &str, message: String) -> EnvelopeError {
    EnvelopeError {
        code: code.to_owned(),
        message,
        // frob:ticket 01M4S1YMTPRCGNHN585C78QET8
        message_origin: TextOrigin::Host,
        remedy: None,
        next_command: None,
        example: None,
        retryable: false,
        requires_human: false,
    }
}

/// Indented `key: value` lines for a JSON value (the text view of `data`).
#[cfg(test)]
pub(crate) fn value_lines(value: &Value, depth: usize, out: &mut String) {
    value_lines_styled(value, depth, out, &Style::plain());
}

/// [`value_lines`] with keys dimmed and status words coloured by `style`.
fn value_lines_styled(value: &Value, depth: usize, out: &mut String, style: &Style) {
    let pad = "  ".repeat(depth);
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                if is_scalar(v) {
                    writeln!(
                        out,
                        "{pad}{}: {}",
                        style.paint(Role::Dim, k),
                        status_scalar(v, style)
                    )
                    .ok();
                } else {
                    writeln!(out, "{pad}{}:", style.paint(Role::Dim, k)).ok();
                    value_lines_styled(v, depth + 1, out, style);
                }
            }
        }
        Value::Array(items) => {
            for v in items {
                if is_scalar(v) {
                    writeln!(out, "{pad}- {}", status_scalar(v, style)).ok();
                } else {
                    writeln!(out, "{pad}-").ok();
                    value_lines_styled(v, depth + 1, out, style);
                }
            }
        }
        other => {
            writeln!(out, "{pad}{}", status_scalar(other, style)).ok();
        }
    }
}

fn is_scalar(v: &Value) -> bool {
    !matches!(v, Value::Object(_) | Value::Array(_))
}

/// A scalar as text, coloured when it is a bare status word.
fn status_scalar(v: &Value, style: &Style) -> String {
    let text = scalar(v);
    let role = match text.as_str() {
        "ok" | "clean" | "passed" | "done" | "closed" | "landed" | "approved" => Some(Role::Ok),
        "error" | "failed" | "denied" | "blocked" | "refused" => Some(Role::Error),
        "warning" | "stale" | "skipped" | "snoozed" => Some(Role::Warn),
        _ => None,
    };
    role.map_or(text.clone(), |r| style.paint(r, &text))
}

// frob:ticket 01M9NHZRAFWTE6E93KQWTCV0TK
fn scalar(v: &Value) -> String {
    match v {
        Value::String(s) => escape_text(s).into_owned(),
        Value::Null => "none".to_owned(),
        other => other.to_string(),
    }
}

/// The one function that writes to the process's stdout and stderr.
///
/// Broken pipes and other write failures are logged, never panics: the exit
/// code is the contract, not the bytes.
pub(crate) fn emit(exec: &Execution) {
    // frob:defer LOG001 because="the one place the CLI writes its rendered result to stdout" ticket=01M79PWQP03T5YH7QVM72KW077
    write_quietly(&mut std::io::stdout().lock(), &exec.stdout, "stdout");
    // frob:defer LOG001 because="the one place the CLI writes its rendered diagnostics to stderr" ticket=01M79PWQP03T5YH7QVM72KW077
    write_quietly(&mut std::io::stderr().lock(), &exec.stderr, "stderr");
}

/// Write `text` and flush; a reader that closed the pipe early (`| head`) is
/// not a fault, so a broken pipe is silent and any other failure is logged.
// frob:ticket 01M9P49FBDMD7M29KGT7CK94B1
fn write_quietly(out: &mut impl std::io::Write, text: &str, stream: &str) {
    if let Some(e) = write_failure(out, text) {
        tracing::warn!(error = %e, stream, "writing output failed");
    }
}

/// The failure of writing `text` to `out` that deserves a log line: none for success or a broken pipe.
// frob:ticket 01M9P49FBDMD7M29KGT7CK94B1
fn write_failure(out: &mut impl std::io::Write, text: &str) -> Option<std::io::Error> {
    out.write_all(text.as_bytes())
        .and_then(|()| out.flush())
        .err()
        .filter(|e| e.kind() != std::io::ErrorKind::BrokenPipe)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gob_diagnostics::{Refusal, RefusalClass};
    use gob_rules::{Audience, Finding};

    struct Closed(std::io::ErrorKind);
    impl std::io::Write for Closed {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(self.0.into())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    // frob:ticket 01M9P49FBDMD7M29KGT7CK94B1
    // frob:tests crates/gob-cli/src/render.rs::write_failure
    #[test]
    fn a_broken_pipe_is_silent_and_other_failures_are_reported() {
        let pipe = write_failure(&mut Closed(std::io::ErrorKind::BrokenPipe), "x");
        assert!(pipe.is_none(), "{pipe:?}");
        let other = write_failure(&mut Closed(std::io::ErrorKind::Other), "x");
        assert_eq!(other.map(|e| e.kind()), Some(std::io::ErrorKind::Other));
        write_quietly(&mut Closed(std::io::ErrorKind::Other), "x", "stdout");
    }

    // frob:ticket 01M62W1RDJQXY7GD8CW13J001Y
    #[test]
    fn a_colour_terminal_styles_the_error_code_and_plain_is_byte_identical() {
        let err = CliError::Negative("nope".to_owned());
        let plain = failure_styled(
            Some("v"),
            &err,
            false,
            &Style::plain(),
            &FailureCrumbs::NONE,
        );
        assert_eq!(plain.stderr, "error[E-NEGATIVE]: nope\n");
        let colour = failure_styled(
            Some("v"),
            &err,
            false,
            &Style::colored(),
            &FailureCrumbs::NONE,
        );
        assert!(colour.stderr.contains("\x1b["), "{:?}", colour.stderr);
        assert!(colour.stderr.contains("error[E-NEGATIVE]"));
        assert_eq!(colour.exit, plain.exit);
        assert_eq!(colour.exit, 1);
    }

    // frob:ticket 01M62W1RDJQXY7GD8CW13J001Y
    #[test]
    fn style_detection_honours_tty_no_color_and_dumb() {
        let env = |p: &[(&str, &str)]| EnvSnapshot::from_pairs(p.iter().copied());
        let on = |e: &EnvSnapshot, so, se, s| Style::detect(e, so, se, s).paint(Role::Ok, "x");
        let tty = env(&[("TERM", "xterm")]);
        assert!(on(&tty, false, true, Stream::Stderr).contains('\x1b'));
        assert!(!on(&tty, true, false, Stream::Stderr).contains('\x1b'));
        assert!(on(&tty, true, false, Stream::Stdout).contains('\x1b'));
        assert_eq!(on(&tty, false, false, Stream::Stdout), "x");
        let nc = env(&[("TERM", "xterm"), ("NO_COLOR", "1")]);
        assert_eq!(on(&nc, true, true, Stream::Stderr), "x");
        assert_eq!(
            on(&env(&[("TERM", "dumb")]), true, true, Stream::Stdout),
            "x"
        );
    }

    // frob:ticket 01M9NHZRAFWTE6E93KQWTCV0TK
    // frob:tests crates/gob-cli/src/render.rs::scalar
    #[test]
    fn value_lines_escape_escape_sequences_in_strings() {
        let v = serde_json::json!({"title": "a\u{1b}[2J\u{1b}]0;pwn\u{7}b"});
        let mut out = String::new();
        value_lines(&v, 1, &mut out);
        assert!(!out.contains('\x1b') && !out.contains('\x07'), "{out:?}");
        assert!(out.contains("\\u{1b}[2J"));
    }

    // frob:ticket 01M62W1RDJQXY7GD8CW13J001Y
    #[test]
    fn value_lines_colours_keys_and_status_only_with_a_style() {
        let v = serde_json::json!({"n": 1, "state": "closed"});
        let mut plain = String::new();
        value_lines(&v, 1, &mut plain);
        assert_eq!(plain, "  n: 1\n  state: closed\n");
        let mut col = String::new();
        value_lines_styled(&v, 1, &mut col, &Style::colored());
        assert!(col.contains('\x1b'));
        assert!(col.contains("closed"));
    }

    // frob:ticket 01M41B2P3B5KVG5FJ5B0X2ANR8
    #[test]
    fn rendered_rows_print_raw_in_text_and_stay_out_of_json() {
        let erased = || Erased {
            data: serde_json::json!({"k": 1}),
            findings: Vec::new(),
            warnings: Vec::new(),
            already: false,
            rendered: Some(vec!["a  b".to_owned(), "c".to_owned()]),
            freshness: None,
            next_command: None,
        };
        let text = success(
            "v",
            erased(),
            false,
            false,
            ColorChoice::Never,
            Audience::Human,
        );
        assert_eq!(text.stdout, "a  b\nc\n");
        let json = success(
            "v",
            erased(),
            true,
            false,
            ColorChoice::Never,
            Audience::Human,
        );
        let v: Value = serde_json::from_str(&json.stdout).unwrap();
        assert_eq!(v["data"], serde_json::json!({"k": 1}));
    }

    // frob:ticket 01M63B7F02SKSJCQG7TMXQ4HW5
    // frob:tests crates/gob-cli/src/render.rs::success
    #[test]
    fn heuristic_finding_message_follows_audience_and_carries_nature() {
        let note = gob_rules::HeuristicNote::new(
            "COH003".parse().unwrap(),
            "cohesion 0.2 is below the 0.4 threshold.",
        );
        let render = |audience| {
            let f = Finding::heuristic(&note, audience, None, "src/a.rs");
            let e = Erased {
                data: serde_json::json!({}),
                findings: vec![f],
                warnings: Vec::new(),
                already: false,
                rendered: None,
                freshness: None,
                next_command: None,
            };
            let out = success("v", e, true, false, ColorChoice::Never, audience);
            let v: Value = serde_json::from_str(&out.stdout).unwrap();
            v["findings"][0].clone()
        };
        let agent = render(Audience::Agent);
        let human = render(Audience::Human);
        assert_eq!(agent["nature"], "heuristic");
        assert_eq!(agent["waivable_by"], "human");
        assert!(!agent["message"].as_str().unwrap().contains("frob:waive"));
        assert!(human["message"].as_str().unwrap().contains("frob:waive"));
        assert_eq!(agent["fingerprint"], human["fingerprint"]);
    }

    // frob:ticket 01M3ZX87VKDKC0N65NH77EBEJP
    #[test]
    fn append_line_ends_the_text_with_the_line() {
        let mut s = "a".to_owned();
        append_line(&mut s, "next: x");
        assert_eq!(s, "a\nnext: x\n");
    }

    // frob:ticket 01M3ZX87VKDKC0N65NH77EBEJP
    #[test]
    fn append_line_ends_the_text_with_the_line_part_2() {
        let mut e = String::new();
        append_line(&mut e, "next: y");
        assert_eq!(e, "next: y\n");
    }

    // frob:ticket 01M3Z713YNM5666B7YFEHPFVKD
    #[test]
    fn a_gate_failure_keeps_its_data_in_json_and_exits_one() {
        let err = CliError::Gate {
            message: "1 error".to_owned(),
            data: serde_json::json!({"answer": 42}),
            warnings: vec!["w".to_owned()],
        };
        let exec = failure(Some("check"), &err, true, &FailureCrumbs::NONE);
        assert_eq!(exec.exit, 1);
        let v: Value = serde_json::from_str(&exec.stdout).unwrap();
        assert_eq!(v["ok"], true);
        assert_eq!(v["data"]["answer"], 42);
        assert_eq!(v["warnings"][0], "w");
        let text = failure(Some("check"), &err, false, &FailureCrumbs::NONE);
        assert_eq!(text.exit, 1);
        assert!(text.stderr.contains("1 error"));
        assert!(text.stderr.contains("warning: w"), "{}", text.stderr);
    }

    // frob:ticket 01M4FCZ19XSPWE1EDABY6GKQPS
    #[test]
    fn a_findings_failure_carries_structured_findings_in_json() {
        let sources = MemorySources::new();
        let finding = gob_rules::Finding::new(
            "TICK001".parse().unwrap(),
            gob_rules::Severity::Error,
            None,
            "bad",
            "a.rs",
        );
        let record = FindingRecord::from_finding(&finding, &sources, Registry::global());
        let err = CliError::Findings(Box::new(FindingsFailure {
            summary: "1 error(s)".to_owned(),
            detail: "TICK001 bad".to_owned(),
            detail_on_stdout: false,
            data: serde_json::json!({"n": 1}),
            findings: vec![record],
            warnings: Vec::new(),
            next_command: None,
        }));
        let exec = failure(Some("check"), &err, true, &FailureCrumbs::NONE);
        assert_eq!(exec.exit, 1);
        let v: Value = serde_json::from_str(&exec.stdout).unwrap();
        assert_eq!(v["ok"], false);
        assert_eq!(v["findings"].as_array().unwrap().len(), 1);
        assert_eq!(v["findings"][0]["rule"], "TICK001");
        assert_eq!(v["error"]["message"], "1 error(s)");
        assert_eq!(v["data"]["n"], 1);
        let text = failure(Some("check"), &err, false, &FailureCrumbs::NONE);
        assert!(text.stderr.contains("TICK001 bad"));
    }
    /// Hostile text: a title rewrite, a clear-screen CSI and a bell.
    const HOSTILE: &str = "x\u{1b}]0;pwn\u{7}y\u{1b}[2Jz";

    fn assert_no_raw_terminal_bytes(stderr: &str) {
        assert!(!stderr.contains('\u{1b}'), "{stderr:?}");
        assert!(!stderr.contains('\u{7}'), "{stderr:?}");
        assert!(stderr.contains(r"\u{1b}"), "{stderr:?}");
    }

    fn findings_failure(detail: &str, warnings: Vec<String>) -> CliError {
        CliError::Findings(Box::new(FindingsFailure {
            summary: "s".to_owned(),
            detail: detail.to_owned(),
            detail_on_stdout: false,
            data: serde_json::json!({}),
            findings: Vec::new(),
            warnings,
            next_command: None,
        }))
    }

    // frob:ticket 01MA5Z1BXFPVAFCVBA1BM34T31
    // frob:tests crates/gob-cli/src/render.rs::envelope_error
    #[test]
    fn a_findings_failure_carries_its_next_command_and_the_text_view_prints_it() {
        let mut err = findings_failure("detail", Vec::new());
        if let CliError::Findings(f) = &mut err {
            f.next_command =
                Some(gob_diagnostics::RemedyCommand::new("frob", "explain").arg("DOC001"));
        }
        let body = envelope_error(&err, &FailureCrumbs::NONE);
        assert_eq!(body.code, "E-NEGATIVE");
        let next = body.next_command.expect("next_command");
        assert_eq!(next.render(), "frob explain DOC001");
        let text = failure(Some("check"), &err, false, &FailureCrumbs::NONE);
        assert!(
            text.stderr.contains("next: frob explain DOC001"),
            "{}",
            text.stderr
        );
    }

    // frob:ticket 01M91ZHG4G0D1VSY0FCX3CNNZ3
    #[test]
    fn a_failure_message_never_prints_terminal_control_bytes() {
        let err = CliError::Negative(HOSTILE.to_owned());
        let exec = failure_styled(
            Some("v"),
            &err,
            false,
            &Style::plain(),
            &FailureCrumbs::NONE,
        );
        assert_no_raw_terminal_bytes(&exec.stderr);
    }

    // frob:ticket 01M91ZHG4G0D1VSY0FCX3CNNZ3
    #[test]
    fn a_failure_detail_never_prints_terminal_control_bytes() {
        let err = findings_failure(&format!("line one\n{HOSTILE}"), Vec::new());
        let exec = failure_styled(
            Some("v"),
            &err,
            false,
            &Style::plain(),
            &FailureCrumbs::NONE,
        );
        assert_no_raw_terminal_bytes(&exec.stderr);
        assert!(exec.stderr.contains("line one\n"), "{:?}", exec.stderr);
    }

    // frob:ticket 01M91ZHG4G0D1VSY0FCX3CNNZ3
    #[test]
    fn a_failure_warning_never_prints_terminal_control_bytes() {
        let err = findings_failure("d", vec![HOSTILE.to_owned()]);
        let exec = failure_styled(
            Some("v"),
            &err,
            false,
            &Style::plain(),
            &FailureCrumbs::NONE,
        );
        assert_no_raw_terminal_bytes(&exec.stderr);
    }

    // frob:ticket 01M91ZHG4G0D1VSY0FCX3CNNZ3
    #[test]
    fn a_failure_remedy_never_prints_terminal_control_bytes() {
        let refusal = Refusal::new("E-X", RefusalClass::GuardNeedsAction, "m").with_remedy(HOSTILE);
        let exec = failure_styled(
            Some("v"),
            &CliError::Refusal(refusal),
            false,
            &Style::plain(),
            &FailureCrumbs::NONE,
        );
        assert_no_raw_terminal_bytes(&exec.stderr);
    }

    // frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
    // frob:tests crates/gob-cli/src/render.rs::agent_failure
    #[test]
    fn an_agent_failure_is_one_code_next_topic_line_and_a_why() {
        let command = gob_diagnostics::RemedyCommand::new("frob", "init");
        let refusal = Refusal::new(
            "E-NO-CONFIG",
            RefusalClass::GuardNeedsAction,
            "no frob.toml\nlong paragraph",
        )
        .with_command(command);
        let exec = agent_failure("frob", &CliError::Refusal(refusal), &FailureCrumbs::NONE);
        assert_eq!(
            exec.stderr,
            "E-NO-CONFIG, frob init, frob tutorial first\nwhy: no frob.toml\n"
        );
        assert_eq!(exec.exit, 3);
    }

    // frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
    // frob:tests crates/gob-cli/src/render.rs::agent_failure
    #[test]
    fn an_agent_failure_without_a_command_points_at_next() {
        let bare = agent_failure(
            "grimble",
            &CliError::Negative("1 error".to_owned()),
            &FailureCrumbs::NONE,
        );
        assert!(
            bare.stderr
                .starts_with("E-NEGATIVE, grimble next, grimble tutorial first\n"),
            "{}",
            bare.stderr
        );
    }

    // frob:ticket 01MA5YTRWWY32X2W3C0BXPT9RV
    // frob:tests crates/gob-cli/src/render.rs::agent_failure
    #[test]
    fn an_agent_failure_a_person_must_act_on_says_so() {
        let human = Refusal::new("E-TRUST", RefusalClass::GuardNeedsAction, "m")
            .with_remedy("run it yourself")
            .requiring_human();
        let line = agent_failure("frob", &CliError::Refusal(human), &FailureCrumbs::NONE).stderr;
        assert!(
            line.starts_with("E-TRUST, none: a person must act"),
            "{line}"
        );
    }

    // frob:ticket 01M91ZHG4G0D1VSY0FCX3CNNZ3
    #[test]
    fn a_json_failure_keeps_the_exact_message() {
        let err = CliError::Negative(HOSTILE.to_owned());
        let exec = failure_styled(Some("v"), &err, true, &Style::plain(), &FailureCrumbs::NONE);
        let v: Value = serde_json::from_str(&exec.stdout).unwrap();
        assert_eq!(v["error"]["message"], HOSTILE);
    }
}
