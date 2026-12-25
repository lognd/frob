+++
id = "01MA2YSS8B0SHHKATNAXNSAJAT"
title = "language v3 slice docs: Docs for language v3: LANGUAGE page, grammar EBNF delta, tutorial pages and generated references updated"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2YRZBT87P5XFCVEWKG0SQ7"
reporter = "lognd"
created = "2026-12-17T21:33:44Z"
updated = "2026-12-25T14:48:27Z"

[[acceptance]]
text = "The slice is implemented per the decided spellings, tested, and lands on dev-next with frob check clean for its crates"
bound = false

[[acceptance]]
text = "The tutorial page `connect` shows one worked model with all four parts (a node with a grant, a flow, a goal, a test that proves the goal), and a test runs its blocks one after the other in one repository: the check fails until each part is there"
bound = false

[[acceptance]]
text = "A tutorial block, run on a committed model, shows FLOW015 for a contract whose shape nobody has recorded yet"
bound = false
+++

Blocked until the owner decision ticket 01MA2YSG03XEBF6DVMTN1K6439 is answered. Source: docs/design/grimble/language-v3-exploration.md sections 12 and 13.
