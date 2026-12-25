+++
id = "01MAN775S5RNQ6MXRQ7RBWCFS7"
title = "After silence, ask before you undo: exact rules for PLAN060, PLAN061, PLAN062"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-24T23:47:11Z"
updated = "2026-12-25T14:47:26Z"
idempotency_key = "review-2026-12-N22"
labels = ["no-story"]
scope = ["crates/grimble-bind/**", "crates/grimble-model/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = "The refund after a timeout in step-properties.md:245 is one finding, not two, and the page's example asks first"
bound = false

[[acceptance]]
text = "The tool inserts `compensate S` on failing paths, but never while the last word from that node is a `timeout`, also when all retries are used up; `explain plan` says why it did not"
bound = false

[[acceptance]]
text = "Every `timeout` arm in the scenarios `pay` and `settle` of the worked example is clean"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false

[[acceptance]]
text = "A message sent after the commit is PLAN060, also when the thing has a state table. It is silent when the message is a row of the same commit, or when the arm says `f_put fails => ok because=.. verified_by ..;`"
bound = false

[[acceptance]]
text = "`compensate S;` parses and formats in a step body, and an S that the system does not have is a finding"
bound = false

[[acceptance]]
text = "S must be a system step of the same system, `idempotent`, without a `compensate` of its own and with the outcome `{ ok }`; anything else is PLAN061"
bound = false

[[acceptance]]
text = "PLAN063: it is a finding when the code of S writes nothing to a store that the undone step writes"
bound = false
+++

Answers open decisions 1 to 3 of code-proofs.md section 13. PLAN062: a step that calls a `foreign` node needs a `timeout` outcome; for every other step with `within` a covering `on_fault` is enough. PLAN061: an undo, written or inserted by the tool, may follow a `timeout` only after a later call to the same node has given an answer. A retry can give it; another `timeout` is none. Where the thing has a state table, ENT006 reports the mistake and PLAN061 stays silent. PLAN060 still asks about a message that is sent after the commit. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D21). No story: a slice of the language design.

Why this text is new: D53: with a state table PLAN060 still asks about a message that is sent after the commit. Decided in D53 (docs/design/shared/open-points-2026-12/03-language.md#d53). The old text stands in the history of this ticket.
