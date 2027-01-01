---
id: refactor
title: Move and rename without breaking the pins
status: built
next: drift | Keep docs and code in step
defs: 67edc8483d5cfa5a
---

When you move a file or rename a symbol, every frob pin that names it breaks: `frob:tests` and `frob:doc` lines, accept-at text, lock rows, approvals and baseline keys. The refactor verbs list those pins, print the fix for each, and with `--apply` writes the ones frob can rewrite safely. `frob refactor list TARGET` writes nothing: TARGET is a file, a directory (trailing slash) or a symbol as `path::name`. No pins means plain `git mv` is enough:

```sh
frob init
frob refactor list src/lib.rs --text
```

`frob refactor move OLD NEW` moves a file or directory with `git mv`, rewrites the text pins that name it, and rekeys the lock rows, `grimble.lock` rows, accept approvals and baseline keys that name the path, refusing if a digest would change. `frob refactor rename path::name NEW` renames a symbol in place, where NEW is a bare identifier. Both print the plan by default, with a plan digest; the plan changes nothing:

```text
frob refactor move src/util.rs src/helpers.rs
frob refactor rename src/util.rs::helper assist
```

Read the plan, then run the same command with `--apply --plan-digest DIGEST`. A changed input is refused with E-REFACTOR-PLAN-STALE and nothing is written; print the plan again. `--apply` only runs in a worktree that holds a lease covering every path it writes: start one with `frob work TICKET --here`, or widen it with `frob lease widen`, else E-REFACTOR-NOT-LEASED. A rename never rewrites lock rows that name the symbol; re-attest them with `frob ack`. After an apply, run `frob check`. For a rename, rename the code in your editor first and add `--source-done` so baseline keys follow.

`frob refactor move src/util.rs::helper src/helpers.rs` moves one symbol: it rewrites pin text, lists lock rows to re-attest and owner or Cargo changes as manual; move the code yourself, then add `--source-done`.

`frob refactor list --cochange` reads git history instead of pins and lists crate pairs that change together, which are candidates to merge. It counts a ticket once, skips generated files and bulk commits, and prints support (`s`), confidence (the percent) and lift for each pair; `ripple` marks pairs that reach each other through other crates. `--threshold PERCENT` (confidence floor), `--window N|all` (recent transactions), `--support N` and `--min-lift X` tune it:

```text
frob refactor list --cochange --threshold 30 --window 2000 --support 10 --min-lift 2
```

`frob refactor list --hotspots` ranks files instead: the top 20 by transactions times non-blank lines over the same `--window`, then a concentration line giving the share of the total held by the top 5 percent of touched files. It is an ordering aid for choosing what to refactor first, never a finding; a generated file or one mid-refactor can top it.

```text
frob refactor list --hotspots --window 2000
```

Look up any refusal with `frob explain E-REFACTOR-NOT-LEASED --text`.

The verbs fail closed. A plan whose inputs moved, a destination that exists, or a worktree with no covering lease is a refusal with the command to run, never a partial write. Next, keep docs and code in step.
