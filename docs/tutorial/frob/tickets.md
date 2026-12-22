---
id: tickets
title: Make and link tickets
status: built
next: first | Your first check
---

A ticket is one unit of work with acceptance criteria. The types to use are task and chore. A ticket needs a parent or `--standalone` with a reason, and a task needs at least one `--acceptance` criterion, so work is never open-ended. The alias option gives a name to use instead of the id:

```sh
frob init
frob ticket new --title "Read the notes" --type task --acceptance "the notes file is read" --scope "src/**" --points 2 --standalone --reason "tutorial example" --alias notes
frob ticket new --title "Write the summary" --type chore --standalone --reason "tutorial example" --alias summary
frob ticket link notes summary --kind blocks
frob ticket show notes --text
frob ticket list --text
frob ticket list --doable --text
frob ticket update notes --points 3
```

The doable list shows only tickets nothing blocks, so the summary ticket waits until the notes ticket is done. A task with no criterion is refused, never created:

```sh
frob init
frob ticket new --title "No criterion" --type task --standalone --reason "tutorial refusal" # exit 3
```

fails closed: an incomplete ticket is an error, not a draft. Next, run the first check.
