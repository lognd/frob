+++
id = "01MAN7775FR34WTMQWBZENKVP7"
title = "The jobs of the release pipeline as steps: step kind `job`"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-24T23:47:13Z"
updated = "2026-12-24T23:47:44Z"
idempotency_key = "review-2026-12-N24"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "crates/grimble-ci/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01MAN7794HRRF7THWM2FT77QEN"

[[links]]
kind = "blocks"
target = "01MAN779T59KBM0NCVZ1YX7CBQ"

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = "Fixture: a copy of release.yml, with the steps and the claim of D27. Dropping `needs: crates-verify` from the job `crates` is ORD001"
bound = false

[[acceptance]]
text = "There `release-macos` (needs the check, but runs `always()`) passes because it demands that `release` succeeded; without that condition it is ORD001"
bound = false

[[acceptance]]
text = "There `pypi-macos`, missing from the model, is JOB001"
bound = false

[[acceptance]]
text = "A `job` step in no scenario gives no finding as long as a claim names it or JOB001 asks for it"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false

[[acceptance]]
text = "The word list, the one-page sheet and the formatter know the new words"
bound = false
+++

One row in crates/grimble-model/data/channels.toml. The workflow file is the scenario; nobody writes the pipeline down a second time. Order claims on `job` steps are read from the workflow file: `needs:` together with `if:`, through other jobs and called workflows. An `if:` it cannot read is Unresolved. JOB001: a job that can publish (write or id-token permission, or a protected environment) is no step. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D27). No story: a slice of the language design.
