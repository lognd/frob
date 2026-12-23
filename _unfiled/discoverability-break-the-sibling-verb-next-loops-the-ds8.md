+++
id = "01MA6MKY2K9KAAY2KNWZQ0BD9E"
title = "Discoverability: break the sibling-verb Next: loops the DS8 walk allowlists"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "lognd"
created = "2026-12-19T07:52:44Z"
updated = "2026-12-23T07:39:03Z"
labels = ["standalone"]

[[acceptance]]
text = "the loop lines of these pages are gone from crates/gob-cli/walk-allowlist.txt and the three breadcrumb walk tests pass"
bound = false
+++

The DS8 breadcrumb walk (crates/gob-cli/walk-allowlist.txt) finds help Next: cycles between sibling verbs that never reach `next`: crunk approve/review, cache ls/prune, gallery render/triage/check, status/handoff ready; frob agent status/sync, claim notices/touch, config show/sync, rule test/check, train status/run; grimble rule test/check, vet/vet refresh. Repoint the step that ends each flow (approve, cache prune, gallery check, handoff ready, agent sync, claim touch, config sync, rule check, train run, vet refresh) at `check` or `next`, then delete its allowlist lines.

Standalone: Discoverability follow-up to DS8 (docs/design/shared/discoverability.md section 5); the slices are standalone
