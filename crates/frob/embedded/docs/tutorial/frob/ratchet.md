---
id: ratchet
title: Baseline, dismiss, ack and approve
status: built
next: land | Work a ticket and land it
defs: 2ae2f5109793537d
---

The ratchet lets a repository go green without fixing everything today, and only ever tightens. `frob baseline adopt RULE --reason TEXT --ticket TICKET` records the standing Error findings of one rule as debt under an owning ticket, in frob-baseline.toml. A later run fails with BASE001 if the table grows, so removing debt is always allowed and adding it never is. `frob baseline prune` drops keys whose finding is gone. `frob rule dismiss RULE FINGERPRINT --reason TEXT` records one false positive in the precision history; it never unblocks `frob land`.

```sh
frob init
frob baseline prune --text
frob rule dismiss DOC001 abc123 --reason "a false positive on generated text" --text
```

`frob ack PATH --reason TEXT` records the current digest of a file or symbol in frob.lock and commits it, saying you read it after a change; `--review` asks the configured reviewer first, and `--dry-run` writes nothing:

```sh
frob init
frob ack frob.toml --dry-run --reason "reviewed the current state"
```

`frob config sync --adoption-level N` opts the repository in to the adoption ratchet by writing `[adoption] level = N` (0 observe, 1 gate, 2 track, 3 model, 4 prove). Raising is free; lowering is refused, and once declared LADDER001 fails `frob check` whenever the level stops holding, so declare only a level the repository already has. Level 3 needs a grimble model that parses, owns every file and passes `grimble check`; level 4 also needs no standing evidence (VMOD) or vet (VET) finding and at least one `frob:doc` binding with no drift:

```sh
frob init
frob config sync --adoption-level 0
frob check --text
```

`frob approve accept:PATH:RULE` records a different human's approval of a grimble accept. You cannot approve your own work; `--override-self` is recorded and counted at release.

fails closed: an adopt with no findings, an ack with nothing named and a self approval are refused. Next, work a ticket and land it.
