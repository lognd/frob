+++
id = "01MAPT97G62Z9T07K1FMW164ED"
title = "A change to the checks: stricter counts at once, looser needs a yes"
type = "story"
category = "todo"
priority = "high"
points = 5
parent = "01MA2PT5ATN4V1E5KH7P98QESV"
reporter = "lognd"
created = "2026-12-25T14:39:36Z"
updated = "2026-12-25T14:40:49Z"
idempotency_key = "open-2026-12-F15"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-config/**", "crates/gob-check/src/gate001.rs", "crates/gob-check/src/trust_from.rs", "crates/frob-check/**", "crates/frob/src/config_cmd.rs"]

[[links]]
kind = "blocked-by"
target = "01MAPT96VKWFTN754M6AVBJXE0"

[[acceptance]]
text = "The table of FL19 (new tool, stricter, looser, changed script, new program) is a test"
bound = false

[[acceptance]]
text = "A script counts with everything in its folder; `npm run`, `make`, `sh -c` and a cargo alias as the program of a stage are refused"
bound = false

[[acceptance]]
text = "The list of reviewers, `[land] untested_max` and the workflows always come from the base; a changed workflow needs its yes before the full run"
bound = false

[[acceptance]]
text = "The pinned checker always runs; for a ticket that changes a rule of the program the one built from its own tree runs as well, and what only that one finds counts too"
bound = false

[[acceptance]]
text = "`frob config diff --base REF` shows the table before the push"
bound = false

[[acceptance]]
text = "grimble and crunk alone do the same against `--base`"
bound = false

[[acceptance]]
text = "The list of files that could blind the tests ships with the program, one row per tool; `[ci] needs_review` adds a project's own files, `ci.yml` is on it"
bound = false

[[acceptance]]
text = "The stage `cargo dev gen all --check` leaves `frob.toml` in this change; until F16 (~CTBW2QM) the workflow runs it as a step"
bound = false

[[acceptance]]
text = "The values are compared, not the text: the file of the base as the program of the base reads it, the file of the ticket as the program of the ticket reads it. So order means nothing, and a new version whose default is looser shows up like any other change"
bound = false

[[acceptance]]
text = "`timeout_secs` and `quiet_below` are `free`, a higher `budget_ms` is looser, `[agent] items` and `hooks` are `any`; where a setting names a file, a change of that file counts"
bound = false

[[acceptance]]
text = "The subject is the address of the value: `config:check.max_file_bytes`, for a row `config:check.tool.tsc@web`"
bound = false

[[acceptance]]
text = "For each setting with a direction one test holds an example that is looser and one that is not; `any` needs one of a change"
bound = false

[[acceptance]]
text = "When a setting is new or gone, both programs run, the pinned one and the one of the ticket's tree, each with the file it can read"
bound = false

[[acceptance]]
text = "The base is the merge base; a change that only `dev-next` made is not this ticket's"
bound = false

[[acceptance]]
text = "A new or changed row of the project's own pack needs the yes for `pack:own`; the packet shows the calls it answers for and what falls silent"
bound = false

[[acceptance]]
text = "A tracked file that `.gitignore` names is CFG004; `.ignore` is not read; new files under an `exclude` that was there already are counted as `excluded=N` and shown to the reviewer"
bound = false

[[acceptance]]
text = "A missing yes is GATE001 and counts in `errors=` like any other finding"
bound = false
+++

F46 (~2GE981V) brings the direction of each setting; this ticket compares and asks. The run takes what a ticket adds or tightens; for what is looser, gone or unclear the version of `dev-next` judges until somebody else says yes. 8V3EZNN, 7YRJCN8, EFZRD12 and Z240BGT become this ticket.

Words: config diff.

Rules: GATE001.

Decided in FL19 (docs/design/shared/open-points-2026-12/04-frob.md#fl19). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F15.

no-story: the story behind it is the decision page; this ticket builds one part of it.
