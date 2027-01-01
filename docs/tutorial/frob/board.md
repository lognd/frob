---
id: board
title: See the work on the board
status: built
next: work | Pick a ticket and work it
defs: e4d8f16e9a950dad
---

`frob board show` prints the scrumban view of the ledger: the expedite lane, then the columns triage, todo, in-progress, blocked and done, each with its count, its limit when it has one and the age of every card. `--brief` keeps only what is in progress (with its last signal), what is next and what is blocked; `--cards N` cuts each column to N cards (0 lists all; in-progress is never cut); `--width COLUMNS` sets the text width:

```sh
frob init
frob ticket new --title "Read the notes" --type task --acceptance "the notes file is read" --scope "notes/**" --points 2 --standalone --reason "tutorial example" --alias notes
frob ticket new --title "Write the summary" --type task --acceptance "the summary is written" --scope "summary/**" --points 2 --standalone --reason "tutorial example" --alias summary
frob board show --text
frob board show --brief --text
frob work notes --here
frob board show --brief --text
```

The limits are knobs under `[pm.wip]` in frob.toml (`frob config show --text` lists them): the repository cap (in_progress, default 2), the per-holder cap (in_progress_per_identity, default 1) and the cap on finished tickets waiting to land (ready); 0 turns a limit off. A second ticket for the same holder is refused, not queued:

```sh
frob init
frob ticket new --title "Read the notes" --type task --acceptance "the notes file is read" --scope "notes/**" --points 2 --standalone --reason "tutorial example" --alias notes
frob ticket new --title "Write the summary" --type task --acceptance "the summary is written" --scope "summary/**" --points 2 --standalone --reason "tutorial example" --alias summary
frob work notes --here
frob work summary --here # exit 3
```

fails closed: a full board refuses new work with exit 3, never starts it past the limit. Next, work a ticket.
