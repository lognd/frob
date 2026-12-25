+++
id = "01MAPT92R8NW192ANAX614SC7T"
title = "No planning rule can fail a check"
type = "story"
category = "todo"
priority = "high"
points = 5
parent = "01MAFYZ3KAME3G2CMPTG2PQ9Z4"
reporter = "lognd"
created = "2026-12-25T14:39:31Z"
updated = "2026-12-25T14:40:46Z"
idempotency_key = "open-2026-12-F27"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-pm/**", "crates/frob-release/src/criteria.rs", "crates/frob-worktree/src/ready_gate.rs", "frob.toml", "crates/frob-worktree/src/cycle_gate.rs"]

[[links]]
kind = "blocked-by"
target = "01MAPT8QMJP4GTRJD6FC7ER33C"

[[acceptance]]
text = "The page of planning rules lists what stays and which close or release relies on it; PM038 is built in F26 (~33F4FG3) and only stays here"
bound = false

[[acceptance]]
text = "`cycle new` needs `--goal`; `cycle assign` refuses a ticket that cannot start; `work K` asks the same function: a missing field is refused with the command that adds it, a blocker that is not met with `E-TICKET-BLOCKED` and the lines `frob work BLOCKER` and `frob ticket unlink K BLOCKER`. Files in common never refuse"
bound = false

[[acceptance]]
text = "`FROB_TICKET_GATES` is gone; test repositories say `ready_requires = []`; a test lists every environment variable that decides something"
bound = false

[[acceptance]]
text = "Exit criteria of milestones and `[pm.metrics]` go; a sentence no count contains becomes a criterion of a ticket"
bound = false

[[acceptance]]
text = "`frob check` on this repository has no finding about planning"
bound = false

[[acceptance]]
text = "What PM026 caught stays inside the close: a diff that changes the public surface (a route, a command or its options, a variable read from outside, a `pub` item of a library crate) needs a yes to `ticket:K`, whatever type and points say, also when a test came with it; each of the four is a fixture"
bound = false

[[acceptance]]
text = "It changes what the ledger stores: the number of FL17 goes up in this change, and the conversion comes with it"
bound = false

[[acceptance]]
text = "The ticket types `invariant` and `custom` and the comment kinds `question` and `answer` are gone; the one ticket of type `invariant` becomes a `task`"
bound = false

[[acceptance]]
text = "The fields `class`, `assignee`, `reporter`, `persona`, `capability`, `outcome_text`, `flavour` and `claim_idle_days` are gone; the 80 tickets that hold such a story get it as the first sentence of their text"
bound = false

[[acceptance]]
text = "`E-PM-CYCLE-OVERDUE` and `E-PM-NOT-IN-CYCLE` are gone: with two cycles past their end `frob work K` starts a ticket without `--unplanned` or another class, it joins the running cycle marked `added`, and `next` has one line that says which cycle to close"
bound = false
+++

PM001, PM003 to PM014, PM020 to PM029, PM031 to PM037 and PM040 go with their settings. A planning rule stays only where the ledger says something false that a close or a release relies on: PM002 in `check`; PM038, PM039 and PM047 in the close; PM051 at a release. Refusals stand where somebody writes.

Words: ready_requires.

Rules: PM002 PM038 PM039 PM047 PM051.

Takes away: `frob milestone criterion add`, `frob milestone criterion remove`, `frob milestone evidence add`, `frob milestone evidence list`, `frob milestone new` `--criterion`, `[pm] max_story_points, pull, ready_min, sprint_gate, strict`, `[pm.classes] expedite_max, intangible_share`, `[pm.max_age_days] in_progress, ready`, `[pm.wip] in_progress_per_identity, ready`, `[tickets] good_first_max_points, good_first_min`.

Decided in FL27 (docs/design/shared/open-points-2026-12/04-frob.md#fl27). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F27.

no-story: the story behind it is the decision page; this ticket builds one part of it.
