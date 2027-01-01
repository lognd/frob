---
id: mirror
title: Mirror tickets to a tracker
status: built
next: land | Land the work
defs: f805b0d8c38e0780
---

A ticket can be mirrored to an issue tracker. `frob mirror show` prints the tracker-independent projection of one ticket: identity, sections, classification, state, relations, people and provenance. `frob mirror list` runs the ledger side of a mirror pass, listing the tickets to mirror and checking each one renders, with no tracker call:

```sh
frob init
frob ticket new --title "Read the notes" --type task --acceptance "the notes file is read" --scope "notes/**" --points 2 --standalone --reason "tutorial example" --alias notes
frob mirror show notes --text
frob mirror list --text
```

Once the tracker has an issue, `frob mirror alias TICKET KEY` records its key (such as PROJ-123) as an alias, so `frob ticket show` finds the ticket by that key:

```sh
frob init
frob ticket new --title "Read the notes" --type task --acceptance "the notes file is read" --scope "notes/**" --points 2 --standalone --reason "tutorial example" --alias notes
frob mirror alias notes PROJ-123 --text
frob ticket show PROJ-123 --text
```

When the tracker deletes an issue (a 410), `frob mirror recreate TICKET` replaces it with a new one. That is a decision a person makes, so it refuses to run without a terminal, and the pass itself needs the tracker and its credentials, which a tutorial does not have:

```sh
frob init
frob ticket new --title "Read the notes" --type task --acceptance "the notes file is read" --scope "notes/**" --points 2 --standalone --reason "tutorial example" --alias notes
frob mirror recreate notes --text # exit 3
```

fails closed: with no person at a terminal, recreate exits 3 with E-MIRROR-NEEDS-HUMAN and changes nothing, never guessing a replacement. Next, land the work.
