//! The `gob.sibling/1` document (sibling-contract 3): what `grimble check --json` prints as `data`.
//!
//! [`sibling_document`] builds exactly the shape of `docs/schemas/sibling.json` from one
//! [`GrimbleRun`]. Fields grimble cannot fill yet are emitted in their schema-legal empty
//! form and listed in the crate docs: entity digests are null, `anchor`/`entity` on a finding are null because
//! `check_model` does not expose them, and `not_applicable_rules` lists only the SYS rules the model gives nothing to (CAP adds more).

use std::collections::{BTreeMap, HashSet};

use gob_check::sibling::{PacksField, SiblingInput, document};
use gob_rules::{Finding, Severity};
use serde_json::{Value, json};

use crate::GrimbleRun;
use crate::config::blake3_tagged;
use crate::fidelity::fidelity_json;

pub use gob_check::sibling::SCHEMA_VERSION;

/// Unresolved reason code of a finding: the required mark decides, else its typed reason, else `fidelity`.
fn reason_of(f: &Finding) -> Option<String> {
    use gob_rules::RequiredReason::{
        AnnotationRequired, Budget, EffectDenied, EvaluationFailed, PackUnavailable,
        SiblingMissing, ToolFailed, Trap, UnreadableFile, Untrusted, UntrustedInChange,
        ZeroSubjects,
    };
    (f.severity == Severity::Unresolved).then(|| match &f.required {
        Some(ZeroSubjects { .. }) => "vacuous".to_owned(),
        Some(AnnotationRequired { .. }) => "annotation-required".to_owned(),
        Some(SiblingMissing { .. }) => "incompatible".to_owned(),
        Some(ToolFailed { .. }) => "tool-failed".to_owned(),
        Some(UnreadableFile { .. }) => "unreadable-file".to_owned(),
        Some(EvaluationFailed { .. }) => "evaluation-failed".to_owned(),
        Some(
            Untrusted { .. }
            | UntrustedInChange { .. }
            | Budget { .. }
            | Trap { .. }
            | EffectDenied { .. }
            | PackUnavailable { .. },
        ) => "pack-unfinished".to_owned(),
        None => f
            .reason
            .as_ref()
            .and_then(grimble_bind::Reason::from_typed)
            .map_or("fidelity", grimble_bind::Reason::code)
            .to_owned(),
    })
}

// frob:ticket 01MAFY8J81GSF02B94AZ5XZ8EV
/// The `exceptions` array: every parsed exception with how many findings it parked this run.
pub fn exceptions_json(run: &GrimbleRun) -> Vec<Value> {
    let mut suppresses: BTreeMap<&str, usize> = BTreeMap::new();
    for id in run.parks.values() {
        *suppresses.entry(id.as_str()).or_default() += 1;
    }
    run.view
        .exceptions
        .iter()
        .map(|e| {
            json!({
                "id": e.id,
                "kind": e.kind,
                "rule": e.rule,
                "on": e.on,
                "file": e.file,
                "line": e.line,
                "because": e.because,
                "until": e.until,
                "ticket": e.ticket,
                "reason": e.reason,
                "exit_state": if e.ticket.is_some() { "unresolved_exit" } else { "evaluated" },
                "status": Value::Null,
                "suppresses": suppresses.get(e.id.as_str()).copied().unwrap_or(0),
            })
        })
        .collect()
}

/// The entity records of `run`, planning entities carrying their status, level and plan keys.
pub fn entities_json(run: &GrimbleRun) -> Vec<Value> {
    let mut entities = run.view.entities_json();
    for e in &mut entities {
        let Some(anchor) = e["anchor"].as_str() else {
            continue;
        };
        if let Some(fields) = run.plan.fields.get(anchor) {
            for (k, v) in fields {
                e[k.as_str()] = v.clone();
            }
        }
    }
    entities
}

// frob:ticket 01M9KTGD8N689709R0N16J3QAX
/// The `grimble graph show --json` payload of `run`: entities, bindings, flow and planning edges and obligations.
pub fn graph_document(run: &GrimbleRun) -> Value {
    let doc = sibling_document(run);
    let module = run
        .view
        .entities
        .first()
        .map(|e| e.module.clone())
        .unwrap_or_default();
    let mut out = json!({
        "schema_version": "grimble.graph/1",
        "product": crate::config::PRODUCT,
        "product_version": doc["product_version"],
        "compute_digest": doc["compute_digest"],
        "module": module,
        "entities": doc["entities"],
        "bindings": doc["bindings"],
        "edges": run.view.edges_json().into_iter().chain(run.plan.edges.iter().cloned()).collect::<Vec<_>>(),
    });
    if !run.plan.fields.is_empty() {
        out["obligations"] = Value::Array(run.plan.obligations.clone());
    }
    tracing::info!(
        entities = run.view.entities.len(),
        obligations = run.plan.obligations.len(),
        "graph document built"
    );
    out
}

/// The sibling document of `run` (the `data` of the check envelope).
pub fn sibling_document(run: &GrimbleRun) -> Value {
    let mut doc = sibling_document_base(run);
    if !run.weakened_by_config.is_empty()
        && let Some(obj) = doc.as_object_mut()
    {
        obj.insert(
            "weakened_by_config".to_owned(),
            serde_json::json!(run.weakened_by_config),
        );
    }
    doc
}

/// The sibling document of `run` before the config-weakening notice is added.
fn sibling_document_base(run: &GrimbleRun) -> Value {
    let key = |f: &Finding| crate::product::park_key(f, &run.report.files);
    let not_applicable: HashSet<String> = run.not_applicable.keys().cloned().collect();
    let na_list: Vec<String> = run.not_applicable.keys().cloned().collect();
    document(&SiblingInput {
        product: crate::config::PRODUCT,
        registry: crate::product::registry(),
        product_version: env!("CARGO_PKG_VERSION"),
        root: &run.root,
        report: &run.report,
        compute: &run.compute,
        ticket_scope: run.ticket_scope.as_deref(),
        base: run.base.as_deref(),
        elapsed_ms: run.elapsed_ms,
        fidelity: fidelity_json(&run.languages, &na_list),
        not_applicable: &not_applicable,
        reason: &reason_of,
        exception_of: &|f| run.parks.get(&key(f)).cloned().unwrap_or_default(),
        exceptions: exceptions_json(run),
        entities: entities_json(run),
        bindings: run.bindings.clone(),
        template_excuses: Some(run.view.template_excuses_json()),
        not_run: None,
        // Repository packs (atoms only) are the used packs; built-ins are not listed.
        packs: run.has_config.then(|| {
            let packs: Vec<serde_json::Value> = run
                .loaded_packs
                .iter()
                .map(|(name, version, digest)| {
                    serde_json::json!({"name": name, "version": version, "digest": digest})
                })
                .collect();
            let digest = blake3_tagged(
                serde_json::Value::Array(packs.clone())
                    .to_string()
                    .as_bytes(),
            );
            PacksField { packs, digest }
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gob_rules::RequiredReason;

    // frob:ticket 01M42RRWWFPJETRP299YFN5XCF
    // frob:tests crates/grimble-check/src/sibling.rs::reason_of
    #[test]
    fn an_unreadable_file_reports_the_unreadable_file_reason_not_vacuous() {
        let id = "READ001".parse().expect("rule id");
        let f = Finding::new(id, Severity::Unresolved, None, "x".to_owned(), "a.md").with_required(
            RequiredReason::UnreadableFile {
                path: "a.md".to_owned(),
            },
        );
        assert_eq!(reason_of(&f).as_deref(), Some("unreadable-file"));
    }
}
