//! `frob tutorial [topic]`: the guided, offline walkthrough, from topics embedded in the binary.

// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9
// frob:ticket 01MA5Z1600T0ZBZGRNV9S5901M
// frob:ticket 01MADQQP1T7SVNHBX6PE5V6G7S
// frob:ticket 01MAH6NS15MCTS7AX4S055RNCZ
// frob:ticket 01MAKA901XDE92A9YNTK6BGH9A
// frob:ticket 01MB7NQRQ8ZJXZ8V1QHYJJ8AWA
// frob:ticket 01MB7TD4HHN3YRDKP1XKWB440A
// frob:ticket 01MB7W6SKQN0GW22974ACDZ3QK
// frob:ticket 01MB7YCZ9QB29DZXMAPB5QDV8X
// frob:ticket 01MB80YT8AJRNJ8Y727XPK55Q9
// frob:ticket 01MB845NZT9313M1C73RR5GRD0
// frob:ticket 01MB8B163TF44ZNDVCC5RVGFPK
// frob:ticket 01MB8H943F9HW7SQ6AAP61Q10E
// frob:ticket 01MB8KW6VQ9ED6FXRT0KZFMGVX
// frob:ticket 01MB8Q9MRYMNM2PYNKHWPVPACA
// frob:ticket 01MB8SH9YQFCWAS57HZHZXEK87

/// Every `frob` tutorial topic (`docs/tutorial/frob/<id>.md`), embedded at build time.
pub static TOPICS: &[gob_cli::TopicFile] = gob_cli::tutorial_topics!(
    "frob",
    "menu",
    "first",
    "tickets",
    "land",
    "ratchet",
    "ci",
    "agents",
    "release",
    "work",
    "evidence",
    "summaries",
    "regression",
    "waivers",
    "gates",
    "config",
    "drift",
    "refactor",
    "board",
    "cycle",
    "claim",
    "mirror",
    "remote",
    "pack",
    "profile",
    "teach",
    "symbol",
    "explain",
    "doctor",
    "coord",
    "cheat"
);

gob_cli::tutorial_verb!(Tutorial, "frob", TOPICS);
