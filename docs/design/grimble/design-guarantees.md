# Design guarantees: what a product may promise about its flows, nodes and boundaries beyond direction

> **Status:** draft | **Owner:** grimble | **Decisions:** section 13 open | **Audience:** contributor | **Implementation:** planned

One purpose: answer the owner's question "flows v2 gives a directional, statically checked dependency and data graph; what **other** guarantees about how a product uses its flows, nodes and boundaries could the language hold, above all those a person must declare or acknowledge because code alone cannot tell, and what do we not consider at all today?" It surveys the candidates (section 2), names what nothing covers (3), ranks them and rejects the ones that are accounting (4), and designs five to grammar, rule id and severity (5 to 10). A proposal; it edits no other page (section 12 lists the edits owed). Abbreviations: FV [flows-v2.md](flows-v2.md), BD [boundaries.md](boundaries.md), ES [evidence-strength.md](evidence-strength.md), EF [evidence-foundations.md](evidence-foundations.md), CP [code-proofs.md](code-proofs.md), CC [concurrency.md](concurrency.md), DS [distributed-stacks.md](distributed-stacks.md), SP [step-properties.md](step-properties.md), DF [debt-forms.md](debt-forms.md), LK [links.md](links.md), IA [independent-approval.md](independent-approval.md), LA [language-audit.md](language-audit.md). Examples use FV's verb heads and the bank of SP 7 and FV 8.

Tests applied to every candidate (LA R1 to R6, CP 8): implicit is fine except where ambiguous; no word without a consequence; a word has teeth in both directions (something is rejected without it, and something is rejected with it); unknown fails closed; one debt vocabulary; pre-v1 renames are free and no alias is kept.

## 1. Verdict

FV makes the model's graph the code's graph. Three things about that graph are still invisible, and each is a question code cannot answer but a model can:

1. **What happens when a node is not there.** Arms exist per step (DS row 3); nothing answers per goal, so nobody sees the change that makes a core goal lean on a new service.
2. **Where labelled data comes to rest, and how it leaves.** `clearance` says where a label *may* rest; nothing says it ever goes away, so every copy (an index, a queue, a log, a backup) is added silently.
3. **That the two ends of a flow are not the same build, and that the deployed system permits the flows the model declares and no others.** Version skew, deployment coupling and deployed authority are all facts about the wire, and today a wire flow and a function call are the same thing to the model.

The page adds **three words** (`survives`, `erases`, `ships with`), **seven rule ids** (FLOW012 to FLOW017, GUAR005), one derived fact (wire or linked, section 5) and two positions for existing words (`stands_for` a flow, `for outage`). Everything else in the survey is already covered or is rejected as accounting (section 4).

## 2. The survey

"Today" names the page that already covers the candidate. "Ack" is the named, approved acknowledgement owed where code and committed config cannot decide. G1 to G5 are the designs of sections 6 to 10.

| # | Guarantee | Today | A person declares | Checked statically | Ack, and how it fails closed | Verdict |
|---|---|---|---|---|---|---|
| 1 | Failure and blast radius: what is lost when B is down | per-step arms only (DS row 3) | which outages a goal survives: `G survives B;` | the scenario's paths under B's outage variants; the wire graph beyond the chain | an undecided outage variant counts as every non-`ok` variant and the fault edge | **G1** |
| 2 | Who degrades gracefully | arms, `on_fault`, PLAN006 per arm | nothing new: it is derived from the arms | G1 reads the arms | - | folded into G1 |
| 3 | Timeouts on a flow | SP `within`, CP shape W1, PLAN062, PLAN063 | - | - | - | covered; "a timeout for every network step" is CP 13 item 2, still open |
| 4 | Backpressure | DS row 6 (a `shed` variant, `rate`), RACE008 | - | - | - | covered |
| 5 | Idempotency on a flow | `offers delivery` widens PLAN016; PLAN068 | - | - | - | covered |
| 6 | Ordering and delivery | DS `ordering`, `delivery`, GUAR001/002 | - | - | - | covered; an order assumption nobody wrote stays CC limit 9 |
| 7 | Data ownership: one writer per datum | grants are deny by default (`may store.write(ledger) at ...`), approved as class `grant` | a cap: `bound writers db <= 1;` | FV verbs give the writer set (`writes`, `calls`); slack is FLOW008 | a possible edge is CLAIM003 | one metric on FV 5.4, no design (section 4) |
| 8 | Data lifetime, retention, deletion propagation | nothing; DS 3.6 turned a `retention` clause into a pack dimension nobody reads | which scenario erases a label, and by when: `erases Pii within 30 d;` | every node the label rests in is deleted from, expires, or is held by name | an external node needs `assumed`; a legal hold needs `exempt` | **G2** |
| 9 | Schema evolution and compat windows | `contract ... versioning(compat=`,, SYS006, digests); `compat` changes nothing (binding-rules 6.6) | `compat` (exists); the window, as a dated `accept` | the member-level change against `compat`, per reader | an unclassified change is Unresolved | **G3** |
| 10 | Who may change a flow | FV 5.1: a new or widened flow needs approval class `flow` | - | - | - | covered. A per-node owner list is CODEOWNERS: accounting |
| 11 | Secret and credential provenance | `label Secret`, `secret` atom, grant `until=`, CLAIM005, DS row 16 | the secret store as a node; the flow that reads it | G4: who may read it in committed policy; two nodes on one identity | infra outside the repository is a printed limit | folded into G4 |
| 12 | Observability: every flow traced or metered | DS `always STEP uses audit.emit` (CLAIM006, open) | `always f_web_api uses trace.inject;` | every crossing site of the flow reaches the atom | incomplete summary is Unresolved | pack rows plus one subject widening of `always`; no design |
| 13 | Cost and rate budgets | `rate`, FLOW003, `bound rate`, GUAR003 against limiter config | - | - | - | **accounting**: rate arithmetic along a chain is numbers nobody ties to code |
| 14 | Version skew between nodes | nothing | nothing: wire or linked is derived | G3 | fails closed: a mixed crossing is wire | **G3** |
| 15 | Sync or async coupling | LK `Sync` per mechanism; FV FLOW011 (c) | nothing: derived | G1 reads it (an async `writes` leans on the queue, not on its consumers) | - | folded into G1 |
| 16 | Shared mutable state | CC `shared` in process; a store is a node, so two writers are two flows (row 7) | - | - | - | covered |
| 17 | Ambient authority | CAP deny by default, `forbid`, `ceiling` | the files that hold the node's deployed identity (`config`, DS) | G4: committed allow rules against declared flows | a templated rule is Unresolved | code side covered; deployed side **G4** |
| 18 | Trust-boundary crossings need validation | BD, in full | - | - | - | covered |
| 19 | Test-double honesty | EF 6.2 `double`, for an owned **store** | the fake of a flow's other end: `stands_for f_api_paynet;` | the fake's shape and errors against the contract and the real unit | no real service to run: `assumed` plus a pinned recording | **G5** |
| 20 | Deployment coupling: ships together or not | nothing | only the exception: `ships with api;` | wire flows between independent nodes owe a versioned contract | `ships with` must be shown by config or approved | **G3** |
| 21 | New: the infrastructure permits exactly the declared wire graph | DS GUAR003 checks offers only | `config` (DS) | allow rules (network policy, IAM, database grants) against flows and their verbs | no `config`: a printed limit, never a pass | **G4** |
| 22 | New: start-up dependencies | nothing: a crossing in init code is bound to no step | nothing | G1: such a crossing is ridden by every scenario of the node | - | folded into G1 |
| 23 | New: purpose limitation (data collected for billing is not used for marketing) | DS already expresses it: `dimension purpose { values billing, marketing; carried from Pii; }` | the dimension and one `offers` per node | GUAR001 | no `offers`: Unresolved | free once DS D1 lands; nobody had noticed |
| 24 | New: where a message goes when its consumer gives up | CC RACE008 bounds the requeue only | - | a consumer scenario of an `at_least_once` source whose path ends `err` and writes nothing | - | sketch, decision 9 |
| 25 | New: privileged one-off code (migrations, backfills, release scripts) | `kind test` nodes need no flow; this repository's `repo_support` holds `net.connect("*")` | - | - | - | not designed, decision 9 |
| 26 | Capacity conservation, on-call owner, runbook, SLA text, cost centre | nothing | text or numbers | nothing | - | **accounting** |

## 3. What is not considered at all today

Each line was checked against the pages named in the header; "not considered" means no rule reads it and no page lists it as a limit.

1. A node being absent as a question about a **goal** (rows 1, 22). Every existing answer is per step.
2. A label **at rest**: copies, queues that replay, logs, backups, and the absence of any exit (row 8).
3. **Two versions live at once**: a rolling deploy, a persisted message written by last month's code, an old client (rows 9, 14, 20).
4. **Whether two ends are one artifact.** `frob` linking `gob` and `frob` spawning the `crunk` binary are both `calls` flows, and only one of them can skew.
5. **A third graph.** Code and model agree after FV; what security groups, IAM and database grants allow is never compared with either (rows 17, 21), and that includes operators reaching a store directly (BD 15 names it as a limit and stops).
6. **Two nodes on one identity**: one role or one credential shared by two services makes every permit of one a permit of the other (row 11).
7. **A fake of someone else's service**, and the age of a recording it is checked against (row 19; EF 6.2 says only that the age "is shown").
8. Purpose of use (row 23), dead letters (24), privileged one-off code (25).
9. Not considered **and left out on purpose**: data derived from a label after a `declassify` (aggregates, embeddings) with respect to erasure; row-level tenancy (DS 5 item 6); the clock source two nodes agree on; who is paged.

## 4. Ranking, and what is rejected

Ranked by what an agent can break silently today, times how little code analysis the check needs.

| Rank | Design | Why it has teeth | New words | Needs |
|---|---|---|---|---|
| 1 | **G1 outage**: a goal's survivable outages are a checked claim | a new hard dependency of a core goal is a refuted claim on the change that adds it; the legal exit (an arm that ends `ok`) is better code | `survives` | FV F1, F4; the outcome maps (built) |
| 2 | **G2 rest and erasure**: every node a label rests in has an answer | the finding lands on the change that adds the copy, not at the audit | `erases` | DS D1 (`offers`); SP slice 0 for the delete check |
| 3 | **G3 wire skew**: a wire flow owes a versioned contract, and a change is judged against its readers | gives `compat` its first consequence and resolves the "intended Warn" of SYS006 | `ships with` | LK K1; ticket ~6ZD3259 for member diffs |
| 4 | **G4 infra exactness**: committed allow rules equal the declared wire graph, verb included | `reads` and `writes` (FV) meet IAM action lists; a wildcard is a finding | none | DS D5 config readers |
| 5 | **G5 flow doubles**: a fake of a flow's other end is held to the contract | the commonest lie in a test suite is a fake that answers what the real service never would | none | EF slice 6 |
| - | `bound writers STORE <= N` (row 7) | follows the code down like every FV budget | none | FV F6; one metric |

Rejected, with the reason:

| Rejected | Why |
|---|---|
| A `degrades` or `optional` marker on a flow | derivable: a flow is survivable for a scenario exactly when its outage arms end `ok`. A written marker would be `noexcept` |
| `owner NODE` on a contract ("source of truth") | the checkable part is the writer set (row 7) and the rest closure (G2); the remainder is a label nobody can refute |
| A `retention` or `ttl` clause | it is `offers retention = Q` (a DS quantity dimension) bound by GUAR003; G2 is its first reader |
| A `deploy` or `rollout` item (order, canary, waves) | DS 3.6 already rejects it: not statically honest. G3 needs only "can these two skew", which is derived |
| `traced`, `metered`, `audited` flow clauses | `always FLOW uses ATOM` with pack rows; a clause per concern is DS 3.6's bloat |
| Rate, cost and capacity arithmetic; owner, on-call, SLA metadata | accounting: declared numbers and names with no code or config witness |
| A flow-level `timeout`, `retries`, `idempotent` | the step owns them (SP, CP 8); a second spelling on the flow would drift |
| A `credential` item naming which secret rides which flow | the scope of a credential is not in code. The checkable facts are the flow to the secret store and G4's allow rules |

## 5. One derived fact: wire or linked

Never written; printed by `grimble explain flow`. It reads the crossing of FV 3.1 and the mechanism classes of LK 3.1.

| A flow is | When | Means |
|---|---|---|
| **linked** | at least one crossing edge is a resolved call or import, and none is a data-class link | one build: its ends cannot be at two versions, and the object is never out while the subject runs |
| **wire** | every crossing edge is a data-class link (`http`, `rpc`, `queue`, `db`, `spawn`), or the object owns no code (`store`, `queue`, `cache`, `external`) | the object can be absent, older, newer, or someone else |
| wire, by default | both kinds of edge, or an Unresolved edge in the crossing | fail closed: printed `wire (mixed)` or `wire (unresolved)` |

A wire flow is **sync** when a crossing link has `Sync = yes`, and **persisted** when its object is a `store`, `queue` or `cache`. A node is an **outage unit** when a wire flow ends at it or an actor's entry is in it; nodes joined by `ships with` (8.2) are one unit. A node reached only by linked flows (a library) has no outage of its own.

## 6. G1: outage, and what a goal survives

### 6.1 Statement and grammar

```
what   += subject "survives" ref { "," ref } ";"
        | subject "survives" "all" "but" ref { "," ref } ";"
subject = ref ;                     (* a goal or a scenario *)

claim statement_up  { customer.view_statement survives paynet, jobs; }
claim transfer_core { customer.transfer survives all but api, db; }      // the exact form
```

`survives`, `all`, `but` are contextual, like `depends on`. `works without`, `tolerates`, `degrades when`, `optional` in a claim or on a flow are MDL000 with the fix line "write `GOAL survives NODE`". A ref that is not an outage unit is MDL009 `not-an-outage-unit` (a linked library cannot be out alone).

### 6.2 What is derived

1. **Outage of B**: every wire flow into B fails at its crossing sites, and a scenario whose first step belongs to an actor `in node B` does not start.
2. **Outage variants** of a step `s` for B: the variants its outcome maps give to the errors the crossing callees can produce (the facts PLAN041 and PLAN042 read). An unmapped error is the fault edge under the governing `on_fault`. **Undecided is every non-`ok` variant and the fault edge** (CP rule 2: unknown takes the value that fires).
3. A scenario **survives B** when every path consistent with those variants reaches `end ok`. A `retry` of the same step fails again, so its `else` is taken. `propagate` and `end err` do not survive.
4. **Beyond the chain it is node level.** When a scenario does not survive X, it also needs every outage unit X leans on: the objects of X's sync wire flows, transitively. An async `writes` leans on the queue and not on its consumers. This over-approximates, as the label closure does.
5. **Start-up.** A crossing edge in a unit bound to no step (module init, `main`, a lifespan hook) is ridden by every scenario with a step in that node, reason `at-start`.
6. A goal survives B when every scenario that satisfies it does. The **need set** of a goal is every outage unit it does not survive.

Need follows dependency, and FV's FLOW007 keeps dependency acyclic, so there is no need cycle to define.

### 6.3 Rules

| Rule | Class | Sev | Fires when | Unresolved when |
|---|---|---|---|---|
| CLAIM001 (new form) | A given FV exactness; B for the variants | Error | `G survives B` and B is in G's need set; `G survives all but L` and the need set has a node outside L. The finding names the flow, the site, the step and the path to its terminal | - |
| CLAIM003 (new form) | - | Unresolved, required | - | a possible edge from a node on the path (FV premise `E1`); an outage variant that is undecided **and** some arm of the step ends `ok` (the verdict then depends on which variant it is) |
| FLOW008 (reason `outage`) | B, P- | as FV | a node listed after `all but` that is not in the need set: the list follows the code down | a possible edge |
| **FLOW012** `flow-outage-unstated` | A | Error | a goal marked `critical;` has no `survives all but` claim (decision 1). The fix line prints the claim with the computed list and never applies it | - |

Teeth in both directions: `survives B` forbids a hard need; `all but` forbids both an unlisted need and a stale entry. **Widening is reviewed, narrowing is free**: adding a node to an `all but` list, or deleting a `survives` claim, needs a live approval of FV's class `flow`; removing a node needs none. No new evidence is owed: the arms G1 reads already owe system-level items (PLAN006), and G5 adds the fault case that keeps those items honest.

```
CLAIM001 Error  claim transfer_core: customer.transfer does not survive fxrates
  rides   flow api_reads_fx (wire, sync)   api/ledger/transfer.py:40  requests.get(FX_URL, timeout=2)
  step    system.moves_funds : { ok, insufficient, no_account }   no variant is mapped from requests.ConnectionError
  then    fault -> on_fault restart max 3 within 60 s else propagate -> end err
  fix     map the error to a variant whose arm reaches `end ok` (a cached rate), or make the hop async (a queue)
  or      widen (needs review):  customer.transfer survives all but api, db, fxrates;
```

`grimble explain outage NODE` prints, per goal, `survives` (with the arms that carry it) or `lost` (with the path). That list is the blast radius, and it is output, never input.

## 7. G2: where a label rests, and how it leaves

### 7.1 Statement and grammar

```
scenario_cl += "erases" LABEL "within" quantity ";"

scenario close_account satisfies customer.close {
  erases Pii within 30 d;
  customer.requests_close -> system.deletes_profile -> end ok;
}
node db : trusted { kind store; clearance Pii; config "infra/db/*.tf"; offers rpo = 5 min; offers retention(backup) = 30 d; }
```

`deletes Pii`, `forgets`, `purges`, `retention` as a clause are MDL000 naming `erases` or `offers retention`. `retention` is a quantity dimension of the `dist-effects` pack (DS 3.1; smaller is stronger), bound to TTL, lifecycle and log-retention settings by DS config rows.

### 7.2 What is derived

A label L **rests** at node N when a flow direction labelled L ends at N (FLOW001's closure; only a `declassify` boundary stops it, BD) and N **keeps**: its kind is `store`, `queue`, `cache` or `external`, or it owns code and holds an `fs.write` or `log` grant with no sink node modelled (BD 8 makes a log a node; an unmodelled sink keeps, fail closed). Each resting node needs exactly one **answer**:

| Answer | Holds when | Cannot be shown by |
|---|---|---|
| **erased** | a step of a scenario that `erases L` has an impl whose effect summary holds a `Must` `store.write(N, op=delete)` or a pack `erase` row (object delete, key shred, tombstone with compaction) | a grant alone; a delete in a unit no step binds |
| **expires** | N `offers retention <= Q` for the scenario's `within Q`, and GUAR003 holds for it. When N also offers `rpo` (it has backups), `retention(backup) <= Q` as well | an offer with no `config`: GUAR003 Unresolved |
| **held** | `exempt FLOW013 on N owner=ID because="..."` (DF's permanent rule form): a legal hold. Listed in every release report | `accept`: a hold is not temporary, and an `accept` renewed for ever is DF's EXC020 |
| external | N is `kind external`: a step of the erasing scenario rides a flow into N **and** `assumed "STATEMENT" on N owner= until= because=` stands (DF 4.2: a statement pins nothing, so `until` is required), under independent approval | anything in the repository |

### 7.3 Rules

| Rule | Class | Sev | Fires when | Unresolved when |
|---|---|---|---|---|
| **FLOW013** `flow-rest-unanswered` | A for the closure, B for the delete | Error | L rests at N with no answer. Reasons: `no-delete`, `backup-outlives`, `queue-replays` (a queue or log whose retention exceeds Q), `external-unacknowledged`, `unmodelled-sink`, and `no-erasure` (once per model: `Pii` rests somewhere and no scenario erases it; decision 3) | the summary of an erasing impl is incomplete (`summary-open`); the `op` or `store` slot does not extract (`arg-unresolved`); a templated retention value; a possible edge on the label's path |
| PLAN065 (subject widened) | A | Unresolved, not gating | `erases L` where L rests nowhere | - |
| PLAN016 (subject widened) | A | Error | a step of an `erases` scenario is in the repeated set and is not `idempotent` (an erase is retried) | - |

Built readings (L15, ticket 01MA7EE2T7SXFP40FYB4CKTWQG): `held` is read from `exempt FLOW013` in the node or `on` it; `expires` compares `offers retention` and `retention(backup)` with the strictest `erases` window and, with no config reader yet, an offer within the window is a required Unresolved rather than a pass (unknown fails closed); an offer past the window is `queue-replays` on a `queue`, `backup-outlives` for the backup and otherwise stays `no-delete`; a node holding an `fs`, `fs.write` or `log` grant keeps and is `unmodelled-sink`.

Deleting the word is not an escape (`no-erasure` fires), and writing it obliges every present and future resting node. An `erases` scenario is **derived critical** (ES 5): two kinds of evidence at system level. Whether a test asserts absence at each node is not decided statically; it is a required reviewer question, as for `declassify` (BD 11).

```
FLOW013 Error  Pii rests in node search and nothing answers for it (no-delete)
  arrives  f_web_api (sends Pii) -> api -> f_index: api writes search (sends Pii)        flow added in this change
  erases   scenario close_account erases Pii within 30 d:  deletes from db (api/accounts/close.py:31), not from search
  fix      delete there in a step of close_account;  or  `offers retention = Q` (Q <= 30 d) on search, bound by config
  or       stop the label: a declassify boundary on f_index (index the account id only)
```

`grimble explain rest LABEL` prints each resting node, the path that brought the label there and its answer.

## 8. G3: wire skew

### 8.1 A wire flow owes a versioned contract

| Direction | Writer | Readers |
|---|---|---|
| `sends` on `A calls B` or `A writes B` | A | B. When the flow is persisted: every node with a `reads` or `calls` flow to B, at any later time |
| `returns` on `A calls B` or `A reads B` | B, or whoever wrote into B | A |

| Rule | Class | Sev | Fires when | Unresolved when |
|---|---|---|---|---|
| **FLOW014** `flow-wire-uncontracted` | A given section 5 | Error | a `sends` or `returns` of a wire flow has no `contract` (`no-contract`); its contract has no `versioning` or `compat=none` (`no-compat`); the flow is persisted and `compat` is `forward` only (`persisted-needs-backward`: old data outlives every deploy) | - |
| **FLOW015** `flow-skew-unsafe` | B | Error | the contract's shape differs from the lock pin (SYS006's digests) and the member-level change is not safe for a reader under the declared `compat`: a required member added breaks `backward` (a new reader cannot read old data); a member removed, renamed or narrowed breaks `forward` (an old reader cannot read new data). Reason `unversioned` when the shape changed and `current` did not | the shape's language is below fidelity F2 (`fidelity`); the change is not in the classifier's table (`diff-unknown`); no pin yet |

SYS006 keeps saying **that** an end is behind; FLOW015 says whether the change is **allowed**. This replaces the "intended Warn" paragraph of binding-rules 6.6: `compat` gains a consequence and no Warn severity is needed. A linked flow owes none of this, and a contract written on one is still legal (it is evidence scope, ES 2.1).

**The compat window is a dated, ticketed debt, not a new form**: `accept FLOW015 on FLOW ticket=T owner=ID until=DATE because="..."` (DF: class `accept`, tier `review`; `accept-critical`, tier `dual`, when a direction is labelled `Pii` or `Secret`). It ends at the ticket or the date, whichever is first, and the finding returns.

```
FLOW015 Error  contract transfer_request changed unsafely for flow f_web_api (sends; reader api)
  change   + member `memo: str`, required        compat=backward: a new api cannot read a request from an old web
  fix      give the member a default;  or open a window while web ships:
           accept FLOW015 on f_web_api ticket="..." owner=... until=2027-01-31 because="two-step rollout";
```

### 8.2 `ships with`: the one thing a person declares

```
node_cl += "ships" "with" ref { "," ref } ";"

node admin_ui : authenticated { owns "admin/**"; ships with api; }     // one image serves both
```

Symmetric; written on either node. `deploys with`, `colocated`, `same release` are MDL000 naming it.

| | |
|---|---|
| enables | FLOW014 and FLOW015 are not owed on a **non-persisted** wire flow between the two nodes. A persisted flow is never exempt: last month's message is still in the queue |
| costs | the two are **one outage unit** (section 5): `G survives api` is refuted when G needs `admin_ui`, and the reverse |
| must be shown | a DS config row shows one deployable (one image, one workload, one binary target) for both nodes; else **FLOW016** `flow-ships-unbacked`, Unresolved and required. The exit when deployment is outside the repository: `accept FLOW016 reason=config-opaque at=... owner= until= because=` under approval class `flow` |
| rejected with it | nodes with no wire flow between them: FLOW008 reason `ships` |

## 9. G4: the infrastructure permits exactly the declared wire graph

No new word. DS's `config` clause already names a node's infrastructure files. The pack's config rows (DS 3.4) gain a second row type, the **allow row**: a file format and key path that yield `(principal, target, actions)`, where the principal and the target resolve to nodes through the resource each node's `config` binds (a role, a service account, a pod selector, a database user, a bucket). First rows: Kubernetes `NetworkPolicy`, security-group rules, IAM policy statements, SQL `GRANT`, Kafka ACLs, bucket policies, secret mounts.

| Rule | Class | Sev | Fires when (reason) | Unresolved when |
|---|---|---|---|---|
| **GUAR005** `infra-graph-mismatch` | B, over data | Error | `permits-undeclared`: an allow row lets X reach B and no flow has dependency `X => B`. `verb-wider`: the actions include a write and the only flows are `X reads B` (or the reverse). `wildcard`: the principal is everyone (`0.0.0.0/0`, `Principal: "*"`, `podSelector: {}`, `TO PUBLIC`) and B is above `foreign`. `denies-declared`: a wire flow `X => B` is declared, B's rules are decided, and none permits it. `shared-identity`: two nodes resolve to one principal and their flow sets differ | a templated or variable value, a module the reader cannot see, an action list with a pattern the pack has no row for: `config-opaque`, required |

- **Three graphs, one statement.** FV makes the declared graph equal the code graph; GUAR005 makes it equal the permitted graph, verb included. A finding is always fixed in one of two honest ways: narrow the infrastructure, or declare the flow (a reviewed model edit, FV 5.1).
- **Credential provenance falls out.** A secret store is a `kind store` node with `clearance Secret`; a mount or policy that lets X read it with no `X reads vault` flow is `permits-undeclared`, and one role shared by two services is `shared-identity`.
- **Silence is a limit, not a pass.** A node with no `config` has no decided rules: nothing fires and `explain` prints "permitted graph: not in the repository". A new premise `I1` (infra-closed: both ends have `config` and no allow row is Unresolved) is printed on every `noflow`, `never ... depends on`, `only via` and `bound writers` verdict; it is **required** only when an end has a `config` clause (decision 7). The deployed cluster is still not the repository (DS 5 item 1).

```
GUAR005 Error  the infrastructure permits what the model does not declare (wildcard)
  allow    infra/k8s/netpol-db.yaml:9   ingress from podSelector: {}     every pod in the namespace reaches db:5432
  model    flows into db:  f_api_db (api calls db)
  fix      select the api pods only;  or declare the flows that are real (each is a reviewed model edit)
```

## 10. G5: a fake of a flow's other end is held to the contract

EF 6.2 admits a `double` of an owned store through conformance. Two cases it leaves open: a fake of a unit **across a wire flow**, and a fake of a service nobody can run (EF's "foreign dependency stubbed" row counts such a stub, except for a flow or boundary whose other end is that node, which is exactly where it matters). No new word: `stands_for` accepts a flow, and `for` accepts `outage`.

```
double fake_paynet {
  unit "tests/fakes/paynet.py::FakePaynet";   stands_for f_api_paynet;                        // plays the object end
  verified_by "tests/contract/test_paynet_recorded.py::test_matches_recording";               // conformance, against a recording
  verified_by "tests/contract/test_paynet_recorded.py::test_refuses_when_down" for outage;    // the fault case G1's arms need
  assumed because="the sandbox has no CI seat" owner=lognd until=2027-03-01;
}
```

| Rule | Class | Sev | Fires when (reason) | Unresolved when |
|---|---|---|---|---|
| **FLOW017** `flow-double-drift` | B | Error | `signature`: the double's parameters or return type differ from the `stands_for` unit's. `shape`: a value the double returns or accepts at the crossing is not the contract shape of that direction (a member the contract lacks, a required member missing). `error-invented`: it raises an error no crossing callee of the real end can produce. `error-missing`: an item on the double is cited for a variant mapped from an error the double cannot raise | a dynamic double (`MagicMock`, an untyped dict) with no spec row; an unresolved return type: `type-unresolved`, required |
| VMOD021 `double-unverified` (reasons added) | C | as EF | `fixture-stale`: the conformance clause reaches a recording and the contract's shape digest, or the recording's own digest, differs from the pin stored with the approval. `no-outage-case`: an item on the double is cited for an outage variant and the double cites no `for outage` case | - |

So a contract change (G3) stales every double of that flow, and a test that "proves" the degraded path on a fake that cannot fail does not count. An `assumed` double stays class `double`, tier `review`, and under a critical obligation it is VMOD022, as EF says.

## 11. Failing closed, and the bank

| Situation | Verdict |
|---|---|
| a crossing with both linked and wire edges, or an Unresolved edge | wire: G1 and G3 apply |
| an outage variant that cannot be decided | every non-`ok` variant and the fault edge; a `survives` that then depends on it is CLAIM003, required |
| a crossing in code bound to no step | ridden by every scenario of the node (`at-start`) |
| a label reaching a node of kind `store`, `queue`, `cache`, `external`, or a node with an unmodelled sink | it rests; FLOW013 until answered. Never "probably transient" |
| a retention value, an allow rule or a deployable that is templated or outside the repository | Unresolved, required, where a word asked for it (`erases`, `ships with`, a `config` clause); a printed limit where nothing asked |
| a contract change the classifier does not know | FLOW015 Unresolved; never "compatible" |
| a fake whose types do not resolve | FLOW017 Unresolved; the items on it do not count |
| `accept` | parks a decided FLOW013 to FLOW015 or GUAR005 with `owner`, `until`, `because` (FLOW013 at tier `dual`: the label is `Pii`). It never makes a `survives` claim hold and never makes an item count. An Unresolved one needs `reason=` and `at=` (DF 4.4) |

Invariants, for property tests: (1) adding a wire flow, an allow row or a resting node never removes a CLAIM001, FLOW013 or GUAR005 finding; (2) replacing a decided fact by an unknown never turns a finding or an Unresolved into a pass; (3) deleting a `survives` claim, an `erases` clause or a `ships with` clause never lowers the finding count except by findings that word alone caused, and deleting `erases` or a critical goal's claim raises it (`no-erasure`, FLOW012); (4) deleting every `double` changes no verdict except the items that used them.

Additions to the bank (FV 8, with `paynet`, `jobs` and the boundaries of BD 12): the three claims and the scenario of 6.1 and 7.1, and `contract transfer_request { ...; versioning(scheme=semver, current="1.2.0", compat=backward); }`.

| # | An agent, to finish a task quickly, | Finding |
|---|---|---|
| 1 | calls a new exchange-rate service synchronously inside `move_funds` and declares `api reads fxrates` | CLAIM001 on `transfer_core` (6.3); the flow itself is `unapproved` (FV 5.1) |
| 2 | "fixes" 1 by adding `fxrates` to the `all but` list | inert until an independent approval: widening is reviewed |
| 3 | reads a signing key from `vault` in the API's lifespan hook | CLAIM001 on `transfer_core`, reason `at-start`: every scenario with a step in `api` now needs `vault`. `statement_up` names only `paynet` and `jobs`, so it still holds: the exact form is the one that catches this |
| 4 | adds a search index fed with customer names | FLOW013 `no-delete` (7.3) |
| 5 | answers 4 with `offers retention = 30 d` on `search` and no `config` | GUAR003 Unresolved, required: an offer nothing shows is not an answer |
| 6 | adds a required `memo` to the transfer request | FLOW015 (8.1) |
| 7 | writes `ships with api` on `web` to silence 6, while `web` is a separately deployed bundle | FLOW016 Unresolved, required (nothing in `infra/` shows one deployable); and every `survives` claim now treats `web` and `api` as one outage unit |
| 8 | opens the database to every pod so a debug job can connect | GUAR005 `wildcard` (9) |
| 9 | tests the `rejected` payout arm on a `FakePaynet` that returns `{"status": "no"}` where the contract says `state` | FLOW017 `shape`; the item does not count, so the arm is PLAN006 |
| 10 | cites, for the arm that `paynet`'s outage maps to, a test on a fake that always answers | VMOD021 `no-outage-case` |
| - | makes the honest change: a new route in `api` that reads existing tables | nothing written, nothing fires |

As written in FV 8, `f_api_db` has no contract and is a persisted wire flow: FLOW014 fires on it. That is the adoption cost of G3 and the subject of decision 5. On this repository's own model nothing here is expected to fire (no `Pii`, no `config`, no `critical;` goal, and the one spawned sibling already carries `sibling_document` with `compat=backward`); that expectation is from reading `design/model.grmb`, not from a run.

## 12. Slices, and edits owed

| # | Slice | Where | Size | Needs | Acceptance |
|---|---|---|---|---|---|
| DG0 | **Wire or linked** as a derived fact on a flow; `explain flow` prints it and the reason | grimble-bind (crossing table) | S | FV F3, LK K1 | every flow of the corpus is classified; a mixed crossing prints `wire (mixed)`; replacing a call edge by a gap never yields `linked` |
| DG1 | **`survives`**: both claim forms, outage variants from the outcome maps, the node-level lean, `at-start`, FLOW008 `outage`, `explain outage` | grimble-model `claim.rs`, `plan_check.rs`; grimble-bind | M | DG0, FV F4 | bank rows 1 and 3 with the message of 6.3 (snapshot); an undecided variant with an `ok` arm is CLAIM003, never Holds; invariants 1 to 3 |
| DG2 | **FLOW012** and the approval of a widened list | grimble-model; grimble-bind `grant_ack.rs` | S | DG1, FV F7 | a `critical;` goal with no claim is FLOW012 and the fix line parses; bank row 2 |
| DG3 | **FLOW014**; `ships with` (parse, fmt), FLOW016, the merged outage unit, FLOW008 `ships` | grimble-model, grimble-bind | S | DG0; DS D5 for the config side of FLOW016 | a persisted flow between `ships with` nodes still owes its contract; bank row 7 |
| DG4 | **Rest closure**, `erases` (parse, fmt), FLOW013 with the answers `expires`, `held` and external, `explain rest` | grimble-model | M | DS D1; DF's rule-form `exempt` (DF 8 item 1) | bank rows 4 and 5; a `declassify` boundary removes the node from the closure; deleting `erases` gives `no-erasure` |
| DG5 | The **erased** answer: delete uses in effect summaries, the pack `erase` rows | grimble-bind `caps.rs`, packs | M | SP slice 0, ~6ZD117V | a `Must` delete in a bound unit answers; the same delete in an unbound unit does not; an incomplete summary is Unresolved |
| DG6 | **FLOW015**: member-level change classes per `compat`, the window `accept` | gob-lock, grimble-bind | M | ~6ZD3259 | bank row 6; a defaulted member is clean; `current` unchanged is `unversioned`; binding-rules 6.6 loses its Warn paragraph |
| DG7 | **Flow doubles**: `stands_for FLOW`, `for outage`, FLOW017, the two VMOD021 reasons, the recording pin | grimble-model, grimble-bind | M | EF slice 6, DG1 | bank rows 9 and 10; a contract change stales the double; an honest fake twin counts |
| DG8 | **Allow rows and GUAR005**, premise `I1`; Kubernetes and SQL `GRANT` first, then IAM | gob config readers, packs, grimble-bind | L | DS D5 (~EMT1JYG re-scoped) | bank row 8; each reason has a fixture and an honest twin; a templated rule is Unresolved; adding an allow row never removes a finding |
| DG9 | `bound writers` (row 7) | grimble-model | S | FV F6 | two writer flows over a bound of 1 is CLAIM001; a bound above the count is FLOW008 |

Order: DG0, then DG1 with DG2 (DG1 alone would land a claim form nothing requires of a critical goal), DG3, DG4; DG5 to DG9 in any order. DG0 to DG4 need no code fact beyond FV, LK and DS D1 (the config side of FLOW016 and of the `expires` answer waits for DS D5 and is Unresolved until then), so they are the cheapest useful cut.

**Edits owed elsewhere** (not made here): LANGUAGE.md rows for `survives`, `erases`, `ships with`, FLOW012 to FLOW017, GUAR005, the `stands_for` and `for outage` positions, all `open`. grmb-entities 4.4 and grmb-grammar-scoping (the `what` productions, the node clause); grmb-planning-grammar 11.6 (`erases`). FV 5.4 (`writers`), FV 6 (the reasons `outage` and `ships` of FLOW008). DS 3.4 (allow rows), DS 3.2 (GUAR005). EF 6.2 (a double of a flow; the fault case `outage`; the two reasons). binding-rules 6.6 (the Warn paragraph). IA 4 (class `flow` covers a widened `all but` list and `ships with`). DF 4.3 (FLOW013 takes `exempt`). README index: a row for this page.

## 13. Owner decisions

Only what this page cannot settle.

1. **Who owes an outage statement (FLOW012)?** A: every goal marked `critical;` owes the exact form `survives all but ...` (recommended: the need set of a core goal becomes a reviewed list). B: nobody; a `survives` claim bites only where written. C: every goal, which is strict and noisy on a first run.
2. **The exact form.** A: keep `survives all but` beside the positive form (recommended; it is the half with teeth in both directions). B: the positive form only.
3. **When is erasure owed (FLOW013 `no-erasure`)?** A: as soon as `Pii` rests anywhere (recommended; fail closed, with the baseline for adoption). B: only once some scenario says `erases`. And: `Pii` only (recommended), or `Secret` too, read as revocation.
4. **The exit for a legal hold.** A: `exempt FLOW013 on NODE` (recommended; it needs DF 8 item 1, the rule form of `exempt`, to be decided yes). B: a clause `holds LABEL because=` on the node, which is a fifth debt spelling.
5. **Does every wire flow owe a contract on day one (FLOW014)?** A: yes, with the baseline (recommended). B: only persisted flows and directions labelled `Pii` or above. Either way one sub-question must be settled: a store flow carries many tables, so either `sends` may repeat per contract or a contract's `shape` may be a schema file (~6ZD3259 plans the latter).
6. **`ships with`.** A: as designed: shown by config or approved, and it merges the outage unit (recommended). B: drop the word; nodes that ship together are modelled as one node, which loses their separate trust levels and grants.
7. **Where GUAR005 and premise `I1` gate.** A: only where a `config` clause is written (recommended: a model that says nothing costs nothing, DS 3.5). B: every `store`, `queue` and `cache` node must have `config` or a written `assumed`.
8. **An external node that holds a label.** A: `assumed` on the node under independent approval is enough (recommended). B: it also needs a frob evidence event (the agreement itself), required at release through PM051.
9. **Rows 24 and 25** (dead letters; privileged one-off code): design them next, or leave them listed in section 3.
10. **The words.** `survives` (or `tolerates`), `erases` (or `forgets`, `purges`), `ships with` (or `deploys with`). None is polled; poll before slices DG1, DG3 and DG4 are built.

## 14. Limits, and what was not checked

- **Not proved by anything here**, and printed by `explain` as limits: that a degraded arm is correct beyond its tests; that an outage looks like an error and not like a slow answer (that is `within`, SP); that a delete removes every row of one person (the closure is node level, as DS 5 item 6 says of tenancy); that a third party erases on request; that the deployed cluster matches the committed rules; that data derived after a `declassify` is erased.
- **Node-level over-approximation.** The lean of 6.2 item 4 and the rest closure can report a need or a resting place that no request exercises. The exits are honest ones: model the hop as steps, split the node, or put a boundary on the flow.
- **Dependencies.** Every design here stands on drafts with open decisions: FV (verbs, crossing, approval class `flow`), DS (`offers`, `config`, the pack), DF (rule-form `exempt`), LK (mechanism classes). If FV's verbs are not adopted, section 5 has nothing to read.
- **Words and ids.** `survives`, `erases`, `ships with` and the reasons were not polled. FLOW012 to FLOW017 and GUAR005 were checked unused in `crates/`, `docs/`, `design/`, `packs/` and `notes/` by search; CLAIM006 and GUAR001 to GUAR004 are DS's and are not reused.
- **Sources.** Read in full for this page: FV, BD, DS, SP, CC, LK, LANGUAGE.md, `design/model.grmb`. Read in part: CP (sections 1 to 8), ES (1 to 5), DF (1 to 4), EF 6.2, IA 4, binding-rules 6.6. No code was read or run; the facts about what `edges.rs`, `claim.rs` and `caps.rs` do are taken from those pages. The framework and infrastructure rows of sections 9 and 10 are from memory and should be checked per format in slices DG7 and DG8.
