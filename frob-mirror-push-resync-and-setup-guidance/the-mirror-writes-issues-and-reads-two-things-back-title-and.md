+++
id = "01MAPTAJ20Z4M7F8BD9HEETH8G"
title = "The mirror writes issues and reads two things back: title and summary"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01M6FW58SKZYQ8GM8WMDEPMD5N"
reporter = "lognd"
created = "2026-12-25T14:40:19Z"
updated = "2026-12-25T14:40:19Z"
idempotency_key = "open-2026-12-F14"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-mirror/**", "crates/frob/src/mirror_*.rs"]

[[links]]
kind = "blocked-by"
target = "01MAPT9GNT5H0525EZ2VXG6BM5"

[[acceptance]]
text = "`accept` takes exactly the revision that was seen, and asks for `--revision R` or `--ticket` when several things are open. It compares the text in GitHub's history with frob's last text; if the ticket changed at the same lines, both are shown and nothing is written"
bound = false

[[acceptance]]
text = "Headings, criteria, evidence, links and labels are put back, and the answer names them"
bound = false

[[acceptance]]
text = "`[mirror] bot_ids` names the app; a token of another account is `E-MIRROR-NOT-BOT`, and an empty list writes nothing: `E-MIRROR-NO-BOT`, with the finished line"
bound = false

[[acceptance]]
text = "It never writes to an issue it did not create, and writes no second issue for a ticket with an alias of the form `#412`; an old number such as `T-6591` does not count"
bound = false

[[acceptance]]
text = "`FROB_MIRROR_KEY`, `kid`, `[mirror] repo` and `--repo` are gone"
bound = false

[[acceptance]]
text = "Anybody who may write tickets may accept, also the one who made the edit"
bound = false

[[acceptance]]
text = "It changes what the ledger stores: the number of FL17 goes up in this change, and the conversion comes with it"
bound = false
+++

Only the workflow writes, only into its own repository. An edit on GitHub becomes one event of the kind `proposal` (issue, field, revision, a sum of the text, the number of the editor's account, the time) and waits in triage; `ticket triage accept` takes exactly the revision that was seen. The key of our own, the signature in the text and the second target go.

Words: bot_ids, ticket triage.

Takes away: `frob mirror recreate`, `frob ticket proposals accept`, `frob ticket proposals decline`, `frob ticket proposals list`, `[mirror] kid, repo`.

Decided in FL18 (docs/design/shared/open-points-2026-12/04-frob.md#fl18). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F14.

no-story: the story behind it is the decision page; this ticket builds one part of it.
