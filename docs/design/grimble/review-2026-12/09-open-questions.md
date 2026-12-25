# Open questions, all answered

> **Status:** draft | **Owner:** grimble | **Decisions:** proposed here; the owner said yes to D48, 25 December 2026 | **Audience:** contributor | **Implementation:** planned

About sixty lists on the design pages still say "open decisions" or "questions for the owner". Most of them were settled on 2026-12-17: the owner gave
every open item to the coordinator, who takes the recommended default (`language-v2.md:373`). This page says for each list whether the default
stands or what replaces it, so that no ticket has to wait for an answer again.

**How to use it:** a page that is not listed has no open question. Paths are under `docs/design/grimble/` unless they start with `shared/`. `D34` is a decision in
[01-decisions.md](01-decisions.md), `R70` a ticket in [02-tickets.md](02-tickets.md). For a question that stands in a ticket, search the ticket's handle in
02-tickets.md. When the pages are repaired (07-repairs.md, row 33), each list becomes one sentence: "answered, see the review of 2026-12".

## 1. The recommended default stands

`shared/adoption.md` 11, `cohesion.md` 12 (A; the names of states are not renamed), `shared/config-consolidation.md` 7, `debt-forms.md` 8, `design-guarantees.md` 13 (A),
`shared/discoverability.md` 7, `shared/drift-lock-v2.md` 8, `evidence-foundations.md` (f), `flows-v2.md` 11, `l9-l12.md` 8, `link-staleness-opinion.md`, `links.md` 12,
`planning-ambient-faults.md` 15, `shared/refactoring.md` 12, `shared/security.md` 5, `shared/tutorial.md` 7, `shared/verb-cohesion.md` 7, `vmodel-v2.md` 12 (all 17),
`shared/cli-contract.md` 2.7, `shared/rules.md` 9, `shared/packs-and-plugins.md` 11.

With one exception each:

| Page | Stands, except |
|---|---|
| `authoring-surface.md` 12 and 13.7 | rows 1, 2, 4 and 6: there are no items `audit` and `finding` and no clause `open` (D48) |
| `boundaries.md` 14 | nothing; for item 2 the spelling is `via a, b` |
| `concurrency.md` 12 | item 1: the word is `serialized per KEY` (D02) |
| `evidence-strength.md` 11 | `artifact` stays, `decision` goes (D10, D11) |
| `keyword-renames.md` 5 | item 2: one verb, `satisfies` (07-repairs.md, row 3) |
| `language-audit.md` 10 | row F: the arrow goes (D45). `propagate` stays |
| `reach-rules.md` 8 | the switch `[grimble] reach` goes (D33) |
| `work-truth.md` 10 | rows 1, 7 and 12: the plan of work stays in the ledger (D48) |
| `binding-corpus-and-open.md` 11 | 11.1 item 6: exceptions about the model stand only in the model file (D44). 11.2 item 4: no marker in the code, `frob refactor rename` and `ack --rename` do it. 11.2 item 11: there is no Warn, a rule is an Error or off, and old findings go into the baseline |

## 2. Something else was decided, or the page had no default

### `boundaries.md`, status of B2

| # | Question | Answer |
|---|---|---|
| 1 | id of the ownership check | FLOW005 as soon as it exists, MDL009 until then |
| 2 | the enforcer belongs to no node | own code: Error, reason `enforcer-unowned`. A library: Unresolved, until a pack has a `verifier` row for it |
| 3 | the enforcer of a `declassify` belongs to a third, shared node | allowed when that node's `clearance` is at least the higher label and its trust at least that of the sending node |
| 4, 5 | owned by both ends; `via-*` reasons | as written |

### `capability-narrowing-audit.md` 7

| # | Question | Answer |
|---|---|---|
| Q2 | a class for the own machine | no. `localhost` and `127.0.0.1` are hosts like any other |
| Q3 | working folder and own program file | separate atoms, `env.cwd` and `process.self` |
| Q4 | a constant of `libc` | is no `ffi` |
| Q5 | every command in a shell script | yes, one finding per program name, not per line |
| Q6 | which program the runner starts | a door with a parameter, declared once by the library (D19) |
| Q7 | a permission wider than its use | yes: CAP002, reason `wider-than-used`, and `grimble shrink` repairs it |

### `evidence-judge-notes.md`

| # | Question | Answer |
|---|---|---|
| 1 | what VMOD021 is | one finding for each thing that lacks proof, with the reason why each test does not count |
| 2 | where "critical" comes from | no longer needed: `evidence 2 kinds` stands on the requirement (D12) |
| 3 | a patched function | makes the test not count when the patched function lies on the way that counts. A name built at run time is Unresolved |
| 4 | patches that raise or wait | count as a fault. One that returns a made-up value needs a `double` |
| 5 | how to know that something was refused | from the outcome lines of the step (D34) or from the `via` function. A check that can decide nothing is not shipped |
| 6 | no walk supplies the facts | build the question first (N31), then the rule |
| 7 | overlap with PLAN005 and VMOD018 | confirmed: one cause, one finding |

### `step-properties.md` 10 and 11

| # | Question | Answer |
|---|---|---|
| 10.1 | must `atomic` and `compensate` be proved harder | they need a test in which something fails: evidence of the kind `fault` (R68) |
| 10.2 | stand-ins for a database | answered by `evidence-foundations.md` 6: a declared `double`, itself tested |
| 10.3 | another word than `timeout` | no. `timeout` always means "we do not know" (D21) |
| 10.4 | CAP008 before the known gaps are closed | close the gaps first |
| 10.5, 11.1 to 11.6 | | as written |

### `test-scope.md` 9, `rule-families-ci.md` 3.5, `rule-families-neat.md` 1.5

| # | Question | Answer |
|---|---|---|
| test 1 | what every test may do | also `thread` and `stdio.write`; `env.read` only for a fixed list of names that are no secrets |
| test 2 | helpers in a published library | stay `prod`; they belong in a crate only for tests |
| ci 1 | CI006 and CI007 | Errors from the start. A project that begins has a baseline |
| ci 2 | `frob init --ci` | yes, a template, after version 1 |
| ci 3 | the newest version of an action | only in `audit --online`, which one asks for |
| neat 1 | `require_effects` on by default | no |
| neat 2 | NEAT031 guesses from the shape of the code | a guess never fails (rule AD-2): it becomes a hint in `frob next` |

### `grmb-model-substrate.md` 19

| # | Answer |
|---|---|
| 1 | a pack owns further trust levels and labels |
| 2 | two repositories stay apart: the other side is a `foreign` node (D47) |
| 3, 4, 11 | as proposed in `binding-corpus-and-open.md` 11 and `shared/packs-and-plugins.md` 12.4.6 |
| 5 | void: the ladder L1 to L5 is gone, there are kinds of evidence (D12) |
| 6, 7 | exceptions stand in the model file, and end with a date or a ticket (D44) |
| 8 | `growth` is gone. No months in the units (D47) |
| 9 | MDL013 |
| 10, 12 | no marker for new files, no generated id in the file |
| 13 | not in version 1. A step that starts others and does not wait is reported as `parallel-steps`, RACE006 (R33 collects the cases) |
| 14, 16 | `repeat`, with a line per outcome (D04). No generic payloads |
| 15 | `entity` with `states` (D01) |
| 17 | the `///` text and the form of `authoring-surface.md` |
| 18 | a claim |
| 19 | hard deadlines are outside. `priority` of a queue is a pack rule (R34) |
| 20, 22 | `chain` is gone (D45). A hand-off is a flow into a queue, or `link NAME : queue` |
| 21 | the reader is `idempotent per KEY`; who relies on order says `expects ordering per KEY` (D02) |
| 23 | a log line is an effect for permissions and labels, never an outcome |
| 24 | `sorry` needs no `draft`; no `decision` item (D11) |
| 25 | a stakeholder is a row of level `need` (D10) |
| 26 | the ticket points at the scenario, it does not copy its lines (`work-truth.md` 10, row 6) |
| 27 | both stay: `module` is where names live, `system` is who does our steps. The system is written once (07-repairs.md, row 32) |
| 28 | void: the clause is gone |
| 29 | `scenario` stays |

### `independent-approval.md` 11, `distributed-stacks.md` 7, `shared/packs-and-plugins.md` 12.11

| # | Question | Answer |
|---|---|---|
| approval 1 | who approves a new permission | a reviewer who did not write it. Two for the dangerous ones (`l9-l12.md` D6). No level only for people (`language-v2.md`, ruling 4) |
| approval 2 | a person approves their own change | B: refused, like any other |
| approval 3, 4, 6 | where it is enforced, where the rows live, names | A, as amended in the page |
| approval 5 | old audit entries | no finding. A line in `frob next` |
| stacks 1 | words | `offers` stays, `needs` becomes `expects`, `dimension` and `always` go (D24) |
| stacks 2 | where `expects` stands | on the step |
| stacks 3 | when an offer needs more proof | when the requirement behind the step asks for `2 kinds` (D12) |
| stacks 4 | an offer nobody can check | blocks at once |
| stacks 5 | overlapping tickets | done in 02-tickets.md (R21, R33, R34, R75) |
| stacks 6, 8 | arithmetic of quorums, `rf` | rows of a pack |
| stacks 7 | a deployment that drifts | stays the stated limit: the language promises what a file shows |
| stacks 9 | time over retries | one sum (D20) |
| packs 4 | does the description count for the digest | yes. A changed description can change the meaning of an atom |
| packs 1 to 3, 5 to 8 | | as written |
| packs 9 | templates for claims | replaced by packs that bring rules and harms (D07, D13) |
| packs 10 | the small effects every node has | no silent default. One `policy` with these lines, and a node says `use` |

### `units-from-lithos.md` 6

| # | Answer |
|---|---|
| 1, 2 | `req`, `msg`, `evt` and `op` are counted apart; a `rate` is a count or a size per time, nothing else |
| 3 | `%` is a plain number, 1/100 |
| 4 | a pack may add a unit, not a new kind of quantity |
| 5, 6 | one kind of time; a date is a date, without arithmetic |
| 7 | yes, `unit sprint = 14 d;` |
| 8, 9 | the family is `UNIT`; checked while the model is read, one file at a time |
| 10 | yes: one table, generated |

### `unknown-callee.md` 9 (D43)

| # | Question | Answer |
|---|---|---|
| 1 | what `never N uses A` covers | everything that runs when N works. `itself` narrows it to its own code |
| 2, 3 | a proof from the whole program; reading other people's sources | not in version 1. A row by hand |
| 4 | exceptions from the ban on running text as code | none |
| 5 | tests that really start programs | a node of `kind test` owns the test folders and has narrow permissions |
| 6 | new words on `accept` | none |
| 7 | projects without a ledger | everything works; what nobody reviewed is counted and printed |
| 8 | one single person | the rule for one-person projects holds, and the record says so |
| 9 | Python and shell | Unresolved wherever the code stays open |
| 10 | a variable is renamed | the row has to be confirmed again |

## 3. Not decided here

These are about the tools and not about the two languages. They keep the answer their page proposes.

- `shared/sibling-contract.md` 11, items 2 and 5 to 8 (fields and size of the exchanged documents).
- `shared/universal-model.md` 9, items 2, 4 and 5 (how the code tree names nameless units and builds its digests). Item 1: `apply(kind=dataflow)` is enough for now. Item 3: yes.
- `shared/grl-v2/README.md`, items 3 to 5 (when the old rule engine may go). Items 1 and 2 are D17.
- `output-atoms.md` 7: three stated limits, nothing to decide.
- The ids PM014 to PM035 of the ticket tool (R84 has the rest).
