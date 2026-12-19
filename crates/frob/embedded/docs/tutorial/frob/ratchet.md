---
id: ratchet
title: Baseline, dismiss, ack and approve
status: built
next: land | Work a ticket and land it
---

The ratchet lets a repository go green without fixing everything today, and only ever tightens. `frob baseline adopt RULE --reason TEXT --ticket TICKET` records the standing Error findings of one rule as debt under an owning ticket, in frob-baseline.toml. A later run fails with BASE001 if the table grows, so removing debt is always allowed and adding it never is. `frob baseline prune` drops keys whose finding is gone. `frob dismiss RULE FINGERPRINT --reason TEXT` records one false positive in the precision history; it never unblocks `frob land`.

```sh
frob init
frob baseline prune --text
frob dismiss DOC001 abc123 --reason "a false positive on generated text" --text
```

`frob ack PATH --reason TEXT` records the current digest of a file or symbol in frob.lock and commits it, saying you read it after a change; `--review` asks the configured reviewer first, and `--dry-run` writes nothing:

```sh
frob init
frob ack frob.toml --dry-run --reason "reviewed the current state"
```

`frob approve accept:PATH:RULE` records a different human's approval of a grimble accept. You cannot approve your own work; `--override-self` is recorded and counted at release.

fails closed: an adopt with no findings, an ack with nothing named and a self approval are refused. Next, work a ticket and land it.
