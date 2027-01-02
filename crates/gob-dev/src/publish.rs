//! `cargo dev publish`: publish the workspace crates to crates.io in dependency order.
//!
//! The run is resumable by construction: every crate whose exact version is
//! already on the index is skipped, so a re-run after a partial failure
//! continues at the first unpublished crate and never needs a version bump.
//! The registry and the cargo invocation are traits ([`Registry`],
//! [`CargoRunner`]) so tests drive the whole flow with fakes and nothing
//! reaches crates.io; [`CratesIo`] and [`CargoCli`] are the real
//! implementations, spawned through `gob-exec` (PROC001).
//! crates.io rate limits are handled, not fatal: a 429 carries the time to retry
//! (`Retry-After` or "try again after `<date>`"); [`publish_all`] and [`reserve_names`] wait it out
//! within `max_wait` and otherwise stop with [`PublishError::RateLimitBudget`], which
//! names the next crate and the retry time and maps to [`RESUMABLE_EXIT`].
//! [`reserve_names`] publishes 0.0.0 placeholders for names missing from the index, paced
//! to the new-crate limit, so a first release only publishes new versions.
//! Design: `docs/design/frob/pm-and-releases.md` section 16 (publishing) and `monorepo.md` 4.
// frob:ticket 01M4069Y65FA7GGXG2F6N2KET1
// frob:ticket 01M42026M27TR9YV0C60JTYGH0

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Duration;

use gob_exec::{Limits, Outcome, Program, Runner, Spec};
use serde::Deserialize;

/// Base URL of the crates.io sparse index.
pub const INDEX_URL: &str = "https://index.crates.io";

/// Wall-clock limit for one `cargo publish` (package, verify build, upload).
const PUBLISH_TIMEOUT: Duration = Duration::from_mins(30);
/// Wall-clock limit for one metadata or index read.
const READ_TIMEOUT: Duration = Duration::from_mins(2);
/// Process exit status of a run that stopped on the rate limit and can be re-run later (`EX_TEMPFAIL`).
pub const RESUMABLE_EXIT: u8 = 75;
/// Wait assumed when a 429 names no retry time.
const FALLBACK_WAIT: Duration = Duration::from_mins(5);
/// Slack added to a stated retry time so the retry lands after it.
const RETRY_SLACK: Duration = Duration::from_secs(5);

/// Why a publish run stopped.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PublishError {
    /// `cargo metadata` output could not be read.
    #[error("workspace metadata: {0}")]
    Metadata(String),
    /// The publishable crates depend on each other in a cycle.
    #[error("dependency cycle among publishable crates: {0:?}")]
    Cycle(Vec<String>),
    /// The registry could not be queried.
    #[error("registry query for {krate} failed: {reason}")]
    Registry {
        /// Crate being queried.
        krate: String,
        /// What went wrong.
        reason: String,
    },
    /// `cargo publish` failed; re-running resumes at this crate.
    #[error("cargo publish of {krate} {version} failed: {reason}; re-run to resume here")]
    Cargo {
        /// Crate that failed.
        krate: String,
        /// Version that failed.
        version: String,
        /// What went wrong.
        reason: String,
    },
    /// The registry answered 429 to one attempt; [`publish_all`] and [`reserve_names`] wait or give up.
    #[error("{krate} {version}: crates.io rate limit, retry after {retry_at}")]
    RateLimited {
        /// Crate being published.
        krate: String,
        /// Version being published.
        version: String,
        /// How long to wait from now.
        wait: Duration,
        /// Earliest retry time, UTC.
        retry_at: String,
    },
    /// The rate-limit wait budget is spent; re-running at `retry_at` resumes at this crate.
    #[error(
        "crates.io rate limit: next is {krate} {version}, retry after {retry_at}; waiting would exceed --max-wait; re-run then to resume here"
    )]
    RateLimitBudget {
        /// Next crate to publish.
        krate: String,
        /// Its version.
        version: String,
        /// Earliest retry time, UTC.
        retry_at: String,
    },
    /// The index never showed a freshly published version.
    #[error("{krate} {version} did not appear on the index after {attempts} checks")]
    IndexTimeout {
        /// Crate awaited.
        krate: String,
        /// Version awaited.
        version: String,
        /// Number of index checks made.
        attempts: u32,
    },
}

/// One publishable workspace crate and the publishable crates it needs first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crate {
    /// Package name.
    pub name: String,
    /// Package version.
    pub version: String,
    /// Names of publishable workspace crates this one needs first (dev-dependencies without a version excluded).
    pub deps: BTreeSet<String>,
    /// Repository URL from the manifest, for a placeholder's description.
    pub repository: Option<String>,
    /// SPDX license expression from the manifest, for a placeholder.
    pub license: Option<String>,
}

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
    publish: Option<Vec<String>>,
    #[serde(default)]
    repository: Option<String>,
    #[serde(default)]
    license: Option<String>,
    dependencies: Vec<Dependency>,
}

#[derive(Deserialize)]
struct Dependency {
    name: String,
    path: Option<String>,
    /// `null` for a normal dependency, `"dev"` or `"build"` otherwise.
    #[serde(default)]
    kind: Option<String>,
    /// Version requirement; `*` when the manifest gives only a path.
    #[serde(default)]
    req: Option<String>,
}

impl Dependency {
    /// Whether the published crate needs this one on the index first.
    ///
    /// Cargo strips a path-only dev-dependency from the packaged manifest, so it
    /// imposes no order (and may close a cycle, as `gob-macros` tests do).
    fn orders_publish(&self) -> bool {
        let stripped =
            self.kind.as_deref() == Some("dev") && self.req.as_deref().is_none_or(|r| r == "*");
        self.path.is_some() && !stripped
    }
}

impl Package {
    /// `publish = false` shows up in metadata as an empty list; a list must name crates.io.
    fn publishable(&self) -> bool {
        self.publish
            .as_ref()
            .is_none_or(|regs| regs.iter().any(|r| r == "crates-io"))
    }
}

/// Order the publishable crates of `cargo metadata --no-deps` JSON, dependencies first.
///
/// Crates with `publish = false` are left out. Ties break by name so the
/// order is deterministic.
///
/// # Errors
/// [`PublishError::Metadata`] for unreadable JSON and [`PublishError::Cycle`]
/// when the crates depend on each other in a cycle.
pub fn plan(metadata_json: &str) -> Result<Vec<Crate>, PublishError> {
    let meta: Metadata =
        serde_json::from_str(metadata_json).map_err(|e| PublishError::Metadata(e.to_string()))?;
    let names: BTreeSet<&str> = meta
        .packages
        .iter()
        .filter(|p| p.publishable())
        .map(|p| p.name.as_str())
        .collect();
    let mut pending: BTreeMap<String, Crate> = meta
        .packages
        .iter()
        .filter(|p| p.publishable())
        .map(|p| {
            let deps = p
                .dependencies
                .iter()
                .filter(|d| {
                    d.orders_publish() && names.contains(d.name.as_str()) && d.name != p.name
                })
                .map(|d| d.name.clone())
                .collect();
            (
                p.name.clone(),
                Crate {
                    name: p.name.clone(),
                    version: p.version.clone(),
                    deps,
                    repository: p.repository.clone(),
                    license: p.license.clone(),
                },
            )
        })
        .collect();
    let mut ordered: Vec<Crate> = Vec::with_capacity(pending.len());
    let mut placed: BTreeSet<String> = BTreeSet::new();
    while !pending.is_empty() {
        let ready: Vec<String> = pending
            .values()
            .filter(|c| c.deps.is_subset(&placed))
            .map(|c| c.name.clone())
            .collect();
        if ready.is_empty() {
            let stuck: Vec<String> = pending.keys().cloned().collect();
            tracing::error!(?stuck, "publish dependency cycle");
            return Err(PublishError::Cycle(stuck));
        }
        for name in ready {
            if let Some(c) = pending.remove(&name) {
                placed.insert(name);
                ordered.push(c);
            }
        }
    }
    tracing::info!(crates = ordered.len(), "publish order planned");
    Ok(ordered)
}

/// Read access to the registry index.
pub trait Registry {
    /// Whether `name` at exactly `version` is on the index (yanked counts).
    ///
    /// # Errors
    /// [`PublishError::Registry`] when the index cannot be read.
    fn has_version(&self, name: &str, version: &str) -> Result<bool, PublishError>;

    /// Whether any version of `name` is on the index.
    ///
    /// # Errors
    /// [`PublishError::Registry`] when the index cannot be read.
    fn has_crate(&self, name: &str) -> Result<bool, PublishError>;
}

/// The cargo side of a publish.
pub trait CargoRunner {
    /// Run `cargo publish` for one crate.
    ///
    /// # Errors
    /// [`PublishError::RateLimited`] on a 429, [`PublishError::Cargo`] when cargo otherwise fails.
    fn publish(&self, krate: &Crate) -> Result<(), PublishError>;

    /// Publish a code-free 0.0.0 placeholder that reserves the name of `krate`.
    ///
    /// # Errors
    /// As [`CargoRunner::publish`].
    fn reserve(&self, krate: &Crate) -> Result<(), PublishError>;
}

/// Default budget for waiting out rate limits.
pub const DEFAULT_MAX_WAIT: Duration = Duration::from_mins(30);

/// Knobs of one publish run.
#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// Print the order and publish nothing (no registry reads either).
    pub dry_run: bool,
    /// Index checks after each publish before giving up.
    pub index_attempts: u32,
    /// Pause between index checks.
    pub index_interval: Duration,
    /// Total time to spend waiting out 429 answers before stopping resumably.
    pub max_wait: Duration,
}

impl Default for Options {
    /// Real publish; wait up to ten minutes for each crate to reach the index.
    fn default() -> Self {
        Self {
            dry_run: false,
            index_attempts: 60,
            index_interval: Duration::from_secs(10),
            max_wait: DEFAULT_MAX_WAIT,
        }
    }
}

/// What a run did, by crate name, in order.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Crates published by this run.
    pub published: Vec<String>,
    /// Crates skipped because the version was already on the index.
    pub skipped: Vec<String>,
}

/// Publish `order` through `cargo`, skipping versions `registry` already holds.
///
/// After each publish the index is polled (via `sleep` between checks) so the
/// next dependent resolves its dependency. With `opts.dry_run` only the order
/// is printed through `say`.
///
/// # Errors
/// The first [`PublishError`] stops the run; completed crates stay published
/// and a re-run resumes after them.
// frob:ticket 01MA4J3XTHYEZYVWWA45BMM0FA
pub fn publish_all(
    order: &[Crate],
    registry: &dyn Registry,
    cargo: &dyn CargoRunner,
    opts: &Options,
    say: &mut dyn FnMut(&str),
    sleep: &dyn Fn(Duration),
) -> Result<Report, PublishError> {
    let mut report = Report::default();
    let mut waited = Duration::ZERO;
    if opts.dry_run {
        say(&format!(
            "dry run: {} crates in publish order, nothing published",
            order.len()
        ));
        for (i, c) in order.iter().enumerate() {
            say(&format!("{:>3}. {} {}", i + 1, c.name, c.version));
        }
        return Ok(report);
    }
    for c in order {
        if registry.has_version(&c.name, &c.version)? {
            tracing::info!(krate = %c.name, version = %c.version, "already on the index; skipped");
            say(&format!(
                "skip {} {} (already on the index)",
                c.name, c.version
            ));
            report.skipped.push(c.name.clone());
            continue;
        }
        say(&format!("publish {} {}", c.name, c.version));
        while let Some(pause) = rate_limit_pause(c, opts.max_wait, &mut waited, cargo.publish(c))? {
            say(&pause.line);
            sleep(pause.wait);
        }
        let mut listed = false;
        for attempt in 1..=opts.index_attempts {
            if registry.has_version(&c.name, &c.version)? {
                listed = true;
                break;
            }
            tracing::debug!(krate = %c.name, attempt, "not on the index yet");
            sleep(opts.index_interval);
        }
        if !listed {
            return Err(PublishError::IndexTimeout {
                krate: c.name.clone(),
                version: c.version.clone(),
                attempts: opts.index_attempts,
            });
        }
        tracing::info!(krate = %c.name, version = %c.version, "published");
        report.published.push(c.name.clone());
    }
    say(&format!(
        "done: {} published, {} already on the index",
        report.published.len(),
        report.skipped.len()
    ));
    Ok(report)
}

/// One rate-limit wait: what to say and how long to sleep before the next attempt.
struct Pause {
    /// The progress line for the wait.
    line: String,
    /// How long to sleep.
    wait: Duration,
}

/// Judge one `answer` of an attempt: done (`None`), a wait to take (`Some`, `waited` grows), or an error.
///
/// A [`PublishError::RateLimited`] answer is a wait while `waited` stays within `max_wait`; past
/// the budget it becomes [`PublishError::RateLimitBudget`] naming `c`. The caller says the line,
/// sleeps and tries again, so this holds no callback.
// frob:ticket 01MA4J3XTHYEZYVWWA45BMM0FA
fn rate_limit_pause(
    c: &Crate,
    max_wait: Duration,
    waited: &mut Duration,
    answer: Result<(), PublishError>,
) -> Result<Option<Pause>, PublishError> {
    match answer {
        Err(PublishError::RateLimited { wait, retry_at, .. }) => {
            if *waited + wait > max_wait {
                tracing::warn!(krate = %c.name, %retry_at, ?waited, ?max_wait, "rate-limit wait budget spent");
                return Err(PublishError::RateLimitBudget {
                    krate: c.name.clone(),
                    version: c.version.clone(),
                    retry_at,
                });
            }
            tracing::info!(krate = %c.name, ?wait, %retry_at, "rate limited; waiting");
            *waited += wait;
            Ok(Some(Pause {
                line: format!(
                    "rate limited on {}; waiting {}s (until {retry_at})",
                    c.name,
                    wait.as_secs()
                ),
                wait,
            }))
        }
        other => other.map(|()| None),
    }
}

/// Knobs of a [`reserve_names`] run.
#[derive(Debug, Clone, Copy)]
pub struct ReserveOptions {
    /// Publish for real; without it the missing names and the plan are listed.
    pub apply: bool,
    /// New names crates.io accepts in a burst before pacing starts.
    pub burst: u32,
    /// Pause between new names once the burst is used.
    pub interval: Duration,
    /// Total time to spend waiting out 429 answers before stopping resumably.
    pub max_wait: Duration,
}

impl Default for ReserveOptions {
    /// Dry run; a burst of five, then one new name per ten minutes.
    fn default() -> Self {
        Self {
            apply: false,
            burst: 5,
            interval: Duration::from_mins(10),
            max_wait: DEFAULT_MAX_WAIT,
        }
    }
}

/// What a [`reserve_names`] run did, by crate name.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ReserveReport {
    /// Names reserved by this run.
    pub reserved: Vec<String>,
    /// Names already on the index.
    pub present: Vec<String>,
    /// Names a dry run would reserve.
    pub missing: Vec<String>,
}

/// Reserve every name of `order` that is not on the index with a 0.0.0 placeholder.
///
/// Without `opts.apply` only the missing names and the pacing plan go to `say`.
/// Applied, the first `opts.burst` names go out at once and later ones are
/// spaced by `opts.interval`; a 429 is waited out as in [`publish_all`]. Re-running
/// skips names already reserved.
///
/// # Errors
/// The first [`PublishError`] stops the run; reserved names stay reserved.
// frob:ticket 01MA4J3XTHYEZYVWWA45BMM0FA
pub fn reserve_names(
    order: &[Crate],
    registry: &dyn Registry,
    cargo: &dyn CargoRunner,
    opts: &ReserveOptions,
    say: &mut dyn FnMut(&str),
    sleep: &dyn Fn(Duration),
) -> Result<ReserveReport, PublishError> {
    let mut report = ReserveReport::default();
    let mut missing: Vec<&Crate> = Vec::new();
    for c in order {
        if registry.has_crate(&c.name)? {
            report.present.push(c.name.clone());
        } else {
            missing.push(c);
        }
    }
    say(&format!(
        "{} names missing from crates.io, {} present",
        missing.len(),
        report.present.len()
    ));
    if !opts.apply {
        for (i, c) in missing.iter().enumerate() {
            say(&format!("{:>3}. {}", i + 1, c.name));
            report.missing.push(c.name.clone());
        }
        let paced = missing.len().saturating_sub(opts.burst as usize);
        say(&format!(
            "plan: the first {} at once, then one every {}s ({} paced, about {} min in all)",
            opts.burst,
            opts.interval.as_secs(),
            paced,
            opts.interval.as_secs() * paced as u64 / 60
        ));
        say("dry run: nothing published; pass --apply to publish the placeholders");
        return Ok(report);
    }
    let mut waited = Duration::ZERO;
    for (n, c) in missing.iter().enumerate() {
        if n >= opts.burst as usize {
            say(&format!("pacing: waiting {}s", opts.interval.as_secs()));
            sleep(opts.interval);
        }
        say(&format!("reserve {}", c.name));
        while let Some(pause) = rate_limit_pause(c, opts.max_wait, &mut waited, cargo.reserve(c))? {
            say(&pause.line);
            sleep(pause.wait);
        }
        tracing::info!(krate = %c.name, "name reserved");
        report.reserved.push(c.name.clone());
    }
    say(&format!(
        "done: {} reserved, {} already present",
        report.reserved.len(),
        report.present.len()
    ));
    Ok(report)
}

/// How long to wait before retrying, when `text` (cargo or HTTP output) reports a 429.
///
/// Reads a `Retry-After` header (seconds or an HTTP date) first, then the
/// "try again after `<date>`" message crates.io sends; a 429 naming no time waits
/// five minutes. `None` when `text` is not a rate limit.
// frob:ticket 01MB6TBVENMDR5QZHAQ44T0X0C
pub fn rate_limit_wait(text: &str, now: jiff::Timestamp) -> Option<Duration> {
    let lower = text.to_ascii_lowercase();
    let limited = lower.contains("429")
        || lower.contains("too many requests")
        || lower.contains("try again after");
    if !limited {
        return None;
    }
    let hinted = retry_after_header_wait(text, &lower, now)
        .or_else(|| try_again_after_wait(text, &lower, now));
    Some(hinted.unwrap_or(FALLBACK_WAIT) + RETRY_SLACK)
}

// frob:ticket 01MB6TBVENMDR5QZHAQ44T0X0C
/// The wait from `date` (RFC 2822) until `now`, zero when already past.
fn wait_until_date(date: &str, now: jiff::Timestamp) -> Option<Duration> {
    let at = jiff::fmt::rfc2822::parse(date.trim()).ok()?.timestamp();
    let secs = at.as_second() - now.as_second();
    Some(Duration::from_secs(u64::try_from(secs).unwrap_or(0)))
}

// frob:ticket 01MB6TBVENMDR5QZHAQ44T0X0C
/// The wait a `Retry-After:` header names (seconds or an HTTP date); `lower` is `text` lowercased.
fn retry_after_header_wait(text: &str, lower: &str, now: jiff::Timestamp) -> Option<Duration> {
    let i = lower.find("retry-after:")?;
    let value = text[i + "retry-after:".len()..]
        .lines()
        .next()
        .unwrap_or("")
        .trim();
    value
        .parse::<u64>()
        .map(Duration::from_secs)
        .ok()
        .or_else(|| wait_until_date(value, now))
}

// frob:ticket 01MB6TBVENMDR5QZHAQ44T0X0C
/// The wait the "try again after `<date>`" message names; `lower` is `text` lowercased.
fn try_again_after_wait(text: &str, lower: &str, now: jiff::Timestamp) -> Option<Duration> {
    let i = lower.find("try again after ")? + "try again after ".len();
    let rest = text[i..].lines().next().unwrap_or("");
    let date = rest.split(" or ").next().unwrap_or(rest);
    wait_until_date(date.trim_end_matches('.'), now)
}

/// Sparse-index path of a crate: `1/a`, `2/ab`, `3/a/abc`, `ab/cd/abcd...`.
pub fn index_path(name: &str) -> String {
    let n = name.to_ascii_lowercase();
    match n.len() {
        0 | 1 => format!("1/{n}"),
        2 => format!("2/{n}"),
        3 => format!("3/{}/{n}", &n[..1]),
        _ => format!("{}/{}/{n}", &n[..2], &n[2..4]),
    }
}

/// Whether sparse-index `body` (one JSON object per line) lists `version`.
///
/// # Errors
/// [`PublishError::Registry`] when a line is not JSON.
pub fn index_lists(name: &str, body: &str, version: &str) -> Result<bool, PublishError> {
    #[derive(Deserialize)]
    struct Line {
        vers: String,
    }
    for line in body.lines().filter(|l| !l.trim().is_empty()) {
        let parsed: Line = serde_json::from_str(line).map_err(|e| PublishError::Registry {
            krate: name.to_owned(),
            reason: format!("unreadable index line: {e}"),
        })?;
        if parsed.vers == version {
            return Ok(true);
        }
    }
    Ok(false)
}

fn runner() -> Runner {
    Runner::new(Limits { jobs: 1 })
}

/// The crates.io sparse index, read with `curl` (no HTTP client in the tree).
#[derive(Debug, Default)]
pub struct CratesIo;

impl CratesIo {
    /// Fetch the index page of `name`: `Some(body)` on 200, `None` when the crate is absent.
    fn fetch(name: &str) -> Result<Option<String>, PublishError> {
        let fail = |reason: String| PublishError::Registry {
            krate: name.to_owned(),
            reason,
        };
        let spec = Spec {
            program: Program::Tool {
                name: "curl".to_owned(),
            },
            args: [
                "--proto",
                "=https",
                "--tlsv1.2",
                "-sS",
                "--max-time",
                "60",
                "-w",
                "\n%{http_code}",
                &format!("{INDEX_URL}/{}", index_path(name)),
            ]
            .map(str::to_owned)
            .to_vec(),
            cwd: None,
            env: Vec::new(),
            timeout: READ_TIMEOUT,
            capture: true,
        };
        let out = runner().run(&spec).map_err(|e| fail(e.to_string()))?;
        if out.status != Outcome::Exited(0) {
            return Err(fail(format!(
                "curl ended {:?}: {}",
                out.status,
                out.stderr.trim()
            )));
        }
        let (body, code) = out.stdout.rsplit_once('\n').unwrap_or(("", &out.stdout));
        match code.trim() {
            "200" => Ok(Some(body.to_owned())),
            "404" | "410" => Ok(None),
            other => Err(fail(format!("index answered HTTP {other}"))),
        }
    }
}

impl Registry for CratesIo {
    fn has_version(&self, name: &str, version: &str) -> Result<bool, PublishError> {
        match Self::fetch(name)? {
            Some(body) => index_lists(name, &body, version),
            None => Ok(false),
        }
    }

    fn has_crate(&self, name: &str) -> Result<bool, PublishError> {
        Self::fetch(name).map(|body| body.is_some())
    }
}

/// The registry token variable cargo reads.
const TOKEN_ENV: &str = "CARGO_REGISTRY_TOKEN";

/// Inherited names `cargo publish` needs besides the baseline (toolchain, cargo home, TLS, proxies).
const PUBLISH_ENV: &[&str] = &[
    "CARGO_HOME",
    "RUSTUP_HOME",
    "RUSTUP_TOOLCHAIN",
    "CARGO_HTTP_CAINFO",
    "CARGO_NET_RETRY",
    "CARGO_TERM_COLOR",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "HTTPS_PROXY",
    "HTTP_PROXY",
    "NO_PROXY",
];

/// The environment `cargo publish` inherits: a scrubbed allowlist with no secret-shaped name.
///
/// The registry token is not inherited from here; [`publish_spec`] adds it explicitly, so it is
/// in the environment of the publish subprocess only.
// frob:ticket 01M9637FENADCTS15W5A47JRHC
pub fn publish_env() -> gob_exec::EnvPolicy {
    gob_exec::EnvPolicy::scrubbed(PUBLISH_ENV.iter().copied())
}

/// The `cargo publish` request for `args` in `root`, carrying `token` as its only secret.
// frob:ticket 01M9637FENADCTS15W5A47JRHC
pub fn publish_spec(root: &std::path::Path, args: &[&str], token: Option<String>) -> Spec {
    Spec {
        program: Program::Cargo,
        args: args.iter().map(|a| (*a).to_owned()).collect(),
        cwd: Some(root.to_path_buf()),
        env: token
            .map(|t| (TOKEN_ENV.to_owned(), t))
            .into_iter()
            .collect(),
        timeout: PUBLISH_TIMEOUT,
        capture: true,
    }
}

/// Arguments of the real publish of `name`: locked, and unverified (see [`CargoCli`]).
// frob:ticket 01M9637FENADCTS15W5A47JRHC
pub fn publish_args(name: &str) -> [&str; 5] {
    ["publish", "-p", name, "--locked", "--no-verify"]
}

/// Runs `cargo publish -p <crate> --locked --no-verify` in the workspace root.
///
/// `--no-verify`: the `crates-verify` CI job already built every crate from its tarball, so the
/// publish does not compile (and run the build scripts and proc-macros of) the dependencies a
/// second time with the registry token in reach.
#[derive(Debug)]
pub struct CargoCli {
    /// Workspace root to publish from.
    pub root: PathBuf,
    /// The run's clock, read for a rate-limit retry time.
    pub clock: std::sync::Arc<dyn gob_time::Clock>,
}

impl CargoCli {
    /// Run `cargo publish` with `args`, echo its output and classify the result.
    // frob:ticket 01M9637FENADCTS15W5A47JRHC
    fn publish_with(&self, krate: &Crate, args: &[&str]) -> Result<(), PublishError> {
        let spec = publish_spec(&self.root, args, std::env::var(TOKEN_ENV).ok());
        let out =
            runner()
                .run_with_env(&spec, &publish_env())
                .map_err(|e| PublishError::Cargo {
                    krate: krate.name.clone(),
                    version: krate.version.clone(),
                    reason: e.to_string(),
                })?;
        for line in out.stdout.lines().chain(out.stderr.lines()) {
            crate::out::emit(line);
        }
        publish_outcome(
            out.status,
            &out.stderr,
            krate,
            jiff::Timestamp::from_second(self.clock.now().unix()).unwrap_or_default(),
        )
    }
}

/// Classify a finished `cargo publish`: success, a rate limit to wait out, or a failure.
///
/// # Errors
/// [`PublishError::RateLimited`] when `stderr` reports a 429, else [`PublishError::Cargo`].
pub fn publish_outcome(
    status: Outcome,
    stderr: &str,
    krate: &Crate,
    now: jiff::Timestamp,
) -> Result<(), PublishError> {
    match status {
        Outcome::Exited(0) => Ok(()),
        other => match rate_limit_wait(stderr, now) {
            Some(wait) => Err(PublishError::RateLimited {
                krate: krate.name.clone(),
                version: krate.version.clone(),
                wait,
                retry_at: now
                    .checked_add(jiff::SignedDuration::try_from(wait).unwrap_or_default())
                    .map_or_else(|_| "unknown".to_owned(), |t| t.to_string()),
            }),
            None => Err(PublishError::Cargo {
                krate: krate.name.clone(),
                version: krate.version.clone(),
                reason: format!("cargo ended {other:?}"),
            }),
        },
    }
}

/// Manifest of the code-free 0.0.0 placeholder that reserves `krate`'s name.
pub fn placeholder_manifest(krate: &Crate) -> String {
    let repo = krate.repository.as_deref().unwrap_or("https://crates.io");
    let description = format!("Name reservation for {}; see {repo}", krate.name);
    let mut m = format!(
        "[package]\nname = {:?}\nversion = \"0.0.0\"\nedition = \"2021\"\ndescription = {description:?}\n",
        krate.name
    );
    if let Some(license) = &krate.license {
        m.push_str(&format!("license = {license:?}\n"));
    }
    if let Some(repository) = &krate.repository {
        m.push_str(&format!("repository = {repository:?}\n"));
    }
    m.push_str("\n# Keep cargo from adopting the workspace this directory sits in.\n[workspace]\n");
    m
}

impl CargoRunner for CargoCli {
    fn publish(&self, krate: &Crate) -> Result<(), PublishError> {
        self.publish_with(krate, &publish_args(&krate.name))
    }

    fn reserve(&self, krate: &Crate) -> Result<(), PublishError> {
        let dir = self.root.join("target").join("reserve").join(&krate.name);
        let fail = |e: std::io::Error| PublishError::Cargo {
            krate: krate.name.clone(),
            version: "0.0.0".to_owned(),
            reason: format!(
                "placeholder in {}: {e}",
                gob_path::Shown::with_home(&dir, None)
            ),
        };
        std::fs::create_dir_all(dir.join("src")).map_err(fail)?;
        std::fs::write(dir.join("Cargo.toml"), placeholder_manifest(krate)).map_err(fail)?;
        std::fs::write(dir.join("src").join("lib.rs"), "").map_err(fail)?;
        let manifest = dir.join("Cargo.toml");
        let placeholder = Crate {
            version: "0.0.0".to_owned(),
            ..krate.clone()
        };
        self.publish_with(
            &placeholder,
            &[
                "publish",
                "--manifest-path",
                &gob_path::Shown::with_home(&manifest, None).to_string(),
                "--allow-dirty",
            ],
        )
    }
}

/// `cargo metadata --no-deps` JSON of the workspace at `root`.
///
/// # Errors
/// [`PublishError::Metadata`] when cargo cannot be run or fails.
pub fn read_metadata(root: &std::path::Path) -> Result<String, PublishError> {
    let spec = Spec {
        program: Program::Cargo,
        args: ["metadata", "--no-deps", "--format-version", "1"]
            .map(str::to_owned)
            .to_vec(),
        cwd: Some(root.to_path_buf()),
        env: Vec::new(),
        timeout: READ_TIMEOUT,
        capture: true,
    };
    let out = runner()
        .run(&spec)
        .map_err(|e| PublishError::Metadata(e.to_string()))?;
    if out.status == Outcome::Exited(0) {
        Ok(out.stdout)
    } else {
        Err(PublishError::Metadata(format!(
            "cargo metadata ended {:?}: {}",
            out.status,
            out.stderr.trim()
        )))
    }
}

#[cfg(test)]
mod tests;
