//! Planning `grimble ack`: which identities and flows an attestation may cover and what the
//! lock becomes (binding.md 5.3 and 5.5). Nothing is written here; the verb commits the bytes.
//!
//! Honesty rules (5.3 item 1): only a Must row with Exact facets can be acked. A May row, an
//! unbound identity, an F0 or F1 language or a facet with a parse hole is refused with the list
//! of rows, because the tool cannot see what a human would be attesting. A flow binds no code of
//! its own (its ends are derived from the crossing), so acking it records no symbol, only the
//! signature digests of its crossing units (`[[seam_pin]]`, FLOW021); acking a contract
//! covers its shape identity; a node is never acked wholesale.

// frob:ticket 01M3Z714820D1SK6X44T9R1B70

use std::collections::BTreeSet;
use std::path::Path;

use gob_lock::{
    ContractPin, Current, CurrentSymbol, LockError, LockFile, Plan, PlanError, PlanOptions,
    SeamPin, file_name,
};

use crate::Binding;
use crate::PRODUCT;
use crate::drift::RowIndex;
use crate::live::LiveSymbol;
use crate::types::{Role, Row, Source, Status};

/// What the caller asked `grimble ack` to do.
#[derive(Debug, Clone, Default)]
pub struct AckRequest {
    /// Flows (`flow/x` or `x`), contracts, symrefs or repo paths.
    pub targets: Vec<String>,
    /// Re-ack every lock entry that still exists (`--all`).
    pub all: bool,
    /// The reason (binding.md 5.3): mandatory, [`plan_ack`] refuses a missing or blank one.
    pub reason: Option<String>,
    /// `--rename OLD NEW` pairs, applied before the rest.
    pub renames: Vec<(String, String)>,
    /// `Name <email>` or `unknown`.
    pub actor: String,
    /// RFC 3339 UTC timestamp.
    pub at: String,
}

/// Why an ack could not be planned.
#[derive(Debug, thiserror::Error)]
pub enum AckError {
    /// `grimble.lock` could not be read.
    #[error(transparent)]
    Lock(#[from] LockError),
    /// The planner refused: empty selection, or a stale lock not yet migrated (E-LOCK-REATTEST).
    #[error(transparent)]
    Plan(#[from] PlanError),
    /// No reason was given; an ack is an attestation and always says why (binding.md 5.3).
    #[error(
        "E-ACK-REASON: grimble ack needs a reason; rerun with --reason \"why the current state is acknowledged\""
    )]
    ReasonRequired,
    /// A target names nothing this snapshot knows.
    #[error("E-ACK-RESOLVE: `{input}`: {why}")]
    Resolve {
        /// What the caller typed.
        input: String,
        /// Why it did not resolve.
        why: String,
    },
    /// A target is not Must and Exact; the lines say which rows and why.
    #[error("E-ACK-REFUSED: {target} cannot be acked:\n  {}", .lines.join("\n  "))]
    Refused {
        /// The target.
        target: String,
        /// One line per offending row or reason.
        lines: Vec<String>,
    },
    /// A `--rename` pairing does not hold (5.5 item 1).
    #[error("E-ACK-RENAME: {old} -> {new}: {why}")]
    Rename {
        /// The old anchor.
        old: String,
        /// The new anchor.
        new: String,
        /// Which condition failed.
        why: String,
    },
}

/// What an ack will do: the planner's result and the renames applied.
#[derive(Debug, Clone)]
pub struct AckPlan {
    /// The lock after the ack, with what was acked, re-attested and dropped.
    pub plan: Plan,
    /// `(old, new)` pairs re-keyed by `--rename`.
    pub renamed: Vec<(String, String)>,
}

/// The binding an ack plans against with its rows grouped once, so resolving many targets (or
/// `--all` over a large lock) does not rescan every row per symbol.
struct AckCx<'a> {
    b: &'a Binding,
    ix: RowIndex<'a>,
}

impl<'a> AckCx<'a> {
    fn new(b: &'a Binding) -> Self {
        Self {
            b,
            ix: RowIndex::new(&b.rows),
        }
    }
}

fn current_symbol(l: &LiveSymbol) -> CurrentSymbol {
    CurrentSymbol {
        identity: None,
        facets: l.facets.clone(),
        targets: Vec::new(),
    }
}

fn row_line(r: &Row) -> String {
    format!(
        "{} {} {} {}{}",
        r.entity,
        r.role.as_str(),
        r.identity.as_deref().unwrap_or("-"),
        r.status.as_str(),
        r.reason
            .as_deref()
            .map_or_else(String::new, |x| format!(" ({x})"))
    )
}

fn is_bound(r: &Row) -> bool {
    r.status == Status::Must && r.source != Source::Residual
}

// frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
/// `Ok` when `symref` is bound at Must by some row and its facets are Exact.
fn acceptable<'a>(cx: &AckCx<'a>, symref: &str, target: &str) -> Result<&'a LiveSymbol, AckError> {
    let refuse = |lines: Vec<String>| AckError::Refused {
        target: target.to_owned(),
        lines,
    };
    let Some(live) = cx.b.live.symbols.get(symref) else {
        return Err(refuse(vec![format!(
            "{symref}: no such symbol in the walk"
        )]));
    };
    let rows = cx.ix.of_identity(symref);
    if !rows.iter().any(|r| is_bound(r)) {
        let mut lines: Vec<String> = rows.iter().map(|r| row_line(r)).collect();
        if lines.is_empty() {
            lines.push(format!("{symref}: bound by no item"));
        }
        return Err(refuse(lines));
    }
    if let Some(reason) = live.inexact() {
        return Err(refuse(vec![format!(
            "{symref}: facets are not Exact ({})",
            reason.code()
        )]));
    }
    Ok(live)
}

fn entity_anchor(cx: &AckCx<'_>, t: &str) -> Option<String> {
    let has = |a: &str| !cx.ix.of_entity(a).is_empty();
    if has(t) {
        return Some(t.to_owned());
    }
    ["flow/", "contract/"]
        .iter()
        .map(|k| format!("{k}{t}"))
        .find(|a| has(a))
}

/// Resolves one target into `cur`, returning the keys to ack.
fn resolve(cx: &AckCx<'_>, t: &str, cur: &mut Current) -> Result<Vec<String>, AckError> {
    if let Some(anchor) = entity_anchor(cx, t) {
        if anchor.starts_with("flow/") {
            return Err(AckError::Resolve {
                input: t.to_owned(),
                why: unbound_entity_hint(&anchor).unwrap_or_default(),
            });
        }
        if anchor.starts_with("contract/") {
            let shapes: Vec<&Row> = cx
                .ix
                .of_entity(&anchor)
                .iter()
                .copied()
                .filter(|r| r.role == Role::Shape && is_bound(r))
                .collect();
            let [shape] = shapes.as_slice() else {
                return Err(AckError::Refused {
                    target: t.to_owned(),
                    lines: vec![format!(
                        "{anchor} has {} Must shape rows, need one",
                        shapes.len()
                    )],
                });
            };
            let id = shape.identity.clone().unwrap_or_default();
            let live = acceptable(cx, &id, t)?;
            cur.symbols.insert(id.clone(), current_symbol(live));
            return Ok(vec![id]);
        }
        return Err(AckError::Resolve {
            input: t.to_owned(),
            why:
                "a node or claim is not digest-locked wholesale; ack a flow, a contract or a symref"
                    .to_owned(),
        });
    }
    if t.contains("::") {
        let live = acceptable(cx, t, t)?;
        cur.symbols.insert(t.to_owned(), current_symbol(live));
        return Ok(vec![t.to_owned()]);
    }
    if let Some(why) = unbound_entity_hint(t) {
        return Err(AckError::Resolve {
            input: t.to_owned(),
            why,
        });
    }
    resolve_path(cx, t, cur)
}

/// The remedy for a `flow/NAME` or `contract/NAME` target that no code is bound to: such an
/// entity has no row, so an ack has nothing to attest. `None` for any other target.
// frob:ticket 01M9N1MGN20CJMNKNHJX5PW3D0
pub fn unbound_entity_hint(target: &str) -> Option<String> {
    let (kind, name) = target.split_once('/')?;
    if name.is_empty() {
        return None;
    }
    match kind {
        "flow" => Some(format!(
            "`{target}` binds no code of its own and has no seam to pin: `grimble ack flow/NAME` records the signatures of the units a flow crosses, and needs a flow with two distinct ends (language-v2.md 3.1, L20). Otherwise ack the contract it names or the symbols at its ends"
        )),
        "contract" => Some(format!(
            "`{target}` has no bound code, so there is nothing to attest; bind its shape with a `shape SEL;` clause or `// grimble:binds design:contract/{name}`, then rerun"
        )),
        _ => None,
    }
}

// frob:ticket 01MAN76Q831WS83T6ERGAEYPR2
/// Resolves a file path target into `cur`: every Must and Exact symbol of the file.
fn resolve_path(cx: &AckCx<'_>, t: &str, cur: &mut Current) -> Result<Vec<String>, AckError> {
    let in_file: Vec<&String> =
        cx.b.live
            .symbols
            .iter()
            .filter(|(_, l)| l.path == t)
            .map(|(k, _)| k)
            .collect();
    if in_file.is_empty() {
        return Err(AckError::Resolve {
            input: t.to_owned(),
            why: "not a bound item anchor, a symref or a path with symbols".to_owned(),
        });
    }
    let keys = ack_acceptable(cx, t, &in_file, cur);
    if keys.is_empty() {
        return Err(AckError::Refused {
            target: t.to_owned(),
            lines: vec!["no symbol of the file is bound at Must with Exact facets".to_owned()],
        });
    }
    Ok(keys)
}

/// Records each of `in_file` that is acceptable into `cur`; returns the recorded keys.
fn ack_acceptable(cx: &AckCx<'_>, t: &str, in_file: &[&String], cur: &mut Current) -> Vec<String> {
    let mut keys = Vec::new();
    for k in in_file {
        match acceptable(cx, k, t) {
            Ok(live) => {
                cur.symbols.insert((*k).clone(), current_symbol(live));
                keys.push((*k).clone());
            }
            Err(err) => {
                tracing::debug!(symref = %k, %err, "path ack skips a symbol that is not Must and Exact");
            }
        }
    }
    keys
}

fn apply_renames(
    cx: &AckCx<'_>,
    lock: &mut LockFile,
    req: &AckRequest,
    reason: &str,
) -> Result<(), AckError> {
    let stale = lock.reattest();
    if !stale.is_empty() && !req.renames.is_empty() {
        return Err(PlanError::MigrationRequired {
            entries: stale.len(),
            file_version: lock.version,
            digest_scheme: lock.digest_scheme,
        }
        .into());
    }
    for (old, new) in &req.renames {
        let fail = |why: &str| AckError::Rename {
            old: old.clone(),
            new: new.clone(),
            why: why.to_owned(),
        };
        let Some(entry) = lock.entries.get(old) else {
            return Err(fail("the lock has no entry for the old anchor"));
        };
        if cx.b.live.symbols.contains_key(old) {
            return Err(fail("the old anchor still exists, so this is not a rename"));
        }
        if lock.entries.contains_key(new) {
            return Err(fail("the new anchor already has an entry"));
        }
        let live = acceptable(cx, new, new).map_err(|e| fail(&e.to_string()))?;
        if live.facets.body != entry.body {
            return Err(fail(
                "the Body of the new anchor differs from the acked Body",
            ));
        }
        if !lock.rename(old, new) {
            return Err(fail("the lock refused the re-key"));
        }
        lock.log_rename(old, new, &req.actor, &req.at, reason);
    }
    Ok(())
}

/// The shape pin of the acked contract `anchor` (`[[contract_pin]]`), the base FLOW015 diffs. A shape
/// whose members cannot be read yields no pin; FLOW015 then says why.
// frob:ticket 01MACSR191X642EF234Y9MBBMW
fn contract_pin(cx: &AckCx<'_>, root: &Path, anchor: &str) -> Option<ContractPin> {
    let id = cx
        .ix
        .of_entity(anchor)
        .iter()
        .find(|r| r.role == Role::Shape && is_bound(r))
        .and_then(|r| r.identity.clone())?;
    let (path, ty) = id.split_once("::")?;
    let ty = ty.rsplit("::").next().unwrap_or(ty);
    let Ok(src) = std::fs::read_to_string(root.join(path)) else {
        tracing::warn!(%anchor, %path, "contract shape file unreadable; no pin recorded");
        return None;
    };
    let crate::skew::Members::Found(members) = crate::skew::members_of(path, &src, ty) else {
        tracing::warn!(%anchor, %path, "contract shape members not readable; no pin recorded");
        return None;
    };
    let current =
        cx.b.flow_contracts
            .values()
            .find(|c| c.anchor == anchor)
            .and_then(|c| c.current.as_deref());
    Some(crate::skew::pin_of(anchor, current, members))
}

/// The pins of every `contract/` target of `req`, read from the shape files.
// frob:ticket 01MACSR191X642EF234Y9MBBMW
fn contract_pins(cx: &AckCx<'_>, root: &Path, req: &AckRequest) -> Vec<(String, ContractPin)> {
    req.targets
        .iter()
        .filter_map(|t| entity_anchor(cx, t))
        .filter(|a| a.starts_with("contract/"))
        .filter_map(|a| contract_pin(cx, root, &a).map(|p| (a, p)))
        .collect()
}

/// Record `pins` in the plan's lock and mark their contracts acked.
// frob:ticket 01MACSR191X642EF234Y9MBBMW
fn record_pins(plan: &mut Plan, pins: Vec<(String, ContractPin)>) {
    for (anchor, pin) in pins {
        let pins = &mut plan.lock.contract_pins;
        if pins.contains(&pin) {
            continue;
        }
        pins.retain(|p| p.contract != anchor);
        pins.push(pin);
        pins.sort_by(|a, b| a.contract.cmp(&b.contract));
        if !plan.acked.contains(&anchor) {
            plan.acked.push(anchor);
        }
    }
}

/// The anchor of the flow a target names when that flow has a seam to pin (`flow/NAME` or `NAME`).
// frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6
fn seam_anchor(cx: &AckCx<'_>, t: &str) -> Option<String> {
    let seams = &cx.b.seam_now;
    if t.starts_with("flow/") {
        return seams.contains_key(t).then(|| t.to_owned());
    }
    let anchor = format!("flow/{t}");
    (entity_anchor(cx, t).is_none() && !t.contains("::") && seams.contains_key(&anchor))
        .then_some(anchor)
}

/// The seam pins of the flow targets `anchors`, read from the live seam of the binding.
// frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6
fn seam_pins(cx: &AckCx<'_>, anchors: &[String]) -> Vec<(String, SeamPin)> {
    anchors
        .iter()
        .filter_map(|a| cx.b.seam_now.get(a).map(|s| (a.clone(), s.pin(a))))
        .collect()
}

/// The anchor of a recorded seam pin that a target names when the flow is gone from the model (or has
/// no two distinct ends now): acking it drops the pin.
// frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6
fn orphan_pin_anchor(cx: &AckCx<'_>, lock: &LockFile, t: &str) -> Option<String> {
    let anchor = if t.starts_with("flow/") {
        t.to_owned()
    } else {
        format!("flow/{t}")
    };
    (!cx.b.seam_now.contains_key(&anchor) && lock.seam_pins.iter().any(|p| p.flow == anchor))
        .then_some(anchor)
}

/// Drop the seam pins of `anchors` from the plan's lock and mark them acked.
// frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6
fn drop_seams(plan: &mut Plan, anchors: Vec<String>) {
    for anchor in anchors {
        plan.lock.seam_pins.retain(|p| p.flow != anchor);
        if !plan.acked.contains(&anchor) {
            plan.acked.push(anchor);
        }
    }
}

/// Record the seam `pins` in the plan's lock and mark their flows acked.
// frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6
fn record_seams(plan: &mut Plan, pins: Vec<(String, SeamPin)>) {
    for (anchor, pin) in pins {
        let rows = &mut plan.lock.seam_pins;
        if !rows.contains(&pin) {
            rows.retain(|p| p.flow != anchor);
            rows.push(pin);
            rows.sort_by(|a, b| a.flow.cmp(&b.flow));
        }
        if !plan.acked.contains(&anchor) {
            plan.acked.push(anchor);
        }
    }
}

// frob:doc docs/design/grimble/binding-identity.md#53-what-an-ack-means-for-b
/// Works out the new lock for an ack without writing anything.
///
/// # Errors
///
/// [`AckError`]: a missing reason, an unreadable lock, a target that does not resolve or is not Must and Exact, a
/// rename that does not hold, or the planner's refusals (empty selection; stale lock without
/// `--all --reason`, E-LOCK-REATTEST).
// frob:ticket 01MACSR191X642EF234Y9MBBMW
// frob:ticket 01MAD3ZRHRYJNSXF54DKB870B6
// frob:ticket 01MADBFVXY62FQ4X6FZS4GHME5
pub fn plan_ack(binding: &Binding, root: &Path, req: &AckRequest) -> Result<AckPlan, AckError> {
    let Some(reason) = req.reason.as_deref().filter(|r| !r.trim().is_empty()) else {
        return Err(AckError::ReasonRequired);
    };
    let mut lock = LockFile::load(&root.join(file_name(PRODUCT)))?;
    let cx = AckCx::new(binding);
    apply_renames(&cx, &mut lock, req, reason)?;
    let renamed = req.renames.clone();
    let mut cur = Current::default();
    let mut keys: BTreeSet<String> = BTreeSet::new();
    let mut flow_targets: Vec<String> = Vec::new();
    let mut orphans: Vec<String> = Vec::new();
    for t in &req.targets {
        if let Some(anchor) = orphan_pin_anchor(&cx, &lock, t) {
            orphans.push(anchor);
        } else if let Some(anchor) = seam_anchor(&cx, t) {
            flow_targets.push(anchor);
        } else {
            keys.extend(resolve(&cx, t, &mut cur)?);
        }
    }
    if req.all {
        // only the pins already recorded: a drifted seam is re-pinned, an orphan is dropped
        for p in &lock.seam_pins {
            if cx.b.seam_now.contains_key(&p.flow) {
                flow_targets.push(p.flow.clone());
            } else {
                orphans.push(p.flow.clone());
            }
        }
        for k in lock.entries.keys() {
            if let Ok(l) = acceptable(&cx, k, k) {
                cur.symbols.insert(k.clone(), current_symbol(l));
            } else {
                tracing::warn!(symref = %k, "acked symbol is not Must and Exact now; --all leaves it alone");
            }
        }
        for k in lock.flows.keys() {
            tracing::warn!(flow = %k, "a flow has no bound ends now; --all leaves its lock entry alone");
        }
    }
    let options = PlanOptions {
        actor: req.actor.clone(),
        at: req.at.clone(),
        reason: req.reason.clone(),
        all: req.all,
        ..PlanOptions::default()
    };
    let keys: Vec<String> = keys.into_iter().collect();
    let seam_only = !flow_targets.is_empty() || !orphans.is_empty();
    let noop = |lock: LockFile| Plan {
        acked: renamed.iter().map(|(_, n)| n.clone()).collect(),
        lock,
        reattested: Vec::new(),
        dropped: Vec::new(),
    };
    let mut plan = if (renamed.is_empty() && !seam_only) || !keys.is_empty() || req.all {
        match gob_lock::plan(&lock, &cur, &keys, &options) {
            // a seam-only selection (`--all` with only pins recorded) has no lock entry to attest
            Err(PlanError::NothingToAck) if seam_only => noop(lock),
            r => r?,
        }
    } else {
        noop(lock)
    };
    record_pins(&mut plan, contract_pins(&cx, root, req));
    record_seams(&mut plan, seam_pins(&cx, &flow_targets));
    drop_seams(&mut plan, orphans);
    tracing::info!(
        acked = plan.acked.len(),
        renamed = renamed.len(),
        "ack planned"
    );
    Ok(AckPlan { plan, renamed })
}

#[cfg(test)]
mod hint_tests {
    use super::*;

    // frob:tests crates/grimble-bind/src/ack.rs::unbound_entity_hint
    // frob:ticket 01M9N1MGN20CJMNKNHJX5PW3D0
    #[test]
    fn a_flow_says_it_binds_no_code() {
        let why = unbound_entity_hint("flow/f_walk").expect("hint");
        assert!(why.contains("binds no code of its own") && why.contains("language-v2.md"));
        assert!(why.contains("no seam to pin"));
        assert!(unbound_entity_hint("src/a.rs").is_none());
        assert!(unbound_entity_hint("flow/").is_none());
    }
}
