//! `grimble tutorial [topic]`: the guided, offline walkthrough, from topics embedded in the binary.

// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9

/// Every `grimble` tutorial topic (`docs/tutorial/grimble/<id>.md`), embedded at build time.
pub static TOPICS: &[gob_cli::TopicFile] =
    gob_cli::tutorial_topics!("grimble", "menu", "first", "capabilities");

gob_cli::tutorial_verb!(Tutorial, "grimble", TOPICS);
