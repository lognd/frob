//! `grimble tutorial [topic]`: the guided, offline walkthrough, from topics embedded in the binary.

// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9
// frob:ticket 01MA4DVZ4PGJHA8A2SM4X6VXC2
// frob:ticket 01MA4M3AGHBSHMEDPYXB1SG1MA
// frob:ticket 01MA5FNSE8SN7NT493NAN6CJNX
// frob:ticket 01MA5Z1600T0ZBZGRNV9S5901M

/// Every `grimble` tutorial topic (`docs/tutorial/grimble/<id>.md`), embedded at build time.
pub static TOPICS: &[gob_cli::TopicFile] = gob_cli::tutorial_topics!(
    "grimble",
    "menu",
    "first",
    "capabilities",
    "flows",
    "claims",
    "usecases",
    "debt",
    "vet",
    "loop",
    "vmodel",
    "connect",
    "guarantees"
);

gob_cli::tutorial_verb!(Tutorial, "grimble", TOPICS);
