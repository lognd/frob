+++
id = "01MA2NMMRQJBP5DNJ5B8VGYP6H"
title = "An action in a workflow is vetted like a package, and no ban passes in silence"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-17T18:53:38Z"
updated = "2026-12-25T14:44:34Z"

[[acceptance]]
text = "A new `owner/action@sha`, also a new sha of a known one, is VET001 once for the repository, and `vet:owner/action@sha` with all 40 digits ends it"
bound = false

[[acceptance]]
text = "Without a sha it is CI001"
bound = false

[[acceptance]]
text = "`docker://` needs a digest, `./` is our own code"
bound = false

[[acceptance]]
text = "The reviewer's packet asks whether the commit belongs to a tag of the action itself or only to a fork"
bound = false

[[acceptance]]
text = 'What an action does is a row (`action = [{ name = "acme/deploy", does = ["net.connect"] }]`), and the yes covers the row'
bound = false

[[acceptance]]
text = "`never` names every package (also one in the baseline or under `accept`), program and action that nobody has answered for, and prints `holds, assuming vet:..` where a row does"
bound = false
+++

`grimble vet` reads `uses:` like a lock file. `gha.action` leaves the rows of `process.spawn` and `net.connect`, and the 86 lines leave `design/model.grmb`. A `never NODE uses ..` is Unresolved as long as the node uses something nobody has answered for. See D62. The two other wishes of this ticket: an unknown language such as `.cup` is one finding per language, and `check --only CAP` goes on ending with 1 on an Unresolved, because that is a no (FL24).

Why this text is new: D62. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
