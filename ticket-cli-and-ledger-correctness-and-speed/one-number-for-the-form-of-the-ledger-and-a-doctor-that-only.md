+++
id = "01MAPT8QMJP4GTRJD6FC7ER33C"
title = "One number for the form of the ledger, and a doctor that only reads"
type = "task"
category = "todo"
priority = "high"
points = 5
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "lognd"
created = "2026-12-25T14:39:19Z"
updated = "2026-12-25T14:39:19Z"
idempotency_key = "open-2026-12-F12"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-ledger/**", "crates/frob/src/ticket/**", "ticket-doctor-baseline.toml", ".github/workflows/ci.yml"]

[[links]]
kind = "blocked-by"
target = "01MAPT8PBAGJBZ1NB17R2Z5V4R"

[[acceptance]]
text = "`E-LEDGER-FORMAT` names `frob self update` or `frob ticket repair`; as long as only a dev release reads the new form it names `frob self update --nightly`"
bound = false

[[acceptance]]
text = "With the right number an unknown key is an error"
bound = false

[[acceptance]]
text = "A test compares the number with the description of the form, so nobody forgets to raise it"
bound = false

[[acceptance]]
text = "`ticket repair` writes a new form in one commit, and only when a published program reads it"
bound = false

[[acceptance]]
text = "A newer program reads an older ledger by converting it while it reads, with the functions that `ticket repair` uses, and writes nothing into it"
bound = false

[[acceptance]]
text = "Before the first conversion everybody updates once; that commit waits for the owner's word"
bound = false

[[acceptance]]
text = "A conversion stays in the program until one release after `ticket repair` has written a newer form"
bound = false

[[acceptance]]
text = "`ticket doctor` reports only what no right ledger can hold (FL17 lists it) and ends with 1 when it finds one; `ticket repair` mends it, also today's 7 conflicts and one lost event"
bound = false

[[acceptance]]
text = "The doctor has no baseline, and the full run does not call it; what is true and unwelcome is a line in `frob next`"
bound = false
+++

The file `.format` at the root of the ledger holds a number and the first release that reads it. A program with another number reads and writes no ticket and says which command helps.

Words: ticket repair.

Takes away: `frob ticket migrate`, `frob ticket reindex`, `frob ticket doctor` `--evidence` `--fix` `--plan` `--ratchet` `--update-baseline`, `[tickets] dir, index_writer, ref_mode`.

Decided in FL17 (docs/design/shared/open-points-2026-12/04-frob.md#fl17). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F12.

no-story: the story behind it is the decision page; this ticket builds one part of it.
