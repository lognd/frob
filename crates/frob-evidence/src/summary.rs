//! Run summaries: one manifest of every test that ran at a commit, with its outcome
//! (design: `evidence-classes.md` section 5).
//!
//! # Formats
//!
//! The **manifest** is text, one line per test, `OUTCOME<TAB>TEST-ID`, sorted by id, a final
//! newline after the last line. Outcomes are `pass`, `fail`, `skip` and `flaky` (passed on a
//! retry). Its blake3 is the summary digest, so the same set of outcomes always has the same
//! digest whoever wrote it. A test id is the runner's own name for the test (the ids a
//! `nextest`, `pytest`, `vitest`, `jest` or `dotnet` record already lists in `tests`; for a junit
//! report `classname::name`, or the pytest node id when the report carries `file`), and never
//! holds a tab or a line break.
//!
//! The **header** ([`Header`]) is TOML: the identity (`commit`, `tree`, `suite`, `platform`,
//! `toolchain`, `source`), the manifest's `digest` and `uri`, the outcome counts and whether the
//! run was `partial` (a selected run: a selection can bind only what the manifest lists). The
//! manifest blob is put in the `[evidence] store` (never in the ledger) and the header is a named
//! file beside it, `summary.<commit>.<source>.<suite>.<platform>.<all|part>`, so every summary at a
//! commit is found with [`find`].
//!
//! # Consumers
//!
//! `ticket evidence add --from-summary` (EC9) calls [`find`] for the commit, [`load`] for the
//! verified manifest and [`Manifest::get`] per test id; the header is what a record's `[summary]`
//! block copies (`source`, `digest`). A missing or altered blob is [`Loaded::Unmeasured`], never a
//! failure.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::{EvidenceError, Result};
use crate::provider::{Capture, node_id};
use crate::record::digest_hex;
use crate::store::{BlobStore, Fetched};

/// What happened to one test in a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    /// It ran and passed.
    Pass,
    /// It failed, timed out or crashed.
    Fail,
    /// It did not run (skipped, ignored, xfail). Never binds a criterion.
    Skip,
    /// It failed and then passed on a retry. Binds, and is shown.
    Flaky,
}

impl Outcome {
    /// The spelling in the manifest.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
            Self::Skip => "skip",
            Self::Flaky => "flaky",
        }
    }

    /// The outcome spelled `text`, or `None`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        [Self::Pass, Self::Fail, Self::Skip, Self::Flaky]
            .into_iter()
            .find(|o| o.as_str() == text)
    }

    /// Which outcome wins when one id is reported twice: the one that binds least.
    const fn weight(self) -> u8 {
        match self {
            Self::Fail => 3,
            Self::Skip => 2,
            Self::Flaky => 1,
            Self::Pass => 0,
        }
    }
}

/// How many tests had each outcome.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Counts {
    /// Tests that passed.
    pub pass: u64,
    /// Tests that failed.
    pub fail: u64,
    /// Tests that did not run.
    pub skip: u64,
    /// Tests that passed on a retry.
    pub flaky: u64,
}

impl Counts {
    /// Every test the manifest lists.
    #[must_use]
    pub const fn total(&self) -> u64 {
        self.pass + self.fail + self.skip + self.flaky
    }
}

/// Every test of a run with its outcome, sorted by id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Manifest {
    entries: BTreeMap<String, Outcome>,
}

impl Manifest {
    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    /// Record `id` with `outcome`; an id reported twice keeps the outcome that binds least (fail, then skip, flaky, pass).
    ///
    /// A tab or line break in the id becomes a space, so a line is always `OUTCOME<TAB>ID`.
    pub fn note(&mut self, id: &str, outcome: Outcome) {
        let id = id.trim().replace(['\t', '\n', '\r'], " ");
        if id.is_empty() {
            return;
        }
        let slot = self.entries.entry(id).or_insert(outcome);
        if outcome.weight() > slot.weight() {
            *slot = outcome;
        }
    }

    /// The outcome of `id`, or `None` when the run did not list it.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<Outcome> {
        self.entries.get(id).copied()
    }

    /// The tests in id order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, Outcome)> {
        self.entries.iter().map(|(id, o)| (id.as_str(), *o))
    }

    /// True when no test is listed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    /// The outcome counts.
    #[must_use]
    pub fn counts(&self) -> Counts {
        let mut c = Counts::default();
        for o in self.entries.values() {
            match o {
                Outcome::Pass => c.pass += 1,
                Outcome::Fail => c.fail += 1,
                Outcome::Skip => c.skip += 1,
                Outcome::Flaky => c.flaky += 1,
            }
        }
        c
    }

    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    /// The manifest text: `OUTCOME<TAB>ID` per line in id order.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        for (id, o) in &self.entries {
            out.push_str(o.as_str());
            out.push('\t');
            out.push_str(id);
            out.push('\n');
        }
        out
    }

    /// The summary digest: the blake3 hex of [`Self::render`].
    #[must_use]
    pub fn digest(&self) -> String {
        digest_hex(self.render().as_bytes())
    }

    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    /// Read manifest text.
    ///
    /// # Errors
    ///
    /// The reason when a line is not `OUTCOME<TAB>ID`, an outcome is unknown or an id repeats.
    pub fn parse(text: &str) -> std::result::Result<Self, String> {
        let mut entries = BTreeMap::new();
        for (n, line) in text.lines().enumerate() {
            let at = n + 1;
            let (word, id) = line
                .split_once('\t')
                .ok_or_else(|| format!("line {at} is not `OUTCOME<TAB>TEST-ID`"))?;
            let outcome = Outcome::parse(word)
                .ok_or_else(|| format!("line {at} has the unknown outcome `{word}`"))?;
            if entries.insert(id.to_owned(), outcome).is_some() {
                return Err(format!("line {at} repeats the test `{id}`"));
            }
        }
        Ok(Self { entries })
    }

    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    /// The manifest of a junit report (pytest xunit1, nextest, vitest, jest-junit, dotnet): one entry per `testcase`.
    ///
    /// A `skipped` child is `skip`, a `failure` or `error` child `fail`, and a nextest `flakyFailure` or
    /// `flakyError` child (a failed attempt followed by a pass) `flaky`.
    #[must_use]
    pub fn from_junit(xml: &str) -> Self {
        let mut manifest = Self::default();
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
            let outcome = if body.contains("<skipped") {
                Outcome::Skip
            } else if body.contains("<failure") || body.contains("<error") {
                Outcome::Fail
            } else if body.contains("<flakyFailure") || body.contains("<flakyError") {
                Outcome::Flaky
            } else {
                Outcome::Pass
            };
            manifest.note(&node_id(tag, ""), outcome);
        }
        manifest
    }

    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    /// Add what one runner captured: failed tests `fail`, the other executed tests `pass`, skipped, xfailed and xpassed ones `skip`.
    pub fn add_capture(&mut self, capture: &Capture) {
        for id in &capture.tests {
            let failed = capture.failed_tests.contains(id);
            self.note(id, if failed { Outcome::Fail } else { Outcome::Pass });
        }
        for id in &capture.failed_tests {
            self.note(id, Outcome::Fail);
        }
        let np = &capture.non_passing;
        for id in np.skipped.iter().chain(&np.xfailed).chain(&np.xpassed) {
            self.note(id, Outcome::Skip);
        }
    }

    /// Overlay `newer` onto this manifest: its outcomes replace this one's for the same id, and its other tests are added.
    pub fn overlay(&mut self, newer: &Self) {
        for (id, o) in &newer.entries {
            self.entries.insert(id.clone(), *o);
        }
    }
}

/// Who wrote a summary, and so how far it is trusted (`evidence-classes.md` 5.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// `frob test run` or `frob test record`: the author's own process.
    Local,
    /// The merge-train driver, one run per candidate.
    Train,
    /// A CI job's upload, fetched by `frob test fetch` and verified against the run.
    Ci,
}

impl Source {
    /// The spelling in the header, in `[pm.evidence] summary_sources` and in a file name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Train => "train",
            Self::Ci => "ci",
        }
    }
}

/// The header of a run summary: what was run, where, by whom and what came out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Header {
    /// The full commit the tests ran at.
    pub commit: String,
    /// The tree of that commit.
    pub tree: String,
    /// The runner set (`nextest`, `nextest+pytest`) or the name given to `frob test record --suite`.
    pub suite: String,
    /// `ARCH-OS` of the machine that ran it (`x86_64-windows`).
    pub platform: String,
    /// The toolchain the run used (free text; `unknown` when not given).
    pub toolchain: String,
    /// Who wrote it.
    pub source: Source,
    /// The manifest's blake3 hex.
    pub digest: String,
    /// Where the manifest blob is (`dir:...`).
    pub uri: String,
    /// The outcome counts.
    pub counts: Counts,
    /// True for a selected run: a selection can bind only the tests the manifest lists.
    pub partial: bool,
    /// When the summary was written (RFC 3339).
    pub recorded_at: String,
}

impl Header {
    /// The name of the header file in the store.
    #[must_use]
    pub fn key(&self) -> String {
        key(
            &self.commit,
            self.source,
            &self.suite,
            &self.platform,
            self.partial,
        )
    }
}

/// `text` reduced to `[A-Za-z0-9_-]`.
fn clean(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// `summary.<commit>.<source>.<suite>.<platform>.<all|part>`, each part reduced to `[A-Za-z0-9_-]`.
fn key(commit: &str, source: Source, suite: &str, platform: &str, partial: bool) -> String {
    format!(
        "summary.{}.{}.{}.{}.{}",
        clean(commit),
        source.as_str(),
        clean(suite),
        clean(platform),
        if partial { "part" } else { "all" }
    )
}

/// The `ARCH-OS` of this machine.
#[must_use]
pub fn platform() -> String {
    format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS)
}

/// The identity of a summary before its manifest is stored.
#[derive(Debug, Clone)]
pub struct Identity {
    /// The full commit the tests ran at.
    pub commit: String,
    /// The tree of that commit.
    pub tree: String,
    /// The runner set or suite name.
    pub suite: String,
    /// `ARCH-OS`.
    pub platform: String,
    /// The toolchain, free text.
    pub toolchain: String,
    /// Who writes it.
    pub source: Source,
    /// True for a selected run.
    pub partial: bool,
    /// When it is written (RFC 3339).
    pub recorded_at: String,
}

// frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
/// Store `manifest` and its header; a partial run is overlaid onto the partial summary already stored under the same identity, so two selected runs at one commit keep both.
///
/// # Errors
///
/// [`EvidenceError::Config`] when the store is not a `dir:` store, [`EvidenceError::Io`] when a write fails.
pub fn write(store: &BlobStore, id: &Identity, manifest: &Manifest) -> Result<Header> {
    let mut merged = manifest.clone();
    if id.partial
        && let Some(old) = find(store, &id.commit).into_iter().find(|h| {
            h.partial && h.source == id.source && h.suite == id.suite && h.platform == id.platform
        })
        && let Loaded::Manifest(mut before) = load(store, &old)
    {
        before.overlay(manifest);
        merged = before;
    }
    let text = merged.render();
    let uri = store.put_artifact(&text)?.ok_or_else(|| {
        EvidenceError::Config(
            "run summaries need a `dir:` store; set [evidence] store = \"dir:.git/frob/artifacts\""
                .to_owned(),
        )
    })?;
    let header = Header {
        commit: id.commit.clone(),
        tree: id.tree.clone(),
        suite: id.suite.clone(),
        platform: id.platform.clone(),
        toolchain: id.toolchain.clone(),
        source: id.source,
        digest: merged.digest(),
        uri,
        counts: merged.counts(),
        partial: id.partial,
        recorded_at: id.recorded_at.clone(),
    };
    let body = toml::to_string(&header)
        .map_err(|e| EvidenceError::Malformed(format!("summary header: {e}")))?;
    store.put_named(&header.key(), &body)?;
    tracing::info!(commit = %header.commit, suite = %header.suite, tests = header.counts.total(), "run summary stored");
    Ok(header)
}

// frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
/// Every summary stored for `commit` (the full hex), oldest first; a header file that does not parse is skipped.
#[must_use]
pub fn find(store: &BlobStore, commit: &str) -> Vec<Header> {
    let prefix = format!("summary.{}.", clean(commit));
    let mut found: Vec<Header> = store
        .list_named(&prefix)
        .iter()
        .filter_map(|name| store.read_named(name))
        .filter_map(|text| toml::from_str::<Header>(&text).ok())
        .filter(|h| h.commit == commit)
        .collect();
    found.sort_by(|a, b| a.recorded_at.cmp(&b.recorded_at));
    found
}

// frob:ticket 01MAMTBNNEKD7BRJSB81G4J6DE
/// Every summary stored, oldest first; a header file that does not parse is skipped.
#[must_use]
pub fn all(store: &BlobStore) -> Vec<Header> {
    let mut found: Vec<Header> = store
        .list_named("summary.")
        .iter()
        .filter_map(|name| store.read_named(name))
        .filter_map(|text| toml::from_str::<Header>(&text).ok())
        .collect();
    found.sort_by(|a, b| a.recorded_at.cmp(&b.recorded_at));
    found
}

// frob:ticket 01MAMTBTDY4G28K0HCPZF83N2B
/// Seconds from the newest stored summary's `recorded_at` to `now_unix`; `None` when none is stored or its time does not parse.
#[must_use]
pub fn newest_age_secs(store: &BlobStore, now_unix: i64) -> Option<i64> {
    let newest = all(store).pop()?;
    let at = newest.recorded_at.parse::<jiff::Timestamp>().ok()?;
    Some(now_unix - at.as_second())
}

/// The manifest a header names, or why it cannot be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Loaded {
    /// The blob was there and matched the header's digest.
    Manifest(Manifest),
    /// The blob is missing, altered or unreadable: the summary is Unmeasured, never a failure.
    Unmeasured(String),
}

// frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
/// Fetch the manifest of `header` and check it against the header's digest.
#[must_use]
pub fn load(store: &BlobStore, header: &Header) -> Loaded {
    match store.fetch_verified(&header.uri, &header.digest) {
        Fetched::Found(bytes) => match String::from_utf8(bytes)
            .map_err(|e| e.to_string())
            .and_then(|t| Manifest::parse(&t))
        {
            Ok(m) => Loaded::Manifest(m),
            Err(reason) => Loaded::Unmeasured(format!("manifest does not parse: {reason}")),
        },
        Fetched::Unmeasured { reason, .. } => Loaded::Unmeasured(reason),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    // frob:tests crates/frob-evidence/src/summary.rs::Manifest.render
    // frob:tests crates/frob-evidence/src/summary.rs::Manifest.parse
    #[test]
    fn a_manifest_is_sorted_text_that_round_trips_to_the_same_digest() {
        let mut m = Manifest::default();
        m.note("b::two", Outcome::Fail);
        m.note("a::one", Outcome::Pass);
        m.note("c::three", Outcome::Skip);
        m.note("d::four", Outcome::Flaky);
        let text = m.render();
        assert_eq!(
            text,
            "pass\ta::one\nfail\tb::two\nskip\tc::three\nflaky\td::four\n"
        );
        let back = Manifest::parse(&text).expect("parses");
        assert_eq!(back, m);
        assert_eq!(back.digest(), m.digest());
        assert_eq!(m.counts().total(), 4);
    }

    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    // frob:tests crates/frob-evidence/src/summary.rs::Manifest.parse
    #[test]
    fn a_manifest_that_is_not_in_the_format_is_refused_with_the_line() {
        assert!(Manifest::parse("pass a\n").unwrap_err().contains("line 1"));
        assert!(Manifest::parse("maybe\ta\n").unwrap_err().contains("maybe"));
        assert!(
            Manifest::parse("pass\ta\nfail\ta\n")
                .unwrap_err()
                .contains("repeats")
        );
        assert!(Manifest::parse("").unwrap().is_empty());
    }

    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    // frob:tests crates/frob-evidence/src/summary.rs::Manifest.note
    #[test]
    fn an_id_reported_twice_keeps_the_outcome_that_binds_least_and_ids_cannot_break_lines() {
        let mut m = Manifest::default();
        m.note("t", Outcome::Pass);
        m.note("t", Outcome::Fail);
        m.note("t", Outcome::Pass);
        assert_eq!(m.get("t"), Some(Outcome::Fail));
        m.note("x\ty\nz", Outcome::Pass);
        assert_eq!(m.get("x y z"), Some(Outcome::Pass));
        m.note("   ", Outcome::Pass);
        assert_eq!(m.counts().total(), 2);
    }

    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    // frob:tests crates/frob-evidence/src/summary.rs::Manifest.from_junit
    #[test]
    fn a_junit_report_gives_pass_fail_skip_and_flaky() {
        let xml = r#"<testsuites><testsuite name="x">
<testcase name="ok" classname="pkg::bin"/>
<testcase name="bad" classname="pkg::bin"><failure message="boom"/></testcase>
<testcase name="err" classname="pkg::bin"><error message="e"/></testcase>
<testcase name="sk" classname="pkg::bin"><skipped/></testcase>
<testcase name="fl" classname="pkg::bin"><flakyFailure message="first"/></testcase>
</testsuite></testsuites>"#;
        let m = Manifest::from_junit(xml);
        assert_eq!(m.get("pkg::bin::ok"), Some(Outcome::Pass));
        assert_eq!(m.get("pkg::bin::bad"), Some(Outcome::Fail));
        assert_eq!(m.get("pkg::bin::err"), Some(Outcome::Fail));
        assert_eq!(m.get("pkg::bin::sk"), Some(Outcome::Skip));
        assert_eq!(m.get("pkg::bin::fl"), Some(Outcome::Flaky));
        assert!(Manifest::from_junit("not xml").is_empty());
    }

    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    // frob:tests crates/frob-evidence/src/summary.rs::Manifest.add_capture
    #[test]
    fn a_capture_maps_executed_failed_and_non_passing_tests() {
        let capture = Capture {
            exit_code: Some(1),
            passed: false,
            measured: true,
            tests: vec!["a".to_owned(), "b".to_owned()],
            failed_tests: vec!["b".to_owned()],
            non_passing: crate::provider::NonPassing {
                skipped: vec!["s".to_owned()],
                xfailed: vec!["xf".to_owned()],
                xpassed: Vec::new(),
            },
            transcript: String::new(),
        };
        let mut m = Manifest::default();
        m.add_capture(&capture);
        assert_eq!(m.get("a"), Some(Outcome::Pass));
        assert_eq!(m.get("b"), Some(Outcome::Fail));
        assert_eq!(m.get("s"), Some(Outcome::Skip));
        assert_eq!(m.get("xf"), Some(Outcome::Skip));
    }

    // frob:ticket 01MAMTBMZ7ATAJJD0T98KCBY15
    // frob:tests crates/frob-evidence/src/summary.rs::key
    #[test]
    fn the_header_key_is_a_plain_file_name() {
        let k = key("abc123", Source::Local, "next est", "x86_64-windows", true);
        assert_eq!(k, "summary.abc123.local.next_est.x86_64-windows.part");
    }
}
