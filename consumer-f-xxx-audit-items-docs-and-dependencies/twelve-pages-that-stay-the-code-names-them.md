+++
id = "01MANM4S3SCTH92VYRT0NHCK03"
title = "Twelve pages that stay: the code names them"
type = "chore"
category = "todo"
priority = "medium"
points = 2
parent = "01M4H0WWHV461NXWVCCNKAH3YP"
reporter = "lognd"
created = "2026-12-25T03:33:04Z"
updated = "2026-12-25T03:33:04Z"
idempotency_key = "pages-2026-12-PN03"
labels = ["no-story"]
scope = ["crates/frob-evidence/examples/import_v1.rs", "crates/frob-land/src/verb.rs", "crates/grimble-bind/src/behaviour.rs", "crates/grimble-bind/src/lib.rs", "crates/grimble-check/src/coh_pass.rs", "crates/grimble-ci/src/lib.rs", "crates/grimble-lints/src/neat/mod.rs", "crates/grimble-model/src/binding.rs", "crates/grimble-model/src/model.rs", "crates/grimble-model/src/parse.rs", "crates/grimble-model/src/parse/plan.rs", "crates/grimble-model/src/plan_check.rs"]

[[links]]
kind = "blocked-by"
target = "01MANM4QMKTSESMQNRHGB57GZF"

[[acceptance]]
text = "Each page of `pages.name_in_code` is named in full (`docs/...`) by the file beside it in the list, or by a better one"
bound = false

[[acceptance]]
text = "Nothing but comment lines changes"
bound = false
+++

The code cites the page they were cut from, for example `grmb-spec 11.1` (194 citations of that page), and the text stands in another file. One comment line per page, in the file it explains. The list `pages.name_in_code` proposes a file for each. Decision text with a snippet: docs/design/shared/pages-2026-12/README.md (PG1).

Plan: docs/design/shared/pages-2026-12/README.md, key PN03. The file tickets.json beside it names the ticket behind each key.
No story: upkeep of this repository's own pages and checks.
