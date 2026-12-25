+++
id = "01MAPT9X1F958DYC81CVQG5ZXM"
title = "The settings of one computer stand outside of the repository"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR67NSPJH9BMN0FYNVP8Y"
reporter = "lognd"
created = "2026-12-25T14:39:58Z"
updated = "2026-12-25T14:39:58Z"
idempotency_key = "open-2026-12-F51"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-config/**", "docs/reference/config/**", "crates/frob-worktree/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9662FNWWQSKVB2GE981V"

[[acceptance]]
text = "Only `free` settings, paths of programs, the name one acts under and `[sync] remote` may stand there; one with a direction is refused with that reason, except the paths `[tests] python`, `dotnet` and `unity_editor`; `[claims]` never may"
bound = false

[[acceptance]]
text = "`config show` names the file that a value comes from"
bound = false

[[acceptance]]
text = "The path of a program of one's own (today `FROB_GRIMBLE`) has its place there"
bound = false
+++

`frob/local.toml` in git's folder of the clone, or in the user's own settings folder, has the form of `frob.toml`. All worktrees of the clone read it; it is never sent and never read on GitHub.

Words: local.toml.

Decided in FL31 (docs/design/shared/open-points-2026-12/04-frob.md#fl31). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F51.

no-story: the story behind it is the decision page; this ticket builds one part of it.
