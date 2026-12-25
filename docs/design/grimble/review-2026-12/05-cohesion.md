# Does it fit together?

> **Status:** draft | **Owner:** grimble | **Decisions:** proposed here; the owner said yes to D48, 25 December 2026 | **Audience:** contributor | **Implementation:** planned

This page checks three things: whether the parts join (sections 2 and 3), whether a step of software development is missing (section 4), and what
the language should say about deployment and operations (section 5). The checks were done by hand on [04-worked-example.grmb](04-worked-example.grmb.txt).
No tool has run on it.

## 1. Short answers

**Do the parts work together?** The core does. Goal, scenario, step, code and test form one chain, and permissions, labels and flows are checked against
the same code. Seven places did not join:

| Did not join | Now joined by |
|---|---|
| requirement rows and the goals of users: two trees that never touched | a row may `satisfies` a goal ([D10](01-decisions.md#d10)) |
| what stops a mistake and what shows it: the first stood in comments | `enforced_by` beside `verified_by` ([D09](01-decisions.md#d09)) |
| several steps that change one stored thing, each in its own scenario | `entity` with its legal states ([D01](01-decisions.md#d01)) |
| everything after the merge: release order, old rows, alerts, going back | `job`, moves by a migration file, `monitored_by` ([D25](01-decisions.md#d25) to [D27](01-decisions.md#d27)) |
| what the model names and what the program really runs: a step could stand on dead code | every place of a step is reached, every way in has a step ([D32](01-decisions.md#d32)) |
| a number in the model and the same number in the code | wherever a number has an `enforced_by` place, the two are compared ([D38](01-decisions.md#d38), [D40](01-decisions.md#d40)) |
| the label of a flow and the secret field inside its record | the label stands on the contract, and a field may have its own ([D36](01-decisions.md#d36)) |

**Do the V-model, the use cases and the capabilities need changing?** All three change and none is replaced. Section 6 lists what stays, changes and goes.

**Is a step of software development missing?** The biggest gap was the life of stored data. Next came who may do what and to whose things, then hostile
use, then retiring old things, and the question whether what was built and tested is switched on at all. After the changes the steps still left out are left out on purpose, and section 4 gives the reason for each.

**Are deployment and operations covered?** Only partly today. After the changes the language covers what a file in the repository can show, and packs compare the
deployment files with the model. Section 5 draws the line.

## 2. One feature, from the need to the day it is retired

Every line below stands in the worked example. "Holds on to" is the declared name that ties it to another part, so a typo or a deletion is a finding.
*new*: the design has no rule for it today, 17 of the 27 rows. *today*: it has one, even where a word on the line changes.

| | Step | Line in the example | Holds on to | If somebody breaks it | |
|---|---|---|---|---|---|
| 1 | need | `need_money_is_safe : need` | - | nothing satisfies it: VMOD001 | today |
| 2 | requirement | `r_pay_once ... evidence 2 kinds` | the need, the goal | one kind of evidence only: VMOD021 | today |
| 3 | goal | `customer { gets_money; }` | scenario `pay` | no scenario: PLAN001 | today |
| 4 | harm | `thief { is_paid_twice; }` | scenario `replay blocks ...` | nobody blocks it: THR001 | new |
| 5 | design decision | `queue_before_bank` and its claim | the goal, two nodes | the API calls the bank directly: CLAIM001 | today |
| 6 | parts and permissions | `f_bank { ... may net.connect(host=...) }` | the code of the node | another host is contacted: CAP001 | today |
| 7 | how secret | `contract account_row : Pii` | the flows and stores that carry it | the record is written into a log: FLOW025 | new |
| 8 | how much | `limit 10 req/min per customer enforced_by ".../limits.py::ASK"` | the boundary, the number in the code | somebody makes it 1000 in the code: VMOD024 | new |
| 9 | stored thing | `entity payout { ... states ... }` | contract, enum in the code | enum and table differ: ENT003 | new |
| 10 | record of who did what | `audit_line { only api adds ... }` | the statements in the code | somebody changes a line: ENT001 | new |
| 11 | who may | `only account.owner else forbidden` | owner of the entity, guard | the guard is not called: WHO002 | new |
| 12 | step | `sends_payout : { ok, refused, timeout }` | every arm of the scenario | an arm is missing: MDL022 | today |
| 13 | way in | `api "bank/api/routes.py::post_payout"` | the routes of the app that is started | the route is gone, the function and its tests are still there: PLAN046 | new |
| 14 | silence | `timeout => system.asks_bank` | the states of `payout` | money goes back too early: ENT006 | new |
| 15 | errors | `"...::Refused", 422 => refused;  else => timeout;` | the errors of the client library | the code catches everything and answers `refused`: PLAN047 | new |
| 16 | rule over the code | `enforced_by BANK001` | the rule file | the rule is switched off: VMOD024 | new |
| 17 | test | `verified_by "..."`, `double fake_bank` | outcome, flow | the stand-in answers differently from the bank: FLOW017 | today |
| 18 | order of the release | `ci.ships_payouts only after ci.tests_everything` | jobs in `release.yml` | a `needs:` is dropped: ORD001 | new |
| 19 | old rows | `queued -> requested by ".../0043_drop_queued.sql"` | states, migration file | the line is missing: ENT008 | new |
| 20 | old and new code together | `versioning(... compat=full)` | the shape in the code | a field changes in a way old code cannot read: FLOW015 | today |
| 21 | switch on for a few | `accept CAP001 ... flag.read("fast_lane") ... until=` | the permission | the date passes: CAP001 is back | today |
| 22 | deployment file | `config "deploy/payout_svc.yaml"` | the node, `within 10 s` | a restart cuts a payment off: GUAR006 | new |
| 23 | alert | `monitored_by "ops/alerts.yml::asking_is_slow"` | the limit | it fires later than the limit allows: MON002 | new |
| 24 | incident | the regression test of the ticket | the invariant it stands behind | nothing to break: the link is derived | new |
| 25 | going back | `frob release status` | migration lines, `compat` | nothing to break: a report | new |
| 26 | retiring | `payout_request_v1 { deprecated until=... }` | the flows that still use it | a new user, or the date passes: DEPR002, DEPR003 | new |
| 27 | forgetting a person | `erases Pii everywhere within 30 d` | labels on contracts, `clearance` of the stores | a store has no answer: FLOW013 | today |

One thread, read upwards from the alert in the night to the promise it breaks:

```text
need_money_is_safe
  ^ satisfies
r_pay_once                                                     asks for evidence of 2 kinds
  ^ satisfies
payout.one_debit                                               "a payout debits its account at most once"
  |- enforced_by   0007_debits.sql::payouts_debit_key          the database refuses the second debit
  |- verified_by   prop_payout.py::one_debit_in_any_order      kind 1: property
  |- verified_by   test_records.py::the_same_request_again...    kind 2: example
  `- monitored_by  alerts.yml::double_debit                    tells us if it happens anyway
        fires -> incident ticket -> its regression test stands behind `one_debit`
              -> the ticket prints: proves payout.one_debit
```

## 3. How the parts join

Each join is one word and is read in one direction. The thing on the right never has to name the thing on the left.

| From | Word | To |
|---|---|---|
| requirement row, claim, invariant, scenario | `satisfies` | a row above, or a goal |
| design row | `delivers` | a rule, a command, a pack: the tool looks whether it exists |
| ticket | `implements` | a row of the model. The plan of work stays in the ledger ([D48](01-decisions.md#d48)) |
| scenario | `blocks` | a harm: a goal of an `adversary` |
| outcome, a promise of a step (`idempotent`, `atomic`, `within`), `end ok`, invariant, boundary, row, `on_fault`, a page's `only` | `verified_by` | a test. For a `bound` also a measurement |
| row, invariant, `only`, `limit`, a move `after 15 min` | `enforced_by` | a rule, or a place in code or in a file. Two numbers are compared |
| `bound`, invariant, requirement | `monitored_by` | an alert |
| entity | `in node`, `in memory of`, `holds`, `owner` | a node, a contract, an actor |
| a move between two states | `by`, `after` | an outcome of a step or a migration file, or the time that passed |
| step, `limit`, `rate` | `per` | an entity, an actor, a field |
| an error in the code, a flow that fails | `=>` | an outcome of the step |
| step, page | `only` | an actor, or the owner of an entity |
| step | `api`, `handler`, `cli`, `topic`, `ui`, `job` | a place in code, or a job of a pipeline |
| flow | `sends`, `returns` | a contract, which carries the label |
| boundary | `endorse ... via` | a flow, and the function everything goes through |
| `double` | `stands_for` | a flow |
| contract, step, page, node | `deprecated ... replaced_by` | its successor |
| `sorry`, `planned`, `assumed`, `accept`, `exempt` | `on`, in place of the evidence, or in front of the place | any of the above: what is owed, not there yet, relied on, tolerated or never applies |

**Every promise has the same four answers.** *Stopped* by what (`enforced_by`), *shown* by what (`verified_by`), *watched* by what (`monitored_by`), and if
none of these exists yet: *owed* until when. That is the idea that holds the language together, so it is the third rule on the
[one-page sheet](06-cheat-sheet.md).

## 4. Every step of software development

I compared the design with five published lists. The letters say which of them names the step.
**S** [SWEBOK v4](https://en.wikipedia.org/wiki/Software_Engineering_Body_of_Knowledge) (IEEE Computer Society), with the chapter -
**I** [ISO/IEC/IEEE 12207:2017](https://cdn.standards.iteh.ai/samples/63712/0bc6d9107eeb46d88dbc7b628b12cf4b/ISO-IEC-IEEE-12207-2017.pdf), with the process (a 2026 edition exists, I read the 2017 list) -
**N** [NIST SP 800-218](https://nvlpubs.nist.gov/nistpubs/specialpublications/nist.sp.800-218.pdf), secure development, with the practice -
**D** [DORA capability catalog](https://dora.dev/capabilities/) (Google Cloud) -
**G** [Google's launch checklist](https://sre.google/sre-book/launch-checklist/) (SRE book, appendix E).

*has*: the design already says it - *completed*: it was half there - *new*: added by this review - *pack*: rules that read other files, no words in the language -
*beside*: another part of frob does it - *out*: left out on purpose.

| Step | Named by | What says it | |
|---|---|---|---|
| **Find out** | | | |
| What users and the business need | S1 I6.4.1 I6.4.2 D | `goal`, `artifact ... : need` | has |
| Requirements, limits included | S1 I6.4.3 N-PO.1 | `artifact ... : requirement`, `bound`; now joined to goals | completed |
| What will not be built | | `non_goal` | has |
| How it is used, with its screens | S1 | `scenario`, `page` | has |
| Who might misuse it | S13 N-PW.1 G | `adversary`, `blocks` | new |
| Who may do what, and to whose things | S13 G | trust and permissions for machines; `only` and `owner` for people | completed |
| Personal data and secrets: where they may go, when they go away | S6 | labels on contracts and fields, `clearance`, `erases`; FLOW025 finds them in logs and keys | completed |
| **Design** | | | |
| Parts and what flows between them | S2 I6.4.4 D | `node`, `flow`, `contract`, `boundary`, `claim` | has |
| Things with a life, stored or in memory | S3 I6.4.5 | `entity`, also what time does to them | new |
| Two at once, and failure | S3 G | outcomes, `per KEY`, `within`, `on_fault`; an error may not look like an answer (PLAN047) | completed |
| Decisions and their reasons | I6.3.3 | a `system_design` row, a page, a claim that keeps it true | has |
| **Build** | | | |
| Plan and track the work | S9 I6.3.1 I6.3.2 D | the ticket tool; a design row only says what it `delivers` | beside |
| Coding rules | S4 N-PW.5 D | the rule language, the permission scan | has |
| Other people's code | I6.1 N-PW.4 G | VET rules; a `foreign` node and what it may do | has |
| Settings and secrets | N-PW.9 | the permission `env.read`; GUAR009 compares with the deployment files | pack |
| Review | N-PW.7 I6.3.8 D | approval of whatever loosens a rule or widens a permission | has |
| Versions of everything | S8 I6.3.5 D | git, lock files, versions of contracts | has |
| **Prove** | | | |
| Tests at every size | S5 I6.4.8 I6.4.9 D | `verified_by`, `double` | has |
| Is it switched on, and is all that is switched on known? | | PLAN046, PLAN057 | new |
| How strong a test is | S5 | kinds of evidence, `evidence 2 kinds`, mutation takes evidence away | completed |
| Acceptance: does the user get it? | I6.4.11 | the end of the goal's scenario; the test must come in through the real entrance | completed |
| Speed and load | S5 G | `bound`, `within`; a measurement counts for a limit | completed |
| Attacks | S13 N-PW.8 | the tests of `blocks` scenarios; the web security pack | new |
| Accessibility, other languages | S5 | rules A11Y, CONTRAST, I18N | has |
| **Ship** | | | |
| A clean build pipeline | N-PO.3 N-PW.6 D | CI001 to CI017 | has |
| Nothing goes out unchecked | S6 D G | step kind `job`, `only after` | new |
| Versions, notes, tags | S8 | the release tool, REL rules | beside |
| Proof of what was built | N-PS.2 N-PS.3 | JOB002: signature or build record | pack |
| Old and new version side by side | S6 | `compat`, `ships with` | completed |
| Old rows to the new form | S6 I6.4.10 D | a move `by "migration file"`, and its place in the pipeline | new |
| Switch it on for a few first | G | a flag is an `accept` that ends | completed |
| Percentages, copies, health checks, regions | S6 G | they stay in the deployment files; GUAR006 to GUAR008 compare | pack |
| Go back | S6 | the readiness report of a release says what blocks it | new |
| **Run** | | | |
| Notice that a promise breaks | S6 D G | `monitored_by` | new |
| Faults, outages, overload | S6 G | `on_fault`, `survives`; a `limit` on every way in from outside | completed |
| What production allows | S6 | GUAR005 compares permission files with the flows | has |
| Backup and restore | S6 G | planned: `offers rpo` against the backup settings. How long a restore takes can only be shown by a drill | has |
| Weaknesses found after the release | N-RV.1 N-RV.2 | VET002; live advisories are ticketed | beside |
| Learn from an incident | S6 N-RV.3 | its regression test shows which promise it proves | new |
| Runbooks | S6 | MON003: the alert has a link and it works; GUAR012: the commands in it exist | pack |
| On-call, service reports, capacity, cost | S6 G | nothing in a repository can show them (`design-guarantees.md:50`, `:88`) | out |
| **Change and end** | | | |
| Upkeep: drift, debt, impact | S7 I6.4.13 | drift checks, debt with a date | has |
| Retire an interface, a step, a service | I6.4.14 | `deprecated until=` | new |
| **Around it** | | | |
| Documentation for users | D | DOC rules | beside |
| Did it help in the field? | D | nothing here: the web tool that shows the numbers (UX010 to UX012 are not built) | beside |
| Test data | D | nothing. No rule I could think of had something to hold on to | out |
| People, contracts, budgets, project risk | I6.1 I6.2 I6.3.4 S9 S15 D | not a matter of code; `risk` was refused before (`language-v3-exploration.md:243`) | out |

## 5. Deployment and operations: what belongs where

The dividing line is already in the design (`design-guarantees.md:86-88`): **the language may promise only what a file in the repository can show.**
A percentage in a rollout tool or a name on a duty roster can change without a commit, so a word for it would promise something nobody checks.

| In the language | In packs, which read other files | Left out |
|---|---|---|
| order of the pipeline: `job`, `only after` | the stop time is shorter than the longest `within` (GUAR006) | rollout percentages and waves |
| old rows: a move `by "migration file"` | several copies, but a lock inside one process (GUAR007) | numbers of copies, regions |
| two versions at once: `compat`, `ships with` | a deployment file no node names (GUAR008) | names on call, service level texts |
| flags: `accept ... until=` | a setting the code reads and nobody sets (GUAR009) | capacity and cost |
| alerts: `monitored_by` on a limit, an invariant or a requirement | runbooks (MON003, GUAR012), signatures and build records (JOB002) | how long a restore takes |
| faults and outages: `on_fault`, `survives` | does the alert's metric exist (MON004), does it fire in time (MON002) | |
| the end: `deprecated until=` | the browser policy and the proxy (GUAR010), what the image holds (GUAR011) | |

**A release, seen from the tool.** Before the merge the checks run on the pull request. In the pipeline, ORD001 and JOB001 hold the order: test, move
old rows, ship. `frob release status` lists what would block going back. The new part is switched on behind a flag that ends by itself. The alerts watch the limits
and the invariants. If one fires, the regression test of the incident leads back to the promise. When the date of the old version comes, whoever still uses it is
a finding.

## 6. V-model, use cases, capabilities, rules

| | Stays | Changes | Goes |
|---|---|---|---|
| **V-model** | rows with a `ref`, five levels, direction of the links, evidence | the top two levels are called `need` and `requirement`; a row may serve a goal; `enforced_by`; `evidence 2 kinds`; a `sorry` line for what is not decided | five test-side levels, `decision`, `verified_by ... for PART`, order and size of the work, the planned `open`, `audit`, `finding` |
| **Use cases** | actor, goal, scenario, page, a step with *all* its outcomes, `->`, `=>` | `adversary` and `blocks`; `only`, `owner`; `repeat`; `per KEY`; every path is checked against the states of the thing, pauses included; `job` steps; errors of the code become outcomes in the step; places are reached; `planned`, `by_hand` | `exclusive`, `fails with`, `-!>`, `handle`, `chain`, `impl`, `one_of` |
| **Capabilities** | nothing is allowed by default, a reason for every permission, "cannot tell" is a finding, two reviewers for the dangerous permissions | one sentence for "must not"; doors for shared code; an approval of a `policy` lists every node it widens; `never` means everything that runs; four effects of the browser; an exception covers one place and ends | `ceiling`, `template`, `namespace`, the bare `never`, the planned `taint` |
| **Rule language** | `for`, `where`, `forbid`, `require`, `report`, examples as tests | sees every word of the model; `use "lib.grl"`; quotes mean glob and slashes mean regular expression | `severity`, `matches` for globs, two definitions of "owner of this code" (D13) |

## 7. One idea, one word

**Said in several ways before, in one way now**

| Idea | Before | Now | |
|---|---|---|---|
| must not | a claim, a clause, `ceiling`, a bare `never` | `never SUBJECT uses ATOM` | [D05](01-decisions.md#d05) |
| at the latest | `within`, `attr delay` | `within`, in a queue `taken within` | [D30](01-decisions.md#d30) |
| how long the user waits | three ways to add it up | one sum | [D20](01-decisions.md#d20) |
| only these | `only "f"`, `only (table=...)`, `bound writers` | `calls only`, `reads only`, `only X writes` | [D31](01-decisions.md#d31), [D01](01-decisions.md#d01) |
| a named bundle | `policy`, `template` | `policy` | [D18](01-decisions.md#d18) |
| a decision | `decision`, a design row, a file with 207 records | a design row, a page, a claim | [D11](01-decisions.md#d11) |
| what a test belongs to | on the thing, or `for PART` somewhere else | on the thing | [D24](01-decisions.md#d24) |
| a permission that ends | `accept`, `may ... until=` still on two pages, a planned `gate` item | `accept ... until=` | [D28](01-decisions.md#d28) |
| order of labels | `Pii` in one language, `Confidential` in the other | one list for both | [D13](01-decisions.md#d13) |
| a pattern in quotes | a glob here, a regular expression there | always a glob | [D14](01-decisions.md#d14) |
| how secret something is | on every flow, on the planned `taint` | on the contract; a field may have its own line | [D36](01-decisions.md#d36) |
| what follows from an error | `-!>`, `handle`, the map in a `chain` | `SOURCE => OUTCOME;` in the step, then the outcome's line in the scenario | [D34](01-decisions.md#d34), [D45](01-decisions.md#d45) |
| not there yet | silence, an Error, an `accept`, a `sorry`, the planned `open` | `planned` for a place, `sorry` for a proof or a decision | [D41](01-decisions.md#d41), [D48](01-decisions.md#d48) |
| how much is let in | `rate`, and only for `foreign` nodes | `limit` at the boundary, with the place that holds it | [D40](01-decisions.md#d40) |

**Look alike, and stay apart on purpose**

| Words | The difference |
|---|---|
| `enforced_by`, `verified_by`, `monitored_by` | stops it, shows it before the release, tells us after it |
| `retry`, `repeat`, `restart` | it failed, the same again - there is more to do, the next one - the process died, start again |
| `entity`, `shared` | a thing with a life - a variable and the lock that guards it |
| `rate`, `limit` | the load we expect - above it we refuse |
| `within`, `after` | no later than - as soon as this much time has passed |
| `never A uses X`, `never A itself uses X` | in everything that runs - in its own code |
| `only after`, `states` | order inside one run - order across days and runs |
| trust level, `only WHO` | how far we trust a machine - which person may |
| `never` in a model, `forbid` in a rule | what must be true - what to report |
| `sorry`, `planned`, `accept`, `assumed`, `exempt` | a proof or a decision is owed - a place in the code is not there yet - a true finding may stand until a date - we rely on it - it never applies here |

**One meaning per word:** `within` = no later than (in a `restart`: the window in which restarts are counted) - `only` = nobody and nothing else -
`by` = caused by - `via` = the way everything goes through - `key` = the field that tells two of them apart - `timeout` = no answer came, so we do not know -
`offers` = others may rely on it.

## 8. When two parts speak about the same thing

| Two parts | Who decides |
|---|---|
| the states of a thing and `compensate` | the state table. ENT006 reports an undo that cannot work, PLAN060 and PLAN061 stay silent: one mistake, one finding |
| the state table and the enum in the code | neither. A difference is a finding until a person fixes one of them |
| the pipeline file and a claim about it | the file says what happens, the claim says what must. The model never repeats the order of the jobs |
| `enforced_by RULE` and an `accept` for a finding of that rule | the `accept` wins, and the requirement says so (VMOD024) |
| `monitored_by` and `verified_by` | an alert never counts as evidence |
| a limit on a goal and `within` on its steps | the goal says what is promised, the steps must fit into it |
| trust, `clearance` and `only` | all three must agree. None of them opens what another one closes |
| the lint for unused code and a step on dead code | PLAN046 speaks where the model names the place, the lint about all other code |
| the `rate` of a flow and the `limit` of its boundary | neither. A load above the limit is a finding (FLOW024) |
| a design row and its ticket | the code says whether it is built, the ledger whether it is closed. WORK012 reports when they differ |

## 9. What following the feature turned up, and what it cannot show

Eight rules of my own first draft did not fit together. They are fixed in the decisions:

1. An undo after a `timeout` was reported twice, by the plan rule and by the state table. The table now decides alone.
2. An order claim demanded its steps on paths that end in a harm. Those paths are no longer judged.
3. A state that only old rows still have was reported as unreachable. Such past states are left out of the walk.
4. The node that holds the database was reported as an unlisted writer because of its migrations. It is not a writer.
5. The one-second limit covered the queue and the bank, which the customer does not wait for. Each now has its own goal.
6. "One level up" would have refused the 28 design rows that point straight at a requirement today. Only a design row that points at a need is refused.
7. The release was written down twice, in the workflow file and as a scenario. The workflow file alone counts now.
8. The longest wait in a queue was written `within`, and readers timed the wrong thing with it. It is `taken within` now.

And one hole in the example itself: when every way in got its `limit`, the refund order and the closing of an account turned out to have no flow of their own.
`f_orders` and its boundary are new.

**Not shown:** no snippet has been parsed, no check has been run, and nobody has measured how long the walk over the states takes. The feature is a payment. It has no
streams, no machine learning and no hardware, so it says nothing about how the language does there. Streams and fan-out are left open on purpose (R33).
