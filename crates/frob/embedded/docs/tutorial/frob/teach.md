---
id: teach
title: Hear a rule explained again
status: built
next: land | Land the work
defs: 15feffead88c93ad
---

The first time a rule fires in a repository, frob explains it in full. After that it prints only a one-line pointer, so the same text does not repeat. The teach command is how you hear a rule again. Which rules have already been explained is kept in `.frob/seen.toml`, a local file that is safe to delete.

`frob teach reset` empties that file, so every rule is explained in full again on its next finding. `frob teach reset DRIFT001` forgets only that one rule and keeps the rest. Resetting changes presentation only, never what a check decides. To read one rule's page without resetting anything, run `frob explain DRIFT001`. If you would rather never see the inline text, set `teach = "never"` under `[ui]` in `frob.toml`; `"always"` explains in full every time.

```sh
frob init
frob teach reset --text
frob teach reset DRIFT001 --text
```

Running frob teach on its own is a usage error (E-USAGE, a subcommand is required, exit 2) that points to reset, where the work is done. Next, land the work.
