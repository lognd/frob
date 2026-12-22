//! `crunk tutorial [topic]`: the guided, offline walkthrough, from topics embedded in the binary.

// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9
// frob:ticket 01MADWZ94X3ZXW9RPDHZBMG6AR

/// Every `crunk` tutorial topic (`docs/tutorial/crunk/<id>.md`), embedded at build time.
pub static TOPICS: &[gob_cli::TopicFile] = gob_cli::tutorial_topics!(
    "crunk", "menu", "first", "rules", "tokens", "edit", "cheat"
);

gob_cli::tutorial_verb!(Tutorial, "crunk", TOPICS);
