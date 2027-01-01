---
id: cycle
title: Plan work in cycles
status: built
next: board | See the work on the board
defs: 78eed836b4f6dab7
---

A cycle is a time box: a start, an end, a goal and a point capacity. `frob cycle new` creates one (`--start` and `--goal` are required; `--end` and `--capacity` bound it), `frob cycle list` shows every cycle and `frob cycle assign` puts a ticket in one. A cycle answers to its `START..END` alias:

```sh
frob init
frob ticket new --title "Read the notes" --type task --acceptance "the notes file is read" --scope "notes/**" --points 2 --standalone --reason "tutorial example" --alias notes
frob cycle new --start 2027-01-04 --end 2027-01-17 --goal "Ship the notes" --capacity 3 --text
frob cycle list --text
frob cycle assign notes 2027-01-04..2027-01-17 --text
frob cycle show 2027-01-04..2027-01-17 --text
```

`frob cycle unassign` takes a ticket back out, and `frob cycle plan` proposes filling a cycle from ready work in rank order without going past capacity; add `--apply` to assign what it proposes. When the time box ends, `frob cycle close` carries unfinished work to the next cycle and records a retro with `--retro`.

Capacity is a hard limit. A ticket that would push the committed points past it is refused, unless you say so with `--over-commit` and give a `--reason`:

```sh
frob init
frob ticket new --title "Read the notes" --type task --acceptance "the notes file is read" --scope "notes/**" --points 2 --standalone --reason "tutorial example" --alias notes
frob ticket new --title "Write the summary" --type task --acceptance "the summary is written" --scope "summary/**" --points 2 --standalone --reason "tutorial example" --alias summary
frob cycle new --start 2027-01-04 --end 2027-01-17 --goal "Ship the notes" --capacity 3
frob cycle assign notes 2027-01-04..2027-01-17
frob cycle assign summary 2027-01-04..2027-01-17 # exit 3
```

fails closed: a full cycle refuses the second ticket with exit 3 and E-CYCLE-OVER-CAPACITY, never commits past the limit silently. Next, read the board.
