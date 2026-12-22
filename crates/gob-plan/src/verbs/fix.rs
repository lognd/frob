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
    /// How many fix rounds ran (1 for a single [`fix_source`] pass).
    pub rounds: usize,
    /// True when the fixes were still changing the text after the last bounded round.
    pub stalled: bool,
}

/// The most fix rounds `rule fix` runs before it reports `fix-stalled`.
pub const MAX_FIX_ROUNDS: usize = 3;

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
        rounds: 1,
        stalled: false,
    })
}

// frob:ticket 01MAEVA2CFMCDT6XF6RHG03QJ7
/// Fold one more round's result into the running total.
fn merge_round(total: FixResult, round: FixResult, original: &str) -> FixResult {
    FixResult {
        changed: round.text != original,
        applied: total.applied + round.applied,
        rejected: total.rejected + round.rejected,
        note: round.note.or(total.note),
        text: round.text,
        rounds: total.rounds + 1,
        ..total
    }
}

// frob:ticket 01MAEVA2CFMCDT6XF6RHG03QJ7
/// The note naming a stalled fix loop and what to run next.
fn stalled_note(id: &str, rounds: usize) -> String {
    format!(
        "fix-stalled: `{id}` fixes were still changing the file after {rounds} rounds; review the diff and run `frob rule test {id}` to check the rule's `fix` clauses converge"
    )
}

// frob:ticket 01MAEVA2CFMCDT6XF6RHG03QJ7
/// Apply rule `id`'s machine fixes repeatedly, at most [`MAX_FIX_ROUNDS`] rounds, until a round
/// changes nothing. When the last round still changed the text and another pass would too, the
/// result is `stalled` and `note` starts with `fix-stalled`.
///
/// # Errors
/// [`FixVerbError`] as for [`fix_source`].
pub fn fix_rounds(
    rule_path: &str,
    rule_src: &str,
    id: &str,
    lang: &str,
    text: &str,
) -> Result<FixResult, FixVerbError> {
    let mut total = fix_source(rule_path, rule_src, id, lang, text)?;
    while total.changed && total.rounds < MAX_FIX_ROUNDS {
        let round = fix_source(rule_path, rule_src, id, lang, &total.text)?;
        if !round.changed {
            break;
        }
        total = merge_round(total, round, text);
    }
    if total.changed && total.rounds >= MAX_FIX_ROUNDS {
        let probe = fix_source(rule_path, rule_src, id, lang, &total.text)?;
        if probe.changed {
            total.stalled = true;
            total.note = Some(stalled_note(id, total.rounds));
        }
    }
    Ok(total)
}
