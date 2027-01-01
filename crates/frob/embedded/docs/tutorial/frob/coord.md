---
id: coord
title: See which worktrees are running a full check
status: built
next: land | Land the work
defs: d02602a7161ac2ac
---

When several worktrees of one repository each run `frob check`, the full checks compete for memory and time. `frob coord status` lists the full checks that are running right now in any worktree of this repository, so you can wait for one to finish before you start another. It only reads; it never starts, stops or changes a check. Run it inside a repository that has frob.toml. Without one it is refused with E-NO-CONFIG (exit 3), so run `frob init` first.

With nothing running it prints one line, `no live full checks`, and exits 0:

```sh
frob init
frob coord status --text
```

Each full check holds a lock file in its own worktree. The verb reads the lock of every worktree and lists the ones whose holder process is still alive. A worktree with no lock, or a lock left behind by a dead process, is left out, so an empty list is the normal answer and not a failure. Each listed check prints as one text line: the worktree path, the process id, the start time in unix seconds, a marker when the holder is the speculative background check, and the command line it runs.

Add `--json` to get the same answer as data: a checks array that is empty when nothing runs. Each row has worktree, branch, pid, started, argv and speculative. `--schema` prints the shape of that data. An unknown flag is a usage error (E-USAGE, exit 2). Next, land the work.
