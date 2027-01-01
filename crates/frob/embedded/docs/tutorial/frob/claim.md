---
id: claim
title: Keep a claim alive
status: built
next: land | Land the work
defs: 0d60b2ecd0520d38
---

A claim is the lease a holder has on a ticket while it works. `frob claim touch` is the soft heartbeat that proves the holder is still there, and `frob claim notices` lists the idle notices of live claims (`--ack` acknowledges your own). A claim that stays silent too long gets noticed, and can be evicted:

```sh
frob init
frob ticket new --title "Read the notes" --type task --acceptance "the notes file is read" --scope "notes/**" --points 2 --standalone --reason "tutorial example" --alias notes
frob work notes --here
frob claim touch notes --text
frob claim notices --text
```

A holder who is away stops the idle clock with `frob claim hold`, which takes `--until` a date and a `--reason`; `frob claim resume` ends the hold early and leaves a ticket with no hold alone:

```sh
frob init
frob ticket new --title "Read the notes" --type task --acceptance "the notes file is read" --scope "notes/**" --points 2 --standalone --reason "tutorial example" --alias notes
frob work notes --here
frob claim resume notes --text
```

Someone else can take over an idle claim with `frob claim evict TICKET --reason TEXT`: it parks the holder's work, frees the ticket and reports the remaining daily rate. `frob claim restore TICKET --reason TEXT` puts the parked work back as its ticket branch, and anyone may until someone else claims. Both need the remote.

A hold is bounded by `[claims] max_hold_days`, 30 by default. Asking for a longer one is refused:

```sh
frob init
frob ticket new --title "Read the notes" --type task --acceptance "the notes file is read" --scope "notes/**" --points 2 --standalone --reason "tutorial example" --alias notes
frob work notes --here
frob claim hold notes --until 2099-01-01 --reason "away" # exit 2
```

fails closed: a hold past the limit exits 2 with E-USAGE, and an evict or restore with no remote exits 3 with a named error, never silently freeing a ticket. Next, land the work.
