# Triage the inbox and review tracker proposals

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user

Tutorial (Diataxis: learning). You will clear an inbox of new tickets (accept,
mark a duplicate, snooze, decline) and then learn how a change someone made in
your issue tracker reaches the ledger as a proposal you accept or decline. It
takes about five minutes and needs `frob` ([install](../../README.md#install)) in
a repository where you ran `frob init` (see [quickstart.md](quickstart.md)).
Handles such as `~0Z7M4XH` are generated per ticket; use the ones your own
`frob ticket list` prints.

## Words you need

The **inbox** is every ticket in the `triage` category: work somebody reported
that nobody has agreed to do yet. A ticket leaves it by being **accepted** (it
becomes `todo`, a normal planned ticket), **declined** (closed as wont-fix, a
reason is required), closed as a **duplicate** of another ticket, or
**snoozed** (hidden until a date, then it returns). A **proposal** is a change
to a ticket that someone made in the tracker; frob never applies it by itself.

## 1. Fill the inbox

A ticket starts in the inbox when it is created with `--category triage`:

```text
frob ticket new --title "Crash on empty input" --type bug --category triage
frob ticket new --title "Crash on empty input (again)" --type bug --category triage
frob ticket new --title "Rewrite in Go" --category triage
frob ticket new --title "Later thing" --category triage
```

Tickets mirrored in from a tracker land there too. List what is waiting:

```text
frob ticket list --category triage --text
```

```text
4 tickets (inbox as of 2026-12-13T14:40:12Z)
~0Z7M4XH  medium  triage  -  bug   Crash on empty input
~JG2SQV4  medium  triage  -  bug   Crash on empty input (again)
~B4DZH7W  medium  triage  -  task  Rewrite in Go
~0JM658B  medium  triage  -  task  Later thing
```

## 2. Decide each ticket

Every verb below changes the ledger in one commit and prints one line per ticket
with its new category. Several tickets can be named at once, or selected with
`--label` or `--type` instead of by handle.

Accept the real bug into the plan:

```text
frob ticket triage accept '~0Z7M4XH' --text
```

The ticket is now `todo`. It still needs a scope, points and an acceptance
criterion before it can be leased; see [quickstart.md](quickstart.md#3-plan-a-cycle-and-a-ticket).

Close the second report as a duplicate of the first. The two are linked and the
duplicate ends `done` with outcome `duplicate`:

```text
frob ticket triage duplicate '~JG2SQV4' --of '~0Z7M4XH' --text
```

Decline what you will not do. The reason is required and stays on the ticket:

```text
frob ticket triage decline '~B4DZH7W' --reason "out of scope for this project" --text
```

Hide what you cannot judge yet. The date is `YYYY-MM-DD` or an RFC 3339 time;
the ticket stays in the `triage` category and comes back to the inbox then:

```text
frob ticket triage snooze '~0JM658B' --until 2027-03-01 --text
```

The inbox now shows nothing, because the snoozed ticket is hidden:

```text
frob ticket list --category triage --text
frob ticket list --category triage --all --text
```

The second command includes snoozed tickets with the time each returns, and
`--at DATE` lists the inbox as it will look on that date.

A mistake is not final: `frob ticket reopen ID --reason TEXT` puts a closed
ticket back in `todo`.

## 3. Review tracker proposals

When you mirror tickets to an issue tracker ([the mirror design](../design/mirror/model.md)),
a person may edit a field there: the title, the priority, the labels. frob does
not trust that edit. The mirror records it on the ticket as a **proposal** and
changes neither the tracker nor the ledger field by itself. You see pending
proposals with:

```text
frob ticket proposals list --text
```

Each entry names the ticket, the field, an excerpt of the proposed value and
the **tracker event id** that identifies the proposal. The text is escaped and capped, so a
hostile edit cannot smuggle terminal escapes into your screen. Without a
ticket argument it lists every ticket's proposals; with a handle, only that
ticket's.

Accept one at a terminal. frob shows the diff first, then changes the field and
closes the proposal. It refuses to run without a person at a terminal (an agent
or a pipe gets `E-PROPOSAL-NEEDS-HUMAN`), because a proposal is somebody
else's input and a person has to look at it:

```text
frob ticket proposals accept '~0Z7M4XH' EVENT_ID
```

Or decline it. The ticket is left alone and the reason is recorded:

```text
frob ticket proposals decline '~0Z7M4XH' EVENT_ID --reason "priority stays medium"
```

Use the event id that `proposals list` printed in place of `EVENT_ID`. A
proposal is closed either way, so it never shows up in the list again.

## Where next

Every other ticket verb is one line in [less-common-verbs.md](less-common-verbs.md);
the flags are in the generated [frob reference](../reference/cli/frob.md).
