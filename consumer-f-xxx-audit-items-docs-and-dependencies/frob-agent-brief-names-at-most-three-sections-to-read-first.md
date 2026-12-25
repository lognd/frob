+++
id = "01MANM54J41GP8EMAZBMZ4RDJK"
title = "`frob agent brief` names at most three sections to read first"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:16Z"
updated = "2026-12-25T03:33:16Z"
idempotency_key = "pages-2026-12-PN18"
labels = ["no-story"]
scope = ["crates/frob/src/agent_cmd.rs", "crates/frob/**", "crates/frob-ledger/src/brief.rs"]

[[links]]
kind = "blocked-by"
target = "01MANM52NXE6A4PHTDN9GDNX2C"

[[acceptance]]
text = "Given a ticket whose scope holds crates/gob-check/src/sibling_doc.rs, then its brief names docs/design/shared/sibling-contract.md#3-the-document"
bound = false

[[acceptance]]
text = "Never more than three, and only path and title, never the text"
bound = false

[[acceptance]]
text = "A folder of the ticket below docs/scratch is named as well"
bound = false
+++

First the sections of the items whose code the ticket touches, then the design sections that the touched files cite, the most cited first (576 such citations on 71 pages exist today). Decision text with a snippet: docs/design/shared/pages-2026-12/README.md (PG5).

Plan: docs/design/shared/pages-2026-12/README.md, key PN18. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks.
