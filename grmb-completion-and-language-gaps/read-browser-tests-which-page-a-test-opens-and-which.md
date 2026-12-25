+++
id = "01M9X0E9PQ93Y1NTN7Y4E4EN76"
title = "Read browser tests: which page a test opens and which controls it uses"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-15T14:06:58Z"
updated = "2026-12-25T14:42:29Z"

[[acceptance]]
text = 'A Playwright test that opens `/basket` and clicks `data-id="buy"` proves the step on that page'
bound = false

[[acceptance]]
text = "A test whose address is put together at run time is Unresolved and says where"
bound = false
+++

A step on a page counts as reached when a browser test opens its page and uses its controls. The reader takes Playwright and Testing Library tests: the address or the page object that is opened, `getByRole` and `data-id`, and the helpers `snapshot("page.view")` and `tryControls` of crunk. What it cannot read is Unresolved. Needs 7NNQ0GC.

Why this text is new: D33 needs it: without this reader no browser test can prove a step on a page. Decided in D33 (docs/design/grimble/review-2026-12/01-decisions.md#d33). The old text stands in the history of this ticket.
