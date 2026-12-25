+++
id = "01MAN76W5T6TGW981DV4VT5W4B"
title = "One sentence for prohibitions: `never SUBJECT uses ATOM`"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-24T23:47:01Z"
updated = "2026-12-25T01:40:55Z"
idempotency_key = "review-2026-12-N08"
labels = ["no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**", "crates/grimble-capabilities/**", "crates/grimble/**", "docs/design/grimble/**"]

[[links]]
kind = "blocks"
target = "01M9NNE5SKG5C7FYQZKXQQ2X31"

[[links]]
kind = "blocks"
target = "01MA00J46P27CZFGG6ACMZFVQ3"

[[links]]
kind = "blocks"
target = "01MA2PV3SK8MQZ4YKG9N9YHNBZ"

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = "`never foreign, authenticated node uses process.spawn, code.eval;` parses, and every level counts only if it is named"
bound = false

[[acceptance]]
text = "A grant that contradicts a `never` does not load; one message shows the grant, the sentence and the use in the code"
bound = false

[[acceptance]]
text = "Policy bodies accept `may`, `never uses`, `offers`, `use` and nothing else; an approval of a policy edit lists every node it widens"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false
+++

In a claim the subject is written: a node, or trust levels followed by `node`. In the body of a node, an actor or a policy the item itself is the subject. `ceiling` and a top-level `never` become MDL000. Decision text with a snippet: docs/design/grimble/review-2026-12/01-decisions.md (D05, D18). No story: a slice of the language design.
