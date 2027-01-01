//! Spawning a sibling and validating what it printed (`docs/design/shared/sibling-contract.md section 2, 4 and 6`).

use std::path::PathBuf;
use std::time::{Duration, Instant};

use gob_exec::{ExecError, Limits, Outcome, Program, Runner, Spec};

use super::doc::{Doc, Envelope};

/// The contract majors this frob parses (`gob.sibling/<major>`); code, not configuration.
pub const ACCEPTED_SIBLING_MAJORS: &[u32] = &[1];

/// The contract name every sibling document carries.
const CONTRACT: &str = "gob.sibling";

/// The first lockstep release of a sibling that speaks `gob.sibling/1` (changelog 0.532.0); older ones are v1 tools.
pub const SIBLING_CONTRACT_SINCE: [u64; 3] = [0, 532, 0];

/// How long the `--version` probe may take before it is skipped (the document check still decides).
const PROBE_TIMEOUT: Duration = Duration::from_secs(10);

/// How a sibling run failed; one `SIB001` reason code each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Reason {
    /// Not installed, or not executable.
    Absent,
    /// Unaccepted major, wrong contract or product.
    Incompatible,
    /// Exit 2, 3 or 4, a failure envelope or a spawn error.
    Failed,
    /// `[check] sibling_timeout_secs` elapsed.
    Timeout,
    /// Stdout is not exactly one valid document.
    Malformed,
}

impl Reason {
    /// The kebab-case reason code of the contract table.
    pub(super) fn code(self) -> &'static str {
        match self {
            Self::Absent => "absent",
            Self::Incompatible => "incompatible",
            Self::Failed => "failed",
            Self::Timeout => "timeout",
            Self::Malformed => "malformed",
        }
    }
}

/// A failed sibling: the reason, the detail for the message and the product's own remedy, if any.
#[derive(Debug, Clone)]
pub(super) struct Failure {
    /// Which of the five cases.
    pub reason: Reason,
    /// What went wrong, for the finding message.
    pub detail: String,
    /// The remedy a failure envelope carried.
    pub own_remedy: Option<String>,
}

impl Failure {
    /// A failure of `reason` with `detail`.
    pub(super) fn new(reason: Reason, detail: impl Into<String>) -> Self {
        Self {
            reason,
            detail: detail.into(),
            own_remedy: None,
        }
    }

    /// The exact command that fixes it (section 6 table).
    pub(super) fn remedy(&self, product: &str) -> String {
        match self.reason {
            Reason::Absent => "uv tool install frob".to_owned(),
            Reason::Incompatible => self
                .own_remedy
                .clone()
                .unwrap_or_else(|| "uv tool install --upgrade frob".to_owned()),
            Reason::Failed => self
                .own_remedy
                .clone()
                .unwrap_or_else(|| format!("{product} check --json")),
            Reason::Timeout => {
                format!("raise [check] sibling_timeout_secs or run `{product} check --json` alone")
            }
            Reason::Malformed => format!("{product} check --json | head"),
        }
    }
}

/// What to run: one sibling check.
#[derive(Debug, Clone)]
pub(super) struct Run {
    /// The repository root, the sibling's cwd.
    pub root: PathBuf,
    /// The sibling product name.
    pub product: &'static str,
    /// How to find its binary.
    pub program: Program,
    /// `[check] base` (or `--base`), passed as `--base`.
    pub base: String,
    /// The ticket scope's paths, passed as `--ticket-scope`; `None` for an unscoped run.
    pub scope: Option<Vec<String>>,
    /// `[check] sibling_timeout_secs`.
    pub timeout: Duration,
    /// The longer bound of the one retry after a timeout (`[check] sibling_retry_factor`, `sibling_retry_cap_secs`); `None` for no retry.
    pub retry_timeout: Option<Duration>,
    /// Frob's own compute digest; a sibling document carrying another one is incompatible.
    pub compute_digest: Option<String>,
    /// `[check] output_cap_bytes`: the runner kills a sibling that prints more.
    pub output_cap: usize,
    /// Digest of everything the document depends on (frob's walk digests, base, day, knobs); `None` disables the result cache.
    pub tree_key: Option<String>,
}

/// A finished run: wall time and the validated document or the failure.
pub(super) struct Spawned {
    /// Wall time of the spawn, reported apart from frob's own budget.
    pub elapsed: Duration,
    /// The document, or why there is none.
    pub result: Result<Doc, Failure>,
}

// frob:ticket 01MB79KA3WANBYJYTD2G6TADQ0
/// Store the sibling's raw document under its key when the run is cacheable.
fn cache_document(cache: Option<&(gob_cache::Cache, gob_cache::ArtifactKey)>, raw: &[u8]) {
    if let Some((cache, key)) = cache {
        cache.put_artifact(key, raw);
    }
}

/// The cache key of `run`'s document: the host's tree digest, the argv, the compute digest and the sibling binary's content.
///
/// `None` when any part is unknown (no tree key, an unlocated binary), so an unprovable run is never reused
/// (frob:ticket 01M4MGNWX3MF5KM98EPQZJGVGZ).
fn cache_key(run: &Run) -> Option<gob_cache::ArtifactKey> {
    let tree = run.tree_key.as_deref()?;
    let binary = binary_digest(run)?;
    Some(gob_cache::ArtifactKey {
        content_digest: request_digest(run, tree),
        producer_identity: format!("sibling-document/1:{binary}"),
    })
}

/// The most of a sibling hook binary that is hashed; a bigger file is not trusted as a cache key.
const MAX_HOOK_BINARY_BYTES: u64 = 512 * 1024 * 1024;

/// The content digest of the sibling hook binary, `None` for a non-hook program, an unreadable
/// file or one over [`MAX_HOOK_BINARY_BYTES`] (the run then simply is not cached).
fn binary_digest(run: &Run) -> Option<String> {
    let Program::Hook { path } = &run.program else {
        return None;
    };
    file_digest_within(path, MAX_HOOK_BINARY_BYTES)
}

/// The blake3 digest of the file at `path`, `None` when it is absent, unreadable or longer than `cap`.
fn file_digest_within(path: &std::path::Path, cap: u64) -> Option<String> {
    let bytes = gob_fs::read_regular_capped_bytes(path, cap)
        .ok()
        .flatten()?;
    Some(blake3::hash(&bytes).to_hex().to_string())
}

/// The digest of what the run asks: tree, product, argv and compute digest.
fn request_digest(run: &Run, tree: &str) -> String {
    let mut h = blake3::Hasher::new();
    h.update(tree.as_bytes());
    h.update(run.product.as_bytes());
    for a in args(run) {
        h.update(a.as_bytes());
        h.update(&[0]);
    }
    h.update(run.compute_digest.as_deref().unwrap_or("-").as_bytes());
    h.finalize().to_hex().to_string()
}

/// The argv of section 2.
fn args(run: &Run) -> Vec<String> {
    let mut a = vec![
        "check".to_owned(),
        "--json".to_owned(),
        "--base".to_owned(),
        run.base.clone(),
    ];
    for path in run.scope.iter().flatten() {
        a.push("--ticket-scope".to_owned());
        a.push(path.clone());
    }
    a
}

/// Spawn the sibling and validate its document; never panics, never returns an `Err` outside [`Spawned`].
///
/// A run killed at its bound is retried once with `retry_timeout`; both attempts are named in the failure,
/// and a second timeout (or any other failure) still fails closed.
// frob:ticket 01MA4SS8BBT2ZRPPB94RQ8ZQV6
pub(super) fn run(run: &Run) -> Spawned {
    let started = Instant::now();
    let mut result = exec(run);
    if let (Err(first), Some(longer)) = (&result, run.retry_timeout)
        && first.reason == Reason::Timeout
        && longer > run.timeout
    {
        let first_detail = first.detail.clone();
        tracing::warn!(
            product = run.product,
            first_secs = run.timeout.as_secs(),
            retry_secs = longer.as_secs(),
            "sibling timed out; retrying once with a longer bound"
        );
        let again = Run {
            timeout: longer,
            retry_timeout: None,
            ..run.clone()
        };
        result = exec(&again).map_err(|mut second| {
            second.detail = format!(
                "attempt 1: {first_detail}; attempt 2 (retried once with a {}s bound): {}",
                longer.as_secs(),
                second.detail
            );
            second
        });
    }
    Spawned {
        elapsed: started.elapsed(),
        result,
    }
}

// frob:ticket 01M9PBFHB6C980H137F22KCZ5T
fn exec(run: &Run) -> Result<Doc, Failure> {
    let runner = Runner::new(Limits { jobs: 1 })
        .allow_tools([run.product.to_owned()])
        .output_cap(run.output_cap);
    probe(&runner, run)?;
    let cache = cache_key(run).map(|key| (gob_cache::Cache::open_shared(&run.root, ".frob"), key));
    if let Some((cache, key)) = &cache
        && let Some(bytes) = cache.get_artifact(key)
        && let Ok(stdout) = String::from_utf8(bytes)
        && let Ok(doc) = parse(run.product, run.compute_digest.as_deref(), &stdout)
    {
        tracing::info!(
            product = run.product,
            "sibling document reused from the content-addressed cache"
        );
        return Ok(doc);
    }
    let spec = Spec {
        program: run.program.clone(),
        args: args(run),
        cwd: Some(run.root.clone()),
        env: Vec::new(),
        timeout: run.timeout,
        capture: true,
    };
    let output = runner.run(&spec).map_err(|err| match err {
        ExecError::NotFound { .. } | ExecError::NotAllowed { .. } => Failure::new(
            Reason::Absent,
            format!("`{}` was not found next to frob or on PATH", run.product),
        ),
        ExecError::Spawn(e) if e.kind() == std::io::ErrorKind::PermissionDenied => Failure::new(
            Reason::Absent,
            format!("`{}` is not executable: {e}", run.product),
        ),
        ExecError::OutputCap { limit } => Failure::new(
            Reason::Malformed,
            format!("output exceeds the {limit} byte cap; the child was killed"),
        ),
        other => Failure::new(Reason::Failed, other.to_string()),
    })?;
    match output.status {
        Outcome::TimedOut => Err(Failure::new(
            Reason::Timeout,
            format!(
                "it started and was killed after {}s without printing a document",
                run.timeout.as_secs()
            ),
        )),
        Outcome::Signaled => Err(Failure::new(
            Reason::Failed,
            "the sibling was terminated by a signal",
        )),
        Outcome::Exited(0 | 1) if output.stdout_truncated => Err(Failure::new(
            Reason::Malformed,
            "stdout was cut short: the reader gave up before the end of the stream, so the document is incomplete",
        )),
        Outcome::Exited(code @ (0 | 1)) => {
            tracing::debug!(
                product = run.product,
                code,
                bytes = output.stdout_raw.len(),
                "sibling exited; reading document"
            );
            let doc = parse(
                run.product,
                run.compute_digest.as_deref(),
                &output.stdout_raw,
            )?;
            cache_document(cache.as_ref(), output.stdout_raw.as_bytes());
            Ok(doc)
        }
        Outcome::Exited(code) => {
            let mut failure = Failure::new(
                Reason::Failed,
                format!("exited {code}: {}", tail(&output.stderr, &output.stdout)),
            );
            if let Ok(env) = serde_json::from_str::<Envelope>(output.stdout_raw.trim())
                && let Some(err) = env.error
            {
                failure.own_remedy = err.remedy;
                if !err.message.is_empty() {
                    failure.detail = format!("exited {code}: {}", err.message);
                }
            }
            Err(failure)
        }
    }
}

/// Ask the sibling for `--version` before any v2 flag (`--base`) reaches it (`docs/design/shared/sibling-contract.md section 4`).
///
/// A parsed version older than [`SIBLING_CONTRACT_SINCE`] is a v1 tool and is `Incompatible`; a probe that
/// cannot run or prints something unrecognised is logged and skipped, since the document check still guards.
fn probe(runner: &Runner, run: &Run) -> Result<(), Failure> {
    let spec = Spec {
        program: run.program.clone(),
        args: vec!["--version".to_owned()],
        cwd: Some(run.root.clone()),
        env: Vec::new(),
        timeout: PROBE_TIMEOUT.min(run.timeout),
        capture: true,
    };
    let out = match runner.run(&spec) {
        Ok(out) if out.status == Outcome::Exited(0) => out,
        other => {
            tracing::debug!(product = run.product, result = ?other.map(|o| o.status), "version probe did not answer; continuing");
            return Ok(());
        }
    };
    let line = out.stdout.lines().next().unwrap_or_default().trim();
    let Some(version) = sibling_version_line(run.product, line) else {
        tracing::debug!(
            product = run.product,
            line,
            "version probe unrecognised; continuing"
        );
        return Ok(());
    };
    if version >= SIBLING_CONTRACT_SINCE {
        tracing::debug!(product = run.product, line, "version probe accepted");
        return Ok(());
    }
    Err(incompatible(run, line))
}

/// The `Incompatible` failure for a sibling whose `--version` line predates the contract.
fn incompatible(run: &Run, line: &str) -> Failure {
    let found = match &run.program {
        Program::Hook { path } => path.display().to_string(),
        other => other.label(),
    };
    let needed = SIBLING_CONTRACT_SINCE.map(|n| n.to_string()).join(".");
    let mut failure = Failure::new(
        Reason::Incompatible,
        format!(
            "found `{found}` ({line}), which predates the {CONTRACT} contract; this frob needs {CONTRACT}/{} ({} >= {needed})",
            ACCEPTED_SIBLING_MAJORS
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(" or "),
            run.product
        ),
    );
    failure.own_remedy = Some(format!("uv tool install --upgrade {}", run.product));
    failure
}

/// `<product> <major>.<minor>.<patch>[-pre]` as numbers, or `None` for any other line.
// frob:ticket 01M9XHXFYTRX0F035RFQ1PMBRT
fn sibling_version_line(product: &str, line: &str) -> Option<[u64; 3]> {
    let rest = line.strip_prefix(product)?.trim();
    let literal = rest.split_whitespace().next()?;
    let version = gob_version::parse_semver(literal).ok()?;
    Some(version.core())
}

/// The last few hundred characters of stderr (else stdout), for a failure message.
fn tail(stderr: &str, stdout: &str) -> String {
    let t = if stderr.trim().is_empty() {
        stdout
    } else {
        stderr
    }
    .trim();
    let skip = t.chars().count().saturating_sub(300);
    t.chars().skip(skip).collect()
}

/// Validate `stdout`: one envelope, an `ok` run, the accepted contract and major, the asked product.
fn parse(product: &str, expected_digest: Option<&str>, stdout: &str) -> Result<Doc, Failure> {
    let malformed = |why: String| Failure::new(Reason::Malformed, why);
    let env: Envelope = serde_json::from_str(stdout.trim())
        .map_err(|e| malformed(format!("stdout is not exactly one JSON envelope: {e}")))?;
    if !env.ok {
        let mut failure = Failure::new(
            Reason::Failed,
            format!(
                "the sibling reported a failure: {}",
                env.error
                    .as_ref()
                    .map_or("no error body", |e| e.message.as_str())
            ),
        );
        failure.own_remedy = env.error.and_then(|e| e.remedy);
        return Err(failure);
    }
    let data = env
        .data
        .ok_or_else(|| malformed("the envelope has no `data` document".to_owned()))?;
    let declared = data
        .get("schema_version")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| malformed("the document has no string `schema_version`".to_owned()))?
        .to_owned();
    check_version(&declared)?;
    let doc: Doc = serde_json::from_value(data)
        .map_err(|e| malformed(format!("the document fails the schema: {e}")))?;
    if doc.product != product {
        return Err(Failure::new(
            Reason::Incompatible,
            format!(
                "asked for `{product}` but the document is from `{}`",
                doc.product
            ),
        ));
    }
    if let Some(expected) = expected_digest
        && doc.compute_digest != expected
    {
        return Err(Failure::new(
            Reason::Incompatible,
            format!(
                "the sibling analysed under compute digest {} but frob's is {expected}; keep the [compute] knobs in one file",
                doc.compute_digest
            ),
        ));
    }
    Ok(doc)
}

/// `gob.sibling/<major>` against [`ACCEPTED_SIBLING_MAJORS`].
fn check_version(declared: &str) -> Result<(), Failure> {
    let incompatible = |why: String| Failure::new(Reason::Incompatible, why);
    let (name, major) = declared
        .split_once('/')
        .ok_or_else(|| incompatible(format!("`{declared}` is not `<contract>/<major>`")))?;
    if name != CONTRACT {
        return Err(incompatible(format!(
            "contract `{name}` is not `{CONTRACT}`"
        )));
    }
    let major: u32 = major
        .parse()
        .map_err(|_| incompatible(format!("major `{major}` is not an integer")))?;
    if ACCEPTED_SIBLING_MAJORS.contains(&major) {
        Ok(())
    } else {
        Err(incompatible(format!(
            "schema major {major} is not accepted (this frob accepts {ACCEPTED_SIBLING_MAJORS:?})"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob-check/src/sibling/spawn.rs::file_digest_within
    #[test]
    fn a_file_within_the_cap_is_hashed() {
        let dir = tempfile::tempdir().expect("tempdir");
        let f = dir.path().join("hook");
        std::fs::write(&f, b"abcd").expect("write");
        assert_eq!(
            file_digest_within(&f, 4),
            Some(blake3::hash(b"abcd").to_hex().to_string())
        );
    }

    // frob:tests crates/frob-check/src/sibling/spawn.rs::file_digest_within
    #[test]
    fn a_file_over_the_cap_or_absent_has_no_digest() {
        let dir = tempfile::tempdir().expect("tempdir");
        let f = dir.path().join("hook");
        std::fs::write(&f, b"abcde").expect("write");
        assert_eq!(file_digest_within(&f, 4), None);
        assert_eq!(file_digest_within(&dir.path().join("none"), 4), None);
    }

    // frob:ticket 01M4GTQHDX66EA94YZGJMHTP2N
    #[test]
    fn version_lines_parse_only_for_the_asked_product() {
        assert_eq!(
            sibling_version_line("crunk", "crunk 0.1.1"),
            Some([0, 1, 1])
        );
        assert_eq!(
            sibling_version_line("crunk", "crunk 0.533.0-rc.1"),
            Some([0, 533, 0])
        );
        assert_eq!(sibling_version_line("crunk", "grimble 0.532.0"), None);
        assert_eq!(sibling_version_line("crunk", "crunk 0.1"), None);
        assert_eq!(sibling_version_line("crunk", "crunk 0.1.1.1"), None);
        assert_eq!(sibling_version_line("crunk", "{\"ok\":true}"), None);
        // Real `--version` output is cargo-built `<name> <semver>[-dev+sha]`, never a
        // leading-zero number or a dangling `-`; those are now refused as unrecognised
        // (the probe then continues, as for any other unrecognised line).
        assert_eq!(
            sibling_version_line("crunk", "crunk 0.533.4-dev+abc123456"),
            Some([0, 533, 4])
        );
        assert_eq!(sibling_version_line("crunk", "crunk 0.01.1"), None);
        assert_eq!(sibling_version_line("crunk", "crunk 0.1.1-"), None);
    }
}
