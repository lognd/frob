//! What a ticket changed on the base: the files and the diff a reviewer agent reads (A1 and A3 of `evidence-classes.md`).

// frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT

use std::collections::BTreeSet;

use frob_ledger::TicketId;

use super::{Ctx, context};
use crate::error::Result;
use crate::workspace::Workspace;

/// The most diff text one packet carries; the rest is cut with a marker the reviewer can see.
const DIFF_CAP: usize = 200_000;

/// The base commits that name a ticket, their files and their joined diff.
#[derive(Debug, Clone, Default)]
pub(crate) struct Changes {
    /// Full commit ids, newest first.
    pub commits: Vec<String>,
    /// Root-relative paths the commits touch.
    pub files: BTreeSet<String>,
    /// The commits' patches, capped at [`DIFF_CAP`].
    pub diff: String,
}

// frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
/// The commits of the ticket's `land` events that are on the base, else those naming it.
pub(super) fn commits_of(ctx: &Ctx<'_>) -> Result<Vec<String>> {
    let mut shas: Vec<String> = ctx
        .named_on_base()?
        .into_iter()
        .map(|(sha, _)| sha)
        .collect();
    for land in ctx.land.iter().rev() {
        if ctx.on_base(land) && !shas.contains(land) {
            shas.push(land.clone());
        }
    }
    Ok(shas)
}

// frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
/// Append `patch` to `diff` within the cap.
fn push_capped(diff: &mut String, sha: &str, patch: &str) {
    if diff.len() >= DIFF_CAP {
        return;
    }
    diff.push_str("commit ");
    diff.push_str(sha);
    diff.push('\n');
    let room = DIFF_CAP.saturating_sub(diff.len());
    if patch.len() <= room {
        diff.push_str(patch);
        return;
    }
    let mut end = room;
    while !patch.is_char_boundary(end) {
        end -= 1;
    }
    diff.push_str(&patch[..end]);
    diff.push_str("\n(diff truncated)\n");
}

// frob:ticket 01MAMTBJ8H9FENRB8E0AP6H2TT
/// The changes of ticket `id` on the base.
///
/// # Errors
///
/// Git failures and a missing base ref, as the `commit` provider reports them.
pub(crate) fn of_ticket(ws: &Workspace, id: TicketId) -> Result<Changes> {
    let ctx = context(ws, id)?;
    let mut out = Changes::default();
    for sha in commits_of(&ctx)? {
        out.files.extend(ctx.probe.paths(&sha)?);
        push_capped(&mut out.diff, &sha, &ctx.probe.patch(&sha)?);
        out.commits.push(sha);
    }
    Ok(out)
}
