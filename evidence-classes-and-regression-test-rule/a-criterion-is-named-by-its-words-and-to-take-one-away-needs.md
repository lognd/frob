+++
id = "01MAPT9TJD3FFHP05NG3AJ7CTA"
title = "A criterion is named by its words, and to take one away needs a yes"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-25T14:39:55Z"
updated = "2026-12-25T14:39:55Z"
idempotency_key = "open-2026-12-F13"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-ledger/**", "crates/frob-evidence/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9G15AHEPK3ZAX1PJ77XK"

[[links]]
kind = "blocked-by"
target = "01MAPT9SAG0JTP30VANRGEMTAR"

[[acceptance]]
text = "After a criterion is removed no proof moves to another one"
bound = false

[[acceptance]]
text = "Rewording is one removed and one added; both need a reason and, before the ticket closes, a yes for `ticket:K` from somebody else"
bound = false

[[acceptance]]
text = "The rule that compares who holds the ticket is gone"
bound = false

[[acceptance]]
text = "All evidence of the ledger is converted, and `ticket doctor` shows the same findings before and after"
bound = false

[[acceptance]]
text = "It changes what the ledger stores: the number of FL17 goes up in this change, and the conversion comes with it"
bound = false
+++

Evidence is stored with a short sum of the sentence, not with its number. `--accepts 2` is still typed, and the answer repeats the sentence.

Decided in FL17 (docs/design/shared/open-points-2026-12/04-frob.md#fl17). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F13.

no-story: the story behind it is the decision page; this ticket builds one part of it.
