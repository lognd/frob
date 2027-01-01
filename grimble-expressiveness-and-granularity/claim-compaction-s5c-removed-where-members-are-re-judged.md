+++
id = "01MB9N5JXSFWQY6R0W4C93J93F"
title = "Claim compaction S5c: removed where-members are re-judged (CLAIM001) against the base member set"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M5XNHDQCQBE228DR8FZ3G6WK"
reporter = "lognd"
created = "2027-01-01T22:15:48Z"
updated = "2027-01-01T22:15:48Z"

[[acceptance]]
text = "Given a where claim that removes a member relative to the base model, when the check runs, then the removed member's CLAIM001 verdict is computed against the base and needs the class flow approval."
bound = false
+++

S5 restores base member entities in the bind model but grimble-model check.rs computes CLAIM001 without a base model. Also: the accept-on-parent fix line lists all members, not only refuted ones, because verdicts are not available in the check pass. See claim-compaction.md S5.
