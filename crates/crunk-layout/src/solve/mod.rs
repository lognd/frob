//! The T1 solver driver (docs/design/crunk/crunk.md section 3): scene to styled tree to taffy
//! compute to layout-solve JSON, deterministic across runs.
//!
//! [`solve_scene_html`] refuses a scene with a duplicate or missing `data-id` (SCENE002, context
//! not solved), maps inline styles, builds the taffy tree with text leaves measured by the
//! bundled-font [`TextMeasurer`], computes it at the viewport and normalizes the result.
//!
//! - Supported `<style>` rules apply to the elements they match (inline styles win). A `<style>`
//!   holding unsupported selectors or `@media` is refused with [`SolveError::StylesheetNotApplied`]:
//!   the solver must not judge a partly styled layout as if it were final.
//! - Text properties (`font-family`, `font-size`, `letter-spacing`, `line-height`, `white-space`)
//!   inherit; the default is Lato 16px, line-height 1.2.
//! - An element with direct text and no layout children is a `text` node; with children, its text
//!   becomes a synthetic first child `<id>::text`.
//! - Unknown tags and components lay out as empty blocks and add a [`SolveNote::UnknownTag`].
//! - A root larger than the viewport adds a [`SolveNote::PageOverflow`].
//! - Rounding is off in taffy; the output grid snap (1/64 px) is the only quantization.
//! - The solve runs on a thread with a 256 MiB stack so deep trees (depth 200 and beyond) cannot
//!   overflow the caller's stack.
//! - Several roots are each solved against the full viewport from the origin.

// frob:ticket 01M5XCWYB9M2YSJ5EGABMREX1B

mod collect;
mod error;
mod prepare;
mod textstyle;
mod tokens;
mod tree;

pub use error::{SolveError, SolveNote};

use crunk_scene::SceneDoc;

use crate::FocusGraph;
use crate::output::{LayoutSolve, RawSolve, focus_order};
use crate::style::{FindingKind, ParentCtx, StyleError, StyledScene, TokenMap, style_scene};
use crate::text::TextMeasurer;

/// A solved scene: the document plus the observations made on the way.
#[derive(Debug, Clone, PartialEq)]
pub struct Solved {
    /// The layout-solve document.
    pub doc: LayoutSolve,
    /// Non-fatal notes (unknown tags, missing glyphs, page overflow, style findings).
    pub notes: Vec<SolveNote>,
}

/// Solve `doc` at `viewport` (width, height in px) with `tokens`, measuring text with `fonts`.
///
/// # Errors
/// [`SolveError::BadViewport`] for a NaN, infinite, negative or over-large viewport,
/// [`SolveError::Refused`] on a duplicate or missing `data-id`, [`SolveError::StylesheetNotApplied`]
/// on a `<style>` with unsupported selectors or `@media`, [`SolveError::Style`] on an
/// unmappable style, [`SolveError::Text`] on a font outside the bundle, and engine or output
/// errors for internal inconsistencies or non-finite values.
pub fn solve_scene_html(
    doc: &SceneDoc,
    tokens: &TokenMap,
    viewport: (f32, f32),
    fonts: &mut TextMeasurer,
) -> Result<Solved, SolveError> {
    check_viewport(viewport)?;
    let spawned = std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("crunk-solve".to_owned())
            .stack_size(SOLVE_STACK_BYTES)
            .spawn_scoped(scope, || solve_inner(doc, tokens, viewport, fonts))
            .map(std::thread::ScopedJoinHandle::join)
    });
    match spawned {
        Ok(Ok(result)) => result,
        Ok(Err(panic)) => std::panic::resume_unwind(panic),
        Err(e) => Err(SolveError::Engine(format!(
            "cannot start solver thread: {e}"
        ))),
    }
}

/// Largest viewport side the solver accepts, px; far beyond any screen, small enough that the f32
/// arithmetic of nested boxes stays exact to the 1/64 px output grid.
pub const MAX_VIEWPORT_PX: f32 = 100_000.0;

/// Refuses a viewport side that is NaN, infinite, negative or over [`MAX_VIEWPORT_PX`].
fn check_viewport(viewport: (f32, f32)) -> Result<(), SolveError> {
    let ok = |v: f32| v.is_finite() && (0.0..=MAX_VIEWPORT_PX).contains(&v);
    if ok(viewport.0) && ok(viewport.1) {
        Ok(())
    } else {
        Err(SolveError::BadViewport {
            width: viewport.0,
            height: viewport.1,
        })
    }
}

/// Stack for the solver thread: taffy recurses per tree level, so deep scenes need headroom.
const SOLVE_STACK_BYTES: usize = 256 * 1024 * 1024;

fn solve_inner(
    doc: &SceneDoc,
    tokens: &TokenMap,
    viewport: (f32, f32),
    fonts: &mut TextMeasurer,
) -> Result<Solved, SolveError> {
    let styled = style_or_refuse(doc, tokens)?;
    let prep = prepare::prepare(doc, &styled, tokens)?;
    let mut built = tree::build(&prep)?;
    let mut notes: Vec<SolveNote> = styled.findings.into_iter().map(SolveNote::Style).collect();
    collect::compute(&mut built, viewport, fonts)?;
    let laid = collect::collect(&built, viewport, fonts, &mut notes)?;
    let raw = RawSolve {
        viewport_width: viewport.0,
        viewport_height: viewport.1,
        nodes: laid,
        focus_order: focus_order(&FocusGraph::from_scene(doc)),
    };
    tracing::debug!(nodes = raw.nodes.len(), notes = notes.len(), "scene solved");
    Ok(Solved {
        doc: raw.finish()?,
        notes,
    })
}

// frob:ticket 01M9BV34W5QX29CN38PFP3JPKA
// frob:ticket 01M9BV36GMBWQJSC2TJS3YT0AZ
/// Style the scene, turning SCENE002 conditions into a refusal.
fn style_or_refuse(doc: &SceneDoc, tokens: &TokenMap) -> Result<StyledScene, SolveError> {
    let styled = match style_scene(doc, tokens, ParentCtx::DEFINITE) {
        Ok(s) => s,
        Err(errors) => return Err(refuse_or_style(errors)),
    };
    refuse_unapplied_sheets(&styled)?;
    refuse_missing_ids(&styled)?;
    Ok(styled)
}

/// The display text of every styled finding of `kind`.
// frob:ticket 01MB6X5Q17BG9F6M2R8FCZ9KZD
fn finding_texts(styled: &StyledScene, kind: FindingKind) -> Vec<String> {
    styled
        .findings
        .iter()
        .filter(|f| f.kind == kind)
        .map(ToString::to_string)
        .collect()
}

/// Refuse when stylesheet rules were left unapplied.
// frob:ticket 01MB6X5Q17BG9F6M2R8FCZ9KZD
fn refuse_unapplied_sheets(styled: &StyledScene) -> Result<(), SolveError> {
    let sheets = finding_texts(styled, FindingKind::StylesheetNotApplied);
    if sheets.is_empty() {
        return Ok(());
    }
    tracing::info!(
        count = sheets.len(),
        "stylesheet rules not applied: refusing"
    );
    Err(SolveError::StylesheetNotApplied(sheets))
}

/// Refuse when a node is missing its data-id.
// frob:ticket 01MB6X5Q17BG9F6M2R8FCZ9KZD
fn refuse_missing_ids(styled: &StyledScene) -> Result<(), SolveError> {
    let missing = finding_texts(styled, FindingKind::MissingDataId);
    if missing.is_empty() {
        return Ok(());
    }
    tracing::debug!(count = missing.len(), "missing data-id: context not solved");
    Err(SolveError::Refused(missing))
}

// frob:ticket 01M9BV34W5QX29CN38PFP3JPKA
// frob:ticket 01M9BV36GMBWQJSC2TJS3YT0AZ
fn refuse_or_style(errors: Vec<StyleError>) -> SolveError {
    let dups: Vec<String> = errors
        .iter()
        .filter(|e| matches!(e, StyleError::DuplicateDataId { .. }))
        .map(ToString::to_string)
        .collect();
    if dups.is_empty() {
        SolveError::Style(errors)
    } else {
        tracing::debug!(count = dups.len(), "duplicate data-id: context not solved");
        SolveError::Refused(dups)
    }
}
