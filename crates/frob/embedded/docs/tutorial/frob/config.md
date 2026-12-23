---
id: config
title: Read and fill in frob.toml
status: built
next: cheat | The commands on one page
defs: 367bdf0e7a470e19
---

Every knob lives in frob.toml, and `frob config show` prints all of them merged (defaults, then the file) with where each value came from (the default or the file). Read it before you change a knob, and run it with `--json` when a program reads it. `frob config show --effective` is the same view.

`frob config sync` adds every knob the file is missing, comments kept, so the file names what you could set. `--dry-run` reports the change and writes nothing:

```sh
frob init
frob config show --text
frob config sync --dry-run --text
```

The knobs you will reach for first: `[check] fail_on` (the severity that fails `frob check`), `[adoption] level` (see `frob tutorial ratchet`), `[worktree] dir` (where `frob work` makes worktrees) and `[land] require_base_green` (refuse a land while the base branch fails CI). After an edit, `frob fmt` rewrites frob.toml and frob-baseline.toml in canonical whitespace, and `frob schema` prints the JSON schema of every table so an editor can check it.

```sh
frob init
frob fmt --text
frob doctor --text
```

fails closed: an unknown key or a bad value is reported by `frob doctor` and `frob check`, never ignored. Next, the commands on one page.
