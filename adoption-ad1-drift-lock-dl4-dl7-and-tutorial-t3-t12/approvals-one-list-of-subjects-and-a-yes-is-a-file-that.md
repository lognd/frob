+++
id = "01MAPT96VKWFTN754M6AVBJXE0"
title = "Approvals: one list of subjects, and a yes is a file that lands with its change"
type = "story"
category = "todo"
priority = "high"
points = 8
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "lognd"
created = "2026-12-25T14:39:35Z"
updated = "2026-12-25T14:40:48Z"
idempotency_key = "open-2026-12-F08"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-ack/**", "crates/gob-review/**", "crates/grimble-bind/src/*approval*.rs", "crates/grimble-bind/src/grant_ack.rs", "crates/frob/src/approve_cmd.rs", "crates/grimble/src/approve*.rs"]

[[links]]
kind = "blocked-by"
target = "01MAPT95CPPV3CPN1T5R88V2B3"

[[links]]
kind = "blocked-by"
target = "01MAPT9662FNWWQSKVB2GE981V"

[[acceptance]]
text = "The list of subjects of FL21 is closed, with those of the model (the word of the item and its name, and `model:FILE`), `game`, and actions under `vet:`; every one has a test with a yes and a changed state"
bound = false

[[acceptance]]
text = "The reviewer is listed on the base (`[reviewers.NAME]` with `emails` for a person or `model` for an agent) and is no author of the change; a permission that starts processes, runs code or reaches any host needs two from different models"
bound = false

[[acceptance]]
text = "`approve` takes any number of subjects, or the list that `stale` printed with `--reviewed-set D`; `--all`, `--grants`, `--vet`, `--principals` and `--revoke` go"
bound = false

[[acceptance]]
text = "A permission that stands on the base under any node asks nothing after a rename; one rename asks 0 questions, not 89"
bound = false

[[acceptance]]
text = "Until the base lists a reviewer nothing waits, and every run prints how many exceptions nobody has reviewed"
bound = false

[[acceptance]]
text = "A box is `PAGE.VIEW#BOX`, and the rule begins after the last single colon: `accept:billing/close.py::run:acme::TXN001` is taken apart rightly"
bound = false

[[acceptance]]
text = "`frob init` writes no list of reviewers. `approve --override-self REASON` works only while the list of the base holds one person and nobody else, and is counted"
bound = false

[[acceptance]]
text = "An agent with a `command` answers only through `--review`; `--verdict FILE` is for one without, and its answer says `by hand`; a session of an agent never answers as a person: `E-APPROVE-AGENT`"
bound = false

[[acceptance]]
text = "A page under `docs/tutorial/` whose text differs from the base needs somebody else's yes, subject `doc:PATH`; `frob ack` there is refused and prints the `approve` line (the owner's ruling). N4FDCEP adds the pages that name a changed command or flag"
bound = false

[[acceptance]]
text = "A yes or a look that stands in a commit below a claim made with `--here` counts for nothing: whoever brought the change would have answered for it"
bound = false

[[acceptance]]
text = "A permission is an old one when the same node had it on the base, or when every file that needs it belonged to a node that had it"
bound = false

[[acceptance]]
text = "`use POLICY` in a node is the subject `node:NAME`"
bound = false

[[acceptance]]
text = "A repeated question is answered with `approve --reason TEXT`; `--claim` goes"
bound = false

[[acceptance]]
text = "A change of `AGENTS.md`, `CLAUDE.md` or a file they include needs a yes, because agents obey it"
bound = false
+++

The check compares with the base: what did not change asks nothing, and what did waits for a yes that lands as a file with its change. `ack` is always one's own look, `approve` always somebody else's yes. The form of the files comes with F42 (~R88V2B3), the no and the answers in the ledger with F45 (~RGEMTAR).

Words: approve, stale, --reviewed-set.

Rules: VET001 EXC018.

Takes away: `frob approve` `--ticket`, `frob stale` `--class`, `[review] max_output_bytes, require_verdict`.

Decided in FL21 (docs/design/shared/open-points-2026-12/04-frob.md#fl21). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F08.

no-story: the story behind it is the decision page; this ticket builds one part of it.
