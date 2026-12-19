//! The sibling stage: run `grimble check --json` beside frob's own rules and merge it.
//!
//! The contract is `docs/design/shared/sibling-contract.md` (decision D67). frob talks to
//! a sibling only through the process and the JSON document: no crate of the
//! sibling is a dependency. A configured sibling (its `<product>.toml` exists at
//! the repository root) is spawned concurrently at the start of the pipeline and
//! joined after the per-file and repo rules; any way of not getting a usable
//! document is one required Unresolved `SIB001` per product.
//!
//! - [`spawn`]: invocation, the failure taxonomy and document validation;
//! - [`merge`]: the document into namespaced findings, suppressed pairs, fidelity
//!   rows and the ticket-bound exception exits.

mod doc;
mod merge;
mod spawn;

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use frob_obligations::sibling_exception_findings;
use gob_check::{CheckTable, External, SiblingRow, Timing};
use gob_exec::{Program, find_sibling};
use gob_rules::{Finding, RequiredReason, Rule, Severity};
use gob_text::FileInterner;

use crate::options::CheckOptions;
pub use spawn::ACCEPTED_SIBLING_MAJORS;
use spawn::{Failure, Reason, Run, Spawned};

/// A sibling product's `check --json` could not be used: unavailable, incompatible, failed, late or malformed.
///
/// One finding per configured product, never one per symptom. The message names the
/// reason code (`absent`, `incompatible`, `failed`, `timeout`, `malformed`) and an
/// exact remedy command. It is a required Unresolved of kind `sibling_missing` while
/// `[check] require_siblings` is true (the default), so the default gate fails; with
/// the knob off it still prints and fails only under `fail_on_unresolved = "all"`. A sibling whose
/// output could not be parsed (`malformed`, including a truncated read) or that timed out is
/// reported as an Error while the knob is on, so it fails the default `fail_on` gate whatever
/// `fail_on_unresolved` says (fail closed).
#[derive(Debug, Clone, Copy, Default, gob_rules::Rule)]
#[rule(
    id = "SIB001",
    slug = "sibling-unavailable",
    family = "SIB",
    severity = Unresolved,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    polarity = Pminus,
    version = 1
)]
pub struct Sib001;

/// The configured siblings: product name and the config file that makes it configured.
///
/// `crunk` is registered ahead of its release: it is spawned only when `crunk.toml`
/// exists, so a repository without one sees no change.
const SIBLINGS: &[(&str, &str)] = &[("grimble", "frob.toml"), ("crunk", "crunk.toml")];

/// A started sibling run: the product and the thread driving its process.
struct Pending {
    product: &'static str,
    require: bool,
    /// Where discovery found the binary; `None` for a configured override.
    row: Option<SiblingRow>,
    handle: JoinHandle<Spawned>,
}

/// The sibling runs of one pipeline pass, started early and joined late.
#[derive(Default)]
pub(crate) struct Siblings {
    pending: Mutex<Vec<Pending>>,
    /// One note per configured sibling this pass did not run, for the report's warnings.
    skipped: Mutex<Vec<String>>,
}

/// The paths a sibling reads beyond its own source files: its config, its pack lock and, for grimble, model files.
fn is_sibling_input(product: &str, config: &str, models: &[String], path: &str) -> bool {
    let path = path.strip_prefix("./").unwrap_or(path);
    path == config
        || path == format!("{product}.packs.lock")
        || (product == "grimble"
            && (Path::new(path)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("grmb"))
                || models.iter().any(|m| m == path)))
}

/// Why `product` can be skipped for a ticket touching `scope`, or `None` when it must run.
///
/// A sibling reads its config, its model files and the code its bindings select. Which code
/// that is needs the sibling's own evaluation, so any file of a known code language counts
/// (Markdown does not): a docs-only scope skips, a code scope runs.
fn skip_reason(
    product: &str,
    config: &str,
    models: &[String],
    scope: Option<&BTreeSet<String>>,
) -> Option<String> {
    let files = scope?;
    let touched = files.iter().any(|f| {
        is_sibling_input(product, config, models, f)
            || gob_languages::Language::detect(f).is_some_and(|l| {
                !matches!(
                    l,
                    gob_languages::Language::Markdown
                        | gob_languages::Language::Toml
                        | gob_languages::Language::Yaml
                )
            })
    });
    (!touched).then(|| {
        format!(
            "{product} not evaluated: the ticket scope ({} files) touches none of its inputs ({config}, its models and pack lock, code files)",
            files.len()
        )
    })
}

/// Whether the sibling `product` is configured at `root`: its own file exists, or (grimble) a root model declared in the host `frob.toml` `[grimble] models` exists.
///
/// `frob init` writes a default `[grimble]` table, so the table alone does not opt a repository in.
// frob:ticket 01MA236CGVD6CCJDCZCAZ6FCW6
fn configured(root: &Path, product: &str, config: &str) -> bool {
    if product != "grimble" {
        return root.join(config).is_file();
    }
    root.join("grimble.toml").is_file()
        || grimble_models(root).iter().any(|m| root.join(m).is_file())
}

/// Whether the sibling `product` (`grimble` or `crunk`) is configured at `root`, by the rule the
/// sibling stage uses to decide whether to spawn it; `false` for any other product.
// frob:ticket 01MA5Z14BW21CHE88V079BX05T
pub fn sibling_configured(root: &Path, product: &str) -> bool {
    SIBLINGS
        .iter()
        .find(|(name, _)| *name == product)
        .is_some_and(|(name, config)| configured(root, name, config))
}

/// `digests` with the `frob.toml` entry replaced by a digest of only the tables `product` reads,
/// so editing an unrelated table (`[pm]`, another product's override) keeps a sibling's cache key.
///
/// Unreadable or unparsable `frob.toml` keeps the whole-file digest (a wider key, never a stale hit).
// frob:ticket 01MA236CGVD6CCJDCZCAZ6FCW6
fn digests_for_sibling(
    root: &Path,
    product: &str,
    digests: &std::collections::HashMap<String, String>,
) -> std::collections::HashMap<String, String> {
    let mut out = digests.clone();
    let Ok(Some(text)) = gob_fs::read_repo_file_capped(root, "frob.toml", gob_fs::MAX_CONFIG_BYTES)
    else {
        return out;
    };
    let Ok(table) = text.parse::<toml::Table>() else {
        return out;
    };
    out.remove("frob.toml");
    let read = gob_config::tables::read_digest(&toml::Value::Table(table), product);
    out.insert(format!("frob.toml#tables:{product}"), read);
    out
}

/// The root model files declared in `[grimble] models` of the host config; empty when unreadable.
fn grimble_models(root: &Path) -> Vec<String> {
    let file = gob_config::config_file_name(root, "grimble");
    let text = gob_fs::read_repo_file_capped(root, &file, gob_fs::MAX_CONFIG_BYTES)
        .ok()
        .flatten()
        .unwrap_or_default();
    let doc: toml::Table = text.parse().unwrap_or_default();
    doc.get("grimble")
        .and_then(|g| g.get("models"))
        .and_then(toml::Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str())
                .map(|m| m.strip_prefix("./").unwrap_or(m).to_owned())
                .collect()
        })
        .unwrap_or_default()
}

// frob:ticket 01M4FH7QN0DHJD45C4HC8N7M9Q
/// True when `--only` leaves the sibling stage on: no filter, one naming `SIB`, or one naming
/// something frob's own rules do not, which a sibling may own (the run refuses it if none does).
fn wanted(only: &[String]) -> bool {
    let own = |name: &str| {
        gob_rules::Registry::global()
            .iter()
            .any(|m| m.product == "frob" && (m.family == name || m.id == name))
    };
    only.is_empty()
        || only.iter().any(|o| {
            let o = o.trim().to_ascii_uppercase();
            o == "SIB" || o == "SIB001" || !own(&o)
        })
}

/// A digest of the walk (every path with its content digest), the base ref and the UTC day.
///
/// The day is in the key because exceptions expire by date. A changed, added or removed walked
/// file changes the key, so a stored document is only ever reused for an identical tree
/// (frob:ticket 01M4MGNWX3MF5KM98EPQZJGVGZ).
fn tree_key(digests: &std::collections::HashMap<String, String>, base: &str, day: &str) -> String {
    let mut rows: Vec<(&String, &String)> = digests.iter().collect();
    rows.sort();
    let mut h = blake3::Hasher::new();
    for (path, digest) in rows {
        h.update(path.as_bytes());
        h.update(&[0]);
        h.update(digest.as_bytes());
        h.update(&[0]);
    }
    h.update(base.as_bytes());
    h.update(day.as_bytes());
    h.finalize().to_hex().to_string()
}

impl Siblings {
    /// Spawn every configured sibling; `scope` is the ticket scope's paths, passed through.
    pub(crate) fn start(
        &self,
        root: &Path,
        table: &CheckTable,
        base: &str,
        scope: Option<&BTreeSet<String>>,
        digests: &std::collections::HashMap<String, String>,
        opts: &CheckOptions,
    ) {
        let clock = opts
            .clock
            .clone()
            .unwrap_or_else(|| std::sync::Arc::new(gob_time::SystemClock::pin()));
        let day = clock.today().to_string();
        let mut pending = self
            .pending
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        pending.clear();
        let mut skipped = self
            .skipped
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        skipped.clear();
        if !wanted(&opts.only) {
            tracing::info!("sibling stage skipped by --only");
            return;
        }
        for (product, config) in SIBLINGS {
            if !configured(root, product, config) {
                tracing::debug!(product, "sibling not configured");
                continue;
            }
            let models = if *product == "grimble" {
                grimble_models(root)
            } else {
                Vec::new()
            };
            if let Some(note) = skip_reason(product, config, &models, scope) {
                tracing::info!(product, "{note}");
                skipped.push(note);
                continue;
            }
            let (program, row) = match opts.sibling_programs.iter().find(|(p, _)| p == product) {
                Some((_, path)) => (Program::Hook { path: path.clone() }, None),
                None => match find_sibling(product) {
                    Ok(found) => {
                        tracing::info!(product, origin = found.origin.label(), "sibling located");
                        let row = sibling_row(product, found.origin.label(), Some(&found.path));
                        (Program::Hook { path: found.path }, Some(row))
                    }
                    // Not found: the sibling program fails the same way and yields the SIB001.
                    Err(_) => (
                        Program::Sibling {
                            name: (*product).to_owned(),
                        },
                        Some(sibling_row(product, "absent", None)),
                    ),
                },
            };
            let compute_digest = match gob_config::ComputeTable::load_for_product(root, product) {
                Ok((table, _)) => Some(gob_config::compute_digest(&table)),
                Err(e) => {
                    tracing::error!(product, error = %e, "compute knobs unreadable; digest not compared");
                    None
                }
            };
            let timeout_secs = opts
                .sibling_timeout_secs
                .or_else(|| {
                    std::env::var(TIMEOUT_ENV)
                        .ok()
                        .and_then(|v| v.trim().parse().ok())
                })
                .unwrap_or(table.sibling_timeout_secs);
            let run = Run {
                program,
                root: root.to_path_buf(),
                product,
                base: base.to_owned(),
                scope: scope.map(|s| s.iter().cloned().collect()),
                timeout: Duration::from_secs(timeout_secs),
                retry_timeout: retry_bound(
                    timeout_secs,
                    table.sibling_retry_factor,
                    table.sibling_retry_cap_secs,
                ),
                compute_digest,
                output_cap: usize::try_from(table.output_cap_bytes).unwrap_or(usize::MAX),
                tree_key: Some(tree_key(
                    &digests_for_sibling(root, product, digests),
                    base,
                    &day,
                )),
            };
            tracing::info!(
                product,
                timeout_secs,
                scoped = scope.is_some(),
                "starting sibling"
            );
            let handle = std::thread::spawn(move || spawn::run(&run));
            pending.push(Pending {
                product,
                require: table.require_siblings,
                row,
                handle,
            });
        }
    }

    /// Join the started siblings and merge each into `files`, `timing` and the returned [`External`].
    pub(crate) fn join(
        &self,
        root: &Path,
        ledger: Option<&frob_ledger::Ledger>,
        files: &mut FileInterner,
        timing: &mut Timing,
    ) -> External {
        let pending = std::mem::take(
            &mut *self
                .pending
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        let mut out = External::default();
        out.warnings.append(
            &mut self
                .skipped
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        for Pending {
            product,
            require,
            row,
            handle,
        } in pending
        {
            let started = Instant::now();
            let spawned = handle.join().unwrap_or_else(|_| Spawned {
                elapsed: started.elapsed(),
                result: Err(Failure::new(
                    Reason::Failed,
                    "the sibling driver thread panicked",
                )),
            });
            timing.push(format!("sibling:{product}"), spawned.elapsed, false);
            // frob:ticket 01M6BDWBY1XVHFBVCMK8P8875B
            if let Ok(doc) = &spawned.result {
                note_mismatch(
                    &mut out.warnings,
                    product,
                    row.as_ref().and_then(|r| r.path.as_deref()),
                    doc.product_version.as_deref(),
                    doc.build_id.as_deref(),
                );
            }
            if let Some(mut row) = row {
                // frob:ticket 01M421F7Q66MW38R7J1JS1VMBC
                if let Ok(doc) = &spawned.result {
                    row.version.clone_from(&doc.product_version);
                }
                out.siblings.push(row);
            }
            match spawned.result {
                Ok(doc) => match merge::merge(product, &doc, files, &mut out) {
                    Ok(exceptions) => {
                        // frob:ticket 01M4FH7QN0DHJD45C4HC8N7M9Q
                        out.rule_ids
                            .extend(doc.rules.iter().map(|r| r.rule.clone()));
                        out.findings.extend(sibling_exception_findings(
                            root,
                            ledger,
                            &exceptions,
                            files,
                        ));
                        tracing::info!(
                            product,
                            findings = out.findings.len(),
                            suppressed = out.suppressed.len(),
                            ms = u64::try_from(spawned.elapsed.as_millis()).unwrap_or(u64::MAX),
                            "sibling merged"
                        );
                    }
                    Err(failure) => out.findings.push(unavailable(product, &failure, require)),
                },
                Err(failure) => out.findings.push(unavailable(product, &failure, require)),
            }
        }
        out
    }
}

/// Push the one human warning for a sibling whose version or build differs from frob's, if either does.
///
/// The warning is the only report: the same fact is logged at debug, never as a raw WARN line beside it.
// frob:ticket 01M6BDWBY1XVHFBVCMK8P8875B
// frob:ticket 01M9R5HBSKNX4YMF36V6G7WBED
fn note_mismatch(
    warnings: &mut Vec<String>,
    product: &str,
    path: Option<&str>,
    theirs: Option<&str>,
    theirs_build: Option<&str>,
) {
    let found = theirs
        .and_then(|theirs| {
            version_mismatch_warning(product, path, theirs, env!("CARGO_PKG_VERSION"))
        })
        .or_else(|| {
            build_mismatch_warning(product, path, theirs_build, gob_check::build_id::build_id())
        });
    if let Some(w) = found {
        tracing::debug!(
            product,
            theirs,
            theirs_build,
            "sibling version or build differs from frob"
        );
        warnings.push(w);
    }
}

/// The warning for a sibling whose version differs from frob's (a stale copy on PATH gives misleading results), or `None` when they match.
// frob:ticket 01M6BDWBY1XVHFBVCMK8P8875B
fn version_mismatch_warning(
    product: &str,
    path: Option<&str>,
    theirs: &str,
    ours: &str,
) -> Option<String> {
    (theirs != ours).then(|| {
        format!(
            "{product} {theirs} at {} differs from frob {ours}; its results may be stale or wrong; remedy: install the matching {product} next to frob or remove the stale copy from PATH",
            path.unwrap_or("an unknown path")
        )
    })
}

/// The warning for a sibling built from a different commit than frob at the same version (a stale binary), or `None` when either side reports no build id or they match.
// frob:ticket 01M6BFJGKXT2JXSB5TARP9EDXC
fn build_mismatch_warning(
    product: &str,
    path: Option<&str>,
    theirs: Option<&str>,
    ours: Option<&str>,
) -> Option<String> {
    gob_check::build_id::ids_differ(theirs, ours).then(|| {
        format!(
            "{product} build {} at {} differs from frob build {} at the same version; it is a stale binary and its results may be wrong; remedy: rebuild or reinstall {product} next to frob, or remove the stale copy from PATH",
            theirs.unwrap_or_default(),
            path.unwrap_or("an unknown path"),
            ours.unwrap_or_default()
        )
    })
}

/// The report row of `product` found at `location` (`beside-frob`, `path` or `absent`); version unknown until it answers.
fn sibling_row(product: &str, location: &str, path: Option<&Path>) -> SiblingRow {
    SiblingRow {
        product: product.to_owned(),
        location: location.to_owned(),
        path: path.map(|p| p.display().to_string()),
        version: None,
        other: None,
    }
}

/// Environment variable that sets the sibling bound for one run (a per-land override of `[check] sibling_timeout_secs`).
const TIMEOUT_ENV: &str = "FROB_SIBLING_TIMEOUT_SECS";

/// The bound of the one retry of a timed-out run: `secs` times `factor`, capped at `cap`; `None` when that is no longer than `secs`.
// frob:ticket 01MA4SS8BBT2ZRPPB94RQ8ZQV6
fn retry_bound(secs: u64, factor: u64, cap: u64) -> Option<Duration> {
    let longer = secs.saturating_mul(factor).min(cap);
    (longer > secs).then(|| Duration::from_secs(longer))
}

// frob:ticket 01M9QZ61VC1X6171JVHJY2RH04
/// The `SIB001` message; a sibling that timed out did start and run, so it says so rather than "unusable".
fn failure_message(product: &str, failure: &Failure) -> String {
    let code = failure.reason.code();
    let remedy = failure.remedy(product);
    if failure.reason == Reason::Timeout {
        return format!(
            "{product} ran but did not finish ({code}): {}; none of its findings are in this report; remedy: {remedy}",
            failure.detail
        );
    }
    format!(
        "{product} is configured but unusable ({code}): {}; remedy: {remedy}",
        failure.detail
    )
}

/// True when a required sibling's `reason` fails the gate as an Error: it ran, but its findings were never read.
///
/// A timed-out run and an unparsable document (`malformed`, a truncated read included) both leave
/// the report without the sibling's findings, so neither may be waved through by
/// `fail_on_unresolved = "never"` (fail closed).
// frob:ticket 01MA0G54TP2HXWKZSK8VV5AKB4
fn fails_closed(reason: Reason) -> bool {
    matches!(reason, Reason::Malformed | Reason::Timeout)
}

/// The one `SIB001` of `product` for `failure`, required when `require` is set.
// frob:ticket 01M9PFW87TDN39B2V2H3X2C22G
// frob:ticket 01MA0G54TP2HXWKZSK8VV5AKB4
fn unavailable(product: &str, failure: &Failure, require: bool) -> Finding {
    // The SIB001 finding below is the user-facing report; the log line is diagnostic only.
    tracing::info!(product, reason = failure.reason.code(), detail = %failure.detail, "sibling unavailable");
    let message = failure_message(product, failure);
    let id = Sib001
        .meta()
        .rule_id()
        .unwrap_or_else(|e| unreachable!("derive validates the id: {e}"));
    let severity = if require && fails_closed(failure.reason) {
        Severity::Error
    } else {
        Severity::Unresolved
    };
    let finding = Finding::new(id, severity, None, message, product);
    if require {
        finding.with_required(RequiredReason::SiblingMissing {
            product: product.to_owned(),
        })
    } else {
        finding
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope(paths: &[&str]) -> BTreeSet<String> {
        paths.iter().map(|p| (*p).to_owned()).collect()
    }

    // frob:ticket 01MA0G54TP2HXWKZSK8VV5AKB4
    // frob:tests crates/frob-check/src/sibling/mod.rs::fails_closed
    // frob:tests crates/frob-check/src/sibling/mod.rs::unavailable
    #[test]
    fn a_timeout_or_malformed_required_sibling_is_an_error_and_the_rest_stay_unresolved() {
        let all = [
            Reason::Absent,
            Reason::Incompatible,
            Reason::Failed,
            Reason::Timeout,
            Reason::Malformed,
        ];
        for reason in all {
            let closed = matches!(reason, Reason::Timeout | Reason::Malformed);
            assert_eq!(fails_closed(reason), closed, "{reason:?}");
            let f = unavailable("grimble", &Failure::new(reason, "x"), true);
            let want = if closed {
                Severity::Error
            } else {
                Severity::Unresolved
            };
            assert_eq!(f.severity, want, "{reason:?}");
            let optional = unavailable("grimble", &Failure::new(reason, "x"), false);
            assert_eq!(optional.severity, Severity::Unresolved, "{reason:?}");
        }
    }

    // frob:ticket 01M6BDWBY1XVHFBVCMK8P8875B
    // frob:tests crates/frob-check/src/sibling/mod.rs::build_mismatch_warning
    #[test]
    fn a_sibling_build_differing_at_equal_version_warns_and_a_missing_id_does_not() {
        let w = build_mismatch_warning("crunk", Some("/old/crunk"), Some("aaa"), Some("bbb"))
            .expect("differing builds warn");
        assert!(
            w.contains("aaa") && w.contains("bbb") && w.contains("/old/crunk"),
            "{w}"
        );
        assert!(build_mismatch_warning("crunk", None, Some("aaa"), Some("aaa")).is_none());
        assert!(build_mismatch_warning("crunk", None, None, Some("aaa")).is_none());
        assert!(build_mismatch_warning("crunk", None, Some("aaa"), None).is_none());
    }

    // frob:ticket 01M9R5HBSKNX4YMF36V6G7WBED
    // frob:tests crates/frob-check/src/sibling/mod.rs::note_mismatch
    #[test]
    fn a_sibling_mismatch_is_one_human_warning_and_no_raw_warn_line() {
        let mut warnings = Vec::new();
        let events = gob_log::testing::capture("warn", || {
            note_mismatch(
                &mut warnings,
                "grimble",
                Some("/old/grimble"),
                Some("0.0.1"),
                None,
            );
        });
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].contains("differs from frob"), "{warnings:?}");
        assert!(events.is_empty(), "{events:?}");
    }

    // frob:tests crates/frob-check/src/sibling/mod.rs::version_mismatch_warning
    #[test]
    fn a_sibling_version_differing_from_frobs_warns_and_a_match_does_not() {
        let w = version_mismatch_warning("grimble", Some("/old/grimble"), "0.532.0", "0.540.0")
            .unwrap();
        assert!(
            w.contains("grimble 0.532.0 at /old/grimble differs from frob 0.540.0"),
            "{w}"
        );
        assert!(version_mismatch_warning("grimble", None, "0.540.0", "0.540.0").is_none());
    }

    // frob:ticket 01M4HDRT4RSDZN3PRJ4CV286BH
    // frob:tests crates/frob-check/src/sibling/mod.rs::skip_reason
    // frob:ticket 01M4MGNWX3MF5KM98EPQZJGVGZ
    // frob:tests crates/frob-check/src/sibling/mod.rs::tree_key
    #[test]
    fn the_tree_key_changes_with_any_file_digest_path_or_base() {
        let mut d: std::collections::HashMap<String, String> =
            [("a.rs".to_owned(), "1".to_owned())].into();
        let first = tree_key(&d, "main", "d1");
        assert_ne!(first, tree_key(&d, "main", "d2"));
        assert_eq!(first, tree_key(&d, "main", "d1"));
        assert_ne!(first, tree_key(&d, "other", "d1"));
        d.insert("a.rs".to_owned(), "2".to_owned());
        assert_ne!(first, tree_key(&d, "main", "d1"));
        d.insert("a.rs".to_owned(), "1".to_owned());
        d.insert("b.rs".to_owned(), "1".to_owned());
        assert_ne!(first, tree_key(&d, "main", "d1"));
    }

    // frob:ticket 01MA236CGVD6CCJDCZCAZ6FCW6
    // frob:tests crates/frob-check/src/sibling/mod.rs::digests_for_sibling
    #[test]
    fn sibling_cache_key_ignores_unrelated_tables() {
        let key = |toml: &str, product: &str| {
            let dir = tempfile::tempdir().unwrap();
            std::fs::write(dir.path().join("frob.toml"), toml).unwrap();
            let digests: std::collections::HashMap<String, String> = [
                ("frob.toml".to_owned(), toml.to_owned()),
                ("a.rs".to_owned(), "1".to_owned()),
            ]
            .into();
            tree_key(
                &digests_for_sibling(dir.path(), product, &digests),
                "main",
                "d1",
            )
        };
        let base = "# note\n[check]\nbase = \"main\"\n[pm]\nx = 1\n[coh]\nmax_level_spread = 2\n";
        let pm = "[check]\nbase = \"main\"\n[pm]\nx = 9\n[coh]\nmax_level_spread = 2\n";
        let coh = "[check]\nbase = \"main\"\n[pm]\nx = 1\n[coh]\nmax_level_spread = 4\n";
        assert_eq!(key(base, "grimble"), key(pm, "grimble"));
        assert_ne!(key(base, "grimble"), key(coh, "grimble"));
        assert_ne!(key(base, "frob"), key(pm, "frob"));
    }

    // frob:ticket 01MA5Z14BW21CHE88V079BX05T
    // frob:tests crates/frob-check/src/sibling/mod.rs::sibling_configured
    #[test]
    fn a_sibling_is_configured_by_its_model_or_its_own_file_not_the_default_table() {
        let dir = tempfile::tempdir().unwrap();
        let toml = "[grimble]\nmodels = [\"design/model.grmb\"]\n";
        std::fs::write(dir.path().join("frob.toml"), toml).unwrap();
        assert!(!sibling_configured(dir.path(), "grimble"));
        assert!(!sibling_configured(dir.path(), "crunk"));
        std::fs::create_dir_all(dir.path().join("design")).unwrap();
        std::fs::write(dir.path().join("design/model.grmb"), "").unwrap();
        std::fs::write(dir.path().join("crunk.toml"), "").unwrap();
        assert!(sibling_configured(dir.path(), "grimble"));
        assert!(sibling_configured(dir.path(), "crunk"));
        assert!(!sibling_configured(dir.path(), "frob"));
    }

    // frob:ticket 01M4HDRT4RSDZN3PRJ4CV286BH
    // frob:tests crates/frob-check/src/sibling/mod.rs::skip_reason
    #[test]
    fn a_docs_only_scope_skips_with_a_reason_and_an_unscoped_run_never_does() {
        let docs = scope(&["docs/a.md", "changelog.d/x.md"]);
        let reason = skip_reason("grimble", "grimble.toml", &[], Some(&docs)).unwrap();
        assert!(reason.starts_with("grimble not evaluated"), "{reason}");
        assert!(skip_reason("grimble", "grimble.toml", &[], None).is_none());
    }

    // frob:ticket 01M4HDRT4RSDZN3PRJ4CV286BH
    // frob:tests crates/frob-check/src/sibling/mod.rs::skip_reason
    #[test]
    fn config_models_lock_and_code_files_keep_a_sibling_running() {
        let models = vec!["design/model.grmb".to_owned()];
        for touched in [
            "grimble.toml",
            "grimble.packs.lock",
            "design/model.grmb",
            "design/other.grmb",
            "crates/x/src/lib.rs",
        ] {
            let files = scope(&[touched]);
            assert!(
                skip_reason("grimble", "grimble.toml", &models, Some(&files)).is_none(),
                "{touched}"
            );
        }
        let files = scope(&["grimble.toml"]);
        assert!(skip_reason("crunk", "crunk.toml", &[], Some(&files)).is_some());
    }
}
