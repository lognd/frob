+++
id = "01MAPT94NACX556J58XTQ11TP4"
title = "Commands: grimble's names"
type = "task"
category = "todo"
priority = "high"
points = 3
parent = "01MAFZ4E1R8GHF1WN3K9WVJV9T"
reporter = "lognd"
created = "2026-12-25T14:39:33Z"
updated = "2026-12-25T14:39:33Z"
idempotency_key = "open-2026-12-F41"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/grimble/**", "docs/reference/cli/grimble.md", "docs/tutorial/grimble/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT923V2XA985AHVHQNBX4F"

[[acceptance]]
text = "`grimble --help` lists exactly what the table lists as existing, and an old name ends with exit 2 and the line to type"
bound = false

[[acceptance]]
text = "`vet refresh` is `vet update`; a list of known bad packages that is missing or too old is `not_run=1(vet)` and no finding; `grimble init --with ci` writes `grimble vet update` as a step; vetting is on where the lock file is there"
bound = false

[[acceptance]]
text = "Help, tutorial, hooks and pages use no name that is gone"
bound = false

[[acceptance]]
text = "`grimble status` has the views `vmodel`, `plan`, `law` and `docs`, each with `--format json|md`; it says for each node what is new, wider, narrower or gone since the base; `--view sorry` and `--view matrix` go"
bound = false

[[acceptance]]
text = "`graph show --json` without an item prints the whole graph"
bound = false
+++

The rows of grimble in 08-commands.md whose replacement exists on that day. The others go with the ticket that brings theirs, as the column "goes with" says.

Words: vet update.

Rules: VET002.

Takes away: `grimble rule check`, `grimble rule fix`, `grimble scenario trace`, `grimble vet refresh`, `grimble check` `--fail-on` `--summary`, `grimble graph show` `--mermaid`, `grimble scenario show` `--prose`.

Decided in FL23 (docs/design/shared/open-points-2026-12/04-frob.md#fl23). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F41.

no-story: the story behind it is the decision page; this ticket builds one part of it.
