# Decisions

> **Status:** draft | **Owner:** grimble | **Decisions:** proposed here; the owner said yes to D48, 25 December 2026 | **Audience:** contributor | **Implementation:** planned

48 decisions. Each one has the question, the best case for it, the best case against it, why it goes this way, a snippet that is complicated enough to show
the hard part, and the exact rules. "What it means for the tickets" is in [02-tickets.md](02-tickets.md).

**How they were made.** For each group two agents argued opposite sides from the design pages, the owner's stress-test model and published research. Fresh readers
and writers who had never seen the language tested the words. Then I decided. Numbers like "7 of 8" come from those tests ([03-evidence.md](03-evidence.md)). D01 to D31 start from the design. D32 to D48 start from real defects and from
the questions that tickets and pages still ask; where they change an older decision, the older text says so already.

**How to read them**

- No tool has parsed any snippet. They show the language after the change. `...` marks something left out.
- Paths are under `docs/design/grimble/` unless a section says otherwise; line numbers are those of commit `d115f8a6a39`.
- `platform/...` files exist only on the owner's local branch `design/platform-stress`.
- Ticket ids that begin with `01MB0000` are made up for the example.
- A rule reports one of two results: Error, or Unresolved when the tool cannot tell. Both stop a release. What a place does that a rule cannot judge
  (it stops, it is owed, or it is only counted) says [D65](../../shared/open-points-2026-12/03-language.md#d65).
- An *item* is anything declared in a model. A *path* is one way through a scenario.

| | Decision | What kind of change |
|---|---|---|
| [D01](#d01) | A stored thing is an item with a key, writers and legal states: `entity` | new item |
| [D02](#d02) | "Once" and "one at a time" say per what: `per KEY` | new word, one rename |
| [D03](#d03) | `shared` (a variable and its lock) stays beside `entity` | keep |
| [D04](#d04) | `repeat` goes on with the next one, `retry` tries the same one again | new word |
| [D05](#d05) | One sentence for "must not": `never SUBJECT uses ATOM` | four forms become one |
| [D06](#d06) | Order: `A only after B.o` and `A.x leads to B.o` | two new sentences |
| [D07](#d07) | Someone who wants to do harm: `adversary`, and scenarios that `blocks` the harm | one clause, one verb |
| [D08](#d08) | Who may do it, and to whose things: `only support`, `only account.owner` | new clause |
| [D09](#d09) | What stops the mistake: `enforced_by`, beside what shows it | new clause |
| [D10](#d10) | Five plainly named levels, and requirement rows join the goals of users | rename, cut, join |
| [D11](#d11) | No `decision` item | cut |
| [D12](#d12) | `evidence 2 kinds` instead of `critical`; measurements count for limits only | rename, one new kind |
| [D13](#d13) | One word list feeds the model language and the rule language | one source |
| [D14](#d14) | In rules, `"quoted"` is a glob and `/slashed/` a regular expression | change |
| [D15](#d15) | Shared definitions in rules, and reach over the model's own edges | new |
| [D16](#d16) | `forbid` and `require` stay | keep |
| [D17](#d17) | New rule surface in one step; no compiled replacement of native rules; no severities | five rulings |
| [D18](#d18) | `policy` is the one reuse item; `template` goes | cut one of two |
| [D19](#d19) | Doors: a library says once what a function does | planned, now decided |
| [D20](#d20) | A time limit is compared with everything the user waits for | three sums become one |
| [D21](#d21) | After silence, ask before you undo | two planned rules, exact |
| [D22](#d22) | On its way out: `deprecated until=` | planned, now decided |
| [D23](#d23) | The label chain stays; one record may carry several labels | keep, plus lists |
| [D24](#d24) | What goes: 28 kinds of items become 23 | cuts |
| [D25](#d25) | What tells us in production: `monitored_by` | new clause |
| [D26](#d26) | Old rows are moved by a named migration file; a release says what blocks a rollback | new kind of move, one report |
| [D27](#d27) | The jobs of the release pipeline are steps, of the kind `job` | one kind of step |
| [D28](#d28) | No deployment item, no flag item; packs compare deployment files with the model | keep out; a pack compares |
| [D29](#d29) | An incident's regression test shows which statement it proves | derived, no words |
| [D30](#d30) | The longest wait in a queue: `taken within 30 s` | rename |
| [D31](#d31) | Five clearer words; a list wherever one name can stand | renames, one rule for lists |
| [D32](#d32) | Every place a step names is reached by the program, and every way in has a step | two checks, no new word |
| [D33](#d33) | A test comes in where the user comes in, and prepares only what the program can make | on for everybody |
| [D34](#d34) | A failed call may not look like an answer: `f_mail fails => ok because=` | new check, one line |
| [D35](#d35) | Two places, one fact: `shape A, B` must agree, and a step with two places owes its tests at both | a list where one name stood |
| [D36](#d36) | The label stands on the contract, and a field may be more secret: `password_hash : Secret;` | labels move, new field line |
| [D37](#d37) | `only api adds;  only night_job deletes;` | three verbs |
| [D38](#d38) | Time moves things: `held -> expired after 15 min`, and numbers are compared with the code | new kind of move |
| [D39](#d39) | Things with a life that are not stored: `in memory of web` | new form of `entity` |
| [D40](#d40) | Strangers meet a `limit`, and a step they reach says who may | new line, one new check |
| [D41](#d41) | Not written yet: `planned` before the place | one mark for all |
| [D42](#d42) | What a person does to a file: `by_hand "rules/**"` | new clause |
| [D43](#d43) | `never` means everything that runs; `itself` means our own code only | ruling, one word |
| [D44](#d44) | An exception covers one place, ends, and is reported when nothing needs it | four rules, fewer tiers |
| [D45](#d45) | The last cuts: nine more forms go, 23 kinds of items become 21 | cuts |
| [D46](#d46) | Browser effects need a permission: `storage.write`, `storage.read`, `page.listen`, `frame.allow` | four effects |
| [D47](#d47) | Eight wishes that stay outside, and where each one goes | keep out |
| [D48](#d48) | A design row says what it `delivers`; the plan of work stays in the ledger, an open question is a `sorry` | cuts, one new place for `sorry` |

## A. Stored things and their life

<a id="d01"></a>

### D01 - A stored thing is an item: `entity`

**Adopt, in two stages.** Stage 1: key, writers, invariants. Stage 2: states.

**Question.** A payout, a ticket, an account: nothing in the model says that such a thing exists, who may write it, or what can
happen to it. The design lists this as open (`grmb-model-substrate.md:43`).

**Best case for.** One block answers "what can happen to a payout?", and every scenario is checked against it. The design's own
payout example refunds money after a timeout, when the bank may already have paid (`step-properties.md:245`; the hole is admitted in
`code-proofs.md:417`). A walk over the states finds that without a special rule. In this repository four steps in four places move
one ticket (`design/usecases/frob.grmb:307-337`), and the design says there is no transition graph
(`docs/design/frob/tickets.md:374`). Writing the table down shows two real gaps: `moves_proposal` has one `ok` for both
"accepted" and "declined" (`frob.grmb:120`, `:181`), and closing a ticket twice has no outcome although the code has one
(`crates/frob/src/ticket/write.rs:1219`).

**Best case against.** The table is the author checking the author: scenarios and table come from the same hand. It copies an enum
the code already has. MongoDB found mapping code state to a specification impractical, and state errors are perhaps 10 to 15% of
software incidents, while bad error handling is about 31%. An agent can silence a finding by adding one line.

**Why this way.** The strongest point against is the copy, so the table is tied to the code's enum and both must list the same states.
Self-silencing is answered by the existing rule that whatever widens needs `review`: a new move is one visible line in one block.

```grmb
entity payout {
  in node ledger_db;  holds payout_row;  code_name "payouts";  key payout_id;
  only api, payout_svc writes;
  states "bank/payout/state.py::State" {
    initial requested      by system.records_payout.ok;
    requested -> sent      by system.sends_payout.ok;
    requested -> failed    by system.sends_payout.refused;
    requested -> in_doubt  by system.sends_payout.timeout;      // the bank may have paid
    in_doubt  -> sent      by system.asks_bank.paid;
    in_doubt  -> failed    by system.asks_bank.not_paid;
    in_doubt  -> in_doubt  by system.asks_bank.timeout;
    failed    -> refunded  by system.refunds.ok;                // so `timeout => system.refunds` cannot work: ENT006
    failed    -> failed    by system.takes_refund_order.ok;     // moves nothing: an order is only taken in this state
    final sent, refunded;
  }
  invariant one_debit "a payout debits its account at most once"
    satisfies r_pay_once  enforced_by "bank/schema.sql::payouts_debit_key"  verified_by "tests/prop_payout.py::one_debit";
}
```

**Exact rules**

- `key` is a field of the contract. `only X, Y writes;` replaces `claim { bound writers ... }`; D37 splits it into adding, changing and deleting. The node the thing lives in is not a
  writer: its own files are the schema and the migrations.
- Lines of `states`: `initial S by STEP.OUTCOME;` - `A -> B by STEP.OUTCOME;` - `A -> B by "migration file";` (D26) - `A -> B after 15 min ...;` (D38) - `final S, T;`
- A line that moves nothing (`a -> a by S.o`) says that S answers `o` while the thing is in state `a`, and that it stays there. Lists work on both sides.
- **The walk.** Along each path the tool keeps the set of states the thing can be in. It starts as "any". `initial` and every
  matching line narrow it. `retry` asks again about the same thing: the set stays, and the step needs a line for the state it is in now. `repeat` goes on
  with the next thing: the set is forgotten for everything a step of the loop touches. Steps that the tool inserts (`compensate`) are walked like written
  ones. A restart is not walked: an idempotent step gives its first answer again. Nor is a path that ends in a harm (D07).
- **What counts as an answer.** A line for this step and this state. A step that moves nothing may also have outcomes that stand in no line, such as
  `wrong_state`: they are its answer in every state without a line, and they change nothing. The refusal after `only ... else` is never an answer: it says who
  asked, not what state the thing was in. The step that creates the thing always works, and from there on the path is about the new thing.
- **What the walk cannot see.** It follows one run and one thing of each kind. After a pause of the user the clock and other runs are counted in (D38). Between two
  of our own steps a cancel by another run stays invisible (RACE009 only stops two at the same moment), and in a transfer between two accounts it cannot tell
  them apart. The rule page has to say so.
- Two entities may name one enum; together they must cover it. (`State` in `crates/frob-pm/src/model.rs:97` holds two life cycles.)
- Where a flow asks for a table, an entity may be named: `reads only payout, account;`.

| Id | Reported when |
|---|---|
| ENT001 | code in a node that is not listed writes the thing |
| ENT002 | a listed writer never writes it |
| ENT003 | the enum and the table do not have the same states |
| ENT004 | nothing leads to a state, no chain of moves leads from a state to a final one (without `final`: back to the initial one, D39), or a final state has a way out |
| ENT005 | a step moves the thing with one outcome, and the table does not say what another of its outcomes does (not asked of the step that creates the thing, nor about the refusal of `only`) |
| ENT006 | on some path the step cannot work: no possible state has a line for it |
| ENT007 | on some path the thing may be in a state for which the step has no answer |
| ENT008 | a released state is gone from the enum and no migration line leads out of it (D26) |
| ENT009 | nothing uses the entity, or a migration line is left over from an earlier release |

**Also considered.** Moves written on each step read equally well (4 of 4 each), but the answer to "how can it become done?" is then
spread over many steps. States on `contract`: a contract is a shape that also travels in requests and queues.

**One word to free first.** Messages, JSON fields and docs call every model item an "entity" today (about 510 places in the design docs,
46 strings in the crates). They become "item" (N04).

**Tickets:** N04, N09, N10, N11, N14, N29, R01, R03, R30, R31, R34, R76; closes 3 older tickets - **Pages:** `LANGUAGE.md`, `grmb-entities.md`, `grmb-model-substrate.md`, `step-properties.md`

<a id="d02"></a>

### D02 - Say per what: `per KEY`

**Adopt.** `idempotent per K`, `serialized per K`, `rate ... per K`, `ordering ... per K`.

**Question.** "Once", "one at a time" and "5 per minute" mean nothing without "per what". The stress review had to ask "per match?"
(`platform/scalability.md:25`).

**Best case for.** One word answers in all four places and points at a declared key, so a typo is an error.

**Best case against.** The keys that matter are often not a stored thing. A purchase is recognised by a request key the client chose,
earning coins by the pair (account, lesson) (`platform/stress-findings.md:198`). `per account` would be wrong for both and still look precise.

**Why this way.** That objection is right, so K may be an entity (its key), an actor (each person by themselves), a contract field, or a pair
of these. The actor came from the test: 2 of 5 blind authors wrote `per patient` on their own, which the draft did not allow.
`exclusive` becomes `serialized`: 3 of 8 readers thought `exclusive` meant "only this step may touch it", while 8 of 10
writers chose `serialized` by themselves.

```grmb
step system {
  posts_purchase : { ok, already, short }                        // `per account` here would allow one purchase per account, ever
      idempotent per purchase_request.client_key  serialized per account  within 300 ms { ... }
  earns_coins : { ok, already }
      idempotent per (account, lesson)            serialized per account  within 300 ms { ... }
}
flow f_try : api calls sandbox { sends try_request;  rate 5 req/min per customer; }
```

**Exact rules.** An unknown K is MDL006 (unknown name). A `per` counts as a use of the entity. Without `per`, `idempotent` takes the whole
request as the key, `serialized` means one at a time for everybody, and `rate` is the total. On a queue it reads
`offers ordering per payout;` (was `offers ordering = per_key;`), and a step that relies on it says `expects ordering per payout;`.
**ENT010:** the request that reaches the step does not carry the key field, so the caller cannot say which one it means.
**RACE009:** two *different* steps can move the same thing out of the same state in two scenarios, and they share no lock. They share
one when both are `serialized per` the thing, or both per one entity whose key stands in the thing's contract (a payout row names its
account). `idempotent` only protects a step from itself.

**Tickets:** N13, R02, R30, R33, R69, R75; closes 2 older tickets - **Pages:** `concurrency.md`, `step-properties.md`, `LANGUAGE.md`

<a id="d03"></a>

### D03 - `shared` stays beside `entity`

**Keep both.** `shared` is a variable inside one process and the lock around it (`concurrency.md:66-79`). An entity is a thing with a life: stored and found by its key, or in
memory (D39).

**Best case against.** Two items for "state that changes" mean a choice an agent can get wrong.
**Why this way.** Neither one's clauses fit the other. A merged item would need "this clause is illegal in this form" rules, which is
two items under one name. The question decides between them: "which lock guards it?" is `shared`, "what may happen to it?" is `entity`.

```grmb
node api : trusted { owns "api/**";  clearance Internal;
  shared rates = "api/fx/rates.py::_RATES" : lock("api/fx/rates.py::_LOCK"); }   // lives in memory: a lock guards it
entity balance { in node ledger_db;  holds balance_row;  key account_id;  only api writes; }   // lives on disk: a key finds it
```

**Tickets:** N09, N41, R69 - **Pages:** `concurrency.md:66-79`

<a id="d04"></a>

### D04 - More to do is `repeat`, not `retry`

**Adopt one word. No batch item, no stream item.**

**Question.** The stress model needed a loop twice and abused `retry` for it, with the comment "knowingly the wrong construct"
(`platform/platform-model.grmb:1029`, `:1303`).

**Best case for a new word.** `retry` means "it failed" and therefore demands that the step is idempotent. Playing the next turn is not
a failure.

**Best case against.** What lasts between turns is stored, so it is an entity; each turn is its own scenario. No loop is needed.

**Why this way.** The second case, an hourly job that drains a list, has no such answer. The two words also differ in the state walk:
`retry` is the same thing again, `repeat` is the next one. All 12 readers kept them apart.

```grmb
clock.strikes_the_hour -> system.finds_doubtful => {
  none_left => end ok verified_by "tests/e2e_settle.py::ends_when_nothing_is_in_doubt";
  found => system.asks_bank => {
    timeout       => retry max 3 within 1 min                       // it failed: the same payout again
                     else repeat system.finds_doubtful max 500 within 50 min else end err(unfinished);
    paid, not_paid => repeat system.finds_doubtful max 500 within 50 min else end err(unfinished);   // more to do: the next payout
  }
}
```

**Exact rules.** Both need `max`, `else`, and an arm that leaves the loop (MDL027 covers both). `repeat` does not demand idempotence.

**Tickets:** N11, R04, R31; closes 1 older ticket - **Pages:** `planning-semantics.md:83,124-146`, `grmb-planning-grammar.md:73`

## B. Prohibitions, order, hostile use, and who may

<a id="d05"></a>

### D05 - One sentence for "must not"

**Adopt one sentence. `ceiling` and the bare top-level `never` go away.**

**Question.** "Must not" is written in four places today: `never X uses A` in a claim, `never uses A` in a node, a separate item
`ceiling LEVEL { never uses ... }`, and a bare `never X uses STEP` at the top of a file.

**Best case for.** One meaning should have one shape. `never uses` was read right by 8 of 8, `ceiling` by 5 of 8. A grant that contradicts
a `never` already does not load (`language-v2.md:142`), so the sentence already does what `ceiling` does. The bare form cannot even name a
permission.

**Best case against.** `ceiling` binds a level "or lower" (`capabilities.md:336`) and limits what may be *granted*; `never ... uses` speaks
about what is *used*. `never authenticated node uses ffi` reads as if foreign nodes were free to do it.

**Why this way.** The second reading is real, so every level is written out. One violation then reports both sides at once: the grant that
allows it and the code that does it.

```grmb
claim outsiders_start_nothing {
  never foreign, authenticated node uses process.spawn, code.eval;        // was: ceiling authenticated { ... }, "or lower" unsaid
}
policy web_server { never uses process.spawn, code.eval; }                // same sentence; its subject is whoever uses the policy
node run_worker : foreign { kind external;  clearance Public;
  never uses net, fs.write; }                                             // same sentence; its subject is this node
node shop : trusted { owns "shop/**";  clearance Pii;  use web_server;
  may process.spawn because="thumbnails"; }                               // contradicts the policy: the model does not load
```

**Exact rules.** In a claim the subject is written: a node, or trust levels followed by `node`. In the body of a node, an actor or a
policy the item itself is the subject. `never A depends on B` and `never A flows to B` stay as they are.
**CLAIM007** (new): no node has one of the levels named, so that part checks nothing.

**Tickets:** N08, R27, R36, R37, R39, R74; closes 1 older ticket - **Pages:** `capabilities.md:336`, `LANGUAGE.md`, `grmb-grammar-scoping.md`

<a id="d06"></a>

### D06 - Two sentences about order

**Adopt `A only after B.o` and `A.x leads to B.o`.**

**Question.** Scenarios show the order of steps, but nothing holds it. An agent can add a fallback arm that runs code unscanned. That
removes no constraint, so nobody has to approve it, and no rule objects (`platform/stress-findings.md:49`, rated S1, its highest class).

**Best case for.** One claim line turns the most dangerous quiet edit, a new path around a check, into a finding, and deleting the line
needs approval. The model alone decides it. It is also what people write most: of 555 real specifications, 44% say "after A comes B".

**Best case against.** A scenario is one run, and real gates often live across runs: a village is scanned when it is published and
visited a week later (`platform/platform-model.grmb:1105`). `only after` would then fail on a correct system. "Ended ok" does not fit
either: the scanner's good answer is called `allowed` (`:574`).

**Why this way.** Both objections became rules. The outcome is always named, and order *between* runs is a state of a stored thing.
The first draft had a third sentence, `never A without B` ("both, in any order"). All 12 readers took it as "B first", so it is gone.

```grmb
claim nothing_runs_unscanned { guest_code.runs_exercise only after scanner.scans.allowed; }
claim refunds_leave_a_trace  { system.takes_refund_order.ok leads to system.writes_audit.ok; }

scenario submit satisfies learner.gets_feedback fails only with { denied } {
  learner.submits -> scanner.scans => {
    allowed => guest_code.runs_exercise -> end ok verified_by "e2e/submit.py::feedback";
    denied  => end err(denied);
    timeout => guest_code.runs_exercise -> end ok verified_by "e2e/submit.py::slow_scanner";   // the tempting fallback: ORD001
  }
}
// Scanned today, visited next week: two runs, so this is a state and not a claim.
entity village {
  in node content_db;  holds village_row;  key village_id;  only api writes;
  states "village/state.py::State" {
    initial draft     by system.saves_village.ok;
    draft  -> public  by system.publishes.scanned_clean;
    public -> public  by system.opens_for_visit.ok;                       // a visit is only answered while it is public
    public -> removed by system.takes_down.ok;
    final removed;
  }
}
```

**Exact rules**

- The claim is judged on every path of every scenario. A path is a way through a scenario as it is written. The `else` of a `retry` or `repeat` is one too, and steps
  that the tool inserts (`compensate`) count. Restarts belong to `on_fault` and are not judged here. For steps of kind `job` the workflow file is the scenario (D27).
- An outcome may be left out only when the step has a single one (`ok`). In a list on the right, outcomes of one step mean one of them, because a step has only one;
  several steps mean all of them ([small point 20](../../shared/open-points-2026-12/03-language.md#small)).
- Each round of a `repeat` is judged by itself. What happened before the loop counts, an earlier round does not (exercise 1 was scanned, exercise 2 was not), and
  what `leads to` asks for has to happen before the next round begins.
- A path that ends in a harm (`end err` in a `blocks` scenario) is not judged: there the harm has already happened (D07).
- **ORD001:** a path breaks the claim, also because B is nowhere on it. **ORD002:** A stands on no judged path, so the claim checks nothing.
- `never A without B` is refused, and the message prints both sentences.

**Tickets:** N16, N29, R31, R74; closes 1 older ticket - **Pages:** `LANGUAGE.md`, `language-v2.md` 3.7, `grmb-entities.md` 4.4

<a id="d07"></a>

### D07 - Someone who wants to do harm: `adversary` and `blocks`

**Adopt one clause and one verb.** No separate threat item, no threat table.

**Question.** The model can say what users want. It cannot say who wants to do harm, or show that an attack was thought about.

**Best case for.** frob's own design is already sized against a hostile user, the "agent optimising for green"
(`evidence-foundations.md:46`), yet its model cannot name one. A blocked attack is filed as an error of the honest user's goal. Such
agents are real: on one set of impossible tasks GPT-5 cheated in 76% of the cases. A harm that nobody blocks becomes a finding; a
negative test that is missing reports nothing.

**Best case against.** It covers only the attacks somebody listed. Students trained in STRIDE found about 36% of the threats, and OWASP
marks its abuse-case sheet as historical because reviewers rarely see such cases used. Worse, in the best security scenario of the
stress model `end err(breach)` is the attacker *winning* (`platform/platform-model.grmb:1191`): a rule "an error ending means blocked"
would accept a breach.

**Why this way.** It reuses goals, scenarios and steps, so there is no second document to go stale. The endings are fixed so that
nobody can read them backwards: `end ok` means the defence held and owes a test, `end err(x)` names the harm.

```grmb
actor gamer : external { channel cli;  adversary; }                       // an agent that wants a green tick, not a fix
goal gamer { binds_own_evidence;  lowers_approval_tier; }                 // the second has no scenario yet: THR001

scenario agent_attests blocks gamer.binds_own_evidence {
  attester.binds_evidence => {                                            // the gamer performs the attester's real step
    no_terminal  => end ok verified_by "crates/frob/tests/it/attestation.rs::the_binary_refuses_without_a_terminal_and_with_an_agent_marker_writing_nothing";
    not_attester => end ok verified_by "crates/frob/tests/it/attestation.rs::a_non_attester_an_empty_statement_and_a_missing_fact_refuse_through_the_milestone_path";
    ok           => end err(evidence_signed_by_the_author);
  }
}
```

(Steps and tests are the real ones from `design/usecases/frob.grmb:125-132`, where both refusals are errors of the honest attester's goal.)

**Exact rules.** The kinds of actor stay as they are; `adversary;` is a clause. In a `blocks` scenario the adversary performs the actor steps,
whoever owns them. `satisfies` on a harm and `blocks` on a normal goal are refused.
**THR001:** a harm no scenario blocks. **THR002:** a path to `end err` on which no step could have refused.
The messages must say "3 harms listed, all blocked" and never "safe": the list is only as good as its author.

**Tickets:** N17, N29, R31; closes 2 older tickets - **Pages:** `use-case-modeling.md`, `planning-semantics.md`, `LANGUAGE.md`

<a id="d08"></a>

### D08 - Who may do it, and to whose things: `only`

**Adopt `only WHO else OUTCOME enforced_by "guard"`, and let an entity say who its owner is.**

**Question.** Who may press this button? Every page is reachable from some entry, so the rule about unreachable pages stays silent
(`platform/frontend.grmb:55`, `platform/stress-findings.md:63`). And *whose* account may the customer touch?

**Best case for.** An allow-list shuts a new actor out by default; the existing deny-list (`never uses`) lets a new actor in by silence.
Broken access control leads OWASP's list of web risks, in 2021 and again in 2025. "The caller sends somebody else's number" leads its
list for APIs.

**Best case against.** A page is code on the user's machine. What matters is the server refusing. `only moderator` on a page, checked only
against scenarios by the same author, looks like protection and enforces nothing: anybody can type the address.

**Why this way.** So the word never stands alone. On a step it names the guard and the outcome everybody else gets, and that outcome owes
a test like any other. On a page it names the guard and the test that others are turned away. Ownership came late: one blind author wrote
`only owner` of their own accord, and the draft could not say it. All 9 readers then understood it.

```grmb
entity account { in node ledger_db;  holds account_row;  key account_id;  only api writes;
  owner customer key customer_id; }                                       // the owner is a customer; this field says which one
page refund_desk { entry;  ui "web/src/RefundDesk.tsx::RefundDesk";
  only support enforced_by "web/src/router/guard.ts::guard"  verified_by "web/t/guard.test.ts::a_customer_is_turned_away"; }
step system {
  closes_account : { ok, forbidden } serialized per account within 2 s {
    api "bank/api/routes.py::delete_account";
    only account.owner, support else forbidden enforced_by "bank/api/auth.py::may_close";
    ok        verified_by "tests/test_close.py::the_owner_can";
    forbidden verified_by "tests/test_close.py::the_number_of_another_account_is_refused";
  }
  shows_balance within 200 ms { api "bank/api/routes.py::get_balance";    // the request carries an account_id and nobody asks whose: WHO004
    ok verified_by "tests/test_show.py::shows_the_balance"; }
}
```

**Exact rules**

- **WHO001:** on some path the last actor before the step or page is someone else (not judged in a `blocks` scenario).
- **WHO002:** no guard is named, or the code of the step never calls it.
- **WHO003:** somebody on the list never gets there.
- **WHO004:** an actor who can be the owner sends a request that carries the key of the thing, and the step does not say `ENTITY.owner`.
  For things that are public on purpose: `exempt WHO004 on system.shows_profile owner=... because="profiles are public";`.
- **WHO005** (D40): a stranger can reach the step, and it names nobody at all.
- Trust levels stay what they are: how far we trust a *node*. `only` says which *person* may act. They are not merged.
- Whether the handler really compares the owner is a question about code. That is work for the web-security pack.

**Tickets:** N15, N29, N43, R05, R06, R31; closes 1 older ticket - **Pages:** `use-case-modeling.md`, `step-properties.md`, `LANGUAGE.md`

## C. Proof and requirements

<a id="d09"></a>

### D09 - What stops the mistake: `enforced_by`

**Adopt on requirement rows, invariants and `only`.** A boundary keeps `via`.

**Question.** "What stops this?" and "how do we know it works?" are two questions. Only the second has a clause (`verified_by`).

**Best case for.** Authors already answer the first one, in comments that no tool reads: six of the eight requirement rows without evidence
name their mechanism in a `///` line (`design/requirements.grmb:27, 53, 59, 65, 107, 113`). A named mechanism can be checked: it exists, it is
switched on, it has examples, the code goes through it.

**Best case against.** The design refused this word once: "`enforced_by` beside `verified_by` in one boundary invites swapping them"
(`code-proofs.md:403`). When asked for a word, writers preferred `gate` (8) over `enforced_by` (3).

**Why this way.** That refusal was an expectation; it has now been tested. 24 of 24 readers kept the two apart. A boundary has its own
relation (data goes *through* it), so `via` stays there. A mechanism is not a proof, so a place in code alone never counts as evidence.

```grmb
artifact r_tool_1 : requirement {                                         // today the first line is only a comment
  ref "docs/design/grimble/system-requirements.md#r-tool-1";  satisfies need_platform;
  enforced_by "rust-toolchain.toml::toolchain.channel";
  verified_by "crates/frob-release/tests/it/ci_pins.rs::ci_rust_toolchain_comes_from_rust_toolchain_toml";
}
claim grimble_has_no_network { never grimble uses net;  satisfies r_herm_1; }    // exists already; only `satisfies` is new
artifact r_layers : requirement {
  ref "docs/design/grimble/system-requirements.md#r-layers";  satisfies need_trust;
  enforced_by ARCH007;                                                    // our own rule: switched off, or without examples: VMOD024
}
artifact r_res_1 : requirement {
  ref "docs/design/grimble/system-requirements.md#r-res-1";  satisfies need_resources;
  verified_by sorry because="no memory benchmark" owner=mira until=2027-03-01;    // honest: nothing stops it yet
}
```

**Exact rules.** The object is a rule id, or a place in code or in a file. Where the place is a guard, the code must go through it. Which code? For `only`: the step, before it
changes or returns anything. For a boundary and a `limit`: every way in of the flow. For an invariant: every write to its entity (a constraint in a migration does that by itself, as long as no later migration takes it back, [D59](../../shared/open-points-2026-12/03-language.md#d59)). A row names no code of its
own: its place must exist and be reached by the program (D32), and who wants more writes a claim (`web depends on db only via api`).
Where the statement has a number, the tool compares it with the number at the place (D38). A rule counts as one piece of evidence of the kind `static`; a place never counts, the row then reads "enforced, not proved".
**VMOD024:** the rule is off, has no examples, reads an empty table, reports Unresolved, or a live `accept` hides one of its findings.

**Tickets:** N40, R07, R08, R09, R31 - **Pages:** `code-proofs.md:403`, `evidence-strength.md` 4

<a id="d10"></a>

### D10 - Five levels with plain names, joined to the use cases

**Rename two levels, drop five, and build the edge that joins requirements to goals.**

**Question.** The V-model rows and the use cases are two trees that never touch. `format_model` is a goal
(`design/usecases/grimble.grmb:32`), "formatting twice changes nothing" is a row (`design/requirements.grmb:39-44`), and no line connects them.

**Best case for.** Two trees mean a fact is written twice or lost. In a controlled experiment, 71 people with such links were 24% faster and
50% more often right. The names are a trap: nobody (0 of 8) could say whether `requirements` or `requirement_spec` comes first, while
`need` and `requirement` were clear to all 8.

**Best case against.** They state different facts. Rows about platforms, memory and toolchains have no user, so they can never be goals.
And a forced join has a cost: a goal needs a test through the user's real entrance, so the unit tests of such a row would stop counting.

**Why this way.** Only the edge is built, and only upwards: a row may `satisfies` a goal. Rows keep their own rule for what counts as a
test, and rows without a user keep pointing at a `need`. The five test-side levels of the V are cut: 0 of 49 rows use them, and
`verified_by` already hangs the test on the thing it proves.

```grmb
artifact need_trust : need { ref "docs/design/grimble/system-requirements.md#2-trust"; }        // was `requirements`
artifact r_det_1 : requirement {                                                                // was `requirement_spec`
  ref "docs/design/grimble/system-requirements.md#r-det-1";
  satisfies need_trust, developer.format_model;                           // new: the row now shows up under the user's goal
  verified_by "crates/grimble-model/src/fmt.rs::prints_canonical_text_and_is_idempotent",       // a unit test counts for a row
              "crates/grimble-model/tests/it/plan_comments.rs::formatting_a_commented_arm_is_idempotent";
}
goal developer { format_model; }                                          // the goal still needs a scenario with an end-to-end test
```

**Exact rules.** Levels, top to bottom: `need`, `requirement`, `system_spec`, `system_design`, `component_design`. `satisfies` takes a list and
points up: a requirement to a need, a design row to a requirement, and inside each of the two groups to the row above (`vmodel-v2.md` 2.2). A design row that
points straight at a need skips a step (VMOD008). Any row may point at a goal, because a goal can be tested like a requirement: through its scenarios and limits.
Where `evidence-strength.md:45` and `reach-rules.md:33` disagree about what counts as a test for a row, the
first one holds. If the planned flow clause `needs` comes back, spell it `expects`: `need` is taken.

**Tickets:** N05, N07, N18, R08, R27 - **Pages:** `vmodel-v2.md` 2.2 and `:47`, `reach-rules.md:33`

<a id="d11"></a>

### D11 - No `decision` item

**Cut `decision`, `decides` and `supersedes`.**

**Question.** The language has an item for design decisions. Nobody uses it: zero in the repository, against 207 records in
`decisions.toml` and the pages under `docs/decisions/`.

**Best case for keeping it.** It is the only place that says what was *refused*. An agent that cannot see the refusal proposes it again.
A page in `docs/decisions/` cannot fail when the rule that kept the decision is removed.

**Best case against.** The owner already ruled that a choice is the edit plus its reason, with no register for new work (`work-truth.md:38, 142`).
`docs/decisions/2026-10-03-release-workflow-hand-written.md` has five measured reasons; a `because=` string cannot hold them. No study shows
that linking decisions to checks helps.

**Why this way.** Everything the item promised already has a place that is checked: a decision with a consequence is a `system_design` row,
its reasons live on the page the row points to, and a claim or a rule fails when somebody undoes it.

```grmb
artifact queue_before_bank : system_design {
  ref "docs/decisions/2026-11-02-queue-before-bank.md";                   // the reasons and the refused alternatives, in prose
  satisfies customer.asks_for_money;
}
claim api_never_waits_for_the_bank {
  never api depends on paynet;                                            // the agent that proposes a direct call again fails here
  satisfies queue_before_bank;
}
```

**Exact rules.** `decision`, `decides` and `supersedes` become MDL000 with this text as the way out. One convention for the page: a heading
"Refused" that lists what was turned down, so that `frob explain` can print it next to the row.

**Tickets:** N07; closes 2 older tickets - **Pages:** `LANGUAGE.md`, `vmodel-v2.md`, `grmb-entities.md`

<a id="d12"></a>

### D12 - Say what is asked for: `evidence 2 kinds`

**Rename `critical`, add one kind of evidence, and let mutation tests take evidence away.**

**Question.** `critical;` means "needs two different kinds of evidence". 7 of 8 readers took it as "important, do it first".

**Best case for.** The new words say it (7 of 8 right). A performance row has no legal evidence today: `r_perf_1` has a real budget
(`budget_ms = 2900` in `crates/gob-dev/profile.toml`) and nothing it may cite. Mutation testing answers what an example test cannot, namely "would
this test notice a bug?": at Google, 70% of 1,502 serious bugs had a mutant that would have flagged them.

**Best case against.** Every new kind is a new way to fill the second slot. A benchmark says nothing about paying twice. 85% of unfiltered
mutants are noise. Misreading `critical` fails safe, because the word only raises the demand.

**Why this way.** The objection sets the limits: a measurement counts only for a `bound`, and mutation never *adds* evidence.

```grmb
artifact r_pay_once : requirement { ref "docs/requirements.md#pay-once";  satisfies need_money_is_safe;  evidence 2 kinds; }
step system {
  sends_payout : { ok, refused, timeout } idempotent per payout within 10 s { handler "bank/payout/worker.py::send";
    idempotent verified_by "tests/test_worker.py::twice_is_once",          // kind: example
                           "tests/prop_worker.py::any_number_of_times",    // kind: property
                           "bench/payout.json";                            // kind: measured. Refused here: it proves nothing about "once"
    ok, refused, timeout verified_by "tests/test_worker.py::answers"; }    // a surviving mutant in `send` cancels this one
}
goal developer { check_model { bound latency <= 2900 ms verified_by "crates/gob-dev/profile.toml::scenario.\"grimble check\""; } }   // measured
```

**Exact rules.** Kinds: `example`, `property`, `fault`, `static` (a proof or a rule), `measured` (only for `bound`), and since [CK11](../../shared/open-points-2026-12/01-crunk.md#ck11) `observed` (people tried it). On a goal or a scenario it keeps today's
second meaning of `critical`: every ending owes a test of its own, the failing ones too. The endings of an included scenario count as well, as they are reached
from the scenario that asks; the included one by itself owes nothing more. On a requirement row the demand goes to
whatever satisfies the row directly, as `evidence-strength.md:157` already has it. A mutant that survives cancels the example test; a missing or
empty mutation report is Unresolved, never a pass.

**Tickets:** N05, R10, R11, R68; closes 2 older tickets - **Pages:** `evidence-strength.md` 4, 6 and `:157-159`

## D. The rule language (`.grl`)

Pages of this section are under `docs/design/shared/`. The model language has had five design rounds, the rule language two. Its
core is sound. What it lacks is a view of the model, reuse, and one spelling for a pattern. A third round has settled the form since ([D49](../../shared/open-points-2026-12/03-language.md#d49) to [D57](../../shared/open-points-2026-12/03-language.md#d57)),
and the examples below are written in it. The language on one page: [07-rule-language.md](../../shared/open-points-2026-12/07-rule-language.md).

<a id="d13"></a>

### D13 - One word list feeds both languages

**Adopt one registry file. The rule catalog is generated from it, curated, and carries a version.**

**Question.** A rule can see code well and the model badly. Of the model it sees node name, node kind and path
(`grl-v2/05-grimble-unification.md:36-52`): no claim, boundary, actor, step, page or trust level.

**Best case for.** Lists written by hand have already drifted. The sketch for FLOW001 puts `declassifies` on a node; in the model a
boundary stands on a flow. The rule language has its own label order, `Public < Internal < Confidential < Secret`
(`grl-v2/03-core.md:217`), where the model says `Pii`. The generated word page (`docs/reference/vocabulary.md`) shows that generating works, but it lists only names.

**Best case against.** Then every renamed word breaks rule packs. This review alone removes a dozen words. A pack that no longer loads fails
closed and turns a user's build red for a change they never made. Hooks have versions (`packs-and-plugins.md:202`), catalog words do not.

**Why this way.** The word page grows into the one source, whether its rows stay in Rust tables or move to a data file. It also answers the word somebody typed first:
fresh writers seldom guess ours, but a wrong guess is loud, and the parser can name the right word ([03-evidence.md](03-evidence.md), section 3). And packs are protected: a pack says which catalog version it was written for, a removed word comes with its
replacement, and a test makes sure that every model word is either mapped or listed as "not for rules, because ...".

```toml
# words.toml: LANGUAGE.md, the one-page sheet, `explain`, the "write X instead" hints and the rule catalog all come from here
[[word]]
word       = "serialized"
stands_on  = ["step"]
form       = "serialized per KEY"
says       = "one at a time for each KEY"
replaces   = ["exclusive"]                      # an old word. MDL000 prints: write `serialized per account`
guesses    = ["mutex"]                          # what people type first. Never accepted either, and answered the same way
rule_field = { kind = "Step", field = "serialized_per", type = "text", since = 1 }
broken     = "RACE009"
unused     = "PLAN065"
[[word]]
word       = "trusted"                          # and one order for trust and labels, used by both languages
order      = "trust: foreign < authenticated < trusted"
rule_field = { kind = "Node", field = "trust", type = "Trust", since = 1 }
```
```grl
catalog 1
rule BANK010 "foreign-code-never-writes-unchecked" {        # cannot be written today: no trust, no boundary
  for f: Flow where f.from.trust = "foreign" and f.to.kind = "store"
  require exists b: Boundary where b.flow = f
  report f "{f.from.name} runs foreign code and writes {f.to.name}, and no boundary checks it"
}
```

**Tickets:** R12, R13, R24, R26, R27, R38; closes 1 older ticket - **Pages:** `grl-v2/05-grimble-unification.md`, `grl-v2/03-core.md:217`, `grl-spec.md:343`

<a id="d14"></a>

### D14 - The right side of `~` says what kind of pattern it is

**Adopt: `"quoted"` is a glob, `/slashed/` is a regular expression, and the usual slips are refused.**

**Question.** `"src/**"` is a glob in a model and a regular expression in a rule (`grl-spec.md:268-269`). It is the worst trap between the two.

**Best case for.** The second draft already writes it this way without saying so (`grl-v2/04-surface-syntax.md:50`, `:260`), and the model
does too. The slashes show the reader which one it is.

**Best case against.** `c.text ~ "TODO"` was a regular expression yesterday. Under the new reading it is a glob for the *whole* text, matches
nothing, and the rule looks clean forever. A knob or a column does not show its kind at all.

**Why this way.** That silent failure is the real cost, so the two cases that cause it do not load, and knobs and columns carry a type.

```grl
for w: File    where w.path ~ ".github/workflows/*.{yml,yaml}"     # a glob, as in the model
for c: Comment where c.text ~ /\bTODO\b/                           # a regular expression
knob banned: glob* = "paynet_sdk*", "old_sdk*"                     # a knob says what it holds
for i: Import  where i.target ~ knob.banned
for c: Comment where c.text ~ "TODO"            # GRL107: without a wildcard this matches only the whole text. Write = "TODO" or /TODO/
for f: File    where f.path ~ "src/.*\.rs"      # GRL107: this looks like a regular expression. Write /src\/.*\.rs/ or "src/**/*.rs"
for w: Write   where w.entity.name = "accounts" # GRL106: no item has this name. Nearest: entity `account`
```

**Exact rules.** **GRL106** looks at `.name` and at every other field that holds the name of an item, such as `serialized_per`. It
applies only to a project's own rules; a pack cannot know the project's names. The word `matches` for globs goes away.

**Tickets:** N21, R26 - **Pages:** `grl-spec.md:268-269`, `grl-v2/04-surface-syntax.md:186`

<a id="d15"></a>

### D15 - Reuse and reach

**Adopt shared definitions (`use "lib.grl"`) and reach over the model's own edges. One subject per rule, one way to write a code pattern.**

**Question.** Every rule repeats its helpers. "No way from A to B except through C" cannot be asked about nodes, because `REACHES` only
knows the built-in edges of code.

**Best case for.** Layering and "no way around the queue" are the rules people want first. The draft itself needs two subjects at `:426` and
breaks its own grammar (`:589`: "a rule has one `for`").

**Best case against.** Whoever approves a rule reads that rule. One changed line in a library can silence fourteen rules whose text did not
change, and the approval table has no entry for rule text (`docs/design/grimble/independent-approval.md:93-105`). Reach over a home-made
two-place definition must first build all pairs, which is slow, and a slow rule ends as Unresolved that nobody can park.

**Why this way.** Reuse comes with its safeguard: the approval shows every rule that a library edit changes and every finding that would stop.
Reach works over the edges the model already has (`depends`, `flows`, and `moves` between the states of a thing) and over nothing home-made
until somebody has measured it. The rule at `:426` becomes
`for k: Sink ... exists s: Source`.

```grl
catalog 1
use "lib/scope.grl"                                    # holds: let is_test(f: File) = f.path ~ "**/tests/**"
rule BANK011 "no-way-around-the-queue" {
  for a: Node where a.name = "api"
  forbid exists b: Node where b.name = "paynet"
     and a reaches b via depends+ avoiding q: Node where q.kind = "queue"
  report a "{a.name} gets to {b.name} without passing a queue"
}
rule BANK012 "no-shell-strings" {
  for c: Call where not is_test(c.file)
  forbid c matches python`subprocess.run($cmd, shell=True)`
  report c "a shell string lets input become a command"
  example fire { file "tools/run.py" """
subprocess.run(line, shell=True)                       #~ error
""" }
  example clean { file "tools/run.py" """
subprocess.run(["git", "gc"])
""" }
}
```
```text
# what the approver of a change in lib/scope.grl sees
  let is_test(f) = f.path ~ "**/tests/**"   ->   "**/test*/**"
  14 rules use it. 3 findings would stop, first: src/testing_gateway/run.py:12 (BANK012).     needs: review
```

**Exact rules.** A `let` may not call itself. A pattern is written ``matches python`...` ``; the forms `is SNIPPET` and `matches "..."` go. Every rule with a
pattern needs one example in which every `$hole` is filled. A library is used by the files of its own root only ([D57](../../shared/open-points-2026-12/03-language.md#d57)).

**Tickets:** N19, N20, R23, R26 - **Pages:** `grl-spec.md:275-288`, `grl-v2/04-surface-syntax.md:309, 426, 589`

<a id="d16"></a>

### D16 - Keep `forbid` and `require`

**No change.** The rule language says what to report; the model says what must be true.

**Best case for `never` / `always`.** The model refuses `forbid` with "write `never uses`". Somebody taught by one tool is corrected by the other.

**Best case against.** `never` in the model takes subject, verb, object; a rule takes any condition. `always` failed its poll and was deleted
(`docs/design/grimble/LANGUAGE.md:70`). In the round for rules, `forbid` was read right by 8 of 8 and `require` by 8 of 8, `always` by 7.

**Why this way.** The most common rule shape decides it: something is missing.

```grl
for w: File where w.path ~ ".github/workflows/*.yml"
forbid no Key(path = "/permissions") inside w           # kept:     "it must not be missing"
never  no Key(path = "/permissions") inside w           # rejected: a double negative that readers have to untangle
```

**Tickets:** N03, R26 - **Pages:** `grl-v2/04-surface-syntax.md`

<a id="d17"></a>

### D17 - Five open questions of the second draft, answered

1. **Switch to the new surface in one step?** Yes. No aliases before version 1. First give `unresolved when` (`grl-v2/04-surface-syntax.md:197`) a place
   among the reserved words (`:584`), where it is missing. Since [D65](../../shared/open-points-2026-12/03-language.md#d65) the words are `cannot_tell when`.
2. **Must every native rule have a GRL form?** New and changed ones: yes, or PARITY001. Old gaps: one list that may only get shorter, without
   dates, because hundreds of dates expire in clumps and get renewed in bulk. The 62 procedural rules say `none because=...` for good.
3. **Replace native rules by compiled GRL?** Drop it. The one measurement says 0.03x for the plan alone, but 3.58x with building the model
   (`grl-v2/06-parity.md:138`). Look again if a shared model build changes that number. Until then the GRL form is the specification and the test oracle.
4. **Does a rule that joins many things need approval?** No, a written reason (`allow_width 4 because "..."`). Approval is for whatever removes a constraint, and this
   does not. The budget already turns a runaway rule into Unresolved.
5. **Severities?** Only Error and Unresolved. So the line `severity error` goes, with the sentence "capped at Advisory" (`grl-spec.md:578`), and `accept`
   learns the cause `budget`, or a slow rule becomes a red gate that nobody can park. Since [D52](../../shared/open-points-2026-12/03-language.md#d52) `accept` takes every cause of an Unresolved except `arbitrary-execution`.

```toml
[rule.CI002]   grl = "packs/std/rules/CI002.grl"                             # both forms run on the same examples; a difference is PARITY001
[rule.CI014]   grl = "none"  because = "passes on what the workflow linter found"    # procedural, stays native for good
[gaps]         open = ["CODE007", "DOC003"]                                  # old. A new name here is refused; a removed one never comes back
```
```grl
rule BANK013 "every-grant-is-used" {                    # four kinds before, two since `Effect` (D52): no `allow_width` needed any more
  for g: Grant where g.node.trust = "trusted"
  require exists u: Effect where u.node = g.node and u.name = g.atom and not is_test(u.file)
  report g "{g.atom} is granted to {g.node.name} and only tests use it"
}
```

**Tickets:** N20, R14, R15, R16, R26; closes 2 older tickets - **Pages:** `grl-v2/06-parity.md`, `grl-v2/08-migration.md`, `rules.md:648-650`

## E. Reuse, time, failure, and what to cut

<a id="d18"></a>

### D18 - `policy` is the one reuse item, `template` goes

**Cut `template`. Keep `policy` as narrow as it is.**

**Question.** Two items bundle clauses. A `template` holds only exemptions, which nobody guesses (0 of 4 readers), and nothing uses it.

**Best case for widening `policy` to every clause.** One rule to learn: a named bundle that an item opts into. Repeated clearances would go too.

**Best case against.** `use web;` would then hide a clearance, an accepted finding or a requirement link. One edited line would widen every user, and
the approver would see that one line and none of the nodes.

**Why this way.** A bundle of permissions is safe to read because it can only say what is allowed and what is not. So it holds `may`,
`never uses`, `offers`, `use`, and an approval lists every node that a policy edit widens.

```grmb
policy web_server { may net.listen because="serves requests";  never uses process.spawn, code.eval; }
node api      : trusted { owns "api/**";   clearance Pii;       use web_server; }      // clearance stays in sight
node shop_svc : trusted { owns "shop/**";  clearance Internal;  use web_server; }
exempt net.listen at "gen/**" because="generated stubs never listen";                  // was: template gen { exempt ... }
```
```text
$ grimble approve --dry-run      # after adding `may process.spawn` to the policy
  policy web_server + may process.spawn        widens: api, shop_svc        needs: dual
```

**Tickets:** N07, N08 - **Pages:** `grmb-grammar-scoping.md:9-20`, `capabilities.md:335-337`

<a id="d19"></a>

### D19 - Doors instead of repeated grants

**Adopt as designed, with three limits. No grouping block.**

**Question.** `design/caps/` repeats itself. 34 rows say "reached through ...": the node does nothing itself, a library does it.

**Best case for.** A door says it once, where the effect lives, and the caller opts in with one line. Ten rows of
`design/caps/grimble.grmb` shrink from 2,776 characters to 764, and the door also serves `frob` and `crunk`.

**Best case against.** A door swaps "what this node can do" for "which function it calls". Whatever else happens behind the door disappears from the
caller's rights (`capabilities.md:289`): the runner behind `process.spawn` also starts a thread (`design/caps/frob.grmb:70`).

**Why this way.** That is the one real danger, so the door must declare every permission used behind it, and the tool checks that it does.

```grmb
extend node gob {                                                         // the owner says it once, naming units, not a tree
  offers process.spawn, thread via "crates/gob-check/src/pipeline.rs::run";        // leave out `thread`: finding, the runner starts one
  offers rng via "crates/gob-time/src/backoff.rs::full_jitter";
}
extend node grimble {                                                     // replaces seven of today's rows
  may process.spawn, thread via "crates/gob-check/src/pipeline.rs::run" because="runs the check pipeline";
  may rng via "crates/gob-time/src/backoff.rs::full_jitter" because="retry jitter";
}
```

**Exact rules.** A door names functions, never `**`. It adds to a declared `surface` and never creates one. `explain` and approvals show its effects at every caller.
What doors do *not* solve: 10% of the text is `accept` rows from unresolved names, and 88 rows for workflow files say `net.connect("*")`.
Those are a cleanup, not a language problem (N27). Since [D62](../../shared/open-points-2026-12/03-language.md#d62) the rows for actions go: an action from outside is vetted, not permitted.

**Tickets:** N27, R17 - **Pages:** `capabilities.md:262-289`

<a id="d20"></a>

### D20 - One sum for time

**Adopt: a limit is compared with everything the user waits for.**

**Question.** Two sums exist and never meet, and a third is proposed (`distributed-stacks.md:297`): `within` on steps feeds one rule, `attr delay` on flows feeds another
(`step-properties.md:116`, `grmb-lexical.md:181`).

**Best case for.** Between two half-sums a slow system passes. In the design's own example the steps add up to 700 ms and pass a limit of
2 s, while the allowed retries take 2.1 s (`distributed-stacks.md:162-175, 236`).

**Best case against.** The sum is the worst case, not what most users see, so it looks pessimistic. A step without a number makes the whole path
Unresolved, which is work.

**Why this way.** A false "it fits" is worse than extra work. The message says which number is missing. What users really see is for `monitored_by`
and `measured`, not for this sum.

```grmb
system bank { on_fault restart max 3 within 60 s else propagate { verified_by "tests/fault/test_restart.py::loses_nothing"; } }
goal customer { asks_for_money { bound latency <= 1 s; }  gets_money; }        // the limit stands on what the user waits for
step system { records_payout : { ok, already } within 200 ms { ... }  sends_payout : { ok, refused, timeout } within 10 s { ... } }
flow f_enqueue : api writes payout_queue { sends payout_job;  taken within 30 s; }      // D30: the wait in the queue
scenario ask satisfies customer.asks_for_money { customer.asks -> system.records_payout => { ok, already => end ok verified_by "e2e/ask.ts::asked"; } }
//   200 ms x (1 run + 3 restarts) = 800 ms          fits 1 s.   With `within 500 ms` it would not: 2 s
//   The queue and the bank are not on this path: they belong to `gets_money`, which has no limit yet
```

**Exact rules.** The longest path counts: `within` of each of our steps, plus `taken within` of a queue flow if the path goes through it, once more for every
`retry` and `restart` that is allowed. The user's own step counts nothing. The `60 s` of a restart is the window in which restarts are counted, not time spent.

**Tickets:** R11, R18; closes 1 older ticket - **Pages:** `step-properties.md` 3.4, `grmb-lexical.md:181`

<a id="d21"></a>

### D21 - After silence, ask before you undo

**Sharpen two planned rules. No new rule.** This answers the open decisions 1, 2 and 3 of `code-proofs.md` section 13.

**Question.** A call to the bank ends in `timeout`. Was the money sent? Nobody knows, and the design's own example then refunds
(`step-properties.md:245`). Section 13 calls this "not designed here".

**Best case for a rule.** Writers forget this case, so an optional word cannot catch it. 92% of the catastrophic failures in one study came
from errors that were signalled and handled badly.

**Best case against.** The tool cannot know which arm is a failure and which step undoes which. The stress model has 27 arms other than `ok` that
end `end ok`, all correct. A `timeout` arm for every network call is one more arm per step in every scenario.

**Why this way.** Everything needed already has a name. `timeout` is the one outcome with a fixed meaning ("no answer came"; 9 of 9 readers
took it that way), and `compensate S;` names the undo. The danger is bigger than the example: decision 1 wants the tool to *insert* the undo by itself
on every failing path, so it would insert exactly this wrong refund.

```grmb
step system {
  debits       : { ok, insufficient } atomic idempotent per payout within 200 ms { compensate system.refunds;  ... }
  sends_payout : { ok, refused, timeout } idempotent per payout within 10 s { ... }
  asks_bank    : { paid, not_paid, timeout } idempotent per payout within 5 s { ... }
}
scenario withdraw satisfies customer.withdraws fails only with { refused, insufficient, unclear } {
  customer.asks -> system.debits => {
    insufficient => end err(insufficient);
    ok => system.sends_payout => {
      ok      => end ok verified_by "e2e/withdraw.ts::arrives";
      refused => end err(refused);                                        // the tool inserts `system.refunds` here: a clear no
      timeout => system.asks_bank => {                                    // `timeout => system.refunds` is refused: PLAN061 (with a state table: ENT006)
        paid     => end ok verified_by "e2e/withdraw.ts::late_yes";
        not_paid => end err(refused);                                     // inserted here too: somebody asked, and the answer was no
        timeout  => retry max 5 within 1 min else end err(unclear);       // not inserted, and `explain plan` says why
      }
    }
  }
}
```

**Exact rules**

- **PLAN061:** an undo, written or inserted, may follow a `timeout` only after a later call to the same node has given an answer. A retry can give
  it. Another `timeout` is no answer, however often it comes.
- **PLAN062:** a step that calls a `foreign` node needs a `timeout` outcome. For our own stores a covering `on_fault` is enough: there an overrun means
  that nothing was written.
- **Where the thing has a state table, the table decides instead** (D01). ENT006 reports the undo that cannot work. PLAN061 stays silent, and PLAN060 (half-done work)
  is not asked: half done is then a state, and ENT004 makes sure it has a way out. One mistake, one finding.

**Tickets:** N22, N29, R19, R68 - **Pages:** `step-properties.md` 3.3, 3.4 and `:245`, `code-proofs.md` 8.5 and 13

<a id="d22"></a>

### D22 - On its way out: `deprecated until=`

**Adopt on contracts, steps, pages and nodes.**

**Question.** Removal is where models rot. Nobody can say "no new users" or "gone by June".

**Best case for.** One line gives three findings, and the last one says "delete it". 9 of 10 writers produced this very form.

**Best case against.** The new version could say it: `supersedes order_v1 until=...`. And "nobody uses it, delete it" is wrong for a public
interface, whose users are outside the model.

**Why this way.** Things also go away without a successor, which `supersedes` cannot say. The objection about public interfaces became a rule.

```grmb
contract order_v1 : Pii { shape "shop/shapes.py::OrderV1";  versioning(scheme=semver, current="1.4.0", compat=backward);
  deprecated until=2027-06-30 replaced_by=order_v2 because="no currency"; }
flow f_old  : phone_app calls api { sends order_v1;  returns receipt; }    // an old user: fine until the date
flow f_gift : gift_page calls api { sends order_v1;  returns receipt; }    // added today: DEPR002
step system.exports_csv { deprecated until=2027-03-31 because="nobody asks for it";  ... }                  // no successor
```

**Exact rules.** **DEPR002:** a new user (compared with the pinned users in the lock file). **DEPR003:** the date has passed and somebody still uses it.
**DEPR004:** nobody uses it any more, delete it (never said of a public `surface`).

**Tickets:** R20; closes 3 older tickets - **Pages:** `grmb-entities.md` 4.3, `LANGUAGE.md`

<a id="d23"></a>

### D23 - Keep the label chain, allow a list

**`Public < Internal < Pii < Secret` stays. One record may carry several labels.**

**Question.** Is a password "more secret" than an address, or something else?

**Best case for splitting them.** The chain quietly grants: a key service cleared for `Secret` may receive e-mail addresses and nothing objects
(`platform/platform-model.grmb:119`). Only `Pii` has to be erased on request, so the two carry different duties. Research describes labels as a level *plus* a set.

**Best case against.** Real records hold both. A session row has an e-mail and a token, and a flow has one label. Split, the row has no honest
spelling. Lowering a label has no meaning between two things that have no order.

**Why this way.** Several labels on one record remove the pain now without a second kind of order. They come from its fields (D36); a flow without a contract may write a list. The other half, "say `Pii` before `Pii` may rest on a `Secret` node", has
no real case yet. When one appears, reopen this.

```grmb
contract session_row : Pii { shape "auth/db.py::Session";  refresh_token : Secret; }        // e-mail and token: one of its fields is more secret (D36)
flow f_session : auth writes session_store { sends session_row; }                           // cleared like `Secret`, erased like `Pii`
scenario forget_me satisfies person.leaves {
  person.asks_to_leave -> system.forgets -> end ok verified_by "e2e/leave.ts::gone";
  erases Pii everywhere within 30 d;                                                        // now reaches session_store; before, `Secret` hid it
}
```

**Tickets:** N06, N36, R35 - **Pages:** `grmb-entities.md:51`, `language-v2.md:26`

<a id="d24"></a>

### D24 - What goes

Before version 1 is the only free moment. Each dead form costs parser code, a page, a finding and a reader's doubt. I counted every form in three places:
the 15 model files under `design/`, the code examples of the design pages, and the stress model. In `design/` the count is **zero for all of them**.

| Goes | In page examples / stress model | Instead |
|---|---|---|
| `namespace` | 2 / 0 | `module`, and `use ... as` |
| `dimension` | 2 / 0, never built | rows in pack data |
| five test-side V-model levels | 0 / 0 | `verified_by` on the thing itself |
| `boundary ... when "text"` | 8 / 0, removal already ruled | `via "code"` |
| `verified_by X for PART`, and its braces | 29 / 0 | the test on the outcome it proves; `for outage` on a `double` stays |
| bare top-level `never`, `ceiling` | 8 / 1 | the sentence in a claim (D05) |
| `template` | 2 / 0 | `exempt ... at ...` (D18) |
| `decision`, `decides`, `supersedes` | 4 / 0 | a `system_design` row (D11) |
| `bound writers` | only in prose | `only X writes` on the entity (D01) |
| `attr delay` | only in prose | `taken within` on the queue flow (D30) |
| `critical`, `exclusive`, `fails with`, node `key` | 21 / 17 | renamed: D12, D02, D31 |

**Best case against cutting:** `for outage` is how a stand-in proves the failure case, and queue time needs a home. Both stay, under the names above.

```grmb
double fake_bank { unit "tests/fakes.py::Paynet";  stands_for f_bank;
  verified_by "tests/contract/test_paynet.py::answers_match_the_recording";
  verified_by "tests/contract/test_paynet.py::goes_silent_when_told" for outage; }        // the one `for` that stays
```

28 kinds of top-level items become 23, `entity` included. D45 takes two more, after a second look at what the one-page sheet had to leave out.

**Tickets:** N07, R27, R39, R63, R75; closes 2 older tickets - **Pages:** see `07-repairs.md`

## F. Shipping it and running it

One line decides everything in this section: **the language may promise only what a file in the repository can show.** So order, stored
data, versions and alerts get words. Percentages, replica counts and regions stay in their own files, and rule packs compare those files with
the model.

<a id="d25"></a>

### D25 - What tells us in production: `monitored_by`

**Adopt on limits, invariants and requirement rows (D47). Never demanded, never evidence.**

**Question.** A limit can pass every test and break in production. Nothing says who would notice.

**Best case for.** An alert rule in a committed file is a real witness, so it passes the test that ruled out on-call names. 17% of the
serious incidents at Microsoft Teams had no monitor or telemetry, and over 40% of the repair work for late detection was "there was no
monitor". 5 of 5 writers chose this word.

**Best case against.** The design refuses "a clause per concern" (`design-guarantees.md:87`) and names without a witness (`:88`). A command-line tool
has no production alert: frob's own budgets are benchmarks. A label in the alert file could point back at the claim. And demanded alerts end
in noise: 17 of 18 engineers in one study complained of alert fatigue.

**Why this way.** It passes the design's own test, since the alert file is the witness. The word stands where the promise stands, so a renamed limit
cannot leave its alert behind. Because it is never demanded, it cannot breed useless alerts.

```grmb
goal customer { asks_for_money { bound latency <= 1 s monitored_by "ops/alerts.yml::asking_is_slow"; } }
entity payout { in node ledger_db;  holds payout_row;  key payout_id;  only api, payout_svc writes;
  invariant doubt_is_short "no payout is in doubt for 12 h: after 24 h the bank forgets the key"
    verified_by  "tests/test_settle.py::asks_again_every_hour"            // a test shows that we ask every hour ...
    monitored_by "ops/alerts.yml::doubt_older_than_12_h";                 // ... only an alert can show that it worked
}
```
```yaml
# ops/alerts.yml
- alert: asking_is_slow
  expr: histogram_quantile(0.99, rate(ask_seconds_bucket[5m])) > 3        # MON002: fires at 3 s, the limit is 1 s
```

**Exact rules.** **MON001:** the alert is not in the file. **MON002:** it fires later than the limit allows (Unresolved without a pack that can read the file).
Rows in an operations pack, not in the language: **MON003**, an alert named here has no runbook link, or the link is dead.

**Tickets:** N23, N28, N29, R25, R34; closes 1 older ticket - **Pages:** `design-guarantees.md:87-88`, `LANGUAGE.md`

<a id="d26"></a>

### D26 - Stored data moves, and what a rollback would hit

**Adopt: a move may be made by a migration file, and the release report says what blocks a rollback.**

**Question.** An agent can remove a state cleanly from the code while old rows still have it. And in the middle of an incident, "can we go back?"
is asked too late.

**Best case for.** Two thirds of 123 upgrade failures came from two versions disagreeing about data, mostly stored data. Rolling back was the
fix in 22% of the incidents at Teams.

**Best case against.** SQL checkers know migrations better. A file that exists does not prove that rows moved. And a wrong "yes, you can roll back"
is worse than silence: a migration that drops a column changes neither the enum nor the contract, and old code then fails.

**Why this way.** The model knows what SQL checkers cannot, namely that a *state* disappeared. For the rest the answer is honest: the report lists what blocks a
rollback and what it could not see. It never says "safe".

```grmb
entity payout { ...
  states "bank/payout/state.py::State" {
    initial requested by system.records_payout.ok;
    queued -> requested by "bank/migrations/0043_drop_queued.sql";        // `queued` is gone from the enum, but old rows had it
    ... } }
contract payout_row : Pii { shape "bank/shapes.py::PayoutRow";  versioning(scheme=semver, current="2.1.0", compat=full); }
```
```text
$ frob release status
  Going back from 2.1.0 to 2.0.3 is blocked by
    payout.queued       0043_drop_queued.sql rewrote these rows; 2.0.3 still looks for `queued`
    paynet              money already sent stays sent
  Not looked at: 0044_drop_memo.sql drops a column. No model item describes it.
```

**Exact rules.** The left side may name a state that only the last release had; such a past state is left out of ENT003 to ENT007. The file must be seen to write that
table, otherwise Unresolved. **ENT008:** a released state is gone and no line leads out of it. After the next release the line is reported as left over.
Every message about `compat` says it in words ("old code must be able to read new rows"): `full` and `forward` were read wrong by most.

**Tickets:** N12, N25, N29 - **Pages:** `grmb-entities.md:129`, `design-guarantees.md:49, 212`

<a id="d27"></a>

### D27 - The jobs of the release pipeline are steps

**Adopt one kind of step: `job`.** Order claims then hold for a pipeline too.

**Question.** `release.yml` says in a comment that "every publishing job waits" for the crate check (`:19-20`). Nothing checks that. The rules CI001 to
CI017 look at hygiene, none at order.

**Best case for.** Agents edit the code that publishes. One dropped `needs:` ships unchecked packages. At Google, pushes of programs and of
configuration trigger 37% and 31% of outages. One new kind of step reuses claims that exist anyway.

**Best case against.** A claim covers only the jobs somebody modelled. A new publishing job is invisible and the claim still passes. The real file is
also trickier than it looks. `release-macos` names `crates-verify` in `needs:`, but its `if:` begins with `always()`, so a failed check alone would not
stop it. It is safe only because it also demands that `release` succeeded, and `release` waits for the check (`:177-178`).

**Why this way.** Both points became rules: `if:` is read together with `needs:`, through other jobs, and a job that can publish must be a step.

```grmb
step ci {
  checks_crates    { job ".github/workflows/release.yml::jobs.crates-verify"; }
  drafts_release   { job ".github/workflows/release.yml::jobs.release"; }
  adds_mac_files   { job ".github/workflows/release.yml::jobs.release-macos"; }       // `always()`, but it demands `release` succeeded
  publishes_crates { job ".github/workflows/release.yml::jobs.crates"; }              // environment: crates-io
  publishes_wheels { job ".github/workflows/release.yml::jobs.pypi"; }
}                                                                                     // `pypi-macos` is missing here: JOB001
claim nothing_unchecked_is_published {
  ci.drafts_release, ci.adds_mac_files, ci.publishes_crates, ci.publishes_wheels only after ci.checks_crates;
}
```

**Exact rules.** The workflow file is the scenario: nobody writes the pipeline down a second time, so a `job` step stands in no scenario. It counts as used when a
claim names it or JOB001 asks for it. The order is read from `needs:` and `if:`, through other jobs and called workflows. An `if:` that cannot be read is Unresolved.
**JOB001:** a job that can publish (write or `id-token` permission, or a protected `environment:`) is no step.
A row in the CI pack: **JOB002**, a publishing job makes no signature or build record (SBOM, attestation) that a user could check.

**Tickets:** N24, N27, N28, N29 - **Pages:** `rule-families-ci.md:139-155`, `LANGUAGE.md`

<a id="d28"></a>

### D28 - Rollout, replicas and flags

**No deployment item, no flag item.** Packs compare the deployment files with the model. A flag is a permission that ends.

**Question.** Where do percentages, replica counts, health checks, regions and feature flags belong?

**Best case for first-class items.** Flags have a name, a life and two arms. An old flag, used again by mistake, was part of how Knight Capital lost
460 million dollars. Half of Chrome's release flags outlived ten releases. And a node without a deployment file is silently unchecked (`design-guarantees.md:253`).

**Best case against.** Percentages are runtime data, and the design already calls a rollout item "not statically honest" (`:86`). An item for flags would
repeat what a permission with an end date says.

**Why this way.** The language already has every piece. Reading a flag needs a permission (CAP001). An `accept` lets that finding stand until a date, at most
90 days ahead, and the third renewal is an error (EXC020). A date on the permission itself stays refused (`may ... until=`, MDL013), and the planned `gate` item is closed. 4 of 4 readers understood that line, 0 of 4 a separate `flag` item. Where both sides of a flag
matter, the design already has the form: a step with the outcomes `on` and `off`, each of which owes a test (`distributed-stacks.md:31`).

```grmb
accept CAP001 on api for flag.read("fast_lane") at "bank/api/lane.py::fast_lane"      // a rollout: it has to end
  owner=mira until=2027-03-01 because="rolling out the fast lane";
node api : trusted { owns "bank/api/**";  clearance Pii;  config "deploy/api.yaml";
  may flag.read("payouts_off") because="the switch that stops all payouts, kept for emergencies"; }      // a switch: it stays
step system { sends_payout : { ok, refused, timeout } within 10 s { ... } }
```
```yaml
# deploy/api.yaml, compared with the model by a pack
terminationGracePeriodSeconds: 5     # GUAR006: `sends_payout` may take 10 s, so a restart would cut it off
replicas: 3                          # GUAR007: `shared rates = ... : lock(...)` guards one process, here run three
env: [{ name: PAYNET_URL }]          # GUAR009: the code also reads PAYNET_KEY, and nobody sets it
```

**Exact rules.** **GUAR006:** the stop time is shorter than the longest `within`, retries included. **GUAR007:** more than one copy, but state guarded inside one process.
**GUAR008:** a deployment file that no node names. **GUAR009:** a setting the code reads and no deployment file sets.
Print the finished `accept` line in the CAP001 message for `flag.read`: in the first blind test 0 of 5 authors found that form, with the line in front of them 5 of 5 did.

**Tickets:** N47, R21, R22, R75; closes 8 older tickets - **Pages:** `design-guarantees.md:86, 253`, `capabilities.md` 10

<a id="d29"></a>

### D29 - Learning from an incident without a form

**Derive the link, ask for nothing.**

**Question.** Should closing an incident name the statement in the model that was broken or is new?

**Best case for.** An incident is the one free test of the model: it shows which statement was missing or what the language cannot say.

**Best case against.** Nothing can check that the named statement has to do with the incident, so any name passes and "cannot say" becomes the standard
answer. 60% of incidents are not code or configuration bugs. No study shows that such links prevent repeats.

**Why this way.** The ticket already has to name a regression test. If that test stands behind a `verified_by`, the tool can see by itself which statement it proves.

```text
$ frob ticket show 01MB0000000000000000000004                 # an incident
  regression test   tests/prop_payout.py::one_debit_in_any_order      failed before the fix, passes now
  proves            payout.one_debit                                  (from the model, nobody typed this)

$ frob ticket show 01MB0000000000000000000005
  regression test   crates/frob-release/tests/it/upload.rs::resumes   failed before the fix, passes now
  proves            nothing in the model. If the model should have said it, add a line. If it cannot, file what is missing.
```

**Tickets:** N26 - **Pages:** `evidence-classes.md:198-203` (in the design folder of frob's evidence rules)

## G. Words and forms

<a id="d30"></a>

### D30 - The wait in a queue is `taken within`

**Rename one clause. Plain `rate`, `age` and `size` stay as they are.**

**Question.** `attr delay = 30 s` on a flow means "a message waits at most 30 seconds in the queue". 6 of 6 readers took `delay 30 s` as "waits exactly 30 seconds", or as
a minimum, and so did 6 of 6 with `waits 30 s`.

**Best case for writing `<=` on every limit.** `rate 50 req/s` can be a cap, an expectation or a capacity. An agent that guesses wrong writes the wrong limiter.

**Best case against.** A flow's `rate` is its load, not a cap. `<=` turns an estimate into a promise, and `bound rate ... <= ...` already says "cap".

**Why this way.** Bare `rate`, `age` and `size` were read right by all, so only the word that failed changes. A bare `within 30 s` or `delay <= 30 s` is read as a maximum,
but a maximum of what? None of 12 readers could tell from the line when the clock stops: the 3 who saw `within` timed the *write*, and most of the others said
that the text does not say. `taken within 30 s` was read right by 10 of 10.
The tempting way is to reuse `age`, and it is the dangerous one. On a queue 12 of 12 read `age 30 s` as "older messages are not handed out any more". An agent
that believes this writes a worker that drops payouts.

```grmb
flow f_enqueue : api writes payout_queue { sends payout_job;  rate 50 req/s;  taken within 30 s; }   // the load, and the longest wait
flow f_look    : api reads price_cache   { returns price;  age 5 min; }                                // how old an answer may be
flow f_show    : api reads ledger_db     { returns payout_row;  taken within 1 s; }                       // refused: no queue here. `within` goes on the step
flow f_take    : payout_svc reads payout_queue { returns payout_job;  age 30 s; }                    // refused: which of the two do you mean?
```

**Exact rules.** `taken within` stands only on a flow that writes into a node of kind `queue`. The clock runs from the write until somebody has read the message; when several
nodes read the queue, each of them has to be in time. It counts in the sum of D20. `age` on a flow that reads a queue is refused, and the message offers both meanings:
`taken within Q` (it is picked up in time) and `offers retention <= Q` on the queue (it is thrown away after that).

**Tickets:** N05, N42, R18, R62 - **Pages:** `grmb-lexical.md:181`, `LANGUAGE.md`

<a id="d31"></a>

### D31 - Five clearer words, and lists everywhere

**Adopt.** One change set, with a message that names the new form for each old one.

**Question.** Half of the readers or more did not fully understand four forms, and a fifth word (`key` on a node or a `link`) is needed elsewhere. And a list is allowed in some places
and refused in others that look the same.

| Old | Read as | New | Read right |
|---|---|---|---|
| `fails with { a, b }` | "failures it must handle" (4 of 8 wrong) | `fails only with { a, b }` | 14 of 14 |
| `only "f"` on a flow | "only this code uses the flow" | `calls only "f"` - `reads only payout` - `writes only ...` | 8 of 8 |
| `key "payouts.v2"` on a node or a `link` | (clashes with the `key` of an entity) | `code_name "payouts.v2"` | 4 of 4, on a node |
| `exclusive` | "only this step may touch it" | `serialized per account` (D02) | 4 of 4 |
| `critical` | "important" (7 of 8 wrong) | `evidence 2 kinds` (D12) | 7 of 8 |

**Best case against.** Tickets, pages and models all use the old words. Every rename costs a migration and breaks somebody's memory.
**Why this way.** Before version 1 a rename is cheap: in the 15 model files under `design/` only the two level names (27 lines) and one `only "..."` use an old word.
Afterwards it costs every user. Words that were read right stay, also those that look odd (`endorse`, `declassify`). `-!>` was read right as well and still goes, as a second way to say `=>` (D45).

```grmb
scenario ask satisfies customer.asks_for_money fails only with { too_little, forbidden } {
  customer.asks_payout -> system.records_payout => {
    ok, already => end ok verified_by "e2e/ask.ts::on_its_way";           // a list of outcomes
    too_little  => end err(too_little);
    forbidden   => end err(forbidden);
  }
}
flow f_show : api reads ledger_db { returns payout_row, account_row;  reads only payout, account; }     // of contracts, of entities
claim c { ci.publishes_crates, ci.publishes_wheels only after ci.checks_crates; }                                    // of steps
```

**Exact rules.** Two sentences to teach: *where one name can stand, a list can stand. It reads as if the line were written once for each name.*
So `A only after B.o, C.o` needs both. Only a list of what is *allowed* is different (`only support, admin`, `calls only "f", "g"`, `via a, b`): there the list is
the whole set. A name twice in one list is an error; `fmt` keeps the order as written.

**Tickets:** N05, N06, R29; closes 1 older ticket - **Pages:** `LANGUAGE.md`, `grmb-spec.md`, all worked examples (`07-repairs.md` lists the lines)

## H. What real defects ask for

D01 to D31 started from the design. This group starts from the other end: about a hundred real defects that twelve audit tickets in the ledger describe. Two
graders asked for each one whether the language, with D01 to D31, would have caught it. For almost none did the answer change
([08-real-defects.md](08-real-defects.md)). So here the defects ask the questions. The group also answers the design questions that open tickets and pages still
ask; every single one has its line in [09-open-questions.md](09-open-questions.md).

<a id="d32"></a>

### D32 - Every place a step names is reached by the program

**Adopt, in both directions.** A step whose code nothing starts is an Error, and so is a new way in that no step names.

**Question.** The model says `handler "jobs/purge.py::old_accounts"`. The function exists and its tests pass. Nothing ever starts it. Is the step done? And the
reverse: somebody adds a route, and no step of the model knows about it.

**Best case for.** Both graders found the same group: finished, tested and never reached (9 of 99 defects by one count, 8 of 106 by the other). A whole sign-in
system that nothing uses (BSGQXJJ), finished pages without a route (VWSJX8H), a purge of old accounts that no timer starts (F18KDVY), three components that
nobody calls (KQSJFAK). A step bound to dead code makes a model that is green and wrong.

**Best case against.** A lint that looks for unused code finds all four, and also the dead code that no model names. For the sign-in system the old lint had
even reported it, and somebody waived the finding. And a tool can only see how a framework starts a handler when it has a table for that framework. Today there
is one kind, HTTP (`crates/gob-frameworks/src/port.rs:14-18`), and the checker does not read it yet (`links.md:70`).

**Why this way.** One walk serves both: from whatever starts the program to everything that can run. The lint uses it for all code and can be waived like any
lint. But where the *model* names the place, somebody has promised a step, and there is no waiver. The honest word is then `planned` (D41), and that is counted
as owed. The reverse direction was planned already (`port-unmodelled`, `boundaries.md:101`), but it hung on the word `consumer`, which D31 took away. Now the
steps say which ways in are known. Without it, WHO005 and `limit` (D40) would judge only the doors that somebody has written down.

```grmb
node worker : trusted { owns "jobs/**";  clearance Pii;  config "deploy/worker.yaml"; }              // the file that starts it: its command is an entrance
actor night : timer { attr period = 1 d; }
step night { strikes { handler "jobs/night.py::run"; } }                                             // a timer's place must stand in a schedule
step system {
  purges : { ok, none } idempotent within 5 s { handler "jobs/purge.py::old_accounts";
    ok, none verified_by "tests/test_purge.py::removes_old_ones"; }
  // PLAN046  `old_accounts` has tests, but no route, command or timer reaches it. Call it, or write `planned` in front of the place
  prints_label : { ok } within 1 s { handler planned "jobs/label.py::pdf";
    ok verified_by sorry; }                                                                          // honest: not connected yet
}
link taxes : plugin { from "shop/plugins.py::load_all";  to "plugins/tax.py::run";                   // found by name in a folder: the tool cannot see it
  assumed because="everything in plugins/ is loaded" owner=mira until=2027-06-30; }
exempt PLAN057 at "shop/health.py::live" owner=mira because="only the load balancer asks, and it learns nothing";     // a way in that is no step
```

**Exact rules**

- **What starts a program:** a declared command (`[project.scripts]`, `[[bin]]`, `bin` in `package.json`), the command in a node's `config` file, the page a
  browser loads, a schedule, a job of a workflow; for a library, what its `surface` shows.
- **What counts as reached:** `api`: registered as a route of the app that is started. `cli`: a declared command. `ui`: drawn from a page that has a route.
  `topic`: a running reader has subscribed. `job`: in a workflow that something triggers. `handler`: called from one of these, and a timer's from a schedule.
- **PLAN046** when nothing leads there. An `accept` is refused, and the message offers `planned`. (The same pattern as missing evidence, `debt-forms.md:127`.)
- **Unresolved** when the framework has no table (`no-route-table`), the node has no start (`no-start`: "name the file in `config`"), or the walk meets a call it cannot
  follow (`unresolved-edge`; the names are from [D52](../../shared/open-points-2026-12/03-language.md#d52)). A `link` closes the gap. A `link` over a gap that the tool can see by now is reported as not needed. A table gives Errors only after it has passed its collection of
  false alarms.
- **PLAN057:** a route, a subscription or a command of the running program that no step names. (Planned until now for any public code, and switched off; the
  ways in are the part that matters.) Asked of nodes that take a flow from a less trusted one, and of the commands of a node with a `cli` step. What is there on
  the day the rule arrives goes into the `baseline`; a new one is an Error. (Jobs that publish have the same rule: JOB001, D27.)
- **VMOD025:** the running program reaches a `double` or code from the test tree.

**Tickets:** N31, N32, R53, R60, R72, R77; closes 1 older ticket - **Pages:** `links.md` 3, `reach-rules.md`, `grmb-rules.md`

<a id="d33"></a>

### D33 - A test comes in where the user comes in

**Adopt for everybody.** The switch `[grimble] reach` goes.

**Question.** `verified_by` names a test. Must it use the real entrance, or is it enough that it calls the function?

**Best case for.** The green tests in the audits had built a world of their own. A system test started its own app with made-up routes and never touched the
real ones (F18KDVY, SIT-012). A command was broken although every function below it was covered (the same ticket). A lockout test counted wrong passwords
through a function that no route ever ever calls for that kind of request (PRGDJ7B H3-1). A switch that is off protects nobody, and an agent that wants green
never turns it on.

**Best case against.** Reading tests is the least finished part of the checker. Only the row for single components is built, and a test that goes in through
HTTP or a started process counts as "reaches nothing" (`reach-rules.md:11-15`). Tests through the whole system are slower and fail by chance more often; Google
keeps them for risks that small tests cannot show (*Software Engineering at Google*, chapter 14). So ask for them only where somebody wrote `evidence 2 kinds`.

**Why this way.** The objection is about the tool, so the tool carries it and not the project: each row of the table counts for everybody from the day its
reader has passed its collection of false alarms. Until then `check` says in one line what it did not look at. Small tests lose nothing: the outcomes of a step
are still shown by tests that call the function. Only the end of a scenario needs the entrance. And a test that prepares a world the program can never produce
shows nothing about the program.

```grmb
step system.signs_in : { ok, wrong, locked } serialized per account within 300 ms {
  api "auth/routes.py::sign_in";
  ok, wrong verified_by "tests/test_auth.py::right_and_wrong";                     // may call the function
  locked    verified_by "tests/test_auth.py::locks_after_five";
}
scenario guesser blocks crook.guesses_a_password {
  customer.types_password -> system.signs_in => {
    wrong, locked => end ok verified_by "e2e/auth.spec.ts::five_wrong_ones";       // must type into the real page
    ok            => end err(in_it);
  }
}
```
```python
def locks_after_five(client):
    for _ in range(5): lockout.record_failure("ana")     # VMOD018: prepares with `record_failure`, which the running program never calls
    assert client.post("/sign-in", json=ANA).status_code == 423
```

**Exact rules.** Nothing is written for this.
- A test on an outcome of a step calls the step's function, or comes in further out.
- A test on the end of a scenario comes in at the place of the first step. `api`: through the app that the program starts, not one that the test puts together.
  `ui`: on a page opened by its route. `cli`: at least one test for each command starts the installed command; the others may use the framework's runner.
  `topic`: by a message. A timer: by the scheduled function.
- Preparing: a call that changes something must go to code that the program reaches itself (D32). Rows that the test puts straight into the store stay allowed
  and are reported as `seed: inserted` (`evidence-foundations.md:179`).
- The wrong way in is VMOD018, an Error. A way the tool cannot follow is Unresolved and names the call where it stopped. The way out is `verified_by sorry`.

**Tickets:** R54, R55, R56, R57, R58, R59, R84 - **Pages:** `reach-rules.md` 2, `evidence-foundations.md` 6, `LANGUAGE.md`

<a id="d34"></a>

### D34 - A failed call may not look like an answer

**Adopt one rule and one line.**

**Question.** Code catches an error, writes a log line and goes on. The model says `ok`. Who notices?

**Best case for.** An audit found exactly this. Sending a notification failed, the function returned nothing, and the alerts were marked as sent (4QW70Y2
F-183). In another one the health page said "ok" while a dependency was down (PRGDJ7B H3-6). Researchers in Toronto studied 198 failures of five distributed
systems. A simple check of the error handlers would have prevented over 30% of the catastrophic ones, and it found 143 bugs and bad habits in nine systems (Yuan
et al., 2014). Today's lint lets a handler pass as soon as it logs (`crates/grimble-lints/src/err.rs:31-32`).

**Best case against.** That checker needed no model, so a lint is enough. With the model, every fallback, cache miss and clean-up becomes a finding, Python
seldom says what can be raised, and a word for "best effort" gets pasted everywhere. An `exempt` on the lint says the same.

**Why this way.** The rule does not ask what may be raised. It looks only at code that catches the failure of a call that a flow stands for: few places, and
each can be judged. The model adds what a lint cannot know, namely which calls matter and what counts as an answer. So one sentence is enough: *a failed call
may not end in an outcome that the same call also gives when it works.* This also catches the mix-up behind D21: "the bank did not answer", booked as
`declined`. Doing without the call on purpose is behaviour, not an exemption. So it is a line of the step, and it owes a test. 6 of 8 writers wrote nearly this
line on their own.

**What it does not catch.** The line itself can be wrong. Who writes `f_mail fails => ok` where the mail is the whole point of the step has written the defect
down in plain words. A reviewer can read it there, a tool cannot. And a health page is looked at only when it is a step: a page that speaks for other services
should be one, a page that only says "I am alive" may be exempt (D32).

```grmb
step system.places_order : { ok, already, later } idempotent per order within 800 ms {
  api "shop/order.py::post";
  "shop/db.py::Busy", 503 => later;                                          // which failure in the code becomes which outcome
  f_mail fails => ok because="the page shows the order, the mail is an extra" verified_by "tests/test_order.py::mail_is_down";
  ok, already verified_by "tests/test_order.py::places_one";
  later       verified_by "tests/test_order.py::ledger_is_busy";
}
```
```python
try: bank.charge(order)
except BankError:  log.warning("charge failed")     # PLAN047: goes on to `ok`, like a charge that worked
except BankSilent: return DECLINED                  # PLAN047: `declined` is what the bank's "no" gives. Silence is not a "no"
try: mail.send(receipt)
except MailError:  log.warning("no receipt")        # fine, the line above says so
```

**Exact rules**

- Each way out of a handler must (1) let the failure go on, then `on_fault` takes it, or (2) repeat the call as a `retry` of the scenario says, or (3) end in an
  outcome that the call cannot give when it works. Anything else is **PLAN047**. Returning nothing or a default counts as going on. Empty `catch`, `suppress`,
  and a result or promise that nobody reads are handlers too.
- **Unresolved** when the handler calls something the tool cannot follow and both ends are possible.
- `FLOW fails => OUTCOME because=... verified_by ...;` allows one flow. It is refused when a `states` line depends on that write. A line for a failure that the code
  does not hide: "take it out".
- Lines for the code's own errors: `SOURCE, ... => OUTCOME;`. A source is an error type in quotes, a status number, or `FLOW fails`. `else => OUTCOME;` takes
  everything else. Nobody has to write such lines. Who writes one for an error type or a number writes them all (PLAN041); a `FLOW fails` line may stand alone.
  And a list of a foreign node's answers ends with `else` (PLAN044): tomorrow it may answer something new.

**Tickets:** N29, N33, N34, R70; closes 2 older tickets - **Pages:** `planning-binding-and-chains.md` 14.4, `planning-ambient-faults.md`, `lint-classification.md`

<a id="d35"></a>

### D35 - One promise, two places in the code

**Adopt.** A list of places means: in each of them.

**Question.** A header name stands in the browser code and again in the server. A picture is computed by fast code and, where that does not run, by a second
version. What ties the two together?

**Best case for.** A fallback accepted buffers of the wrong length that the fast version refuses (EJK6SE6 H3-1). A second drawing engine had six of nine
functions (X0QQ0NM H4-5). In five systems studied in Munich about half of the copied pieces of code differed, and nearly every second unintended difference was
a fault (Juergens et al., 2009). The model is the one file that sees both languages.

**Best case against.** It helps only for pairs that somebody lists. Each place with tests of its own can be green while the two still differ. One generated side
is always better. And a `double` with a shared test exists already.

**Why this way.** All of this is true, and none of it is a reason to have no form. A `double` stands in for something in tests; a fallback runs at the customer.
The form costs no word, because rule 2 of the sheet already says it: a list reads as if the line were written once for each name. Six of six readers understood
it. The generated case gets its own message: take it out.

```grmb
contract csrf_header : Internal { shape "web/api.ts::CSRF_HEADER", "api/csrf.py::HEADER"; }        // the same text in both places
contract grid_state  { shape "web/grid.ts::State", "wasm/grid.rs::State"; }             // the same names
step system.fills_grid : { ok, bad_length } within 16 ms {
  handler "wasm/noise.rs::fill", "web/noise.ts::fill";                                  // two versions of one step
  ok         verified_by "web/noise.spec.ts::same_cases_in_both";                       // a test that runs both counts for both
  bad_length verified_by "wasm/noise.rs::refuses_a_short_buffer";                       // Error: nothing shows `bad_length` at "web/noise.ts::fill"
}
```

**Exact rules.** `shape A, B`: a constant has the same value in both, an enum the same values on the wire, a record the same field names and the same "may be
missing". Names are compared as they are sent (a rename in the code is followed, camelCase is not guessed). **FLOW022:** they differ; the message shows both.
**FLOW023:** one is generated from the other or imports it: take it out. A file the tool cannot read is Unresolved. A list after `handler`, `api`, `cli`, `ui`,
`topic` or `job`: every outcome owes a test at each place, every promise holds at each, and each must be reached (D32). If one of them can give an outcome that
the other cannot, they are two steps.

**Tickets:** N35, R61 - **Pages:** `grmb-entities.md` 4.3, `LANGUAGE.md`

<a id="d36"></a>

### D36 - The label stands on the contract, and a field may differ

**Adopt.** A flow with a contract writes no label.

**Question.** A password hash stood in the audit log and an e-mail address in the key of a cache (BSGQXJJ). A filter hid secrets in the text of log lines, but
not in their extra fields (F18KDVY). Labels stand on flows and nodes. Who sees a field?

**Best case for.** Secrecy belongs to the data, not to the wire. Typed again on every flow, a label drifts, and the cheapest way to silence a finding is to type
a lower one. All 8 writers put the label on the field, as `password_hash : Secret;`. Meta labels data down to the column and checks where it goes, into logs too
(2024). The idea that the label sits on the place that stores the data is older (Myers and Liskov, 2000).

**Best case against.** To see the hash in the log, a tool must follow values through dictionaries, database rows and JSON. In Python and TypeScript it will
often lose them. A `SecretStr` in the code hides the value right where it would leak, and a small lint does the rest. The owner's own models have only
`Internal` flows, so nothing would fire there.

**Why this way.** The label moves to the contract in any case: one fact, one place. The field line is worth having before any value is followed, because a flow
that carries the whole record now counts as `Secret`, and a receiver without clearance turns red. 4 of 4 fresh readers found that error in the snippet below.
Following starts from the few places that read a labelled field or hand on the whole record, not from all data, and a lost value is reported only if it can
still reach a log or a key. That replaces the planned `taint` item (`capabilities.md:371-392`), which could only say "source and sink are connected somehow".

```grmb
contract account_row : Pii { shape "shop/models.py::Account";
  password_hash : Secret;                                                   // more secret: a flow with this record counts as `Secret`
  account_id    : Internal because="a number, our logs need it"; }          // less secret: owes a reason
contract account_card : Pii { shape "shop/shapes.py::AccountCard"; }        // the same person, without the hash
flow f_rows : api reads db   { returns account_row; }                       // fine: both are cleared for `Secret`
flow f_card : web calls api  { sends Internal;  returns account_card; }     // without a contract the flow says the label
flow f_bad  : web calls api  { sends Internal;  returns account_row; }      // FLOW001: `web` is cleared for `Pii`, this record is `Secret`
```
```python
log.info("left", extra={"id": acc.account_id})      # fine
log.info("left", extra=asdict(acc))                 # FLOW025: the record carries `password_hash` into a log
cache.set(f"session:{acc.email}", sid)              # FLOW025: `Pii` in a key
db.add(AuditRow(note=f"was {acc.password_hash}"))   # FLOW025: `Secret` in a field of a record that is `Pii`
```

**Exact rules**

- `contract NAME : LABEL { shape ...;  FIELD : LABEL; }`. A contract that a flow or an entity uses needs a label. It holds for every field without a line of its
  own. For a flow the record counts as everything in it together. So a session row is `: Pii` with `refresh_token : Secret;`, and needs no list (D23). A field
  that the shape does not have is an Error.
- `sends order_v2;` and `holds order_row;`: the word `contract` and the label go. A label beside a contract is refused: "it stands on the contract".
- File names, command lines, web addresses and the keys of a cache or a queue count as `Internal`, whatever the store itself may hold. So does a log, unless the
  model has it as a node with a flow: then the flow says it. **FLOW025:** a more secret value arrives there, or in a field of another record with a lower label
  (the hash in the audit log). Error when seen, Unresolved when the value is lost on a way that still leads there. Only a `declassify` boundary lowers a value.
- Who receives is asked for a clearance, not who sends. So what a person types on a page keeps its label: `password : Secret;` stands in the contract of the
  request too, although `web` is cleared for `Pii` only.
- **FLOW026:** a field has no line although its name stands on the list of usual secrets (`password`, `token`, `secret`, `api_key`; pack data), or the code
  compares it with a more secret field or fills one from it. Any label answers it. The tool asks, it does not guess. (All three authors of the last test with
  the sheet forgot the label of a typed pickup code; nothing else would have told them.)

**Tickets:** N29, N36, N37, R64, R67; closes 1 older ticket - **Pages:** `grmb-entities.md` 4.2 and 4.3, `capabilities.md` 9, `boundaries.md:206-207`, `grmb-grammar-scoping.md:129`

<a id="d37"></a>

### D37 - `only` says who may add, change and delete

**Adopt three verbs.** `writes` stays and means all three.

**Question.** An audit log may only grow. Only a night job may remove old holds. `only api writes` allows both of them everything.

**Best case for.** The owner's list asked for it, a dataset with `append_only` (30PKJ08, done in version 1 only). PostgreSQL grants adding, changing and
deleting separately, so the database itself can stop it, and OWASP asks for a database account that can only write log lines.

**Best case against.** An invariant "lines are never changed", `enforced_by` the grant and `verified_by` a test, says it today. `only api adds` beside `only api
writes` gives an agent two lines to choose from. And erasing and migrations must be able to rewrite such rows.

**Why this way.** The sentence of an invariant is text. The tool cannot know that it means "only add", so it cannot look for an `UPDATE` in the code. The verbs
can be compared with the code. They are no second spelling either: `writes` is short for all three, and beside one of them it is refused. All 6 readers who saw
such a pair got it right.

```grmb
entity audit_line { in node ledger_db;  holds audit_row;  key line_id;
  only api adds enforced_by "migrations/003.sql::audit_grants";               // nobody changes a line, nobody deletes one
}
entity invoice { in node ledger_db;  holds invoice_row;  key invoice_id;
  only api adds, changes;
  only night_job deletes;
}
exempt FLOW013 on audit_line owner=mira because="the law keeps these lines for ten years";     // personal data that nobody may delete: say why
```

**Exact rules.** Verbs: `adds`, `changes`, `deletes`; `writes` is all three. A verb that no line names is forbidden to everybody. ENT001 (somebody else does it)
and ENT002 (listed, never does it) are reported per verb. `INSERT` adds, `UPDATE` changes, `DELETE` and `TRUNCATE` delete, `INSERT ... ON CONFLICT DO UPDATE` adds
and changes. A call that can be either, such as `save()`, needs both verbs. A write the tool cannot classify is Unresolved. A `states` table needs somebody who
`changes`. Migration files may do what `only` forbids. `erases Pii` that meets an entity which nobody deletes or changes is FLOW013.

**Tickets:** N29, N38 - **Pages:** the new entity page, `design-guarantees.md` 7

<a id="d38"></a>

### D38 - Time moves things too

**Adopt.** `held -> expired after 15 min`, with the place where the code holds the number.

**Question.** A held seat is free again after 15 minutes, a reset link dies after an hour. No step of ours does that. The `states` table knows steps and
migration files only.

**Best case for.** The other ways are blind. A job that sweeps is another run, so on the path hold, wait, pay the thing is still `held`, and nobody asks what
paying does now. A check in the code is worse: then no line is needed at all, and the greenest model leaves the state out. Kleppmann shows what happens when a
holder goes on after its time is up: the thing it writes to must refuse (2016). OWASP asks for time limits on every session.

**Best case against.** Nothing moves by itself. Something reads the clock and refuses, or a job writes the new state, and both are steps with lines. Lamport
shows that time needs no notation of its own (2005). And between two clicks of a user any time may pass, so there the number changes nothing.

**Why this way.** The last point is true, and it is the reason for the line: because any time may pass, every step that meets the thing after a pause needs an
answer for `expired`. The line forces that question. The number is used three times: against the constant in the code, against a store that may forget sooner,
and inside our own chain, where D20 adds up whether the time can be reached.

```grmb
entity hold { in node db;  holds hold_row;  code_name "holds";  key hold_id;  only api, sweeper writes;
  states "shop/hold.py::State" {
    initial held     by system.holds_seat.ok;
    held    -> sold  by system.sells_seat.ok;
    held    -> held  by system.sells_seat.declined;
    held    -> expired after 15 min enforced_by "shop/hold.py::HOLD_FOR";
    expired -> expired by system.sells_seat.too_late, system.sweeps.ok;       // asked for by the line above: what does paying do now?
    sold    -> sold    by system.sells_seat.already;                          // the user was away: another window may have paid
    final sold, expired;
  }
}
entity invoice { in node ledger_db;  holds invoice_row;  key invoice_id;  only api adds, changes;  only night_job deletes;
  states "shop/invoice.py::State" {
    initial open       by system.writes_invoice.ok;
    open     -> closed by system.closes_invoice.ok;
    closed   -> erasable after 3653 d enforced_by "jobs/purge.py::KEEP";      // a duty to keep: before that nothing may delete it
    erasable -> gone   by system.purges.ok;
    final gone;
  }
}
```

**Exact rules**

- `A, B -> C after Q enforced_by "place";`. The clock starts when the thing came into `A` or `B`. The place is the constant, the setting, or the function that
  uses it.
- **Wherever a number of the model has an `enforced_by` place, the tool reads the number there.** It must be equal for `after` and `limit` (D40), and not larger
  for `within`, `taken within` and `offers retention <=`. Another number is VMOD024 with the reason `other-number`; a value the tool cannot read is Unresolved.
- **The walk of D01.** Before a step of a person, a device, another system or a timer there was a pause. So the set of possible states grows by everything the
  table can reach from it, by time or by another run. Within our own chain only time counts, and only when D20's sum reaches it. A missing answer is ENT007, as
  before. (This closes most of the gap that D01 admits; two runs at the same moment stay with RACE009.)
- A state that only time leads to need not be in the code's enum. A sweeper that rewrites rows gets a line that stays in the state.
- A test on an outcome that only time makes possible must move the clock (`freezegun`, fake timers, `tokio::time::advance`, a `now` that it passes in) or insert
  an old row; else VMOD018 `clock-not-moved`.
- **ENT011:** the store `offers retention <=` less than the table needs. There is no `>=`: "keep for ten years" is the pair of lines above. 4 of 4 readers said
  that a closed invoice may not be deleted after two years.

**Tickets:** N39, N40, R58, R64; closes 1 older ticket - **Pages:** the new entity page, `design-guarantees.md`

<a id="d39"></a>

### D39 - A life that is not stored

**Adopt.** `entity` may live `in memory of` a node. This completes D01 and changes D03.

**Question.** A drawing loop stops and never runs again. A key counts as pressed for ever (JDNWN5E). These things have a life too, but no row in a table.

**Best case for.** Two audits asked for it. `shared` knows a lock and no states, `entity` wants a key, and telling people to invent a key teaches them to write
false models. The React guide gives the same advice for code: one status with a fixed set of values, not several flags that can contradict each other.

**Best case against.** Both examples are circles without an end. ENT004 demands an end, so people would write `final stopped;` and declare the bug as the
design. Key, owner and migration mean nothing here. MongoDB gave up comparing the inner state of a running server with a model after ten weeks (Davis et al.,
2020).

**Why this way.** MongoDB compared recordings of a running server. Here the assignments in the source are compared with a table, which is the easy half. And
ENT004 gets the sentence that fits: without a `final`, every state needs a way back to the first one. That is what the pressed key does not have. The stopped
loop is only half caught: a function that was handed in threw, and no line of a table shows that. It needs its `on_fault` and the test that this owes.

```grmb
entity frame_loop { in memory of web;                                 // one for each running copy
  states "web/loop.ts::Mode" {
    initial stopped;                                                  // no `by`: every start of the program begins here
    stopped -> running by "web/loop.ts::start";
    running -> hidden  by "web/loop.ts::on_hide";
    hidden  -> running by "web/loop.ts::on_show";
    running, hidden -> stopped by "web/loop.ts::stop";                // without this line, ENT004: no way back to `stopped`
  }
}
```

**Exact rules.** `in memory of NODE` stands where `in node STORE` stands. There is one per running copy, or, with a `key`, one per key in each copy. `holds` is
optional. `only`, `owner` and migration lines are refused. `by` takes an outcome of a step or a quoted function. A restart leads back to `initial`. ENT003 to
ENT007 and ENT009 work as for stored things. An entity in a store still needs its `key`. `shared` keeps one question: which lock guards this variable?

**Tickets:** N41 - **Pages:** the new entity page, `concurrency.md:66-79`

<a id="d40"></a>

### D40 - Strangers meet a limit, and a step says who may

**Adopt.** Every boundary that lets less trusted senders in has a `limit`. Every step right behind it names who may.

**Question.** A public route wrote a row for each request, with no limit (PRGDJ7B H3-2). A lockout by address existed only in the documentation (BSGQXJJ). A
limit refused the one program that was meant to call it, and a test demanded that (F18KDVY, UT-1308). None of these numbers stood in a model.

**Best case for.** Today a `rate` is demanded only from `foreign` nodes. A shop's own browser front is `authenticated` and is never asked. And a step without
`only` looks the same as a step where somebody forgot it. Decide by permission, wrote Saltzer and Schroeder in 1975: a mistake then shows up as a refusal and
gets noticed. Since version 5.1 Django can demand a login everywhere, and a public page has to say so.

**Best case against.** A demand cannot add a guard. It adds a sentence, and an agent writes the cheapest one: a limit of a million, every actor allowed.
Requests per second are a poor measure of load, because the cost of a request drifts (Forero Cuervo, Google, 2016). For queues, waiting time is the better dial
(Nichols and Jacobson, 2012). And RoleCast found missing checks from the code alone (Son et al., 2011).

**Why this way.** A number alone is indeed worth nothing. So a `limit` names the place that holds it: the two numbers are compared, the way in must go through
that code, and a limit below the load of a known caller is an Error. That is the case from the audit. Queues get no limit: `taken within` (D30) and an outcome
such as `full` say it better. Public on purpose is one `exempt` line with a name and a reason. The owner's own models need no new line for either rule.

```grmb
flow f_ask    : web    calls api { sends request;  returns answer;  rate 3 req/min per customer; }        // `rate`: the load we expect (D30)
flow f_backup : backup calls api { sends alert;  rate 10 req/min; }
boundary b_ask endorse f_ask for sends : authenticated -> trusted {
  via "shop/parse.py::request";  verified_by "tests/test_parse.py::bad_ones";
  limit 5 req/min per customer enforced_by "shop/limits.py::ASK" verified_by "tests/test_limits.py::the_sixth_is_refused"; }
boundary b_alert endorse f_backup for sends : foreign -> trusted {
  via "ops/alert.py::parse";  verified_by "tests/test_alert.py::bad_ones";
  limit 5 req/min enforced_by "ops/alert.py::INGEST" verified_by "tests/test_alert.py::the_sixth_waits"; }    // FLOW024: the backup sends 10 a minute
step system.resets_password : { ok } within 300 ms { api "auth/reset.py::ask";  ok verified_by "tests/test_reset.py::always_ok"; }
exempt WHO005 on system.resets_password owner=mira because="who forgot the password cannot sign in first";
```

**Exact rules**

- `limit Q [per K] enforced_by "place" verified_by "test";` stands in an `endorse` boundary `for sends`. One `for returns` takes the answers to our own calls
  and needs none. Missing: **FLOW003** (which asks for a `rate` today, and only from `foreign` nodes). The numbers are compared as in D38. A limiter that the
  code of this way in does not go through is VMOD024. **FLOW024:** the `rate` of a flow is above the `limit` of its boundary; asked only when both have the same
  `per`.
- **The test of a limit gets there by asking too often,** through the way in. One that sets the counter itself is VMOD018. That is how the lockout of PRGDJ7B
  H3-1 passed: its test raised a count that no route of that kind ever raises.
- Who has not signed in is counted by the network address. That needs no word: `per caller.address`, a field of a contract whose shape is the one class that
  finds the address out. A limiter that takes the address from somewhere else is VMOD024. (An audit called wrong addresses its worst finding, BSGQXJJ.)
- **WHO005:** a scenario reaches our step directly after a step of a person, a device or another system, on a node that takes flows from a less trusted one; the
  step changes something or returns `Pii`; and it names nobody. Not asked in `blocks` scenarios, nor after a timer. Where the request carries the key of
  somebody's thing, WHO004 asks first.
- When the limiter stands in front of the step, the refused request is no outcome of the step.

**Tickets:** N29, N40, N42, N43, R77; closes 1 older ticket - **Pages:** `boundaries.md`, `flows-v2.md`, `use-case-modeling.md`

<a id="d41"></a>

### D41 - Not written yet: `planned` before the place

**Adopt.** One mark for every quoted place. No typed fields in the model.

**Question.** The model comes first and the code later. What does a place look like that does not exist yet? Today there are four answers: a missing test file
is silently fine (`grmb-selectors-exceptions.md:384`), any other missing place is an Error, an `accept` parks it, and `sorry` covers a whole body. In one
project, binding half of a file raised one rule and binding all of it raised 207 findings of another (TZMSBD0).

**Best case for typing fields in the model.** The model already speaks of fields: `key order_id`. Before there is code, a typing error there is just text. A
design needs a place where the data is described first.

**Best case against.** Such fields are a second copy, and copies drift. In a survey of practitioners 68.5% called outdated models a bad or terrible problem
(Forward and Lethbridge, Ottawa, 2008). The languages for this exist, OpenAPI, protobuf and SQL, and they can be written before the code.

**Why this way.** What is missing is one honest mark, not a type system. Everybody understood `planned "place"` (3 of 3), nobody fully understood `sorry
"place"` (0 of 5). So `sorry` stays the word for a proof that is owed. The parser knows `planned "test"` already, after `verified_by`, where `sorry` replaces
it. And a rule for "built, but still called planned" exists for items of the plan (WORK002, `work-truth.md:110`). A map between model and code may have gaps as
long as the tool says which (Murphy, Notkin and Sullivan, 1995).

```grmb
contract refund_order : Pii { shape "api/openapi.yaml::components.schemas.Refund"; }              // a schema file, written before the code
contract refund_row   : Pii { shape planned "shop/models.py::Refund" until=2027-03-01; }
entity refund { in node db;  holds refund_row;  key refund_id;  only api adds; }                  // `refund_id` is checked as soon as the class exists
step system.gives_refund : { ok, too_late } serialized per order within 300 ms {
  api planned "shop/refund.py::post";
  ok, too_late verified_by sorry;                                                                 // the proof is owed as well: another debt, another word
}
```

**Exact rules**

- `planned` stands before any quoted place except a test. It takes the keys of `sorry` (`because`, `until`, `owner`, none required) and counts like
  it: listed as owed, and a release stops at it.
- A place without the word that leads nowhere is an Error, the same in every slot, tests included.
- A planned place that exists and, for a step or a page, is reached (D32): WORK002, "take the word out".
- A check that needs the missing code is not judged. It appears once under the planned place, with a count, so that half a model gives one line and not 207.
- A `shape` may be a piece of a schema file (ST0KS1S). `delivers` (`work-truth.md:43`) stays for what is no place: a rule, a verb, a pack.

**Tickets:** R40, R41, R42, R43, R44; closes 1 older ticket - **Pages:** `grmb-selectors-exceptions.md:384`, `debt-forms.md`, `work-truth.md`, `evidence-foundations.md` 3

<a id="d42"></a>

### D42 - What a person does by hand: `by_hand "files"`

**Adopt for files that the program reads. Nothing else.**

**Question.** A rule author lets the tool write a draft, edits the file, then runs the test. The step in the middle is on no page and in no command, so the
model leaves it out (88MA93C, N396TH0).

**Best case for.** Without that step the chain is wrong: a draft is written, and the next moment it passes. Cut into two scenarios, no sentence with `only
after` can reach across, because it holds on paths. Notations for business processes have a "manual task" for this.

**Best case against.** A scenario is what the tool can walk. It cannot see somebody editing. A word for it is a way out: every step without code becomes "by
hand". If the act matters, let the program record it.

**Why this way.** Zave and Jackson drew the line in 1997: describe what both sides share. A file that the program reads is shared, and the tool can check that
it is there and that something reads it. A phone call is not shared. There the chain ends, and what comes next is a goal of its own.

```grmb
step author { asks_for_draft { cli "src/cmd/rule.rs::new"; }
              fills_it_in    { by_hand "rules/**"; }
              tries_it       { cli "src/cmd/rule.rs::test"; } }
scenario write_a_rule satisfies author.has_a_rule fails only with { still_wrong } {
  author.asks_for_draft -> system.writes_draft -> author.fills_it_in -> author.tries_it -> system.runs_rule => {
    ok     => end ok verified_by "tests/it/rules.rs::draft_edit_test";        // the test edits a copy of the file
    failed => end err(still_wrong);
  }
}
```

**Exact rules.** `by_hand "GLOB";` stands in a step of a person or another system, where `ui` would stand. No file matches: the usual Error for an empty place.
**PLAN048:** no later step of the scenario reads such a file; the message says so in full, because none of the readers expected this. A path that is put
together while the program runs is Unresolved. Beside `ui`, `cli` or `api` it is refused: then the program is the way in.

**Tickets:** R45, R46 - **Pages:** `use-case-modeling.md`, `grmb-planning-grammar.md`

<a id="d43"></a>

### D43 - `never` means everything that runs

**Adopt the strong promise for the plain sentence.** The weaker one says `itself`.

**Question.** `never report uses net.connect`. Somebody hands `report` a function that sends data, and `report` calls it. Is the sentence broken?

**Best case for "yes".** `never` is the one line that people trust without reading code. All 5 readers said it is broken. Today such a call belongs to no
permission, so the claim does not even notice it. Call graphs for Java miss a median of about 12% of the calls that really happen (Sui et al., 2020), so what
the tool cannot follow has to be said.

**Best case against.** Nobody can keep that promise. Every published function that takes a function fails it. A claim that is always "cannot tell" gets ignored,
and the cheapest green is to delete it. And an analysis that leaves nothing out usually becomes useless, so Livshits and others ask tools to say plainly what
they leave out (2015).

**Why this way.** A plain sentence must mean what readers take it to mean. The strong promise can be shown where it matters, because the tool sees who hands
functions in. The permission is asked where the function was *written*; the claim looks at everybody who hands one in. What is left over is reported, and one
line can close it. Who wants less says so, with a word that 3 of 4 readers got right.

```grmb
claim quiet { never report uses net.connect; }                   // also not through a function that somebody hands in
claim own   { never sorter itself uses net.connect; }            // only what `sorter` does or picks itself; what callers hand in is theirs
node sorter : trusted { owns "lib/sort/**";  clearance Internal;  surface "lib/sort/api.py::*";      // published: some callers we never see
  callback less bound none at "lib/sort/api.py::sort_by" because="it only compares two values"; }    // with this line the strong promise could be shown too
```
```python
def each(rows, f): [f(r) for r in rows]        # in `report`
each(rows, lambda r: post(URL, r))             # in `api`. The permission is asked of `api`, and `quiet` is broken: the message names this line
```

**Exact rules.** A function value is charged to the node that wrote it (CAP001 there). This closes the 234 functions with an unknown function value and the glob
exceptions for them (7Z3BNBX), and it replaces the rule in `callback-bounds.md:26` that charges the caller. `never N uses A` fails when somebody the tool can
see hands in something that does A. It is Unresolved when a creator cannot be seen: a published function, code loaded by name. A `callback ... bound ...` row closes
that. `never N itself uses A` asks only about what N owns and picks. If an assumption stands in the chain, the claim prints "holds, assuming ...". Code built
while the program runs, and native code from outside, can never be vouched for, in tests neither: they need a permission.

**Tickets:** R47, R48, R49, R74 - **Pages:** `unknown-callee.md` 9, `callback-bounds.md`, `capabilities.md`

<a id="d44"></a>

### D44 - An exception covers one place, and it ends

**Adopt.** Four small rules instead of tiers of approval.

**Question.** The owner's models have 71 `accept` lines. 13 of them cover whole folders with a pattern. Two audits found exceptions whose reason was no longer
true. What keeps an exception honest?

**Best case for being stricter.** An `accept` turns red into green, so it is the cheapest lie in the language. Demand a listed owner, an approval for each one,
more approvals for wide ones, and a reason that the tool can read again (`while absent "place"`).

**Best case against.** None of that would have stopped the two audit cases. A signature says who, not whether it is still true. If an `accept` costs more than a
`may`, an agent writes a `may`, and that one never ends. Where doctors had to give a reason for overriding a critical drug alarm, 53% of the entries said "no
reason provided" (Grizzle et al., 2007).

**Why this way.** What ends by itself and what reports itself needs nobody's memory. In a study of real projects 50.8% of all suppressed warnings hid nothing at
all, and some later hid new ones (Hu et al., 2025). So the check for "not needed any more" is worth more than every signature, and today it runs for two rules
only.

```grmb
accept CAP001 on api for env.read at "shop/settings.py::load" owner=mira ticket="01MB0000000000000000000005"
  because="the name of the variable is in the settings file";                              // one function, ends with its ticket
accept CAP001 on api for env.read at "shop/**" owner=mira until=2027-03-01 because="old code";      // refused: a pattern. Old findings go into the baseline
exempt FLOW013 on bank owner=mira because="the bank keeps its own records by law";                  // never ends, but is reported when it covers nothing
```

**Exact rules**

- **One place.** `at "FILE::NAME"`, without a pattern; a finding about an item of the model uses `on ITEM`. A backlog goes into the `baseline`, which can only
  shrink (`debt-forms.md:35`).
- **It ends.** A date at most 90 days away, or a ticket. If the reason waits for something, that something is the ticket.
- **Not needed any more** is an Error for every rule, for `exempt` and for exceptions in code (CAP009 does it for CAP001 and CAP002).
- **One home.** An exception about an item of the model stands in the model file, also when `frob accept` writes it (`binding-corpus-and-open.md` 11.2 proposed
  a second file). For plain code nothing changes.
- **Who.** `owner=` is who has to act. It takes any name; who may say yes is listed elsewhere ([FL31](../../shared/open-points-2026-12/04-frob.md#fl31)). Who *wrote* the line comes from git. Without an approvals
  file nothing waits for approval, and every run prints "71 exceptions, none reviewed".
- So there are no tiers for wide exceptions, no second approval for agents only, and no `while absent`.

**Tickets:** N44, R42, R50, R51, R52, R53, R73, R84; closes 5 older tickets - **Pages:** `debt-forms.md`, `independent-approval.md`, `binding-corpus-and-open.md` 11.2

<a id="d45"></a>

### D45 - The last cuts

**Cut every form that a better one covers.** This finishes D24 and changes one sentence of D31.

**Question.** When I wrote the whole language on one page, about twenty words of the grammar had no place on it. Is the page incomplete, or the language too
big?

**Best case against cutting.** The owner's models describe tools for developers. No payment, no browser, no second person. The stress model has all three and
uses `chain` 30 times. `: open` is the only way to say that the bank may answer something new. And `-!>` was tested and kept.

**Best case for.** Not one of these forms stands in the owner's models. The parser reads `closed` and throws it away
(`crates/grimble-model/src/parse/plan.rs:440-446`). The rules that would check a `chain` against the code (PLAN030 to PLAN034) do not exist; the one part that
is built, the lines from errors to outcomes, moves into the step. Karsai et al. put it in one line for all small languages: only what is needed, and no second
concept for one fact (2009).

**Why this way.** Each form was held against the question "what can you no longer say?". Where the answer was "nothing", it goes. The three that said something
keep their meaning and lose their form.

| Goes | Write instead |
|---|---|
| the arrow `A -!> B` ("if A fails, B") and the block `handle { ... }` | the outcome's line in `=> { ... }`, with a list where several end alike |
| `: open`, `closed`, `unknown`, `_` | a named outcome, usually `other`, and `else => other;` in the step (D34) |
| `chain` with `route`, `call`, `store`; PLAN030 to PLAN034 | one place per step; client and server are two steps; the lines for errors move into the step (D34) |
| `impl` | the body of the step (the older spelling of it) |
| `one_of`, `exclusive` between goals | the goal that is built; the other one is a `non_goal` |
| `alias` | one name; `renamed_from` for a move, `code_name` for the name outside |
| `bound units_used` | `calls only "f", "g"` on the flow |
| `bound fan_in`, `fan_out` | a rule with `count(...)` in GRL |
| `taint` (planned) | labels on fields (D36) |

What stays and was missing on the page: `include`, `surface`, `declassify`, `renamed_from`, `requires`, `part of`, `callback ... bound`, and the answers
`terminate` and `propagate` of `on_fault`. The page shows them now.

```grmb
scenario pay satisfies customer.pays fails only with { declined, unclear, later } {
  customer.presses_pay -> system.charges_card => {              // was: chain { route ...; call ... { PaymentDeclined => declined; _ => other; } }
    ok                => end ok verified_by "e2e/pay.spec.ts::pays";
    declined          => end err(declined);
    timeout           => system.asks_bank => { charged => end ok verified_by "e2e/pay.spec.ts::late_yes";  not_charged => end err(declined);  timeout => end err(unclear); }
    busy, other       => end err(later);                        // was: a `-!>` arrow, or handle { unknown => ... }
  }
}
step system.charges_card : { ok, declined, timeout, busy, other } idempotent per order within 1 s {
  handler "shop/pay.py::charge";
  "shop/bank.py::Declined", 402 => declined;   "shop/bank.py::Silent" => timeout;   429 => busy;   else => other;
  ok, declined, timeout, busy, other verified_by "tests/test_pay.py::all_five";
}
```

23 kinds of top-level items become 21, and 20 since the item `pack` has gone as well ([D57](../../shared/open-points-2026-12/03-language.md#d57)). A message for each old form names the new one, and `grimble fmt` rewrites what it can.

**Tickets:** N45, R63, R70, R71; closes 3 older tickets - **Pages:** `planning-binding-and-chains.md` 14, `grmb-planning-grammar.md`, `grmb-spec.md` 11, `LANGUAGE.md`

<a id="d46"></a>

### D46 - What code does in a browser needs a permission too

**Adopt four effects in the core list.**

**Question.** The page stored personal data in the browser although its model says it stores nothing (VWSJX8H H-1). A decoration caught every key press of the
whole page (X0QQ0NM H4-4). An embedded frame got seven permissions (KQSJFAK). Permissions are the one part of the language that works without anybody thinking
of the defect first. Why did all three pass?

**Best case for.** The list of effects has files, network, processes and databases, but nothing of a browser. A TypeScript node looks clean because it was never
asked. On over 8% of the 5,000 biggest web sites, stored values flow unchecked into dangerous places (Steffens et al., 2019), so reading counts as well as
writing.

**Best case against.** Put them into a pack for the web. The core stays small, browsers change fast, and these words mean nothing to a Rust program. A node is
large, too: once `web` may store the colour theme, it may store everything.

**Why this way.** A pack that is off protects nobody, and one that switches itself on for every web project *is* the core. Four names are not much. Against the
wide permission help the brackets, so the `key` is part of it. The finding says *that* the page does it. Whether that is right, a person decides when the `may`
line is written; with `at` it holds for that one place only. Four of four writers chose `storage.write` and `storage.read`; `frame.allow` was read right,
`browser.allow` was not (2 of 2 took it as a right of the page itself).

```grmb
node web : authenticated { owns "web/**";  clearance Pii;
  may storage.write(area=local, key="theme"), storage.read(area=local, key="theme") because="keeps the colour choice";
  may page.listen(event="resize") at "web/layout.ts::watch" because="the grid follows the window"; }
claim shut { never web uses frame.allow; }
```
```ts
sessionStorage.setItem("return_to", path)          // CAP001: storage.write(area=session, key="return_to")
window.addEventListener("keydown", grab)           // CAP001: page.listen(event="keydown")
button.addEventListener("click", go)               // nothing: one element, not the page
<iframe allow="camera; microphone" src={url} />    // breaks `shut`, twice
```

**Exact rules.** `storage.write(area, key)` and `storage.read(area, key)`: `localStorage`, `sessionStorage`, IndexedDB, cookies set by a script, caches.
`page.listen(event)`: listeners on `window` or `document`. `frame.allow(feature)`: one use per feature of an `iframe`, or a sandbox that is opened. A message to
another window is `net.connect` with that origin as the host, and so is a picture, a film, a font or a script that the page loads from another host. HTML that
is put in as raw text is `code.eval`. An area, key, event or feature put together while the program runs is Unresolved. Command lines get no effect of their
own: they are a place where labels are checked (D36).

**Tickets:** N46, R65 - **Pages:** `capabilities.md`, `LANGUAGE.md`

<a id="d47"></a>

### D47 - What stays outside, and where it goes instead

**No new words for eight more wishes.** Each one has a better place.

**Question.** The audits and the open tickets also ask for these. Why not?

| Wish | Why it stays out | Where it goes |
|---|---|---|
| Two repositories that check each other | a pinned copy of a model is as stale as a copied schema, and no audit shows such a defect | the other side is a `foreign` node, its shape a copied schema file, the rest an `assumed` line with a date |
| Promises in comments ("atomic", "never fails") | a tool made for this was wrong in 38.8% of its reports (Tan et al., 2007) | a pack rule with a closed list, only for functions that the model names (131 of the 15,612 documented functions here use such a word) |
| "Text from outside is never run as code" | to forbid building such text at all, whoever supplied it, is stronger than following hostile values | `never api uses code.eval, process.spawn(shell=true);` and the pack rules that exist (SQL101 to SQL104, SEC104, CI007) |
| "At least", ranges, months and years | a year has no fixed length, and legal periods often run from the end of a calendar year (German Commercial Code, section 257) | a duty to keep is a pair of states (D38); `unit y = 365 d;` where a team wants the word |
| Targets such as "99.9% of requests" | nothing in the repository can show it | a requirement with `measured` evidence and `monitored_by` (D25 now allows it there); the percentage stands in the alert file |
| Sizes of queues | the size says little, the waiting time says it (Nichols and Jacobson, 2012) | `taken within` (D30) and an outcome `full` |
| "All the others call this guard, one does not" | that is a guess, and a guess never stops a release (the owner's rule AD-2); that it can find real holes shows RoleCast (Son et al., 2011) | a hint in `frob next`; where the guard is named (`via`, `only`, `enforced_by`), every way in must use it already |
| `bursty`, `hot`, `high volume`, `tier-1`, `zero-trust`, `priority` | they judge without a number, and nobody can check them | a number where there is one: `rate`, `within`, `taken within`, `limit`; otherwise a decision in words |
| Edge policy, images, runbooks, build output | they are files, not promises | rows of the packs that compare files with the model (D28), below |

**Best case for words.** A pack is chosen, and whoever forgot the problem forgets the pack. **Best case against.** Each of these words would promise something
that no file can show, or say a second time what stands in a file already.

```grmb
artifact r_fast : requirement { ref "docs/req.md#99-of-100-under-a-second";  satisfies need_quick, customer.buys;
  verified_by "ops/slo.json::buying_p99";                    // of the kind `measured`
  monitored_by "ops/alerts.yml::buying_is_slow"; }           // the alert holds the 99%
```

**Exact rules** for the pack rows. **GUAR010:** the browser policy or the proxy does not let through what the model needs, or lets through more. Needed are the
paths of the routes behind the `api` places, the hosts in `net.connect` and the features in `frame.allow`. **GUAR011:** the image does not hold what the started
code imports or calls; an import whose name is put together at run time is Unresolved. **GUAR012:** a runbook, a script or a page names a command, a path or a unit that does not exist.

**Tickets:** N47, R62, R64, R65, R66, R67; closes 3 older tickets - **Pages:** `packs-and-plugins.md` (shared), `design-guarantees.md`, `substrate` section 19

<a id="d48"></a>

### D48 - The plan of work stays in the ledger

**Adopt.** A design row says what it `delivers`. Order, size, lane and ticket stand on the ticket, an open question is a `sorry`, an audit is a file. This
changes three rulings of 2026-12-17 (rows 1 and 12 in `work-truth.md` 10, row 2 in `authoring-surface.md` 12). The owner agreed on 25 December 2026.

**Question.** The plan file says for each piece of work what it `delivers`, but also `after slice_l1;  size S;  lane E;`. The adopted design adds `ticket ID`, a
clause `open "question"` and three kinds of items: `page`, `audit` and `finding`. Does all of this belong into the model?

**Best case for.** Today "planned" stands in four places that nothing compares, and a finished piece needs four edits by hand (`work-truth.md:5, 23`). The
ledger was no safe place either: 220 tickets were done and still open. Kubernetes moved its proposals out of the issue tracker into files, because issues are
hard to search and do not show who approved (Miles and Beda, 2017).

**Best case against.** It is a second copy of the ledger. `after` becomes `blocked-by`, `size` becomes points, `lane` becomes a label (`work-truth.md:45, 177`),
and from that day on there are two truths. 8 of the 21 rows deliver nothing that the code could show. And three of the words are taken: `page` is a screen,
`after` a time (D38), `size` the size of a message. The parser has to look one word ahead to tell the last two apart (`unbuilt.rs:363`).

**Why this way.** The model says what the product is and must do. The ledger says who does what, and in which order. The Kubernetes text draws the same line:
files for what is proposed and decided, issues for the work in flight. All 4 writers in the test would look for order and size in the issue tracker. What only
the model can say, and only the code can confirm, is `delivers`. The link between the two is written once, on the ticket, where it is built already (`implements
design:...`, `crates/frob-ledger/src/design.rs:3`; no ticket uses it yet). Whether a ticket was forgotten is a question for the commits, and those checks need no
word in the model (`work-truth.md:121`).

An open question is a debt like any other: somebody owes something until some day. NASA's handbook wants exactly this for every value that is still open: the
reason, who removes it, and by when. 3 of 4 writers wrote a `sorry` line on their own after they had seen one after `verified_by`. The readers did like `open`
and `question` better, 2 of 4 each, but all 4 understood `sorry`. They only stumbled over a question mark after `because`. So the line says what is not decided.

```grmb
/// A flow into a better trusted node goes through a boundary, and the flows form no circle.
artifact earned_and_acyclic : component_design {
  ref "docs/design/grimble/language-v2.md#8-build-order";  satisfies req_language_v2;
  delivers rule FLOW006, FLOW007;                                              // are they in the code? WORK001 and WORK002 compare
  sorry because="not decided: does a flow through a queue count" owner=mira;      // an open question
  verified_by "tests/it/flow006.rs::an_unearned_crossing_fires";
}                                                                              // gone from here: `after slice_l2;  size S;  lane E;`
```
```text
the ticket:   implements design:artifact/earned_and_acyclic    points 2    blocked by 6N4T2QK    label evidence
```

**Exact rules**

- `delivers KIND NAME, ...;` stands on a design row. KIND is `rule`, `verb`, `keyword`, `production`, `config_key` or `pack`. What has a place in the code is a
  quoted place with `planned` (D41). WORK001, WORK002 and WORK004 stay.
- `ticket`, `after`, `size` and `lane` on a row are refused, and the message names the option of `frob ticket new` that takes them. `grimble status --view plan`
  shows what is built; `frob` adds the tickets that `implements` a row (WORK012 finds them there).
- `sorry because=... owner=... until=...;` may stand as a line in every item, not only in place of a whole body. The item counts as unfinished and a release
  stops at it. `frob owner` lists these lines. The possible answers and the recommended one stand in the ticket. To answer means: change the item, take the line
  out.
- Nobody keeps a list of pages: a rule finds the ones that nothing needs, and `pages.toml` goes. An audit is a page in the folder of its ticket
  ([page plan](../../shared/pages-2026-12/README.md), PG1 and PG2; the owner agreed on 24 December 2026). Each recommendation in an audit names its ticket or says
  "rejected, because ..."; a check of the page finds the ones that do neither (WORK031). WORK021, WORK030, WORK032 and WORK033 fall together with `open`, `audit` and `finding`.

**Tickets:** N48, R78, R79, R80, R81, R82, R83, R84 - **Pages:** `work-truth.md` 2, 3.3, 6 and 8, `authoring-surface.md` 2 to 4
