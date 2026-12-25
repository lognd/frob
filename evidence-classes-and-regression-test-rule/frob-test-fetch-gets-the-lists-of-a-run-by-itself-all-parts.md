+++
id = "01MAPTA0V0W7QSKGP3PDC6EE48"
title = "`frob test fetch` gets the lists of a run by itself, all parts of them, and the shots"
type = "story"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-25T14:40:02Z"
updated = "2026-12-25T14:40:02Z"
idempotency_key = "open-2026-12-F54"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-tests/**", "crates/frob-evidence/**", "crates/gob-dev/**", ".github/workflows/**"]

[[links]]
kind = "blocked-by"
target = "01MAMTBSRH0XM7FZAM6A9JS95F"

[[links]]
kind = "blocked-by"
target = "01MAPT9ZKM34MHF39S5DD1WMSJ"

[[acceptance]]
text = "`frob test fetch --commit SHA` finds the run of this commit, also one that is still running, and brings the lists of all parts; whether it is over says its `result-<attempt>.json` (F48 (~RTR9H3Q)), and `run.json` goes. `--wait 9m` waits for a run that is not over, and `--from DIR` stays for a folder that is there already"
bound = false

[[acceptance]]
text = "Each partial list says how many parts there are, which it is, and how many tests the runner listed before it split. After a red run the lists of both systems can still be fetched"
bound = false

[[acceptance]]
text = "It writes the shots of the pages and the captured parts into one folder that `frob approve page:NAME.VIEW` reads; shots of another commit are refused"
bound = false
+++

The first half is built (A9JS95F): each part uploads its list, and `frob test fetch --commit SHA --from DIR` reads a folder that somebody downloaded by hand. Then nobody downloads anything by hand, and a list says whether it is whole.

Words: test fetch --wait.

Decided in FL28, CK10 (docs/design/shared/open-points-2026-12/04-frob.md#fl28; docs/design/shared/open-points-2026-12/01-crunk.md#ck10). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F54.

no-story: the story behind it is the decision page; this ticket builds one part of it.
