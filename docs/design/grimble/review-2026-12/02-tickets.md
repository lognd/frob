# Tickets

> **Status:** draft | **Owner:** grimble | **Decisions:** proposed here, none accepted yet | **Audience:** contributor | **Implementation:** planned

48 new tickets (204 points), 84 existing ones to change, 50 to close, and 13 slices that were ticketed twice.
[tickets.json](tickets.json) holds the same content with fields named like the `frob ticket` options.

## 0. What is left to enter

The first version of this page (commit `8efe5083839`) was entered on 24 December: N01 to N30 exist, R01 to R39 are changed, and 22 of its 23 closings are done.
**Everything below that carries an id after its key, or the word *done*, is finished. Enter only this:**

1. **Correct** ten tickets, because the second look (D32 to D48) changed something in them:

| Ticket | Id | What to change |
|---|---|---|
| N01 | `01MAN76MJNRQNS6EF0MCFVMWWM` | Criterion 1: the folder holds the pages 00 to 09 (was 00 to 07) |
| N06 | `01MAN76TSE447GV9K2G3DA91F7` | The criterion about `sends Pii, Secret contract c` becomes: "`sends Pii, Secret;` on a flow without a contract needs clearance for the higher label and counts as `Pii` for erasure (FLOW013)". With a contract the label stands there (D36) |
| N07 | `01MAN76VDAR02EM75NCR67PVHD` | Add: "In a step with several outcomes a `verified_by` that names none is refused, and the message lists them" |
| N09 | `01MAN76WZVZRMN20HZW0AWK372` | Body: `holds C;`, not `holds contract C;`. The question that decides between `entity` and `shared` is: which lock guards it, or what may happen to it? (D39: an entity can also live in memory) |
| N23 | `01MAN776H38GHKDEKMS1PNTKWX` | Title: "What tells us in production: `monitored_by` on limits, invariants and requirement rows". Criterion: "Stands on `bound`, `invariant` and requirement rows (D47) and nowhere else" |
| N29 | `01MAN77AK3YWHZGSHKXQAB910Z` | It also needs N33, N36, N38 and N42, because the example now uses them |
| R02 | `01MA2YT3JP777WNZQ9W1ACG99Y` | Comment: `limit` (N42) takes the same KEY as `idempotent` and `serialized` |
| R27 | `01MAJ03CS6HNK6JBC1NFRGBDSB` | Comment: two rulings changed. `taint` is cut, not deferred: labels on fields do its job (D36). `-!>` goes, because `=>` says the same (D45) |
| R31 | `01MA2YSX9H95CRRS2H5TRB622R` | Comment: two answers changed. F-05: the plain sentence `never uses` also counts what callers hand in (D43). F-N7: a `limit ... per customer` (D40) |
| - | `01MADZH6318A3GJQQ393GVDBC9` | Its closing was tried and refused, because closing asks for a measured record (the bug is 79RCDVV). The reason to write stands in section 4 |

2. **Close** the rows of section 4 without *done* (28), and the 13 slices that were ticketed twice (below the same table). None of those pairs is closed yet.
3. **Change** R40 to R84 (45 tickets).
4. **Create** N31 to N48 (18 tickets, 86 points).

**Keys.** `N` is a new ticket, `R` an existing one that changes. `D` is a decision in [01-decisions.md](01-decisions.md).

**Order of work**

1. Correct, close, change, create, as section 0 lists them. Read each ticket before you touch it: I read them in a copy of the ledger from 2026-12-24.
2. Give a new ticket its real id wherever another one says it needs it. *Needs* lists the tickets that block it (`--blocked-by`). A wave is only a sensible order and blocks nothing.
3. N30, the bug in the approval rule, is on `dev-next` already (`c4d1865653d`, `0f647f48d32`).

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
| 1 Words: before anything new is built on an old spelling | N04 (3), N05 (8), N06 (3), N07 (5), N08 (3), N36 (5), N48 (5) | R13, R17, R27, R29, R36, R37, R38, R39, R40, R41, R42, R43, R44, R63, R64, R70, R71, R78, R79, R80, R81, R82, R83, R84 |
| 2 Stored things | N09 (5), N10 (3), N11 (8), N12 (5), N13 (3), N14 (3), N38 (3), N41 (3) | R01, R02, R03, R04, R30, R33, R34, R35, R69, R75, R76 |
| 3 Order, hostile use, and who may | N15 (5), N16 (5), N17 (5), N43 (3) | R05, R06, R45, R46, R47, R48, R49, R74 |
| 4 Requirements and users | N18 (5) | R07, R08, R09, R10, R11 |
| 5 The rule language | N19 (5), N20 (3), N21 (3) | R12, R14, R15, R16, R23, R24, R26 |
| 6 Time and failure | N22 (5), N39 (5) | R18, R19, R20, R68 |
| 7 Shipping and running | N23 (3), N24 (5), N25 (3), N26 (2), N27 (3), N28 (3) | R21, R22, R25 |
| 8 What really runs: reach, failures, limits, leaks | N29 (5), N31 (8), N32 (5), N33 (5), N34 (5), N35 (3), N37 (8), N40 (5), N42 (5), N44 (3), N45 (5), N46 (5), N47 (5) | R50, R51, R52, R53, R54, R55, R56, R57, R58, R59, R60, R61, R62, R65, R66, R67, R72, R73, R77 |

Longest chain: N01 -> N02 -> N04 -> N05 -> N06 -> N09 -> N10 -> R07 -> N40 -> N42 -> N29.

## 2. Create

### Wave 0. First: one hole to close, then paper

**N01 - Put the language review of December 2026 into the repository** `01MAN76MJNRQNS6EF0MCFVMWWM`<br>
1 point - docs - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

**Ready to land:** the branch `design/grimble-review` holds the review as docs/design/grimble/review-2026-12/, its line in the README of docs/design/grimble and its entries in docs/design/pages.toml. It is the input for the tickets below. It is a proposal, not the current language, and its first line says so. It cites four files under `platform/` that exist only on the owner's local branch design/platform-stress.

- [ ] docs/design/grimble/review-2026-12/ holds the pages 00 to 09, the two example files and tickets.json
- [ ] The README of docs/design/grimble links to it in one line that calls it a proposal, and docs/design/pages.toml lists its pages
- [ ] The first lines also say where the four stress-test files are

Scope: `docs/design/grimble/review-2026-12/**`, `docs/design/grimble/README.md`, `docs/design/pages.toml`

**N02 - Repair the grimble design pages that contradict each other** `01MAN76N6JSYMW380WY29SBPRD`<br>
5 points - docs - needs N01 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

07-repairs.md lists each place where two pages say different things or a page still shows a ruled-out form. Most rows need no decision and are done here. A row that names a decision (D...) or another ticket is done there: leave it.

- [ ] Every row marked N02 that names no decision and no other ticket is done, and its old text is gone from the page
- [ ] Each row that was left is named in a comment on the ticket that will do it
- [ ] The docs rules report nothing new

Scope: `docs/design/grimble/**`, `design/usecases/**`

**N03 - Repair the GRL design pages that contradict each other** `01MAN76NVAGEGWPVNDPKB68QEB`<br>
2 points - docs - [D16](01-decisions.md#d16) - needs N01 - parent `01MAFWTG0Z0TQGK3SN8VW9HXGT`

The rows marked N03 in 07-repairs.md. Add one sentence to the surface-syntax page: a rule says what to report (`forbid`, `require`), a model says what must be true (`never`).

- [ ] Every row marked N03 that names no decision is done, and each one that was left is named in a comment on R26
- [ ] The year, the doi and the date in the three literature rows are the ones in the table

Scope: `docs/design/shared/**`

**N30 - Permission to run text as code gets by with one reviewer: the rule looks for `eval`, the name is `code.eval`** `01MAN76PHTZHZZYFFHEN7SW2D4`<br>
1 point - bug - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

**The fix is written and tested, but not landed.** It is on the branch `fix/code-eval-two-reviewers` (commits `bf1dab07d19` and `7b44bd04e48`, cut from dev-next `7ac5a213066`). Left to do: create this ticket, add its changelog entry with `frob ticket fragment`, land the branch. The first commit puts the registry's name into `GRANT_HIGH_ATOMS` (crates/gob-lock/src/approval.rs:214); the ruling is l9-l12.md:27. The second takes the class from what a grant covers: with a pack in the repository that declares core names, `own::code.eval`, `code` and `own::process` got by with one reviewer too. No model in the repository grants `code.eval`; elsewhere, one that a single reviewer approved reads under-tier until a second one signs. Found on the way and not fixed: the check's own pack loader (crates/grimble-check/src/packs.rs) takes a pack that declares a core name, and a pack prefix skips MDL008, so `may own::process` passes where `may process` is refused. That needs a ticket of its own.

- [ ] A grant of `code.eval` is class grant-high on every node, and one approval does not cover it (tested on the branch)
- [ ] A test in grimble-bind looks up every name of GRANT_HIGH_ATOMS in the registry, so that a rename breaks the test and not the rule (on the branch)
- [ ] A grant that covers `code.eval` under another name has the same class (tested on the branch)

Scope: `crates/gob-lock/src/approval.rs`, `crates/grimble-bind/**`, `crates/grimble/tests/it/ack_grants.rs`, `crates/grimble/embedded/docs/reference/rules/CAP005.md`, `docs/reference/rules/CAP005.md`

### Wave 1. Words: before anything new is built on an old spelling

**N04 - Say `item` wherever messages, JSON and pages mean any declared thing** `01MAN76Q831WS83T6ERGAEYPR2`<br>
3 points - [D01](01-decisions.md#d01) - needs N02 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

Messages, JSON fields and about 510 places in the design pages call every declared thing an entity. N09 needs that word for a stored thing. Rename before anything new uses it.

- [ ] No message and no JSON field says entity for a declared item (today 46 strings in 12 crates, tests not counted)
- [ ] What reads the JSON (crates/gob-check/src/sibling_doc.rs, crates/frob-evidence/src/design.rs) changes in the same commit, and the changelog names the field
- [ ] grmb-entities.md becomes grmb-items.md through `frob refactor move`, so every link follows

Scope: `crates/grimble*/**`, `crates/frob*/**`, `crates/gob-check/**`, `crates/gob-symbols/**`, `crates/gob-directives/**`, `crates/gob-testsupport/**`, `docs/schemas/**`, `docs/design/pages.toml`, `docs/README.md`, `changelog.d/**`, `docs/design/grimble/**`, `docs/reference/**`

**N05 - Clearer words in one change set, each old word answered with the new one** `01MAN76QYX9ZTB80E24TTZWGSZ`<br>
8 points - [D10](01-decisions.md#d10), [D12](01-decisions.md#d12), [D30](01-decisions.md#d30), [D31](01-decisions.md#d31) - needs N04 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

old -> new: `critical;` -> `evidence 2 kinds;` | `fails with {}` -> `fails only with {}` | `only "f"` on a flow -> `calls only`, `reads only`, `writes only` | `key "x"` on a node or a `link` -> `code_name "x"` | `attr delay = Q` -> `taken within Q;` on a flow into a queue | `requirements` -> `need` | `requirement_spec` -> `requirement` | `offers retention = Q` -> `offers retention <= Q` (ruled before, the parser still wants `=`). No aliases: this is before version 1.

- [ ] Each old spelling is MDL000 and its message prints the finished new line (extend `renamed_word`, crates/grimble-model/src/keywords.rs:138)
- [ ] A test puts each printed line in place of the old one, exactly as printed, and the file parses
- [ ] The 15 files under design/ and every example in the pages use the new words
- [ ] `taken within` on a flow whose target is not of kind `queue` is refused and points to the step; `age` on a flow that reads a queue is refused and offers the two meanings of D30
- [ ] The approval class `accept-critical` (crates/gob-lock/src/approval.rs:198, read by nothing) goes with the word `critical`
- [ ] The grammar page is generated from the parser tables; the hand-written EBNF blocks are gone

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `crates/grimble-check/**`, `crates/grimble/**`, `crates/gob-lock/**`, `crates/frob-docgen/**`, `design/**`, `docs/design/grimble/**`, `docs/reference/**`

**N06 - A list may stand wherever one name can stand** `01MAN76TSE447GV9K2G3DA91F7`<br>
3 points - [D23](01-decisions.md#d23), [D31](01-decisions.md#d31) - needs N05 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

One rule to teach: a list reads as if the line were written once for each name. `A only after B.o, C.o` needs both. Only a list of what is allowed is different (`only support, admin`, `calls only "f", "g"`, `via a, b`): there the list is the whole set. Places in this ticket, all of them forms that exist today: satisfies, labels and contracts of a flow, verified_by, outcomes in an arm, boundary flows and via. Order claims, `only`, moves and `never` bring their own lists with their own tickets.

- [ ] Each place above accepts a list; one fixture per place
- [ ] A name twice in one list is an error
- [ ] `fmt` keeps the order of a list
- [ ] `sends Pii, Secret;` on a flow without a contract needs clearance for the higher label and counts as `Pii` for erasure (FLOW013)

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `docs/design/grimble/**`

**N07 - Remove the forms nobody uses** `01MAN76VDAR02EM75NCR67PVHD`<br>
5 points - [D10](01-decisions.md#d10), [D11](01-decisions.md#d11), [D18](01-decisions.md#d18), [D24](01-decisions.md#d24) - needs N05 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

Out: `namespace`, `dimension` (its rows become pack data), the five test-side V-model levels, `boundary ... when "text"`, `verified_by X for PART` and its braces (`for outage` on a double stays), `template` (write `exempt ATOM at SEL because=`), `decision`, `decides`, `supersedes` (write a `system_design` row and a claim). None has a use under design/. `ceiling` and the bare `never` go with N08.

- [ ] Each removed word is MDL000 with the form to write instead
- [ ] The removed keywords are free as names
- [ ] In a step with several outcomes a `verified_by` that names none is refused, and the message lists them
- [ ] The page examples that used them (table in D24) are rewritten

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `crates/grimble-check/**`, `docs/design/grimble/**`

**N08 - One sentence for prohibitions: `never SUBJECT uses ATOM`** `01MAN76W5T6TGW981DV4VT5W4B`<br>
3 points - [D05](01-decisions.md#d05), [D18](01-decisions.md#d18) - needs N07 - rules CLAIM007 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

In a claim the subject is written: a node, or trust levels followed by `node`. In the body of a node, an actor or a policy the item itself is the subject. `ceiling` and a top-level `never` become MDL000.

- [ ] `never foreign, authenticated node uses process.spawn, code.eval;` parses, and every level counts only if it is named
- [ ] A grant that contradicts a `never` does not load; one message shows the grant, the sentence and the use in the code
- [ ] Policy bodies accept `may`, `never uses`, `offers`, `use` and nothing else; an approval of a policy edit lists every node it widens

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `crates/grimble-capabilities/**`, `crates/grimble/**`, `docs/design/grimble/**`

**N36 - The label moves from the flow to the contract, and a field may have its own**<br>
5 points - [D36](01-decisions.md#d36), [D23](01-decisions.md#d23) - needs N05, N06 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

`contract account_row : Pii { shape "..."; password_hash : Secret; account_id : Internal because="..."; }`, and then only `sends account_row;` and `holds account_row;`. For a flow the record counts as everything in it. A flow without a contract keeps its label.

- [ ] `sends Pii contract c` and `holds contract c` are MDL000 and print the finished new line
- [ ] FLOW001 and FLOW013 read the labels of the contract and of its fields
- [ ] A line for a field that the shape does not have is an Error, and so is a line that lowers the label without `because=`
- [ ] The models under design/ are moved over: a contract gets the label its flows had, the higher one where two flows disagreed

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `design/**`, `docs/design/grimble/**`

**N48 - The plan of work stays in the ledger: a design row says only what it `delivers`**<br>
5 points - [D48](01-decisions.md#d48) - needs N06 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

Out of the model: `ticket`, `after`, `size S` and `lane E` on a design row, and the planned `open`, `audit`, `finding` and `page` as a row of the register. In: `sorry because= owner= ticket= until=;` as a line of every item, for what is not decided yet.

- [ ] The four clauses are MDL000, and each message names the option of `frob ticket new` that takes its place (`--implements`, `--blocked-by`, `--points`, `--label`)
- [ ] `delivers rule A, B;` takes a list
- [ ] An item with a `sorry` line counts as unfinished and is listed with what is owed; a release stops at it
- [ ] The rows of design/plan/language-v2.grmb keep `ref`, `satisfies` and `delivers`. Order, size and lane go to the tickets of the slices that are still open. The 8 rows that deliver nothing go
- [ ] `grimble status --view plan --json` still lists the rows with their state

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `design/**`, `docs/design/grimble/**`

### Wave 2. Stored things

**N09 - `entity`, stage 1: a stored thing with a key and its writers** `01MAN76WZVZRMN20HZW0AWK372`<br>
5 points - [D01](01-decisions.md#d01), [D03](01-decisions.md#d03) - needs N04, N06 - rules ENT001, ENT002, ENT009 - parent `01M7ET180AEP11G148VAGD0PHX`

`entity N { in node X; holds C; [code_name "table";] key FIELD; only X, Y writes; }`. The node it lives in is not a writer: its own files are the schema and the migrations. `shared` stays for a variable inside one process; the page says which question decides: which lock guards it, or what may happen to it?

- [ ] The item parses, formats and appears in `explain` and in the graph export
- [ ] `key` must be a field of the contract
- [ ] `reads only payout, account;` on a flow resolves each entity to its table
- [ ] `bound writers` is MDL000 and points to `only X writes`

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `crates/grimble-check/**`, `docs/design/grimble/**`

**N10 - Truths about a stored thing: `invariant` inside `entity`** `01MAN76XR360BQ81BXAWCNZEQ6`<br>
3 points - [D01](01-decisions.md#d01) - needs N09 - parent `01M7ET180AEP11G148VAGD0PHX`

`invariant N "sentence" [satisfies ...] [enforced_by ...] verified_by ... [monitored_by ...];`. `enforced_by` arrives with R07 and `monitored_by` with N23.

- [ ] Parses, formats, can satisfy a requirement row
- [ ] Without evidence it is the same finding as a claim without evidence
- [ ] Removing one needs an approval of the class `flow`, like a deleted `survives` claim today (l9-l12.md:26)

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `docs/design/grimble/**`

**N11 - Walk every scenario against the states of the things it touches** `01MAN76YE30BEH4AGCCK66Z981`<br>
8 points - [D01](01-decisions.md#d01), [D04](01-decisions.md#d04) - needs R01, R04 - rules ENT006, ENT007 - parent `01M7ET180AEP11G148VAGD0PHX`

Along each path keep the set of states a thing can be in. It starts as any; `initial` and every matching line narrow it. The exact rules (what `retry`, `repeat`, inserted steps and harms do) stand in D01. ENT006: no possible state has a line for the step. ENT007: the thing may be in a state for which the step has no answer (a step with an outcome outside the table, such as wrong_state, has one).

- [ ] A fixture holds the states of `payout` and the scenarios `pay`, `settle` and `refund_by_hand` of 04-worked-example.grmb, without the clauses that other tickets bring (`invariant`, `only`), and the walk is clean on it
- [ ] With `timeout => system.refunds` in scenario `pay` it reports ENT006 and names the state `in_doubt`; sending again after `already` reports ENT007
- [ ] The message shows the path, the states and the lines that led there
- [ ] The rule page says what the walk cannot see: another run in between, and two things of one kind on one path
- [ ] The scenario `grimble check` in crates/gob-dev/profile.toml (line 471) stays inside its `budget_ms`

Scope: `crates/grimble-bind/**`, `crates/grimble-model/**`

**N12 - Old rows: a move may be made by a migration file** `01MAN76Z2REH60KNRG0WXXXZNA`<br>
5 points - [D26](01-decisions.md#d26) - needs N11 - rules ENT008 - parent `01M7ET180AEP11G148VAGD0PHX`

`queued -> requested by "migrations/0043.sql";` may name a state that only the last release had. Such a past state is left out of ENT003 to ENT007. The file must be seen to write the table of the entity, otherwise Unresolved. After the next release the line is reported as left over.

- [ ] A released state that left the enum without a line is ENT008; the last released states come from the release lock
- [ ] A file that does not write the table is Unresolved, not a pass
- [ ] The leftover line is ENT009

Scope: `crates/grimble-bind/**`, `crates/grimble-model/**`, `crates/frob-release/**`

**N13 - Two steps that move the same thing out of the same state need the same lock** `01MAN76ZT7DGAH2XX1229G9NQE`<br>
3 points - [D02](01-decisions.md#d02) - needs R01, R02 - rules RACE009 - parent `01M7ET180AEP11G148VAGD0PHX`

`idempotent` protects a step from itself, not from another step. Two different steps that leave the same state in two scenarios need one lock between them: both `serialized per` the thing, or both per one entity whose key stands in the thing's contract (a payout row names its account).

- [ ] Fires for two steps without a lock and for two steps with different ones; is silent when both are serialized per the thing, or both per one entity whose key the thing's contract carries
- [ ] A line that moves nothing does not count

Scope: `crates/grimble-bind/**`, `crates/grimble-check/**`

**N14 - Use it on ourselves: the life of a frob ticket as an `entity`** `01MAN770EY6TJPY3QDC9ZA9G93`<br>
3 points - [D01](01-decisions.md#d01) - needs N11 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

Four steps in design/usecases/frob.grmb:307-337 move a ticket, bound to `State` in crates/frob-pm/src/model.rs:97 (that enum holds two life cycles, so two entities cover it).

- [ ] ENT003 to ENT007 are clean without an accept
- [ ] `moves_proposal` has one outcome for accepted and one for declined (today one `ok`)
- [ ] Closing a ticket twice has an outcome (the code has it: crates/frob/src/ticket/write.rs:1219)

Scope: `design/**`, `crates/frob/**`

**N38 - Who may add, change and delete: `only api adds, changes;`**<br>
3 points - [D37](01-decisions.md#d37) - needs N09 - parent `01M7ET180AEP11G148VAGD0PHX`

Three verbs beside `writes`, which means all three. An audit log is `only api adds;`. Answers the wish of 30PKJ08 (`append_only`), which only version 1 has.

- [ ] ENT001 and ENT002 are reported per verb: `UPDATE` changes, `DELETE` and `TRUNCATE` delete, an upsert adds and changes, `save()` needs both or is Unresolved
- [ ] `writes` beside one of the three is refused
- [ ] Migration files may do what `only` forbids
- [ ] `erases Pii` that meets an entity which nobody deletes or changes is FLOW013

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `docs/design/grimble/**`

**N41 - Things that live in memory: `entity X { in memory of web; }`**<br>
3 points - [D39](01-decisions.md#d39), [D03](01-decisions.md#d03) - needs R01 - parent `01M7ET180AEP11G148VAGD0PHX`

One for each running copy, or with a `key` one per key. `initial S;` without `by`, `by` may name a function. Without `final`, every state needs a way back to the first one (ENT004). `shared` keeps the lock and nothing else.

- [ ] Fixture: the loop of D39 without its last line is ENT004
- [ ] `only`, `owner` and migration lines are refused there; an entity in a store without `key` is an Error

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `docs/design/grimble/**`

### Wave 3. Order, hostile use, and who may

**N15 - Whose thing is it: `owner ACTOR key FIELD` and `only ENTITY.owner`** `01MAN77139HQS2ZQQYQYE7EAYX`<br>
5 points - [D08](01-decisions.md#d08) - needs N11, R05 - rules WHO004 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

An entity says who owns one and which field says so. A step says `only account.owner, support else forbidden enforced_by "...";`. WHO004: an actor who can be the owner sends a request that carries the key of the thing, and the step does not say `ENTITY.owner`. Broken access control is number one on the OWASP list.

- [ ] `GET /balance?account_id=...` without `only account.owner` is WHO004
- [ ] `exempt WHO004 on STEP owner= because=` is the way out for public things
- [ ] The named guard must be called with the thing or its key; if the tool cannot see that, Unresolved
- [ ] The walk (N11) never takes the outcome after `else` for an answer about the state of the thing (D01)

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `docs/design/grimble/**`

**N16 - Order claims: `A only after B.o` and `A.x leads to B.o`** `01MAN771V3BTH48CHRD69NG6SN`<br>
5 points - [D06](01-decisions.md#d06) - needs N06, R04 - rules ORD001, ORD002 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

Judged on every path of every scenario; the exact rules (loops, inserted steps, left-out outcomes) stand in D06. An outcome may be left out only when the step has a single one. Replaces the open request for `under outage B: never uses STEP`.

- [ ] A fallback arm `timeout => guest_code.runs_exercise` breaks `runs_exercise only after scanner.scans.allowed` and is ORD001
- [ ] A claim whose first step stands on no path is ORD002
- [ ] In a `repeat`, a check made in one round does not count for the next
- [ ] Removing or loosening such a claim needs an approval of the class `flow` (l9-l12.md:26)
- [ ] `never A without B` is refused and the message offers both sentences

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `docs/design/grimble/**`

**N17 - Hostile use: `adversary;` on an actor and `scenario S blocks HARM`** `01MAN772KRWYK1KS95SF27YVDP`<br>
5 points - [D07](01-decisions.md#d07) - needs N11, N16, R05 - rules THR001, THR002 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

The goals of an adversary are harms. In a `blocks` scenario the adversary performs the actor steps, whoever owns them. `end ok` means the defence held and owes a test; `end err(x)` names the harm and owes none.

- [ ] A harm without a `blocks` scenario is THR001
- [ ] A path to `end err` on which no step had another outcome is THR002
- [ ] The walk (N11) and order claims (N16) do not judge a path that ends in `end err` of a `blocks` scenario, and WHO001 (R05) does not ask there who performs a step
- [ ] `satisfies` on a harm and `blocks` on a normal goal are refused
- [ ] `grimble explain plan` prints `3 harms listed, all blocked`, and no message says `safe`
- [ ] design/usecases/frob.grmb models the agent that wants a green tick; `agent_attests` uses the two existing tests

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `design/**`, `docs/design/grimble/**`

**N43 - A step that strangers reach says who may**<br>
3 points - [D40](01-decisions.md#d40), [D08](01-decisions.md#d08) - needs R05, N15 - rules WHO005 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

WHO005: the first of our steps after a person, a device or another system, on a node that takes flows from a less trusted one, changes something or returns `Pii`, and names nobody. WHO004 asks first where the request carries the key of somebody's thing.

- [ ] `only`, or `exempt WHO005 on STEP owner= because=` for what is public on purpose
- [ ] Not asked in `blocks` scenarios, nor after a timer
- [ ] A list of all public steps is one command: `grimble explain` prints the exempt lines

Scope: `crates/grimble-bind/**`, `docs/design/grimble/**`

### Wave 4. Requirements and users

**N18 - Join requirement rows to the goals of users** `01MAN77380MTGH2H1MR5ECTCH9`<br>
5 points - [D10](01-decisions.md#d10) - needs N06, N10 - parent `01MA2PT6WWD7NS2KGW2ARP70E1`

`artifact ... satisfies GOAL` is designed (vmodel-v2.md:47) and unused. A row may point to the level above or to a goal. For what counts as a test of a row, evidence-strength.md:45 holds; delete the second definition at reach-rules.md:33.

- [ ] `satisfies need_trust, developer.format_model;` parses, and `explain developer.format_model` lists the row with its evidence
- [ ] A unit test counts for the row and does not count for the goal
- [ ] Each of the 15 requirement rows either names a goal or a need; r_det_1 names both
- [ ] VMOD001 and VMOD002 know the new edges: a requirement is also met by a claim, an invariant or evidence of its own, and a design row that serves a goal is justified
- [ ] A design row that points straight at a need is VMOD008; the 28 rows that point at a requirement stay clean

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `design/**`, `docs/design/grimble/**`

### Wave 5. The rule language

**N19 - GRL: shared definitions with `use "lib.grl"`** `01MAN773XX6ZXKM3DGJYT6XYAK`<br>
5 points - [D15](01-decisions.md#d15) - needs N20 - parent `01MAFWTG0Z0TQGK3SN8VW9HXGT`

Rules repeat their helpers. A library holds `let` definitions. A `let` may not call itself. One way to write a code pattern: ``matches rust`...` ``; `is SNIPPET` and `matches "..."` go.

- [ ] `frob explain RULE` prints the rule with every library definition filled in
- [ ] A cycle of files or definitions is a compile error
- [ ] Editing a library counts as editing every rule that uses it (N20): the approval names them all
- [ ] A rule with a snippet needs one example in which every `$hole` is filled

Scope: `crates/gob-plan/**`, `crates/gob-pattern/**`, `crates/gob-product/**`, `packs/**`, `docs/design/shared/**`

**N20 - Editing a rule needs a review when findings would stop** `01MAN774K397H1NBRKGCMXMFCY`<br>
3 points - [D15](01-decisions.md#d15), [D17](01-decisions.md#d17) - parent `01MAFWTG0Z0TQGK3SN8VW9HXGT`

The approval table (independent-approval.md:93-105) has no class for rule text. One changed line can silence a rule. New class `rule`, tier `review`: the text of a rule, a knob or a table. Libraries come with N19.

- [ ] The approval shows the rule before and after the edit, and each finding that would stop
- [ ] An edit that only adds findings needs no approval

Scope: `crates/frob-check/**`, `crates/gob-plan/**`, `crates/gob-review/**`, `crates/gob-lock/**`, `docs/design/grimble/**`

**N21 - GRL: the right side of `~` says what kind of pattern it is** `01MAN7755C6D80HTDCJR2YW0RN`<br>
3 points - [D14](01-decisions.md#d14) - needs R14 - rules GRL106, GRL107 - parent `01MAFWTG0Z0TQGK3SN8VW9HXGT`

`"quoted"` is a glob as in a model, `/slashed/` a regular expression. GRL107: a quoted text without wildcard, or one that looks like a regular expression. GRL106: a project rule compares `.name`, or another field that holds the name of an item (`serialized_per`), with a name no item has. Knobs and table columns carry a type (`glob`, `regex`, `text`).

- [ ] `c.text ~ "TODO"` does not load and offers `= "TODO"` and `/TODO/`
- [ ] Every shipped rule is migrated without a change in findings
- [ ] GRL106 runs for project rules only

Scope: `crates/gob-plan/**`, `packs/**`, `docs/design/shared/**`

### Wave 6. Time and failure

**N22 - After silence, ask before you undo: exact rules for PLAN060, PLAN061, PLAN062** `01MAN775S5RNQ6MXRQ7RBWCFS7`<br>
5 points - [D21](01-decisions.md#d21) - needs N11 - rules PLAN060, PLAN061, PLAN062 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

Answers open decisions 1 to 3 of code-proofs.md section 13. PLAN062: a step that calls a `foreign` node needs a `timeout` outcome; for every other step with `within` a covering `on_fault` is enough. PLAN061: an undo, written or inserted by the tool, may follow a `timeout` only after a later call to the same node has given an answer. A retry can give it; another `timeout` is none. Where the thing has a state table, the table decides: ENT006 reports the mistake, and PLAN060 and PLAN061 stay silent.

- [ ] The refund after a timeout in step-properties.md:245 is one finding, not two, and the page's example asks first
- [ ] The tool inserts `compensate S` on failing paths, but never while the last word from that node is a `timeout`, also when all retries are used up; `explain plan` says why it did not
- [ ] Every `timeout` arm in the scenarios `pay` and `settle` of the worked example is clean

Scope: `crates/grimble-bind/**`, `crates/grimble-model/**`, `docs/design/grimble/**`

**N39 - Time moves things: `held -> expired after 15 min enforced_by "...";`**<br>
5 points - [D38](01-decisions.md#d38) - needs N11, R18 - rules ENT011 - parent `01M7ET180AEP11G148VAGD0PHX`

A line that no step makes. The walk (N11) also gets the pause: before a step of a person, a device, another system or a timer the set of possible states grows by everything the table can reach from it. Inside our own chain only time counts, and only when the sum of R18 reaches it.

- [ ] Fixture `hold` of D38: without the line for `expired`, the step `sells_seat` is ENT007 and the message names the 15 minutes
- [ ] `closed -> erasable after 3653 d` makes a delete in `closed` ENT006
- [ ] Another run that moves the thing while the user is away is now seen; two runs at the same moment stay with RACE009
- [ ] ENT011: the store `offers retention <=` less than the table needs
- [ ] `>=` is refused and the message offers the pair of lines
- [ ] The two scenarios `pay` and `settle` of 04-worked-example.grmb stay clean with the pause

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `docs/design/grimble/**`

### Wave 7. Shipping and running

**N23 - What tells us in production: `monitored_by` on limits, invariants and requirement rows** `01MAN776H38GHKDEKMS1PNTKWX`<br>
3 points - [D25](01-decisions.md#d25) - needs N10 - rules MON001, MON002 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

`bound latency <= 1 s monitored_by "ops/alerts.yml::asking_is_slow";`. Never demanded, never evidence. MON001: the alert is not in the file. MON002: it fires later than the limit allows; Unresolved while no pack can read that file.

- [ ] Stands on `bound`, `invariant` and requirement rows (D47) and nowhere else
- [ ] A row with only `monitored_by` still owes its evidence
- [ ] A Prometheus rule file that alerts at `> 3` seconds, against a limit of `<= 1 s`, is MON002

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `packs/grimble-sysdesign/**`, `docs/design/grimble/**`

**N24 - The jobs of the release pipeline as steps: step kind `job`** `01MAN7775FR34WTMQWBZENKVP7`<br>
5 points - [D27](01-decisions.md#d27) - needs N16 - rules JOB001 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

One row in crates/grimble-model/data/channels.toml. The workflow file is the scenario; nobody writes the pipeline down a second time. Order claims on `job` steps are read from the workflow file: `needs:` together with `if:`, through other jobs and called workflows. An `if:` it cannot read is Unresolved. JOB001: a job that can publish (write or id-token permission, or a protected environment) is no step.

- [ ] Fixture: a copy of release.yml, with the steps and the claim of D27. Dropping `needs: crates-verify` from the job `crates` is ORD001
- [ ] There `release-macos` (needs the check, but runs `always()`) passes because it demands that `release` succeeded; without that condition it is ORD001
- [ ] There `pypi-macos`, missing from the model, is JOB001
- [ ] A `job` step in no scenario gives no finding as long as a claim names it or JOB001 asks for it

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `crates/grimble-ci/**`, `docs/design/grimble/**`

**N25 - `frob release status` says what blocks a rollback** `01MAN777T9ET45TFJG27T6EKPJ`<br>
3 points - [D26](01-decisions.md#d26) - needs N12 - parent `01M4065Y4N6DQG30TRSP2QNP8T`

One more part of the readiness report (crates/frob/src/release_cmd.rs:275), which never fails. Derived from the model: moves made by migration files since the last release, contracts whose `compat` does not let old code read new rows, and steps that reached a `foreign` node.

- [ ] Prints everything that blocks going back, each with its file, or `nothing found`; and in both cases the migrations that no model item describes
- [ ] Never prints `safe`
- [ ] Messages about `compat` say it in words: old code must be able to read new rows

Scope: `crates/frob-release/**`, `crates/frob/**`, `crates/grimble-bind/**`

**N26 - An incident's regression test shows which model statement it proves** `01MAN778G2W079WM4DEXXPKGAT`<br>
2 points - [D29](01-decisions.md#d29) - parent `01MA2YSA6PYY0V0R1XPFAEP0MK`

An incident ticket already names one regression test (docs/design/frob/evidence-classes.md:198-203). If that test stands behind a `verified_by`, print the statement. If not, print one hint. Ask for nothing.

- [ ] `frob ticket show` prints `proves NAME (from the model)` or the hint
- [ ] Closing an incident gets no new required field

Scope: `crates/frob/**`, `crates/frob-evidence/**`

**N27 - Use it on ourselves: release.yml as steps, and exact hosts for the workflow grants** `01MAN7794HRRF7THWM2FT77QEN`<br>
3 points - [D19](01-decisions.md#d19), [D27](01-decisions.md#d27) - needs N24 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

Model the jobs of .github/workflows/release.yml that check or publish, and the claim its comment makes (`:19-20`). Replace the 88 rows of design/model.grmb that say `net.connect("*")` for workflow files with the hosts they use.

- [ ] `nothing_unchecked_is_published` covers every publishing job
- [ ] No workflow row in design/model.grmb says `net.connect("*")`, except where the step reads the host at run time, and then the reason says from where

Scope: `design/**`, `.github/workflows/**`

**N28 - Pack rows for operations files: runbook link, signature on what is published** `01MAN779T59KBM0NCVZ1YX7CBQ`<br>
3 points - [D25](01-decisions.md#d25), [D27](01-decisions.md#d27) - needs N23, N24 - rules MON003, JOB002 - parent `01MA2PTCHWCT8EHXTRFS62YRSH`

MON003: an alert named in the model has no runbook link, or the link is dead. JOB002: a publishing job makes no signature or build record (SBOM, attestation) a user could check. Rows in a pack, not words of the language.

- [ ] Both rows fire on a fixture and are silent on a good file
- [ ] release.yml passes JOB002 or has an accept with a date

Scope: `packs/grimble-sysdesign/**`, `crates/grimble-ci/**`, `design/**`

### Wave 8. What really runs: reach, failures, limits, leaks

**N29 - The bank example as a fixture: the whole plan checked end to end** `01MAN77AK3YWHZGSHKXQAB910Z`<br>
5 points - [D01](01-decisions.md#d01), [D06](01-decisions.md#d06), [D07](01-decisions.md#d07), [D08](01-decisions.md#d08), [D21](01-decisions.md#d21), [D25](01-decisions.md#d25), [D26](01-decisions.md#d26), [D27](01-decisions.md#d27), [D34](01-decisions.md#d34), [D36](01-decisions.md#d36), [D37](01-decisions.md#d37), [D40](01-decisions.md#d40) - needs N08, N12, N13, N15, N16, N17, N18, N19, N21, N22, N23, N24, R02, R05, R07, R10, R12, R17, R18, R20, R21, R23, R29, N33, N36, N38, N42 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

04-worked-example.grmb uses almost every decision at once. Put it into the repository with the small project it talks about: a few stub files, and `lib/money.grl`, whose two lines stand as a comment in the .grl file. The grants and versions that its header says it leaves out have to be added. It is the acceptance test of this plan: the example is clean, and each way of breaking it that 05-cohesion.md section 2 lists gives the finding named there. Start it early and let it grow with each wave.

- [ ] The example and its .grl file parse and give no finding except the owed test that stands in it
- [ ] For each row of the table in 05-cohesion.md section 2 that names a rule, a test makes that one change and gets that rule. If the change rightly breaks something else as well, the test names the second finding too
- [ ] The example on the generated one-page sheet (R13) is by now the one in 06-cheat-sheet.md, and it parses too
- [ ] `fmt` leaves both files as they are

Scope: `crates/grimble-check/**`, `crates/grimble-model/**`

**N31 - From whatever starts the program to everything it can reach: one walk**<br>
8 points - [D32](01-decisions.md#d32) - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

Starts are read, nobody writes them: `[project.scripts]`, `[[bin]]`, `bin` in package.json, the command in the `config` file of a node, the page a browser loads, schedules, jobs of a workflow; for a library its `surface`. Routes and subscriptions come from the framework tables (R60). The walk follows calls and links (links.md 3), also the written ones. N32, N37, R57 and R58 use it.

- [ ] `grimble explain` prints the shortest way from a start to a symbol, or the call where the walk stopped
- [ ] Test code is no start
- [ ] A framework without a table, a node without a start and a call that cannot be followed are three reasons of Unresolved, each with the line that closes it
- [ ] Each framework table has a collection of small projects and gives Errors only when that shows no false alarm; until then `check` says in one line what it did not look at

Scope: `crates/grimble-bind/**`, `crates/gob-frameworks/**`, `docs/design/grimble/**`, `docs/reference/**`

**N32 - What the model names and what the program runs are the same**<br>
5 points - [D32](01-decisions.md#d32) - needs N31, R40 - rules PLAN046, PLAN057, VMOD025 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

PLAN046: a step or a page names a place that nothing starts. PLAN057: a route, subscription or command that no step names. It was planned for any public code and switched off (grmb-r2-verification.md, G08); it also takes over `port-unmodelled` (boundaries.md:101), which needed the word `consumer`. VMOD025: the running program reaches a `double` or test code.

- [ ] A tested function that no route, command or timer calls is PLAN046; an `accept` on it is refused (MDL013) and the message offers `planned`
- [ ] A page whose component stands in no route is PLAN046
- [ ] A new route in a node that takes a flow from a less trusted one is PLAN057. The ones that exist when the rule arrives go into the baseline. `exempt PLAN057 at "file::name" owner= because=` is the way out for health checks and the like
- [ ] PLAN057 also asks the commands of a node with a `cli` step; the test profile_coverage.rs in crates/frob-docgen can go when it does
- [ ] The case in F18KDVY (a purge nothing starts) and the one in VWSJX8H (pages without a route) are fixtures

Scope: `crates/grimble-bind/**`, `crates/grimble-check/**`, `docs/design/grimble/**`

**N33 - Which failure in the code becomes which outcome: `SOURCE => OUTCOME` in the step**<br>
5 points - [D34](01-decisions.md#d34) - needs N05 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

The map exists inside a `chain`. It moves into the body of the step: `"shop/db.py::Busy", 503 => later;`, `f_mail fails => ok because="..." verified_by "...";`, `else => other;`. PLAN041, PLAN042 and PLAN044 read it there.

- [ ] The three forms parse and format, and a list may stand on the left
- [ ] Who writes a line for an error type or a number writes them all (PLAN041); a `FLOW fails` line may stand alone. A list for the answers of a foreign node without `else` is PLAN044, an error the code cannot raise is PLAN042
- [ ] The outcome owes the test, the line does not (today PLAN006 asks at the waypoint)
- [ ] PLAN042 and PLAN044 are Errors like everything the tool has decided

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `docs/design/grimble/**`

**N34 - A failed call may not look like an answer**<br>
5 points - [D34](01-decisions.md#d34) - needs N33 - rules PLAN047 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

PLAN047 looks at code that catches the failure of a call a flow stands for. The handler lets it go on, repeats it as a `retry` says, or ends in an outcome that the call cannot give when it works. Everything else is a finding.

- [ ] The three handlers of the snippet in D34 are a fixture in Python, and the same three in TypeScript and Rust
- [ ] Returning nothing or a default counts as going on; an empty `catch`, `suppress` and a result that nobody reads are handlers
- [ ] `f_mail fails => ok because= verified_by` allows it; it is refused when a `states` line depends on that write, and reported when the code does not need it
- [ ] The page of ERR003 says that PLAN047 is the stricter rule where a flow stands behind the call

Scope: `crates/grimble-bind/**`, `crates/grimble-lints/**`, `docs/design/grimble/**`

**N35 - A step with two places owes its evidence at both**<br>
3 points - [D35](01-decisions.md#d35) - needs N06 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

`handler "wasm/noise.rs::fill", "web/noise.ts::fill";` is one step in two versions. Outcomes, promises and reach hold for each place.

- [ ] A list parses after `handler`, `api`, `cli`, `ui`, `topic` and `job`
- [ ] An outcome without a test that reaches the second place is PLAN006 and names that place; one test that runs both counts for both
- [ ] `explain step` prints a table: outcomes down, places across

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `docs/design/grimble/**`

**N37 - Where a secret field ends up: logs, keys, file names, command lines**<br>
8 points - [D36](01-decisions.md#d36) - needs N31, N36 - rules FLOW025, FLOW026 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

FLOW025 follows a value only from the few places that read a labelled field or hand on a whole record. File names, command lines, web addresses and the keys of a cache or a queue count as `Internal`; a log too, unless the model has it as a node with a flow. A field of another record counts as its own label. FLOW026 asks for a line when a field is named like a usual secret (the names are pack data), or when the code compares it with a more secret field or fills one from it.

- [ ] The four lines of the Python snippet in D36 are a fixture: one clean, three FLOW025. The last one, a hash in the audit log, comes from an audit (BSGQXJJ)
- [ ] `if row.pickup_code == request.code` without a label on `request.code` is FLOW026
- [ ] A value that gets lost on a way that still leads to a log is Unresolved, a value that gets lost elsewhere is nothing
- [ ] CLAIM005 goes: its cases are FLOW025
- [ ] The planned `taint` item is struck from capabilities.md 9, LANGUAGE.md:44 and :302

Scope: `crates/grimble-bind/**`, `crates/grimble-capabilities/**`, `packs/**`, `docs/design/grimble/**`

**N40 - The number in the model is the number in the code**<br>
5 points - [D38](01-decisions.md#d38), [D40](01-decisions.md#d40), [D09](01-decisions.md#d09) - needs R07 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

Wherever a line has a number and an `enforced_by` place, read the constant, the setting or the default there and compare. `after` and `limit`: equal. `within`, `taken within` and `offers retention <=`: not larger. This is VMOD024 with the reason `other-number`.

- [ ] `enforced_by "shop/hold.py::HOLD_FOR"` with `timedelta(minutes=30)` against `after 15 min` is a finding that shows both numbers
- [ ] Units are converted; a value from the environment uses its default, and without one it is Unresolved
- [ ] Where the place is a function, the one duration or count it compares with is taken; two of them are Unresolved

Scope: `crates/grimble-bind/**`, `docs/design/grimble/**`

**N42 - Strangers meet a `limit`**<br>
5 points - [D40](01-decisions.md#d40), [D30](01-decisions.md#d30) - needs R07, N40, R57 - rules FLOW024 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

`limit 5 req/min per customer enforced_by "shop/limits.py::ASK" verified_by "...";` in an `endorse` boundary, all three parts. `rate` on the flow stays the load we expect. This changes FLOW003, which asks for a `rate`, and only of `foreign` nodes.

- [ ] An `endorse` boundary `for sends` without a `limit` is FLOW003; one `for returns` needs none
- [ ] FLOW024: the `rate` of a flow is above the `limit` of its boundary; asked only when both have the same `per`
- [ ] The way in does not go through the limiter: VMOD024
- [ ] The test of a limit asks too often through the way in; one that sets the counter itself is VMOD018. The lockout of PRGDJ7B H3-1 is the fixture
- [ ] `per caller.address` takes a field of a contract as the key; a limiter that takes the address from somewhere else is VMOD024
- [ ] The case of 1BKXXFD, an unauthenticated route that returns personal data without a limit, is a fixture
- [ ] The models under design/ need no new line

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `docs/design/grimble/**`

**N44 - An exception that nothing needs is an error, for every rule**<br>
3 points - [D44](01-decisions.md#d44) - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

The page of CAP009 says it covers every `accept`; the code does it for CAP001 and CAP002 only (crates/grimble-bind/src/caps.rs:5801). In a study of real projects half of all suppressed warnings hid nothing.

- [ ] CAP009 fires for an unused `accept`, `exempt` or `link` of any rule, and EXC013 is an Error for exceptions in code
- [ ] It stays silent when the rule did not run or was Unresolved there: then nobody knows whether the line is needed

Scope: `crates/grimble-bind/**`, `crates/gob-rules/**`, `crates/grimble-check/**`

**N45 - The last cuts: nine forms that a better one covers**<br>
5 points - [D45](01-decisions.md#d45) - needs N07, N33 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

Out: `-!>` and `handle`; `: open`, `closed`, `unknown`, `_`; `chain` with `route`, `call`, `store` and the planned PLAN030 to PLAN034; `impl`; `one_of`, `exclusive`; `alias`; `bound units_used`, `fan_in`, `fan_out`; the planned `taint`. The table in D45 names what to write instead.

- [ ] Each removed form is MDL000 with the new line
- [ ] `fmt` rewrites `-!>`, `handle` and `impl` by itself
- [ ] The examples in the pages use the new forms
- [ ] The rows of the removed rules are struck from grmb-rules.md 14 and 16

Scope: `crates/grimble-model/**`, `crates/grimble-bind/**`, `crates/grimble-check/**`, `docs/design/grimble/**`

**N46 - What code does in a browser needs a permission: `storage`, `page.listen`, `frame.allow`**<br>
5 points - [D46](01-decisions.md#d46) - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

`storage.write(area, key)`, `storage.read(area, key)`, `page.listen(event)`, `frame.allow(feature)` in the core list, not in a pack. HTML that is put in as raw text is `code.eval`. The row for `localStorage`, which only COH002 uses today (packs/core-effects/atoms.toml:602), becomes part of `storage.write`.

- [ ] The four lines of the TypeScript snippet in D46 are a fixture: three findings, one nothing
- [ ] A computed key, event or feature is Unresolved
- [ ] `claim shut { never web uses frame.allow; }` fails on an iframe with `allow="camera"`
- [ ] The web projects in the corpus are measured first; the ticket says how many lines a real front end needs

Scope: `packs/core-effects/**`, `crates/grimble-capabilities/**`, `crates/grimble-bind/**`, `docs/design/grimble/**`

**N47 - Pack rows for images and runbooks**<br>
5 points - [D47](01-decisions.md#d47), [D28](01-decisions.md#d28) - needs R21 - rules GUAR011, GUAR012 - parent `01MAFWTH0FNE3NX3XFQWAMZ1SC`

GUAR011: the image does not hold what the started code imports or calls. GUAR012: a runbook or a script names a command, a path or a unit that does not exist. Both come from audits (F18KDVY). GUAR010, the browser policy, is R65.

- [ ] Both rows fire on a copy of the audited case and are silent on a good file
- [ ] A file the reader does not understand is Unresolved

Scope: `packs/grimble-sysdesign/**`, `crates/grimble-ci/**`

## 3. Change

A title in quotes is the new one; without one the title stays. The text is the decision comment to post.

**R01 - `01M7EXWG7K34V5QK0JCWWEHDM8`** grimble-model: state sets on contract/entity with step-referenced transitions (SPEC 19 item 15) *(done)*<br>
New title: "`entity`, stage 2: the legal states, tied to the enum in the code"<br>
5 points - [D01](01-decisions.md#d01) - needs N09 - rules ENT003, ENT004, ENT005

States stand on `entity`, not on `contract` (a contract also travels in requests). Lines: `initial S by STEP.OUTCOME;`, `A -> B by STEP.OUTCOME;`, `final S, T;`. The walk along the paths is N11.

- [ ] `states "file::Enum" { }` parses and formats
- [ ] The enum and the table differ: ENT003; two entities may share one enum and must cover it together
- [ ] A state nobody reaches, a state with no way to a final one, a final state with a way out: ENT004
- [ ] A step that moves the thing with one outcome and leaves another of its outcomes out: ENT005 (not asked of the step that creates it)

**R02 - `01MA2YT3JP777WNZQ9W1ACG99Y`** platform stress addition keyed instances: keyed by / per for room and match style templates, F-03 *(done)*<br>
New title: "`per KEY` on idempotent, serialized, rate and ordering"<br>
5 points (was 3) - [D02](01-decisions.md#d02) - needs N09 - rules ENT010

Adopted, without `keyed by`: an entity has its `key`. KEY is an entity, an actor (each person), a `contract.field`, or a pair of these. `exclusive` becomes `serialized per KEY`. `limit` (N42) takes the same KEY. Without `per`: the whole request is the key, one at a time for everybody, the total rate.

- [ ] `idempotent per (booking.patient_id, slot)` parses; an unknown KEY is MDL006
- [ ] `exclusive` is MDL000 and points to `serialized per`
- [ ] The request does not carry the key field: ENT010

**R03 - `01M7ET180AEP11G148VAGD0PHX`** grimble: checked constructs for data model, state machine, deployment, risk, glossary; resolve bound NFR claims *(done)*<br>
New title: "grimble: stored data and life cycles (`entity`), measured limits"<br>
[D01](01-decisions.md#d01)

This review is the decomposition the ticket asks for. Data model and state machine: N09 to N15, R01, R02. Deployment: R21, as a pack. Measured limits: R11. Risk and glossary were refused earlier (language-v3-exploration.md:243). Close it when those are closed.

**R04 - `01MA2YT8G8MKXAAYQCQ7T0248H`** platform stress addition repeat until: loop and lifecycle construct, F-07 and F-14 *(done)*<br>
New title: "`repeat`: more of the same, beside `retry`"<br>
3 points - [D04](01-decisions.md#d04) - needs N05

Adopted as one word, no life-cycle construct (that is `entity`). `repeat [STEP] max N [within Q] else ...`: go on with the next one. `retry` means it failed, the same one again. The two sites in the stress model that abuse `retry` change when its branch is pushed.

- [ ] Both need `max`, `else` and an arm that leaves the loop (MDL027)
- [ ] `repeat` does not demand an idempotent step
- [ ] A fixture goes through several things of one kind with `repeat`, and `explain plan` prints it as a loop, not as a failure

**R05 - `01MA2YT4F28SV3BR6Z3224BNT8`** platform stress addition page permission: page only ACTOR so route and page access is visible to the model, F-04 *(done)*<br>
New title: "Who may: `only ACTOR` on steps and pages"<br>
5 points (was 3) - [D08](01-decisions.md#d08) - needs N06 - rules WHO001, WHO002, WHO003

Adopted, and never alone. On a step: `only support else forbidden enforced_by "guard";`, the outcome owes a test. On a page: `only support enforced_by "guard" verified_by "a refusal test";`. Whose thing it is comes with N15. This ticket brings `enforced_by "place"` for `only`; R07 brings it for rows and invariants, and lets it name a rule.

- [ ] On some path the last actor before it is somebody else: WHO001
- [ ] No guard named, or the step's code never calls it: WHO002
- [ ] A listed actor never gets there: WHO003

**R06 - `01M2Y1SS0R72ZC7F5PSP0BC04T`** WEBSEC authorization, business logic and LLM surface: admin routes without auth, front-end-only guards, IDOR/BOLA, mass assignment, RLS off, webhook signature and replay, payment idempotency, TOCTOU, resource limits, OWASP LLM Top 10 2025 (ASVS V4 V8, API Top 10, LLM Top 10) *(done)*<br>
[D08](01-decisions.md#d08)

Once R05 and N15 are in, read `only` and `owner` where a model has them: the guard named there is the one to look for in the handler, and `owner ... key FIELD` is the comparison to look for. The old WEBSEC401 to 407 ticket was closed with version 1; no rule with those ids exists on dev-next.

**R07 - `01MA2YT6CJ2CZZBMR5PS33HS5R`** platform stress addition policy enforced_by: tie a data-duty policy to the code that enforces it, F-15 *(done)*<br>
New title: "`enforced_by`: what stops the mistake"<br>
5 points (was 3) - [D09](01-decisions.md#d09) - needs N10, R05 - rules VMOD024

Adopted on requirement rows and invariants (on `only` it exists since R05), not on `policy`; a boundary keeps `via`. The object is a rule id or a place in code or a file. A rule counts as one piece of evidence of the kind `static`, a place never counts.

- [ ] The rule is off, has no examples, reads an empty table, reports Unresolved, or a live accept hides one of its findings: VMOD024
- [ ] Where the place is a guard, the step's code must go through it
- [ ] A row with only a place reads `enforced, not proved`

**R08 - `01M96BGW2BG0YA7XXF26YW8PKD`** Express grimble system requirements and the V-model in design/requirements.grmb *(done)*<br>
3 points - [D09](01-decisions.md#d09), [D10](01-decisions.md#d10) - needs R07, N18, R11

Use the new clauses on the eight rows without evidence in design/requirements.grmb: r_compat_1, r_herm_1, r_perf_1, r_plat_1, r_res_1, r_res_2, r_tool_1, r_tool_2. Six of them name their mechanism in a comment today.

- [ ] r_herm_1 is met by `claim grimble_has_no_network { ... satisfies r_herm_1; }`
- [ ] r_perf_1 is met by a measured bound
- [ ] r_res_1 and r_res_2 carry a dated `sorry` with a ticket
- [ ] No `///` line in the file says enforced by

**R09 - `01M968MR6X9AA18595CGM92SVF`** Decide: should grimble check evaluate project .grl rules and packs/ rules *(done)*<br>
New title: "A project rule that does not compile is Unresolved, not a warning"<br>
2 points - [D09](01-decisions.md#d09)

Decided: yes, `grimble check` runs a project's own rules, and it already does (crates/grimble-check/src/project_rules.rs). What is left: a file that does not compile is only a warning and its rules silently stop, which `enforced_by RULE` cannot allow.

- [ ] A rule file with an error gives one Unresolved finding that names the file and the line

**R10 - `01M9X0DP5W0RCTVJ91YFV38CSJ`** vmodel v2 slice 4: critical; derived and written, needs two kinds *(done)*<br>
New title: "`evidence 2 kinds`, derived and written"<br>
5 points (was 3) - [D12](01-decisions.md#d12) - needs N05

The word comes with N05. Kinds: example, property, fault, static, measured (only for `bound`). On a goal or a scenario it also keeps today's second meaning of `critical`: every ending owes its own test. On a requirement row the demand goes to what satisfies it directly (evidence-strength.md:157).

- [ ] Two example tests do not satisfy it
- [ ] A surviving mutant in the step's code cancels its example test; a missing or empty mutation report is Unresolved
- [ ] A benchmark on anything but a `bound` is refused

**R11 - `01M7EXXQ9DWCBRRZJBEBFYVT02`** grimble: decide bound claims with recorded measurements (G13,G14) *(done)*<br>
[D12](01-decisions.md#d12), [D20](01-decisions.md#d20)

This is the evidence kind `measured`. A load test against a stated limit counts here too; that answers the stress finding F-10, so its pack ticket folds in.

**R12 - `01MADZGZ7EYNRTHZTZS53R1R5B`** GRL v2 S3: model catalog relations (node, unit, artifact, flow, requirement, trace, evidence) *(done)*<br>
New title: "GRL v2 S3: the model catalog, generated from the word list"<br>
8 points (was 5) - [D13](01-decisions.md#d13) - needs R13, R01

Generated, curated and versioned. Add claims, boundaries, actors, steps, pages, entities with their states and moves, and trust levels. One order for labels and one for trust, the model's.

- [ ] A rule file states `catalog N`; a removed word names its replacement
- [ ] A test fails when a model word is neither mapped nor listed as `not for rules, because ...`
- [ ] `Confidential` is gone from the rule language

**R13 - `01MAEZ68SR66R01EFW0MKPGQP2`** Vocabulary registry and generated cheat sheet for grmb and GRL words *(done)*<br>
5 points - [D13](01-decisions.md#d13) - needs N05

The generated page exists (docs/reference/vocabulary.md) but lists only names. Each row also needs: its form, one line of meaning, the words it replaces, the rule field, the finding when it is broken and the one when it is not needed. Whether the rows stay in Rust tables or move to a data file is the implementer's choice.

- [ ] LANGUAGE.md, the MDL000 hints, `explain` and the one-page sheet are generated from the same rows
- [ ] One page with every word that exists is generated from them. 06-cheat-sheet.md is what it grows into: each later ticket adds its lines
- [ ] A test parses the example on that page, whatever stands in it by then
- [ ] The words of 01MAEZ6C0E0PH6FXSTVSG27CJX that still exist have rows
- [ ] A column `guesses` holds what people type first (03-evidence.md, section 3). Such a word is never accepted; the message for it names the right one (`renamed_word`, crates/grimble-model/src/keywords.rs:138, does this for old words)

**R14 - `01MADZGF0R19HXK50TC30DCPAM`** GRL v2 S1: forbid/require surface syntax with find/where sugar and pack migration *(done)*<br>
[D17](01-decisions.md#d17)

Decided: switch to the new surface in one step, without aliases. `unresolved when` joins the reserved words. `severity error` lines go.

- [ ] No shipped rule and no example uses the first surface
- [ ] The old forms are errors that print the new form

**R15 - `01MADZH1J3NCN4NEJT4YQPMRNQ`** GRL v2 S7: parity harness core and frob rules parity command *(done)*<br>
[D17](01-decisions.md#d17)

Decided: a new or changed native rule without a GRL form is an error (PARITY001). Old gaps stand in one list that may only get shorter, without dates: hundreds of dates expire together and get renewed in bulk. The 62 procedural rules say `none because=...` for good. The id PARITY001 is not in the code at d115f8a6a39 although S8 is closed.

- [ ] A new name in the list of old gaps is refused
- [ ] A rule taken off the list cannot come back

**R16 - `01MADYTMJ7RNB3BWW7R6XC3ENS`** Honor or remove GRL severity, must_measure and rollup headers *(done)*<br>
New title: "Remove the GRL headers severity, must_measure and rollup"<br>
3 points - [D17](01-decisions.md#d17)

Decided: remove. There are only two results, Error and Unresolved. The sentence `capped at Advisory` (grl-spec.md:578) goes too.

- [ ] `accept ... reason=budget` parks a rule that ran out of time, with `at=` and a date

**R17 - `01M9NNE5SKG5C7FYQZKXQQ2X31`** grimble: nodes cannot nest or inherit grants, so per-crate code-model nodes need duplicated cap grants *(done)*<br>
New title: "Doors: `offers ATOM via U` once, `may ATOM via U` at each caller"<br>
5 points (was 3) - [D19](01-decisions.md#d19) - needs N08

Decided: no nesting and no grouping block. The owner of the code says once what a function does; callers opt in by naming the function.

- [ ] A door declares every permission used behind it; a missing one is a finding
- [ ] A door names functions, never `**`, and adds to a declared `surface`
- [ ] `explain` and approvals show the door's effects at every caller
- [ ] The 34 rows under design/caps/ that say `reached through` are doors

**R18 - `01M9X0DV6F571SXG81GNY6546T`** grimble: step-level within DURATION with timeout outcome and retry arithmetic *(done)*<br>
New title: "One sum for time: every `within` the user waits for"<br>
5 points - [D20](01-decisions.md#d20), [D30](01-decisions.md#d30) - needs N05

Longest path of the goal's scenario: `within` of each of our steps, plus `taken within` of a queue flow on the path, once more for every allowed retry and restart. An actor's own step counts nothing. The `within` of a restart is the counting window, not time spent. The limit stands on the goal, so `bound ... from X to Y` is not needed.

- [ ] The example of distributed-stacks.md:162-175 fails its 2 s limit with 2.1 s
- [ ] A step without a number is Unresolved and named
- [ ] The message prints the sum line by line

**R19 - `01MA2YTM5609M43WDFHRBFF5XT`** best-practices gap: timeouts and deadlines: require a timeout/deadline on every outbound call and propagate the inbound deadline *(done)*<br>
[D21](01-decisions.md#d21)

The model half is N22 (a step that calls a `foreign` node needs a `timeout` outcome). What stays here is the code half: an outbound call without a timeout, and passing the deadline on.

**R20 - `01M7EXXPCQKCQ0Q0AYNKVQG4S8`** grimble-model: deprecated until= because= replaced_by on contract members/routes/variants, with removal rules *(done)*<br>
New title: "`deprecated until=DATE [replaced_by=REF] because=`"<br>
5 points - [D22](01-decisions.md#d22) - rules DEPR002, DEPR003, DEPR004

On contracts, steps, pages and nodes; members of a contract come later with the member diff. The users of today are pinned in the lock file.

- [ ] A new user: DEPR002
- [ ] The date has passed and somebody still uses it: DEPR003
- [ ] Nobody uses it: DEPR004, never said of a public `surface`

**R21 - `01M7EXWGM03FKWDJ0C297XDMHW`** grimble packs: deployment node kinds and attrs as a pack *(done)*<br>
New title: "Pack: compare deployment files with the model"<br>
5 points (was 3) - [D28](01-decisions.md#d28) - needs R18 - rules GUAR006, GUAR007, GUAR008, GUAR009

No node kinds and no words for deployment. The files named by `config` are read and compared. Percentages, replica counts, probes and regions stay in those files.

- [ ] GUAR006: the stop time is shorter than the longest `within`, retries included
- [ ] GUAR007: more than one copy, but a `shared` lock inside one process
- [ ] GUAR008: a deployment file no node names
- [ ] GUAR009: a setting the code reads and no deployment file sets

**R22 - `01MA2YTVTPRYWJ4VDQFXJF7T20`** best-practices gap: flag and config lifecycle: a flag or config key declares owner, default and expiry *(done)*<br>
New title: "Feature flags end: print the finished `accept` line"<br>
2 points (was 5) - [D28](01-decisions.md#d28)

No flag item. `accept CAP001 on NODE for flag.read("name") at "..." owner= until= because=` is the flag: at most 90 days, and the third renewal is EXC020. A switch that stays is `may flag.read("name") because=`. A flag whose two sides matter is a step with the outcomes `on` and `off`.

- [ ] The CAP001 message for `flag.read` prints both finished lines
- [ ] A page in the tutorial shows the three cases

**R23 - `01MADZH0DDF0C730P6CCEQCNSF`** GRL v2 S5: regular-path closure atom with within and AVOIDING *(done)*<br>
[D15](01-decisions.md#d15) - needs R12

Decided: REACHES also walks the edges of the model: `depends`, `flows`, and `move` from one state of a thing to the next. It does not walk a home-made two-place `let` until that is measured.

- [ ] `a REACHES b VIA depends+ AVOIDING q: Node where q.kind = "queue"` works on nodes
- [ ] `d REACHES r VIA move+ AVOIDING f: State where f.name = "failed"` works on the states of an entity (rule BANK002 in 04-worked-example.grl)
- [ ] A two-place `let` after VIA is a compile error that says why

**R24 - `01MADYTK8PXCMRECGB0WGDSH79`** Extend GRL side relations to quantifiers and add model tables *(done)*<br>
New title: "GRL: side relations inside no, some and count"<br>
3 points (was 5) - [D13](01-decisions.md#d13)

The model tables of this ticket are the same work as S3 (R12). Keep only the first half here.

**R25 - `01MA2YTT0BKRGHGB5TK9CDQE58`** best-practices gap: observability claims: a node can claim logs, metrics or traces and the check verifies the emission exists *(done)*<br>
New title: "An alert reads a metric that some code really emits"<br>
3 points (was 5) - [D25](01-decisions.md#d25) - needs N23 - rules MON004

Narrowed. No claim about logs, metrics or traces in the language. What helps: the alert named in `monitored_by` reads a metric, and the code emits it.

- [ ] MON004: no code emits the metric the alert reads; Unresolved when the name is built at run time

**R26 - `01MADZH77RHZE02XRVRXHP31H9`** GRL v2 S17: spec rewrite and v1 to v2 migration guide *(done)*<br>
[D13](01-decisions.md#d13), [D14](01-decisions.md#d14), [D15](01-decisions.md#d15), [D16](01-decisions.md#d16), [D17](01-decisions.md#d17)

Take the rulings of section D into the rewrite; N03 has already repaired the contradictions.

**R27 - `01MAJ03CS6HNK6JBC1NFRGBDSB`** Decide the open rows of LANGUAGE.md and record each ruling (tracking) *(done)*<br>
[D05](01-decisions.md#d05), [D10](01-decisions.md#d10), [D13](01-decisions.md#d13), [D24](01-decisions.md#d24)

Rulings for the open rows. `dimension`: cut, pack data. taint: cut (D36). `offers`: `offers retention <= Q` only; `config`: adopted; `needs`: out, spell it `expects` if it returns. `always`: deleted. `-!>`: goes, `=>` says the same (D45). Reach levels: five, as in evidence-strength.md:45. `exempt RULE on ITEM`: adopted, and built already (crates/grimble-model/src/check.rs:3203), although LANGUAGE.md:139 and :235 call it open and planned. `assumed RULE reason=`: no, `accept` is the one form. `for atomic`, `for within`, `for compensate`: gone, write the evidence on the clause (`idempotent verified_by ...`). `at`: a bare word everywhere (R29). A sanitizer inside one node: no, a boundary is the one form. A written list after `via`: yes (N06). Approval class `boundary`: yes, tier review. `forbid ... except`: gone. PLAN063 is `plan-keyword-refuted`. CLAIM006 is free again.

- [ ] LANGUAGE.md has no row marked open

**R28 - `01MAJ03DGQKXD7P366HR2B1VQR`** Refresh LANGUAGE.md and language-v2.md section 11 to the code: L9, L10, double, defer, clearance are built *(done)*<br>

Do it together with N02: both edit the same rows of LANGUAGE.md.

**R29 - `01M9ZY0Y7WWNGPVM6HQFPERYX5`** grimble: `at` is a bare keyword in may/forbid but `at=` in accept/exempt; unify on one spelling (LANGUAGE.md 7.1) *(done)*<br>
New title: "`at "place"` is a bare word everywhere"<br>
2 points (was 3) - [D31](01-decisions.md#d31) - needs N05

Decided: `at "file::symbol"` without `=`, as in grants. Fields with `=` are plain data (owner, until, because); `at` selects a place, like `via`.

- [ ] `at=` is MDL000 and prints the line without `=`

**R30 - `01M6D2TV9TYGNJD65M0SF024AX`** grimble spec: decide surface syntax for stateful and idempotent (PLAN016 slot); reconcile AMB severity table *(done)*<br>
2 points (was 3) - [D01](01-decisions.md#d01), [D02](01-decisions.md#d02)

`stateful` is answered by `entity`, `idempotent` by `idempotent per KEY`. Keep only the severity table of the AMB rules.

**R31 - `01MA2YSX9H95CRRS2H5TRB622R`** Owner decision: platform stress test section 9 decisions and which language additions to adopt *(done)*<br>
[D01](01-decisions.md#d01), [D04](01-decisions.md#d04), [D06](01-decisions.md#d06), [D07](01-decisions.md#d07), [D08](01-decisions.md#d08), [D09](01-decisions.md#d09)

Post the answers of section 5 of 02-tickets.md. They cover every addition ticket. Of the nine questions only D6 is about the language. The other eight are product questions about Codeville that no language ticket waits for: only the owner can answer them.

**R32 - `01M7EXWFYP0KVRKXQSK3FM24H2`** grimble spec: lifecycle coverage section in SPEC 1 (covered | attr-only | out of scope per artifact) *(done)*<br>

The table of development steps in 05-cohesion.md section 4 is the content: covered, in a pack, or left out on purpose with the reason.

**R33 - `01MA2YT9KFH96PP4YRGRE64WQS`** platform stress addition pack for stream ordering and fan-out, F-02 *(done)*<br>
[D02](01-decisions.md#d02)

Not now. `ordering per KEY` (R02) covers one half. Look again when a real system needs fan-out.

**R34 - `01MA2YTAEVKB7HVCMAZ7BA7S5E`** platform stress addition pack for priority and long-lived queue items with SLAs, F-06 *(done)*<br>
New title: "Pack: `priority` on queues"<br>
2 points (was 3) - [D01](01-decisions.md#d01), [D25](01-decisions.md#d25)

An item that waits for hours is an entity with a state, and `nothing waits longer than 4 h` is an invariant with `monitored_by`. Only the priority is left for a pack.

**R35 - `01MA2YTB9727QRTKK75QR9QEAD`** platform stress addition pack for minor-data label, consent, age gating and retention, F-15 *(done)*<br>
[D23](01-decisions.md#d23)

Not now, and no change to the language: the label chain stays, an age class is an outcome of a step, consent is a state of an entity.

**R36 - `01M8MA31S70J775D55WPA62F5F`** grimble: misspelt ceiling is a warning; why prints only allowed; extend widens a node; spec/binary id collisions *(done)*<br>
[D05](01-decisions.md#d05)

The parts about `ceiling` go away with N08. The others stay.

**R37 - `01M8MYEDSWEA0MMFZ5TAHSEB1X`** grimble language surface hardening: audit 16 F6-F13 (host patterns, ceiling levels, hidden text, suggested grants) *(done)*<br>
[D05](01-decisions.md#d05)

The part about ceiling levels goes away with N08. The others stay.

**R38 - `01MAEZ6AQG13BEXVSP0YMH3XW7`** frob explain WORD for language and GRL vocabulary *(done)*<br>
[D13](01-decisions.md#d13) - needs R13

It reads the rows of R13, so it also prints the form, the one line of meaning and the word it replaced.

- [ ] `frob explain grimble` prints the one-page sheet, `frob explain grl` the same for the rule language

**R39 - `01M8MZAR4WPWDNWAH895T4DJ3Q`** grimble: reconcile spec and binary (colliding rule ids CAP006, MDL020-022; forbid, named slots, grimble 3 do not parse) (audit-16 F12) *(done)*<br>
[D05](01-decisions.md#d05), [D24](01-decisions.md#d24)

`forbid` in a model is gone for good (07-repairs.md, rows 1 and 2) and CLAIM006 is free again (row 10). The ids this review adds are in section 7 of 02-tickets.md; none of them is used in code, packs or rule pages at d115f8a6a39.

**R40 - `01M7EXV0XPHS7T0P2N7DB4NZH3`** grimble: one 'file not there yet' rule for verified_by, ref and shape (SPEC 8.3)<br>
New title: "`planned` before any place that is not there yet; a place without the word that leads nowhere is an error"<br>
5 points (was 2) - [D41](01-decisions.md#d41)

Decided. One mark for every quoted place, with the keys of `sorry`. For a proof that is owed, `verified_by sorry` stays the word. `delivers` (work-truth.md:43) stays for things that are no place: a rule, a verb, a pack.

- [ ] `planned "place"` parses after ui, api, cli, handler, topic, job, shape, via, enforced_by, states, monitored_by, by and unit; after `verified_by` the message offers `verified_by sorry`
- [ ] It is listed and counted with what is owed, and a release stops at it
- [ ] A place without the word that leads nowhere is an Error in every slot, test files included
- [ ] The place exists, and for a step or a page is reached: WORK002, take the word out

**R41 - `01M9Q4NRH1HZ6H752BHTZMSBD0`** grimble: partially binding a .grmb file raises SYS015 and full binding turns ~207 SYS016 into errors; need a middle state (lithos)<br>
New title: "Half a model gives one line, not 207"<br>
3 points - [D41](01-decisions.md#d41) - needs R40

Decided: a check that needs code which is not there yet is not judged. It appears once, under the planned place, with a count.

- [ ] A file with half of its places marked `planned` gives one owed line for each planned place, and SYS015 and SYS016 speak only about the rest

**R42 - `01MA2NMNAXCMQZWG1SRVPPDZA7`** grimble: flag a stale sorry (a sorry on a step that now has evidence or impl)<br>
[D41](01-decisions.md#d41), [D44](01-decisions.md#d44)

Decided: yes, an Error. It is the same idea as WORK002 (built, but still called planned) and CAP009 (an exception that nothing needs): what is over takes its line out.

**R43 - `01M7EXXP5JKPMV1M017ST0KS1S`** grimble: manifest adapters so OpenAPI/protobuf/GraphQL/CUE can be a contract shape unit<br>
New title: "A piece of a schema file can be a `shape`: OpenAPI first, then protobuf"<br>
[D41](01-decisions.md#d41)

Decided: `shape "api/openapi.yaml::components.schemas.Refund";`. This is where a design describes data before there is code; the model gets no typed fields. It does not wait for the member diff. GraphQL and CUE wait until somebody needs them.

- [ ] A field of the schema works as `key`, as `owner ... key`, and with a label of its own (D36)

**R44 - `01M7EXVM2KPYZPY7AACEJ315VZ`** grimble fmt: preserve sorry because=/owner=/until= grammar (SPEC 11.1 debt_key)<br>
[D41](01-decisions.md#d41)

Do it together with R40: `planned` takes the same keys as `sorry`.

**R45 - `01M97F8Z0QZCRJJGJNA88MA93C`** grimble: a manual realization for steps that are a human's own work (PLAN004/PLAN007 force a kind and an affordance)<br>
New title: "`by_hand "rules/**"`: a step in which a person edits a file that the program reads"<br>
3 points (was 2) - [D42](01-decisions.md#d42) - rules PLAN048

Decided, for files only. What the program does not read (a phone call, a talk) ends the chain, and what comes next is a goal of its own.

- [ ] Stands in a step of a person or another system, where `ui` would stand; next to `ui`, `cli` or `api` it is refused
- [ ] No file matches: the usual Error for an empty place
- [ ] PLAN048: no later step of the scenario reads such a file; the message says so in full. A path put together at run time is Unresolved

**R46 - `01M977NJDAFTXJSX50XN396TH0`** Use-case model: model the human edit steps (fix a model error, pick a colour, re-ack after an edit) once grimble can bind a human step without code<br>
[D42](01-decisions.md#d42) - needs R45

Write them with `by_hand` as soon as R45 is in. `re-ack after an edit` is a command, so it is a normal `cli` step.

**R47 - `01MA00J46P27CZFGG6ACMZFVQ3`** never ATOM claim fails closed on an unresolved call edge in scope unless resolved, candidate-bounded or site-vouched by accept (unknown-callee B12/B13, owner decision A)<br>
New title: "`never N uses A` means everything that runs; `never N itself uses A` means its own code"<br>
5 points (was 3) - [D43](01-decisions.md#d43) - needs N08, R48

Decided. The plain sentence fails when somebody the tool can see hands in a function that does A. It is Unresolved when a creator cannot be seen. A `callback ... bound ...` line (callback-bounds.md) or `itself` answers that. The ten questions of unknown-callee.md 9 are answered in 09-open-questions.md.

- [ ] The Python snippet of D43: `quiet` is broken and the message names the line in `api`; `own` holds
- [ ] Where an assumption stands in the chain, the claim prints `holds, assuming ...`
- [ ] Code built at run time and native code from outside cannot be vouched for, in tests neither

**R48 - `01MAF12W4E5QVJFZXDY7Z3BNBX`** Narrow opaque-value effects by typing callees (callback bounds or typed closures) so the node-level opaque-value accepts can go<br>
New title: "A function value belongs to the node that wrote it"<br>
5 points - [D43](01-decisions.md#d43)

Decided: the permission is asked of the node in whose files the function was written. callback-bounds.md:26 charges the caller today; that changes. This closes the 234 functions with an unknown function value without typing any callee.

- [ ] The accepts with a pattern for opaque values under design/ go, and none comes back
- [ ] A function that nobody can see being written stays Unresolved, once, at the place where it is called

**R49 - `01MAD6TG64XDB8QZ25EHH3WNMF`** SYS013: decide function-value calls with the CAP literal and argument-flow analysis<br>
[D43](01-decisions.md#d43) - needs R48

Decided with R48: SYS013 uses the same answer, the node that wrote the function.

**R50 - `01MAF60DWFK002AVR9411QE91E`** Audit all accepts toward zero and gate far-future or ticketless accepts<br>
New title: "Every exception covers one place and ends"<br>
8 points - [D44](01-decisions.md#d44) - needs R48

Decided: `at "FILE::NAME"` without a pattern, or `on ITEM`; a date at most 90 days away, or a ticket. A backlog goes into the `baseline`, which never gains a key. A reason that waits for something names that thing as its ticket.

- [ ] A pattern after `at` is refused, and the message offers the names it covers today, or the baseline
- [ ] The 13 accepts with a pattern under design/ are gone
- [ ] `check` prints how many exceptions there are and how many nobody has reviewed

**R51 - `01MA2YV62EQHM2H23TNNRV29QY`** best-practices: 58 of 70 accept lines in design/model.grmb are name-match false positives: re-vet and prune them, and make accept match on a precise site<br>
[D44](01-decisions.md#d44)

The precise place is R50. What stays here is the re-vetting: false matches of a detector are repaired in the detector, not accepted.

**R52 - `01M9X5T9B32JJ8CWEFWAHSKHVB`** grimble: accept owner must resolve to a principal recorded in the approval ledger<br>
[D44](01-decisions.md#d44)

Decided: `owner=` is who has to act. Where the approvals file lists people it must be one of them; without that file any name will do. Who wrote the line comes from git (this settles 1EM9WA3).

**R53 - `01M1T07NW17AMRFCRYHD2KJ3PP`** waiver debt: follow_up waivers ticket-scoped, milestone budget<br>
New title: "Nothing that the model names can be waived as "not wired yet""<br>
2 points (was 3) - [D32](01-decisions.md#d32), [D44](01-decisions.md#d44) - needs N32

The case behind it, an unused sign-in system under a waiver, is answered: PLAN046 takes no `accept`, `planned` is counted as owed, and a release stops at it. No budget per milestone: a number that may be used up gets used up.

- [ ] The lint for unused code (WIRE001) says in its message when the same place stands in the model

**R54 - `01MA2YTNZ8A85VNWSJWBYW0YTJ`** best-practices gap: reach analysis default-on for critical goals and flows<br>
New title: "The table of reach levels counts for everybody; the switch `[grimble] reach` goes"<br>
3 points (was 5) - [D33](01-decisions.md#d33) - needs R55

Decided: on for everybody, not only for critical goals. Each row counts from the day its reader has passed its collection of false alarms. Until then one line says what was not looked at.

- [ ] A model without any setting gets VMOD018 for each row that is ready
- [ ] The key `[grimble] reach` is refused and the message says it is no longer needed

**R55 - `01M9X0DQAW4HENKNPCQ3R8B4VP`** vmodel v2 slice 6: static reach levels (component/subsystem/system)<br>
[D33](01-decisions.md#d33)

Decided: these rows are for everybody (R54). A test that comes in through HTTP, a started command, a message or a page counts as what it is, no longer as "reaches nothing" (reach-rules.md:11-15).

**R56 - `01M9X0DQPYC4YRAM9JJNC4TF7Q`** vmodel v2 slice 6b: narrow via-children to requirements, dogfood frob and lithos first, ships off<br>
[D33](01-decisions.md#d33)

No `ships off`: try it on frob and lithos first, then it is on for everybody.

**R57 - `01M9X0DW8AKN5YK27C97NNQ0GC`** grimble: acceptance level drives the actor entry affordance vs e2e (decide and implement)<br>
New title: "The test on the end of a scenario comes in where its first step comes in"<br>
5 points - [D33](01-decisions.md#d33) - needs R55, N31

Decided. A test on the outcome of a step may call the function. A test on `end ok` uses the real entrance of the first step.

- [ ] `api`: an app that the test puts together itself does not count, the app of the program does
- [ ] `ui`: a page opened by its route; `topic`: a message; a timer: the scheduled function
- [ ] `cli`: at least one test for each command starts the installed command, the others may use the framework's runner
- [ ] The case SIT-012 of F18KDVY is a fixture

**R58 - `01M9X0DWNQS7BMW42QX50SDGW9`** grimble: test-level false-accept guards (data flow between ends, mock-below-target, assertion derived from result)<br>
[D33](01-decisions.md#d33), [D38](01-decisions.md#d38) - needs N31, N39

Two more reasons for VMOD018 belong here. `prepared-by-dead-code`: the test changes something with a function that the running program never calls. `clock-not-moved`: the outcome is only possible after some time, and the test neither moves the clock nor inserts an old row.

- [ ] The Python snippet of D33 is a fixture for the first, the hold of D38 for the second. (The lockout case PRGDJ7B H3-1 belongs to N42: its counter was raised by other routes, so this rule alone would miss it)
- [ ] Rows that a test inserts directly stay allowed and are printed as `seed: inserted`

**R59 - `01M6MBN9Y0D4V2Y9Z3MNXBH4DH`** grimble: frob:tests binding visible to CLAIM003 (second half of F90AJQS; needs a spec for intended behaviour first)<br>
[D33](01-decisions.md#d33)

Decided: no. What proves a sentence of the model stands in the model, after `verified_by`. A `frob:tests` comment ties a test to code. The message of CLAIM003 may name such a test as a candidate.

**R60 - `01M9XFK69W4W5NDB2EY7MM2FDD`** Derived link edges: framework port adapters so critical claims across a link need no accept VMOD022 (links decision 5B)<br>
[D32](01-decisions.md#d32)

The same tables also say where a program can be entered. N31 needs that for routes and subscriptions, so do that half first.

**R61 - `01M1T07NY3PGV7RMDFK2RH1A9P`** frob:mirror: cross-language literal-constant equality directive<br>
New title: "One fact in two places: `shape "a", "b"` must be the same in both"<br>
5 points (was 3) - [D35](01-decisions.md#d35) - needs N36 - rules FLOW022, FLOW023

Decided: in the model, not as a comment in both files. The contract names both places. A value in a server configuration is GUAR010 (R65).

- [ ] FLOW022: a constant, an enum or a record differs; the message shows both
- [ ] FLOW023: one place is generated from the other or imports it: take it out
- [ ] Names are compared as they are sent; camelCase is not guessed
- [ ] The case X0QQ0NM H4-5 is a fixture

**R62 - `01MA2YTRYMHJFPM3V93JFZK3SW`** best-practices gap: bounded queues: a queue or channel without a declared bound and overflow policy is a finding<br>
New title: "Lint: a queue in memory without a limit"<br>
2 points (was 5) - [D47](01-decisions.md#d47), [D30](01-decisions.md#d30)

Decided: the model asks for no size. Waiting too long is `taken within`, being full is an outcome of the step that writes. What stays is a lint on code.

- [ ] `unbounded_channel()`, `asyncio.Queue()` and `new Array` used as a queue between tasks are named, with the bounded form

**R63 - `01M9X5TC6JSB06BR7JPJENQFNB`** grimble: remove or give a rule to ten reserved words nothing reads (when, surface, fanout, condition, growth, utilization, refines, allocates, blocked_by, transport)<br>
[D45](01-decisions.md#d45), [D24](01-decisions.md#d24)

Eight of the ten are gone already (keywords.rs). `when` goes with N07. `surface` stays: SYS014 reads it, and for a library it is where a program starts (D32). Close this one together with N07.

**R64 - `01M4FGZ7AH5DNBRQ0BMK257DSA`** Decide data categories (carries), secret and resource kinds, and calendar durations<br>
[D36](01-decisions.md#d36), [D38](01-decisions.md#d38), [D47](01-decisions.md#d47)

Decided. (1) What kind of data something is stands on the contract and its fields, as a label. (2) `secret` and `resource` are no node kinds: a secret is a field, a resource is a node. (3) No months and years: `unit y = 365 d;` where a team wants the word. A duty to keep is a pair of states.

**R65 - `01M1WJMD4X9V1J73F33REPG8H8`** strata: connect a browser node's declared media/fetch capability grants to the CSP/edge policy that permits or denies them at runtime<br>
New title: "Pack: the browser policy of the edge server against the model"<br>
3 points - [D47](01-decisions.md#d47), [D46](01-decisions.md#d46) - needs N46, R21 - rules GUAR010

Decided: a row in the pack that compares files with the model. GUAR010: the policy or the proxy does not let through what the model needs, or lets through more. Needed are the paths of the routes behind the `api` places, the hosts in `net.connect` and the features in `frame.allow`.

- [ ] A Caddyfile and a `Content-Security-Policy` header in code are read
- [ ] The outage of KQSJFAK item 7 is a fixture

**R66 - `01M1T07NY10YD7MRB7SSYSK2BD`** frob:claim directive (or frob:doc guidance) for cross-file comment assertions<br>
New title: "Pack: a word of promise in a comment needs its line in the model"<br>
3 points - [D47](01-decisions.md#d47)

Decided: no new directive. A closed list of words (`atomic`, `idempotent`, `never fails`, `in one transaction`, ...), and only for functions that a step or an invariant names. Everywhere else such a rule cries wolf.

- [ ] `in one transaction` in the comment of a step's function without `atomic` on the step is reported, and the message offers the line
- [ ] It is a hint, never an Error: words are a guess (rule AD-2 of adoption.md)

**R67 - `01M1T07NVV8B17507N24GRPKRR`** TAINT-IDENT001: store-read value used as identifier<br>
New title: "Pack: the name of a table or column in a query comes from the code, not from data"<br>
[D47](01-decisions.md#d47), [D36](01-decisions.md#d36)

Decided: no following of values for this. A row beside SQL101 to SQL104: a name in the text of a query is a constant or is checked against a closed list, whoever supplied it.

**R68 - `01MA2YTTWXDVJKPHCMCPKR45Q9`** best-practices gap: compensation and atomicity: multi-step flows declare compensation or atomicity and the check verifies it<br>
New title: "`atomic` and `compensate` owe a test in which something fails"<br>
3 points (was 5) - [D21](01-decisions.md#d21), [D12](01-decisions.md#d12) - needs R10

Decided. Undoing is N22, the order of states is the table of the entity. What is left: a step that says `atomic` or has a `compensate` needs evidence of the kind `fault`.

- [ ] A test that only shows the good way does not count for `atomic`

**R69 - `01MA2YTN2G422NYZD1FHQQGZ4M`** best-practices gap: concurrency: wire race.rs into grimble check so shared mutable state without a declared discipline is flagged<br>
[D02](01-decisions.md#d02), [D03](01-decisions.md#d03)

Yes, wire it in. `shared` is about the lock and nothing else (D03, D39); two steps on one stored thing are RACE009 (N13).

**R70 - `01M9BEN22FHJ530YPH20Z2H4QJ`** grimble: implement or retire the planned PLAN rules (PLAN017-PLAN059, PLAN099) named in grmb-rules.md 16<br>
[D34](01-decisions.md#d34), [D45](01-decisions.md#d45)

Triage. Build PLAN011: a failure of a call that no outcome stands for (it reads the lines of N33). PLAN057 is N32. Retire PLAN021 and PLAN040. PLAN022 and PLAN052 are a job of the drift lock. PLAN030 to PLAN034 fall with `chain`. PLAN050 and PLAN051 are gone already (step-properties.md:375). PLAN056 and PLAN058 retire: every outcome owes its own test anyway.

**R71 - `01M6D467NH7CZCG42Z5ZGWF0B3`** grimble-model: PLAN021, PLAN022, PLAN052 lock and ratchet rules<br>
[D45](01-decisions.md#d45)

PLAN021 retires. PLAN022 and PLAN052 are the same question as the drift lock (drift-lock-v2.md): one mechanism, there.

**R72 - `01M6D467WZHQJNATQBHTZ11GQA`** grimble-model: PLAN050..PLAN058 verification and evidence rules<br>
[D32](01-decisions.md#d32) - needs N32

PLAN057 is N32, limited to ways in and switched on. The others retire, see R70. Close it when N32 is closed.

**R73 - `01M9BEN2YM5EZ46XPW95QC7VMG`** gob-rules: implement or retire the planned EXC rules (EXC002-EXC013, EXC015) and TIME003, SYS014, VMOD003-VMOD005, PACK010 named in design docs<br>
[D44](01-decisions.md#d44)

Triage. Build EXC002, EXC008 and EXC013 (N44; an Error). EXC003, EXC007 and EXC015 become checks on any `ticket=`. EXC014 is any dated exception in code. Retire EXC004 and EXC011, and EXC009: an exception with a pattern can no longer be written. EXC006, EXC010 and EXC012 are retired already. SYS014 is built.

**R74 - `01MA2PV3SK8MQZ4YKG9N9YHNBZ`** language-v2 L6: Claims<br>
[D05](01-decisions.md#d05), [D06](01-decisions.md#d06), [D43](01-decisions.md#d43) - needs N08

The claims of this slice take the new sentences: `never SUBJECT uses ATOM` (N08), `only after` and `leads to` (N16), `itself` (R47). `except` in a claim goes: a permission says who may.

**R75 - `01M9X0E2WM4V5SXFT6EGSRS9N2`** grimble: distributed-stack expressivity (docs/design/grimble/distributed-stacks.md): typed store/channel guarantees, consistency, residency, delivery semantics<br>
[D02](01-decisions.md#d02), [D24](01-decisions.md#d24), [D28](01-decisions.md#d28)

What is left of it: `offers` on stores and channels, `expects ordering per KEY` on the step that relies on it (07-repairs.md: `needs` is gone), and the comparison with files (R21). `dimension` and `always` are cut.

**R76 - `01M7EXW63RFTEY227CN0DAXBQ8`** grimble-bind: let a store node bind code (SYS004 on an api -> db flow)<br>
[D01](01-decisions.md#d01)

Decided: yes, a store owns its schema and its migrations (`owns "migrations/**"`), and SYS004 is not raised for it. It is not a writer of its entities.

**R77 - `01M1T07NW0RWWC17B7TY6SCDZ6`** route/guard inventory: CSRF, confirm-gate and pagination axes<br>
New title: "Pack: a route that changes something and is called from a browser has a guard against forged requests"<br>
3 points - [D32](01-decisions.md#d32), [D40](01-decisions.md#d40) - needs N31

The list of routes is N31, and that none is missing in the model is PLAN057 (N32). What is left is one row in the web pack. Confirmation dialogs and paging are no rules.

- [ ] The routes without a guard in BSGQXJJ item 7 are a fixture

**R78 - `01MA2YSA6PYY0V0R1XPFAEP0MK`** Work truth and authoring surface: W1-W11, A1-A9 and feedback sinks F1-F7<br>
[D48](01-decisions.md#d48)

Decided. What changes in its slices. W3: `ticket`, `after`, `size` and `lane` leave the row (N48). W8: `--from-item` sets title and `implements`; points and order are given with the ticket. W9 and A2: the `sorry` line of N48, and `frob owner` lists it. W11 and A4: no items `audit` and `finding`. An audit is a page with a table, and each row names its ticket or says "rejected, because". WORK021, WORK030, WORK032 and WORK033 fall; WORK031 checks that table. The checks between ledger and commits (WORK010 to WORK013) need no word in the model and stay as they are.

**R79 - `01MAH5QFR9VXQYX4D7KJJ9WAQ3`** work-truth W1b: ticket doctor --plan FILE reports WORK012, an open ticket whose plan item reads built<br>
[D48](01-decisions.md#d48) - needs N48

WORK012 looks for a `ticket` on the plan row (crates/frob/src/ticket/doctor_gate.rs:271). No row has one, so it cannot fire today. Take the tickets whose `implements` names the row.

- [ ] Fixture: an open ticket with `implements design:artifact/x` whose row reads built is WORK012

**R80 - `01MA2Z2FZ99803KCAQDP725CSA`** authoring surface A3: frob audit new --kind templates and page kind values<br>
New title: "authoring surface A3: `frob audit new --kind` writes a page from a template and its row in pages.toml"<br>
[D48](01-decisions.md#d48)

No `audit` item. The command makes a page under docs/audits with a table of recommendations (one column is the ticket) and its row in pages.toml with kind, date and commit. It no longer waits for W11.

- [ ] A recommendation that has neither a ticket nor "rejected, because" is WORK031

**R81 - `01MA2Z2K718SGQWVT4GPYGY7BT`** feedback sinks F3: frob triage --feedback ingests from all sinks, dedupes, creates or links tickets, watchers<br>
[D48](01-decisions.md#d48)

A record becomes a ticket directly, with no `finding` item in between. The record keeps the ids of its tickets, and its state is read from them.

**R82 - `01MA2Z2F0B514W1G0PHJFKW1EZ`** authoring surface A1: frob owner and frob next --owner list open Owner-decisions rows with age<br>
[D48](01-decisions.md#d48)

Stays: it reads the tables in the pages. When N48 is in, it also lists the `sorry` lines of the model by their `owner=`, with the ticket that holds the possible answers.

**R83 - `01MA2Z2H2AKG890MBH5D134KJD`** authoring surface A9: run the worked example for real on the backlog survey and root-cause report<br>
[D48](01-decisions.md#d48) - needs R80

The pilot writes a page with a table and no items. So it needs A3 (R80), and no longer A4.

**R84 - `01M9BEN2GGDA1J1PCPP2NZA6AE`** frob: implement or retire the planned PM rules (PM014, PM015, PM020-PM030, PM035, PM040-PM049) named in pm-and-releases.md 8<br>
[D33](01-decisions.md#d33), [D44](01-decisions.md#d44), [D48](01-decisions.md#d48)

Decided for the ids that join tickets and model; PM014 to PM035 belong to the ticket tool and are not judged here. PM040 and PM047 are built, and PM040 means something else than the table in grmb-rules.md 16.5 says (07-repairs.md, row 48). PM041, PM043 and PM046 retire: a row that changed is no mistake by itself, and what it breaks is reported as a missing proof; approval is asked for where a permission grows; work may start before its test exists. PM048 falls with `manual`. PM049 becomes a reason of VMOD018, `both-answers`: a test that passed and failed on the same code shows nothing until that is repaired.

- [ ] A test with one good and one bad run on the same commit does not count, and the finding names both runs

## 4. Close

| Ticket | Now | How | Reason to write |
|---|---|---|---|
| `01MA2YT2N4KRWRN72ZRY0EYEF0` | platform stress addition outage claim: under outage B: never uses (fail closed under ... | *done:* drop | Answered by `A only after B.o` (N16): the check has to come first on every path, outage or not. [D06](01-decisions.md#d06) |
| `01MA2YT5D9SMVSWBXP444SZECT` | platform stress addition goal satisfied by: a goal outcome typed so a blocked run can ... | *done:* drop | A goal outcome type was refused before. A blocked attack now ends in `end ok` of a `blocks` scenario (N17). [D07](01-decisions.md#d07) |
| `01MA2YT7GP3SX3VMY041VWJPWG` | platform stress addition bound ... from X to Y: a bound that names its endpoints, F-12 and ... | *done:* drop | The limit stands on the goal the user waits for, and the sum follows its path (R18). [D20](01-decisions.md#d20) |
| `01MA2YTC3V5AE4CYCWGZWHXP02` | platform stress addition pack for load evidence and scale claims, F-10 | *done:* duplicate of `01M7EXXQ9DWCBRRZJBEBFYVT02` | A load test is evidence of the kind `measured` for a limit. [D12](01-decisions.md#d12) |
| `01M7EXXQGDC1S0ZPNS8HG0XNR5` | grimble-model: decision entity with decides, chose over, because, verified_by, supersedes ... | *done:* drop | No decision item: a design row, a page with the reasons, and a claim that keeps it true. [D11](01-decisions.md#d11) |
| `01M7ETJP0P5SZZX19WEPW9YAYC` | grimble: decision entity with options, confirmation evidence, staleness | *done:* drop | Same decision. [D11](01-decisions.md#d11) |
| `01M7EXXQCYKFDT9N8JZN3VS486` | grimble: gate NAME owner= until= [kill_switch] expiring inventory and readiness pack ... | *done:* drop | No gate item: a flag is an `accept` that ends (R22). [D28](01-decisions.md#d28) |
| `01M7ETJNWH7G0FYKXWDB3CCX3H` | grimble: readiness pack and expiring feature gates | *done:* drop | Same decision. [D28](01-decisions.md#d28) |
| `01M7EXXPG8CQXC6D8NV8VSNPKZ` | grimble-model: attr deploy = atomic\|independent on a contract (G05) | *done:* drop | `ships with` on the node already says what goes out together. [D28](01-decisions.md#d28) |
| `01M7EXXQ63F32CYZQGTFAQA71N` | grimble-model: stage alpha\|beta\|stable\|deprecated and PLAN-STAGE graduation thresholds (G09) | *done:* drop | Stages were not asked for by any model. `deprecated` covers the one stage with consequences. Reopen with a real case. [D22](01-decisions.md#d22) |
| `01M1T07NY7WADPN0G6N1M6NZ7K` | state/transition construct: unreachable-exit lifecycle states | *done:* duplicate of `01M7EXWG7K34V5QK0JCWWEHDM8` | Written for version 1. [D01](01-decisions.md#d01) |
| `01M7ETJMX9QCJGGE7Z7JNHK669` | grimble: deprecated/until/replaced_by lifecycle on contracts | *done:* duplicate of `01M7EXXPCQKCQ0Q0AYNKVQG4S8` | Same work. [D22](01-decisions.md#d22) |
| `01M7ETJMH3MVYPK85M76ZD3259` | grimble: classify contract changes at member level by compat=; schema files as shape units | *done:* duplicate of `01M7EXXP1YXB5DY9WKF73E4B3S` | Same work; move its line about schema files as shapes into the original. |
| `01M7ETJNRDT9QGSMDDFJMWJ651` | grimble: decide bound claims from frob measurers | *done:* duplicate of `01M7EXXQ9DWCBRRZJBEBFYVT02` | Same work. [D12](01-decisions.md#d12) |
| `01MAEZ6CZXD7C1PCA4NSCP92X8` | Build the grmb link item | *done:* duplicate of `01MAJ03C38V4WJJQPXNN8GG3Y7` | Both build the link item. |
| `01MAEZ6C0E0PH6FXSTVSG27CJX` | Document the contextual grammar words and unrowed rules | *done:* duplicate of `01MAEZ68SR66R01EFW0MKPGQP2` | The rows are generated (R13); half of its words are gone. [D13](01-decisions.md#d13) |
| `01M7ETJN5NJV2TNRNZP3EFQH87` | grimble: page outcome rule, every non-ok step variant rendered by a ui waypoint | *done:* duplicate of `01M7EXXPQ3W64WFA1GGK3DCHRZ` | Same page outcome rule. |
| `01M7ETJN1DD3A4KTEYXAZN18GK` | grimble: contract impact NAME consumer usage map | *done:* duplicate of `01M7EXXPKR06QYTD7NJ5SDC9K4` | Same impact report. |
| `01M7ETJNFPNSE3GJ2V5QM53HZE` | grimble: scenario evidence must reach the entry waypoint | *done:* duplicate of `01M7EXXQ2KYZQS8WA1EKW1JD5F` | Same reach rule. |
| `01MA2Z0YTG7V531H6Q2FAG3PAR` | grimble-model fmt test fixture uses the retired 'ceiling LEVEL forbids' spelling | *done:* drop | Moot once N08 lands: `ceiling` is gone. [D05](01-decisions.md#d05) |
| `01MADZH6318A3GJQQ393GVDBC9` | GRL v2 S15: plan codegen for C0-C2 and compile-to-replace benchmark | close out, the work is done | The measurement it asks for exists (06-parity.md:138): 0.03x for the plan, 3.58x with building the model. No native rule is replaced. Look again if a shared model build changes the number. [D17](01-decisions.md#d17) |
| `01M3AXSD9CVW9D2MD43BSEV8PW` | GRAMMAR: node compute-shape axis (`lifecycle`, `schedule`, `image`, `sidecar_of`) | *done:* drop | Marked OWNER-OWNED; the owner gave this review the decision. No grammar for compute shape: the deployment files say it, R21 compares them. [D28](01-decisions.md#d28) |
| `01M3AXSDAQKCZWGY6XWJFZHKS8` | GRAMMAR: node operational axis (`drain`, `cert_expiry`, `health` closed vocabulary, ... | *done:* drop | Marked OWNER-OWNED, as above. Drain, health and scale live in deployment files (R21); limits get `monitored_by` (N23). [D25](01-decisions.md#d25), [D28](01-decisions.md#d28) |
| `01M7EXWG336G71CXW56E0NX9NP` | grimble-model: contract with inline typed fields and structural flow-end compare | drop | Decided against fields in the model: a second copy that drifts. Before there is code, the shape is a piece of a schema file (R43) or `planned` (R40). [D41](01-decisions.md#d41) |
| `01MAEZ6E11VCX1QR82NM0QX4ST` | Ranges and tolerances on bound | drop | No ranges and no `>=`. A duty to keep is a pair of states; a tolerance is the limit itself. [D47](01-decisions.md#d47), [D38](01-decisions.md#d38) |
| `01MA2PV8E3SNAFGB1Q95AF28J4` | language-v2 L11: Budgets | drop | `units_used` is `calls only`, `writers` is `only X writes`, counting callers is a rule with `count(...)`. [D45](01-decisions.md#d45), [D01](01-decisions.md#d01) |
| `01M7EXWGR5NHZKQFB545ZX9ZKC` | grimble packs: risk and glossary as packs of typed attrs | drop | A risk is a harm on the list of an adversary, with a scenario that blocks it. A word is explained in the `///` line of the thing it names. [D07](01-decisions.md#d07) |
| `01M9X5T8P0X9TDZ4WEX1EM9WA3` | grimble: accept/sorry authorship is tool-computed, never a free-text owner= | drop | Settled together with AHSKHVB (R52): `owner=` says who has to act, git says who wrote the line. [D44](01-decisions.md#d44) |
| `01M9X5TAAK8YNTMB6NKHEQMZ8Z` | grimble: accept breadth limit raises the approval tier | drop | No tiers for wide exceptions: one covers one place, and a backlog goes into the baseline. [D44](01-decisions.md#d44) |
| `01M9X5T9NHFE1S309ZRBQ3D4Q9` | grimble: accepts are per-site at by default; atom-wide accept is a louder higher approval ... | drop | One place is the rule now (R50); the tier for wide ones falls with them. [D44](01-decisions.md#d44) |
| `01M5N948YBKGMYR2A2JSVNY6BB` | Decide whether grants with no grimble.grants.toml should raise CAP005 | drop | No. Without an approvals file nothing waits for approval, and every run prints how many exceptions nobody reviewed. [D44](01-decisions.md#d44) |
| `01M9X5T90M5SXKWBM0RT7PFY3V` | grimble: approval required for agent-authored accept/sorry regardless of whether ... | drop | Same decision. [D44](01-decisions.md#d44) |
| `01M9ZY102VNEX2474DVFXVK2SD` | grimble: design and U-model notation writes unit(kind=function) with = inside parentheses; ... | drop | It is how pages draw the tree of the code model, not a form of the language. LANGUAGE.md:343 says so (07-repairs.md). |
| `01M6D467QZREM3DA0SY7HABQ01` | grimble-model: PLAN030..PLAN034 waypoint chain rules | drop | PLAN030 to PLAN034 fall with `chain`. [D45](01-decisions.md#d45) |
| `01M9VMPMT0J0A458H0S6KBBKFE` | vmodel: specify and test that a step verified_by without for covers all variants, with a ... | drop | The other way round: in a step with several outcomes every test names the ones it shows, and `for` is gone (N07). [D24](01-decisions.md#d24) |
| `01M9NKGJRJD3G44VRWWR384SRC` | grimble: flow producer/consumer bindings are checked for symbol existence only, not for a ... | drop | `producer` and `consumer` are gone. What a flow may touch is `calls only`, and N31 follows the calls. [D31](01-decisions.md#d31), [D32](01-decisions.md#d32) |
| `01MADYT7SWNW836KT6EVTF6C0Q` | Audit GRL expressivity and file follow-ups | close out, the work is done | This review is the audit: section D of 01-decisions.md. [D17](01-decisions.md#d17) |
| `01M6NZN0TMJWHA1Z3T75ZH9TDJ` | grimble-model: decide PLAN016 repeated path for handle-arm retries | drop | `handle` goes. A `retry` repeats the one step in front of its `=>`; the steps of an `include` count, as built. [D45](01-decisions.md#d45), [D04](01-decisions.md#d04) |
| `01M3AXSD8GJ5GX7CMF943DYKWJ` | GRAMMAR: cache `stampede_guard` and queue `partitions`+`keyed_by` | drop | Written for version 1 (`strata-core/`), marked OWNER-OWNED. Order per key is `ordering per KEY`; a guard against a cache stampede is a setting, for a pack. [D02](01-decisions.md#d02), [D28](01-decisions.md#d28) |
| `01M3AXSD8PA5T397SA3B0CBGCY` | GRAMMAR: `cell` deployment-partitioning declaration with `mode active_active\|active_passive` | drop | Version 1, as above. How a system is cut into cells stands in its deployment files. [D28](01-decisions.md#d28) |
| `01M3AXSDA3YQT0T9J3PNZTK1EQ` | GRAMMAR: flow `hedge after QUANTITY` for request hedging | drop | Version 1, as above. A request sent twice on purpose needs `idempotent per KEY`; when the second one goes out is a setting of the client. [D02](01-decisions.md#d02) |
| `01M3AXSD9QFDKZBDV1NX4J7K69` | GRAMMAR: module-level `owner STRING` declaration | drop | Version 1, as above. Who looks after code stands in CODEOWNERS; `owner` in an entity means whose thing it is. [D08](01-decisions.md#d08) |
| `01M3AXSD9WQ0QPZJ3E2G99DAXB` | GRAMMAR: store_prop scaling/data axis (`conflict`, `keyed_by`+`shards`, `consistency`, ... | drop | Version 1, as above. `offers` says what a store promises, with names from a pack; the settings are compared by a pack. [D24](01-decisions.md#d24), [D28](01-decisions.md#d28) |
| `01M7ETJNM5EZW925DVAHGEE3ZD` | grimble: stage alpha/beta/stable clause with graduation thresholds | drop | No stages, same decision as for 01M7EXXQ63F32CYZQGTFAQA71N. [D22](01-decisions.md#d22) |
| `01M1T07NZEDDE1G0AP41BKXXFD` | M-9: rate-limit invariant for unauthenticated PII-returning routes | drop | Answered by N42 (a limit on every way in) and N43 (who may). [D40](01-decisions.md#d40) |
| `01M1T07NVJHS386FV4MF4TDPXR` | frob:tests covers= failure-path binding | drop | No directive in comments. A failure is an outcome of the step or a line of its map, and both owe a test (N33, N34). Words of promise in comments are R66. [D34](01-decisions.md#d34), [D47](01-decisions.md#d47) |
| `01MA2YTR0NSRMCD0R630BKXP2W` | best-practices gap: data-ownership atoms: each datum has one owning node and writes ... | drop | An entity names who writes it, and everybody else is ENT001 (N09). [D01](01-decisions.md#d01) |
| `01MA2YTWT28B3NSNE720HTKJBN` | best-practices gap: graceful degradation: a critical dependency declares a degraded mode ... | drop | The language has it: `survives NODE` on a goal. Doing without a single call is a line of the step (N33). Both owe a test. [D34](01-decisions.md#d34) |
| `01M9XHHPGJRTKGX72CAA7GQ86V` | Pilot G2: taint with a code-sink set so hostile data never interpreted is one statement | drop | Stronger without following values: `never api uses code.eval, process.spawn(shell=true);` and the pack rules SQL101 to SQL104, SEC104, CI007. [D36](01-decisions.md#d36), [D47](01-decisions.md#d47) |
| `01MA5PCH52HN3QKZHKRTBKTV0T` | Design brief for slices L9 and L12 | close out, the work is done | docs/design/grimble/l9-l12.md is that brief. |

**Slices ticketed twice.** The first id carries the code (files under `crates/` name it), the second is the older slice ticket. Check the acceptance
criteria, close out the first, link the second as its duplicate. The older ones block each other, so look at those links first.
Two more are open although code carries their id: L5 `01MA2PV2Y2V9H62AHATBXQZN6Z` (9 files) and the rule language's S2 `01MADZGYMN8ZWVKEMBYS4K8FAA` (10 files).

| Slice | Has the code | Duplicate |
|---|---|---|
| W2 of work-truth | `01MA4C4TRWFJAX0SK67A8S2DC5` | `01MA2Z2D4RB9EQFHVVRQJ0VEV1` |
| W3 of work-truth (the first is closed already) | `01MA4K30RQS3DA18KHFX5Q859P` | `01MA2Z2E0XWKFEVYXMEH703BF4` |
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
| F-05 code written by users | a foreign node with `never uses net, fs.write`; the plain sentence counts what callers hand in | [D05](01-decisions.md#d05), [D43](01-decisions.md#d43) |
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
| F-N7 farming and gaming | `adversary`, and a `limit ... per customer` | [D07](01-decisions.md#d07), [D40](01-decisions.md#d40) |
| F-N8 the approval does not name what was approved | make the version the thing: its `key` is the digest of the content | [D01](01-decisions.md#d01) |
| F-N9, F-N10 outcomes by class of person, the enforcer as an actor | no change | - |
| Section 9, D6: take additions 1 to 4? | 1 yes, as an order claim. 2 no word needed (F-N2). 3 no. 4 yes, inside `entity` | [D01](01-decisions.md#d01), [D06](01-decisions.md#d06), [D07](01-decisions.md#d07) |

Questions D1 to D5 and D7 to D9 of its section 9 are about Codeville the product (sandbox technology, scripts in villages, what "unique" means, coins, child
safety). No language ticket needs them. They stay open for the owner.

## 6. Looked at and left alone

| Tickets | Why |
|---|---|
| `...X2VZ36V`, `...RJNCGVN` (idempotent) | fit D02 as they are |
| `...XPMYQ1T` (levels come from who wrote the row) | fits; for requirement rows `evidence-strength.md:45` holds (N18) |
| `...FKPF7ZV`, `...4VWD310`, `...36H5XDH`, `...0EM6VP1`, `...YSC7B5K` (slices of the V-model and of language v2) | fit; the level names are those of D10, the kinds of evidence those of D12 |
| `...8NR2Z71N`, `...3NH163QX` (read Terraform, Kubernetes) | feed R21 |
| `...JSVK34F` (breaking or not) | fits D26: the diff classifies, `compat=` says what was promised |
| `...4AEMHSN` (`double`) | the item is built (crates/grimble-model/tests/it/double.rs); the three reasons for refusing a test are left |
| `...2CDC8XS` (rules that exist on paper only) | fits D13: the generated page shows what is built |
| `...Z240BGT` (edits to the check settings) | the same table as N20: do them together |
| `...C9FK5ZW`, `...65VJBP7`, `...6ZBD4Y8`, `...GK2C4T9` (rule language) | fit D13 to D17; for `...6ZBD4Y8` there is one order of labels and one of trust, the model's |
| `...T2D1028`, `...HG03QJ7`, `...SMYHYYC` (show and apply fixes) | one job in three tickets: make the first the parent, or fold them |
| `...XXX2T72` (two approvers) | `dual` is built (crates/gob-lock/src/approval.rs:60); check what is left |
| `...EXZKF1W` (approval on goals) | already waits for the approval slices |
| `...WKG0SQ7` (epic: decide version 3) | this review is that decision; it can close when R31 does |
| the GRL port waves S10 to S16 | follow R12 and R15 |
| `01MA2YSS8B0SHHKATNAXNSAJAT` (docs of version 3) | its text says it waits for a decision; that decision is made, so it can start, after N02 |
| `01M7EXVMKCA66CSDE6H315STRP` (EBNF repair) | the EBNF half goes away with the generated grammar page (N05) |
| `...4XJ7A1M`, `...1XJXX6C`, `...V0XXTS9`, `...933RSP4`, `...XR1T9B7`, `...GG086CG`, `...Z37P7SD` | modelling with the language, no question about it. They get easier after wave 1 |
| `...GM3TPGT`, `...DBDATY2`, `...R68N0W4`, `...TMWW7HC` (tidying the design pages) | after N02 |
| `...82EHS7F`, `...374814W`, `...TDH9PBC` (work-truth W1, W5a, W4) | fit D48 as they are; code carries their ids, so check whether they can be closed |
| `...QE2CXTJ`, `...XCFMYQ7` (feedback: the record, the mailbox) | fit D48; a record is a file, not an item of the model |
| `...NJ6WT20` (accessibility tests) | another product (crunk); a scanner run is evidence of the kind `static` |
| `...5BEHX2T` (24 findings of a consumer) | not read: each needs its own look, and most are not about the language |

## 7. New rule ids

None of them is used in code, packs or rule pages at `d115f8a6a39`, except PLAN057 and PLAN060 to PLAN062, which are planned there with looser rules.

| Family | Ids | Ticket |
|---|---|---|
| stored things | ENT001, ENT002, ENT003, ENT004, ENT005, ENT006, ENT007, ENT008, ENT009, ENT010, ENT011 | N09, N11, N12, N39, R01, R02 |
| two at once | RACE009 | N13 |
| who may | WHO001, WHO002, WHO003, WHO004, WHO005 | N15, N43, R05 |
| order of steps | ORD001, ORD002 | N16 |
| hostile use | THR001, THR002 | N17 |
| data on the way | FLOW022, FLOW023, FLOW024, FLOW025, FLOW026 | N37, N42, R61 |
| claims | CLAIM007 | N08 |
| requirements and evidence | VMOD024, VMOD025 | N32, R07 |
| scenarios | PLAN046, PLAN047, PLAN048, PLAN057, PLAN060, PLAN061, PLAN062 | N22, N32, N34, R45 |
| alerts | MON001, MON002, MON003, MON004 | N23, N28, R25 |
| release pipeline | JOB001, JOB002 | N24, N28 |
| deployment files | GUAR006, GUAR007, GUAR008, GUAR009, GUAR010, GUAR011, GUAR012 | N47, R21, R65 |
| on the way out | DEPR002, DEPR003, DEPR004 | R20 |
| the rule language | GRL106, GRL107 | N21 |
