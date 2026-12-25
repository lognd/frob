+++
id = "01MAPT9SAG0JTP30VANRGEMTAR"
title = "A no, and every answer about a ticket, a page, a law or a release, is an event in the ledger"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "lognd"
created = "2026-12-25T14:39:54Z"
updated = "2026-12-25T14:39:54Z"
idempotency_key = "open-2026-12-F45"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-ack/**", "crates/gob-review/**", "crates/frob-ledger/**", "crates/frob/src/approve_cmd.rs"]

[[links]]
kind = "blocked-by"
target = "01MAPT8QMJP4GTRJD6FC7ER33C"

[[links]]
kind = "blocked-by"
target = "01MAPT96VKWFTN754M6AVBJXE0"

[[acceptance]]
text = "`frob reject SUBJECT --reason TEXT` writes the no to every ticket that the change names. A change without a ticket gets no answer; the message prints `frob work K --here`"
bound = false

[[acceptance]]
text = "A no for this state and this claim beats every yes; a changed state or reason is a new question, and `approve --claim TEXT` answers it. Without frob a no that was deleted is `E-REVIEW-GONE`"
bound = false

[[acceptance]]
text = "Answers to `page:`, `part:`, `game`, `law:`, `release:` and `ticket:` are always events, yes and no alike; one about a ticket counts as long as the ticket's changes are the ones that were read"
bound = false

[[acceptance]]
text = "`stale` lists every yes, no and look that is open, for all three programs"
bound = false

[[acceptance]]
text = "It changes what the ledger stores: the number of FL17 goes up in this change, and the conversion comes with it"
bound = false

[[acceptance]]
text = "Each open question of a ticket is an entry in `about`, with its kind (`judge`, `removed`, `waive`, `surface`, `duplicate`, `drop`, `list`), its words and its reason. An answer covers the ones that stood in the packet and no later one"
bound = false

[[acceptance]]
text = "Dropping a ticket needs the yes to `ticket:K` when it has landed something, or when it is a bug, an incident or a security ticket that has left `triage`"
bound = false
+++

F08 (~AVBJXE0) brings the yes that lands as a file with its change. Every other answer is one event of the kind `answer`, with who, decision, claim, `because`, packet and `about`; those about `page:`, `part:`, `game` and `law:` stand in `.events/answers/`. A no cannot be one: the builder could delete it. And an answer to something that has landed has no change left that could carry a file.

Words: reject.

Takes away: `frob train drop`.

Decided in FL21 (docs/design/shared/open-points-2026-12/04-frob.md#fl21). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F45.

no-story: the story behind it is the decision page; this ticket builds one part of it.
