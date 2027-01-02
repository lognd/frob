---
id: land
title: Work a ticket and land it
status: built
next: release | Cut a release
defs: 0826d30a08e2aae1
---

A ticket is worked on its own branch and landed once its evidence is in. `frob work notes` leases the ticket and makes a worktree and branch; the lease holds the scope, so `frob check` flags edits outside it as SCOPE001. Here `--here` leases it in this checkout so the example stays in one directory. `frob check --ticket` judges only what the ticket touches, and the ticket needs a changelog fragment (`frob ticket fragment notes`) before it can land:

```sh
frob init
frob ticket new --title "Read the notes" --type task --acceptance "the notes file is read" --scope "src/**" --points 2 --standalone --reason "tutorial example" --alias notes
frob work notes --here
frob check --ticket notes --text # exit 1
frob ticket evidence add notes --provider command --ref "git status"
frob land notes --dry-run # exit 3
```

Evidence is a measured record on the ticket: `frob test run --base main` runs only the tests your change reaches and records them, or `frob ticket evidence add` captures a command, file or nextest run. `frob land` refuses without it (E-EVIDENCE-MISSING), and refuses on the base branch because there is nothing to land. From the ticket's own worktree it merges, closes the ticket and cleans up; `--push` then pushes the base branch, `--train` lands through the batched train, and `--no-evidence` or `--no-changelog` (each needs `--reason`) close without that record and are audited.

fails closed: a dirty tree, a missing lease or missing evidence is an error with the command to fix it, never a silent land. Next, cut a release.
