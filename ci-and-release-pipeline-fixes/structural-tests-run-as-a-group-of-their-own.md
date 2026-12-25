+++
id = "01MANH3479YJ7RCJ620N4YHAN3"
title = "Structural tests run as a group of their own"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR54YDQTVZHSXT30KA66Z"
reporter = "lognd"
created = "2026-12-25T02:39:44Z"
updated = "2026-12-25T14:46:54Z"
idempotency_key = "throughput-2026-12-FN06"
labels = ["no-story"]
scope = [".config/nextest.toml", "crates/*/tests/**"]

[[acceptance]]
text = "`cargo nextest run --profile structure` runs those 27 tests and no other, and builds only their ten crates"
bound = false

[[acceptance]]
text = "Its time on a GitHub machine is in the ticket, split into compiling and running. Over 4 minutes: propose what to move"
bound = false

[[acceptance]]
text = "A structural test outside the group that turns a full run red is moved into the group by the repair; the contributor page says so"
bound = false

[[acceptance]]
text = "The tests that compare all commands or all rules with a list are in the group from the start, not only after one turned a full run red: `every_verb_is_in_the_command_inventory` (frob/tests/it/cli.rs:446), the envelope invariant, `every_rule_has_a_page_and_every_page_a_rule` and the config rule ids (frob-docgen), the admission rows (gob-directives), registry.rs and vocab_drift (gob-dev), `every_rule_is_registered_exactly_once` (frob-obligations) and the two of crunk-rules"
bound = false
+++

27 tests in ten crates read this repository and compare it with a list; 03-evidence.md names them. They need a nextest profile and a list of the ten crates (`-p`, because a profile does not limit what is compiled), so that the quick checks can run them without the other 12,600 tests. New ones go into a module called `structure`, so the filter needs no list. Decision text with a snippet: docs/design/shared/throughput-2026-12/01-design.md (FL1).

Plan: docs/design/shared/throughput-2026-12/01-design.md (FL1) and 02-tickets.md, key FN06.
