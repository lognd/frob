+++
id = "01MAN6PBDADACMCYJ6979RCDVV"
title = "ticket backfill cannot close any bug/task/security ticket: close guard demands a measured record the commit class never is"
type = "task"
category = "todo"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-24T23:38:00Z"
updated = "2026-12-25T09:18:57Z"
labels = ["standalone"]

[[acceptance]]
text = "Given an open bug whose base commit names it and that has no measured record, when ticket backfill runs, then it is listed under needs-stronger-evidence naming the measured requirement, not as closable or refused"
bound = false

[[acceptance]]
text = "ticket backfill report groups refused tickets by the E- code of the host-land comment"
bound = false
+++

Real run 2026-12-24 on a full-history clone (base experimental): 414 open tickets have work on the base, 0 would close, 140 need stronger evidence, 274 'refused earlier'. Of those 274, 270 were refused by E-EVIDENCE-MISSING (closing a bug/task/security ticket needs a measured record recorded by frob test against a lease), 4 by E-DONE-CRITERIA-UNBOUND / OPEN-CHILDREN / CHANGELOG-FRAGMENT. Applying backfill explicitly to one (a bug) wrote nothing closable: 'E-EVIDENCE-MISSING: run frob work first ... needs a measured evidence record'. So backfill's needs_more floor check (per criterion class) passes while the type-level close guard still refuses; the dry run's 'refused earlier' bucket and explicit --apply both overpromise. Fix: have plan fold the type-level measured requirement into Verdict::Needs (naming frob work + frob test), and report refused reasons from the comment grouped by code; decide separately whether landed commit evidence may satisfy the measured floor for already-landed backlog (owner policy).

Standalone: found while running backfill on the real ledger; follow-up to 01MAMTBPBH9BR9BS8E8VJ24QYR
