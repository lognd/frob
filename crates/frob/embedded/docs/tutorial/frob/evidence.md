---
id: evidence
title: Record the evidence a land needs
status: built
next: summaries | Bind evidence from a stored run summary
defs: 5c1b3ce33472ae73
---

Evidence is a measured record on the ticket, and `frob land` refuses a ticket without it (E-EVIDENCE-MISSING). The quickest source is `frob test run --base BASE`: it runs only the tests your change reaches and records the passing run on the leased ticket. `--all` runs every test, `--dry-run` reports what would run, and `--record-failures` also records failing runs.

When a test run is not the right proof, `frob ticket evidence add TICKET --provider NAME` captures it with a provider: nextest, pytest, vitest, jest, dotnet, unity, command, file, attestation or commit. `--ref` names what to run or read, and `--accepts N` offers it for one numbered acceptance criterion of the ticket (`--accepts-all` offers it for every criterion):

```sh
frob init
frob ticket new --title "Read the notes" --type task --acceptance "the notes file is read" --scope "src/**" --points 2 --standalone --reason "tutorial example" --alias notes
frob work notes --here
frob ticket evidence add notes --provider command --ref "git status" --accepts 1 --text
frob ticket evidence list notes --text
```

`frob ticket evidence list TICKET` shows each record with its effective status, so you can see a record gone stale before the land does. An attestation is a person's statement: it needs a terminal, a listed attester, `--statement TEXT` and at least one `--fact` (an https URL, commit id or ticket handle). An agent cannot attest. For work already on the base branch, `--provider commit --commit SHA` records that a commit naming the ticket (a `Frob-Ticket:` trailer, `ticket ULID` in its message, a changelog.d fragment or its land event) is on the base; that proves presence, not behaviour, and is shown as the lowest evidence class.

fails closed: a failing run is not recorded as proof, a ticket with no evidence does not land, and a statement with no fact is refused. Next, bind evidence from a stored run summary.
