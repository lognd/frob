+++
id = "01MAPTA1EYSSZTPB35PJNJ6GVN"
title = "A test run proves something only when its lists are complete"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-25T14:40:02Z"
updated = "2026-12-25T14:40:02Z"
idempotency_key = "open-2026-12-F29"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-tests/**", "crates/frob-evidence/**", ".github/workflows/**"]

[[links]]
kind = "blocked-by"
target = "01MANH38DEHX9CY3VPRYM52KS9"

[[links]]
kind = "blocked-by"
target = "01MAPT9GNT5H0525EZ2VXG6BM5"

[[links]]
kind = "blocked-by"
target = "01MAPT9SAG0JTP30VANRGEMTAR"

[[links]]
kind = "blocked-by"
target = "01MAPTA0V0W7QSKGP3PDC6EE48"

[[acceptance]]
text = "A system with a missing part closes nothing, and the view says that the next full run covers it; the same part missing in two finished runs in a row counts as a red run"
bound = false

[[acceptance]]
text = "Met: passed on every system that ran it and on at least one; a criterion that names a system needs the pass from there"
bound = false

[[acceptance]]
text = "The same body under a new name that passed is a rename and needs nothing; any other test that is gone, and one that holds fewer assertions than on the base, needs `ticket evidence waive K --test NAME` (or a pattern, when the code under test went too) with a reason and a yes"
bound = false

[[acceptance]]
text = "The list `before` (YM52KS9) is the proof of a bug, an incident or a security ticket (`regression_types`): `fail` there and `pass` in the ordinary lists. A tree that does not build is repaired once; a test that fails there only because a name is missing is the weaker proof, the ticket says which one it is, and the quality view counts those apart"
bound = false

[[acceptance]]
text = "`ticket new --type bug` asks for `--caused-by`: a ticket, a commit (turned into its ticket) or `unknown`"
bound = false

[[acceptance]]
text = 'A local run is shown as "bound, passed here"'
bound = false

[[acceptance]]
text = "Only a run on GitHub closes something; what a computer at home ran shows as `passed here` and counts only where no workflow tests the branch"
bound = false

[[acceptance]]
text = "A limit in time or size (FL27) is a row of `[[budget]]`; it is met when the slow lane, or without one the full run, has measured the command after the landing and the median is at most the number; it is never waived"
bound = false

[[acceptance]]
text = "Assertions are counted for the ticket as a whole: one that moved to another test is not missing"
bound = false

[[acceptance]]
text = "It changes what the ledger stores: the number of FL17 goes up in this change, and the conversion comes with it"
bound = false

[[acceptance]]
text = "A ticket that only replaces what a test expects (the text of an assertion, a snapshot, a file of data) needs one more assertion that reaches a changed line, or a yes to `ticket:K` with old and new value side by side"
bound = false

[[acceptance]]
text = "A test that was red in a full run before the landing and green after it is a proof only when it came with the ticket or its criterion names it"
bound = false
+++

Each partial list says how many parts there are, which it is, and how many tests the runner listed before it split. `sync` joins them and writes the results. 53BEMST (a test that vanished) is part of this.

Words: evidence waive --test, --caused-by.

Takes away: `[pm.evidence] summary_sources`, `[tests] non_passing_counts`.

Decided in FL28 (docs/design/shared/open-points-2026-12/04-frob.md#fl28). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F29.

no-story: the story behind it is the decision page; this ticket builds one part of it.
