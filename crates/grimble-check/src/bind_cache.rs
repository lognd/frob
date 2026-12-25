//! The cached outcome of binding: what `grimble check` reads of B, keyed by everything binding reads.
//!
//! Binding folds every walked file and builds relation, owners and drift, which is most of a
//! cold run. `check` only needs the rows of B (as document items), the SYS findings and the
//! subject counts, so those are stored as one artifact under a digest of the walk, the lock and
//! the `[grimble]` knobs. The engine fingerprint of the cache is part of the producer identity,
//! so another build never reuses the result.

// frob:ticket 01M403Q1W4PMWRM8GXPRS10WX7
// frob:ticket 01M404FZ1G52F6QMYYGS3AFCP4
// frob:ticket 01M41H9Y7TTWDN6DAQ5C06R6B7
// frob:ticket 01M6BDWBVHP852VS29J82REFNG

use std::collections::BTreeMap;
use std::path::Path;

use gob_check::ArtifactKey;
use gob_rules::Severity;
use gob_walk::FileEntry;
use grimble_bind::caps::GrantCell;
use grimble_bind::plan::PlanReport;
use grimble_bind::{BindFinding, Binding, Reason};
use grimble_capabilities::Cell;
use serde_json::{Value, json};

use crate::config::{GrimbleTable, PRODUCT};

/// Schema version of the stored payload; bump when the encoding below changes.
const SCHEMA: u32 = 7;

/// What `grimble check` keeps of a [`Binding`]: document rows, SYS findings and subject counts.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BindSummary {
    /// The rows of B as sibling `bindings` items.
    pub bindings: Vec<Value>,
    /// Findings of the SYS rules.
    pub findings: Vec<BindFinding>,
    /// Subjects examined per rule.
    pub subjects: BTreeMap<&'static str, usize>,
    /// Rules whose whole scope is `NotApplicable` on this model, with the reason.
    pub not_applicable: BTreeMap<&'static str, String>,
    /// Design status, planning edges and obligations of the planning entities.
    pub plan: PlanReport,
    /// The capability matrix cells: grant cells plus CAP001 undeclared and unknown ones.
    pub cells: Vec<GrantCell>,
    /// Cell counts per node anchor by cell spelling, including cells that raise no finding.
    pub matrix: MatrixCounts,
}

/// Capability matrix cell counts: node anchor to cell spelling to count.
pub type MatrixCounts = BTreeMap<String, BTreeMap<String, usize>>;

/// Every [`Cell`], to map its output spelling back to the value when a payload is decoded.
const CELLS: [Cell; 7] = [
    Cell::Uses,
    Cell::Undeclared,
    Cell::DeclaredUnused,
    Cell::Denied,
    Cell::Excused,
    Cell::Unknown,
    Cell::NotApplicable,
];

/// One matrix cell as a JSON object of the artifact payload.
fn cell_json(c: &GrantCell) -> Value {
    json!({
        "node": c.node,
        "atom": c.atom,
        "written": c.written,
        "file": c.file,
        "span": [c.span.0, c.span.1],
        "cell": c.cell.as_str(),
    })
}

/// One matrix cell from its payload object; `None` when it is malformed.
fn cell_from_json(v: &Value) -> Option<GrantCell> {
    let span = v["span"].as_array()?;
    let spelling = v["cell"].as_str()?;
    Some(GrantCell {
        node: v["node"].as_str()?.to_owned(),
        atom: v["atom"].as_str()?.to_owned(),
        written: v["written"].as_str()?.to_owned(),
        file: v["file"].as_str()?.to_owned(),
        span: (
            usize::try_from(span.first()?.as_u64()?).ok()?,
            usize::try_from(span.get(1)?.as_u64()?).ok()?,
        ),
        cell: CELLS.iter().copied().find(|c| c.as_str() == spelling)?,
    })
}

impl BindSummary {
    /// Reduce a freshly built [`Binding`] to what `check` reads.
    pub fn of(binding: &Binding) -> Self {
        Self {
            bindings: binding.bindings_json(),
            findings: binding.findings.clone(),
            subjects: binding.subjects.clone(),
            not_applicable: binding
                .not_applicable
                .iter()
                .map(|(rule, why)| (*rule, (*why).to_owned()))
                .collect(),
            plan: binding.plan.clone(),
            cells: binding.cells.clone(),
            matrix: binding
                .matrix
                .iter()
                .map(|(node, counts)| {
                    (
                        node.clone(),
                        counts.iter().map(|(c, n)| ((*c).to_owned(), *n)).collect(),
                    )
                })
                .collect(),
        }
    }

    /// Encode as the artifact payload.
    pub fn encode(&self) -> Vec<u8> {
        let findings: Vec<Value> = self
            .findings
            .iter()
            .map(|f| {
                json!({
                    "rule": f.rule,
                    "severity": f.severity,
                    "file": f.file,
                    "range": f.range,
                    "message": f.message,
                    "reason": f.reason.map(Reason::code),
                    "required": f.required,
                    "anchor": f.anchor,
                })
            })
            .collect();
        let doc = json!({
            "schema": SCHEMA,
            "bindings": self.bindings,
            "findings": findings,
            "subjects": self.subjects,
            "not_applicable": self.not_applicable,
            "cells": self.cells.iter().map(cell_json).collect::<Vec<_>>(),
            "matrix": self.matrix,
            "plan": {
                "fields": self.plan.fields,
                "edges": self.plan.edges,
                "obligations": self.plan.obligations,
            },
        });
        serde_json::to_vec(&doc).unwrap_or_else(|e| unreachable!("a JSON value encodes: {e}"))
    }

    /// Decode an artifact payload; `None` for any payload this build did not write.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let doc: Value = serde_json::from_slice(bytes).ok()?;
        if doc["schema"] != SCHEMA {
            return None;
        }
        // frob:ticket 01M48R04HAG82FJV1T77Z6YH8P
        // frob:ticket 01MA4SS904F5QZ6DRCWEV5XSD7
        // Binding also reports rules the model crate declares (PLAN041, SYS015); an id in neither table still fails the decode.
        let rule_of = |s: &str| {
            grimble_bind::rules::METAS
                .iter()
                .chain(grimble_model::rules::METAS)
                .map(|d| d.id)
                .find(|id| *id == s)
        };
        let mut findings = Vec::new();
        for f in doc["findings"].as_array()? {
            let range = match f["range"].as_array() {
                Some(r) => Some((
                    usize::try_from(r.first()?.as_u64()?).ok()?,
                    usize::try_from(r.get(1)?.as_u64()?).ok()?,
                )),
                None => None,
            };
            findings.push(BindFinding {
                rule: rule_of(f["rule"].as_str()?)?,
                severity: serde_json::from_value::<Severity>(f["severity"].clone()).ok()?,
                file: f["file"].as_str().map(str::to_owned),
                range,
                message: f["message"].as_str()?.to_owned(),
                reason: match f["reason"].as_str() {
                    Some(code) => Some(Reason::from_code(code)?),
                    None => None,
                },
                required: f["required"].as_bool()?,
                anchor: f["anchor"].as_str()?.to_owned(),
            });
        }
        let mut subjects = BTreeMap::new();
        for (rule, n) in doc["subjects"].as_object()? {
            subjects.insert(rule_of(rule)?, usize::try_from(n.as_u64()?).ok()?);
        }
        let mut not_applicable = BTreeMap::new();
        for (rule, why) in doc["not_applicable"].as_object()? {
            not_applicable.insert(rule_of(rule)?, why.as_str()?.to_owned());
        }
        let mut fields = BTreeMap::new();
        for (anchor, m) in doc["plan"]["fields"].as_object()? {
            fields.insert(anchor.clone(), m.as_object()?.clone());
        }
        let plan = PlanReport {
            fields,
            edges: doc["plan"]["edges"].as_array()?.clone(),
            obligations: doc["plan"]["obligations"].as_array()?.clone(),
        };
        Some(Self {
            bindings: doc["bindings"].as_array()?.clone(),
            findings,
            subjects,
            not_applicable,
            plan,
            cells: doc["cells"]
                .as_array()?
                .iter()
                .map(cell_from_json)
                .collect::<Option<Vec<_>>>()?,
            matrix: serde_json::from_value(doc["matrix"].clone()).ok()?,
        })
    }
}

/// The most bytes of the lock file folded into the digest; a larger file keys no cache entry at all.
const MAX_LOCK_BYTES: u64 = 16 * 1024 * 1024;

/// Fold a value no other call shares into `h`, so the key it belongs to never repeats.
fn fold_unique(h: &mut blake3::Hasher) {
    static NONCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    h.update(&std::process::id().to_le_bytes());
    let n = NONCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    h.update(&n.to_le_bytes());
}

/// Fold the lock file at `path` into `h`: its bytes, `absent` when it does not exist, and `unreadable` plus a
/// per-process nonce when it is a symlink, not a regular file, oversized or unreadable, so such a lock never
/// serves a cached summary (fail closed) and is never read past the cap.
fn hash_lock(h: &mut blake3::Hasher, path: &Path, cap: u64) {
    let linked = std::fs::symlink_metadata(path).is_ok_and(|m| m.is_symlink());
    let read = if linked {
        Err(std::io::Error::other("the lock file is a symbolic link"))
    } else {
        gob_fs::read_regular_capped(path, cap)
    };
    match read {
        Ok(Some(text)) => {
            h.update(text.as_bytes());
        }
        Ok(None) => {
            h.update(b"absent");
        }
        Err(_) => {
            h.update(b"unreadable");
            fold_unique(h);
        }
    }
}

/// Digest of everything binding reads: each walked file, the lock file, the `[grimble]` knobs and the frob ledger directory.
pub fn digest(root: &Path, entries: &[FileEntry], table: &GrimbleTable) -> String {
    let mut h = blake3::Hasher::new();
    for e in entries {
        h.update(e.path.as_bytes());
        h.update(b" ");
        h.update(e.digest.as_bytes());
    }
    h.update(b" lock ");
    hash_lock(&mut h, &root.join(gob_lock_name()), MAX_LOCK_BYTES);
    h.update(
        format!(
            "\0{:?}|{:?}|{}|{}|{}",
            table.models,
            table.modeled,
            table.rename_min_tokens,
            table.profile,
            crate::config::ledger_dir(root)
        )
        .as_bytes(),
    );
    // frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
    // A ticket-bounded accept lives while its ticket is open, and an `until=` ends with the day:
    // closing a ticket or a new day must not reuse a binding that still silences.
    h.update(b"\0tickets ");
    h.update(
        grimble_bind::tickets::Tickets::fingerprint(root, &crate::config::ledger_dir(root))
            .as_bytes(),
    );
    // frob:ticket 01MAP8ZKC0SYBHRRCYCEK7SKWA
    // The flow approval gate judges new flows against the base commit: a first commit moves it.
    h.update(b"\0base ");
    h.update(grimble_bind::flow_approval::base_fingerprint(root).as_bytes());
    h.update(b"\0today ");
    h.update(
        gob_time::Clock::today(&gob_time::SystemClock::pin())
            .to_string()
            .as_bytes(),
    );
    h.finalize().to_hex().to_string()
}

/// The lock file name of the product (`grimble.lock`).
fn gob_lock_name() -> String {
    format!("{PRODUCT}.lock")
}

/// The artifact key of the binding result for `digest` under cache `engine`, scoped to the SYS rule table.
pub fn key(digest: &str, engine: &str) -> ArtifactKey {
    // frob:ticket 01MA4SS904F5QZ6DRCWEV5XSD7
    key_over(
        digest,
        engine,
        &[grimble_bind::rules::METAS, grimble_model::rules::METAS],
    )
}

/// [`key`] over explicit rule `tables`, so a table change can be exercised without editing a rule.
fn key_over(digest: &str, engine: &str, tables: &[&[&gob_rules::RuleDef]]) -> ArtifactKey {
    let rules = crate::report_cache::rules_digest(tables);
    tracing::debug!(rules = %rules, "binding cache key");
    ArtifactKey {
        content_digest: digest.to_owned(),
        producer_identity: format!("grimble-bind/summary-v{SCHEMA}/rules-{rules}/{engine}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A rule definition at `version`, otherwise inert.
    const fn def(version: u32) -> gob_rules::RuleDef {
        gob_rules::RuleDef {
            id: "XXX001",
            version,
            ..gob_rules::RuleDef::POISONED
        }
    }

    // frob:tests crates/grimble-check/src/bind_cache.rs::key
    /// The binding summary misses the cache when the SYS rule table changes, and hits when it does not.
    #[test]
    fn binding_misses_when_its_rule_table_changes() {
        let (v1, v2) = (def(1), def(2));
        let a = key_over("d", "e", &[&[&v1]]);
        assert_eq!(a, key_over("d", "e", &[&[&v1]]));
        assert_ne!(a, key_over("d", "e", &[&[&v2]]));
        assert_ne!(a, key_over("d", "e", &[&[&v1, &v2]]));
        assert!(key("d", "e").producer_identity.contains("rules-"));
    }

    /// The lock digest of the file at `path` under `cap`.
    fn lock_digest(path: &Path, cap: u64) -> String {
        let mut h = blake3::Hasher::new();
        hash_lock(&mut h, path, cap);
        h.finalize().to_hex().to_string()
    }

    // frob:tests crates/grimble-check/src/bind_cache.rs::hash_lock
    /// A lock past the cap, or one that is not a regular file, never yields a repeatable key.
    #[test]
    fn an_oversized_or_irregular_lock_never_keys_a_cache_hit() {
        let dir = tempfile::tempdir().unwrap();
        let big = dir.path().join("big.lock");
        std::fs::write(&big, [b'x'; 64]).unwrap();
        assert_eq!(lock_digest(&big, 64), lock_digest(&big, 64));
        assert_ne!(lock_digest(&big, 63), lock_digest(&big, 63));
        assert_ne!(lock_digest(dir.path(), 64), lock_digest(dir.path(), 64));
    }

    // frob:tests crates/grimble-check/src/bind_cache.rs::hash_lock
    /// An absent lock keys the same every time, and differently from a present one.
    #[test]
    fn an_absent_lock_keys_stably() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("none.lock");
        assert_eq!(lock_digest(&missing, 8), lock_digest(&missing, 8));
        let present = dir.path().join("a.lock");
        std::fs::write(&present, "a").unwrap();
        assert_ne!(lock_digest(&missing, 8), lock_digest(&present, 8));
    }

    // frob:tests crates/grimble-check/src/bind_cache.rs::BindSummary.decode
    /// The matrix counts, `denied` included, survive an encode/decode round trip.
    #[test]
    fn matrix_counts_round_trip_through_the_payload() {
        let mut summary = BindSummary::default();
        summary.matrix.insert(
            "m.n".to_owned(),
            BTreeMap::from([("denied".to_owned(), 2), ("uses".to_owned(), 1)]),
        );
        let back = BindSummary::decode(&summary.encode()).expect("decodes");
        assert_eq!(back.matrix, summary.matrix);
    }

    // frob:tests crates/grimble-check/src/bind_cache.rs::BindSummary.decode
    /// An unresolved finding keeps its reason through the cache, so a warm run reports what a cold one did.
    #[test]
    fn a_finding_reason_round_trips_through_the_payload() {
        let mut summary = BindSummary::default();
        summary.findings.push(BindFinding::unresolved(
            "SYS013",
            Reason::UnresolvedEdge,
            "m",
            "a",
            None,
        ));
        let back = BindSummary::decode(&summary.encode()).expect("decodes");
        assert_eq!(back.findings, summary.findings);
    }

    // frob:ticket 01MA4SS904F5QZ6DRCWEV5XSD7
    // frob:tests crates/grimble-check/src/bind_cache.rs::BindSummary.decode
    /// Rules the model crate declares (PLAN041, SYS015) round-trip, so a model with waypoints is served from the cache; an undeclared rule id fails the decode.
    #[test]
    fn model_declared_rules_round_trip_and_an_unknown_rule_does_not() {
        let mut summary = BindSummary::default();
        summary.subjects.insert("PLAN041", 3);
        summary.subjects.insert("SYS015", 1);
        summary.findings.push(BindFinding::unresolved(
            "PLAN041",
            Reason::Vacuous,
            "m",
            "a",
            None,
        ));
        let back = BindSummary::decode(&summary.encode()).expect("decodes");
        assert_eq!(back, summary);
        let forged = String::from_utf8(summary.encode())
            .expect("utf8")
            .replace("SYS015", "NOPE999");
        assert!(BindSummary::decode(forged.as_bytes()).is_none());
    }
}
