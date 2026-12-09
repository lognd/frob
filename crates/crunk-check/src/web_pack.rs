//! Runs the `crunk-web` pack's GRL rules (A11Y101-103, SEO, LAUNCH, WEBPERF) over the walked
//! markup and stylesheets when `[packs] crunk_web = true`. Each file becomes one gob-ir model
//! (`gob_symbols::model_of_source_at`), each compiled plan executes over it, and every fired
//! finding is anchored at its node. The pack is opt-in; with the switch off this module does
//! nothing and `--only` naming one of its rules is refused with the remedy (see [`refusal`]).

// frob:ticket 01M963JYKB76RNZQQGJC8B7T1C

use gob_check::{External, Snapshot};
use gob_plan::exec::Input;
use gob_plan::exec::message::render_message;
use gob_plan::exec::outcome::{Kind, outcomes};
use gob_plan::exec::relations::Relations;
use gob_plan::plan::{Langs, Plan};
use gob_rules::{Finding, RuleId, Severity};
use gob_text::{FileInterner, Span};

use crate::Crunk;
use crate::packs;

/// The largest file (bytes) the pack folds to a model; bigger ones are reported as not analyzed
/// rather than risking unbounded parse time and memory.
pub const MAX_PACK_FILE_BYTES: usize = 1 << 20;

/// The GRL language word a walked file is judged under, or `None` when no pack rule reads it.
fn pack_lang(tag: &str) -> Option<&'static str> {
    match tag {
        "html" => Some("html"),
        "css" => Some("css"),
        "ts" | "tsx" | "js" | "jsx" => Some("typescript"),
        _ => None,
    }
}

// frob:ticket 01M9BTVBHG70DQPF352AKXS2N8
/// Whether the scene rules (CRAFT009, CONTENT, SCENE) already judge `path`: an authored
/// `*.scene.html` is a mockup they own, so the page-markup pack leaves it alone rather than
/// reporting the same element a second time (A11Y101 beside CRAFT009's missing-alt).
fn owned_by_scene_rules(path: &str) -> bool {
    crunk_ingest::scene::is_scene_doc_path(path)
}

/// Whether `plan` reads files of GRL language `lang`.
fn reads(plan: &Plan, lang: &str) -> bool {
    let p = plan.parts();
    match &p.langs {
        Langs::Any => true,
        Langs::Nothing => false,
        Langs::Only(ids) => ids.iter().any(|&i| p.strings[i as usize] == lang),
    }
}

/// The findings of `plans` over one file's text.
fn judge(plans: &[&Plan], path: &str, text: &str, files: &mut FileInterner) -> Vec<Finding> {
    let Ok(model) = gob_symbols::model_of_source_at(path, text) else {
        tracing::warn!(path, "crunk-web: file does not fold to a model; not judged");
        return Vec::new();
    };
    let Ok(source) = gob_text::SourceText::new(text.to_owned()) else {
        tracing::warn!(path, "crunk-web: file too large; not judged");
        return Vec::new();
    };
    let input = Input {
        model: &model,
        source: Some(&source),
    };
    let mut out = Vec::new();
    for plan in plans {
        let outcome = match outcomes(plan, &input, &Relations::new()) {
            Ok(o) => o,
            Err(err) => {
                tracing::warn!(path, rule = plan.rule(), %err, "crunk-web rule did not run");
                continue;
            }
        };
        let Ok(id) = plan.rule().parse::<RuleId>() else {
            continue;
        };
        for f in outcome.findings.iter().filter(|f| f.kind == Kind::Fire) {
            let Some(span) = f
                .subject
                .and_then(|n| model.term().node(n).location().span())
            else {
                continue;
            };
            let message = render_message(plan, &input, f);
            tracing::debug!(rule = plan.rule(), path, "crunk-web rule fired");
            out.push(Finding::new(
                id.clone(),
                Severity::Error,
                Some(Span::new(files.intern(path), span.range)),
                message,
                path,
            ));
        }
    }
    out
}

// frob:ticket 01M9BTVBHG70DQPF352AKXS2N8
/// The pack's external stage: its findings, and its rule ids for `--only` validation.
pub fn external(snap: &Snapshot<Crunk>, files: &mut FileInterner) -> External {
    let mut ext = External::default();
    if !snap.inputs.spec.as_ref().is_some_and(|s| s.packs.crunk_web) {
        return ext;
    }
    let plans = match packs::plans() {
        Ok(p) => p,
        Err(err) => {
            ext.warnings.push(format!(
                "crunk-web pack does not build, its rules did not run: {err}"
            ));
            return ext;
        }
    };
    ext.rule_ids = plans.iter().map(|p| p.rule().to_owned()).collect();
    let mut judged = 0usize;
    for entry in &snap.core.entries {
        let Some(lang) = pack_lang(entry.language.tag()) else {
            continue;
        };
        if owned_by_scene_rules(&entry.path) {
            tracing::debug!(path = %entry.path, "crunk-web: scene document left to the scene rules");
            continue;
        }
        let applicable: Vec<&Plan> = plans.iter().filter(|p| reads(p, lang)).collect();
        let Ok(text) = snap.core.text(&entry.path) else {
            continue;
        };
        if text.len() > MAX_PACK_FILE_BYTES {
            ext.warnings.push(format!(
                "not analyzed: {} is {} bytes, over the {MAX_PACK_FILE_BYTES}-byte crunk-web limit; split the file or exclude it",
                entry.path,
                text.len()
            ));
            continue;
        }
        judged += 1;
        ext.findings
            .extend(judge(&applicable, &entry.path, &text, files));
    }
    tracing::info!(
        files = judged,
        findings = ext.findings.len(),
        "crunk-web pack ran"
    );
    ext
}

/// Why `name` (upper-case) cannot be selected with `--only`, or `None` when it is fine.
///
/// A rule or family of the pack while the pack is off is refused with the switch to turn on;
/// any other name is checked by the caller against the product's own rules.
pub fn refusal(name: &str, pack_on: bool) -> Option<String> {
    if pack_on {
        return None;
    }
    let hit = packs::rule_ids()
        .iter()
        .any(|id| id.starts_with(name) || packs::family_of(id) == name);
    hit.then(|| {
        format!(
            "`{name}` selects rules of the crunk-web pack, which is off: set `[packs] crunk_web = true` in crunk.toml"
        )
    })
}
