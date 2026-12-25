---
id: gates
title: The gates between you and a land
status: built
next: config | Read and fill in frob.toml
defs: 974dc78e3672efc7
---

Four things stand between a change and the base branch. `frob check` runs the rules and exits 1 on a finding at or above the threshold (the `--fail-on` flag, else the `[check] fail_on` knob in frob.toml). `frob check --ticket TICKET` judges only what the ticket touches. `frob explain RULE` prints the rule's page, so a finding tells you what to do:

```sh
frob init
frob check --text
frob explain BASE001 --text
```

A finding you cannot fix today becomes debt: `frob baseline adopt RULE --reason TEXT --ticket TICKET` records it, and the table can only shrink (see `frob tutorial ratchet`). A finding that says a file changed under a pin is cleared by reading it, then `frob ack PATH --reason TEXT`; `frob stale` lists every pin waiting for that, with the command to copy. `frob rule dismiss` records a false positive but never unblocks a land.

`frob land TICKET --dry-run` runs the land gates without merging: a clean tree, a lease, evidence, a green base and the checks above. Read what it refuses:

```sh
frob init
frob stale --text
frob land --dry-run --text # exit 3
```

fails closed: an unknown state is a refusal, not a pass, and no flag turns a red base into a land. Next, read and fill in frob.toml.
