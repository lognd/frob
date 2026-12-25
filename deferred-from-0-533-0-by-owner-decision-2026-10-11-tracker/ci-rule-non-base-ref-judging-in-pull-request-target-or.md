+++
id = "01M3ZX80VRDCSVZCCXQAB08HB0"
title = "CI rule: non-base-ref judging in pull_request_target or workflow_run is an Error"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M3ZX76WPYZQ4Q5WDQ72AWMZQ"
reporter = "lognd"
created = "2026-10-03T03:34:39Z"
updated = "2026-12-25T14:44:54Z"
idempotency_key = "m2-sec-ci-trust-rule"
labels = ["milestone:2", "area:security", "no-story"]
scope = ["crates/grimble-ci/src/**"]

[[acceptance]]
text = "Fires without it, silent with `--base origin/main`"
bound = false
+++

Such a workflow must run `check --base <protected ref>`.

Why this text is new: `check` takes `--base`; `--trust-from` is not among its flags. Decided in FL23,FL19 (docs/design/shared/open-points-2026-12/04-frob.md#fl23, #fl19). The old text stands in the history of this ticket.
