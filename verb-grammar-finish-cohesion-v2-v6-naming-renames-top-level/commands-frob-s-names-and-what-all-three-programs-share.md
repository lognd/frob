+++
id = "01MAPT923V2XA985AHVHQNBX4F"
title = "Commands: frob's names, and what all three programs share"
type = "story"
category = "todo"
priority = "high"
points = 8
parent = "01MAFZ4E1R8GHF1WN3K9WVJV9T"
reporter = "lognd"
created = "2026-12-25T14:39:30Z"
updated = "2026-12-25T14:40:46Z"
idempotency_key = "open-2026-12-F20"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob/**", "crates/gob-cli/**", "crates/gob-product/**", "crates/gob-serve/**", "docs/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8SQZK0QVZ65TX67386VG"

[[links]]
kind = "blocked-by"
target = "01MAPT905878VPJXAJ6A4ARQGS"

[[links]]
kind = "blocked-by"
target = "01MAPT91EWW5SSDVAN3D68TRGQ"

[[acceptance]]
text = "`frob --help` lists exactly what the table lists as existing after this ticket"
bound = false

[[acceptance]]
text = "Each command has a list `guesses`; an old or likely name ends with exit 2 and the line to type, and never runs"
bound = false

[[acceptance]]
text = "Help, tutorials, hooks, `AGENTS.md`, workflows and pages use no name that is gone, except below `docs/design` and `docs/audits`; a test runs every command that a page shows with `--help`"
bound = false

[[acceptance]]
text = "The tools of `serve` are made from the list of commands: each one that only reads"
bound = false

[[acceptance]]
text = "`agent run` joins `agent digest`, `agent heavy` and `agent profile`; `[notify]` goes"
bound = false

[[acceptance]]
text = "`check` takes `--only ID`, `--ticket K`, `--base REF`, `--release`, `--fix` (with it `--dry-run`) and `--timing`, frob and grimble also `--skip-tools`. It reads no `CI` variable; a plain `check` says how many rules wait for `--release`; `--gate`, `--profile`, `--quick`, `--widen`, `--allow-concurrent` and `--fail-on` go"
bound = false

[[acceptance]]
text = "A second full check in one worktree waits for the first and says for which process and since when; after 9 minutes it gives up with exit 3. `--only` waits for nobody"
bound = false

[[acceptance]]
text = "The permissions that `init --agent` writes come from the same marks in the list of commands as the tools of `serve`: `check` can write, so an agent reaches it through `serve`, and a test compares the two"
bound = false

[[acceptance]]
text = "CI012 compares commands and flags in workflows, scripts, packaging and the texts of the hooks with the program"
bound = false

[[acceptance]]
text = "`agent install --agent NAME` writes what stands in `[agent]` on the default branch, and without `frob trust` only frob's own hook lines"
bound = false

[[acceptance]]
text = "`ticket triage decline` and `ticket triage duplicate` stand in `guesses` and lead to `drop` and `close --duplicate-of`"
bound = false

[[acceptance]]
text = "A test reads the line `Takes away:` of every landed ticket of the plan and fails while one of its names is still in the program"
bound = false
+++

08-commands.md says what each of the 196 commands becomes and, in the column "goes with", which ticket does it. This ticket takes away only names of frob whose replacement runs on that day. Every other old name goes in the ticket that brings its replacement; grimble's names are F41 (~TQ11TP4), crunk's C25 (~CPFSV1Y). Builders go on with the program that is installed on their computer, so nobody waits.

Words: guesses, --release, --only.

Takes away: `frob agent digest`, `frob agent heavy`, `frob agent profile`, `frob agent status`, `frob agent sync`, `frob migrate`, `frob profile set`, `frob profile show`, `frob rule fix`, `frob teach reset`, `frob ticket evidence fetch`, `frob ticket triage decline`, `frob ticket triage duplicate`, `frob ticket usage`, `frob agent install` `--check`, `frob check` `--allow-concurrent` `--fail-on` `--profile` `--quick` `--trust-from` `--widen`, `frob doctor` `--sorries`, `[check] fail_on`, `[check] telemetry`, `[check] fix_requires_scope`, `[gc] land_target_budget_gb`, `[ui] teach`.

Decided in FL23, CK15 (docs/design/shared/open-points-2026-12/04-frob.md#fl23; docs/design/shared/open-points-2026-12/01-crunk.md#ck15). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F20.

no-story: the story behind it is the decision page; this ticket builds one part of it.
