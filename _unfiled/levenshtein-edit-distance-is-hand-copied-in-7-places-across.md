+++
id = "01M9R5EM9XMGQV2W12H3GFCG9Q"
title = "Levenshtein edit distance is hand-copied in 7 places across 5 crates (one is byte-wise, the rest char-wise)"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-13T16:58:20Z"
updated = "2026-12-15T15:33:00Z"
labels = ["no-criteria"]
+++

Duplication audit. The same two-row Levenshtein routine is re-implemented in: crates/crunk-query/src/lib.rs:505 (edit_distance, char-wise), crates/frob-pm/src/milestone/mod.rs:163 (distance), crates/frob-release/src/fragment.rs:141 (edit_distance, BYTE-wise: a.as_bytes()), crates/gob-cli/src/explain.rs:71 (distance, single-row), crates/gob-plan/src/check/snippets.rs:276, crates/gob-plan/src/check/vocab.rs:261 and crates/gob-plan/src/verbs/catalog.rs:89 (all distance). A body-hash scan finds frob-pm::distance == gob-plan::distance exactly. The byte-wise copy gives different distances for non-ASCII input than the char-wise ones, so did-you-mean suggestions already disagree between verbs. Expected: one shared helper (e.g. in gob-text) used by all.
