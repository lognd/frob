+++
id = "01M42RRWWFPJETRP299YFN5XCF"
title = "A dedicated RequiredReason::UnreadableFile for READ001 instead of reusing ZeroSubjects"
type = "task"
category = "done"
outcome = "done"
priority = "low"
points = 2
reporter = "lognd"
created = "2026-10-04T06:14:13Z"
updated = "2026-11-28T20:12:53Z"
labels = ["no-story"]
scope = ["crates/gob-rules/**", "crates/gob-check/src/**", "crates/grimble-check/**", "docs/schemas/**", "docs/design/sibling-contract.md"]

[[acceptance]]
text = "Given an unreadable tracked file, when frob check and grimble check report it, then the required reason is unreadable-file in JSON and text"
bound = true
+++

~KAD47SZ reports unreadable tracked files as READ001 with RequiredReason::ZeroSubjects, so grimble-check and the envelope describe them as vacuous. Add a dedicated reason through the rule metadata, the envelope schema and the sibling contract.

no-story: internal engineering task in gob-rules; it has no direct user-visible outcome of its own, which is carried by its parent/epic or by the release notes.
