//! `frob tutorial [topic]`: the guided, offline walkthrough, from topics embedded in the binary.

// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9
// frob:ticket 01MA5Z1600T0ZBZGRNV9S5901M

/// Every `frob` tutorial topic (`docs/tutorial/frob/<id>.md`), embedded at build time.
pub static TOPICS: &[gob_cli::TopicFile] = gob_cli::tutorial_topics!(
    "frob", "menu", "first", "tickets", "land", "ratchet", "ci", "agents", "release"
);

gob_cli::tutorial_verb!(Tutorial, "frob", TOPICS);
