+++
id = "01MANH3AJZRAP8B8BGHY418002"
title = "Untested limit, and a status that says landed, tested and red"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01M4GRTA9XBJCM2RY98HWZXYC7"
reporter = "lognd"
created = "2026-12-25T02:39:51Z"
updated = "2026-12-25T02:39:51Z"
idempotency_key = "throughput-2026-12-FN12"
labels = ["no-story"]
scope = ["crates/frob-land/**", "crates/frob/**"]

[[links]]
kind = "blocked-by"
target = "01MAMTBSRH0XM7FZAM6A9JS95F"

[[links]]
kind = "blocked-by"
target = "01MANH36FEW42SNTQT7R82EFWD"

[[acceptance]]
text = "Given 24 untested tickets and a limit of 24, when an ordinary ticket lands, then it is refused with a code of its own that names the running full run. A repair and a revert land"
bound = false

[[acceptance]]
text = "0 switches the limit off. Its value on the base decides, not the one in the ticket"
bound = false

[[acceptance]]
text = "`frob train status` prints the block shown in FL7, and `--json` has the same facts"
bound = false

[[acceptance]]
text = "The first full run that holds the repair is still red for the same test: ordinary tickets are refused until a run is green"
bound = false
+++

`[land] untested_max` counts the landed tickets that change code and are not in the newest tested commit. It starts to count with the first green full run. The words come from tests with readers: landed, tests pending, tested up to, untested limit, "you may build on them". Decision text with a snippet: docs/design/shared/throughput-2026-12/01-design.md (FL7).

Plan: docs/design/shared/throughput-2026-12/01-design.md (FL7) and 02-tickets.md, key FN12.
