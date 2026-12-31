//! Prune `frob-baseline.toml` against a full check run, shared by `frob baseline prune` and `frob land`.
//!
//! A baseline key whose finding no longer occurs is dead weight, and a key the base tip no longer
//! lists must not survive a merge (docs/design/shared/rules.md section 6.1). Land prunes on the merge tree, after
//! the base is merged and the full head check has run, and commits the result so the landed tree
//! carries the shrunken baseline.

// frob:ticket 01M66G70CZQMQ6Y55Y5QJPFKV3

use std::path::Path;

use frob_check::CheckOptions;
use frob_check::baseline_prune::{prune_input, pruned_text};
use frob_ledger::LedgerConfig;
use gob_git::Repo;
use gob_rules::{BASELINE_FILE, BaselineError, PruneInput, PruneReport};

use crate::candidate::Candidate;
use crate::error::{LandError, needs_action};
use crate::git::git;

/// Rule id of a baseline file that cannot be read.
const CODE_BASELINE: &str = "E-LAND-BASELINE";

/// Stage and commit the pruned baseline file on the merge tree.
fn commit_pruned(wt: &Repo, wt_path: &Path, removed: usize) -> Result<(), LandError> {
    stage_baseline(wt, wt_path)?;
    commit_staged(wt, wt_path, removed)
}

/// `git add` the baseline file on the merge tree.
fn stage_baseline(wt: &Repo, wt_path: &Path) -> Result<(), LandError> {
    let add = git(wt, wt_path, &["add", "--", BASELINE_FILE])?;
    if !add.ok() {
        return Err(LandError::Config(format!(
            "git add {BASELINE_FILE} failed: {}",
            add.text
        )));
    }
    Ok(())
}

/// Commit the staged baseline file, naming how many dead keys were pruned.
fn commit_staged(wt: &Repo, wt_path: &Path, removed: usize) -> Result<(), LandError> {
    let message = format!("chore(baseline): prune {removed} dead keys on land");
    let commit = git(
        wt,
        wt_path,
        &[
            "-c",
            "user.name=frob-land",
            "-c",
            "user.email=frob-land@localhost",
            "commit",
            "-m",
            &message,
        ],
    )?;
    if !commit.ok() {
        return Err(LandError::Config(format!(
            "committing the pruned {BASELINE_FILE} failed: {}",
            commit.text
        )));
    }
    Ok(())
}

/// The most `frob-baseline.toml` is read for a prune.
const MAX_BASELINE_BYTES: u64 = 8 * 1024 * 1024;

/// The text of the baseline file at `base_oid`, or `None` when the base has none.
///
/// # Errors
///
/// `E-LAND-BASELINE` when the base does not resolve, the blob is over the cap or is not UTF-8:
/// only a base that really lacks the file reads as having none, so a failed read never skips the base intersection.
// frob:ticket 01M936NA9CHTBP6YXWEX48MGWX
fn base_baseline_text(wt: &Repo, base_oid: &str) -> Result<Option<String>, LandError> {
    let refuse = |why: String| {
        needs_action(
            CODE_BASELINE,
            format!("{BASELINE_FILE} at {base_oid} cannot be read: {why}"),
            "frob remote refresh, then frob land again",
        )
    };
    match wt.read_blob_at_capped(base_oid, BASELINE_FILE, MAX_BASELINE_BYTES) {
        Ok(Some(bytes)) => String::from_utf8(bytes)
            .map(Some)
            .map_err(|e| refuse(e.to_string())),
        Ok(None) => Ok(None),
        Err(e) => Err(refuse(e.to_string())),
    }
}

/// The baseline file at the base tip `base_oid`, parsed; `None` when the base has none.
///
/// Land applies these tables as the base lists them, so a branch cannot grow them (docs/design/shared/rules.md section 6.1); [`land_baseline`] adds the tables a branch adopted.
///
/// # Errors
///
/// `E-LAND-BASELINE` when the base file cannot be read or parsed (merge markers).
// frob:ticket 01M9W2VQGYSXW94JAV0CKHG3S2
pub(crate) fn base_tip_baseline(
    wt: &Repo,
    base_oid: &str,
) -> Result<Option<gob_rules::Baseline>, LandError> {
    let Some(text) = base_baseline_text(wt, base_oid)? else {
        return Ok(None);
    };
    gob_rules::Baseline::parse(&text).map(Some).map_err(|e| {
        needs_action(
            CODE_BASELINE,
            format!("{BASELINE_FILE} at {base_oid} cannot be parsed: {e}"),
            "repair the baseline on the base branch, then frob land again",
        )
    })
}

/// The table `frob land` applies: the base tip's, plus every table the ticket branch adopted.
// frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LandBaseline {
    /// The merged table the head findings are muted with.
    pub table: gob_rules::Baseline,
    /// Keys the base tip's file lists.
    pub base_keys: usize,
    /// Rules whose table exists on the branch and not at the base tip (the `adopt` event).
    pub adopted: Vec<String>,
    /// Keys those adopted tables list.
    pub adopted_keys: usize,
}

impl LandBaseline {
    /// What land reports about this table, with `muted` head findings and the base ref `from`.
    // frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
    pub(crate) fn usage(&self, from: &str, muted: usize) -> crate::ratchet::BaselineUse {
        crate::ratchet::BaselineUse {
            from: from.to_owned(),
            keys: self.base_keys,
            muted,
            adopted: self.adopted.clone(),
            adopted_keys: self.adopted_keys,
        }
    }
}

/// The base tip's baseline plus the tables the branch in `wt_path` adopted; `None` when neither has one.
///
/// A table the base already has is applied as the base lists it, so keys a branch adds to it (or a
/// ticket it swaps) are never honoured here: BASE001 fails that growth. A table new on the branch is
/// the `frob baseline adopt` event, honoured like `frob check --ticket` honours it.
///
/// # Errors
///
/// `E-LAND-BASELINE` when either file cannot be read or parsed (fail closed, never read as empty).
// frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
pub(crate) fn land_baseline(
    wt: &Repo,
    wt_path: &Path,
    base_oid: &str,
) -> Result<Option<LandBaseline>, LandError> {
    let base = base_tip_baseline(wt, base_oid)?;
    let head = branch_baseline(wt_path)?;
    Ok(combine(base, head.as_ref()))
}

/// The baseline file in the ticket worktree, parsed; `None` when the branch has none.
///
/// # Errors
///
/// `E-LAND-BASELINE` when the file is a symlink, over the cap, not UTF-8 or not a valid baseline.
// frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
fn branch_baseline(wt_path: &Path) -> Result<Option<gob_rules::Baseline>, LandError> {
    let refuse = |why: String| {
        needs_action(
            CODE_BASELINE,
            format!("{BASELINE_FILE} on the ticket branch cannot be read: {why}"),
            format!("fix {BASELINE_FILE} on the ticket branch, commit, then frob land again"),
        )
    };
    let file = wt_path.join(BASELINE_FILE);
    if std::fs::symlink_metadata(&file).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(refuse("it is a symlink".to_owned()));
    }
    match gob_fs::read_regular_capped(&file, MAX_BASELINE_BYTES) {
        Ok(Some(text)) => gob_rules::Baseline::parse(&text)
            .map(Some)
            .map_err(|e| refuse(e.to_string())),
        Ok(None) => Ok(None),
        Err(e) => Err(refuse(e.to_string())),
    }
}

/// Merge the base tip's `base` with the tables of `head` the base lacks.
// frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
pub(crate) fn combine(
    base: Option<gob_rules::Baseline>,
    head: Option<&gob_rules::Baseline>,
) -> Option<LandBaseline> {
    let had_base = base.is_some();
    let mut table = base.unwrap_or_default();
    let fresh = adopted_tables(&table, head);
    if !had_base && fresh.is_empty() {
        return None;
    }
    let base_keys = table.key_count();
    let adopted: Vec<String> = fresh.iter().map(|(rule, _)| rule.clone()).collect();
    let adopted_keys = fresh.iter().map(|(_, t)| t.findings.len()).sum();
    table.rules.extend(fresh);
    tracing::info!(base_keys, ?adopted, adopted_keys, "land baseline assembled");
    Some(LandBaseline {
        table,
        base_keys,
        adopted,
        adopted_keys,
    })
}

/// The tables of `head` that `base` lacks: the ones the branch adopted.
// frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
fn adopted_tables(
    base: &gob_rules::Baseline,
    head: Option<&gob_rules::Baseline>,
) -> Vec<(String, gob_rules::RuleTable)> {
    head.into_iter()
        .flat_map(|h| &h.rules)
        .filter(|(rule, _)| !base.rules.contains_key(*rule))
        .map(|(rule, t)| (rule.clone(), t.clone()))
        .collect()
}

/// Drop the findings of `report` the base tip's `baseline` covers; the count dropped.
///
/// Shared by `frob land` and the merge train so both apply the base tip's table the same way.
// frob:ticket 01M9WG2FWK3W8PTCH8T6HA201F
pub(crate) fn mute_report(
    baseline: &gob_rules::Baseline,
    report: &mut frob_check::CheckReport,
) -> usize {
    let before = report.findings.len();
    report.findings.retain(|f| !baseline.covers(f));
    before - report.findings.len()
}

/// Drop the notes the base tip's `baseline` covers (a base set, or findings stored at enqueue).
// frob:ticket 01M9WG2FWK3W8PTCH8T6HA201F
pub(crate) fn mute_notes(
    baseline: &gob_rules::Baseline,
    notes: &mut Vec<crate::ratchet::FindingNote>,
) {
    notes.retain(|n| !baseline.covers_key(&n.rule, &n.fingerprint));
}

// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
/// Prune the baseline of a land-train candidate: one full unscoped check of the candidate tree, then the merge-tree prune.
///
/// Skipped (no check run) when the candidate carries no baseline file. frob:ticket 01M66JP3Y9AHPNPNK5S9ZHTAS8
///
/// # Errors
///
/// The check cannot run, or the baseline cannot be pruned or committed.
pub fn prune_candidate(
    repo: &Repo,
    candidate: &mut Candidate,
    base_oid: &str,
    ledger: &LedgerConfig,
) -> Result<Option<PruneReport>, LandError> {
    let dir = candidate.checkout().to_path_buf();
    if !dir.join(BASELINE_FILE).is_file() {
        tracing::debug!("no baseline file on the train candidate; nothing to prune");
        return Ok(None);
    }
    let head = check_candidate_tree(&dir, ledger)?;
    let pruned = candidate.prune_baseline(repo, base_oid, &prune_input(&head))?;
    tracing::info!(
        removed = pruned.as_ref().map_or(0, |r| r.removed.len()),
        "train candidate baseline prune done"
    );
    Ok(pruned)
}

// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
/// One full unscoped check of the candidate checkout `dir`, in an isolated build dir.
fn check_candidate_tree(
    dir: &Path,
    ledger: &LedgerConfig,
) -> Result<frob_check::CheckReport, LandError> {
    crate::ratchet::isolate_build_dir(dir);
    frob_check::run(
        dir,
        &CheckOptions {
            ledger: Some(ledger.clone()),
            skip_telemetry: true,
            skip_tools: true,
            ..CheckOptions::default()
        },
    )
    .map_err(|e| LandError::Config(e.to_string()))
}

// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
/// The merge tree's baseline text at `file`; `None` when the file is absent.
///
/// A symlink or an unreadable file is refused: the pruned text is committed.
fn read_merge_tree_baseline(file: &Path) -> Result<Option<String>, LandError> {
    // A symlink could name any file the process can read, and the pruned text is committed: never follow one.
    if std::fs::symlink_metadata(file).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(needs_action(
            CODE_BASELINE,
            format!("{BASELINE_FILE} is a symlink on the merge tree and cannot be pruned"),
            format!("replace {BASELINE_FILE} with a regular file, commit, then frob land again"),
        ));
    }
    let text = match gob_fs::read_regular_capped(file, MAX_BASELINE_BYTES) {
        Ok(Some(text)) => text,
        Ok(None) => {
            tracing::debug!("no baseline file on the merge tree; nothing to prune");
            return Ok(None);
        }
        Err(e) => {
            return Err(needs_action(
                CODE_BASELINE,
                format!("{BASELINE_FILE} cannot be read on the merge tree: {e}"),
                format!(
                    "fix {BASELINE_FILE} (a regular UTF-8 file under 8 MiB), commit, then frob land again"
                ),
            ));
        }
    };
    Ok(Some(text))
}

// frob:ticket 01MB6PNRS4N90CAXW00S9ERZ8M
/// Prune the baseline in the worktree against the merge-tree check `input` and commit the result; the report when it changed.
pub(crate) fn prune_on_merge_tree(
    wt: &Repo,
    wt_path: &Path,
    base_oid: &str,
    input: &PruneInput,
) -> Result<Option<PruneReport>, LandError> {
    let file = wt_path.join(BASELINE_FILE);
    let Some(head_text) = read_merge_tree_baseline(&file)? else {
        return Ok(None);
    };
    let base_text = base_baseline_text(wt, base_oid)?;
    let refuse = |e: BaselineError| {
        needs_action(
            CODE_BASELINE,
            format!("{BASELINE_FILE} cannot be pruned on the merge tree: {e}"),
            format!("fix {BASELINE_FILE} (resolve merge markers), commit, then frob land again"),
        )
    };
    let Some((text, report)) =
        pruned_text(&head_text, base_text.as_deref(), input).map_err(refuse)?
    else {
        tracing::debug!("baseline already minimal on the merge tree");
        return Ok(None);
    };
    gob_fs::write_atomic(&file, text.as_bytes())
        .map_err(|e| LandError::io(format!("writing {BASELINE_FILE}"), e))?;
    commit_pruned(wt, wt_path, report.removed.len())?;
    tracing::info!(
        removed = report.removed.len(),
        tables_deleted = report.tables_deleted.len(),
        "baseline pruned on the merge tree"
    );
    Ok(Some(report))
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M936NA9CHTBP6YXWEX48MGWX
    // frob:tests crates/frob-land/src/baseline_prune.rs::base_baseline_text
    #[test]
    fn a_base_that_does_not_resolve_is_refused_not_read_as_having_no_baseline() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        let err = base_baseline_text(&repo, "refs/heads/nope").expect_err("refused");
        assert!(err.to_string().contains(CODE_BASELINE), "{err}");
    }

    fn table(rule: &str, keys: &[char], ticket: &str) -> gob_rules::Baseline {
        let mut b = gob_rules::Baseline::default();
        b.rules.insert(
            rule.to_owned(),
            gob_rules::RuleTable {
                tool: "frob".to_owned(),
                subjects: std::collections::BTreeMap::new(),
                reason: "burn down".to_owned(),
                ticket: ticket.to_owned(),
                findings: keys.iter().map(|c| c.to_string().repeat(64)).collect(),
            },
        );
        b
    }

    // frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
    // frob:tests crates/frob-land/src/baseline_prune.rs::combine
    // frob:tests crates/frob-land/src/baseline_prune.rs::adopted_tables
    #[test]
    fn land_honours_a_table_the_branch_adopted_but_never_growth_of_a_base_table() {
        let base = table("DOC001", &['a'], "~T1");
        let mut head = table("DOC001", &['a', 'b'], "~T9");
        head.rules.extend(table("PM009", &['c', 'd'], "~T2").rules);
        let lb = combine(Some(base), Some(&head)).expect("a table to apply");
        assert_eq!(lb.adopted, vec!["PM009".to_owned()]);
        assert_eq!((lb.base_keys, lb.adopted_keys), (1, 2));
        assert!(
            lb.table.covers_key("PM009", &"c".repeat(64)),
            "adopted key honoured"
        );
        assert!(
            !lb.table.covers_key("DOC001", &"b".repeat(64)),
            "grown key ignored"
        );
        assert_eq!(
            lb.table.rules["DOC001"].ticket, "~T1",
            "the base table is kept as is"
        );
    }

    // frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
    // frob:tests crates/frob-land/src/baseline_prune.rs::combine
    #[test]
    fn land_applies_a_branch_adopted_table_when_the_base_has_no_baseline() {
        assert_eq!(combine(None, None), None);
        let head = table("PM009", &['c'], "~T2");
        let lb = combine(None, Some(&head)).expect("the adopted table");
        assert_eq!((lb.base_keys, lb.adopted_keys), (0, 1));
        let usage = lb.usage("main", 1);
        assert_eq!(usage.adopted, vec!["PM009".to_owned()]);
        assert!(
            usage
                .describe()
                .contains("PM009 adopted on this ticket branch")
        );
        let empty_base = combine(Some(gob_rules::Baseline::default()), None).expect("kept");
        assert!(empty_base.adopted.is_empty());
    }

    // frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
    // frob:tests crates/frob-land/src/baseline_prune.rs::branch_baseline
    #[test]
    fn a_branch_baseline_that_does_not_parse_refuses_land_never_reads_as_empty() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert_eq!(branch_baseline(dir.path()).expect("absent"), None);
        std::fs::write(dir.path().join(BASELINE_FILE), "<<<<<<< ours\n").expect("write");
        let err = branch_baseline(dir.path()).expect_err("refused");
        assert!(err.to_string().contains(CODE_BASELINE), "{err}");
        std::fs::write(
            dir.path().join(BASELINE_FILE),
            table("PM009", &['c'], "~T2").render(),
        )
        .expect("write");
        assert!(branch_baseline(dir.path()).expect("read").is_some());
    }

    // frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
    // frob:tests crates/frob-land/src/baseline_prune.rs::land_baseline
    #[test]
    fn land_baseline_refuses_a_base_that_does_not_resolve() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        let err = land_baseline(&repo, dir.path(), "refs/heads/nope").expect_err("refused");
        assert!(err.to_string().contains(CODE_BASELINE), "{err}");
    }

    fn input() -> PruneInput {
        PruneInput {
            live: std::collections::BTreeSet::new(),
            evaluated: std::collections::BTreeSet::new(),
            subjects: std::collections::BTreeMap::new(),
            full_run: true,
        }
    }

    // frob:tests crates/frob-land/src/baseline_prune.rs::prune_on_merge_tree
    #[test]
    fn an_oversized_baseline_is_refused_not_read() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        std::fs::File::create(dir.path().join(BASELINE_FILE))
            .expect("create")
            .set_len(MAX_BASELINE_BYTES + 1)
            .expect("sparse");
        let err = prune_on_merge_tree(&repo, dir.path(), "HEAD", &input()).expect_err("refused");
        assert!(err.to_string().contains(CODE_BASELINE), "{err}");
    }

    #[cfg(unix)]
    // frob:tests crates/frob-land/src/baseline_prune.rs::prune_on_merge_tree
    #[test]
    fn a_symlinked_baseline_is_refused_not_followed() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        let outside = tempfile::tempdir().expect("outside");
        std::fs::write(outside.path().join("secret.toml"), "x = 1\n").expect("secret");
        std::os::unix::fs::symlink(
            outside.path().join("secret.toml"),
            dir.path().join(BASELINE_FILE),
        )
        .expect("link");
        let err = prune_on_merge_tree(&repo, dir.path(), "HEAD", &input()).expect_err("refused");
        assert!(err.to_string().contains("symlink"), "{err}");
    }
}
