+++
id = "01MAPT9WDGT3FG540NC44V7XH8"
title = "A red run: who repairs, what counts as a repair, and when the change is taken back"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01M4GRTA9XBJCM2RY98HWZXYC7"
reporter = "lognd"
created = "2026-12-25T14:39:57Z"
updated = "2026-12-25T14:39:57Z"
idempotency_key = "open-2026-12-F49"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-land/**", "crates/frob-release/src/culprit.rs", "crates/frob-ledger/**"]

[[links]]
kind = "blocked-by"
target = "01MANH3AJZRAP8B8BGHY418002"

[[links]]
kind = "blocked-by"
target = "01MANH3B9WRKY7XYEA1ZWS7PY0"

[[links]]
kind = "blocked-by"
target = "01MAPT8YYSBKG4C82DPSVKN680"

[[acceptance]]
text = "The output of FL30 at 19:31 and 19:58 is a test: the first call names ticket, test, system and time, the second one builds a batch with the revert and nothing else"
bound = false

[[acceptance]]
text = "A repair is known without a word for it: the ticket that broke the run, taken up again; a bug with `--caused-by` that ticket; or the ticket that `frob land` opened. It fails twice on the tip and passes at least once on the try, on the system where it failed"
bound = false

[[acceptance]]
text = "What passes twice on the tip was flaky, and nothing needs repair"
bound = false

[[acceptance]]
text = "Ordinary tickets wait only for the four cases of `E-LAND-WAITS`: limit, repair-failed, revert-failed, repair-running"
bound = false

[[acceptance]]
text = "No cause found: nothing is taken back, and the 24 go on counting"
bound = false

[[acceptance]]
text = "Every ticket that frob opens for a repair has the fields of FL30: criterion, priority, 72 hours, 2 points, parent or `standalone`, `caused-by`, and `opened_by` in the event that makes it (`full-run`, `slow-lane`, `page`, `review`, `audit`, `checker`, `blind-rule`)"
bound = false

[[acceptance]]
text = "When the workflow or the limit itself is the fault, a ticket that changes only that, with its yes, is the repair"
bound = false

[[acceptance]]
text = "The quick checks of a repair start what failed twice on the tip and twice on the try, on the same system"
bound = false

[[acceptance]]
text = "It changes what the ledger stores: the number of FL17 goes up in this change, and the conversion comes with it"
bound = false
+++

FL7 gives the author 30 minutes. This ticket says what happens when nobody is there: whoever types `frob land` next takes the change back.

Decided in FL30, FL7 (docs/design/shared/open-points-2026-12/04-frob.md#fl30; docs/design/shared/throughput-2026-12/01-design.md#fl7). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F49.

no-story: the story behind it is the decision page; this ticket builds one part of it.
