---
id: refactor
title: Move and rename without breaking the pins
status: built
next: drift | Keep docs and code in step
defs: 4e83c1aeb5bb701d
---

When you move a file or rename a symbol, every frob pin that names it breaks: `frob:tests` and `frob:doc` lines, accept-at text, lock rows, approvals and baseline keys. The refactor verbs list those pins, print the fix for each, and with `--apply` writes the ones frob can rewrite safely. The editor still renames the code; frob renames what frob pinned. `frob refactor list TARGET` writes nothing: TARGET is a file, a directory (trailing slash) or a symbol as `path::name`. A target with no pins says plain `git mv` is enough:

```sh
frob init
frob refactor list src/lib.rs --text
```

`frob refactor move OLD NEW` moves a file or directory with `git mv`, rewrites the text pins that name it, and rekeys the lock rows, `grimble.lock` rows, accept approvals and baseline keys that name the path, refusing if a digest would change. `frob refactor rename path::name NEW` renames a symbol in place, where NEW is a bare identifier. Both print the plan by default, with a plan digest; the plan changes nothing:

```text
frob refactor move src/util.rs src/helpers.rs
frob refactor rename src/util.rs::helper assist
```

Read the plan, then run the same command with `--apply --plan-digest DIGEST`. If a file the plan was built from changed since you printed it, the apply is refused with E-REFACTOR-PLAN-STALE and nothing is written; print the plan again. `--apply` only runs in a worktree that holds a lease covering every path it writes (OLD and NEW for a move, the defining file for a rename): start one with `frob work TICKET --here`, or widen it with `frob lease widen`, else it is refused E-REFACTOR-NOT-LEASED. A rename never rewrites lock rows that name the symbol; re-attest them with `frob ack`. After an apply, run `frob check`. For a rename, rename the code in your editor first and add `--source-done` so baseline keys follow.

`frob refactor list --cochange` reads git history instead of pins and lists crate pairs that change together, which are candidates to merge. `--threshold PERCENT` sets the smallest co-change listed and `--commits N` how many recent commits are read:

```text
frob refactor list --cochange --threshold 60 --commits 300
```

Look up any refusal with `frob explain E-REFACTOR-NOT-LEASED --text`; each one names the command to run next.

The verbs fail closed. A plan whose inputs moved, a destination that exists, or a worktree with no covering lease is a refusal with the command to run, never a partial write. Next, keep docs and code in step.
