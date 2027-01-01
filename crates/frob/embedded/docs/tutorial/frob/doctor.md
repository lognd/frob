---
id: doctor
title: Check the health of the tool and the repository
status: built
next: land | Land the work
defs: efdce8dd715b7e92
---

When frob behaves oddly, `frob doctor` prints one report on the things it depends on. It only reads, it never changes a file, and it works in any directory. The report has these sections: Toolchain (rustc, cargo, python and pytest versions), Git (whether a repository was found, its root, branch and head), Cache (the `.frob` cache state, row counts and size limits), Config (whether frob.toml exists and how many knobs it is missing), Layout, Ledger (whether the ticket branch is reachable, and whether it is protected on the host), Merge driver, Siblings (grimble and crunk), Garbage collection, Leases, Lands and Languages.

A problem shows up as a line in the report, not as a failure. The verb exits 0 even when something is wrong: in a directory that is not a git repository the Git section says discovered false with an error line, and the Config section says present false. So read the report instead of the exit code. A standing issue is printed at the end as a finding, and it does not fail either. In a new repository the Merge driver state is unset until you run `frob init`, which also writes frob.toml. After that the Config section says present true with 0 missing knobs and the Merge driver state is ok.

```sh
frob init
frob doctor --text
```

Two flags add slower sections. `--gc-plan` adds a dry run of garbage collection, with usage lines for build, worktrees, caches, artifacts and land-base, so you can see what a pass would reclaim. `--sorries` also lists every grimble sorry grouped by its ticket. It runs grimble, so without grimble installed it prints an error line in its own section and still exits 0. An unknown flag is a usage error (E-USAGE, exit 2). Add `--json` to get the same report as data, with one key per section. Next, land the work.
