# Glossary

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user

The frob concepts that turn up in every guide. Each entry says what the thing is and which verbs touch it.

## Short definitions

- **Ticket**: one unit of work, stored in git as event files, committed to an orphan
  `frob-tickets` branch by default (`[tickets] ref_mode = "orphan"`); `ref_mode = "trunk"` keeps them on
  your base branch, see [ticket-branch](guides/ticket-branch.md). Its **handle** (`~Q5FEE2P`) is a short alias of its
  26-character ULID; either works wherever a ticket is named.
- **Ledger**: tickets, cycles and milestones as event files committed by frob itself (commits
  titled `tickets(...)`); never edit them by hand.
- **Category** and **outcome**: where a ticket is on the board (triage, todo, in-progress,
  done). A done ticket carries an outcome.
- **Scope**: the file globs a ticket may change. A [lease](#ticket-lease) takes them when work
  starts.
- **Claim**: the holder's right to a ticket, with an idle clock (`frob claim`); not the same as
  the lease, which covers files.
- **Acceptance criterion**: a "given, when, then" sentence. **Evidence** is a measurement (a
  test run) bound to a criterion with `--accepts N`; a ticket cannot close with an unbound
  criterion.
- **Milestone**: a release target with exit criteria (`frob milestone`, `frob release`).
- **Baseline**: standing findings of a rule recorded as owned debt (`frob baseline adopt`), so
  only new findings fail.
- **Waiver**: a reasoned `frob:waive` (or, in crunk, `crunk:waive`) comment that excepts one
  finding and is counted in the report.
- **Land train**: ready tickets landed together as a batch (`frob train`).

## Ack

An ack is a recorded acknowledgement that a code symbol and the doc
section that describes it were read together and still agree. `frob
ack` stores the digests of both sides in `frob.lock`. While those
digests match the current content, the pair is in sync; when either
side changes, DRIFT001 fires until the pair is re-read and acked
again.

Pairs are bound with a `frob:doc path#section` directive on the symbol
or a `frob:describes` directive in the doc. Run `frob ack` after
reviewing both sides; it rewrites only the digests, never the code or
the doc. Commit the updated `frob.lock` with the change.

An ack is a human statement, not a waiver: it says "I checked, they
agree". To except a finding without re-reading, use a reasoned
`frob:waive` instead.

See also: [obligation](#obligation), [cycle](#cycle).

## Cycle

A cycle is a fixed, dated window of planned work (a sprint). It has a
start day, an end day, a goal, a set of member tickets, and, once
closed, a completion ratio and a retro. Work needs a live cycle:
`frob work` and `frob land` run against the open cycle that contains
today.

Create one with `frob cycle new --start YYYY-MM-DD --goal TEXT`. The
end day defaults to start plus the configured `[pm] cycle_days` minus
one; pass `--end YYYY-MM-DD` to override. An identical repeat returns
`already`; an overlapping or different cycle is refused.

Fill it with:

- `frob cycle assign <ticket>` adds a ticket (default: the open cycle
  containing today, else the next planned one); it is refused past
  capacity unless over-committed.
- `frob cycle plan` proposes a fill from ready work in rank order,
  preferring the next milestone and never going past capacity;
  `--apply` performs the assignments.
- `frob cycle unassign <ticket>` removes a ticket (idempotent).

Inspect with `frob cycle show` (default: the current cycle) and
`frob cycle list`.

Close one with `frob cycle close <cycle>`, where the cycle is a ULID,
a `~handle` or a `START..END` alias. Closing carries incomplete work
to the next cycle and records the ratio and retro. It is refused
while live work is still in progress, so land or `frob ticket requeue` those
tickets first.

See also: [ticket lease](#ticket-lease).

## Obligation

An obligation is something the repository owes before a change is
finished: a ticket bound to the code it touches, a test covering a
public symbol, a doc acknowledged after the code it describes drifted,
a changelog entry, and so on. The obligation graph is the set of those
links, built from the code model and the comment directives
(`frob:ticket`, `frob:tests`, `frob:doc`, `frob:invariant`,
`frob:todo`, `frob:waive`), the ticket ledger, leases, acks and the
docs. An obligation is open until the link that discharges it exists.

`frob check` evaluates the graph and reports each unmet obligation as a
finding of a rule, exiting 1 at or above `fail_on`. Rule families
include DRIFT (doc drift), COV and TEST (coverage), SCOPE (lease
scope), TODO, DOC, INV, and POL (user policy via `[[policy]]` in
`frob.toml`).

Where the rules live:

- The accounting rule families are implemented in the
  `frob-obligations` crate.
- Each rule has a reference page in `docs/reference/rules/`; print one
  offline with `frob explain <RULE>`.
- Rule files (`rules/ID.grl`) are managed with `frob rule`
  (`test`, `check`, `why`, `new`).
- Directive syntax is in `docs/reference/directives.md`.

An obligation is discharged by satisfying it, or excepted with a
reasoned `frob:waive`; `frob rule dismiss` records a finding as dismissed
in the precision history.

See also: [ticket lease](#ticket-lease), [cycle](#cycle).

## Ticket lease

A ticket lease is the write claim a holder takes on a ticket's `scope`
globs when work starts (`frob work`, `frob ticket start`). While the
lease is live, no other holder can claim overlapping paths; a second
caller gets `E-LEASE-HELD`. It exists so parallel agents and humans do
not edit the same files.

Where it lives: one TOML file per ticket at
`<common_dir>/frob/leases/<id>.toml`, shared by every worktree of the
clone. Acquisition is atomic under a single lock file.

Lifecycle, as exposed by `frob lease --help`:

- `frob lease list` shows the live leases of this clone; `--contention`
  adds files claimed by more than one lease.
- `frob lease widen <ticket> [--glob G]` re-reads the ticket scope
  (optionally adding globs) and rescopes your lease to match. Use it
  when a check reports SCOPE001.
- `frob lease release <ticket>` gives up your lease on a finished but
  unlanded ticket; the ticket stays in-progress and `frob land`
  re-takes the lease.
- `frob lease rekind <ticket> [--agent LABEL]` re-claims the lease as a
  human (or as the labelled agent), switching its idle window.
- `frob ticket requeue <ticket>` releases the lease and returns the ticket to
  the queue.

See also: [ticket design](design/frob/tickets.md).
