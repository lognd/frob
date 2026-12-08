//! Runs the embedded `grimble-websec` pack's GRL rules over the walked files when
//! `grimble.toml` lists `grimble-websec` under `[packs] enabled`.
//!
//! Each file of a rule's `lang` becomes one gob-ir model (`gob_symbols::model_of_source_at`), each
//! compiled plan executes over it, and every fired finding is anchored at its node with the
//! rule's declared severity (GRL has one, `error`). A rule scoped to one language that meets a
//! file of another project language (rust, python, typescript, javascript, csharp) has no adapter
//! there, so it reports one Unresolved per rule and language, never a silent clean.
//! The pack is opt-in; with it off this module does nothing.

// frob:ticket 01M99T2VGWB685GGBF3FC71CX0

use std::collections::BTreeMap;

use gob_check::{External, Snapshot};
use gob_plan::exec::Input;
use gob_plan::exec::message::render_message;
use gob_plan::exec::outcome::{Kind, outcomes};
use gob_plan::exec::relations::Relations;
use gob_plan::plan::{Langs, Plan};
use gob_rules::{Finding, RuleId, Severity, UnresolvedReason};
use gob_text::{FileId, FileInterner, Span, TextRange};

use crate::Grimble;
use crate::config::PacksTable;
use crate::websec_pack;

/// The largest file (bytes) the pack folds to a model; bigger ones are reported as not analyzed.
pub const MAX_PACK_FILE_BYTES: usize = 1 << 20;

/// The reason code of the per-language Unresolved.
pub const NO_ADAPTER: &str = "no-adapter";

/// The project language a path is written in, from its extension; `None` for any other file.
// frob:ticket 01M99T2VGWB685GGBF3FC71CX0
fn project_lang(path: &str) -> Option<&'static str> {
    let ext = path.rsplit_once('.')?.1.to_ascii_lowercase();
    match ext.as_str() {
        "rs" => Some("rust"),
        "py" => Some("python"),
        "ts" | "tsx" => Some("typescript"),
        "js" | "jsx" | "mjs" | "cjs" => Some("javascript"),
        "cs" => Some("csharp"),
        _ => None,
    }
}

/// The language words `plan` is scoped to, or `None` when it is not scoped to named languages.
// frob:ticket 01M99T2VGWB685GGBF3FC71CX0
fn scoped_langs(plan: &Plan) -> Option<Vec<&str>> {
    let p = plan.parts();
    match &p.langs {
        Langs::Only(ids) => Some(
            ids.iter()
                .map(|&i| p.strings[i as usize].as_str())
                .collect(),
        ),
        Langs::Any | Langs::Nothing => None,
    }
}

/// Whether `plan` reads files of GRL language `lang`: a `lang *` rule reads every language.
// frob:ticket 01M99T2VGWB685GGBF3FC71CX0
// frob:ticket 01M9BTVAA4YFN5S2XWYNGP7R16
fn reads(plan: &Plan, lang: &str) -> bool {
    match &plan.parts().langs {
        Langs::Any => true,
        Langs::Nothing => false,
        Langs::Only(_) => scoped_langs(plan).is_some_and(|l| l.contains(&lang)),
    }
}

/// One folded file: its model and its text, ready for plans to run over.
struct Folded {
    model: gob_ir::Model,
    source: gob_text::SourceText,
}

/// Fold one file to a model and an indexed text; the reason (logged) when it cannot be judged.
// frob:ticket 01M99T2VGWB685GGBF3FC71CX0
// frob:ticket 01M9B9QV597XT3NT4BD9GSE3V7
fn fold(path: &str, text: &str) -> Result<Folded, String> {
    let model = gob_symbols::model_of_source_checked(path, text).map_err(|err| {
        tracing::warn!(path, %err, "grimble-websec: file does not fold to a model; not judged");
        err.to_string()
    })?;
    let source = gob_text::SourceText::new(text.to_owned()).map_err(|err| err.to_string())?;
    Ok(Folded { model, source })
}

/// The Unresolved finding of `plan` for a file that could not be parsed: it was not judged, so the
/// absence of a finding there is not a clean result.
// frob:ticket 01M9B9QV597XT3NT4BD9GSE3V7
fn parse_failed(plan: &Plan, (path, file): (&str, FileId), why: &str) -> Option<Finding> {
    let id = plan.rule().parse::<RuleId>().ok()?;
    let message = format!(
        "{} cannot judge {path}: {why}, so the absence of a finding there is not a clean result",
        plan.rule()
    );
    Some(
        Finding::new(
            id,
            Severity::Unresolved,
            Some(Span::new(file, TextRange::default())),
            message,
            &format!("{path}:parse-failed"),
        )
        .with_reason(UnresolvedReason::ParseFailed),
    )
}

/// The fired findings of one plan over a folded file, each anchored at its node.
// frob:ticket 01M99T2VGWB685GGBF3FC71CX0
fn fired(plan: &Plan, file: &Folded, path: &str, files: &mut FileInterner) -> Vec<Finding> {
    let input = Input {
        model: &file.model,
        source: Some(&file.source),
    };
    let Ok(id) = plan.rule().parse::<RuleId>() else {
        return Vec::new();
    };
    let found = match outcomes(plan, &input, &Relations::new()) {
        Ok(o) => o.findings,
        Err(err) => {
            tracing::warn!(path, rule = plan.rule(), %err, "grimble-websec rule did not run");
            return Vec::new();
        }
    };
    let interned = files.intern(path);
    found
        .iter()
        .filter(|f| f.kind == Kind::Fire)
        .filter_map(|f| {
            let span = file.model.term().node(f.subject?).location().span()?.range;
            let message = render_message(plan, &input, f);
            Some(Finding::new(
                id.clone(),
                Severity::Error,
                Some(Span::new(interned, span)),
                message,
                path,
            ))
        })
        .collect()
}

/// The fired findings of `plans` over one file's text.
// frob:ticket 01M9B9QV597XT3NT4BD9GSE3V7
// frob:ticket 01M99T2VGWB685GGBF3FC71CX0
fn judge(plans: &[&Plan], path: &str, text: &str, files: &mut FileInterner) -> Vec<Finding> {
    let file = match fold(path, text) {
        Ok(file) => file,
        Err(why) => {
            return plans
                .iter()
                .filter_map(|plan| parse_failed(plan, (path, files.intern(path)), &why))
                .collect();
        }
    };
    plans
        .iter()
        .flat_map(|plan| fired(plan, &file, path, files))
        .collect()
}

/// The Unresolved finding for a rule scoped away from a project language it met `files` files in.
// frob:ticket 01M99T2VGWB685GGBF3FC71CX0
fn no_adapter(plan: &Plan, lang: &str, files: usize) -> Option<Finding> {
    let id = plan.rule().parse::<RuleId>().ok()?;
    let scope = scoped_langs(plan)?.join(", ");
    let message = format!(
        "{} reads {scope} files only and has no adapter for {lang}: {files} {lang} file(s) were not judged, so the absence of a finding there is not a clean result",
        plan.rule()
    );
    Some(
        Finding::new(
            id,
            Severity::Unresolved,
            None,
            message,
            &format!("{}:{lang}", plan.rule()),
        )
        .with_reason(UnresolvedReason::from_code(NO_ADAPTER)),
    )
}

/// One Unresolved per scoped rule and per project language it does not read that the walk met.
// frob:ticket 01M99T2VGWB685GGBF3FC71CX0
fn unresolved(plans: &[Plan], met: &BTreeMap<&'static str, usize>) -> Vec<Finding> {
    let mut out = Vec::new();
    for plan in plans {
        for (lang, files) in met {
            if scoped_langs(plan).is_some() && !reads(plan, lang) {
                out.extend(no_adapter(plan, lang, *files));
            }
        }
    }
    out
}

/// Whether `grimble.toml` enables the pack.
// frob:ticket 01M99T2VGWB685GGBF3FC71CX0
fn enabled(root: &std::path::Path) -> bool {
    PacksTable::load(root).is_ok_and(|t| t.enabled.iter().any(|id| id == websec_pack::NAME))
}

/// The pack's external stage: its findings and rule ids (empty when the pack is not enabled).
// frob:ticket 01M99T2VGWB685GGBF3FC71CX0
pub fn external(snap: &Snapshot<Grimble>, files: &mut FileInterner) -> External {
    if !enabled(&snap.core.root) {
        return External::default();
    }
    match websec_pack::plans() {
        Ok(plans) => run_plans(snap, &plans, (websec_pack::NAME, true), files),
        Err(err) => External {
            warnings: vec![format!(
                "grimble-websec pack does not build, its rules did not run: {err}"
            )],
            ..External::default()
        },
    }
}

/// Runs `plans` over every walked file of a project language: findings, rule ids and warnings.
///
/// `(label, report_unread)`: `label` names the source in warnings; with `report_unread` a rule
/// scoped to one language reports an Unresolved for every other project language it met.
// frob:ticket 01M9BTVAA4YFN5S2XWYNGP7R16
pub(crate) fn run_plans(
    snap: &Snapshot<Grimble>,
    plans: &[Plan],
    (label, report_unread): (&str, bool),
    files: &mut FileInterner,
) -> External {
    let mut ext = External {
        rule_ids: plans.iter().map(|p| p.rule().to_owned()).collect(),
        ..External::default()
    };
    let mut met: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut judged = 0usize;
    for entry in &snap.core.entries {
        let Some(lang) = project_lang(&entry.path) else {
            continue;
        };
        *met.entry(lang).or_default() += 1;
        let applicable: Vec<&Plan> = plans.iter().filter(|p| reads(p, lang)).collect();
        if applicable.is_empty() {
            continue;
        }
        let Ok(text) = snap.core.text(&entry.path) else {
            continue;
        };
        if text.len() > MAX_PACK_FILE_BYTES {
            ext.warnings.push(format!(
                "not analyzed: {} is {} bytes, over the {MAX_PACK_FILE_BYTES}-byte {label} limit; split the file or exclude it",
                entry.path,
                text.len()
            ));
            continue;
        }
        judged += 1;
        ext.findings
            .extend(judge(&applicable, &entry.path, &text, files));
    }
    if report_unread {
        ext.findings.extend(unresolved(plans, &met));
    }
    tracing::info!(
        label,
        files = judged,
        findings = ext.findings.len(),
        "GRL rules ran"
    );
    ext
}
