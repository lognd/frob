+++
id = "01MAPTAZ4321ZV66ZADMQQNTEF"
title = "A hole that nobody may see yet: repaired in a private copy, `release cut V --from PLACE`"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01M4065Y4N6DQG30TRSP2QNP8T"
reporter = "lognd"
created = "2026-12-25T14:40:33Z"
updated = "2026-12-25T14:40:33Z"
idempotency_key = "open-2026-12-F59"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-release/**", "crates/frob/src/ticket/**", "SECURITY.md", ".github/workflows/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT9YZ9GMZFTR0RFCBSR4E7"

[[acceptance]]
text = "`release cut V --from PLACE` takes the new commits of `release/X.Y` and the folders of the tickets they name and sends both in one `push --atomic`; a test does the whole of FL35 with two local repositories"
bound = false

[[acceptance]]
text = "It refuses and sends nothing when `release/X.Y` here has a commit that the copy lacks, when the copy has no green run for exactly this commit, or when GitHub does not answer; `--dry-run` prints every file, test name and text that would become readable"
bound = false

[[acceptance]]
text = "In the copy `release cut` says that nothing is tagged and nothing published there; workflows with a clock and the one that publishes start only in the repository of the owner"
bound = false

[[acceptance]]
text = "`frob ticket new --type security` prints one line: this ledger is public, a hole in a published version that nobody knows yet goes the way of SECURITY.md. It stops nothing"
bound = false

[[acceptance]]
text = "SECURITY.md has the three questions of FL35, the commands, and nothing that no longer exists"
bound = false

[[acceptance]]
text = "Afterwards the repair goes to `dev-next` with `-x`, first and alone"
bound = false
+++

Between 5 and 24 December 2026 five security repairs could be read here 53 to 203 hours before the version that holds them. The copy is an ordinary private repository with its own ledger and runs; one command brings commits and ticket out together.

Words: release cut --from.

Decided in FL35 (docs/design/shared/open-points-2026-12/04-frob.md#fl35). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F59.

no-story: the story behind it is the decision page; this ticket builds one part of it.
