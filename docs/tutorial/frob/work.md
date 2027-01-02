---
id: work
title: Pick a ticket and work it
status: built
next: evidence | Record the evidence a land needs
defs: 99baca24229a8e7d
---

Work starts from a ticket nobody else holds. `frob ticket list --doable` lists the tickets that can start: todo, no open blocker, scope not leased; `--newcomer` keeps the good-first ones, smallest first. `frob work TICKET` leases the ticket, makes a worktree and branch and moves it to in-progress. `frob work --next` claims the best doable ticket instead of naming one. `--here` leases it for this checkout, with no new worktree. The output's Briefing section, when git history has one, names the crates and directories that usually change with the scope; it is never a gate:

```sh
frob init
frob ticket new --title "Read the notes" --type task --acceptance "the notes file is read" --scope "src/**" --points 2 --standalone --reason "tutorial example" --alias notes
frob ticket list --doable --text
frob work notes --here
frob lease list --text
```

The lease holds the scope: `frob check` flags edits outside it as SCOPE001. If the work needs more files, `frob lease list --contention` adds the files more than one lease claims. `frob lease widen` re-reads the ticket scope (add globs with `--glob`, or `--new-glob` for files the ticket will create). When you stop without landing, `frob ticket requeue TICKET --reason TEXT` releases the lease and puts the ticket back in todo, so someone else can take it:

```sh
frob init
frob ticket new --title "Read the notes" --type task --acceptance "the notes file is read" --scope "src/**" --points 2 --standalone --reason "tutorial example" --alias notes
frob work notes --here
frob ticket requeue notes --reason "switching to another ticket" --text
```

A blocked scope refuses the lease; `--wait SECS` queues for it, and `--steal` (with `--reason`) takes over a lease someone else holds.

The verbs fail closed: a ticket with an open blocker, a leased scope or no ticket named is an error with the command to fix it, never a silent claim. Next, record the evidence a land needs.
