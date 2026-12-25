+++
id = "01MAPTAMHMC9T51YH6SJXJ3HB1"
title = "The slow lane tries old proofs again, and one that does not hold opens its ticket"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-25T14:40:22Z"
updated = "2026-12-25T14:40:22Z"
idempotency_key = "open-2026-12-F55"
labels = ["no-story", "design:open-points-2026-12"]
scope = [".github/workflows/**", "crates/frob-evidence/**", "crates/frob-tests/**", "crates/frob/src/next_cmd.rs"]

[[links]]
kind = "blocked-by"
target = "01MANH3734EKTG5NWKWG6771V5"

[[links]]
kind = "blocked-by"
target = "01MAPTA1EYSSZTPB35PJNJ6GVN"

[[acceptance]]
text = "Each run of the slow lane repeats 5 proofs of bugs and tries 5 old bugs that have none; which five follows from the number of the run, so all have their turn and nothing is stored about it"
bound = false

[[acceptance]]
text = "A proof that does not hold opens its criterion again and makes one repair ticket. An opening that was wrong is taken back with a reason and a yes to `ticket:K`, and the old proof counts again"
bound = false

[[acceptance]]
text = 'An old bug whose test fails without the repair has its proof from then on; one whose test passes there is only printed. Every output says "5 of 14 repeated", and no ticket that comes from here holds up a release'
bound = false

[[acceptance]]
text = "Gone: the workflow `regression-audit.yml`, the setting `audit_sample`, the notes `frob-audit-replay:`, `E-DOCTOR-REGRESSION-UNPROVEN`, and the line in `frob next` that counts bugs without a test"
bound = false
+++

`frob test prove --audit` is built (4GN181M): once a week it repeats five proofs of bugs and writes a note. Then it runs with the slow lane, also looks at tickets that are no bugs, and what it finds has a consequence.

Decided in FL28 (docs/design/shared/open-points-2026-12/04-frob.md#fl28). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F55.

no-story: the story behind it is the decision page; this ticket builds one part of it.
