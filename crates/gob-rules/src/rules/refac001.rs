//! REFAC001: a path was moved by hand while a pin still names its old path.

// frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y

use crate::decl::{Out, RepoRule};
use crate::refactor::{HandMove, RefactorHost};
use crate::rule;

/// A file or directory moved with `mv` or `git mv` whose lock rows, doc targets or directive targets still name the old path.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "REFAC001",
    slug = "hand-made-move",
    severity = Error,
    polarity = Pplus,
    must_measure = false,
    scope = Repo,
    fix = Manual,
    applies = project,
    host = RefactorHost,
    version = 1,
    since = "0.533.8",
)]
pub struct Refac001;

impl<P: ?Sized + RefactorHost> RepoRule<P> for Refac001 {
    /// Fail every hand-made move that left pins behind, naming the command that carries them.
    // frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y
    fn check(&self, host: &P, out: &mut Out<'_, Self>) {
        for hand in host.hand_moves() {
            out.fire_in(&hand.to, 0, message(hand));
        }
    }
}

/// The finding text: what moved, what still pins it and the exact next command.
// frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y
fn message(hand: &HandMove) -> String {
    let what = if hand.files > 1 {
        format!("{} files under {}", hand.files, hand.from)
    } else {
        hand.from.clone()
    };
    let head = format!(
        "{what} was moved to {} by hand and {} pin(s) still name the old path",
        hand.to, hand.pins
    );
    let back = format!("move it back to {} (`git mv`, or `mv`)", hand.from);
    if hand.pure {
        format!(
            "{head}; {back}, then run `{}` to carry the pins, and repeat it with --apply after reading the plan",
            hand.command()
        )
    } else {
        format!(
            "{head}, and the content changed too so it is not a pure move; {back} with its old content, run `{}`, then re-apply the edits",
            hand.command()
        )
    }
}
