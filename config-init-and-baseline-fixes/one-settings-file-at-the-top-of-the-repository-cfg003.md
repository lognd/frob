+++
id = "01MAPTA6TQ739E0Q8NCJK6VS88"
title = "One settings file, at the top of the repository (CFG003)"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAGAR67NSPJH9BMN0FYNVP8Y"
reporter = "lognd"
created = "2026-12-25T14:40:08Z"
updated = "2026-12-25T14:40:08Z"
idempotency_key = "open-2026-12-F58"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-config/**", "crates/gob-product/src/workspace.rs", "crates/gob-check/src/version_bump.rs", "crates/frob-release/**", "crates/crunk-spec/**", "frob.toml"]

[[links]]
kind = "blocked-by"
target = "01MAPTA65VKWYB79PSN7R880N0"

[[acceptance]]
text = "The example of FL34 is a fixture with its printed output; started in `admin/` all three programs read the file at the top; without git it is the highest folder with one, and a submodule is a repository of its own"
bound = false

[[acceptance]]
text = "Any other tracked `frob.toml`, `grimble.toml` or `crunk.toml` that `[check] exclude` does not name is CFG003; nothing in it is read, and the message says for each of its settings where it belongs"
bound = false

[[acceptance]]
text = "`[workspace] members`, `nested_config_dirs` and `nested_roots` are gone; the 122 test files of this repository that are not excluded yet are"
bound = false

[[acceptance]]
text = "REL002 judges every tracked manifest that states a version, in each language that `release bump` writes. One with its own number stands in `exclude` of REL002 with a reason and a yes: `release bump` and the tags leave it alone, `release cut` prints it, VERSION001 judges it by its own number"
bound = false

[[acceptance]]
text = "`release bump` never changes a number that differs from the common one without saying so, and lowers none"
bound = false
+++

Today grimble and crunk take the nearest file and frob joins several. Then all three take the one at the top of git's work tree, whatever folder they start in, and what a folder may do differently has its place in it. VBQGDPD and J8C1AXW end with this.

Rules: CFG003.

Decided in FL34 (docs/design/shared/open-points-2026-12/04-frob.md#fl34). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F58.

no-story: the story behind it is the decision page; this ticket builds one part of it.
