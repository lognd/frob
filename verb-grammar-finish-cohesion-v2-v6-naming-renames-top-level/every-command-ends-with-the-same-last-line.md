+++
id = "01MAPT9K8Z2Z8ZDQ20HVMJ8Y1K"
title = "Every command ends with the same last line"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFZ4E1R8GHF1WN3K9WVJV9T"
reporter = "lognd"
created = "2026-12-25T14:39:48Z"
updated = "2026-12-25T14:39:48Z"
idempotency_key = "open-2026-12-F22"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-diagnostics/**", "crates/gob-cli/**", "crates/gob-term/**", "crates/*/src/status_cmd.rs"]

[[links]]
kind = "blocked-by"
target = "01MAPT923V2XA985AHVHQNBX4F"

[[acceptance]]
text = "ok is exit 0, no is 1, refused is 2 (what was typed) or 3 (what stands there), broken is 4; one table in the reference lists every code"
bound = false

[[acceptance]]
text = "What was asked for and not done stands in it (`not_run=`, `skipped=`), and so does what no rule could judge (`not_judged=`), what stands on the base as well (`on_base=`), what a release waits for (`owed=`) and what an `exclude` left out (`excluded=`), when it is not 0; `by=` and `judged_by=` only when two versions differ; what nobody measured is `unknown`, never 0"
bound = false

[[acceptance]]
text = "More than 10 lines of one kind fold to 3 with the command that shows all; what this ticket brought is never folded"
bound = false

[[acceptance]]
text = "`status` runs nothing and says how old it is; a fresh clone says `checked=never errors=unknown`"
bound = false

[[acceptance]]
text = "One test runs every command that only reads and parses its last line"
bound = false

[[acceptance]]
text = "`-q` prints only the lines `result:` and `next:`; `--text` goes. Where the answer is a document the line goes to the error stream; `agent hook` prints only the reply that its caller expects and ends with 0"
bound = false

[[acceptance]]
text = "Whoever reads JSON today without asking for it says `--json` in the same change: the wheel test (`native.rs`), `release.yml`, `dup-scan.yml`, README, the quickstart of crunk and the tutorials"
bound = false
+++

`result: COMMAND ok|no|refused|broken key=value`, then at most one `next:`. It is made from the same object as the JSON. A command prints the same text on a terminal, into a pipe and into a file; `--json` prints JSON. 7VYS0DH becomes this.

Words: result:, next:.

Decided in FL24 (docs/design/shared/open-points-2026-12/04-frob.md#fl24). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F22.

no-story: the story behind it is the decision page; this ticket builds one part of it.
