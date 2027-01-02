//! The git side of independent approval (docs/design/grimble/independent-approval.md 12.2): what
//! `frob ack --review` and `grimble approve grants --review` share and neither owns.
//!
//! The pure checks (reason, listed, digest, not-author) live in [`gob_lock`]; this crate reads what
//! they need from git. `policy` reads `frob.toml` at the **base ref**, never the working tree and
//! never `HEAD`, so a branch cannot list its own reviewer; `authors` names everyone a reviewer
//! must not be. Every doubt fails closed.

mod authors;
mod export;
mod policy;
mod runner;
mod store;

pub use authors::authors_of;
pub use export::{Checkout, export_head};
pub use policy::{
    BaseFile, ReviewConfig, Reviewers, approval_at_base, approval_in, base_name, check_base_in,
    read_base, review_at_base, review_in, reviewers_at_base, reviewers_in,
};
pub use runner::{
    Approved, CommandReviewer, Request, Reviewed, TryReviewer, judge_document, judge_verdict,
    recheck, require_runner, review_packets, run_review,
};
pub use store::{
    DIR as VERDICT_DIR, digest as verdict_digest, rel_path as verdict_path, row_meets_review,
    stored_decision, verdict_stands,
};
