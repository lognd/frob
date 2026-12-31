+++
id = "01MADZCY499N01867EWE0075C8"
title = "Add verb-admission test rejecting hyphenated verb paths and off-allowlist one-word verbs"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MAFZ4E1R8GHF1WN3K9WVJV9T"
reporter = "lognd"
created = "2026-12-22T04:15:50Z"
updated = "2026-12-31T21:48:07Z"
labels = ["standalone"]

[[acceptance]]
text = "crates/frob-docgen/tests/it/verb_admission.rs fails on any hyphen in a registered verb path, on a one-word leaf verb not on the allowlist (shared: ack approve check doctor explain fmt init migrate next serve stale status tutorial why; frob: land work; grimble: shrink vet; crunk: render snapshot tokens), and on a read-only verb whose second word is not show/list/status/explain/why/diff; entries agent hook and teach reset are the only noun-second-word exceptions; a negative fixture proves each failure mode"
bound = true
+++

Standalone: Owner directive 2026-12-21: keep every verb inside the convention; the audit allowlist is in verb-cohesion.md 8.4
