+++
id = "01MAPTB5J1V0VJTTPERCPFSV1Y"
title = "crunk: the commands of CK15"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:40:39Z"
updated = "2026-12-25T14:40:39Z"
idempotency_key = "open-2026-12-C25"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk/**", "docs/reference/cli/crunk.md", "docs/guides/**", "docs/tutorial/crunk/**"]

[[links]]
kind = "blocked-by"
target = "01MAPTADB0TSGFGNC810CPH1WX"

[[links]]
kind = "blocked-by"
target = "01MAPTB30MZZZCE1PWA2NJJ9RN"

[[acceptance]]
text = "`crunk --help` lists exactly the commands of the table"
bound = false

[[acceptance]]
text = "The reference page is generated again; the tutorial and the guides use no command that is gone"
bound = false

[[acceptance]]
text = "`crunk check --release` asks what CK10 rule 8 says; `crunk status` has the view `law`"
bound = false

[[acceptance]]
text = "`crunk render FILE#VIEW` takes `--device`, `--size` and `--axis`; `crunk export NAME` takes `--out`; `crunk tokens` has no `--target`"
bound = false

[[acceptance]]
text = "Every path in the JSON of a command has forward slashes, on Windows too"
bound = false

[[acceptance]]
text = "One command lists every rule of crunk, also with no pack switched on, and no message names a path that an installed user does not have"
bound = false
+++

08-commands.md lists what becomes of each of the 38 commands. A command that goes does not run any more; it is answered with the right one (the list `guesses`).

Words: show, diff, approve, reject.

Takes away: `crunk agent brief`, `crunk cache ls`, `crunk cache prune`, `crunk design edit`, `crunk design list`, `crunk design new`, `crunk gallery check`, `crunk gallery enumerate`, `crunk tokens extract`, `crunk render` `--engine` `--jobs` `--out` `--platform` `--scenes` `--screen` `--state`.

Decided in CK15 (docs/design/shared/open-points-2026-12/01-crunk.md#ck15). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C25.

no-story: the story behind it is the decision page; this ticket builds one part of it.
