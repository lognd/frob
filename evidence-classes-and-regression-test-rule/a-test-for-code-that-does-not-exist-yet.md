+++
id = "01MAPT9NDZRB87ZT1QVDR265C4"
title = "A test for code that does not exist yet"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-25T14:39:50Z"
updated = "2026-12-25T14:39:50Z"
idempotency_key = "open-2026-12-F33"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-directives/**", "crates/frob-tests/**", "crates/frob-evidence/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8PBAGJBZ1NB17R2Z5V4R"

[[acceptance]]
text = "The ticket K hears of the test in its own check before it lands"
bound = false

[[acceptance]]
text = "K cannot close while the mark stands"
bound = false

[[acceptance]]
text = "A mark without a `todo` is what it is today: a skipped test that proves nothing"
bound = false

[[acceptance]]
text = "It helps only when the test has never passed on the base; K is another ticket, and it can neither close nor be dropped while the test is off"
bound = false
+++

The runner's own mark (`xfail(strict=True)`, `#[ignore = ".."]`, `it.skip`) with `frob:todo K` above it. `frob:pending` is not built and `non_passing_counts` goes. 5J61JYM closes with it.

Words: frob:todo.

Decided in FL14 to FL28, small point 7 (docs/design/shared/open-points-2026-12/04-frob.md#fl14 to #fl28, small point 7). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F33.

no-story: the story behind it is the decision page; this ticket builds one part of it.
