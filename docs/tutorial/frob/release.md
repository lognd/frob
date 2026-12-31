---
id: release
title: Cut a release
status: built
next: agents | Let a coding agent work here
defs: 6b48206fe0e827e9
---

A release is a milestone: a version, a goal and exit criteria. Create one, then ask what blocks it. `frob release status` never fails; it lists unmet criteria, open tickets, bad changelog fragments and CI state:

```sh
frob init
frob milestone new 0.1.0 --goal "first release" --criterion "tests pass" --text
frob release status 0.1.0 --text
```

`frob release cut 0.1.0` bumps every crate version, compiles the changelog.d fragments into CHANGELOG.md, makes one commit on the base branch and tags it; `--dry-run` reports it first, and `--push` publishes. It refuses an uncommitted tree:

```sh
frob release cut 0.1.0 --dry-run --text # exit 3
```

A repository that has version tags but no `[release]` table in frob.toml gets the gap ADOPT010 (`frob explain ADOPT010`): declare the scope there. `tag` is the tag pattern (default `v{version}`, `{version}` required), `products` lists what a release ships (one tag each; with more than one product, `{product}` must be in the pattern), `require_ci` (default true) blocks the cut when CI cannot be read, and `preview` marks products shipped as previews. `frob config show --text` lists every `[release]` knob with its default.

A cut that is not READY needs `--override` with `--reason`, recorded on the milestone.

fails closed: a milestone that does not exist, a dirty tree or an unmet criterion stops the cut. Next, set up a coding agent.
