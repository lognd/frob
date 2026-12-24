# Tickets

> **Status:** draft | **Owner:** grimble | **Decisions:** proposed here, none accepted yet | **Audience:** contributor | **Implementation:** planned

30 new tickets (118 points), 39 existing ones to change, 23 to close, and 11 slices that were ticketed twice.
[tickets.json](tickets.json) holds the same content with fields named like the `frob ticket` options.

**Keys.** `N` is a new ticket, `R` an existing one that changes. `D` is a decision in [01-decisions.md](01-decisions.md).

**Order of work**

1. Post section 5 on the gate ticket (R31). The stress-test additions wait for it.
2. Close section 4, change section 3. Read each ticket before you touch it: I read them in a copy of the ledger from 2026-12-24.
3. Create section 2. N30 is a bug in today's approval rule; its fix is ready on the branch `fix/code-eval-two-reviewers` and waits for nothing: land it first. Give a new ticket its real id wherever another one says it needs it. *Needs* lists the tickets that block it (`--blocked-by`). A wave is only a sensible order and blocks nothing.

**Commands** (taken from the docs, I ran none of them; nothing reads the JSON file by itself)

```text
frob ticket new --title "..." --type task --points 5 --priority medium --parent ULID --label no-story --scope 'glob' \
     --acceptance "..." --body "..." --blocked-by ULID --idempotency-key review-2026-12-N16
frob ticket update ULID --title "..." --points 5 --add-acceptance "..."          then: frob ticket comment ULID --subtype decision --body "..."
frob ticket link BLOCKER ULID --kind blocks                                   (gives an existing ticket something it needs)
frob ticket drop ULID --reason "..."
frob ticket link DUPLICATE ORIGINAL --kind duplicates                         then: frob ticket close DUPLICATE --outcome duplicate --reason "..."
```

Repeat `--scope`, `--acceptance` and `--blocked-by` once for each value. Points stand under each title, and so does the type when it is not `task`; the priority is always
`medium`. `new_scope` in the JSON file (N01) is `--new-scope`: files that do not exist yet.

Two criteria stand in the JSON file and are not repeated below. A ticket with new rules owes for each rule a page, a fixture that fires, one that stays
silent, and a message that says what to write. A ticket with new words owes their row in the word list, on the one-page sheet and in the formatter.
Each body there ends with "No story: a slice of the language design.", because the label `no-story` wants its reason in the body.

## 1. The whole plan at a glance

| Wave | New | Existing tickets that belong to it |
|---|---|---|
| 0 First: one hole to close, then paper | N01 (1), N02 (5), N03 (2), N30 (1) | R28, R31, R32 |
| 1 Words: before anything new is built on an old spelling | N04 (3), N05 (8), N06 (3), N07 (5), N08 (3) | R13, R17, R27, R29, R36, R37, R38, R39 |
| 2 Stored things | N09 (5), N10 (3), N11 (8), N12 (5), N13 (3), N14 (3) | R01, R02, R03, R04, R30, R33, R34, R35 |
| 3 Order, hostile use, and who may | N15 (5), N16 (5), N17 (5) | R05, R06 |
| 4 Requirements and users | N18 (5) | R07, R08, R09, R10, R11 |
| 5 The rule language | N19 (5), N20 (3), N21 (3) | R12, R14, R15, R16, R23, R24, R26 |
| 6 Time and failure | N22 (5) | R18, R19, R20 |
| 7 Shipping and running | N23 (3), N24 (5), N25 (3), N26 (2), N27 (3), N28 (3), N29 (5) | R21, R22, R25 |

Longest chain: N01 -> N02 -> N04 -> N05 -> N06 -> N09 -> R01 -> N11 -> N12 -> N25.

## 2. Create

### Wave 0. First: one hole to close, then paper

**N01 - Put the language review of December 2026 into the repository**<br>
1 point - docs - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

**Ready to land:** the branch `design/grimble-review` holds the review as docs/design/grimble/review-2026-12/, its line in the README of docs/design/grimble and its entries in docs/design/pages.toml. It is the input for the tickets below. It is a proposal, not the current language, and its first line says so. It cites four files under `platform/` that exist only on the owner's local branch design/platform-stress.

- [ ] docs/design/grimble/review-2026-12/ holds the pages 00 to 07, the two example files and tickets.json
- [ ] The README of docs/design/grimble links to it in one line that calls it a proposal, and docs/design/pages.toml lists its pages
- [ ] The first lines also say where the four stress-test files are

Scope: `docs/design/grimble/review-2026-12/**`, `docs/design/grimble/README.md`, `docs/design/pages.toml`

**N02 - Repair the grimble design pages that contradict each other**<br>
5 points - docs - needs N01 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

07-repairs.md lists each place where two pages say different things or a page still shows a ruled-out form. Most rows need no decision and are done here. A row that names a decision (D...) or another ticket is done there: leave it.

- [ ] Every row marked N02 that names no decision and no other ticket is done, and its old text is gone from the page
- [ ] Each row that was left is named in a comment on the ticket that will do it
- [ ] The docs rules report nothing new

Scope: `docs/design/grimble/**`, `design/usecases/**`

**N03 - Repair the GRL design pages that contradict each other**<br>
2 points - docs - [D16](01-decisions.md#d16) - needs N01 - parent `01MAFWTG0Z0TQGK3SN8VW9HXGT`

The rows marked N03 in 07-repairs.md. Add one sentence to the surface-syntax page: a rule says what to report (`forbid`, `require`), a model says what must be true (`never`).

- [ ] Every row marked N03 that names no decision is done, and each one that was left is named in a comment on R26
- [ ] The year, the doi and the date in the three literature rows are the ones in the table

Scope: `docs/design/shared/**`

**N30 - Permission to run text as code gets by with one reviewer: the rule looks for `eval`, the name is `code.eval`**<br>
1 point - bug - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

**The fix is written and tested, but not landed.** It is on the branch `fix/code-eval-two-reviewers` (commits `bf1dab07d19` and `7b44bd04e48`, cut from dev-next `7ac5a213066`). Left to do: create this ticket, add its changelog entry with `frob ticket fragment`, land the branch. The first commit puts the registry's name into `GRANT_HIGH_ATOMS` (crates/gob-lock/src/approval.rs:214); the ruling is l9-l12.md:27. The second takes the class from what a grant covers: with a pack in the repository that declares core names, `own::code.eval`, `code` and `own::process` got by with one reviewer too. No model in the repository grants `code.eval`; elsewhere, one that a single reviewer approved reads under-tier until a second one signs. Found on the way and not fixed: the check's own pack loader (crates/grimble-check/src/packs.rs) takes a pack that declares a core name, and a pack prefix skips MDL008, so `may own::process` passes where `may process` is refused. That needs a ticket of its own.

- [ ] A grant of `code.eval` is class grant-high on every node, and one approval does not cover it (tested on the branch)
- [ ] A test in grimble-bind looks up every name of GRANT_HIGH_ATOMS in the registry, so that a rename breaks the test and not the rule (on the branch)
- [ ] A grant that covers `code.eval` under another name has the same class (tested on the branch)

Scope: `crates/gob-lock/src/approval.rs`, `crates/grimble-bind/**`, `crates/grimble/tests/it/ack_grants.rs`, `crates/grimble/embedded/docs/reference/rules/CAP005.md`, `docs/reference/rules/CAP005.md`

### Wave 1. Words: before anything new is built on an old spelling

**N04 - Say `item` wherever messages, JSON and pages mean any declared thing**<br>
3 points - [D01](01-decisions.md#d01) - needs N02 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

Messages, JSON fields and about 510 places in the design pages call every declared thing an entity. N09 needs that word for a stored thing. Rename before anything new uses it.

- [ ] No message and no JSON field says entity for a declared item (today 46 strings in 12 crates, tests not counted)
- [ ] What reads the JSON (crates/gob-check/src/sibling_doc.rs, crates/frob-evidence/src/design.rs) changes in the same commit, and the changelog names the field
- [ ] grmb-entities.md becomes grmb-items.md through `frob refactor move`, so every link follows

Scope: `crates/grimble*/**`, `crates/frob*/**`, `crates/gob-check/**`, `crates/gob-symbols/**`, `crates/gob-directives/**`, `crates/gob-testsupport/**`, `docs/schemas/**`, `docs/design/pages.toml`, `docs/README.md`, `changelog.d/**`, `docs/design/grimble/**`, `docs/reference/**`

**N05 - Clearer words in one change set, each old word answered with the new one**<br>
8 points - [D10](01-decisions.md#d10), [D12](01-decisions.md#d12), [D30](01-decisions.md#d30), [D31](01-decisions.md#d31) - needs N04 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

old -> new: `critical;` -> `evidence 2 kinds;` | `fails with {}` -> `fails only with {}` | `only "f"` on a flow -> `calls only`, `reads only`, `writes only` | `key "x"` on a node or a `link` -> `code_name "x"` | `attr delay = Q` -> `taken within Q;` on a flow into a queue | `requirements` -> `need` | `requirement_spec` -> `requirement` | `offers retention = Q` -> `offers retention <= Q` (ruled before, the parser still wants `=`). No aliases: this is before version 1.

- [ ] Each old spelling is MDL000 and its message prints the finished new line (extend `renamed_word`, crates/grimble-model/src/keywords.rs:138)
- [ ] A test puts each printed line in place of the old one, exactly as printed, and the file parses
- [ ] The 15 files under design/ and every example in the pages use the new words
- [ ] `taken within` on a flow whose target is not of kind `queue` is refused and points to the step; `age` on a flow that reads a queue is refused and offers the two meanings of D30
- [ ] The approval class `accept-critical` (crates/gob-lock/src/approval.rs:198, read by nothing) goes with the word `critical`
- [ ] The grammar page is generated from the parser tables; the hand-written EBNF blocks are gone

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `crates/grimble-check/**`, `crates/grimble/**`, `crates/gob-lock/**`, `crates/frob-docgen/**`, `design/**`, `docs/design/grimble/**`, `docs/reference/**`

**N06 - A list may stand wherever one name can stand**<br>
3 points - [D23](01-decisions.md#d23), [D31](01-decisions.md#d31) - needs N05 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

One rule to teach: a list reads as if the line were written once for each name. `A only after B.o, C.o` needs both. Only a list of what is allowed is different (`only support, admin`, `calls only "f", "g"`, `via a, b`): there the list is the whole set. Places in this ticket, all of them forms that exist today: satisfies, labels and contracts of a flow, verified_by, outcomes in an arm, boundary flows and via. Order claims, `only`, moves and `never` bring their own lists with their own tickets.

- [ ] Each place above accepts a list; one fixture per place
- [ ] A name twice in one list is an error
- [ ] `fmt` keeps the order of a list
- [ ] `sends Pii, Secret contract c` needs clearance for the higher label and counts as `Pii` for erasure (FLOW013)

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `docs/design/grimble/**`

**N07 - Remove the forms nobody uses**<br>
5 points - [D10](01-decisions.md#d10), [D11](01-decisions.md#d11), [D18](01-decisions.md#d18), [D24](01-decisions.md#d24) - needs N05 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

Out: `namespace`, `dimension` (its rows become pack data), the five test-side V-model levels, `boundary ... when "text"`, `verified_by X for PART` and its braces (`for outage` on a double stays), `template` (write `exempt ATOM at SEL because=`), `decision`, `decides`, `supersedes` (write a `system_design` row and a claim). None has a use under design/. `ceiling` and the bare `never` go with N08.

- [ ] Each removed word is MDL000 with the form to write instead
- [ ] The removed keywords are free as names
- [ ] The page examples that used them (table in D24) are rewritten

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `crates/grimble-check/**`, `docs/design/grimble/**`

**N08 - One sentence for prohibitions: `never SUBJECT uses ATOM`**<br>
3 points - [D05](01-decisions.md#d05), [D18](01-decisions.md#d18) - needs N07 - rules CLAIM007 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

In a claim the subject is written: a node, or trust levels followed by `node`. In the body of a node, an actor or a policy the item itself is the subject. `ceiling` and a top-level `never` become MDL000.

- [ ] `never foreign, authenticated node uses process.spawn, code.eval;` parses, and every level counts only if it is named
- [ ] A grant that contradicts a `never` does not load; one message shows the grant, the sentence and the use in the code
- [ ] Policy bodies accept `may`, `never uses`, `offers`, `use` and nothing else; an approval of a policy edit lists every node it widens

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `crates/grimble-capabilities/**`, `crates/grimble/**`, `docs/design/grimble/**`

### Wave 2. Stored things

**N09 - `entity`, stage 1: a stored thing with a key and its writers**<br>
5 points - [D01](01-decisions.md#d01), [D03](01-decisions.md#d03) - needs N04, N06 - rules ENT001, ENT002, ENT009 - parent `01M7ET180AEP11G148VAGD0PHX`

`entity N { in node X; holds contract C; [code_name "table";] key FIELD; only X, Y writes; }`. The node it lives in is not a writer: its own files are the schema and the migrations. `shared` stays for a variable inside one process; the page says which question decides (does it survive a restart?).

- [ ] The item parses, formats and appears in `explain` and in the graph export
- [ ] `key` must be a field of the contract
- [ ] `reads only payout, account;` on a flow resolves each entity to its table
- [ ] `bound writers` is MDL000 and points to `only X writes`

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `crates/grimble-check/**`, `docs/design/grimble/**`

**N10 - Truths about a stored thing: `invariant` inside `entity`**<br>
3 points - [D01](01-decisions.md#d01) - needs N09 - parent `01M7ET180AEP11G148VAGD0PHX`

`invariant N "sentence" [satisfies ...] [enforced_by ...] verified_by ... [monitored_by ...];`. `enforced_by` arrives with R07 and `monitored_by` with N23.

- [ ] Parses, formats, can satisfy a requirement row
- [ ] Without evidence it is the same finding as a claim without evidence
- [ ] Removing one needs an approval of the class `flow`, like a deleted `survives` claim today (l9-l12.md:26)

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `docs/design/grimble/**`

**N11 - Walk every scenario against the states of the things it touches**<br>
8 points - [D01](01-decisions.md#d01), [D04](01-decisions.md#d04) - needs R01, R04 - rules ENT006, ENT007 - parent `01M7ET180AEP11G148VAGD0PHX`

Along each path keep the set of states a thing can be in. It starts as any; `initial` and every matching line narrow it. The exact rules (what `retry`, `repeat`, inserted steps and harms do) stand in D01. ENT006: no possible state has a line for the step. ENT007: the thing may be in a state for which the step has no answer (a step with an outcome outside the table, such as wrong_state, has one).

- [ ] A fixture holds the states of `payout` and the scenarios `pay`, `settle` and `refund_by_hand` of 04-worked-example.grmb, without the clauses that other tickets bring (`invariant`, `only`), and the walk is clean on it
- [ ] With `timeout => system.refunds` in scenario `pay` it reports ENT006 and names the state `in_doubt`; sending again after `already` reports ENT007
- [ ] The message shows the path, the states and the lines that led there
- [ ] The rule page says what the walk cannot see: another run in between, and two things of one kind on one path
- [ ] The scenario `grimble check` in crates/gob-dev/profile.toml (line 471) stays inside its `budget_ms`

Scope: `crates/grimble-bind/**`, `crates/grimble-model/**`

**N12 - Old rows: a move may be made by a migration file**<br>
5 points - [D26](01-decisions.md#d26) - needs N11 - rules ENT008 - parent `01M7ET180AEP11G148VAGD0PHX`

`queued -> requested by "migrations/0043.sql";` may name a state that only the last release had. Such a past state is left out of ENT003 to ENT007. The file must be seen to write the table of the entity, otherwise Unresolved. After the next release the line is reported as left over.

- [ ] A released state that left the enum without a line is ENT008; the last released states come from the release lock
- [ ] A file that does not write the table is Unresolved, not a pass
- [ ] The leftover line is ENT009

Scope: `crates/grimble-bind/**`, `crates/grimble-model/**`, `crates/frob-release/**`

**N13 - Two steps that move the same thing out of the same state need the same lock**<br>
3 points - [D02](01-decisions.md#d02) - needs R01, R02 - rules RACE009 - parent `01M7ET180AEP11G148VAGD0PHX`

`idempotent` protects a step from itself, not from another step. Two different steps that leave the same state in two scenarios need one lock between them: both `serialized per` the thing, or both per one entity whose key stands in the thing's contract (a payout row names its account).

- [ ] Fires for two steps without a lock and for two steps with different ones; is silent when both are serialized per the thing, or both per one entity whose key the thing's contract carries
- [ ] A line that moves nothing does not count

Scope: `crates/grimble-bind/**`, `crates/grimble-check/**`

**N14 - Use it on ourselves: the life of a frob ticket as an `entity`**<br>
3 points - [D01](01-decisions.md#d01) - needs N11 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

Four steps in design/usecases/frob.grmb:307-337 move a ticket, bound to `State` in crates/frob-pm/src/model.rs:97 (that enum holds two life cycles, so two entities cover it).

- [ ] ENT003 to ENT007 are clean without an accept
- [ ] `moves_proposal` has one outcome for accepted and one for declined (today one `ok`)
- [ ] Closing a ticket twice has an outcome (the code has it: crates/frob/src/ticket/write.rs:1219)

Scope: `design/**`, `crates/frob/**`

### Wave 3. Order, hostile use, and who may

**N15 - Whose thing is it: `owner ACTOR key FIELD` and `only ENTITY.owner`**<br>
5 points - [D08](01-decisions.md#d08) - needs N11, R05 - rules WHO004 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

An entity says who owns one and which field says so. A step says `only account.owner, support else forbidden enforced_by "...";`. WHO004: an actor who can be the owner sends a request that carries the key of the thing, and the step does not say `ENTITY.owner`. Broken access control is number one on the OWASP list.

- [ ] `GET /balance?account_id=...` without `only account.owner` is WHO004
- [ ] `exempt WHO004 on STEP owner= because=` is the way out for public things
- [ ] The named guard must be called with the thing or its key; if the tool cannot see that, Unresolved
- [ ] The walk (N11) never takes the outcome after `else` for an answer about the state of the thing (D01)

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `docs/design/grimble/**`

**N16 - Order claims: `A only after B.o` and `A.x leads to B.o`**<br>
5 points - [D06](01-decisions.md#d06) - needs N06, R04 - rules ORD001, ORD002 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

Judged on every path of every scenario; the exact rules (loops, inserted steps, left-out outcomes) stand in D06. An outcome may be left out only when the step has a single one. Replaces the open request for `under outage B: never uses STEP`.

- [ ] A fallback arm `timeout => guest_code.runs_exercise` breaks `runs_exercise only after scanner.scans.allowed` and is ORD001
- [ ] A claim whose first step stands on no path is ORD002
- [ ] In a `repeat`, a check made in one round does not count for the next
- [ ] Removing or loosening such a claim needs an approval of the class `flow` (l9-l12.md:26)
- [ ] `never A without B` is refused and the message offers both sentences

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `docs/design/grimble/**`

**N17 - Hostile use: `adversary;` on an actor and `scenario S blocks HARM`**<br>
5 points - [D07](01-decisions.md#d07) - needs N11, N16, R05 - rules THR001, THR002 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

The goals of an adversary are harms. In a `blocks` scenario the adversary performs the actor steps, whoever owns them. `end ok` means the defence held and owes a test; `end err(x)` names the harm and owes none.

- [ ] A harm without a `blocks` scenario is THR001
- [ ] A path to `end err` on which no step had another outcome is THR002
- [ ] The walk (N11) and order claims (N16) do not judge a path that ends in `end err` of a `blocks` scenario, and WHO001 (R05) does not ask there who performs a step
- [ ] `satisfies` on a harm and `blocks` on a normal goal are refused
- [ ] `grimble explain plan` prints `3 harms listed, all blocked`, and no message says `safe`
- [ ] design/usecases/frob.grmb models the agent that wants a green tick; `agent_attests` uses the two existing tests

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `design/**`, `docs/design/grimble/**`

### Wave 4. Requirements and users

**N18 - Join requirement rows to the goals of users**<br>
5 points - [D10](01-decisions.md#d10) - needs N06, N10 - parent `01MA2PT6WWD7NS2KGW2ARP70E1`

`artifact ... satisfies GOAL` is designed (vmodel-v2.md:47) and unused. A row may point to the level above or to a goal. For what counts as a test of a row, evidence-strength.md:45 holds; delete the second definition at reach-rules.md:33.

- [ ] `satisfies need_trust, developer.format_model;` parses, and `explain developer.format_model` lists the row with its evidence
- [ ] A unit test counts for the row and does not count for the goal
- [ ] Each of the 15 requirement rows either names a goal or a need; r_det_1 names both
- [ ] VMOD001 and VMOD002 know the new edges: a requirement is also met by a claim, an invariant or evidence of its own, and a design row that serves a goal is justified
- [ ] A design row that points straight at a need is VMOD008; the 28 rows that point at a requirement stay clean

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `design/**`, `docs/design/grimble/**`

### Wave 5. The rule language

**N19 - GRL: shared definitions with `use "lib.grl"`**<br>
5 points - [D15](01-decisions.md#d15) - needs N20 - parent `01MAFWTG0Z0TQGK3SN8VW9HXGT`

Rules repeat their helpers. A library holds `let` definitions. A `let` may not call itself. One way to write a code pattern: ``matches rust`...` ``; `is SNIPPET` and `matches "..."` go.

- [ ] `frob explain RULE` prints the rule with every library definition filled in
- [ ] A cycle of files or definitions is a compile error
- [ ] Editing a library counts as editing every rule that uses it (N20): the approval names them all
- [ ] A rule with a snippet needs one example in which every `$hole` is filled

Scope: `crates/gob-plan/**`, `crates/gob-pattern/**`, `crates/gob-product/**`, `packs/**`, `docs/design/shared/**`

**N20 - Editing a rule needs a review when findings would stop**<br>
3 points - [D15](01-decisions.md#d15), [D17](01-decisions.md#d17) - parent `01MAFWTG0Z0TQGK3SN8VW9HXGT`

The approval table (independent-approval.md:93-105) has no class for rule text. One changed line can silence a rule. New class `rule`, tier `review`: the text of a rule, a knob or a table. Libraries come with N19.

- [ ] The approval shows the rule before and after the edit, and each finding that would stop
- [ ] An edit that only adds findings needs no approval

Scope: `crates/frob-check/**`, `crates/gob-plan/**`, `crates/gob-review/**`, `crates/gob-lock/**`, `docs/design/grimble/**`

**N21 - GRL: the right side of `~` says what kind of pattern it is**<br>
3 points - [D14](01-decisions.md#d14) - needs R14 - rules GRL106, GRL107 - parent `01MAFWTG0Z0TQGK3SN8VW9HXGT`

`"quoted"` is a glob as in a model, `/slashed/` a regular expression. GRL107: a quoted text without wildcard, or one that looks like a regular expression. GRL106: a project rule compares `.name`, or another field that holds the name of an item (`serialized_per`), with a name no item has. Knobs and table columns carry a type (`glob`, `regex`, `text`).

- [ ] `c.text ~ "TODO"` does not load and offers `= "TODO"` and `/TODO/`
- [ ] Every shipped rule is migrated without a change in findings
- [ ] GRL106 runs for project rules only

Scope: `crates/gob-plan/**`, `packs/**`, `docs/design/shared/**`

### Wave 6. Time and failure

**N22 - After silence, ask before you undo: exact rules for PLAN060, PLAN061, PLAN062**<br>
5 points - [D21](01-decisions.md#d21) - needs N11 - rules PLAN060, PLAN061, PLAN062 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

Answers open decisions 1 to 3 of code-proofs.md section 13. PLAN062: a step that calls a `foreign` node needs a `timeout` outcome; for every other step with `within` a covering `on_fault` is enough. PLAN061: an undo, written or inserted by the tool, may follow a `timeout` only after a later call to the same node has given an answer. A retry can give it; another `timeout` is none. Where the thing has a state table, the table decides: ENT006 reports the mistake, and PLAN060 and PLAN061 stay silent.

- [ ] The refund after a timeout in step-properties.md:245 is one finding, not two, and the page's example asks first
- [ ] The tool inserts `compensate S` on failing paths, but never while the last word from that node is a `timeout`, also when all retries are used up; `explain plan` says why it did not
- [ ] Every `timeout` arm in the scenarios `pay` and `settle` of the worked example is clean

Scope: `crates/grimble-bind/**`, `crates/grimble-model/**`, `docs/design/grimble/**`

### Wave 7. Shipping and running

**N23 - What tells us in production: `monitored_by` on limits and invariants**<br>
3 points - [D25](01-decisions.md#d25) - needs N10 - rules MON001, MON002 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

`bound latency <= 1 s monitored_by "ops/alerts.yml::asking_is_slow";`. Never demanded, never evidence. MON001: the alert is not in the file. MON002: it fires later than the limit allows; Unresolved while no pack can read that file.

- [ ] Stands on `bound` and `invariant` and nowhere else
- [ ] A row with only `monitored_by` still owes its evidence
- [ ] A Prometheus rule file that alerts at `> 3` seconds, against a limit of `<= 1 s`, is MON002

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `packs/grimble-sysdesign/**`, `docs/design/grimble/**`

**N24 - The jobs of the release pipeline as steps: step kind `job`**<br>
5 points - [D27](01-decisions.md#d27) - needs N16 - rules JOB001 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

One row in crates/grimble-model/data/channels.toml. The workflow file is the scenario; nobody writes the pipeline down a second time. Order claims on `job` steps are read from the workflow file: `needs:` together with `if:`, through other jobs and called workflows. An `if:` it cannot read is Unresolved. JOB001: a job that can publish (write or id-token permission, or a protected environment) is no step.

- [ ] Fixture: a copy of release.yml, with the steps and the claim of D27. Dropping `needs: crates-verify` from the job `crates` is ORD001
- [ ] There `release-macos` (needs the check, but runs `always()`) passes because it demands that `release` succeeded; without that condition it is ORD001
- [ ] There `pypi-macos`, missing from the model, is JOB001
- [ ] A `job` step in no scenario gives no finding as long as a claim names it or JOB001 asks for it

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `crates/grimble-ci/**`, `docs/design/grimble/**`

**N25 - `frob release status` says what blocks a rollback**<br>
3 points - [D26](01-decisions.md#d26) - needs N12 - parent `01M4065Y4N6DQG30TRSP2QNP8T`

One more part of the readiness report (crates/frob/src/release_cmd.rs:275), which never fails. Derived from the model: moves made by migration files since the last release, contracts whose `compat` does not let old code read new rows, and steps that reached a `foreign` node.

- [ ] Prints everything that blocks going back, each with its file, or `nothing found`; and in both cases the migrations that no model item describes
- [ ] Never prints `safe`
- [ ] Messages about `compat` say it in words: old code must be able to read new rows

Scope: `crates/frob-release/**`, `crates/frob/**`, `crates/grimble-bind/**`

**N26 - An incident's regression test shows which model statement it proves**<br>
2 points - [D29](01-decisions.md#d29) - parent `01MA2YSA6PYY0V0R1XPFAEP0MK`

An incident ticket already names one regression test (docs/design/frob/evidence-classes.md:198-203). If that test stands behind a `verified_by`, print the statement. If not, print one hint. Ask for nothing.

- [ ] `frob ticket show` prints `proves NAME (from the model)` or the hint
- [ ] Closing an incident gets no new required field

Scope: `crates/frob/**`, `crates/frob-evidence/**`

**N27 - Use it on ourselves: release.yml as steps, and exact hosts for the workflow grants**<br>
3 points - [D19](01-decisions.md#d19), [D27](01-decisions.md#d27) - needs N24 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

Model the jobs of .github/workflows/release.yml that check or publish, and the claim its comment makes (`:19-20`). Replace the 88 rows of design/model.grmb that say `net.connect("*")` for workflow files with the hosts they use.

- [ ] `nothing_unchecked_is_published` covers every publishing job
- [ ] No workflow row in design/model.grmb says `net.connect("*")`, except where the step reads the host at run time, and then the reason says from where

Scope: `design/**`, `.github/workflows/**`

**N28 - Pack rows for operations files: runbook link, signature on what is published**<br>
3 points - [D25](01-decisions.md#d25), [D27](01-decisions.md#d27) - needs N23, N24 - rules MON003, JOB002 - parent `01MA2PTCHWCT8EHXTRFS62YRSH`

MON003: an alert named in the model has no runbook link, or the link is dead. JOB002: a publishing job makes no signature or build record (SBOM, attestation) a user could check. Rows in a pack, not words of the language.

- [ ] Both rows fire on a fixture and are silent on a good file
- [ ] release.yml passes JOB002 or has an accept with a date

Scope: `packs/grimble-sysdesign/**`, `crates/grimble-ci/**`, `design/**`

**N29 - The bank example as a fixture: the whole plan checked end to end**<br>
5 points - [D01](01-decisions.md#d01), [D06](01-decisions.md#d06), [D07](01-decisions.md#d07), [D08](01-decisions.md#d08), [D21](01-decisions.md#d21), [D25](01-decisions.md#d25), [D26](01-decisions.md#d26), [D27](01-decisions.md#d27) - needs N08, N12, N13, N15, N16, N17, N18, N19, N21, N22, N23, N24, R02, R05, R07, R10, R12, R17, R18, R20, R21, R23, R29 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

04-worked-example.grmb uses almost every decision at once. Put it into the repository with the small project it talks about: a few stub files, and `lib/money.grl`, whose two lines stand as a comment in the .grl file. The grants and versions that its header says it leaves out have to be added. It is the acceptance test of this plan: the example is clean, and each way of breaking it that 05-cohesion.md section 2 lists gives the finding named there. Start it early and let it grow with each wave.

- [ ] The example and its .grl file parse and give no finding except the owed test that stands in it
- [ ] For each row of the table in 05-cohesion.md section 2 that names a rule, a test makes that one change and gets that rule. If the change rightly breaks something else as well, the test names the second finding too
- [ ] The example on the generated one-page sheet (R13) is by now the one in 06-cheat-sheet.md, and it parses too
- [ ] `fmt` leaves both files as they are

Scope: `crates/grimble-check/**`, `crates/grimble-model/**`

## 3. Change

A title in quotes is the new one; without one the title stays. The text is the decision comment to post.

**R01 - `01M7EXWG7K34V5QK0JCWWEHDM8`** grimble-model: state sets on contract/entity with step-referenced transitions (SPEC 19 item 15)<br>
New title: "`entity`, stage 2: the legal states, tied to the enum in the code"<br>
5 points - [D01](01-decisions.md#d01) - needs N09 - rules ENT003, ENT004, ENT005

States stand on `entity`, not on `contract` (a contract also travels in requests). Lines: `initial S by STEP.OUTCOME;`, `A -> B by STEP.OUTCOME;`, `final S, T;`. The walk along the paths is N11.

- [ ] `states "file::Enum" { }` parses and formats
- [ ] The enum and the table differ: ENT003; two entities may share one enum and must cover it together
- [ ] A state nobody reaches, a state with no way to a final one, a final state with a way out: ENT004
- [ ] A step that moves the thing with one outcome and leaves another of its outcomes out: ENT005 (not asked of the step that creates it)

**R02 - `01MA2YT3JP777WNZQ9W1ACG99Y`** platform stress addition keyed instances: keyed by / per for room and match style templates, F-03<br>
New title: "`per KEY` on idempotent, serialized, rate and ordering"<br>
5 points (was 3) - [D02](01-decisions.md#d02) - needs N09 - rules ENT010

Adopted, without `keyed by`: an entity has its `key`. KEY is an entity, an actor (each person), a `contract.field`, or a pair of these. `exclusive` becomes `serialized per KEY`. Without `per`: the whole request is the key, one at a time for everybody, the total rate.

- [ ] `idempotent per (booking.patient_id, slot)` parses; an unknown KEY is MDL006
- [ ] `exclusive` is MDL000 and points to `serialized per`
- [ ] The request does not carry the key field: ENT010

**R03 - `01M7ET180AEP11G148VAGD0PHX`** grimble: checked constructs for data model, state machine, deployment, risk, glossary; resolve bound NFR claims<br>
New title: "grimble: stored data and life cycles (`entity`), measured limits"<br>
[D01](01-decisions.md#d01)

This review is the decomposition the ticket asks for. Data model and state machine: N09 to N15, R01, R02. Deployment: R21, as a pack. Measured limits: R11. Risk and glossary were refused earlier (language-v3-exploration.md:243). Close it when those are closed.

**R04 - `01MA2YT8G8MKXAAYQCQ7T0248H`** platform stress addition repeat until: loop and lifecycle construct, F-07 and F-14<br>
New title: "`repeat`: more of the same, beside `retry`"<br>
3 points - [D04](01-decisions.md#d04) - needs N05

Adopted as one word, no life-cycle construct (that is `entity`). `repeat [STEP] max N [within Q] else ...`: go on with the next one. `retry` means it failed, the same one again. The two sites in the stress model that abuse `retry` change when its branch is pushed.

- [ ] Both need `max`, `else` and an arm that leaves the loop (MDL027)
- [ ] `repeat` does not demand an idempotent step
- [ ] A fixture goes through several things of one kind with `repeat`, and `explain plan` prints it as a loop, not as a failure

**R05 - `01MA2YT4F28SV3BR6Z3224BNT8`** platform stress addition page permission: page only ACTOR so route and page access is visible to the model, F-04<br>
New title: "Who may: `only ACTOR` on steps and pages"<br>
5 points (was 3) - [D08](01-decisions.md#d08) - needs N06 - rules WHO001, WHO002, WHO003

Adopted, and never alone. On a step: `only support else forbidden enforced_by "guard";`, the outcome owes a test. On a page: `only support enforced_by "guard" verified_by "a refusal test";`. Whose thing it is comes with N15. This ticket brings `enforced_by "place"` for `only`; R07 brings it for rows and invariants, and lets it name a rule.

- [ ] On some path the last actor before it is somebody else: WHO001
- [ ] No guard named, or the step's code never calls it: WHO002
- [ ] A listed actor never gets there: WHO003

**R06 - `01M2Y1SS0R72ZC7F5PSP0BC04T`** WEBSEC authorization, business logic and LLM surface: admin routes without auth, front-end-only guards, IDOR/BOLA, mass assignment, RLS off, webhook signature and replay, payment idempotency, TOCTOU, resource limits, OWASP LLM Top 10 2025 (ASVS V4 V8, API Top 10, LLM Top 10)<br>
[D08](01-decisions.md#d08)

Once R05 and N15 are in, read `only` and `owner` where a model has them: the guard named there is the one to look for in the handler, and `owner ... key FIELD` is the comparison to look for. The old WEBSEC401 to 407 ticket was closed with version 1; no rule with those ids exists on dev-next.

**R07 - `01MA2YT6CJ2CZZBMR5PS33HS5R`** platform stress addition policy enforced_by: tie a data-duty policy to the code that enforces it, F-15<br>
New title: "`enforced_by`: what stops the mistake"<br>
5 points (was 3) - [D09](01-decisions.md#d09) - needs N10, R05 - rules VMOD024

Adopted on requirement rows and invariants (on `only` it exists since R05), not on `policy`; a boundary keeps `via`. The object is a rule id or a place in code or a file. A rule counts as one piece of evidence of the kind `static`, a place never counts.

- [ ] The rule is off, has no examples, reads an empty table, reports Unresolved, or a live accept hides one of its findings: VMOD024
- [ ] Where the place is a guard, the step's code must go through it
- [ ] A row with only a place reads `enforced, not proved`

**R08 - `01M96BGW2BG0YA7XXF26YW8PKD`** Express grimble system requirements and the V-model in design/requirements.grmb<br>
3 points - [D09](01-decisions.md#d09), [D10](01-decisions.md#d10) - needs R07, N18, R11

Use the new clauses on the eight rows without evidence in design/requirements.grmb: r_compat_1, r_herm_1, r_perf_1, r_plat_1, r_res_1, r_res_2, r_tool_1, r_tool_2. Six of them name their mechanism in a comment today.

- [ ] r_herm_1 is met by `claim grimble_has_no_network { ... satisfies r_herm_1; }`
- [ ] r_perf_1 is met by a measured bound
- [ ] r_res_1 and r_res_2 carry a dated `sorry` with a ticket
- [ ] No `///` line in the file says enforced by

**R09 - `01M968MR6X9AA18595CGM92SVF`** Decide: should grimble check evaluate project .grl rules and packs/ rules<br>
New title: "A project rule that does not compile is Unresolved, not a warning"<br>
2 points - [D09](01-decisions.md#d09)

Decided: yes, `grimble check` runs a project's own rules, and it already does (crates/grimble-check/src/project_rules.rs). What is left: a file that does not compile is only a warning and its rules silently stop, which `enforced_by RULE` cannot allow.

- [ ] A rule file with an error gives one Unresolved finding that names the file and the line

**R10 - `01M9X0DP5W0RCTVJ91YFV38CSJ`** vmodel v2 slice 4: critical; derived and written, needs two kinds<br>
New title: "`evidence 2 kinds`, derived and written"<br>
5 points (was 3) - [D12](01-decisions.md#d12) - needs N05

The word comes with N05. Kinds: example, property, fault, static, measured (only for `bound`). On a goal or a scenario it also keeps today's second meaning of `critical`: every ending owes its own test. On a requirement row the demand goes to what satisfies it directly (evidence-strength.md:157).

- [ ] Two example tests do not satisfy it
- [ ] A surviving mutant in the step's code cancels its example test; a missing or empty mutation report is Unresolved
- [ ] A benchmark on anything but a `bound` is refused

**R11 - `01M7EXXQ9DWCBRRZJBEBFYVT02`** grimble: decide bound claims with recorded measurements (G13,G14)<br>
[D12](01-decisions.md#d12), [D20](01-decisions.md#d20)

This is the evidence kind `measured`. A load test against a stated limit counts here too; that answers the stress finding F-10, so its pack ticket folds in.

**R12 - `01MADZGZ7EYNRTHZTZS53R1R5B`** GRL v2 S3: model catalog relations (node, unit, artifact, flow, requirement, trace, evidence)<br>
New title: "GRL v2 S3: the model catalog, generated from the word list"<br>
8 points (was 5) - [D13](01-decisions.md#d13) - needs R13, R01

Generated, curated and versioned. Add claims, boundaries, actors, steps, pages, entities with their states and moves, and trust levels. One order for labels and one for trust, the model's.

- [ ] A rule file states `catalog N`; a removed word names its replacement
- [ ] A test fails when a model word is neither mapped nor listed as `not for rules, because ...`
- [ ] `Confidential` is gone from the rule language

**R13 - `01MAEZ68SR66R01EFW0MKPGQP2`** Vocabulary registry and generated cheat sheet for grmb and GRL words<br>
5 points - [D13](01-decisions.md#d13) - needs N05

The generated page exists (docs/reference/vocabulary.md) but lists only names. Each row also needs: its form, one line of meaning, the words it replaces, the rule field, the finding when it is broken and the one when it is not needed. Whether the rows stay in Rust tables or move to a data file is the implementer's choice.

- [ ] LANGUAGE.md, the MDL000 hints, `explain` and the one-page sheet are generated from the same rows
- [ ] One page with every word that exists is generated from them. 06-cheat-sheet.md is what it grows into: each later ticket adds its lines
- [ ] A test parses the example on that page, whatever stands in it by then
- [ ] The words of 01MAEZ6C0E0PH6FXSTVSG27CJX that still exist have rows
- [ ] A column `guesses` holds what people type first (03-evidence.md, section 3). Such a word is never accepted; the message for it names the right one (`renamed_word`, crates/grimble-model/src/keywords.rs:138, does this for old words)

**R14 - `01MADZGF0R19HXK50TC30DCPAM`** GRL v2 S1: forbid/require surface syntax with find/where sugar and pack migration<br>
[D17](01-decisions.md#d17)

Decided: switch to the new surface in one step, without aliases. `unresolved when` joins the reserved words. `severity error` lines go.

- [ ] No shipped rule and no example uses the first surface
- [ ] The old forms are errors that print the new form

**R15 - `01MADZH1J3NCN4NEJT4YQPMRNQ`** GRL v2 S7: parity harness core and frob rules parity command<br>
[D17](01-decisions.md#d17)

Decided: a new or changed native rule without a GRL form is an error (PARITY001). Old gaps stand in one list that may only get shorter, without dates: hundreds of dates expire together and get renewed in bulk. The 62 procedural rules say `none because=...` for good. The id PARITY001 is not in the code at d115f8a6a39 although S8 is closed.

- [ ] A new name in the list of old gaps is refused
- [ ] A rule taken off the list cannot come back

**R16 - `01MADYTMJ7RNB3BWW7R6XC3ENS`** Honor or remove GRL severity, must_measure and rollup headers<br>
New title: "Remove the GRL headers severity, must_measure and rollup"<br>
3 points - [D17](01-decisions.md#d17)

Decided: remove. There are only two results, Error and Unresolved. The sentence `capped at Advisory` (grl-spec.md:578) goes too.

- [ ] `accept ... reason=budget` parks a rule that ran out of time, with `at=` and a date

**R17 - `01M9NNE5SKG5C7FYQZKXQQ2X31`** grimble: nodes cannot nest or inherit grants, so per-crate code-model nodes need duplicated cap grants<br>
New title: "Doors: `offers ATOM via U` once, `may ATOM via U` at each caller"<br>
5 points (was 3) - [D19](01-decisions.md#d19) - needs N08

Decided: no nesting and no grouping block. The owner of the code says once what a function does; callers opt in by naming the function.

- [ ] A door declares every permission used behind it; a missing one is a finding
- [ ] A door names functions, never `**`, and adds to a declared `surface`
- [ ] `explain` and approvals show the door's effects at every caller
- [ ] The 34 rows under design/caps/ that say `reached through` are doors

**R18 - `01M9X0DV6F571SXG81GNY6546T`** grimble: step-level within DURATION with timeout outcome and retry arithmetic<br>
New title: "One sum for time: every `within` the user waits for"<br>
5 points - [D20](01-decisions.md#d20), [D30](01-decisions.md#d30) - needs N05

Longest path of the goal's scenario: `within` of each of our steps, plus `taken within` of a queue flow on the path, once more for every allowed retry and restart. An actor's own step counts nothing. The `within` of a restart is the counting window, not time spent. The limit stands on the goal, so `bound ... from X to Y` is not needed.

- [ ] The example of distributed-stacks.md:162-175 fails its 2 s limit with 2.1 s
- [ ] A step without a number is Unresolved and named
- [ ] The message prints the sum line by line

**R19 - `01MA2YTM5609M43WDFHRBFF5XT`** best-practices gap: timeouts and deadlines: require a timeout/deadline on every outbound call and propagate the inbound deadline<br>
[D21](01-decisions.md#d21)

The model half is N22 (a step that calls a `foreign` node needs a `timeout` outcome). What stays here is the code half: an outbound call without a timeout, and passing the deadline on.

**R20 - `01M7EXXPCQKCQ0Q0AYNKVQG4S8`** grimble-model: deprecated until= because= replaced_by on contract members/routes/variants, with removal rules<br>
New title: "`deprecated until=DATE [replaced_by=REF] because=`"<br>
5 points - [D22](01-decisions.md#d22) - rules DEPR002, DEPR003, DEPR004

On contracts, steps, pages and nodes; members of a contract come later with the member diff. The users of today are pinned in the lock file.

- [ ] A new user: DEPR002
- [ ] The date has passed and somebody still uses it: DEPR003
- [ ] Nobody uses it: DEPR004, never said of a public `surface`

**R21 - `01M7EXWGM03FKWDJ0C297XDMHW`** grimble packs: deployment node kinds and attrs as a pack<br>
New title: "Pack: compare deployment files with the model"<br>
5 points (was 3) - [D28](01-decisions.md#d28) - needs R18 - rules GUAR006, GUAR007, GUAR008, GUAR009

No node kinds and no words for deployment. The files named by `config` are read and compared. Percentages, replica counts, probes and regions stay in those files.

- [ ] GUAR006: the stop time is shorter than the longest `within`, retries included
- [ ] GUAR007: more than one copy, but a `shared` lock inside one process
- [ ] GUAR008: a deployment file no node names
- [ ] GUAR009: a setting the code reads and no deployment file sets

**R22 - `01MA2YTVTPRYWJ4VDQFXJF7T20`** best-practices gap: flag and config lifecycle: a flag or config key declares owner, default and expiry<br>
New title: "Feature flags end: print the finished `accept` line"<br>
2 points (was 5) - [D28](01-decisions.md#d28)

No flag item. `accept CAP001 on NODE for flag.read("name") at "..." owner= until= because=` is the flag: at most 90 days, and the third renewal is EXC020. A switch that stays is `may flag.read("name") because=`. A flag whose two sides matter is a step with the outcomes `on` and `off`.

- [ ] The CAP001 message for `flag.read` prints both finished lines
- [ ] A page in the tutorial shows the three cases

**R23 - `01MADZH0DDF0C730P6CCEQCNSF`** GRL v2 S5: regular-path closure atom with within and AVOIDING<br>
[D15](01-decisions.md#d15) - needs R12

Decided: REACHES also walks the edges of the model: `depends`, `flows`, and `move` from one state of a thing to the next. It does not walk a home-made two-place `let` until that is measured.

- [ ] `a REACHES b VIA depends+ AVOIDING q: Node where q.kind = "queue"` works on nodes
- [ ] `d REACHES r VIA move+ AVOIDING f: State where f.name = "failed"` works on the states of an entity (rule BANK002 in 04-worked-example.grl)
- [ ] A two-place `let` after VIA is a compile error that says why

**R24 - `01MADYTK8PXCMRECGB0WGDSH79`** Extend GRL side relations to quantifiers and add model tables<br>
New title: "GRL: side relations inside no, some and count"<br>
3 points (was 5) - [D13](01-decisions.md#d13)

The model tables of this ticket are the same work as S3 (R12). Keep only the first half here.

**R25 - `01MA2YTT0BKRGHGB5TK9CDQE58`** best-practices gap: observability claims: a node can claim logs, metrics or traces and the check verifies the emission exists<br>
New title: "An alert reads a metric that some code really emits"<br>
3 points (was 5) - [D25](01-decisions.md#d25) - needs N23 - rules MON004

Narrowed. No claim about logs, metrics or traces in the language. What helps: the alert named in `monitored_by` reads a metric, and the code emits it.

- [ ] MON004: no code emits the metric the alert reads; Unresolved when the name is built at run time

**R26 - `01MADZH77RHZE02XRVRXHP31H9`** GRL v2 S17: spec rewrite and v1 to v2 migration guide<br>
[D13](01-decisions.md#d13), [D14](01-decisions.md#d14), [D15](01-decisions.md#d15), [D16](01-decisions.md#d16), [D17](01-decisions.md#d17)

Take the rulings of section D into the rewrite; N03 has already repaired the contradictions.

**R27 - `01MAJ03CS6HNK6JBC1NFRGBDSB`** Decide the open rows of LANGUAGE.md and record each ruling (tracking)<br>
[D05](01-decisions.md#d05), [D10](01-decisions.md#d10), [D13](01-decisions.md#d13), [D24](01-decisions.md#d24)

Rulings for the open rows. `dimension`: cut, pack data. taint: stays deferred (~A7GQ86V). `offers`: `offers retention <= Q` only; `config`: adopted; `needs`: out, spell it `expects` if it returns. `always`: deleted. `-!>`: stays, 7 of 8 read it right. Reach levels: five, as in evidence-strength.md:45. `exempt RULE on ITEM`: adopted, and built already (crates/grimble-model/src/check.rs:3203), although LANGUAGE.md:139 and :235 call it open and planned. `assumed RULE reason=`: no, `accept` is the one form. `for atomic`, `for within`, `for compensate`: gone, write the evidence on the clause (`idempotent verified_by ...`). `at`: a bare word everywhere (R29). A sanitizer inside one node: no, a boundary is the one form. A written list after `via`: yes (N06). Approval class `boundary`: yes, tier review. `forbid ... except`: gone. PLAN063 is `plan-keyword-refuted`. CLAIM006 is free again.

- [ ] LANGUAGE.md has no row marked open

**R28 - `01MAJ03DGQKXD7P366HR2B1VQR`** Refresh LANGUAGE.md and language-v2.md section 11 to the code: L9, L10, double, defer, clearance are built<br>

Do it together with N02: both edit the same rows of LANGUAGE.md.

**R29 - `01M9ZY0Y7WWNGPVM6HQFPERYX5`** grimble: `at` is a bare keyword in may/forbid but `at=` in accept/exempt; unify on one spelling (LANGUAGE.md 7.1)<br>
New title: "`at "place"` is a bare word everywhere"<br>
2 points (was 3) - [D31](01-decisions.md#d31) - needs N05

Decided: `at "file::symbol"` without `=`, as in grants. Fields with `=` are plain data (owner, until, because); `at` selects a place, like `via`.

- [ ] `at=` is MDL000 and prints the line without `=`

**R30 - `01M6D2TV9TYGNJD65M0SF024AX`** grimble spec: decide surface syntax for stateful and idempotent (PLAN016 slot); reconcile AMB severity table<br>
2 points (was 3) - [D01](01-decisions.md#d01), [D02](01-decisions.md#d02)

`stateful` is answered by `entity`, `idempotent` by `idempotent per KEY`. Keep only the severity table of the AMB rules.

**R31 - `01MA2YSX9H95CRRS2H5TRB622R`** Owner decision: platform stress test section 9 decisions and which language additions to adopt<br>
[D01](01-decisions.md#d01), [D04](01-decisions.md#d04), [D06](01-decisions.md#d06), [D07](01-decisions.md#d07), [D08](01-decisions.md#d08), [D09](01-decisions.md#d09)

Post the answers of section 5 of 02-tickets.md. They cover every addition ticket. Of the nine questions only D6 is about the language. The other eight are product questions about Codeville that no language ticket waits for: only the owner can answer them.

**R32 - `01M7EXWFYP0KVRKXQSK3FM24H2`** grimble spec: lifecycle coverage section in SPEC 1 (covered | attr-only | out of scope per artifact)<br>

The table of development steps in 05-cohesion.md section 4 is the content: covered, in a pack, or left out on purpose with the reason.

**R33 - `01MA2YT9KFH96PP4YRGRE64WQS`** platform stress addition pack for stream ordering and fan-out, F-02<br>
[D02](01-decisions.md#d02)

Not now. `ordering per KEY` (R02) covers one half. Look again when a real system needs fan-out.

**R34 - `01MA2YTAEVKB7HVCMAZ7BA7S5E`** platform stress addition pack for priority and long-lived queue items with SLAs, F-06<br>
New title: "Pack: `priority` on queues"<br>
2 points (was 3) - [D01](01-decisions.md#d01), [D25](01-decisions.md#d25)

An item that waits for hours is an entity with a state, and `nothing waits longer than 4 h` is an invariant with `monitored_by`. Only the priority is left for a pack.

**R35 - `01MA2YTB9727QRTKK75QR9QEAD`** platform stress addition pack for minor-data label, consent, age gating and retention, F-15<br>
[D23](01-decisions.md#d23)

Not now, and no change to the language: the label chain stays, an age class is an outcome of a step, consent is a state of an entity.

**R36 - `01M8MA31S70J775D55WPA62F5F`** grimble: misspelt ceiling is a warning; why prints only allowed; extend widens a node; spec/binary id collisions<br>
[D05](01-decisions.md#d05)

The parts about `ceiling` go away with N08. The others stay.

**R37 - `01M8MYEDSWEA0MMFZ5TAHSEB1X`** grimble language surface hardening: audit 16 F6-F13 (host patterns, ceiling levels, hidden text, suggested grants)<br>
[D05](01-decisions.md#d05)

The part about ceiling levels goes away with N08. The others stay.

**R38 - `01MAEZ6AQG13BEXVSP0YMH3XW7`** frob explain WORD for language and GRL vocabulary<br>
[D13](01-decisions.md#d13) - needs R13

It reads the rows of R13, so it also prints the form, the one line of meaning and the word it replaced.

- [ ] `frob explain grimble` prints the one-page sheet, `frob explain grl` the same for the rule language

**R39 - `01M8MZAR4WPWDNWAH895T4DJ3Q`** grimble: reconcile spec and binary (colliding rule ids CAP006, MDL020-022; forbid, named slots, grimble 3 do not parse) (audit-16 F12)<br>
[D05](01-decisions.md#d05), [D24](01-decisions.md#d24)

`forbid` in a model is gone for good (07-repairs.md, rows 1 and 2) and CLAIM006 is free again (row 10). The ids this review adds are in section 7 of 02-tickets.md; none of them is used in code, packs or rule pages at d115f8a6a39.

## 4. Close

| Ticket | Now | How | Reason to write |
|---|---|---|---|
| `01MA2YT2N4KRWRN72ZRY0EYEF0` | platform stress addition outage claim: under outage B: never uses (fail closed under ... | drop | Answered by `A only after B.o` (N16): the check has to come first on every path, outage or not. [D06](01-decisions.md#d06) |
| `01MA2YT5D9SMVSWBXP444SZECT` | platform stress addition goal satisfied by: a goal outcome typed so a blocked run can ... | drop | A goal outcome type was refused before. A blocked attack now ends in `end ok` of a `blocks` scenario (N17). [D07](01-decisions.md#d07) |
| `01MA2YT7GP3SX3VMY041VWJPWG` | platform stress addition bound ... from X to Y: a bound that names its endpoints, F-12 and ... | drop | The limit stands on the goal the user waits for, and the sum follows its path (R18). [D20](01-decisions.md#d20) |
| `01MA2YTC3V5AE4CYCWGZWHXP02` | platform stress addition pack for load evidence and scale claims, F-10 | duplicate of `01M7EXXQ9DWCBRRZJBEBFYVT02` | A load test is evidence of the kind `measured` for a limit. [D12](01-decisions.md#d12) |
| `01M7EXXQGDC1S0ZPNS8HG0XNR5` | grimble-model: decision entity with decides, chose over, because, verified_by, supersedes ... | drop | No decision item: a design row, a page with the reasons, and a claim that keeps it true. [D11](01-decisions.md#d11) |
| `01M7ETJP0P5SZZX19WEPW9YAYC` | grimble: decision entity with options, confirmation evidence, staleness | drop | Same decision. [D11](01-decisions.md#d11) |
| `01M7EXXQCYKFDT9N8JZN3VS486` | grimble: gate NAME owner= until= [kill_switch] expiring inventory and readiness pack ... | drop | No gate item: a flag is an `accept` that ends (R22). [D28](01-decisions.md#d28) |
| `01M7ETJNWH7G0FYKXWDB3CCX3H` | grimble: readiness pack and expiring feature gates | drop | Same decision. [D28](01-decisions.md#d28) |
| `01M7EXXPG8CQXC6D8NV8VSNPKZ` | grimble-model: attr deploy = atomic\|independent on a contract (G05) | drop | `ships with` on the node already says what goes out together. [D28](01-decisions.md#d28) |
| `01M7EXXQ63F32CYZQGTFAQA71N` | grimble-model: stage alpha\|beta\|stable\|deprecated and PLAN-STAGE graduation thresholds (G09) | drop | Stages were not asked for by any model. `deprecated` covers the one stage with consequences. Reopen with a real case. [D22](01-decisions.md#d22) |
| `01M1T07NY7WADPN0G6N1M6NZ7K` | state/transition construct: unreachable-exit lifecycle states | duplicate of `01M7EXWG7K34V5QK0JCWWEHDM8` | Written for version 1. [D01](01-decisions.md#d01) |
| `01M7ETJMX9QCJGGE7Z7JNHK669` | grimble: deprecated/until/replaced_by lifecycle on contracts | duplicate of `01M7EXXPCQKCQ0Q0AYNKVQG4S8` | Same work. [D22](01-decisions.md#d22) |
| `01M7ETJMH3MVYPK85M76ZD3259` | grimble: classify contract changes at member level by compat=; schema files as shape units | duplicate of `01M7EXXP1YXB5DY9WKF73E4B3S` | Same work; move its line about schema files as shapes into the original. |
| `01M7ETJNRDT9QGSMDDFJMWJ651` | grimble: decide bound claims from frob measurers | duplicate of `01M7EXXQ9DWCBRRZJBEBFYVT02` | Same work. [D12](01-decisions.md#d12) |
| `01MAEZ6CZXD7C1PCA4NSCP92X8` | Build the grmb link item | duplicate of `01MAJ03C38V4WJJQPXNN8GG3Y7` | Both build the link item. |
| `01MAEZ6C0E0PH6FXSTVSG27CJX` | Document the contextual grammar words and unrowed rules | duplicate of `01MAEZ68SR66R01EFW0MKPGQP2` | The rows are generated (R13); half of its words are gone. [D13](01-decisions.md#d13) |
| `01M7ETJN5NJV2TNRNZP3EFQH87` | grimble: page outcome rule, every non-ok step variant rendered by a ui waypoint | duplicate of `01M7EXXPQ3W64WFA1GGK3DCHRZ` | Same page outcome rule. |
| `01M7ETJN1DD3A4KTEYXAZN18GK` | grimble: contract impact NAME consumer usage map | duplicate of `01M7EXXPKR06QYTD7NJ5SDC9K4` | Same impact report. |
| `01M7ETJNFPNSE3GJ2V5QM53HZE` | grimble: scenario evidence must reach the entry waypoint | duplicate of `01M7EXXQ2KYZQS8WA1EKW1JD5F` | Same reach rule. |
| `01MA2Z0YTG7V531H6Q2FAG3PAR` | grimble-model fmt test fixture uses the retired 'ceiling LEVEL forbids' spelling | drop | Moot once N08 lands: `ceiling` is gone. [D05](01-decisions.md#d05) |
| `01MADZH6318A3GJQQ393GVDBC9` | GRL v2 S15: plan codegen for C0-C2 and compile-to-replace benchmark | close out, the work is done | The measurement it asks for exists (06-parity.md:138): 0.03x for the plan, 3.58x with building the model. No native rule is replaced. Look again if a shared model build changes the number. [D17](01-decisions.md#d17) |
| `01M3AXSD9CVW9D2MD43BSEV8PW` | GRAMMAR: node compute-shape axis (`lifecycle`, `schedule`, `image`, `sidecar_of`) | drop | Marked OWNER-OWNED; the owner gave this review the decision. No grammar for compute shape: the deployment files say it, R21 compares them. [D28](01-decisions.md#d28) |
| `01M3AXSDAQKCZWGY6XWJFZHKS8` | GRAMMAR: node operational axis (`drain`, `cert_expiry`, `health` closed vocabulary, ... | drop | Marked OWNER-OWNED, as above. Drain, health and scale live in deployment files (R21); limits get `monitored_by` (N23). [D25](01-decisions.md#d25), [D28](01-decisions.md#d28) |

**Slices ticketed twice.** The first id carries the code (files under `crates/` name it), the second is the older slice ticket. Check the acceptance
criteria, close out the first, link the second as its duplicate. The older ones block each other, so look at those links first.
Two more are open although code carries their id: L5 `01MA2PV2Y2V9H62AHATBXQZN6Z` (9 files) and the rule language's S2 `01MADZGYMN8ZWVKEMBYS4K8FAA` (10 files).

| Slice | Has the code | Duplicate |
|---|---|---|
| L9 | `01MA5VEXCR9BQPCNGZMXKKZE1B` | `01MA2PV6R9PV9M98M2T090RBRY` |
| L10 | `01MA7668AFTXSQX5JPG4QAHTQG` | `01MA2PV7HWX4G684M83DCYPHRS` |
| L12 | `01MA5Q7EBJYZKEX23T5HQDM8HT` | `01MA2PV9ARXV9V2ETDZVE9XNWA` |
| L13 | `01MA781YQY7G2FHJ3T72VK0NDP` | `01MA2PVA8ZBPEC408WAPH3ZXZ9` |
| L14 | `01MA7BBWXF7HVW4TFX2KZ92V9R` | `01MA2PVB77TS3D33QM2ZMPE4C4` |
| L15 | `01MA7EE2T7SXFP40FYB4CKTWQG` | `01MA2PVC2B4RC2CTT33347FDQ4` |
| L16 | `01MACRJ7C10GMSW16V2DVHQGQF` | `01MA2PVD4E45VKTQEFBEP1XWHZ` |
| L17 | `01MACSR191X642EF234Y9MBBMW` | `01MA2PVE3PG10GEQT5VN2WN44E` |
| L18 | `01MACVB571YM1F9SA4MYJS39PD` | `01MA2PVF2BZ81650X16S9V9WG2` |
| L19 | `01MAD0CKDCFCNVZ7PWS0TD864E` | `01MA2PVG14SGVA3V08MXQJP406` |
| L20 | `01MAD3ZRHRYJNSXF54DKB870B6` | `01MA2PVGY58A6YEA3G2594CC2D` |

## 5. Answers for the gate ticket (R31)

One line for each finding of the stress test and each addition ticket.

| Finding | Answer | Decision |
|---|---|---|
| F-01 fail closed under outage | `runs_exercise only after scanner.scans.allowed`: no path, outage or not | [D06](01-decisions.md#d06) |
| F-02 streams, fan-out, ordering | `ordering per KEY`; the rest not now | [D02](01-decisions.md#d02) |
| F-03 one of many (village, match) | `entity` with a `key`, and `per KEY` | [D01](01-decisions.md#d01), [D02](01-decisions.md#d02) |
| F-04 page permissions | `only ACTOR` with a guard and a refusal test; `ENTITY.owner` | [D08](01-decisions.md#d08) |
| F-05 code written by users | a foreign node with `never uses net, fs.write` | [D05](01-decisions.md#d05) |
| F-06 items that wait for hours | an entity with a state and an invariant watched by an alert | [D01](01-decisions.md#d01), [D25](01-decisions.md#d25) |
| F-07, F-14, F-N11 loops and life cycles | `states` for the life, `repeat` for the loop | [D01](01-decisions.md#d01), [D04](01-decisions.md#d04) |
| F-08 internal workers as actors | no new kind: our worker is a node and its work is `step system`; the network is not an actor | - |
| F-09 our code on a foreign host | no change: a node may own code and be `authenticated` or `foreign` | - |
| F-10 scale and volume | `rate` on the flow, a load test as evidence of the kind `measured` | [D12](01-decisions.md#d12) |
| F-11 a blocked run is a success | `blocks`: `end ok` means the defence held | [D07](01-decisions.md#d07) |
| F-12 payment without an answer | ask first, then decide; the state table shows it | [D21](01-decisions.md#d21) |
| F-13 unclear spellings | the five renames | [D31](01-decisions.md#d31) |
| F-15 consent, age, retention | states and outcomes; a domain pack later | [D23](01-decisions.md#d23) |
| F-16 exactly once | `idempotent per KEY` | [D02](01-decisions.md#d02) |
| F-N1 what the system really enforces around a run | a pack compares the sandbox files with the model, as for deployment | [D28](01-decisions.md#d28) |
| F-N2 holds even if layer 1 is wrong | a second `blocks` scenario in which the first layer lets it through; THR002 asks for a step on that path that could refuse | [D07](01-decisions.md#d07) |
| F-N3 rules for money | `invariant` in the entity, enforced by the schema, shown by a property test | [D01](01-decisions.md#d01), [D09](01-decisions.md#d09) |
| F-N4, F-N5 batch over many inputs, fairness | no word: `per round` and a property test on an invariant | [D01](01-decisions.md#d01), [D02](01-decisions.md#d02) |
| F-N6 no score before the round closes | a line in the state table: the score step only answers in `closed` | [D01](01-decisions.md#d01) |
| F-N7 farming and gaming | `adversary`, and `rate ... per customer` | [D02](01-decisions.md#d02), [D07](01-decisions.md#d07) |
| F-N8 the approval does not name what was approved | make the version the thing: its `key` is the digest of the content | [D01](01-decisions.md#d01) |
| F-N9, F-N10 outcomes by class of person, the enforcer as an actor | no change | - |
| Section 9, D6: take additions 1 to 4? | 1 yes, as an order claim. 2 no word needed (F-N2). 3 no. 4 yes, inside `entity` | [D01](01-decisions.md#d01), [D06](01-decisions.md#d06), [D07](01-decisions.md#d07) |

Questions D1 to D5 and D7 to D9 of its section 9 are about Codeville the product (sandbox technology, scripts in villages, what "unique" means, coins, child
safety). No language ticket needs them. They stay open for the owner.

## 6. Looked at and left alone

| Tickets | Why |
|---|---|
| `...X2VZ36V`, `...RJNCGVN` (idempotent), `...5ZH9TDJ` | fit D02 as they are |
| `...XPMYQ1T`, `...3R8B4VP`, `...NC4TF7Q`, `...7NNQ0GC` (reach of a test) | fit; for requirement rows `evidence-strength.md:45` holds (N18) |
| `...M0QX4ST` (ranges on `bound`) | independent |
| `...8NR2Z71N`, `...3NH163QX` (read Terraform, Kubernetes) | feed R21 |
| `...EXZKF1W` (approval on goals) | already waits for the approval slices |
| the GRL port waves S10 to S16 | follow R12 and R15 |
| `01MA2YSS8B0SHHKATNAXNSAJAT` (docs of version 3) | its text says it waits for a decision; that decision is made, so it can start, after N02 |
| `01M7EXVMKCA66CSDE6H315STRP` (EBNF repair) | the EBNF half goes away with the generated grammar page (N05) |

## 7. New rule ids

None of them is used in code, packs or rule pages at `d115f8a6a39`, except PLAN060 to PLAN062, which are planned there with looser rules.

| Family | Ids | Ticket |
|---|---|---|
| stored things | ENT001, ENT002, ENT003, ENT004, ENT005, ENT006, ENT007, ENT008, ENT009, ENT010 | N09, N11, N12, R01, R02 |
| two at once | RACE009 | N13 |
| who may | WHO001, WHO002, WHO003, WHO004 | N15, R05 |
| order of steps | ORD001, ORD002 | N16 |
| hostile use | THR001, THR002 | N17 |
| claims | CLAIM007 | N08 |
| requirements and evidence | VMOD024 | R07 |
| scenarios | PLAN060, PLAN061, PLAN062 | N22 |
| alerts | MON001, MON002, MON003, MON004 | N23, N28, R25 |
| release pipeline | JOB001, JOB002 | N24, N28 |
| deployment files | GUAR006, GUAR007, GUAR008, GUAR009 | R21 |
| on the way out | DEPR002, DEPR003, DEPR004 | R20 |
| the rule language | GRL106, GRL107 | N21 |
