//! Evidence providers: `nextest`, `pytest`, `vitest`, `jest`, `dotnet`, `command` and `file`.
//!
//! Each provider turns one measurement into a [`Capture`] (or a hashed file),
//! and [`build_record`] turns that into an [`EvidenceRecord`]: the transcript is
//! redacted with `gob_log::redact`, hashed with blake3 and stored inline or in
//! the blob store. Processes only ever run through `gob-exec` with a bounded
//! timeout.

use gob_path::Shown;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use frob_ledger::model::Stamp;
use gob_exec::{EnvPolicy, Outcome, Program, Runner, Spec};

use crate::attestation::escape_non_ascii;
use crate::error::{EvidenceError, Result};
use crate::record::{EvidenceRecord, NonPassingCounts, Provider, Status, digest_hex};
use crate::scrub::PathScrub;
use crate::store::{BlobStore, Stored};
use crate::workspace::Workspace;

impl Capture {
    /// Opt in: count the named non-passing kinds (`skipped`, `xfailed`, `xpassed`) as executed tests so they can satisfy evidence.
    ///
    /// The counts in `non_passing` are kept, so the record still reports them as a distinct state.
    /// Unknown kind names are ignored with a warning.
    pub fn admit_non_passing(&mut self, kinds: &[String]) {
        for kind in kinds {
            let names = match kind.as_str() {
                "skipped" => &self.non_passing.skipped,
                "xfailed" => &self.non_passing.xfailed,
                "xpassed" => &self.non_passing.xpassed,
                other => {
                    tracing::warn!(
                        kind = other,
                        "unknown non-passing kind in [tests] non_passing_counts"
                    );
                    continue;
                }
            };
            for name in names {
                if !self.tests.contains(name) {
                    self.tests.push(name.clone());
                }
            }
            tracing::info!(
                kind = kind.as_str(),
                count = names.len(),
                "non-passing tests admitted as executed"
            );
        }
    }
}

/// What one measured process produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capture {
    /// The exit code when the process exited normally.
    pub exit_code: Option<i32>,
    /// True when the process exited 0 and no test failed.
    pub passed: bool,
    /// False when the process timed out or died on a signal (the run is unmeasured).
    pub measured: bool,
    /// Names of the tests that executed.
    pub tests: Vec<String>,
    /// Names of the tests that failed, timed out or crashed (a subset of `tests`).
    pub failed_tests: Vec<String>,
    /// Outcomes that executed without passing or failing (skip, xfail, xpass); never in `tests`.
    pub non_passing: NonPassing,
    /// The redacted transcript.
    pub transcript: String,
}

// frob:ticket 01M1T07NW78MGWRF7HZQMPSRAV
/// Test outcomes that are neither a pass nor a failure; counted apart, and never evidence that a test passed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NonPassing {
    /// Tests that were skipped (not executed).
    pub skipped: Vec<String>,
    /// Tests that failed as expected (`xfail`).
    pub xfailed: Vec<String>,
    /// Tests marked `xfail` that passed anyway (`XPASS`, non-strict).
    pub xpassed: Vec<String>,
}

impl NonPassing {
    /// The per-kind counts, as a record carries them.
    pub fn counts(&self) -> NonPassingCounts {
        NonPassingCounts {
            skipped: self.skipped.len() as u64,
            xfailed: self.xfailed.len() as u64,
            xpassed: self.xpassed.len() as u64,
        }
    }

    /// The total number of non-passing outcomes across the three kinds.
    pub fn count(&self) -> usize {
        self.skipped.len() + self.xfailed.len() + self.xpassed.len()
    }
}

// frob:ticket 01M40P6CWYKN4V9HEBRXR3342F
/// Split `input` into arguments by POSIX shell quoting rules, without running a shell.
///
/// Whitespace separates words; `'...'` is literal; inside `"..."` a backslash escapes only
/// `"`, `\`, `$`, backtick and newline; outside quotes a backslash escapes the next character
/// (backslash-newline vanishes); an empty quoted pair is an empty word. Nothing is expanded:
/// `$`, `|`, `;`, globs and `#` are ordinary characters, so the result goes to `gob-exec` as an argument vector.
///
/// # Errors
///
/// [`EvidenceError::BadReference`] for an unterminated quote or a trailing backslash.
pub fn split_args(input: &str) -> Result<Vec<String>> {
    #[derive(Clone, Copy, PartialEq)]
    enum Mode {
        Bare,
        Single,
        Double,
    }
    let bad = |what: &str| {
        tracing::warn!(input, what, "unparseable evidence reference");
        EvidenceError::BadReference(format!("{what} in `{input}`"))
    };
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut mode = Mode::Bare;
    let mut started = false;
    let mut chars = input.chars();
    while let Some(ch) = chars.next() {
        match (mode, ch) {
            (Mode::Single, '\'') | (Mode::Double, '"') => mode = Mode::Bare,
            (Mode::Double, '\\') => match chars.next() {
                Some('\n') => {}
                Some(c @ ('"' | '\\' | '$' | '`')) => cur.push(c),
                Some(c) => {
                    cur.push('\\');
                    cur.push(c);
                }
                None => return Err(bad("unterminated quote")),
            },
            (Mode::Single | Mode::Double, c) => cur.push(c),
            (Mode::Bare, '\'') => {
                mode = Mode::Single;
                started = true;
            }
            (Mode::Bare, '"') => {
                mode = Mode::Double;
                started = true;
            }
            (Mode::Bare, '\\') => match chars.next() {
                Some('\n') => {}
                Some(c) => {
                    cur.push(c);
                    started = true;
                }
                None => return Err(bad("trailing backslash")),
            },
            (Mode::Bare, c) if c.is_whitespace() => {
                if started {
                    out.push(std::mem::take(&mut cur));
                    started = false;
                }
            }
            (Mode::Bare, c) => {
                cur.push(c);
                started = true;
            }
        }
    }
    if mode != Mode::Bare {
        return Err(bad("unterminated quote"));
    }
    if started {
        out.push(cur);
    }
    Ok(out)
}

/// The tests a nextest or pytest run reported: every executed name and the failing subset.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Parsed {
    /// Names of the tests that executed, in first-seen order.
    pub tests: Vec<String>,
    /// Names of the tests that failed, timed out or crashed.
    pub failed: Vec<String>,
    /// Skip, xfail and xpass outcomes, kept out of `tests` so they never satisfy evidence.
    pub non_passing: NonPassing,
    /// Names already in `tests`, so a repeat is found without a scan.
    seen_tests: std::collections::HashSet<String>,
    /// Names already in `failed`.
    seen_failed: std::collections::HashSet<String>,
}

impl Parsed {
    // frob:ticket 01M92Y1H7SRK1BS7NMEBRC94RD
    /// Record `name` as executed, and as failed when `failed`; duplicates are ignored.
    fn note(&mut self, name: &str, failed: bool) {
        if self.seen_tests.insert(name.to_owned()) {
            self.tests.push(name.to_owned());
        }
        if failed && self.seen_failed.insert(name.to_owned()) {
            tracing::warn!(test = name, "test failed");
            self.failed.push(name.to_owned());
        }
    }
}

/// The tests in nextest's libtest-json lines (`ok` and `failed` events).
pub fn parse_libtest_json(stdout: &str) -> Parsed {
    let mut parsed = Parsed::default();
    for line in stdout.lines().map(str::trim).filter(|l| l.starts_with('{')) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if v.get("type").and_then(|t| t.as_str()) != Some("test") {
            continue;
        }
        let event = v.get("event").and_then(|e| e.as_str()).unwrap_or_default();
        if !matches!(event, "ok" | "failed") {
            continue;
        }
        if let Some(name) = v.get("name").and_then(|n| n.as_str()) {
            // nextest names are `<binary id>$<test path>`; keep the test path.
            let name = name.rsplit_once('$').map_or(name, |(_, t)| t);
            parsed.note(name, event == "failed");
        }
    }
    parsed
}

/// The tests in nextest's human status lines (`PASS`, `FAIL`, `TIMEOUT`, `SIG...`).
///
/// Used when libtest-json is unavailable or printed no test events.
pub fn parse_human(transcript: &str) -> Parsed {
    let mut parsed = Parsed::default();
    for line in transcript.lines().map(str::trim) {
        let verdict = if line.starts_with("PASS ") {
            false
        } else if ["FAIL ", "TIMEOUT ", "SIG"]
            .iter()
            .any(|p| line.starts_with(p))
        {
            true
        } else {
            continue;
        };
        let Some((_, after)) = line.split_once(']') else {
            continue;
        };
        if let Some(name) = after.split_whitespace().last() {
            parsed.note(name, verdict);
        }
    }
    parsed
}

pub(crate) fn spec(program: Program, args: Vec<String>, cwd: &Path, timeout: Duration) -> Spec {
    Spec {
        program,
        args,
        cwd: Some(cwd.to_path_buf()),
        env: plain_env(),
        timeout,
        capture: true,
    }
}

/// Environment that makes a provider print plain text: no color, no progress bar, no Unicode.
///
/// cargo-nextest 0.9.146 has no Unicode option (its summary rule is always U+2500), so
/// `LC_ALL=C` only plains other tools and [`escape_non_ascii`] in [`build_record`] is what keeps nextest text ASCII.
/// `NEXTEST_SHOW_PROGRESS` is left unset because nextest warns when it meets `NEXTEST_HIDE_PROGRESS_BAR` too.
pub fn plain_env() -> Vec<(String, String)> {
    [
        ("NEXTEST_HIDE_PROGRESS_BAR", "1"),
        ("CARGO_TERM_COLOR", "never"),
        ("NO_COLOR", "1"),
        ("LC_ALL", "C"),
        ("DOTNET_CLI_TELEMETRY_OPTOUT", "1"),
        ("DOTNET_NOLOGO", "1"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .collect()
}

/// Read a report the test tool was asked to write.
///
/// A missing file is an empty report (the tool died before writing it; the exit status still speaks).
/// Any other failure is an error: an unreadable report must never be taken for "zero tests ran".
// frob:ticket 01M7X35VPCNR2WS06MG6J290GY
fn read_report(path: &Path) -> Result<String> {
    match gob_fs::read_regular_capped(path, MAX_REPORT_BYTES) {
        Ok(text) => Ok(text.unwrap_or_default()),
        Err(e) => Err(EvidenceError::io(path, e)),
    }
}

/// The most a report file (`JUnit`, `TRX`, JSON, lcov) may hold: a tool that writes more is refused, not read into memory.
pub(crate) const MAX_REPORT_BYTES: u64 = 64 * 1024 * 1024;

/// The most a `file` evidence reference may hold.
const MAX_FILE_EVIDENCE_BYTES: u64 = 64 * 1024 * 1024;

/// The bytes of the regular file `path` under `root`, refusing an escaping path, a symlink anywhere along it, a non-regular file and one over the cap.
///
/// # Errors
/// [`EvidenceError::FileNotCommitted`] naming the refusal; [`EvidenceError::Io`] when the file cannot be read.
// frob:ticket 01M9NBVN0RCRTJ023458R0Q72V
fn read_regular_under(root: &Path, path: &str) -> Result<Vec<u8>> {
    let refuse = |reason: &str| EvidenceError::FileNotCommitted {
        path: path.to_owned(),
        reason: reason.to_owned(),
    };
    let Ok(rel) = gob_path::RelPath::new(path.strip_prefix("./").unwrap_or(path)) else {
        return Err(refuse("is not a path inside the repository"));
    };
    let mut full = root.to_path_buf();
    for part in rel.as_str().split('/') {
        full.push(part);
        let meta = std::fs::symlink_metadata(&full).map_err(|e| EvidenceError::io(&full, e))?;
        if meta.file_type().is_symlink() {
            return Err(refuse("is a symlink, not a regular tracked file"));
        }
    }
    let meta = std::fs::symlink_metadata(&full).map_err(|e| EvidenceError::io(&full, e))?;
    if !meta.is_file() {
        return Err(refuse("is not a regular file"));
    }
    match gob_fs::read_regular_capped_bytes(&full, MAX_FILE_EVIDENCE_BYTES) {
        Ok(Some(bytes)) => Ok(bytes),
        Ok(None) => Err(EvidenceError::io(
            &full,
            std::io::ErrorKind::NotFound.into(),
        )),
        Err(e) if e.kind() == std::io::ErrorKind::InvalidInput => {
            Err(refuse("is larger than the 64 MiB file evidence cap"))
        }
        Err(e) => Err(EvidenceError::io(&full, e)),
    }
}

fn exit_of(status: Outcome) -> (Option<i32>, bool) {
    match status {
        Outcome::Exited(c) => (Some(c), true),
        Outcome::Signaled | Outcome::TimedOut => (None, false),
    }
}

// frob:ticket 01M40M7QE5VN76P1HTDY06BXB6
/// Run `cargo nextest run [--profile <profile>] <filter_args>` in `cwd` and capture the verdict and executed tests.
///
/// An empty `profile` means nextest's `default`. The profile is always passed as `--profile` and
/// exported as `NEXTEST_PROFILE`, so a `NEXTEST_PROFILE` inherited from an outer nextest run or
/// shell (which the target project may not define) never selects the profile.
///
/// First tries `--message-format libtest-json`; if nextest rejects it (older
/// versions) or prints no events, the human `PASS`/`FAIL` lines are parsed.
///
/// # Errors
///
/// [`EvidenceError::Exec`] when cargo cannot be started.
pub fn run_nextest(
    runner: &Runner,
    cwd: &Path,
    filter_args: &[String],
    profile: &str,
    timeout: Duration,
) -> Result<Capture> {
    run_nextest_with_env(runner, cwd, filter_args, profile, &[], timeout)
}

// frob:ticket 01M40M7QE5VN76P1HTDY06BXB6
/// [`run_nextest`] with extra child environment (applied before the profile pin; used to inject a hostile `NEXTEST_PROFILE` in tests).
///
/// # Errors
///
/// [`EvidenceError::Exec`] when cargo cannot be started.
pub fn run_nextest_with_env(
    runner: &Runner,
    cwd: &Path,
    filter_args: &[String],
    profile: &str,
    extra_env: &[(String, String)],
    timeout: Duration,
) -> Result<Capture> {
    let mut args = vec!["nextest".to_owned(), "run".to_owned()];
    let profile = if profile.is_empty() {
        "default"
    } else {
        profile
    };
    args.extend(["--profile".to_owned(), profile.to_owned()]);
    args.extend(filter_args.iter().cloned());
    let mut json_args = args.clone();
    json_args.extend(["--message-format".to_owned(), "libtest-json".to_owned()]);
    let mut json_spec = spec(Program::Cargo, json_args, cwd, timeout);
    json_spec.env.extend(extra_env.iter().cloned());
    json_spec
        .env
        .push(("NEXTEST_PROFILE".to_owned(), profile.to_owned()));
    json_spec.env.push((
        "NEXTEST_EXPERIMENTAL_LIBTEST_JSON".to_owned(),
        "1".to_owned(),
    ));
    let mut out = runner.run(&json_spec)?;
    let mut seen = parse_libtest_json(&out.stdout);
    let mut json = !seen.tests.is_empty();
    if !json
        && matches!(out.status, Outcome::Exited(c) if c != 0)
        && (out.stderr.contains("libtest-json") || out.stderr.contains("message-format"))
    {
        tracing::info!("nextest rejected libtest-json; retrying with the human reporter");
        let mut human = spec(Program::Cargo, args, cwd, timeout);
        human.env.extend(extra_env.iter().cloned());
        human
            .env
            .push(("NEXTEST_PROFILE".to_owned(), profile.to_owned()));
        out = runner.run(&human)?;
        json = false;
    }
    let mut transcript = out.stderr.clone();
    if !json {
        seen = parse_human(&out.stderr);
        if seen.tests.is_empty() {
            seen = parse_human(&out.stdout);
        }
        if !out.stdout.trim().is_empty() {
            transcript.push_str(&out.stdout);
        }
    }
    let (exit_code, measured) = exit_of(out.status);
    let passed = exit_code == Some(0) && seen.failed.is_empty();
    tracing::info!(
        ?exit_code,
        passed,
        tests = seen.tests.len(),
        failed = ?seen.failed,
        json,
        "nextest captured"
    );
    Ok(Capture {
        exit_code,
        passed,
        measured,
        tests: seen.tests,
        failed_tests: seen.failed,
        non_passing: NonPassing::default(),
        transcript,
    })
}

// frob:ticket 01M9GB77BR3A2CMW2H4JBX8RFB
/// The package name cargo could not find when a nextest run's `-p` / `--package` names none, or `None`.
///
/// A mistyped package fails at resolution, before any test runs; that is a mistake in the flag, not a failed measurement, so nothing is recorded.
pub fn unknown_package(cap: &Capture) -> Option<String> {
    if !cap.tests.is_empty() {
        return None;
    }
    let line = cap.transcript.lines().find(|l| {
        l.contains("package ID specification") && l.contains("did not match any packages")
    })?;
    line.split('`').nth(1).map(str::to_owned)
}

// frob:ticket 01M9GB77BR3A2CMW2H4JBX8RFB
/// Refuse a nextest capture whose `-p` named a package the workspace does not have.
fn refuse_unknown_package(cap: &Capture) -> Result<()> {
    match unknown_package(cap) {
        Some(name) => Err(EvidenceError::BadReference(format!(
            "no package `{name}` in this workspace; `-p` takes a crate name from Cargo.toml such as `frob-cli`, not a directory or a product name"
        ))),
        None => Ok(()),
    }
}

// frob:ticket 01M9WV753NNREEGXM6K914BFDZ
/// The first error line when a nextest run failed to build (compile or link error) and so ran no test, or `None`.
///
/// A failed build measures nothing: recording it would put an environment problem (a missing toolchain or target dir) on the ticket as a run.
pub fn build_failure(cap: &Capture) -> Option<String> {
    if !cap.tests.is_empty() || cap.exit_code == Some(0) || cap.exit_code.is_none() {
        return None;
    }
    let marked = |l: &str| {
        l.contains("could not compile")
            || l.contains("error: linking with")
            || l.contains("error: linker")
            || l.contains("LNK1")
    };
    cap.transcript
        .lines()
        .find(|l| marked(l))
        .map(|l| l.trim().to_owned())
}

// frob:ticket 01M9WV753NNREEGXM6K914BFDZ
/// Refuse a nextest capture whose build failed, so a failed build is never a measured run.
fn refuse_build_failure(cap: &Capture) -> Result<()> {
    match build_failure(cap) {
        Some(detail) => Err(EvidenceError::BuildFailed { detail }),
        None => Ok(()),
    }
}

/// True when a nextest run executed no test because its filter matched none.
///
/// nextest exits 4 (or says "no tests to run") then; a build failure also runs no test but is a real failed measurement.
pub fn matched_no_tests(cap: &Capture) -> bool {
    cap.tests.is_empty() && (cap.exit_code == Some(4) || cap.transcript.contains("no tests to run"))
}

/// The longest reference (`&#x10FFFF;`) plus slack, in bytes.
const MAX_ENTITY_LEN: usize = 12;

// frob:ticket 01M92Y1HQ84PWG07W9MZB69V06
/// Decode the XML character and entity references in an attribute value.
///
/// A reference ends within [`MAX_ENTITY_LEN`] bytes of its `&`; a `&` with no `;` that close is literal.
fn xml_unescape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let Some(end) = rest.bytes().take(MAX_ENTITY_LEN).position(|b| b == b';') else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let decoded = match &rest[1..end] {
            "lt" => Some('<'),
            "gt" => Some('>'),
            "amp" => Some('&'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            num => num
                .strip_prefix('#')
                .and_then(|n| match n.strip_prefix(['x', 'X']) {
                    Some(hex) => u32::from_str_radix(hex, 16).ok(),
                    None => n.parse().ok(),
                })
                .and_then(char::from_u32),
        };
        if let Some(c) = decoded {
            out.push(c);
            rest = &rest[end + 1..];
        } else {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

/// The value of attribute `key` in the start-tag text `tag`, decoded.
fn xml_attr(tag: &str, key: &str) -> Option<String> {
    let needle = format!(" {key}=\"");
    let from = tag.find(&needle)? + needle.len();
    let len = tag[from..].find('"')?;
    Some(xml_unescape(&tag[from..from + len]))
}

/// A junit `file` attribute as a portable repo-relative path (`/` separators on every host).
///
/// pytest writes the host's separators (`tests\\test_m.py` on Windows); the components are rebuilt
/// through [`gob_git::RelPath`]. A path it refuses (`..`, absolute) keeps its joined components.
// frob:ticket 01M44J072TEWFTCB1AFVTN9C8B
fn portable_file(file: &str) -> String {
    let joined = file
        .split(['/', '\\'])
        .filter(|c| !c.is_empty())
        .collect::<Vec<_>>()
        .join("/");
    match gob_git::RelPath::new(joined.clone()) {
        Ok(rel) => rel.to_string(),
        Err(e) => {
            tracing::debug!(file, error = %e, "junit file is not a repo-relative path; keeping it joined");
            joined
        }
    }
}

/// The pytest node id (`tests/test_m.py::TestC::test_m[1]`) of one junit `testcase` start tag.
///
/// Needs the xunit1 `file` attribute; `classname` minus the module's dotted path gives the
/// classes. Without `file` (collection errors) the classname and name are joined with `::`.
pub(crate) fn node_id(tag: &str, prefix: &str) -> String {
    let name = xml_attr(tag, "name").unwrap_or_default();
    let class = xml_attr(tag, "classname").unwrap_or_default();
    let Some(file) = xml_attr(tag, "file") else {
        return if class.is_empty() {
            name
        } else {
            format!("{class}::{name}")
        };
    };
    let file = portable_file(&file);
    let module = file.strip_suffix(".py").unwrap_or(&file).replace('/', ".");
    // frob:ticket 01M4CTTYH76JQASEJJQC02YD0F
    // A module that failed to collect is a testcase named by its dotted module path, not a test: its real node id is the file.
    if class.is_empty() && name == module {
        return if prefix.is_empty() {
            file
        } else {
            format!("{prefix}/{file}")
        };
    }
    let file = if prefix.is_empty() {
        file
    } else {
        format!("{prefix}/{file}")
    };
    let classes = class
        .strip_prefix(&module)
        .map_or("", |c| c.trim_start_matches('.'));
    let mut id = file;
    for c in classes.split('.').filter(|c| !c.is_empty()) {
        id.push_str("::");
        id.push_str(c);
    }
    id.push_str("::");
    id.push_str(&name);
    id
}

/// The tests in a pytest junit XML report (written with `-o junit_family=xunit1`).
///
/// Each `testcase` is named by its node id, relative to pytest's rootdir; one with a `failure` or
/// `error` child failed, one with a `skipped` child did not execute and is left out.
pub fn parse_junit(xml: &str) -> Parsed {
    parse_junit_under(xml, "")
}

// frob:ticket 01M4GKBEBGBTA03VFB90SDR858
/// [`parse_junit`] with every node id's file prefixed by `prefix`, the rootdir's path below the repository root.
pub fn parse_junit_under(xml: &str, prefix: &str) -> Parsed {
    let mut parsed = Parsed::default();
    let mut rest = xml;
    while let Some(at) = rest.find("<testcase") {
        rest = &rest[at + "<testcase".len()..];
        let Some(tag_end) = rest.find('>') else { break };
        let tag = &rest[..tag_end];
        let (body, next) = if tag.ends_with('/') {
            ("", &rest[tag_end + 1..])
        } else {
            let after = &rest[tag_end + 1..];
            let close = after.find("</testcase>").unwrap_or(after.len());
            (&after[..close], &after[close..])
        };
        rest = next;
        if body.contains("<skipped") {
            let id = node_id(tag, prefix);
            // pytest writes xfail as a skipped child typed `pytest.xfail`.
            if body.contains("pytest.xfail") {
                tracing::info!(test = %id, "xfail is not evidence: counted apart");
                parsed.non_passing.xfailed.push(id);
            } else {
                tracing::info!(test = %id, "skip is not evidence: counted apart");
                parsed.non_passing.skipped.push(id);
            }
            continue;
        }
        let failed = body.contains("<failure") || body.contains("<error");
        parsed.note(&node_id(tag, prefix), failed);
    }
    parsed
}

// frob:ticket 01M4GKBEBGBTA03VFB90SDR858
/// The pytest rootdir below `root` (repository-relative, `/`-separated), read from the `rootdir:` header of `transcript`.
///
/// Empty when pytest ran with `-q` (no header), when the rootdir is `root` itself or is outside it.
fn rootdir_prefix(transcript: &str, root: &Path) -> String {
    let Some(line) = transcript.lines().find_map(|l| l.strip_prefix("rootdir: ")) else {
        return String::new();
    };
    let dir = Path::new(line.split(", ").next().unwrap_or(line).trim());
    let canon = |p: &Path| gob_exec::canonical(p).unwrap_or_else(|_| p.to_path_buf());
    let rel = canon(dir)
        .strip_prefix(canon(root))
        .map(crate::pathtext::text)
        .unwrap_or_default();
    portable_file(&rel)
}

static JUNIT_SEQ: AtomicU64 = AtomicU64::new(0);

/// A fresh, owner-only (0700 on Unix) directory in the temp dir for one run's report files.
///
/// Created exclusively, so a directory or symlink planted at the predictable name fails the run instead of feeding it forged results.
fn private_run_dir(stem: &str) -> Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!(
        "{stem}-{}-{}",
        std::process::id(),
        JUNIT_SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    #[cfg(unix)]
    let builder = {
        use std::os::unix::fs::DirBuilderExt;
        let mut b = std::fs::DirBuilder::new();
        b.mode(0o700);
        b
    };
    #[cfg(not(unix))]
    let builder = std::fs::DirBuilder::new();
    builder
        .create(&dir)
        .map_err(|e| EvidenceError::io(&dir, e))?;
    Ok(dir)
}

// frob:ticket 01M4FDPNXX3X842GBA3FP0SDK3
/// How pytest is started: the program, the arguments before pytest's own, and a label for `--dry-run`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PytestRunner {
    program: Program,
    prefix: Vec<String>,
    label: String,
}

impl PytestRunner {
    /// The command line as shown by `frob test run --dry-run` (the interpreter relative to the repository when it lives there).
    pub fn label(&self) -> &str {
        &self.label
    }

    // frob:ticket 01M5XD3SNPVCTD68M0QB25EXKE
    /// The program and the arguments that precede pytest's own (so coverage can launch the same pytest).
    pub fn into_parts(self) -> (Program, Vec<String>) {
        (self.program, self.prefix)
    }
}

// frob:ticket 01M4FDPNXX3X842GBA3FP0SDK3
// frob:ticket 01M9GMGTSD29YP7J7KC7JC8H7J
/// Pick the pytest launcher for the work tree `root`.
///
/// `python` (`[tests] python`) wins: a bare name is found on `PATH`, a path is taken from `root` when relative.
/// Without it the project's own `.venv` interpreter in `root` runs `-m pytest`; with neither, `pytest` on `PATH`.
pub fn pytest_runner(root: &Path, python: &str) -> PytestRunner {
    let interpreter = |path: PathBuf| {
        let label = path.strip_prefix(root).map_or_else(
            |_| Shown::of(&path).to_string(),
            |r| Shown::of(r).to_string(),
        );
        PytestRunner {
            label: format!("{} -m pytest", gob_path::slash_text(&label)),
            program: Program::Hook { path },
            prefix: vec!["-m".to_owned(), "pytest".to_owned()],
        }
    };
    if !python.is_empty() {
        if python.contains(['/', '\\']) {
            return interpreter(root.join(python));
        }
        // frob:ticket 01M9GMGTSD29YP7J7KC7JC8H7J
        // A bare name on PATH is resolved here and run by path, so it needs no `allowed_tools` entry (the `py` launcher included).
        if let Ok(found) = which::which(python) {
            return PytestRunner {
                program: Program::Hook { path: found },
                prefix: vec!["-m".to_owned(), "pytest".to_owned()],
                label: format!("{python} -m pytest"),
            };
        }
        return PytestRunner {
            program: Program::Tool {
                name: python.to_owned(),
            },
            prefix: vec!["-m".to_owned(), "pytest".to_owned()],
            label: format!("{python} -m pytest"),
        };
    }
    for rel in [".venv/bin/python", ".venv/Scripts/python.exe"] {
        let path = root.join(rel);
        if path.is_file() {
            return interpreter(path);
        }
    }
    PytestRunner {
        program: Program::Tool {
            name: "pytest".to_owned(),
        },
        prefix: Vec::new(),
        label: "pytest".to_owned(),
    }
}

// frob:ticket 01M4FDPNXX3X842GBA3FP0SDK3
/// The files pytest's transcript names as failing to collect (`ERROR collecting <file>` headers and `ERROR <file> - ...` summary lines), in order and unique.
fn collection_error_files(transcript: &str) -> Vec<String> {
    let mut files: Vec<String> = Vec::new();
    for line in transcript.lines() {
        let line = line.trim().trim_matches('_').trim();
        let token = if let Some(rest) = line.strip_prefix("ERROR collecting ") {
            rest.split_whitespace().next()
        } else if let Some(rest) = line.strip_prefix("ERROR ") {
            rest.split_whitespace().next()
        } else {
            None
        };
        let Some(token) = token else { continue };
        let file = token.split("::").next().unwrap_or(token);
        if file.contains(".py") && !files.iter().any(|f| f == file) {
            files.push(file.to_owned());
        }
    }
    files
}

// frob:ticket 01M9735HSDZDK67JJMN0Z07R5Z
/// The first two of pytest's `E   <message>` traceback lines (such as `ModuleNotFoundError: No module named 'app'`), the real cause behind a collection error.
fn pytest_error_lines(transcript: &str) -> Vec<String> {
    transcript
        .lines()
        .filter_map(|l| l.strip_prefix("E ").map(|m| m.trim().to_owned()))
        .filter(|m| !m.is_empty())
        .take(2)
        .collect()
}

// frob:ticket 01M4FDPNXX3X842GBA3FP0SDK3
/// The refusal for a pytest run that exited `code` (2, 3 or 4) without running the tests, naming the files it failed to collect.
fn runner_error(code: i32, transcript: &str) -> EvidenceError {
    let files = collection_error_files(transcript);
    let detail = if files.is_empty() {
        transcript
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .map_or_else(String::new, |l| format!("; last output: {}", l.trim()))
    } else {
        let cause = pytest_error_lines(transcript);
        let cause = if cause.is_empty() {
            String::new()
        } else {
            format!(" ({})", cause.join("; "))
        };
        format!("; collection errors in {}{cause}", files.join(", "))
    };
    tracing::warn!(
        code,
        detail,
        "pytest could not run the tests; recording nothing"
    );
    EvidenceError::RunnerError {
        exit_code: code,
        files: detail,
    }
}

/// Run `pytest -o junit_family=xunit1 --junitxml=<tmp> <args>` in `cwd` and capture the verdict and executed tests.
///
/// `pytest` must be in `allowed` (`[evidence] allowed_tools`); `python` is `[tests] python` (see [`pytest_runner`]).
/// The junit file is read, then removed. The transcript is pytest's stdout then stderr, left to [`build_record`] to redact and escape.
///
/// # Errors
///
/// [`EvidenceError::ToolNotAllowed`] when `pytest` is not allowlisted, [`EvidenceError::Exec`] when it cannot start,
/// [`EvidenceError::RunnerError`] when pytest exits 2, 3 or 4 (it could not run the tests, so there is nothing to record).
// frob:ticket 01M9GM7R26RVVRAHX5KET28JAF
pub fn run_pytest(
    runner: &Runner,
    allowed: &[String],
    cwd: &Path,
    python: &str,
    args: &[String],
    timeout: Duration,
) -> Result<Capture> {
    if !allowed.iter().any(|a| a == "pytest") {
        tracing::warn!("pytest evidence refused: tool not allowlisted");
        return Err(EvidenceError::ToolNotAllowed {
            tool: "pytest".to_owned(),
        });
    }
    let junit_dir = private_run_dir("frob-pytest")?;
    let junit = junit_dir.join("report.xml");
    let launcher = pytest_runner(cwd, python);
    tracing::info!(runner = launcher.label(), "starting pytest");
    let mut full = launcher.prefix;
    full.extend([
        "-o".to_owned(),
        "junit_family=xunit1".to_owned(),
        "-rX".to_owned(),
        format!("--junitxml={}", Shown::with_home(&junit, None)),
    ]);
    full.extend(args.iter().cloned());
    let out = runner.run(&spec(launcher.program, full, cwd, timeout));
    let xml = read_report(&junit);
    if let Err(e) = gob_fs::remove_dir_all_if_present(&junit_dir) {
        tracing::warn!(path = %Shown::of(&junit_dir), error = %e, "could not remove the junit directory");
    }
    let out = out?;
    let xml = xml?;
    let prefix = rootdir_prefix(&out.stdout, cwd);
    let mut seen = parse_junit_under(&xml, &prefix);
    demote_xpass(&mut seen, &out.stdout, &prefix);
    let mut transcript = out.stdout;
    transcript.push_str(&out.stderr);
    let (exit_code, measured) = exit_of(out.status);
    if let Some(code @ 2..=4) = exit_code {
        return Err(runner_error(code, &transcript));
    }
    let passed = exit_code == Some(0) && seen.failed.is_empty();
    tracing::info!(
        ?exit_code,
        passed,
        tests = seen.tests.len(),
        failed = ?seen.failed,
        non_passing = seen.non_passing.count(),
        "pytest captured"
    );
    Ok(Capture {
        exit_code,
        passed,
        measured,
        tests: seen.tests,
        failed_tests: seen.failed,
        non_passing: seen.non_passing,
        transcript,
    })
}

// frob:ticket 01M1T07NW78MGWRF7HZQMPSRAV
/// Move every test pytest reported `XPASS` (the `-rX` summary) from `seen.tests` to `seen.non_passing.xpassed`.
///
/// junit writes a non-strict xpass as a plain passing testcase, so only the transcript tells it apart.
// frob:ticket 01M92Y1H7SRK1BS7NMEBRC94RD
fn demote_xpass(seen: &mut Parsed, stdout: &str, prefix: &str) {
    let mut moved = std::collections::HashSet::new();
    for id in stdout.lines().filter_map(|l| l.strip_prefix("XPASS ")) {
        let id = id.split(" - ").next().unwrap_or(id).trim();
        let id = if prefix.is_empty() {
            id.to_owned()
        } else {
            format!("{prefix}/{id}")
        };
        if seen.seen_tests.contains(&id) && moved.insert(id.clone()) {
            tracing::info!(test = %id, "xpass is not evidence: counted apart");
            seen.non_passing.xpassed.push(id);
        }
    }
    seen.tests.retain(|t| !moved.contains(t));
}

/// True when a pytest run collected no test (pytest exits 5), which is no measurement rather than a failure.
pub fn pytest_matched_no_tests(cap: &Capture) -> bool {
    cap.tests.is_empty() && cap.exit_code == Some(5)
}

// frob:ticket 01M48NCJSRM2PV84779RNQ92ZK
/// The program a JavaScript test runner needs on `PATH` before any runner starts.
pub const NODE_PROGRAM: &str = "node";

// frob:ticket 01M48NCJSRM2PV84779RNQ92ZK
/// The portable repo-relative name of `file` from a runner report, made relative to `cwd` and prefixed with `member`.
fn js_rel_path(file: &str, cwd: &Path, member: &str) -> String {
    let rel = Path::new(file)
        .strip_prefix(cwd)
        .map_or_else(|_| file.to_owned(), crate::pathtext::text);
    let rel = portable_file(&rel);
    if member.is_empty() {
        rel
    } else {
        format!("{member}/{rel}")
    }
}

// frob:ticket 01M48NCJSRM2PV84779RNQ92ZK
/// The tests in a vitest or jest JSON report (`testResults[].assertionResults[]`, the same shape for both runners).
///
/// A test is named `<file>::suite$<slug>::test$<slug>`: the file made relative to `cwd` and prefixed with
/// `member`, then the unit names the symbol graph gives that test (`gob_symbols::test_unit_name`), so evidence
/// names map back to test units. A repeated title in one suite chain gets `[dupN]` like the unit does; two
/// `describe` blocks of the same title are not told apart. `passed` and `failed` count as executed, `pending`,
/// `skipped`, `todo` and `disabled` do not (they are counted apart as skipped); a file that failed to load (no assertions, failed status) is
/// recorded as a failed test named by its path.
pub fn parse_js_json(json: &str, cwd: &Path, member: &str) -> Parsed {
    let mut parsed = Parsed::default();
    let Ok(doc) = serde_json::from_str::<serde_json::Value>(json) else {
        tracing::warn!("test runner JSON report is unreadable; no tests recorded");
        return parsed;
    };
    let files = doc["testResults"].as_array().map_or(&[][..], Vec::as_slice);
    for file in files {
        let rel = js_rel_path(file["name"].as_str().unwrap_or_default(), cwd, member);
        let cases = file["assertionResults"]
            .as_array()
            .map_or(&[][..], Vec::as_slice);
        if cases.is_empty() && file["status"].as_str() == Some("failed") {
            parsed.note(&rel, true);
            continue;
        }
        let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for case in cases {
            let status = case["status"].as_str().unwrap_or_default();
            let executed = matches!(status, "passed" | "failed");
            if !executed && !matches!(status, "pending" | "skipped" | "todo" | "disabled") {
                continue;
            }
            let mut id = rel.clone();
            for suite in case["ancestorTitles"].as_array().into_iter().flatten() {
                id.push_str("::");
                id.push_str(&gob_symbols::test_unit_name(
                    "suite",
                    suite.as_str().unwrap_or_default(),
                ));
            }
            id.push_str("::");
            id.push_str(&gob_symbols::test_unit_name(
                "case",
                case["title"].as_str().unwrap_or_default(),
            ));
            let count = seen.entry(id.clone()).or_default();
            *count += 1;
            if *count > 1 {
                write!(id, "[dup{count}]").ok();
            }
            if executed {
                parsed.note(&id, status == "failed");
            } else {
                tracing::info!(test = %id, status, "skipped test is not evidence: counted apart");
                parsed.non_passing.skipped.push(id);
            }
        }
    }
    parsed
}

// frob:ticket 01M48NCJSRM2PV84779RNQ92ZK
// frob:ticket 01M9M2R5Y548YEQ5QHN2XY0ZVQ
/// The runner binary `name`: `node_modules/.bin/<name>` in `cwd` or an ancestor up to `root`, else `name` on `PATH`.
pub(crate) fn find_js_runner(root: &Path, cwd: &Path, name: &str) -> Option<PathBuf> {
    for modules in gob_fs::node_modules_dirs(root, cwd) {
        // frob:ticket 01M9M2R5Y548YEQ5QHN2XY0ZVQ
        if let Some(hit) = gob_fs::bin_shim(&modules.join(".bin"), name) {
            return Some(hit);
        }
    }
    which::which(name).ok()
}

// frob:ticket 01M5MMEYZXZW5MNXSTMZ9F7SRN
/// The `PATH` value a JavaScript runner starts with: every `node_modules/.bin` from `cwd` up to `root` (nearest first), then `existing`.
///
/// Runners spawn sibling tools by bare name (vite, esbuild, tsc), which only resolve when the project's bin
/// directories lead `PATH`. Returns `None` when no such directory exists (nothing to add) or the value cannot be joined.
#[must_use]
pub fn js_bin_path(
    root: &Path,
    cwd: &Path,
    existing: Option<std::ffi::OsString>,
) -> Option<String> {
    let mut dirs: Vec<PathBuf> = gob_fs::node_modules_dirs(root, cwd)
        .into_iter()
        .map(|modules| modules.join(".bin"))
        .filter(|bin| bin.is_dir())
        .collect();
    if dirs.is_empty() {
        return None;
    }
    dirs.extend(std::env::split_paths(&existing.unwrap_or_default()));
    match std::env::join_paths(dirs) {
        Ok(joined) => gob_path::exact_text(&joined).map(str::to_owned),
        Err(e) => {
            tracing::warn!(error = %e, "node_modules bin directories not added to PATH: unjoinable entry");
            None
        }
    }
}

// frob:ticket 01M48NCJSRM2PV84779RNQ92ZK
/// What one vitest or jest run needs.
#[derive(Debug, Clone, Copy)]
pub struct JsRun<'a> {
    /// [`Provider::Vitest`] or [`Provider::Jest`].
    pub provider: Provider,
    /// `[evidence] allowed_tools`; the runner must be listed.
    pub allowed: &'a [String],
    /// The program the runner needs on `PATH` ([`NODE_PROGRAM`]).
    pub node: &'a str,
    /// The work tree root.
    pub root: &'a Path,
    /// The workspace member directory relative to `root` (empty at the root); the runner runs there.
    pub member: &'a str,
    /// Runner arguments after the fixed ones (test files relative to the member); empty runs everything.
    pub args: &'a [String],
    /// Wall-clock limit for the runner process.
    pub timeout: Duration,
}

// frob:ticket 01M48NCJSRM2PV84779RNQ92ZK
/// Run vitest or jest (`provider`) on `args` in `root/member` and capture the verdict and executed tests from its JSON report.
///
/// The runner must be in `allowed` (`[evidence] allowed_tools`). `node` names the program the runner needs
/// ([`NODE_PROGRAM`]); an absent `node` or an absent runner (neither in `node_modules/.bin` nor on `PATH`) is a
/// refusal, never a skip. An empty `args` runs every test of the member. Vitest runs as `vitest run`, jest with `--ci`.
///
/// # Errors
///
/// [`EvidenceError::ToolNotAllowed`] when the runner is not allowlisted, [`EvidenceError::RunnerMissing`] when
/// `node` or the runner is absent, [`EvidenceError::BadReference`] when `provider` is not vitest or jest,
/// [`EvidenceError::Exec`] when the runner cannot start.
// frob:ticket 01M9GM7R26RVVRAHX5KET28JAF
pub fn run_js_tests(runner: &Runner, job: &JsRun<'_>) -> Result<Capture> {
    let JsRun {
        provider,
        allowed,
        node,
        root,
        member,
        args,
        timeout,
    } = *job;
    let tool = match provider {
        Provider::Vitest | Provider::Jest => provider.as_str(),
        other => {
            return Err(EvidenceError::BadReference(format!(
                "`{}` is not a JavaScript test runner",
                other.as_str()
            )));
        }
    };
    if !allowed.iter().any(|a| a == tool) {
        tracing::warn!(
            tool,
            "JavaScript test evidence refused: tool not allowlisted"
        );
        return Err(EvidenceError::ToolNotAllowed {
            tool: tool.to_owned(),
        });
    }
    let missing = |what: &str| {
        tracing::warn!(
            missing = what,
            runner = tool,
            "JavaScript test run refused: tool missing"
        );
        EvidenceError::RunnerMissing {
            missing: what.to_owned(),
            runner: tool.to_owned(),
        }
    };
    if which::which(node).is_err() {
        return Err(missing(node));
    }
    let cwd = root.join(member);
    let Some(path) = find_js_runner(root, &cwd, tool) else {
        return Err(missing(tool));
    };
    let report_dir = private_run_dir(&format!("frob-{tool}"))?;
    let report = report_dir.join("report.json");
    let mut full: Vec<String> = if provider == Provider::Vitest {
        vec![
            "run".to_owned(),
            "--reporter=default".to_owned(),
            "--reporter=json".to_owned(),
            format!("--outputFile.json={}", Shown::with_home(&report, None)),
        ]
    } else {
        vec![
            "--ci".to_owned(),
            "--json".to_owned(),
            format!("--outputFile={}", Shown::with_home(&report, None)),
        ]
    };
    full.extend(args.iter().cloned());
    let mut run_spec = spec(Program::Hook { path }, full, &cwd, timeout);
    if let Some(path_var) = js_bin_path(root, &cwd, std::env::var_os("PATH")) {
        tracing::debug!(tool, "node_modules bin directories put on PATH");
        run_spec.env.push(("PATH".to_owned(), path_var));
    }
    let out = runner.run(&run_spec);
    let json = read_report(&report);
    if let Err(e) = gob_fs::remove_dir_all_if_present(&report_dir) {
        tracing::warn!(path = %Shown::of(&report_dir), error = %e, "could not remove the JSON report directory");
    }
    let out = out?;
    let json = json?;
    let seen = parse_js_json(&json, &cwd, member);
    let mut transcript = out.stdout;
    transcript.push_str(&out.stderr);
    let (exit_code, measured) = exit_of(out.status);
    let passed = exit_code == Some(0) && seen.failed.is_empty();
    tracing::info!(tool, ?exit_code, passed, tests = seen.tests.len(), failed = ?seen.failed, "JavaScript tests captured");
    Ok(Capture {
        exit_code,
        passed,
        measured,
        tests: seen.tests,
        failed_tests: seen.failed,
        non_passing: NonPassing::default(),
        transcript,
    })
}

// frob:ticket 01M48NCJSRM2PV84779RNQ92ZK
/// True when a vitest or jest run found no test (nothing executed and the runner said so), which is no measurement rather than a failure.
pub fn js_matched_no_tests(cap: &Capture) -> bool {
    cap.tests.is_empty()
        && cap.failed_tests.is_empty()
        && (cap.transcript.contains("No test files found")
            || cap.transcript.contains("No tests found"))
}

/// Environment names an allowlisted `command` tool may inherit on top of the gob-exec baseline:
/// locale, temp dir and the toolchain locations. Everything else, secrets above all, stays behind;
/// secret-shaped names are refused even when listed here.
// frob:ticket 01M7X35VAR5GZ8AQ5NGPAD8WST
const COMMAND_ENV: &[&str] = &[
    "LANG",
    "LC_ALL",
    "TERM",
    "TMPDIR",
    "HOMEDRIVE",
    "HOMEPATH",
    "APPDATA",
    "LOCALAPPDATA",
    "PROGRAMFILES",
    "PROGRAMDATA",
    "COMSPEC",
    "USERNAME",
    "CARGO_HOME",
    "RUSTUP_HOME",
    "RUSTUP_TOOLCHAIN",
    "CARGO_TARGET_DIR",
    "CARGO_BUILD_JOBS",
    "CARGO_INCREMENTAL",
    "CARGO_PROFILE_DEV_DEBUG",
    "RUSTFLAGS",
    "NODE_PATH",
    "XDG_CACHE_HOME",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
];

/// Run an allowlisted tool (`argv[0]` must be in `allowed`) and capture exit code and transcript.
///
/// # Errors
///
/// [`EvidenceError::BadReference`] for an empty command, [`EvidenceError::ToolNotAllowed`]
/// for a tool outside the allowlist, [`EvidenceError::Exec`] when it cannot start.
// frob:ticket 01M9R5HBSKNX4YMF36V6G7WBED
pub fn run_command(
    runner: &Runner,
    allowed: &[String],
    cwd: &Path,
    argv: &[String],
    timeout: Duration,
) -> Result<Capture> {
    let (tool, rest) = argv
        .split_first()
        .ok_or_else(|| EvidenceError::BadReference("empty command".to_owned()))?;
    let program = allowed_program(tool, allowed)?;
    if matches!(
        program,
        Program::Cargo | Program::Git | Program::Tool { .. }
    ) {
        check_denied_flags(tool, rest)?;
    }
    let out = runner
        .run_with_env(
            &spec(program, rest.to_vec(), cwd, timeout),
            &EnvPolicy::scrubbed(COMMAND_ENV.iter().copied()),
        )
        .map_err(|e| match e {
            // frob:ticket 01M8M95BCV3XBEZPT3VBH3Q33S
            gob_exec::ExecError::NotFound { .. } => {
                EvidenceError::ToolMissing { tool: tool.clone() }
            }
            other => EvidenceError::Exec(other),
        })?;
    Ok(command_capture(out))
}

/// The program `tool` names: an allowlisted tool, else a frob tool allowed by default, else a refusal.
// frob:ticket 01MB6RH3F58HZZECPKMS30YMZY
fn allowed_program(tool: &String, allowed: &[String]) -> Result<Program> {
    if allowed.iter().any(|a| a == tool) {
        Ok(match tool.as_str() {
            "cargo" => Program::Cargo,
            "git" => Program::Git,
            name => Program::for_command(name),
        })
    } else if let Some(path) = builtin_tool(tool, &builtin_tools()) {
        tracing::debug!(tool, path = %Shown::of(&path), "command evidence: running frob tool allowed by default");
        Ok(Program::Hook { path })
    } else {
        tracing::debug!(tool, "command evidence refused: tool not allowlisted");
        Err(EvidenceError::ToolNotAllowed { tool: tool.clone() })
    }
}

/// The capture of a finished command: its exit code, whether it was measured, and stdout then stderr.
// frob:ticket 01MB6RH3F58HZZECPKMS30YMZY
fn command_capture(out: gob_exec::Output) -> Capture {
    let (exit_code, measured) = exit_of(out.status);
    let mut transcript = out.stdout;
    transcript.push_str(&out.stderr);
    Capture {
        exit_code,
        passed: exit_code == Some(0),
        measured,
        tests: Vec::new(),
        failed_tests: Vec::new(),
        non_passing: NonPassing::default(),
        transcript,
    }
}

// frob:ticket 01M8M95BCV3XBEZPT3VBH3Q33S
/// `accepts` with repeats removed, first occurrence kept, so `--accepts 1 --accepts 1` binds criterion 1 once.
pub(crate) fn dedup_accepts(accepts: &[usize]) -> Vec<usize> {
    let mut out = Vec::with_capacity(accepts.len());
    for &a in accepts {
        if !out.contains(&a) {
            out.push(a);
        }
    }
    out
}

/// Where in the argument list a denied flag counts.
#[derive(Clone, Copy)]
enum Scope {
    /// Anywhere before a bare `--`.
    Anywhere,
    /// Only among the program's own options, before its subcommand, script or module.
    Options,
}

/// One program's denied flags: what the flags are and which options take a separate value.
struct DenyRule {
    /// The program name, lowercase and without `.exe`; `python*` names fold to `python`.
    program: &'static str,
    /// Options that consume the next argument, so it is not mistaken for the subcommand or script.
    value_options: &'static [&'static str],
    /// `(flag, scope, allowed values)`: the flag is refused unless its value is in the allowed list.
    denied: &'static [(&'static str, Scope, &'static [&'static str])],
}

// frob:ticket 01M7Y5ZP89J1XC63S4448HACSB
/// Flags that run arbitrary code or inject configuration. Repository-local files (`.git/config`, a script
/// the command names, `conftest.py`) stay trusted: they are committed content, not ticket-author text.
const DENY_RULES: &[DenyRule] = &[
    DenyRule {
        program: "git",
        value_options: &[
            "-C",
            "--git-dir",
            "--work-tree",
            "--namespace",
            "--super-prefix",
            "--attr-source",
        ],
        denied: &[
            ("-c", Scope::Options, &[]),
            ("--config-env", Scope::Options, &[]),
            ("--exec-path", Scope::Options, &[]),
            ("--upload-pack", Scope::Anywhere, &[]),
            ("--receive-pack", Scope::Anywhere, &[]),
            ("--exec", Scope::Anywhere, &[]),
            ("--extcmd", Scope::Anywhere, &[]),
            ("--open-files-in-pager", Scope::Anywhere, &[]),
            // frob:ticket 01M8M95BCV3XBEZPT3VBH3Q33S
            // `-O<cmd>` (grep, diff, difftool, ...) and `-x<cmd>`/`-u<cmd>` run a program or write a file.
            ("-O", Scope::Anywhere, &[]),
            ("-x", Scope::Anywhere, &[]),
            ("-u", Scope::Anywhere, &[]),
            ("--output", Scope::Anywhere, &[]),
            // frob:ticket 01M8MR4YF97H8206VC83NRBAMB
            // `--no-index` diffs arbitrary files outside the repository, `--contents` (blame) reads one,
            // `--ext-diff` and `--textconv` run a configured program.
            ("--no-index", Scope::Anywhere, &[]),
            ("--contents", Scope::Anywhere, &[]),
            ("--ext-diff", Scope::Anywhere, &[]),
            ("--textconv", Scope::Anywhere, &[]),
        ],
    },
    DenyRule {
        program: "cargo",
        value_options: &[],
        denied: &[("--config", Scope::Anywhere, &[])],
    },
    DenyRule {
        program: "python",
        value_options: &["-W", "-X", "--check-hash-based-pycs"],
        denied: &[
            ("-c", Scope::Options, &[]),
            ("-m", Scope::Options, &["pytest", "unittest"]),
        ],
    },
];

// frob:ticket 01M7Y5ZP89J1XC63S4448HACSB
// frob:ticket 01M9PY6WNNRGHJFCWZS9MBXCX7
/// Refuse a flag of `tool` that executes arbitrary code or injects config ([`DENY_RULES`]).
///
/// Matches `--flag value`, `--flag=value`, unambiguous long-option abbreviations (git accepts them), and
/// short flags inside a cluster or with an attached value (`-Bc`, `-mpytest`).
fn check_denied_flags(tool: &str, args: &[String]) -> Result<()> {
    // frob:ticket 01M8M95BCV3XBEZPT3VBH3Q33S
    // Key on the file stem so `/usr/bin/git` and `C:\Git\git.exe` meet the same rules as `git`.
    let lower = tool.to_ascii_lowercase();
    let base = lower.rsplit(['/', '\\']).next().unwrap_or(&lower);
    let name = base.strip_suffix(".exe").unwrap_or(base);
    let name = if name.starts_with("python") {
        "python"
    } else {
        name
    };
    for rule in DENY_RULES.iter().filter(|r| r.program == name) {
        let options_only = rule.denied.iter().all(|d| matches!(d.1, Scope::Options));
        let mut skip_value = false;
        let mut options_ended = false;
        for (i, arg) in args.iter().enumerate() {
            if arg == "--" || (options_ended && options_only) {
                break;
            }
            if std::mem::take(&mut skip_value) {
                continue;
            }
            if !arg.starts_with('-') || arg == "-" {
                options_ended = true;
                continue;
            }
            for &(flag, scope, allowed) in rule.denied {
                if options_ended && matches!(scope, Scope::Options) {
                    continue;
                }
                let Some(tail) = flag_tail(arg, flag, rule.value_options) else {
                    continue;
                };
                // The module of `-m`: attached (`-mpytest`, `--flag=v`), else the next argument.
                let value = Some(tail)
                    .filter(|t| !t.is_empty())
                    .or_else(|| args.get(i + 1).map(String::as_str));
                if value.is_some_and(|v| allowed.contains(&v)) {
                    continue;
                }
                // frob:ticket 01M9PY6WNNRGHJFCWZS9MBXCX7
                let why = if name == "python" && flag == "-c" {
                    "it runs inline code; put the code in a committed script and run `python path/to/script.py`, or run a test runner with `python -m pytest`"
                } else if allowed.is_empty() {
                    "it runs arbitrary code or injects configuration"
                } else {
                    "only `pytest` and `unittest` may be run as a module"
                };
                return Err(EvidenceError::FlagDenied {
                    tool: tool.to_owned(),
                    flag: flag.to_owned(),
                    why: why.to_owned(),
                });
            }
            skip_value = rule.value_options.contains(&arg.as_str());
        }
    }
    if name == "git" {
        check_git_subcommand(tool, args)?;
        check_git_paths(tool, args)?;
    }
    if name == "cargo" {
        check_cargo(tool, args)?;
    }
    Ok(())
}

/// True when `text` names a place outside the repository: absolute, or a `..` path component.
// frob:ticket 01M8MR4YF97H8206VC83NRBAMB
fn escapes_repo(text: &str) -> bool {
    let b = text.as_bytes();
    let drive =
        b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'/' | b'\\');
    text.starts_with(['/', '\\']) || drive || text.split(['/', '\\']).any(|c| c == "..")
}

/// True when an option argument names a place outside the repository: a long option's `=value`, or any
/// suffix of a short option or cluster (`-f../pats`, `-nf/abs`), since the attached value starts anywhere.
/// Conservative: an attached relative value holding a slash (`-fdir/pats`) is refused too; spell it `-f dir/pats`.
// frob:ticket 01M9PSW3G2TGV1TB0JPY8GT86A
fn option_escapes(arg: &str) -> bool {
    if arg.starts_with("--") {
        return escapes_repo(arg.split_once('=').map_or("", |(_, v)| v));
    }
    arg.char_indices()
        .skip(1)
        .any(|(at, _)| escapes_repo(&arg[at..]))
}

/// Refuse a git argument (or option value) that is an absolute path or climbs out with `..`.
///
/// Evidence reads the repository; a path elsewhere is a file the ticket author is not entitled to cite.
/// Revision ranges such as `a..b` carry no `..` component and pass.
// frob:ticket 01M8MR4YF97H8206VC83NRBAMB
// frob:ticket 01M9PSW3G2TGV1TB0JPY8GT86A
fn check_git_paths(tool: &str, args: &[String]) -> Result<()> {
    for arg in args {
        let escapes = if arg.starts_with('-') && arg != "-" {
            option_escapes(arg)
        } else {
            escapes_repo(arg)
        };
        if escapes {
            return Err(EvidenceError::FlagDenied {
                tool: tool.to_owned(),
                flag: arg.clone(),
                why: "a git argument must be a path inside the repository, not an absolute or `..` path".to_owned(),
            });
        }
    }
    Ok(())
}

// frob:ticket 01M9PSW0Z6292Q9FEE6N6WJ8VE
/// Cargo subcommands evidence may run: they build or inspect the repository and install nothing.
const CARGO_ALLOWED: &[&str] = &[
    "test", "check", "build", "clippy", "nextest", "doc", "bench", "metadata", "tree",
];

/// Cargo options that point it at code or a manifest outside the repository.
const CARGO_DENIED: &[&str] = &["--path", "--manifest-path", "--git"];

// frob:ticket 01M9PSW0Z6292Q9FEE6N6WJ8VE
/// Refuse a cargo subcommand outside [`CARGO_ALLOWED`] (`install`, `run`, `publish`, ...), the options in
/// [`CARGO_DENIED`], and any path argument that is absolute or climbs out with `..`.
/// Arguments after a bare `--` belong to the test binary and are not inspected.
fn check_cargo(tool: &str, args: &[String]) -> Result<()> {
    let deny = |flag: &str, why: &str| {
        Err(EvidenceError::FlagDenied {
            tool: tool.to_owned(),
            flag: flag.to_owned(),
            why: why.to_owned(),
        })
    };
    let outside = "a cargo path must be inside the repository, not an absolute or `..` path";
    let mut sub_seen = false;
    let mut skip = false;
    for arg in args.iter().take_while(|a| *a != "--") {
        if std::mem::take(&mut skip) {
            if escapes_repo(arg) {
                return deny(arg, outside);
            }
            continue;
        }
        let stem = arg.split_once('=').map_or(arg.as_str(), |(s, _)| s);
        if CARGO_DENIED.contains(&stem) {
            return deny(
                stem,
                "it points cargo at code or a manifest outside the repository",
            );
        }
        if arg.starts_with('-') && arg != "-" {
            if option_escapes(arg) {
                return deny(arg, outside);
            }
            skip = arg == "--color";
        } else if !sub_seen {
            sub_seen = true;
            if !CARGO_ALLOWED.contains(&arg.as_str()) {
                return deny(
                    arg,
                    "only test, check, build, clippy, nextest, doc, bench, metadata and tree may run as cargo evidence",
                );
            }
        } else if escapes_repo(arg) {
            return deny(arg, outside);
        }
    }
    Ok(())
}

// frob:ticket 01M8M95BCV3XBEZPT3VBH3Q33S
/// Git subcommands that only read the repository; every other subcommand is refused (defence in depth beside [`DENY_RULES`]).
const GIT_READ_ONLY: &[&str] = &[
    "log",
    "diff",
    "show",
    "status",
    "rev-parse",
    "rev-list",
    "ls-files",
    "ls-tree",
    "cat-file",
    "blame",
    "describe",
    "shortlog",
    "merge-base",
    "name-rev",
    "for-each-ref",
    "show-ref",
    "diff-tree",
    "diff-index",
    "diff-files",
    "count-objects",
    "grep",
    "version",
];

/// Subcommands that read only when given a listing flag.
const GIT_LIST_ONLY: &[(&str, &[&str])] = &[
    (
        "branch",
        &[
            "--list",
            "-l",
            "--show-current",
            "--contains",
            "--merged",
            "--no-merged",
        ],
    ),
    (
        "tag",
        &["--list", "-l", "--contains", "--merged", "--no-merged"],
    ),
];

/// Refuse a git subcommand that can write or run code (`bisect run`, `submodule foreach`, `filter-branch`, `rebase`, ...).
fn check_git_subcommand(tool: &str, args: &[String]) -> Result<()> {
    let value_options = DENY_RULES
        .iter()
        .find(|r| r.program == "git")
        .map_or(&[][..], |r| r.value_options);
    let mut skip = false;
    let mut found = None;
    for (i, arg) in args.iter().enumerate() {
        if std::mem::take(&mut skip) {
            continue;
        }
        if arg.starts_with('-') && arg != "-" {
            skip = value_options.contains(&arg.as_str());
            continue;
        }
        found = Some((i, arg.as_str()));
        break;
    }
    let Some((at, sub)) = found else {
        return Ok(()); // `git --version` and the like name no subcommand
    };
    let listing = GIT_LIST_ONLY
        .iter()
        .find(|(s, _)| *s == sub)
        .is_some_and(|(_, flags)| {
            args[at + 1..]
                .iter()
                .take_while(|a| *a != "--")
                .any(|a| flags.contains(&a.as_str()))
        });
    if GIT_READ_ONLY.contains(&sub) || listing {
        return Ok(());
    }
    Err(EvidenceError::FlagDenied {
        tool: tool.to_owned(),
        flag: sub.to_owned(),
        why: "only read-only git subcommands may run as evidence (log, diff, show, status, rev-parse, rev-list, ls-files, cat-file, blame, describe, branch --list, tag --list and the like)".to_owned(),
    })
}

/// `Some(attached value)` when `arg` is `flag`, `flag=value`, an abbreviation of a long `flag`, or (short
/// `flag`) a cluster holding it. The text is the value attached to the flag, empty when none.
// frob:ticket 01M9PSW3G2TGV1TB0JPY8GT86A
fn flag_tail<'a>(arg: &'a str, flag: &str, value_options: &[&str]) -> Option<&'a str> {
    if arg.starts_with("--") {
        let (stem, value) = arg.split_once('=').unwrap_or((arg, ""));
        // git abbreviates long options when unambiguous, so a long prefix names the flag too.
        return (flag.starts_with("--") && stem.len() >= 5 && flag.starts_with(stem))
            .then_some(value);
    }
    let letter = flag
        .strip_prefix('-')
        .filter(|l| l.len() == 1 && !flag.starts_with("--"))?;
    for (at, c) in arg[1..].char_indices() {
        // A cluster is letters; a path or other punctuation starts an attached value, not more flags.
        if !c.is_ascii_alphabetic() {
            return None;
        }
        let rest = &arg[1 + at + c.len_utf8()..];
        if letter.starts_with(c) {
            return Some(rest);
        }
        if value_options.iter().any(|o| o.len() == 2 && o.ends_with(c)) {
            return None; // the rest of the cluster is that option's value
        }
    }
    None
}

/// Canonical paths of the running executable and its `frob`/`grimble` siblings, allowed as command tools without listing.
pub fn builtin_tools() -> Vec<PathBuf> {
    let Ok(exe) = std::env::current_exe().and_then(|e| gob_exec::canonical(&e)) else {
        return Vec::new();
    };
    let mut out = vec![exe.clone()];
    if let Some(dir) = exe.parent() {
        for name in ["frob", "grimble"] {
            if let Ok(p) = gob_exec::canonical(&dir.join(name))
                && p.is_file()
                && !out.contains(&p)
            {
                out.push(p);
            }
        }
    }
    out
}

/// The canonical path `tool` names when it is one of `builtins` (a path, or a bare name found on `PATH`).
pub fn builtin_tool(tool: &str, builtins: &[PathBuf]) -> Option<PathBuf> {
    let found = if tool.contains(['/', '\\']) {
        PathBuf::from(tool)
    } else {
        which::which(tool).ok()?
    };
    let canon = gob_exec::canonical(&found).ok()?;
    builtins.contains(&canon).then_some(canon)
}

// frob:ticket 01MB79KA3WANBYJYTD2G6TADQ0
/// Write the joined test names as an artifact file; whether the store kept them there (`false` keeps them inline).
fn put_test_list(store: &BlobStore, joined: &str) -> Result<bool> {
    Ok(store.put_artifact(joined)?.is_some())
}

// frob:ticket 01MB79KA3WANBYJYTD2G6TADQ0
/// Turn a capture into a record: redact, scrub local paths, hash, store inline or by URI.
///
/// The digest is over the scrubbed, escaped text, exactly what is stored and written to the event.
///
/// # Errors
///
/// [`EvidenceError::Io`] when the blob store cannot be written.
pub fn build_record(
    store: &BlobStore,
    scrub: &PathScrub,
    provider: Provider,
    reference: &str,
    capture: &Capture,
    accepts: &[usize],
    at: Stamp,
) -> Result<EvidenceRecord> {
    // frob:ticket 01M41PM9TCJ8MJQREJ733PZ67A
    let redacted = escape_non_ascii(&scrub.apply(&gob_log::redact(&capture.transcript)));
    let digest = digest_hex(redacted.as_bytes());
    let (uri, inline) = match store.put(&redacted)? {
        Stored::Inline(t) => (None, Some(t)),
        Stored::Uri(u) => (Some(u), None),
    };
    // frob:ticket 01M4NZCSJWT2XSEZQBVPNMA6HM
    // The full name list lives only in the artifact file; the event keeps the count and the list's digest.
    let (tests, test_count, tests_digest) = if capture.tests.is_empty() {
        (Vec::new(), None, None)
    } else {
        let joined = escape_non_ascii(&scrub.apply(&capture.tests.join("\n")));
        let count = capture.tests.len() as u64;
        if put_test_list(store, &joined)? {
            (Vec::new(), Some(count), Some(digest_hex(joined.as_bytes())))
        } else {
            (
                joined.lines().map(str::to_owned).collect(),
                Some(count),
                None,
            )
        }
    };
    Ok(EvidenceRecord {
        provider,
        reference: scrub.apply(reference),
        digest,
        uri,
        status: if capture.measured {
            Status::Measured
        } else {
            Status::Unmeasured
        },
        captured_at: at.seconds(),
        accepts: dedup_accepts(accepts),
        passed: capture.measured.then_some(capture.passed),
        exit_code: capture.exit_code,
        tests,
        test_count,
        tests_digest,
        // frob:ticket 01M4K55NZMZWBGMZ6PP6V3WPZD
        failed_tests: capture
            .failed_tests
            .iter()
            .map(|t| scrub.apply(t))
            .collect(),
        non_passing: capture.non_passing.counts(),
        inline,
        size: redacted.len() as u64,
        attestation: None,
        head: None,
        dirty: false,
        coverage: None,
        design: Vec::new(),
        commit: None,
        summary: None,
        regression: None,
        deferred: false,
    })
}

// frob:ticket 01M4HW9GZT9T70NGGAHAH1CKJF
/// Refuse a `file` reference whose bytes are not exactly a regular file tracked at `HEAD`.
///
/// Gitignored, untracked, staged-but-uncommitted, modified, symlinked, absolute and
/// `..`-escaping paths all fail: the hash would name content that exists on no ref.
/// The comparison is on raw bytes, except that a working copy whose only difference is CRLF
/// line endings (a checkout that rewrites them) equals its committed LF content.
///
/// # Errors
///
/// [`EvidenceError::FileNotCommitted`] with the reason; [`EvidenceError::Io`] when the file cannot be read.
// frob:ticket 01M9P8YNZYM7NM7A7V96WNZ363
pub fn require_committed(ws: &Workspace, path: &str) -> Result<()> {
    committed_content(ws, path).map(drop)
}

/// `bytes` with every CRLF pair turned into LF.
// frob:ticket 01M9P8YNZYM7NM7A7V96WNZ363
fn crlf_to_lf(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    for (i, b) in bytes.iter().enumerate() {
        if *b == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
            continue;
        }
        out.push(*b);
    }
    out
}

/// The committed (`HEAD`) bytes of `path`, once the working copy is verified to match them; see [`require_committed`].
///
/// # Errors
///
/// As [`require_committed`].
// frob:ticket 01M9P8YNZYM7NM7A7V96WNZ363
fn committed_content(ws: &Workspace, path: &str) -> Result<Vec<u8>> {
    let refuse = |reason: &str| {
        tracing::warn!(path, reason, "file evidence refused");
        Err(EvidenceError::FileNotCommitted {
            path: path.to_owned(),
            reason: reason.to_owned(),
        })
    };
    let Ok(rel) = gob_path::RelPath::new(path.strip_prefix("./").unwrap_or(path)) else {
        return refuse("is not a path inside the repository");
    };
    let rel = rel.as_str();
    let disk = read_regular_under(&ws.root, path)?;
    let repo = ws.ledger.repo();
    if repo.rev_parse("HEAD").is_err() {
        return refuse("is not committed (the repository has no commit yet)");
    }
    // A committed blob over the evidence cap cannot equal a disk file read under that cap.
    let committed = match repo.read_blob_at_capped("HEAD", rel, MAX_FILE_EVIDENCE_BYTES) {
        Err(gob_git::GitError::BlobTooLarge { .. }) => {
            return refuse("differs from its committed content (it is modified)");
        }
        other => other?,
    };
    match committed {
        None => refuse("is not tracked at HEAD (it is untracked, gitignored or only staged)"),
        Some(committed) if committed != disk && committed != crlf_to_lf(&disk) => {
            refuse("differs from its committed content (it is modified)")
        }
        Some(committed) => {
            tracing::debug!(path, "file evidence matches HEAD");
            Ok(committed)
        }
    }
}

/// Hash the file at `path` (relative to `root`) as a `file` record.
///
/// # Errors
///
/// [`EvidenceError::Io`] when the file cannot be read.
pub fn hash_file(root: &Path, path: &str, accepts: &[usize], at: Stamp) -> Result<EvidenceRecord> {
    let bytes = read_regular_under(root, path)?;
    Ok(file_record(path, &bytes, accepts, at))
}

/// The `file` record for `bytes`, the content to hash.
// frob:ticket 01M9P8YNZYM7NM7A7V96WNZ363
fn file_record(path: &str, bytes: &[u8], accepts: &[usize], at: Stamp) -> EvidenceRecord {
    tracing::info!(path, bytes = bytes.len(), "file evidence hashed");
    EvidenceRecord {
        provider: Provider::File,
        reference: path.to_owned(),
        digest: digest_hex(bytes),
        uri: None,
        status: Status::Measured,
        captured_at: at.seconds(),
        accepts: dedup_accepts(accepts),
        passed: None,
        exit_code: None,
        tests: Vec::new(),
        test_count: None,
        tests_digest: None,
        failed_tests: Vec::new(),
        non_passing: NonPassingCounts::default(),
        inline: None,
        size: bytes.len() as u64,
        attestation: None,
        head: None,
        dirty: false,
        coverage: None,
        design: Vec::new(),
        commit: None,
        summary: None,
        regression: None,
        deferred: false,
    }
}

// frob:ticket 01M44YQWY2SWCH7PS9F9W0WEA9
/// The program a .NET test run needs on `PATH` (unless `[evidence.dotnet] path` names it).
pub const DOTNET_PROGRAM: &str = "dotnet";

// frob:ticket 01M44YQWY2SWCH7PS9F9W0WEA9
/// The file name `dotnet test` is told to write its TRX report to, inside the results directory.
const TRX_FILE: &str = "frob.trx";

// frob:ticket 01M44YQWY2SWCH7PS9F9W0WEA9
/// What a TRX report said: the executed and failed test ids and a readable per-test summary.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Trx {
    /// Executed and failed test ids (`Namespace.Type.Method`).
    pub parsed: Parsed,
    /// One line per result (`Passed id [duration]`), with the error message and stdout under a non-passing one.
    pub summary: String,
}

// frob:ticket 01M44YQWY2SWCH7PS9F9W0WEA9
/// The text of the first `<tag>` element in `body`, decoded (CDATA kept verbatim), or `None` when absent.
fn xml_element_text(body: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let from = body.find(&open)? + open.len();
    let len = body[from..].find(&format!("</{tag}>"))?;
    let raw = &body[from..from + len];
    let trimmed = raw.trim();
    Some(
        trimmed
            .strip_prefix("<![CDATA[")
            .and_then(|c| c.strip_suffix("]]>"))
            .map_or_else(|| xml_unescape(raw), str::to_owned),
    )
}

// frob:ticket 01M44YQWY2SWCH7PS9F9W0WEA9
// frob:ticket 01M92Y1G59CK31VS904AEHWKWC
/// Map each `UnitTest` id of the TRX `TestDefinitions` to its `Namespace.Type.Method` name.
///
/// `MSTest` writes `className` assembly-qualified (`Ns.Type, Assembly, Version=...`); nested types use `+`.
fn trx_definitions(xml: &str) -> std::collections::HashMap<String, String> {
    let mut out = std::collections::HashMap::new();
    let mut rest = xml;
    while let Some(at) = rest.find("<UnitTest ") {
        rest = &rest[at + "<UnitTest ".len()..];
        let Some(tag_end) = rest.find('>') else { break };
        let tag = &rest[..tag_end];
        let close = rest[tag_end..]
            .find("</UnitTest>")
            .map_or(rest.len(), |c| tag_end + c);
        let body = &rest[tag_end..close];
        let Some(id) = xml_attr(&format!(" {tag}"), "id") else {
            continue;
        };
        let Some(method_at) = body.find("<TestMethod") else {
            continue;
        };
        let method_tag = &body[method_at
            ..body[method_at..]
                .find('>')
                .map_or(body.len(), |e| method_at + e)];
        let (Some(class), Some(name)) = (
            xml_attr(method_tag, "className"),
            xml_attr(method_tag, "name"),
        ) else {
            continue;
        };
        let class = class
            .split(',')
            .next()
            .unwrap_or_default()
            .trim()
            .replace('+', ".");
        let full = if name.starts_with(&format!("{class}.")) {
            name
        } else {
            format!("{class}.{name}")
        };
        out.insert(id, full);
    }
    out
}

// frob:ticket 01M44YQWY2SWCH7PS9F9W0WEA9
/// The tests in a TRX report (`dotnet test --logger trx`), named `Namespace.Type.Method`.
///
/// The name comes from the result's `UnitTest` definition (`TestMethod className` and `name`), so a
/// parameterized case folds into its method; a result without a definition keeps its `testName`.
/// `Passed` counts as executed, `Failed`, `Error`, `Timeout` and `Aborted` as executed and failed;
/// `NotExecuted`, `Inconclusive` and the rest did not run and are left out. A repeated name is one test,
/// failed if any case failed. The summary lists every result with its duration; a failure also shows its
/// error message and stdout, to be redacted and escaped with the rest of the transcript.
pub fn parse_trx(xml: &str) -> Trx {
    let defs = trx_definitions(xml);
    let mut trx = Trx::default();
    let mut rest = xml;
    while let Some(at) = rest.find("<UnitTestResult") {
        rest = &rest[at + "<UnitTestResult".len()..];
        let Some(tag_end) = rest.find('>') else { break };
        let tag = &rest[..tag_end];
        let (body, next) = if tag.ends_with('/') {
            ("", &rest[tag_end + 1..])
        } else {
            let after = &rest[tag_end + 1..];
            let close = after.find("</UnitTestResult>").unwrap_or(after.len());
            (&after[..close], &after[close..])
        };
        rest = next;
        let outcome = xml_attr(tag, "outcome").unwrap_or_default();
        let duration = xml_attr(tag, "duration").unwrap_or_default();
        let test_name = xml_attr(tag, "testName").unwrap_or_default();
        let id = xml_attr(tag, "testId")
            .and_then(|t| defs.get(&t).cloned())
            .unwrap_or_else(|| test_name.clone());
        let failed = matches!(outcome.as_str(), "Failed" | "Error" | "Timeout" | "Aborted");
        writeln!(trx.summary, "{outcome} {test_name} [{duration}]").ok();
        if failed {
            for (label, tag) in [("message", "Message"), ("stdout", "StdOut")] {
                if let Some(text) = xml_element_text(body, tag).filter(|t| !t.trim().is_empty()) {
                    for line in text.trim().lines() {
                        writeln!(trx.summary, "    {label}: {line}").ok();
                    }
                }
            }
        }
        if outcome == "Passed" || failed {
            trx.parsed.note(&id, failed);
        }
    }
    trx
}

// frob:ticket 01M44YQWY2SWCH7PS9F9W0WEA9
/// Backslash-escape the characters a `VSTest` filter value treats as syntax (`\ ( ) & | = ! ~`).
fn vstest_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        if matches!(c, '\\' | '(' | ')' | '&' | '|' | '=' | '!' | '~') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

// frob:ticket 01M44YQWY2SWCH7PS9F9W0WEA9
/// The `VSTest` `--filter` expression that selects the C# tests `ids` (`Namespace.Type.Method`).
///
/// Each id matches exactly (`FullyQualifiedName=id`) or as the method of parameterized cases
/// (`FullyQualifiedName~id(`, whose display name carries the arguments); an id never matches a longer method name.
pub fn dotnet_filter(ids: &[String]) -> String {
    ids.iter()
        .map(|id| {
            let e = vstest_escape(id);
            format!("FullyQualifiedName={e}|FullyQualifiedName~{e}\\(")
        })
        .collect::<Vec<_>>()
        .join("|")
}

// frob:ticket 01M44YQWY2SWCH7PS9F9W0WEA9
/// True when `arg` names a project or solution for `dotnet test` rather than a test id.
fn is_dotnet_project_arg(arg: &str) -> bool {
    [".csproj", ".fsproj", ".vbproj", ".sln", ".slnx", ".slnf"]
        .iter()
        .any(|ext| arg.ends_with(ext))
}

// frob:ticket 01M4DYPG8A4CEY04ARSW3H4AJR
/// The reference arguments of one `dotnet test` run, sorted by role.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct DotnetArgs {
    /// Allowed runner flags, in order, with their values (`--no-build`, `-c`, `Release`).
    pub flags: Vec<String>,
    /// Project and solution paths.
    pub projects: Vec<String>,
    /// Fully qualified test ids.
    pub ids: Vec<String>,
}

// frob:ticket 01M4DYPG8A4CEY04ARSW3H4AJR
/// Sort the reference arguments of a `dotnet test` run into allowed flags, projects and test ids.
///
/// Allowed flags are `--no-build`, `--no-restore`, and `-c`/`--configuration` followed by a build
/// configuration name (letters, digits, `_`, `-` and `.`, not starting with `-`). Any other argument starting
/// with `-` is refused so a reference cannot smuggle options.
///
/// # Errors
///
/// [`EvidenceError::BadReference`] for an unknown option or a configuration flag without a usable value.
pub fn split_dotnet_args(args: &[String]) -> Result<DotnetArgs> {
    let mut out = DotnetArgs::default();
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--no-build" | "--no-restore" => out.flags.push(arg.clone()),
            "-c" | "--configuration" => {
                let value = it.next().filter(|v| {
                    !v.is_empty()
                        && !v.starts_with('-')
                        && v.chars()
                            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
                });
                let Some(value) = value else {
                    return Err(EvidenceError::BadReference(format!(
                        "`{arg}` needs a build configuration name such as `Release`"
                    )));
                };
                out.flags.push(arg.clone());
                out.flags.push(value.clone());
            }
            a if a.starts_with('-') => {
                return Err(EvidenceError::BadReference(format!(
                    "`{a}` is not an allowed option; allowed are --no-build, --no-restore and -c/--configuration <name>, then project paths and fully qualified test ids"
                )));
            }
            a if is_dotnet_project_arg(a) => out.projects.push(arg.clone()),
            _ => out.ids.push(arg.clone()),
        }
    }
    Ok(out)
}

// frob:ticket 01M44YQWY2SWCH7PS9F9W0WEA9
/// What one `dotnet test` run needs.
#[derive(Debug, Clone, Copy)]
pub struct DotnetRun<'a> {
    /// `[evidence] allowed_tools`; `dotnet` must be listed.
    pub allowed: &'a [String],
    /// `[evidence.dotnet] path`: the executable to run; empty finds `dotnet` on `PATH`.
    pub path: &'a str,
    /// The directory `dotnet test` runs in.
    pub cwd: &'a Path,
    /// Project or solution paths (as in the reference) and fully qualified test ids; no ids runs every test.
    pub args: &'a [String],
    /// Wall-clock limit for the `dotnet` process.
    pub timeout: Duration,
}

// frob:ticket 01M44YQWY2SWCH7PS9F9W0WEA9
/// Run `dotnet test` on the projects and test ids in `job.args` and capture the verdict and executed tests from its TRX.
///
/// Arguments ending in a project or solution extension (`.csproj`, `.sln`, ...) are passed as the thing to
/// test; every other argument is a test id and becomes part of a `--filter` ([`dotnet_filter`]). An argument
/// starting with `-` is refused unless it is an allowed flag ([`split_dotnet_args`]), so a reference cannot smuggle options. `dotnet` runs with a fresh
/// `--results-directory` whose TRX is parsed and removed; the transcript is `dotnet`'s stdout and stderr then
/// the per-test summary, left to [`build_record`] to redact and escape.
///
/// # Errors
///
/// [`EvidenceError::ToolNotAllowed`] when `dotnet` is not allowlisted, [`EvidenceError::RunnerMissing`] when
/// the executable is absent or `dotnet --version` does not exit 0 (no SDK), [`EvidenceError::BadReference`] for
/// an option-like argument, [`EvidenceError::Io`] when the results directory cannot be made,
/// [`EvidenceError::Exec`] when `dotnet` cannot start.
// frob:ticket 01M9GM7R26RVVRAHX5KET28JAF
pub fn run_dotnet(runner: &Runner, job: &DotnetRun<'_>) -> Result<Capture> {
    let DotnetRun {
        allowed,
        path,
        cwd,
        args,
        timeout,
    } = *job;
    if !allowed.iter().any(|a| a == DOTNET_PROGRAM) {
        tracing::warn!("dotnet evidence refused: tool not allowlisted");
        return Err(EvidenceError::ToolNotAllowed {
            tool: DOTNET_PROGRAM.to_owned(),
        });
    }
    let split = split_dotnet_args(args).inspect_err(|e| {
        tracing::warn!(error = %e, "dotnet evidence refused: bad argument");
    })?;
    let missing = || {
        tracing::warn!("dotnet test run refused: dotnet SDK missing");
        EvidenceError::RunnerMissing {
            missing: DOTNET_PROGRAM.to_owned(),
            runner: DOTNET_PROGRAM.to_owned(),
        }
    };
    let program = if path.is_empty() {
        which::which(DOTNET_PROGRAM).map_err(|_| missing())?;
        Program::Tool {
            name: DOTNET_PROGRAM.to_owned(),
        }
    } else if Path::new(path).is_file() {
        Program::Hook {
            path: PathBuf::from(path),
        }
    } else {
        return Err(missing());
    };
    let probe = runner.run(&spec(
        program.clone(),
        vec!["--version".to_owned()],
        cwd,
        Duration::from_secs(60),
    ));
    if !probe.is_ok_and(|o| o.status == Outcome::Exited(0)) {
        return Err(missing());
    }
    let results = private_run_dir("frob-dotnet")?;
    let DotnetArgs {
        flags,
        projects,
        ids,
    } = split;
    let mut full = vec!["test".to_owned()];
    full.extend(projects);
    full.extend(flags);
    full.extend([
        "--nologo".to_owned(),
        "--logger".to_owned(),
        format!("trx;LogFileName={TRX_FILE}"),
        "--results-directory".to_owned(),
        Shown::with_home(&results, None).to_string(),
    ]);
    if !ids.is_empty() {
        full.extend(["--filter".to_owned(), dotnet_filter(&ids)]);
    }
    let out = runner.run(&spec(program, full, cwd, timeout));
    let xml = read_report(&results.join(TRX_FILE));
    if let Err(e) = gob_fs::remove_dir_all_if_present(&results) {
        tracing::warn!(path = %Shown::of(&results), error = %e, "could not remove the results directory");
    }
    let out = out?;
    let xml = xml?;
    let trx = parse_trx(&xml);
    let mut transcript = out.stdout;
    transcript.push_str(&out.stderr);
    if !trx.summary.is_empty() {
        transcript.push_str("\n-- trx results --\n");
        transcript.push_str(&trx.summary);
    }
    let (exit_code, measured) = exit_of(out.status);
    let passed = exit_code == Some(0) && trx.parsed.failed.is_empty();
    tracing::info!(?exit_code, passed, tests = trx.parsed.tests.len(), failed = ?trx.parsed.failed, "dotnet tests captured");
    Ok(Capture {
        exit_code,
        passed,
        measured,
        tests: trx.parsed.tests,
        failed_tests: trx.parsed.failed,
        non_passing: NonPassing::default(),
        transcript,
    })
}

// frob:ticket 01M44YQWY2SWCH7PS9F9W0WEA9
/// True when a `dotnet test` run exited 0 yet executed no test (the filter matched nothing), which is no measurement.
pub fn dotnet_matched_no_tests(cap: &Capture) -> bool {
    cap.tests.is_empty() && cap.exit_code == Some(0)
}

// frob:ticket 01M44YQZWPY9W2S61NW7TYPNJQ
/// The project-relative file that names the editor version a Unity project needs.
pub const UNITY_VERSION_FILE: &str = "ProjectSettings/ProjectVersion.txt";

// frob:ticket 01M44YQZWPY9W2S61NW7TYPNJQ
/// The operating system family, which decides where Unity Hub installs editors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnityHost {
    /// Windows: `C:/Program Files/Unity/Hub/Editor/<version>/Editor/Unity.exe`.
    Windows,
    /// macOS: `/Applications/Unity/Hub/Editor/<version>/Unity.app/Contents/MacOS/Unity`.
    MacOs,
    /// Linux and the rest: `~/Unity/Hub/Editor/<version>/Editor/Unity`.
    Linux,
}

/// The Windows drive Unity Hub installs to by default.
const WINDOWS_DRIVE: &str = "C:";
/// The macOS directory Unity Hub installs under by default.
const MACOS_APPS: &str = "/Applications";
/// The editor directory below the Hub install root (and below `~` on Linux).
const HUB_TAIL: &str = "Unity/Hub/Editor";

impl UnityHost {
    /// The family this binary was built for.
    pub fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else {
            Self::Linux
        }
    }

    /// Unity Hub's default editor install directories (each holds one directory per version) for this family.
    ///
    /// `home` is the user's home directory, needed on Linux only.
    pub fn hub_roots(self, home: Option<&Path>) -> Vec<PathBuf> {
        match self {
            Self::Windows => vec![PathBuf::from(format!(
                "{WINDOWS_DRIVE}/Program Files/{HUB_TAIL}"
            ))],
            Self::MacOs => vec![PathBuf::from(format!("{MACOS_APPS}/{HUB_TAIL}"))],
            Self::Linux => home.map(|h| h.join(HUB_TAIL)).into_iter().collect(),
        }
    }

    /// The editor executable inside one version directory of a Hub install root.
    pub fn editor_in(self, hub_root: &Path, version: &str) -> PathBuf {
        let dir = hub_root.join(version);
        match self {
            Self::Windows => dir.join("Editor/Unity.exe"),
            Self::MacOs => dir.join("Unity.app/Contents/MacOS/Unity"),
            Self::Linux => dir.join("Editor/Unity"),
        }
    }
}

// frob:ticket 01M44YQZWPY9W2S61NW7TYPNJQ
/// The editor version `ProjectSettings/ProjectVersion.txt` requires (`m_EditorVersion: 6000.0.43f1`), or `None` when absent.
pub fn parse_unity_version(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let v = line.trim().strip_prefix("m_EditorVersion:")?.trim();
        (!v.is_empty()).then(|| v.to_owned())
    })
}

// frob:ticket 01M44YQZWPY9W2S61NW7TYPNJQ
/// Where to find the Unity editor for one project.
#[derive(Debug, Clone, Copy)]
pub struct UnityLookup<'a> {
    /// The Unity project directory (the one holding `ProjectSettings/`).
    pub project: &'a Path,
    /// `[evidence.unity] editor`: an explicit editor path (relative paths start at `base`); empty uses the Hub.
    pub configured: &'a str,
    /// The directory a relative `configured` path starts at (the repository root).
    pub base: &'a Path,
    /// The Hub editor install directories to search, in order ([`UnityHost::hub_roots`]).
    pub hub_roots: &'a [PathBuf],
    /// The OS family, which decides the editor's path under a Hub root.
    pub host: UnityHost,
}

// frob:ticket 01M44YQZWPY9W2S61NW7TYPNJQ
/// The Unity editor a run will use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnityEditor {
    /// The editor executable.
    pub path: PathBuf,
    /// The version the project requires, when its version file says (an explicit path is used whatever it says).
    pub version: Option<String>,
}

// frob:ticket 01M44YQZWPY9W2S61NW7TYPNJQ
/// Find the Unity editor for `look.project`: `[evidence.unity] editor` when set, else the version in `ProjectVersion.txt` under the Hub roots.
///
/// An explicit editor is used whatever the version file says. Otherwise the editor must be the exact
/// version the project names; no other version is ever substituted, and nothing is guessed when the
/// version file is missing.
///
/// # Errors
///
/// [`EvidenceError::UnityEditor`] naming the required version and the `[evidence.unity] editor` key when the
/// configured path is not a file, the version file is missing or unreadable, or no Hub root holds that version.
pub fn find_unity_editor(look: &UnityLookup<'_>) -> Result<UnityEditor> {
    let version_file = look.project.join(UNITY_VERSION_FILE);
    let version =
        gob_fs::read_repo_file_capped(look.project, UNITY_VERSION_FILE, gob_fs::MAX_CONFIG_BYTES)
            .ok()
            .flatten()
            .and_then(|t| parse_unity_version(&t));
    if !look.configured.is_empty() {
        let path = look.base.join(look.configured);
        if path.is_file() {
            tracing::info!(editor = %Shown::of(&path), "unity editor taken from [evidence.unity] editor");
            return Ok(UnityEditor { path, version });
        }
        tracing::warn!(editor = %Shown::of(&path), "unity editor refused: configured path is not a file");
        return Err(EvidenceError::UnityEditor {
            problem: format!(
                "[evidence.unity] editor is `{}` but no file exists there",
                look.configured
            ),
        });
    }
    find_in_hub(look, &version_file, version)
}

/// Search the Hub roots for the editor version the project needs, refusing when none is named or installed.
fn find_in_hub(
    look: &UnityLookup<'_>,
    version_file: &Path,
    version: Option<String>,
) -> Result<UnityEditor> {
    let Some(wanted) = version.clone() else {
        tracing::warn!(file = %Shown::of(version_file), "unity editor refused: no editor version");
        return Err(EvidenceError::UnityEditor {
            problem: format!(
                "cannot tell which editor version the project needs ({UNITY_VERSION_FILE} is missing or has no m_EditorVersion) and [evidence.unity] editor is not set"
            ),
        });
    };
    let tried: Vec<PathBuf> = look
        .hub_roots
        .iter()
        .map(|root| look.host.editor_in(root, &wanted))
        .collect();
    if let Some(path) = tried.iter().find(|p| p.is_file()) {
        tracing::info!(editor = %Shown::of(path), version = %wanted, "unity editor found in the Hub");
        return Ok(UnityEditor {
            path: path.clone(),
            version,
        });
    }
    let searched = if tried.is_empty() {
        "no Unity Hub install location is known on this machine".to_owned()
    } else {
        format!(
            "looked for {}",
            tried
                .iter()
                .map(|p| format!("`{}`", Shown::of(p)))
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    tracing::warn!(version = %wanted, %searched, "unity editor refused: required version not installed");
    Err(EvidenceError::UnityEditor {
        problem: format!(
            "the project needs Unity editor {wanted} (from {UNITY_VERSION_FILE}) and it is not installed ({searched}); set [evidence.unity] editor to the executable to use another location"
        ),
    })
}

// frob:ticket 01M44YQZWPY9W2S61NW7TYPNJQ
/// A refusal when the editor's output says it has no valid license, else `None`.
///
/// Unity prints `No valid Unity Editor license found` (and variants for an expired or unacquirable license)
/// to its log and exits without running anything; a run whose log says so measured nothing and must record
/// nothing. `version` is the required editor version for the message. The match is on those documented
/// phrases, case-insensitively, anywhere in `log`.
pub fn unity_license_refusal(version: Option<&str>, log: &str) -> Option<EvidenceError> {
    const PHRASES: [&str; 5] = [
        "no valid unity editor license",
        "no valid license",
        "failed to acquire license",
        "unable to acquire license",
        "license has expired",
    ];
    let hit = log.lines().find(|line| {
        let l = line.to_ascii_lowercase();
        PHRASES.iter().any(|p| l.contains(p))
    })?;
    tracing::warn!(line = hit.trim(), "unity editor reports no valid license");
    Some(EvidenceError::UnityLicense {
        version: version.unwrap_or("(version unknown)").to_owned(),
        detail: hit.trim().to_owned(),
    })
}

// frob:ticket 01M44YR0AAJ0X0BGXX7F17DMKH
/// The file Unity holds open in `Temp/` while an editor has the project open.
pub const UNITY_LOCK_FILE: &str = "Temp/UnityLockfile";

// frob:ticket 01M44YR0AAJ0X0BGXX7F17DMKH
/// Which Unity Test Framework platform a run uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnityMode {
    /// Tests run in the editor without entering play mode (the default).
    EditMode,
    /// Tests run in play mode.
    PlayMode,
}

impl UnityMode {
    /// The `-testPlatform` value and reference spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::EditMode => "EditMode",
            Self::PlayMode => "PlayMode",
        }
    }

    /// The mode spelled `text` (`EditMode` or `PlayMode`), `None` for anything else.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "EditMode" => Some(Self::EditMode),
            "PlayMode" => Some(Self::PlayMode),
            _ => None,
        }
    }
}

// frob:ticket 01M44YR0AAJ0X0BGXX7F17DMKH
/// Where one Unity run happens: which editor, in which project.
#[derive(Debug, Clone, Copy)]
pub struct UnityRun<'a> {
    /// `[evidence.unity] editor`; empty finds the Hub install of the project's version.
    pub editor: &'a str,
    /// The Unity project directory (the one holding `ProjectSettings/`).
    pub project: &'a Path,
    /// The repository root, where a relative `editor` path starts.
    pub base: &'a Path,
    /// The user's home directory, which locates the Hub on Linux.
    pub home: Option<&'a Path>,
}

// frob:ticket 01M44YR0AAJ0X0BGXX7F17DMKH
/// What one batch-mode Unity test run needs.
#[derive(Debug, Clone, Copy)]
pub struct UnityTestRun<'a> {
    /// The editor and project.
    pub run: UnityRun<'a>,
    /// The test platform.
    pub mode: UnityMode,
    /// Assembly names (`-assemblyNames`, the `.asmdef` `name`); empty runs every assembly of the platform.
    pub assemblies: &'a [String],
    /// Fully qualified test ids (`-testFilter`); empty runs every test.
    pub ids: &'a [String],
}

// frob:ticket 01M44YR0AAJ0X0BGXX7F17DMKH
// frob:ticket 01M92Y1GM8SCCDKZA9K1X5GN3J
/// The nearest ancestor directory of `asmdef` (repo-relative) under `root` that holds `ProjectSettings/`, else `root`.
///
/// An absolute or `..` path names nothing inside the repository, so it selects `root`.
pub fn unity_project_dir(root: &Path, asmdef: &str) -> PathBuf {
    if gob_path::RelPath::new(asmdef.strip_prefix("./").unwrap_or(asmdef)).is_err() {
        return root.to_path_buf();
    }
    let mut dir = Path::new(asmdef).parent();
    while let Some(rel) = dir {
        let candidate = root.join(rel);
        if candidate.join("ProjectSettings").is_dir() {
            return candidate;
        }
        dir = rel.parent();
    }
    root.to_path_buf()
}

// frob:ticket 01M44YR0AAJ0X0BGXX7F17DMKH
/// The assembly name of a repo-relative `.asmdef` (its JSON `name`), the file stem when unreadable; a non-`.asmdef` id is its own name.
pub fn unity_assembly_name(root: &Path, id: &str) -> String {
    if !id.ends_with(".asmdef") {
        return id.strip_prefix("unity:").unwrap_or(id).to_owned();
    }
    let named = gob_fs::read_repo_file_capped(root, id, gob_fs::MAX_CONFIG_BYTES)
        .ok()
        .flatten()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["name"].as_str().map(str::to_owned));
    named.unwrap_or_else(|| {
        tracing::warn!(id, "asmdef unreadable or unnamed; using its file stem");
        id.rsplit('/')
            .next()
            .and_then(|f| f.strip_suffix(".asmdef"))
            .unwrap_or(id)
            .to_owned()
    })
}

// frob:ticket 01M44YR0AAJ0X0BGXX7F17DMKH
/// Refuse a run while another editor instance has the project open (a Unity project cannot be opened twice).
///
/// # Errors
///
/// [`EvidenceError::UnityProjectOpen`] when `Temp/UnityLockfile` exists under the project.
pub fn check_unity_unlocked(project: &Path) -> Result<()> {
    let lock = project.join(UNITY_LOCK_FILE);
    if lock.exists() {
        tracing::warn!(lock = %Shown::of(&lock), "unity project is open in another editor; refusing");
        return Err(EvidenceError::UnityProjectOpen {
            project: Shown::with_home(project, None).to_string(),
        });
    }
    Ok(())
}

// frob:ticket 01M44YR0AAJ0X0BGXX7F17DMKH
/// The tests in an `NUnit` 3 result file (`<test-case>` elements), named `Namespace.Type.Method`.
///
/// The name is `classname` and `methodname` when present (nested `+` becomes `.`), else the `fullname` up to its
/// first `(`, so a parameterized case folds into its method. `Passed` is executed; `Failed` (any label)
/// is executed and failed; `Skipped`, `Inconclusive`, `Warning` and the rest did not pass or fail and are left out. A repeated
/// name is one test, failed if any case failed. The summary lists each result with its duration; a failure also
/// shows its message and output, to be redacted and escaped with the rest of the transcript.
pub fn parse_nunit(xml: &str) -> Trx {
    let mut trx = Trx::default();
    let mut rest = xml;
    while let Some(at) = rest.find("<test-case ") {
        rest = &rest[at + "<test-case".len()..];
        let Some(tag_end) = rest.find('>') else { break };
        let tag = &rest[..tag_end];
        let (body, next) = if tag.ends_with('/') {
            ("", &rest[tag_end + 1..])
        } else {
            let after = &rest[tag_end + 1..];
            let close = after.find("</test-case>").unwrap_or(after.len());
            (&after[..close], &after[close..])
        };
        rest = next;
        let outcome = xml_attr(tag, "result").unwrap_or_default();
        let duration = xml_attr(tag, "duration").unwrap_or_default();
        let full = xml_attr(tag, "fullname").unwrap_or_default();
        let id = match (xml_attr(tag, "classname"), xml_attr(tag, "methodname")) {
            (Some(class), Some(method)) => format!("{}.{method}", class.replace('+', ".")),
            _ => full.split('(').next().unwrap_or_default().replace('+', "."),
        };
        let failed = outcome == "Failed";
        writeln!(trx.summary, "{outcome} {full} [{duration}]").ok();
        if failed {
            for (label, tag) in [("message", "message"), ("output", "output")] {
                if let Some(text) = xml_element_text(body, tag).filter(|t| !t.trim().is_empty()) {
                    for line in text.trim().lines() {
                        writeln!(trx.summary, "    {label}: {line}").ok();
                    }
                }
            }
        }
        if outcome == "Passed" || failed {
            trx.parsed.note(&id, failed);
        }
    }
    trx
}

// frob:ticket 01M44YR0AAJ0X0BGXX7F17DMKH
/// Run the Unity editor in batch mode over `job` and capture the verdict and executed tests from its `NUnit` result.
///
/// Refuses first when another editor has the project open ([`check_unity_unlocked`]) or no editor is found
/// ([`find_unity_editor`]), and after the run when the editor's log says it has no valid license
/// ([`unity_license_refusal`]). The editor runs `-batchmode -nographics -runTests -testPlatform <mode> -testResults <file>`
/// plus `-assemblyNames` and `-testFilter` (semicolon separated) when given. The XML is parsed with
/// [`parse_nunit`] and removed; the transcript is the editor's output then the per-test summary, left to
/// [`build_record`] to redact and escape. A run passes only when the editor exited 0 and no test failed.
///
/// # Errors
///
/// [`EvidenceError::UnityProjectOpen`], [`EvidenceError::UnityEditor`], [`EvidenceError::UnityLicense`], [`EvidenceError::BadReference`] for an
/// option-like assembly or id, [`EvidenceError::Io`] when the results directory cannot be made,
/// [`EvidenceError::Exec`] when the editor cannot start.
// frob:ticket 01M9GM7R26RVVRAHX5KET28JAF
pub fn run_unity(runner: &Runner, job: &UnityTestRun<'_>, timeout: Duration) -> Result<Capture> {
    if let Some(bad) = job
        .assemblies
        .iter()
        .chain(job.ids)
        .find(|a| a.starts_with('-') || a.contains(';'))
    {
        tracing::warn!(arg = bad, "unity evidence refused: option-like argument");
        return Err(EvidenceError::BadReference(format!(
            "`{bad}` looks like an option or holds `;`; pass assembly names and fully qualified test ids only"
        )));
    }
    check_unity_unlocked(job.run.project)?;
    let hub_roots = UnityHost::current().hub_roots(job.run.home);
    let found = find_unity_editor(&UnityLookup {
        project: job.run.project,
        configured: job.run.editor,
        base: job.run.base,
        hub_roots: &hub_roots,
        host: UnityHost::current(),
    })?;
    let results = private_run_dir("frob-unity")?;
    let file = results.join("frob-nunit.xml");
    let mut args: Vec<String> = [
        "-batchmode",
        "-nographics",
        "-runTests",
        "-testPlatform",
        job.mode.as_str(),
        "-testResults",
    ]
    .map(str::to_owned)
    .to_vec();
    args.push(Shown::with_home(&file, None).to_string());
    args.extend([
        "-logFile".to_owned(),
        "-".to_owned(),
        "-projectPath".to_owned(),
        Shown::with_home(job.run.project, None).to_string(),
    ]);
    if !job.assemblies.is_empty() {
        args.extend(["-assemblyNames".to_owned(), job.assemblies.join(";")]);
    }
    if !job.ids.is_empty() {
        args.extend(["-testFilter".to_owned(), job.ids.join(";")]);
    }
    tracing::info!(mode = job.mode.as_str(), assemblies = ?job.assemblies, ids = job.ids.len(), "running unity tests");
    let out = runner.run(&spec(
        Program::Hook { path: found.path },
        args,
        job.run.project,
        timeout,
    ));
    let xml = read_report(&file);
    if let Err(e) = gob_fs::remove_dir_all_if_present(&results) {
        tracing::warn!(path = %Shown::of(&results), error = %e, "could not remove the results directory");
    }
    let out = out?;
    let mut transcript = out.stdout;
    transcript.push_str(&out.stderr);
    if let Some(refusal) = unity_license_refusal(found.version.as_deref(), &transcript) {
        return Err(refusal);
    }
    let xml = xml?;
    let nunit = parse_nunit(&xml);
    if !nunit.summary.is_empty() {
        transcript.push_str("\n-- nunit results --\n");
        transcript.push_str(&nunit.summary);
    }
    let (exit_code, measured) = exit_of(out.status);
    let passed = exit_code == Some(0) && nunit.parsed.failed.is_empty();
    tracing::info!(?exit_code, passed, tests = nunit.parsed.tests.len(), failed = ?nunit.parsed.failed, "unity tests captured");
    Ok(Capture {
        exit_code,
        passed,
        measured,
        tests: nunit.parsed.tests,
        failed_tests: nunit.parsed.failed,
        non_passing: NonPassing::default(),
        transcript,
    })
}

// frob:ticket 01M44YR0AAJ0X0BGXX7F17DMKH
/// True when a Unity run exited 0 yet executed no test (the filter matched nothing), which is no measurement.
pub fn unity_matched_no_tests(cap: &Capture) -> bool {
    cap.tests.is_empty() && cap.exit_code == Some(0)
}

// frob:ticket 01M44YR0AAJ0X0BGXX7F17DMKH
/// Run Unity tests for a reference `[EditMode|PlayMode] [<asmdef path>...] [<test id>...]`, refusing a run that executed no test.
///
/// The mode defaults to `EditMode`; each `.asmdef` path (repo-relative) selects its assembly and, for the first,
/// the Unity project it lives in (else the repository root); every other argument is a fully qualified test id.
fn capture_unity(ws: &Workspace, reference: &str) -> Result<Capture> {
    let mut args = split_args(reference)?;
    let mode = args
        .first()
        .and_then(|a| UnityMode::parse(a))
        .inspect(|_| {
            args.remove(0);
        })
        .unwrap_or(UnityMode::EditMode);
    let (asmdefs, ids): (Vec<String>, Vec<String>) =
        args.into_iter().partition(|a| a.ends_with(".asmdef"));
    let project = asmdefs
        .first()
        .map_or_else(|| ws.root.clone(), |a| unity_project_dir(&ws.root, a));
    let assemblies: Vec<String> = asmdefs
        .iter()
        .map(|a| unity_assembly_name(&ws.root, a))
        .collect();
    let home = gob_path::home_dir();
    let cap = run_unity(
        &ws.runner(),
        &UnityTestRun {
            run: UnityRun {
                editor: &ws.unity.editor,
                project: &project,
                base: &ws.root,
                home: home.as_deref(),
            },
            mode,
            assemblies: &assemblies,
            ids: &ids,
        },
        ws.timeout(),
    )?;
    refuse_empty(
        &cap,
        unity_matched_no_tests(&cap),
        "unity run executed no tests",
        reference,
    )?;
    Ok(cap)
}

/// Run the provider named by `provider` for `reference` and return its record.
///
/// `reference` is the nextest filter args, the pytest arguments, the command line or the file path.
///
/// # Errors
///
/// Whatever the provider returns: allowlist, spawn, I/O or store failures.
pub fn capture(
    ws: &Workspace,
    provider: Provider,
    reference: &str,
    accepts: &[usize],
) -> Result<EvidenceRecord> {
    capture_with(ws, provider, reference, accepts, false)
}

// frob:ticket 01M5XD3T31J311PC2KD9Q1N24Q
/// [`capture`], additionally measuring coverage (`--coverage`) for a test-runner provider and recording the summary.
///
/// # Errors
///
/// Whatever [`capture`] returns; a coverage failure never fails the capture, it is recorded on the record.
pub fn capture_with(
    ws: &Workspace,
    provider: Provider,
    reference: &str,
    accepts: &[usize],
    coverage: bool,
) -> Result<EvidenceRecord> {
    let mut record = capture_unstamped(ws, provider, reference, accepts)?;
    if coverage {
        record.coverage = Some(crate::coverage::run_coverage(ws, provider, reference));
    }
    // frob:ticket 01M5CW05SGKV3HDVCTTMAQT9TT
    record.head = crate::guard::head_of(ws.ledger.repo());
    Ok(record)
}

// frob:ticket 01M9GB77BR3A2CMW2H4JBX8RFB
/// [`capture`] before the record is stamped with the measured commit.
fn capture_unstamped(
    ws: &Workspace,
    provider: Provider,
    reference: &str,
    accepts: &[usize],
) -> Result<EvidenceRecord> {
    tracing::info!(
        provider = provider.as_str(),
        reference,
        "capturing evidence"
    );
    let cap = match provider {
        Provider::File => {
            // frob:ticket 01M4HW9GZT9T70NGGAHAH1CKJF
            let committed = committed_content(ws, reference)?;
            return Ok(file_record(
                reference,
                &committed,
                accepts,
                ws.ledger.clock().now(),
            ));
        }
        Provider::Attestation => {
            return Err(EvidenceError::BadReference(
                "an attestation is made with --statement through attestation::attest, never captured from a reference".to_owned(),
            ));
        }
        Provider::Commit => {
            return Err(EvidenceError::BadReference(
                "a `commit` record belongs to one ticket: use `frob ticket evidence add TICKET --provider commit [--commit SHA]`".to_owned(),
            ));
        }
        Provider::Nextest => {
            let args = split_args(reference)?;
            let cap = run_nextest(
                &ws.runner(),
                &ws.root,
                &args,
                &ws.evidence.nextest_profile,
                ws.timeout(),
            )?;
            refuse_unknown_package(&cap)?;
            refuse_build_failure(&cap)?;
            refuse_empty(
                &cap,
                matched_no_tests(&cap),
                "nextest filter matched no tests",
                reference,
            )?;
            cap
        }
        Provider::Pytest => {
            let args = split_args(reference)?;
            let mut cap = run_pytest(
                &ws.runner(),
                &ws.evidence.allowed_tools,
                &ws.root,
                &ws.tests.python,
                &args,
                ws.timeout(),
            )?;
            // frob:ticket 01M5B28YM1QJJ5PCZ7SJ5VX9W8
            cap.admit_non_passing(&ws.tests.non_passing_counts);
            refuse_empty(
                &cap,
                pytest_matched_no_tests(&cap),
                "pytest collected no tests",
                reference,
            )?;
            cap
        }
        // frob:ticket 01M48NCJSRM2PV84779RNQ92ZK
        Provider::Vitest | Provider::Jest => {
            let args = split_args(reference)?;
            let cap = run_js_tests(
                &ws.runner(),
                &JsRun {
                    provider,
                    allowed: &ws.evidence.allowed_tools,
                    node: NODE_PROGRAM,
                    root: &ws.root,
                    member: "",
                    args: &args,
                    timeout: ws.timeout(),
                },
            )?;
            refuse_empty(
                &cap,
                js_matched_no_tests(&cap),
                "JavaScript runner found no tests",
                reference,
            )?;
            cap
        }
        // frob:ticket 01M44YQWY2SWCH7PS9F9W0WEA9
        Provider::Dotnet => capture_dotnet(ws, reference)?,
        // frob:ticket 01M44YR0AAJ0X0BGXX7F17DMKH
        Provider::Unity => capture_unity(ws, reference)?,
        Provider::Command => return capture_command(ws, reference, accepts),
    };
    build_record(
        &ws.store,
        &ws.scrub(),
        provider,
        reference,
        &cap,
        accepts,
        ws.ledger.clock().now(),
    )
}

// frob:ticket 01M5B4R6YPM1D0A41AX7MRCHXP
/// Run an allowlisted command and record it, with the executed count its declared report field gives (if any).
fn capture_command(ws: &Workspace, reference: &str, accepts: &[usize]) -> Result<EvidenceRecord> {
    let argv = split_args(reference)?;
    let cap = run_command(
        &ws.runner(),
        &ws.evidence.allowed_tools,
        &ws.root,
        &argv,
        ws.timeout(),
    )?;
    let executed = command_executed(&ws.evidence.report_fields, &argv, &cap, reference)?;
    let mut record = build_record(
        &ws.store,
        &ws.scrub(),
        Provider::Command,
        reference,
        &cap,
        accepts,
        ws.ledger.clock().now(),
    )?;
    record.test_count = executed;
    // frob:ticket 01M8M95BCV3XBEZPT3VBH3Q33S
    record.dirty = ws
        .ledger
        .repo()
        .status(&gob_git::StatusOptions {
            include_untracked: false,
        })
        .is_ok_and(|s| !s.is_empty());
    if record.dirty {
        tracing::warn!(
            reference,
            "command evidence was measured on a dirty work tree; the record is marked dirty and may not hold for the commit"
        );
    }
    Ok(record)
}

// frob:ticket 01M5B4R6YPM1D0A41AX7MRCHXP
/// The number at dotted `path` in the JSON a command printed: the whole stdout, else its last JSON line.
pub fn report_count(transcript: &str, path: &str) -> Option<u64> {
    let whole = serde_json::from_str::<serde_json::Value>(transcript.trim()).ok();
    let value = whole.or_else(|| {
        transcript
            .lines()
            .rev()
            .find_map(|l| serde_json::from_str::<serde_json::Value>(l.trim()).ok())
    })?;
    path.split('.')
        .try_fold(&value, |v, key| v.get(key))
        .and_then(serde_json::Value::as_u64)
}

// frob:ticket 01M5B4R6YPM1D0A41AX7MRCHXP
/// The executed-test count of a `command` run, from the tool's declared report field.
///
/// `Ok(None)` when the tool declares no field (UNMEASURED for granular evidence: the exit code alone is recorded).
/// A green run whose declared field is missing or zero is refused, since an exit code over zero executed tests is never evidence.
///
/// # Errors
///
/// [`EvidenceError::NotExecuted`] for a passing run that reported no executed test.
pub fn command_executed(
    fields: &std::collections::BTreeMap<String, String>,
    argv: &[String],
    cap: &Capture,
    reference: &str,
) -> Result<Option<u64>> {
    let Some(path) = argv.first().and_then(|t| fields.get(t)) else {
        tracing::debug!(
            reference,
            "command evidence: no report field; granular evidence unmeasured"
        );
        return Ok(None);
    };
    let count = report_count(&cap.transcript, path);
    if cap.passed && count.unwrap_or(0) == 0 {
        tracing::warn!(
            reference,
            path,
            ?count,
            "command exit 0 but report shows no executed test; refusing to record"
        );
        return Err(EvidenceError::NotExecuted {
            filter: reference.to_owned(),
            summary: format!(
                "report field `{path}` is {}",
                count.map_or_else(|| "absent".to_owned(), |c| c.to_string())
            ),
        });
    }
    Ok(count)
}

// frob:ticket 01M44YQWY2SWCH7PS9F9W0WEA9
/// Run `dotnet test` for the project paths and test ids in `reference`, refusing a run that executed no test.
fn capture_dotnet(ws: &Workspace, reference: &str) -> Result<Capture> {
    let args = split_args(reference)?;
    let cap = run_dotnet(
        &ws.runner(),
        &DotnetRun {
            allowed: &ws.evidence.allowed_tools,
            path: &ws.dotnet.path,
            cwd: &ws.root,
            args: &args,
            timeout: ws.timeout(),
        },
    )?;
    refuse_empty(
        &cap,
        dotnet_matched_no_tests(&cap),
        "dotnet test ran no tests",
        reference,
    )?;
    Ok(cap)
}

/// The runner's own summary line: the last transcript line that mentions tests, else the last non-empty line.
pub fn summary_line(transcript: &str) -> String {
    let lines: Vec<&str> = transcript
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    lines
        .iter()
        .rev()
        .find(|l| l.to_ascii_lowercase().contains("test"))
        .or(lines.last())
        .map_or_else(|| "no output".to_owned(), |l| (*l).to_owned())
}

// frob:ticket 01M3DG64CNAZ8K50HQ046VKHER
/// Refuse to record a run that executed no test: the filter matched none (`empty`), or it exited 0 with every test skipped.
///
/// A bound id needs at least one executed and passed test, so a green exit code over zero executed tests is never evidence.
fn refuse_empty(cap: &Capture, empty: bool, what: &str, reference: &str) -> Result<()> {
    if empty {
        tracing::warn!(filter = reference, "{what}; refusing to record");
        return Err(EvidenceError::NoTestsMatched {
            filter: reference.to_owned(),
        });
    }
    if cap.passed && cap.tests.is_empty() {
        let summary = summary_line(&cap.transcript);
        tracing::warn!(
            filter = reference,
            summary,
            "{what}: exit 0 but no test executed; refusing to record"
        );
        return Err(EvidenceError::NotExecuted {
            filter: reference.to_owned(),
            summary,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests;
