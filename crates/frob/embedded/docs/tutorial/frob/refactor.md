---
id: refactor
title: Move and rename without breaking the pins
status: built
next: drift | Keep docs and code in step
defs: 4d051e12cd4e8abf
---

Moving a file or renaming a symbol breaks every frob pin that names it: `frob:tests` and `frob:doc` lines, accept-at text, lock rows, approvals and baseline keys. The refactor verbs list those pins and print the fix for each; `--apply` writes the safe ones. `frob refactor list TARGET` writes nothing: TARGET is a file, a directory (trailing slash) or a symbol as `path::name`:

```sh
frob init
frob refactor list src/lib.rs --text
```

`frob refactor move OLD NEW` moves a file or directory with `git mv`, rewrites the text pins that name it and rekeys the lock rows, accept approvals and baseline keys, refusing if a digest would change. `frob refactor rename path::name NEW` plans a symbol rename (NEW is a bare identifier): it rewrites the pins that name it, and you rename the code in your editor. Both print a plan and digest, changing nothing:

```text
frob refactor move src/util.rs src/helpers.rs
frob refactor rename src/util.rs::helper assist
```

Read the plan; rerun with `--apply --plan-digest DIGEST`. A changed input is refused (E-REFACTOR-PLAN-STALE); replan. `--apply` needs a lease covering every path it writes: `frob work TICKET --here`, or `frob lease widen`, else E-REFACTOR-NOT-LEASED. A rename never rewrites lock rows; re-attest them with `frob ack`. Then `frob check`. For a rename, edit the code first and add `--source-done` so baseline keys follow. `frob refactor move src/util.rs::helper src/helpers.rs` moves one symbol: it rewrites the pin text, lists lock rows to re-attest, and leaves owner and Cargo changes manual.

`frob refactor list --cochange` reads git history and lists crate pairs that change together, candidates to merge. Each pair shows support, confidence, lift and a ripple mark. `--threshold PERCENT`, `--window N|all`, `--support N` and `--min-lift X` tune it:

```text
frob refactor list --cochange --threshold 30 --window 2000 --support 10 --min-lift 2
```

`frob refactor list --hotspots` ranks the top 20 files by transactions times non-blank lines over the same `--window`, with the share held by the top 5 percent of touched files; never a finding.

```text
frob refactor list --hotspots --window 2000
```

`frob explain E-REFACTOR-NOT-LEASED --text` looks up a refusal. The verbs fail closed: a moved input, existing destination or missing lease is a refusal naming the command to run, never a partial write.
