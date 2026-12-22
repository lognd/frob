//! `rule fix`: apply one rule's machine fixes to one source file as a batch of span rewrites.

// frob:ticket 01MADYTJKVFXH33RCN8T2D1028

use crate::exec::Input;
use crate::exec::fix::FixError;
use crate::exec::fix_batch::apply_machine_fixes;
use crate::exec::outcome::outcomes;
use crate::exec::relations::Relations;
use crate::lower::lower_rule;
use crate::plan::Provenance;

use super::parse_clean;

/// Why a `rule fix` request could not be answered.
#[derive(Debug, thiserror::Error)]
pub enum FixVerbError {
    /// The rule file has syntax errors.
    #[error("the rule file does not parse; run `rule check` first")]
    Parse,
    /// The file defines no rule with this id.
    #[error("no rule `{0}` in the rule file")]
    NoRule(String),
    /// The rule does not lower, or the executor refuses it.
    #[error("{0}; run `rule check` on the rule file")]
    Rule(String),
    /// The target source could not be folded into a model.
    #[error("cannot build the model of the target: {0}")]
    Model(String),
    /// A fix of a firing binding could not be rendered.
    #[error("{0}; run `rule check` and look at the rule's `fix` clauses")]
    Render(#[from] FixError),
}

/// What applying a rule's machine fixes to one source produced.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, schemars::JsonSchema)]
pub struct FixResult {
    /// The rule id.
    pub rule: String,
    /// The source after the accepted edits (equal to the input when nothing applied).
    pub text: String,
    /// Whether `text` differs from the input.
    pub changed: bool,
    /// How many edits were applied.
    pub applied: usize,
    /// How many edits were refused for overlapping an accepted one.
    pub rejected: usize,
    /// What to run next, when edits were refused.
    pub note: Option<String>,
}

/// Apply the machine fixes of rule `id` (in `rule_src`) to `text` written in `lang`.
///
/// # Errors
/// [`FixVerbError`] when the rule file does not parse or lacks `id`, the rule does not run, the
/// target cannot be modelled, or a fix cannot be rendered.
pub fn fix_source(
    rule_path: &str,
    rule_src: &str,
    id: &str,
    lang: &str,
    text: &str,
) -> Result<FixResult, FixVerbError> {
    let file = parse_clean(rule_path, rule_src).ok_or(FixVerbError::Parse)?;
    let rule = file
        .rules
        .iter()
        .find(|r| r.id.text == id)
        .ok_or_else(|| FixVerbError::NoRule(id.to_owned()))?;
    let plan = lower_rule(rule, Provenance::Std).map_err(|e| FixVerbError::Rule(e.to_string()))?;
    let model =
        gob_symbols::model_of_source(lang, text).map_err(|e| FixVerbError::Model(e.to_string()))?;
    let source = gob_text::SourceText::new(text.to_owned())
        .map_err(|e| FixVerbError::Model(format!("{e:?}")))?;
    let input = Input {
        model: &model,
        source: Some(&source),
    };
    let out = outcomes(&plan, &input, &Relations::new())
        .map_err(|e| FixVerbError::Rule(e.to_string()))?;
    let batch = apply_machine_fixes(&plan, &input, &out, text)?;
    tracing::debug!(rule = id, applied = batch.applied, "rule fix");
    Ok(FixResult {
        rule: id.to_owned(),
        changed: batch.text != text,
        applied: batch.applied,
        rejected: batch.rejected.len(),
        note: batch.rejection_note(),
        text: batch.text,
    })
}
