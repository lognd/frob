//! Running one example: lower the rule, build the example's model, execute, judge.

// frob:ticket 01M4M99GMQDG93W4X05A4HFP5X
// frob:ticket 01M4XJMM949EHC6X13TYJPYE5V
// frob:ticket 01MADYTJKVFXH33RCN8T2D1028
use super::judge::{ExampleResult, judge, judge_fixed};
use super::markers::{Actual, Expected, Level, Mark, expect_line, parse_markers};
use super::side::{SideInputs, add_cells, side_data};
use crate::catalog::lang_of;
use crate::exec::fix::FixError;
use crate::exec::fix_batch::{FixBatch, apply_machine_fixes};
use crate::exec::outcome::{Finding, Outcomes};
use crate::exec::outcome::{Kind, outcomes};
use crate::exec::relations::{CELLS, Relations, SideTable, row_kind_table};
use crate::exec::{Datum, Scalar};
use crate::exec::{ExecError, Input};
use crate::grl::ast::{Example, ExampleBody, ExpectKind, HeaderKind, InputKind, LangSet, Rule};
use crate::lower::{LowerError, lower_rule};
use crate::plan::{Langs, Op, Plan, Provenance};
use crate::workspace::{self, WorkspaceFile};

/// The line reported for a finding whose subject is not a node of the example source.
const NO_LINE: u32 = 0;

/// The language an empty model is built in when an example names none.
const EMPTY_MODEL_LANG: &str = "markdown";

/// Why an example could not be run at all (as opposed to failing with GRL016).
#[derive(Debug, thiserror::Error)]
pub enum RunError {
    /// The rule does not lower to a plan.
    #[error(transparent)]
    Lower(#[from] LowerError),
    /// The executor refused the plan.
    #[error(transparent)]
    Exec(#[from] ExecError),
    /// The example's source could not be folded into a model.
    #[error("cannot build the example model: {0}")]
    Model(String),
    /// The example uses an input this runner does not execute yet.
    #[error("example input `{0}` is not supported by the runner yet")]
    Unsupported(&'static str),
    /// The example names no language and the rule is not language-less (`lang -`).
    #[error("the example has no language and the rule does not name exactly one")]
    NoLanguage,
    /// A fix of a firing binding could not be rendered.
    #[error(
        "cannot render the fix for the `fixed` block: {0}; run `frob rule check` on the rule file and check its `fix` clauses"
    )]
    Fix(#[from] FixError),
    /// The example text is too large to index.
    #[error("example text is too large")]
    TooLarge,
}

/// The language of an example: its own `lang`, else the rule's single `lang` header; `None` for
/// a language-less rule (`lang -`) whose example names none.
fn language(rule: &Rule, example: &Example, plan: &Plan) -> Result<Option<String>, RunError> {
    if let Some(w) = &example.lang {
        return Ok(Some(w.text.clone()));
    }
    let single = rule.headers.iter().find_map(|h| match &h.node {
        HeaderKind::Lang(LangSet::One(w)) => Some(w.text.clone()),
        _ => None,
    });
    match single {
        Some(l) => Ok(Some(l)),
        None if matches!(plan.parts().langs, Langs::Nothing) => Ok(None),
        None => Err(RunError::NoLanguage),
    }
}

/// The edge relations the plan names, built from the example model.
fn edges(plan: &Plan, model: &gob_ir::Model) -> Relations {
    let p = plan.parts();
    let mut rel = Relations::new();
    let ctx = gob_ir::eval::Ctx::new(model);
    let mut named: Vec<&str> = p
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::Verb { verb, .. } => Some(*verb),
            Op::Reaches { via, .. } => Some(*via),
            _ => None,
        })
        .map(|id| p.strings[id as usize].as_str())
        .collect();
    named.sort_unstable();
    named.dedup();
    for name in named {
        match name {
            "calls" => rel = rel.with_edges(name, ctx.rel_calls()),
            "resolves to" => rel = rel.with_edges(name, super::resolves::resolves_relation(model)),
            // `frob:tests` links join files; one example source has none.
            "tests" => rel = rel.with_edges(name, gob_ir::eval::Relation::new()),
            other => tracing::debug!(edge = other, "no example edge relation for this word"),
        }
    }
    rel
}

fn severity(rule: &Rule) -> Level {
    let _ = rule;
    Level::Error
}

/// The source line of a finding whose subject is a row of the `cell` table: the line the cell's
/// call sits on.
///
/// frob:ticket 01M5ETB7SWJPH7EVK97WHEVEHY
fn cell_line(plan: &Plan, out: &Outcomes, f: &Finding, cells: Option<&SideTable>) -> Option<u32> {
    let p = plan.parts();
    let var = p.reports.get(f.report)?.subject;
    let row = out.rows.get(f.row)?.side_row(var)?;
    let word = p.strings.get(usize::try_from(row.table).ok()?)?;
    if row_kind_table(word) != Some(CELLS) {
        return None;
    }
    match cells?.cell(row.index, "line") {
        Datum::Known(Scalar::Int(l)) => u32::try_from(l).ok(),
        _ => None,
    }
}

/// An example's files as `(path, text)` (a bare source has no path), the sub-block expectations
/// and the side inputs.
type Inputs = (Vec<(Option<String>, String)>, Vec<Expected>, SideInputs);

/// The example's source text and the expectations written in sub-blocks.
fn inputs(example: &Example) -> Result<Inputs, RunError> {
    match &example.body {
        ExampleBody::Source(b) => Ok((
            vec![(None, b.value.clone())],
            Vec::new(),
            SideInputs::default(),
        )),
        ExampleBody::Inputs(items) => {
            let (mut files, mut expected) = (Vec::new(), Vec::new());
            let mut side = SideInputs::default();
            for i in items {
                match &i.node {
                    InputKind::File { path: p, text: t } => {
                        files.push((Some(p.value.clone()), t.value.clone()));
                    }
                    InputKind::Expect(s) => expected.extend(expect_line(&s.value)),
                    InputKind::Config(b) => side.config = Some(b.value.clone()),
                    InputKind::Model(b) => side.model = Some(b.value.clone()),
                    InputKind::Diff(v) => {
                        side.diff = Some(v.iter().map(|p| p.value.clone()).collect());
                    }
                    InputKind::Lease(v) => {
                        side.lease = Some(v.iter().map(|p| p.value.clone()).collect());
                    }
                    // Read by `fixed_text`; it is judged after the run, not an input to it.
                    InputKind::Fixed(_) => {}
                }
            }
            if files.is_empty() && side == SideInputs::default() {
                return Err(RunError::Unsupported("no file"));
            }
            Ok((files, expected, side))
        }
    }
}

/// The post-fix source an example's `fixed` block expects, when it has one.
// frob:ticket 01MADYTJKVFXH33RCN8T2D1028
fn fixed_text(example: &Example, files: usize) -> Result<Option<&str>, RunError> {
    let ExampleBody::Inputs(items) = &example.body else {
        return Ok(None);
    };
    let text = items.iter().find_map(|i| match &i.node {
        InputKind::Fixed(b) => Some(b.value.as_str()),
        _ => None,
    });
    match text {
        Some(_) if files != 1 => Err(RunError::Unsupported(
            "fixed with other than one file; give the example exactly one `file`",
        )),
        t => Ok(t),
    }
}

/// Judge a `fixed` block against the machine fixes applied to the example's single file.
///
/// The fixes of every firing binding form one batch; edits that overlap are refused and named in
/// the failure, so the author knows to split the example (spec section 5.2 rule 2).
// frob:ticket 01MADYTJKVFXH33RCN8T2D1028
fn judge_fixes(expected: &str, batch: &FixBatch) -> ExampleResult {
    let mut r = judge_fixed(expected, &batch.text);
    if let Some(note) = batch.rejection_note() {
        r.passed = false;
        r.code = Some(super::judge::GRL016);
        r.message = format!("{}; {note}", r.message);
    }
    r
}

/// Run one example of `rule` and judge it: pass, or GRL016 with the expected-versus-actual diff.
///
/// # Errors
/// [`RunError`] when the rule does not lower, the executor refuses the plan, or the example uses
/// an input the runner does not execute yet. A wrong outcome is not an error; it is a failed
/// [`ExampleResult`].
pub fn run_example(rule: &Rule, example: &Example) -> Result<ExampleResult, RunError> {
    let plan = lower_rule(rule, Provenance::Std)?;
    let lang = language(rule, example, &plan)?;
    let (files, mut expected, side) = inputs(example)?;
    let has_file = !files.is_empty();
    let file_path = files.first().and_then(|(p, _)| p.clone());
    let mut text = files.first().map(|(_, t)| t.clone()).unwrap_or_default();
    if let Some(l) = &lang {
        // Markers are per file, and so are their line numbers.
        for (_, t) in &files {
            expected.extend(parse_markers(l, t));
        }
    }
    let lacks_capability = lang
        .as_deref()
        .and_then(lang_of)
        .is_some_and(|l| lacks_needed_capability(rule, l));
    let not_applicable = lacks_capability
        || match (&plan.parts().langs, &lang) {
            // A language the capability matrix does not model has no adapter: its source folds to one
            // opaque node, so a universal rule has nothing to say about it.
            (Langs::Any, Some(l)) => lang_of(l).is_none(),
            (Langs::Any | Langs::Nothing, None) => false,
            (Langs::Nothing, Some(_)) => true,
            (Langs::Only(ids), Some(l)) => {
                !ids.iter().any(|&i| plan.parts().strings[i as usize] == *l)
            }
            (Langs::Only(_), None) => return Err(RunError::NoLanguage),
        };
    let fixed = fixed_text(example, files.len())?;
    let mut batch: Option<FixBatch> = None;
    let mut actual: Vec<Actual> = Vec::new();
    if !not_applicable {
        let model_lang = lang.as_deref().unwrap_or(EMPTY_MODEL_LANG);
        // Several files graft into one workspace model; findings map back to a file-local line.
        let workspace = if files.len() > 1 && lang.is_some() {
            let named: Vec<WorkspaceFile> = files
                .iter()
                .map(|(p, t)| WorkspaceFile::new(p.clone().unwrap_or_default(), t.clone()))
                .collect();
            let ws = workspace::build(&named, gob_symbols::model_of_source_at)
                .map_err(|e| RunError::Model(e.to_string()))?;
            text.clone_from(&ws.text);
            Some(ws)
        } else {
            None
        };
        let model_text = if lang.is_some() { text.as_str() } else { "" };
        let model = match (&workspace, file_path.as_deref(), lang.is_some()) {
            (Some(ws), _, _) => Ok(ws.model.clone()),
            (None, Some(p), true) => gob_symbols::model_of_source_at(p, model_text),
            _ => gob_symbols::model_of_source(model_lang, model_text),
        }
        .map_err(|e| RunError::Model(e.to_string()))?;
        let source = gob_text::SourceText::new(text).map_err(|_| RunError::TooLarge)?;
        let input = Input {
            model: &model,
            source: Some(&source),
        };
        let mut side_rows = side_data(&plan, &side)?;
        add_cells(
            &mut side_rows,
            &plan,
            &side,
            (&model, &source, (file_path.as_deref(), model_lang)),
        )?;
        let cells = side_rows.get(CELLS).cloned();
        let relations = edges(&plan, &model).with_side(side_rows);
        let out = outcomes(&plan, &input, &relations)?;
        batch = fixed
            .map(|_| apply_machine_fixes(&plan, &input, &out, source.as_str()))
            .transpose()?;
        for f in &out.findings {
            let line = match f.subject {
                Some(n) => {
                    let Some(span) = model.term().node(n).location().span() else {
                        continue;
                    };
                    let Some(lc) = source.line_col(span.range.start()) else {
                        continue;
                    };
                    workspace
                        .as_ref()
                        .map_or(lc.line, |ws| ws.locate(lc.line).1)
                }
                // A cell row carries the line of the call that observed it; any other side-table
                // row (a changed path, a config row) has no source line.
                None => cell_line(&plan, &out, f, cells.as_ref()).unwrap_or(NO_LINE),
            };
            let mark = match f.kind {
                Kind::Fire => Mark::Finding(severity(rule)),
                Kind::Unresolved => Mark::Unresolved,
            };
            actual.push(Actual { line, mark });
        }
        // An example with only side inputs has no file to carry markers: a `fire` one expects
        // the findings it got, so it passes iff the rule fires at all.
        if !has_file && example.expect.kind == ExpectKind::Fire {
            expected.extend(actual.iter().copied());
        }
    }
    tracing::debug!(rule = %rule.id.text, found = actual.len(), "ran example");
    let verdict = judge(example.expect.kind, &expected, &actual, not_applicable);
    with_fixed(verdict, fixed, batch)
}

/// Fold a `fixed` block's verdict into the example's own: both must pass.
// frob:ticket 01MADYTJKVFXH33RCN8T2D1028
fn with_fixed(
    verdict: ExampleResult,
    fixed: Option<&str>,
    batch: Option<FixBatch>,
) -> Result<ExampleResult, RunError> {
    match (fixed, batch) {
        (Some(want), Some(b)) if verdict.passed => Ok(ExampleResult {
            found: verdict.found,
            ..judge_fixes(want, &b)
        }),
        (Some(_), None) if verdict.passed => Err(RunError::Unsupported(
            "fixed on a not-applicable example; remove the `fixed` block",
        )),
        _ => Ok(verdict),
    }
}

/// Whether the matrix marks any capability the rule `needs` as not applicable in `lang`: the rule
/// is then `NotApplicable` there, decided statically and never at run time.
// frob:ticket 01M4CXV36WX1C2T64J454ECDV7
fn lacks_needed_capability(rule: &Rule, lang: gob_caps::Lang) -> bool {
    crate::lower::needed_capabilities(rule)
        .into_iter()
        .any(|c| gob_caps::precision(lang, c) == gob_caps::Precision::NotApplicable)
}
