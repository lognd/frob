//! The `gob.sibling/1` document (sibling-contract 3): what `crunk check --json` prints as `data`.

use std::collections::HashSet;

use gob_check::sibling::{SiblingInput, document, fidelity_reason};
use gob_rules::{Registry, Scope};
use serde_json::Value;

use crate::{CrunkRun, PRODUCT};

pub use gob_check::sibling::SCHEMA_VERSION;

// frob:ticket 01M9G9VBB0Z96XR4RVR136S37B
/// The per-file rules no file of this run reached (GX014 in a repository with no C# or prefab).
///
/// A file rule with zero examined subjects and no finding cannot apply to the repository's
/// files, so it is left out of the `rules` array rather than reported as a framework bug.
fn inapplicable_rules(run: &CrunkRun) -> HashSet<String> {
    let registry = Registry::global();
    let found = |rule: &str| run.report.findings.iter().any(|f| f.rule.as_str() == rule);
    run.report
        .subjects_examined
        .iter()
        .filter(|(rule, n)| {
            **n == 0 && !found(rule) && registry.by_id(rule).is_some_and(|m| m.scope == Scope::File)
        })
        .map(|(rule, _)| rule.clone())
        .collect()
}

/// The sibling document of `run` (the `data` of the check envelope).
pub fn sibling_document(run: &CrunkRun) -> Value {
    // frob:ticket 01M5XCXV02ZVYV71DFY08R5Y3H
    document(&SiblingInput {
        product: PRODUCT,
        registry: gob_rules::Registry::global(),
        product_version: env!("CARGO_PKG_VERSION"),
        root: &run.root,
        report: &run.report,
        compute: &run.compute,
        ticket_scope: run.ticket_scope.as_deref(),
        base: run.base.as_deref(),
        elapsed_ms: run.elapsed_ms,
        fidelity: Vec::new(),
        not_applicable: &inapplicable_rules(run),
        reason: &fidelity_reason,
        exception_of: &|_| String::new(),
        exceptions: Vec::new(),
        entities: Vec::new(),
        bindings: Vec::new(),
        packs: None,
        template_excuses: None,
        not_run: Some(crate::tier::section(run.tier, &run.not_run)),
    })
}
