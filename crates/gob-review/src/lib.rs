//! The git side of independent approval (docs/design/grimble/independent-approval.md 12.2): what
//! `frob ack --reviewer-agent` and `grimble approve grants --reviewer-agent` share and neither owns.
//!
//! The pure checks (reason, listed, digest, not-author) live in [`gob_lock`]; this crate reads what
//! they need from git. [`policy`] reads `frob.toml` at the **base ref**, never the working tree and
//! never `HEAD`, so a branch cannot list its own reviewer; [`authors`] names everyone a reviewer
//! must not be. Every doubt fails closed.

mod authors;
mod policy;

pub use authors::authors_of;
pub use policy::{BaseFile, Reviewers, base_name, read_base, reviewers_at_base, reviewers_in};
