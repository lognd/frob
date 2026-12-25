+++
id = "01MAPT9R1ZK8MF0JTJN7AXYM4K"
title = "How far a repository goes along: a number that `check` holds it to"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "lognd"
created = "2026-12-25T14:39:53Z"
updated = "2026-12-25T14:39:53Z"
idempotency_key = "open-2026-12-F25"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-check/src/ladder.rs", "crates/gob-check/src/adoption*.rs", "crates/frob/src/init/**", "docs/design/shared/adoption.md"]

[[links]]
kind = "blocked-by"
target = "01MAPT97G62Z9T07K1FMW164ED"

[[links]]
kind = "blocked-by"
target = "01MAPT9QCJ67RNQK5BFQT44EGV"

[[acceptance]]
text = "The table of levels 0 to 5 in adoption.md says per level what `check` looks for, and a fixture per level breaks each promise once"
bound = false

[[acceptance]]
text = "A lower number than on the base is a looser setting"
bound = false

[[acceptance]]
text = "A missing tool is a hint in `next`, at most one per language and job, quiet with `quiet_below` and a reason until twice as many files lack such a tool"
bound = false

[[acceptance]]
text = "`ADOPT-CLAIM`, `ADOPT-REGRESS`, `TOOL003` and `baseline.file` are gone from the pages"
bound = false

[[acceptance]]
text = "`init` writes level 0 and no list of reviewers, and overwrites nothing: where a workflow of that name is there it writes `frob-quick.yml` or `frob-full.yml`, `[ci]` names them, and for a team's own workflow it prints the last job to paste. It takes `--with ci|tickets|release|grimble|crunk`, `--branch`, `--agent`, `--fix`, `--remove-hooks` and `--dry-run`. `--with ci` writes `quick` and `full` for the languages it finds, level 1 and the block in `AGENTS.md`; `--with tickets` makes the branch and writes level 2; `--agent claude` writes `.claude/settings.json` and one line into `CLAUDE.md`"
bound = false

[[acceptance]]
text = "A repository without a `full` workflow, or without a ledger, can do what FL25 says; what is missing is named with the file to write"
bound = false

[[acceptance]]
text = "`init --with release` writes `build.yml` and `publish.yml` with the files that this product ships, a first `SECURITY.md`, and `if: github.repository == ...` where a copy must not start them"
bound = false

[[acceptance]]
text = "`--with ci` writes the job of the slow lane that measures the rows of `[[budget]]`"
bound = false

[[acceptance]]
text = "That the branch demands the check, and a commit there that names no ticket, are lines in `frob next` and no part of a level"
bound = false
+++

`init` writes level 0. `[adoption] level` is a promise; LADDER001 is the only id for a promise that does not hold.

Words: adoption.level.

Rules: LADDER001.

Takes away: `frob ticket branch init`, `frob init` `--adoption-level` `--driver-command` `--fix-driver`, `[adoption] hints`, `[adoption] skip`, `[adoption.skip] capability, reason, ticket`.

Decided in FL25 (docs/design/shared/open-points-2026-12/04-frob.md#fl25). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F25.

no-story: the story behind it is the decision page; this ticket builds one part of it.
