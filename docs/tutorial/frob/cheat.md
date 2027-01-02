---
id: cheat
title: The commands on one page
status: built
next: first | Start again from the first run
defs: 3d7203ccd230d08d
---

The exit codes are 0 ok, 1 findings, 2 usage, 3 refused. Every verb takes `--json`. Put a slash after the dashes of any flag, as in --/json (or --/FLAG VALUE for a flag that takes a value), to switch it off: it is checked like the plain flag, then dropped as if never passed. This is the whole loop, in order:

```sh
frob init
frob next --text
frob check --text
frob explain DOC001 --text
frob config show --text
frob doctor --text
frob status --text
frob ticket new --title "Read the notes" --type task --acceptance "the notes file is read" --scope "src/**" --points 2 --standalone --reason "cheat sheet" --alias notes
frob ticket list --doable --text
frob work notes --here
frob lease list --text
frob ticket evidence add notes --provider command --ref "git status" --text
frob ticket evidence list notes --text
frob land notes --dry-run --text # exit 3
frob stale --text
frob release status --text
frob tutorial --text
```

What each is for: `frob init` writes frob.toml and ignores .frob/; `frob next` names the next adoption step; `frob check` runs the rules; `frob explain` prints the offline page of a rule, an error code or a verb; `frob config show` lists every knob; `frob doctor` reports toolchain, git, cache, config and ledger health; `frob status` shows branch, freshness, land lock and live checks; `frob ticket list --doable` lists what can start; `frob work` leases a ticket; `frob lease list` shows who holds which scope; `frob ticket evidence add` and `frob ticket evidence list` record and list proof; `frob land --dry-run` shows what a land would refuse; `frob stale` lists stale links and unacked tutorial topics, with the `frob ack` command to copy; `frob release status` says what blocks a release.

Off the loop: `frob baseline adopt RULE --reason TEXT --ticket TICKET` records debt, `frob ack PATH --reason TEXT` records a read pin (`--ticket ID` links a ticket, `--revoke KEY` takes one back, `--class C --reviewed-set D` clears a class you read), and `frob ticket requeue TICKET --reason TEXT` gives a ticket back.

fails closed: exit 3 means refused, never a partial success. Next, start again from the first run.
