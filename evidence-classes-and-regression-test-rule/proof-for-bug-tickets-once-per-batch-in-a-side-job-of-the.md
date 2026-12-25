+++
id = "01MANH38DEHX9CY3VPRYM52KS9"
title = "Proof for bug tickets once per batch, in a side job of the full run"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-25T02:39:48Z"
updated = "2026-12-25T02:39:48Z"
idempotency_key = "throughput-2026-12-FN10"
labels = ["no-story"]
scope = [".github/workflows/ci.yml", "crates/frob-evidence/**"]

[[links]]
kind = "blocked-by"
target = "01MAMTBQPNCVPV8VXC7TCQMY59"

[[links]]
kind = "blocked-by"
target = "01MAMTBSRH0XM7FZAM6A9JS95F"

[[acceptance]]
text = "Given three bug tickets in one run, when the job runs, then it builds once and runs three tests"
bound = false

[[acceptance]]
text = "Given a test that passes without the fix, when the job ends, then its ticket stays open and says so"
bound = false

[[acceptance]]
text = "Given a tree that does not build, or two tickets on the same lines, then those tickets fall back to the tier `added`"
bound = false

[[acceptance]]
text = "The job cannot turn the full run red"
bound = false
+++

One build without the changes of all bug tickets that have no proof yet; only their regression tests run. Uses the step of EC12 that takes a ticket's non-test changes out. Decision text with a snippet: docs/design/shared/throughput-2026-12/01-design.md (FL10).

Plan: docs/design/shared/throughput-2026-12/01-design.md (FL10) and 02-tickets.md, key FN10.
