//! BASE001: a baseline table gained a key or changed its ticket against the base tip.

// frob:ticket 01M5XMJH35MV9Z2PFF27FDF275
// frob:ticket 01M9P8YM11WQ98DYVCPT73CSA6

use crate::baseline::{BASELINE_FILE, BaselineHost, TicketLife, growth};
use crate::decl::{Measured, Out, RepoRule};
use crate::rule;

/// A baseline table that grew or changed ticket without `frob baseline adopt`.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "BASE001",
    slug = "baseline-grew",
    severity = Error,
    polarity = Pplus,
    must_measure = true,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = BaselineHost,
    version = 1,
    since = "0.532.0",
)]
pub struct Base001;

impl<P: ?Sized + BaselineHost> RepoRule<P> for Base001 {
    /// A repository with no `frob-baseline.toml` has nothing to judge.
    fn inapplicable(&self, host: &P) -> Option<String> {
        host.baseline_head()
            .is_none()
            .then(|| "no frob-baseline.toml".to_owned())
    }

    /// Fail every table of the head baseline that gained a key or changed ticket versus the base.
    // frob:ticket 01MA0G52SXZA93PVGKR2A5H86C
    fn check(&self, host: &P, out: &mut Out<'_, Self>) {
        let (Some(head), Some(base)) = (host.baseline_head(), host.baseline_base()) else {
            return;
        };
        for g in growth(base, head) {
            if !g.added.is_empty() {
                out.fire_in(
                    BASELINE_FILE,
                    0,
                    format!(
                        "baseline for {} grew by {} key(s) against the base tip; keys are only added by `frob baseline adopt`, fix the finding instead",
                        g.rule,
                        g.added.len()
                    ),
                );
            }
            // Retargeting away from a closed base ticket (dead, or closed with a successor) is not
            // growth: BASE002 demands a live ticket, so forbidding the swap would deadlock the two
            // rules. A ticket the ledger cannot place keeps the swap a finding (fail closed).
            if let Some((was, now)) = g.ticket_changed.filter(|(was, _)| !swap_allowed(host, was)) {
                out.fire_in(
                    BASELINE_FILE,
                    0,
                    format!(
                        "baseline for {} changed its ticket from {was} to {now} against the base tip",
                        g.rule
                    ),
                );
            }
        }
    }
}

/// True when the base table's ticket `was` is closed, so its table may name another ticket.
// frob:ticket 01MA0G52SXZA93PVGKR2A5H86C
fn swap_allowed<P: ?Sized + BaselineHost>(host: &P, was: &str) -> bool {
    host.ticket_life(was) == TicketLife::Dead || host.ticket_closed(was) == Some(true)
}

impl<P: ?Sized + BaselineHost> Measured<P> for Base001 {
    /// Subjects are the head tables compared.
    fn subjects(&self, host: &P) -> usize {
        host.baseline_head().map_or(0, |b| b.rules.len())
    }
}
