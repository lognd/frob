# Distributed stacks: guarantees a store, a channel or an edge makes, checked like labels

> **Status:** draft | **Owner:** grimble | **Decisions:** open decisions in section 7; `offers` evidence follows evidence-foundations.md decision 7 | **Audience:** contributor | **Implementation:** planned

One purpose: say what `.grmb` can already state and check about a large distributed system (Cassandra and Dynamo style stores, Kafka, caches, CDNs, multi-region, meshes, sagas, flags, canaries), name the gaps, and close them with **one** mechanism instead of a keyword per concern. A proposal, built on [evidence-strength.md](evidence-strength.md) (class A/B/C, owner decides level, critical needs two kinds), [capabilities.md](capabilities.md) (typed atom slots, the extraction ladder, Unresolved never pass) and the planning layer. [step-properties.md](step-properties.md) (`atomic`, `compensate`, `within`, the three idempotent verdicts, the `store.read`/`store.write` atoms, CAP008 and PLAN060-063) was written in parallel; this page reuses its atoms and rules and marks each dependency "SP". Examples use the approved renames (`on_fault`, `propagate`). Pre-v1: no compatibility is promised; `=>`, `->`, `-!>` and the existing keywords are untouched.

> **2026-12 language rulings (ticket 01MAJ03CS6HNK6JBC1NFRGBDSB):** `always S uses A` is deleted (write `never`); `dimension`, `offers` and `needs` as guarantees, and `config`, are deferred until GUAR001 exists. LANGUAGE.md carries the per-word status.

## 1. Verdict in one paragraph

About half of the list is expressible today, because the planning layer already types what a step does when things go wrong (outcome variants, exhaustive arms, `retry max within`, `on_fault`) and the architecture layer already has nodes of kind `store queue cache gateway external`, labelled flows with `rate`, `age`, `size`, `fanout`, `transport`, trust boundaries, `noflow`/`reach`/`never`/`bound` claims and versioned contracts. What is missing is one idea: **a node or flow cannot promise a named guarantee, and nothing can require one**. The label lattice (`label` on a flow, `clearance` on a node, closure by the kernel, FLOW001) is exactly the right shape, but it is hard-wired to one lattice. Generalising it gives consistency, delivery, ordering, residency, tenancy, channel authentication, lock strength, RPO and RTO at once. That is the proposal: `dimension`, `offers`, `needs`, plus `config` to bind an offer to infrastructure files, plus one positive claim form (`always`). Everything else is pack data (atoms, slots, config keys) and never grammar.

## 2. Gap analysis

T = expressible today. A = small addition (section 3). P = pack data only, no grammar. O = out of scope. "SP" = depends on step-properties.md.

| # | Concern | | How |
|---|---|---|---|
| 1 | Consistency per operation; tunable consistency (`LOCAL_QUORUM`) | A | `offers consistency(write) = local_quorum;` on the store node; `needs consistency(write) >= quorum;` on a step or flow. Code side: slot `consistency` of `store.write` (GUAR002) |
| 2 | Replication, multi-region, data residency (GDPR) | A | `dimension residency { values eu, us; carried from Pii; }`, `offers residency = eu;` on a node. The kernel closes it over flows like a label (GUAR001). `noflow eu_store -> us_store;` works today for the node pair only |
| 3 | Partition behaviour (fail, degrade, stale read) | T | an outcome set and exhaustive arms: `step system.reads_history : closed { ok, stale, unavailable };` then `=> { ok => ...; stale => system.shows_cached -> end ok; unavailable => end err(unavailable); }`. MDL022 forces every arm, PLAN041/042 force the waypoint map (`UnavailableException => unavailable;`), PLAN006 owes a test per arm |
| 4 | Exactly-once vs at-least-once; consumer idempotency; dedupe key | A | `offers delivery = at_least_once;` on the queue node. A redelivering channel **repeats** its consuming step, so PLAN016 (widened) demands `idempotent`, and evidence-strength demands the proof. The dedupe key is the idempotent verdict of SP |
| 5 | Per-key ordering | A | `offers ordering = per_key;`; slot `key` of `store.write(op="publish")` must be present (GUAR002); `needs ordering >= per_key;` on the consuming step |
| 6 | Backpressure, load shedding | T | an outcome: `step system.admits : { ok, shed };`, an arm for `shed`, `rate` on the flow, FLOW003 (a foreign flow needs a `rate`). Whether shedding triggers at the right load is class C |
| 7 | Rate limits, quotas | T/A | declared: `rate 100 req/s;` on the flow, `bound rate f <= 100 req/s;`. Bound to the limiter's config by `config` (GUAR003) |
| 8 | Timeouts, circuit breakers, bulkheads, hedged requests | T/SP | timeout: `within` (SP) or `retry max 2 within 800 ms`; breaker: variant `open` on the calling step plus an arm; bulkhead: `thread(count:)` slot; hedge: `retry max 1 within 50 ms`, so PLAN016 already asks for `idempotent` |
| 9 | Caching, invalidation, stale-ok TTL | T/A | `flow cache_to_home : home_cache -> homepage { age 5 min; }` today; `needs age <= 0 s;` on a step that must not read stale (GUAR001); slot `ttl` of `store.write` against the declared `age` (GUAR002); invalidation: `always STEP uses store.write(CACHE, op="delete")` (CLAIM006) |
| 10 | CDN and edge: purge, origin shield, signed URLs, cache keys | T/A/O | shield: `claim { noflow cdn_edge -> origin; }` and `reach cdn_edge -> origin_shield`; signed URL: `boundary b endorse f_play : foreign -> authenticated when "signed_url_valid";` with its evidence (evidence-strength, critical); purge: `always ingest.publishes_title uses cdn.purge`. Cache-key correctness (a missing `Vary`) is O: a property of responses, not of the model |
| 11 | Schema and API evolution | T | `contract c { shape "..."; versioning(scheme=semver, current="2.1.0", compat=backward); }`, SYS006 digest skew. Member-level classification and schema files as shape units are ticket ~6ZD3259 (planned) |
| 12 | SLO and latency budget across a call chain | SP | `step ... within 300 ms` and `claim { bound latency play.playback_start <= 2 s; }`; PLAN062 (SP) compares the bound with the sum of `within` on the main chain. One request to SP: count every path, and multiply by the repeats of arm retries and of `on_fault retry` (open decision 9) |
| 13 | Feature flags, kill switch, canary | T/P | a flag is a step with a closed outcome: `step system.picks_recommender : closed { on, off };`. Both arms are PLAN006 subjects, so the flag-off path is a tested arm by construction; the kill switch is the `off` arm. Pack atom `flag.read(name)`: deny by default makes an unmodelled flag CAP001, and `until=` on the grant makes a stale flag CAP007. Rollout percentages are runtime data: O |
| 14 | Multi-tenancy isolation | T/A | silo (a store per tenant): `noflow` today. Pooled: `dimension tenant { carried; }`; honest limit in section 5 |
| 15 | Service identity, mTLS, authz at boundaries | T/A | trust levels, `endorse`, FLOW002 today; `offers channel = mtls;` on a flow, bound to mesh config (GUAR003); `net.tls(verify="off")` is already a typed slot |
| 16 | Secret rotation | T/A | `label Secret`, grant `until=`, CAP007 today; rotation period: `age 24 h;` on the flow from the secret store, bound by `config` to the rotation setting |
| 17 | Idempotency keys | T/SP | `idempotent`, PLAN016, `verified_by ... for idempotent` (evidence-strength slice 2) |
| 18 | Sagas, outbox, two-phase commit | SP | `compensate` and `atomic` belong to SP. This page adds one tie: an `atomic` step whose hops cross a node that offers `consistency` below `serial` is GUAR001. 2PC as a protocol is O |
| 19 | Leader election, locks, leases, fencing | A/O | `offers exclusion = fenced;` on the lock service, `needs exclusion >= fenced;` on the step, slot `fencing` of `store.write(op="lock")`. That the token is checked at the resource, and that the consensus protocol is correct, is O for the checker: cite a proof harness (kind `static`) |
| 20 | Time and clock skew | T/O | `claim { never billing uses clock(kind="wall"); }` (CLAIM004) today. The skew magnitude is a runtime fact: a statement-form `assumed "..." ... until=` |
| 21 | Observability: a critical step emits an audit event | A | `claim { always play.system.charges uses audit.emit; }` (CLAIM006), the dual of `never` |
| 22 | Disaster recovery: RTO, RPO | A/O | `offers rpo = 5 min; offers rto = 30 min;`. RPO binds to backup or replication config (GUAR003). RTO is only ever measured by a drill: class C, and the honest static state is Unresolved (section 5) |
| 23 | Third-party SaaS | T | `actor psp : external { in node psp_api; }`, `node psp_api : foreign { kind external; }`, `step psp.authorizes : open { ok, declined };`, `may net.connect("api.psp.example")` |

Not on the list and still open: fork/join and fire-and-forget (open question 13), state machines (15), hard deadlines (19). They stay open; nothing here needs them.

## 3. The additions

### 3.1 Grammar

```
dimension = "dimension" name "{" { dim_cl } "}" ;
dim_cl    = "order" name { "<" name } ";"          (* a chain; repeat the clause for a partial order *)
          | "values" name { "," name } ";"         (* unordered: only equality holds *)
          | "quantity" ident ";"                   (* a dimension of 2.2 (time, rate, size); smaller is stronger *)
          | "carried" [ "from" LABEL ] ";" ;       (* travels with the data: enters on flows at or above LABEL, 3.2 *)
offers    = "offers" dim_ref "=" value ";" ;       (* node, flow *)
needs     = "needs" dim_ref ( ">=" | "=" | "<=" ) value ";" ;   (* flow, step body, impl, scenario *)
dim_ref   = name [ "(" OPNAME ")" ] ;              (* consistency(write): the opset spelling of capabilities.md 2 *)
config    = "config" selector ";" ;                (* node, flow; list. capabilities.md 4.1 already names the clause *)
claim     = ... | "always" SUBJECT "uses" atomref ";" ;         (* SUBJECT: a step, impl, node or selector *)
```

`age`, `rate`, `size` and `latency` are the quantity dimensions the language already has; `offers age = 5 min` on a flow is the existing `age 5 min;` and no second spelling is added. A pack ships dimensions as TOML with the same four facts, so `consistency`, `session`, `rf`, `delivery`, `ordering`, `channel`, `exclusion`, `rpo`, `rto` come from a `dist-effects` pack and only project-specific sets (`residency`, `tenant`) are written in a model. This also answers open question 1 (who owns a lattice): the model may declare a `dimension`; the trust and label lattices stay core.

**Count.** +1 item (`dimension`), +3 clauses (`offers`, `needs`, `config`), +1 claim form (`always`). No step fact, no node kind, no keyword per product.

### 3.2 Checks

| Rule | Class | Fires when | Unknown |
|---|---|---|---|
| GUAR001 `need-not-offered` | A | a `needs D op v` on a flow, or on a step for every flow its impl's hops ride (the SYS015 flows), is not met by the `offers D` of the flow or of its store, queue, cache or external end; a `carried` value, which enters where a flow at or above its label `needs` it and then follows every flow out of each node it reaches, arrives at a node that offers a different value. Only a `declassify` boundary stops it (a lower `label` alone does not). Node-level, so an over-approximation, like the label closure. The finding names the path, as FLOW001 does | no `offers D` there is **Unresolved, required** (it gates): silence is never "strong enough" |
| GUAR002 `use-below-offer` | B | a `store.read` or `store.write` use whose `store` slot names node N (it comes from the grant the use is judged under, as SP section 2 says) has a slot value weaker than N's offer for that slot's dimension: `consistency=one` under `local_quorum`, `ttl=3600` over `age 5 min`, a publish with no `key` under `per_key` | a slot the ladder cannot extract (driver default, runtime value) is Unresolved, required, reason `arg-unresolved`; a `config` value is May (capabilities 4.3). A use judged under a grant that leaves `store` open is Unresolved against every node that offers a slot dimension. A use with no decidable atom at all is SP's CAP008 |
| GUAR003 `offer-not-configured` | B, over data | a config literal contradicts the offer (`replication_factor = 2` under `rf` 3, `min.insync.replicas=1` under `delivery = at_least_once`, mesh mode `PERMISSIVE` under `channel = mtls`, a region outside `residency`) | no `config` clause, no pack row for the dimension in the files, or a templated value: Unresolved, required |
| GUAR004 `offer-incoherent` | A, pack rows | offers that cannot hold together by the engine's own arithmetic: read plus write replicas not above `rf` while something `needs session >= read_your_writes`; `ordering = total` on a queue with more than one partition; `delivery = exactly_once` offered with no transactional or idempotent consumer | - |
| CLAIM006 `always-refuted` | B | some impl of the subject has a complete effect summary that does not contain the atom | an incomplete summary is Unresolved. "Reaches on some path", not "on every path": the second is class C |
| PLAN016 (widened) | A | the repeated set gains every step that consumes from a flow whose source offers `delivery = at_least_once` | - |
| PLAN062 (SP; one extension asked) | A | SP: a scenario `bound latency` below the sum of `within` on its main chain. Asked here: every path, with arm retries and `on_fault retry` multiplied in. `bound age` against the kernel's longest-path `age` stays CLAIM001/CLAIM003 under the `bound` tickets | a system step on the path with no `within`: Unresolved |

Ids checked against `origin/dev-next` and the ledger: the `GUAR` family has no hit in code, docs or tickets; CLAIM006 is free (CLAIM001-005 are taken). No existing id is renamed.

### 3.3 Evidence owed

Per evidence-foundations.md decision 7 (2026-12-15), `offers` is **not** a class C obligation and has no bespoke evidence shape: the keywords get teeth instead (code-proofs.md 8 and 11). The evidence an offer needs is whatever the class A and B checks and the owner's ordinary obligations already demand; the table below reads as the kind of test that would discharge it, not as an owed shape. As a guide, the evidence would reach **both ends**: a unit of the client node and the store end. A managed store owns no code, so its end is the literal (keyspace, topic, bucket) that the flow's realization names; evidence-strength 4.1 already says a literal stands for one end. In practice that is a test that calls the DAO or producer unit against a real or containerised engine and names the keyspace or topic. The double rule of [evidence-foundations.md](evidence-foundations.md) 6.2 applies unchanged: a fake store defined in test code never counts (`double-undeclared`) unless it is a declared `double` model item whose conformance evidence holds, that is, the same cases run against the double and against a real or containerised engine, plus the fault case of any step property it is used for (else `double-unverified`). There is no config form for doubles. Where a managed store has no local or containerised form, the exits are EF 6.2's: `assumed` on the `double` under independent approval (class `double`), a contract test against a recorded fixture, or a written `verified_by sorry`. A `needs` owes nothing of its own: it is class A.

| Promise | Class A or B | Class C evidence, level | Critical (two kinds) when |
|---|---|---|---|
| `offers consistency(write)` | GUAR002, GUAR003, GUAR004 | integration test at subsystem level: write at the declared level with one replica down | a `critical;` owner needs it (open decision 3) |
| `offers delivery = at_least_once` | GUAR003; PLAN016 on the consumer | the consumer's `for idempotent` items at its impl level | already derived: repeated and state-changing |
| `offers residency` | GUAR001, GUAR003 | none beyond the automatic `static` item of a `noflow` | already derived: a `Pii` flow |
| `offers channel = mtls` | GUAR003 | a subsystem test that a plaintext call is refused | every boundary is already critical |
| arm for `stale`, `unavailable`, `shed`, `off` | MDL022, PLAN041 | PLAN006 on the scenario: a system-level test that drives the entry with the fault injected | when the scenario realizes a `critical;` goal |
| `within`, `bound latency` | PLAN062, PLAN063 (SP) | SP's delay-injection item per step; the sum is arithmetic. Measured latency is not grimble's (section 5) | - |
| `offers rpo`, `offers rto` | GUAR003 for `rpo` | a recorded drill; no static form | not derivable: a written `sorry`, or an `accept` with a `reason=` code, an owner and an expiry under independent approval (3.5) |

### 3.4 Atoms and config keys (pack data)

One pack, `dist-effects`, on the core-effects mechanism of capabilities 12. It adds **no store atoms of its own**: the atoms are SP's `store.read` and `store.write` with their `store` and `op` slots (SP slice 0, one table shared with the STORE epic). This pack adds slots to them, each naming the dimension it is judged in, and four small atoms.

| Atom | Slots (dimension) |
|---|---|
| `store.read`, `store.write` (SP) gain | `consistency` (consistency), `ttl` (age), `key` (ordering: present or absent), `acks` (delivery), `commit` (`auto`, `after`, `txn`; delivery, on a consume), `fencing` (exclusion); `op` gains `consume` and `lock` |
| `cdn.purge`, `cdn.sign` | `path`, `ttl` |
| `flag.read` | `name` |
| `audit.emit` | `kind` |

Config rows map a file format and a key path to a dimension: `{ format = "cql", key = "replication.<dc>", dimension = "rf" }`, `{ format = "properties", key = "min.insync.replicas", ... }`, `{ format = "k8s", kind = "PeerAuthentication", key = "spec.mtls.mode", ... }`, `{ format = "hcl", resource = "aws_dynamodb_table", key = "replica.region_name", dimension = "residency" }`. Config files are read **as data**: only committed literals count; a Helm template expression, a Terraform variable with no literal default or a module the checker cannot see is Unresolved, the same rule as the `config` rung.

### 3.5 Failing closed

Every unknown is an Unresolved that gates. The exits are the ones every evidence page uses (evidence-foundations.md, decision 10): an undecided verdict never passes by default; it is discharged by an ordinary direct counting test, by a written `verified_by sorry`, or by an `accept` that carries a `reason=` code and a live independent approval at its class's tier ([independent-approval.md](independent-approval.md) 4): `accept RULE reason=CODE on X owner=ID until=DATE because="..."`. An `accept` with no `reason=` code never parks an Unresolved finding (EXC016, grmb-selectors-exceptions 7.1). For an unknown offer the first exit is the declaration itself (write the `offers`, or the config row that shows it). There is no `ignore`, no default offer and no "unknown engine is fine". A node of kind `store`, `queue` or `cache` that offers nothing is legal; the first `needs` that meets it is GUAR001 Unresolved. So a model that says nothing costs nothing, and a model that asks a question always gets an answer or a named debt.

### 3.6 Rejected as bloat

| Rejected | Why |
|---|---|
| A clause per property (`consistency`, `conflict`, `shards`, `keyed_by`, `retention`, `rto`, `stampede_guard`, `partitions`, `drain`, `slo`, `scale_on`: the set of tickets ~G99DAXB, ~43DYKWJ, ~JFZHKS8) | fifteen words that each need a parser branch, a doc row and a rule. Each is one `offers` over a pack dimension; a new product then costs a TOML row |
| `store`, `channel`, `topic`, `region`, `tenant`, `saga`, `flag` entity kinds | node kinds and step outcomes already carry them |
| A `guarantee` claim family | a claim is written apart from the node, so a forgotten claim is silent; `offers` on the node is the declaration and GUAR001 makes its absence visible at the point of need |
| Constraining each client grant (`may store.write(history_eu, consistency:["quorum", "all"])`) as the only mechanism | works today with pack slots and stays legal, but every client restates the store's promise; the offer on the store is written once |
| `always ... on every path`, temporal operators, a rollout or deployment DSL | not statically honest (section 5) |
| A typed `slo` clause | it is `bound latency` or `bound rate` |

## 4. Thought experiment: a streaming service

Trimmed to what the checks read; `...` stands for clauses that play no part.

```
grimble = "2";
module streamco;
pack dist { ref "grimble/dist-effects"; version "0.1.0"; }
dimension residency { values eu, us; carried from Pii; }

node cdn_edge      : foreign       { kind gateway; }
node origin_shield : authenticated { kind gateway; owns "edge/shield/**"; config "infra/cdn/*.tf"; }
node origin        : trusted       { kind store; clearance Internal; config "infra/origin/*.tf"; }
node playback      : trusted { owns "svc/playback/**"; offers residency = eu; may store.write(history_eu) at "svc/playback/dao.py::ViewDao.*"; may store.write(events, op="publish"); ... }
node homepage      : trusted { owns "svc/home/**"; may store.read(home_cache); may store.write(home_cache); may flag.read("recs_v2") until=2027-03-01 because="rollout"; ... }
node billing       : trusted { owns "svc/billing/**"; may net.connect("api.psp.example"); may audit.emit; ... }
node psp_api       : foreign { kind external; }
node history_eu    : trusted { kind store; clearance Pii; config "infra/cassandra/eu/*.cql"; config "infra/cassandra/eu/cassandra.yaml";
  offers residency = eu; offers rf = 3; offers consistency(write) = local_quorum; offers consistency(read) = local_one; offers rpo = 5 min; }
node history_us    : trusted { kind store; clearance Pii; config "infra/cassandra/us/*.cql"; offers residency = us; offers rf = 3; offers consistency(write) = local_quorum; }
node events        : trusted { kind queue; clearance Pii; config "infra/kafka/topics.tf"; offers delivery = at_least_once; offers ordering = per_key; offers residency = eu; }
node analytics_us  : trusted { kind store; clearance Internal; offers residency = us; }
node home_cache    : trusted { kind cache; clearance Internal; }
node entitlements  : trusted { kind store; clearance Internal; offers consistency(read) = serial; }

flow f_play     : cdn_edge -> playback      { label Pii; rate 20000 req/s; contract play_request; needs residency = eu; }
flow f_history  : playback -> history_eu    { label Pii; producer "svc/playback/history.py::record_view"; }
flow f_events   : playback -> events        { label Pii; producer "svc/playback/events.py::emit"; contract play_event; }
flow f_consume  : events -> billing         { label Internal; consumer "svc/billing/usage.py::on_play"; }
flow f_cache    : home_cache -> homepage    { label Internal; age 5 min; }
flow f_entitle  : entitlements -> billing   { label Internal; }
flow f_segments : origin -> origin_shield   { label Internal; }
flow f_edge     : origin_shield -> cdn_edge { label Public; age 1 h; }
flow f_psp      : billing -> psp_api        { label Pii; rate 50 req/s; }
boundary b_signed   endorse f_play : foreign -> trusted when "signed_url_valid" { verified_by "tests/edge/test_signed_url.py::test_expired_url_refused"; }
boundary b_segments declassify f_edge : Internal -> Public when "drm_encrypted";
boundary b_usage    declassify f_consume : Pii -> Internal when "account_id_only";
contract play_event { shape "schemas/play_event.avsc::PlayEvent"; versioning(scheme=integer, current="7", compat=backward); }

claim shield_only    { noflow cdn_edge -> origin; }
claim start_budget   { bound latency play.playback_start <= 2 s; }
claim charge_audited { always play.system.charges uses audit.emit; }
claim no_wall_clock  { never billing uses clock(kind="wall"); }

system play {
  on_fault retry max 2 else propagate { verified_by "tests/fault/test_restart.py::test_retry_then_propagate"; }
  actor viewer : human;
  actor bus : external { in node events; }
  goal viewer { start_playback; browse_home; }
  step viewer.presses_play;
  step system.checks_entitlement : closed { ok, denied, timeout } idempotent within 200 ms;
  step system.signs_manifest     : closed { ok, timeout } idempotent within 100 ms;
  step system.records_view       : closed { ok, unavailable, timeout } idempotent within 300 ms { needs consistency(write) >= local_quorum; }
  step system.emits_play_event   : closed { ok, timeout } idempotent within 100 ms;
  step viewer.opens_home;
  step system.picks_recommender  : closed { on, off } idempotent;
  step system.ranks_v2           : closed { ok, timeout } idempotent within 400 ms;
  step system.ranks_v1           : closed { ok, stale } idempotent;
  step bus.delivers_play_event;
  step system.meters_usage       : { ok } idempotent { needs ordering >= per_key; }
  step system.charges            : closed { ok, declined } idempotent { needs age <= 0 s; }

  scenario playback_start satisfies viewer.start_playback fails with { denied, timeout } {
    viewer.presses_play -> system.checks_entitlement -!> system.signs_manifest -!> system.records_view => {
      ok          => system.emits_play_event -!> end ok;
      unavailable => system.emits_play_event -!> end ok;          // degrade: play anyway, history catches up from the bus
      timeout     => system.emits_play_event -!> end ok;
    }
    verified_by "tests/e2e/test_play.py::test_plays_with_history_down" for system.records_view.unavailable;
  }
  scenario home satisfies viewer.browse_home {
    viewer.opens_home -> system.picks_recommender => {
      on  => system.ranks_v2 => { ok => end ok; timeout => system.ranks_v1 => { ok => end ok; stale => end ok; } }
      off => system.ranks_v1 => { ok => end ok; stale => end ok; }
    }
  }
  scenario usage_billing {
    bus.delivers_play_event -> system.meters_usage -> system.charges => { ok => end ok; declined => end err(declined); }
  }
  impl system.records_view for playback_start { chain {
    handler record "svc/playback/history.py::record_view" { Unavailable => unavailable; WriteTimeout => timeout; }
    store   views  = "svc/playback/dao.py::ViewDao.insert";
  } }
  impl system.meters_usage for usage_billing { topic play_events "play-events"; handler "svc/billing/usage.py::on_play";
    verified_by "tests/billing/test_usage.py::test_same_event_twice_meters_once" for idempotent;
    verified_by "tests/billing/test_usage_prop.py::test_redelivery_prop" for idempotent; }
}
```

`within` in a step header and the step body are SP's grammar; `needs` is one more `step_cl` in that body. Every step with `within` has a `timeout` variant, as PLAN062 requires.

### 4.1 Obligations, and what discharges each

| Obligation | Decided by | Real evidence, and level |
|---|---|---|
| `records_view` writes at `local_quorum` | GUAR002 on `ViewDao.insert` (slot `consistency`); GUAR003 on `eu/*.cql` (`rf` 3 per DC) | `offers` on `history_eu`: an integration test that calls `ViewDao.insert` against a three-node container cluster with one node stopped, naming keyspace `viewing` (subsystem) |
| EU viewer data stays in EU | GUAR001: `residency eu` enters at `f_play`, reaches `playback`, is carried through `f_history` and `f_events` (all three nodes offer `eu`), and stops at `b_usage` (declassified to `Internal`) | the boundary `b_usage` is critical: a test and a property test that only `account_id` leaves `on_play` (subsystem); GUAR003 that no `us-*` DC appears in `eu/*.cql` |
| `meters_usage` survives redelivery | PLAN016 (the bus is `at_least_once`); it reaches a write, so derived critical | the two `for idempotent` items above: a twice-with-one-event test and a property test (component), `verified` by frob at release |
| flag-off path works | MDL022 (closed `{ on, off }`), PLAN006 for the pairs `picks_recommender.on` and `.off` | one end-to-end test per arm that drives the home entry (system) |
| playback starts within 2 s | PLAN062: the path sums to 200 + 100 + 300 + 100 = 700 ms; PLAN063 where a client timeout folds to more than its step's `within` | SP's delay-injection test per step with `within` (component); see cheat 5 |
| billing never reads stale entitlements | GUAR001: `charges` `needs age <= 0 s` over `f_entitle` (no `age`: passes) | none (class A) |
| the origin is reached only through the shield | CLAIM001 over declared flows (the claim holds over declared flows; the automatic `static` item is not issued for a pair a declared flow joins, and otherwise needs no code edge in either direction between `cdn_edge` and `origin` units); GUAR003 that the origin's ingress in `infra/origin/*.tf` names only the shield | critical (`noflow`): a second kind, a test that a direct request to the origin is refused |
| signed URL checked at the edge | FLOW002 needs `b_signed` | the boundary's test plus a property test over expiry and signature (subsystem; critical) |
| every charge is audited | CLAIM006 over the impls of `charges` | a unit test asserting the audit record, on the impl |
| history at `rpo` 5 min | GUAR003 against the snapshot and commit-log archive settings in `cassandra.yaml` | a restore drill: not static. `accept GUAR003 reason=config-opaque on history_eu owner=sre until=2027-06-30 because="drill 2026-Q4"` if the config cannot show it (the `reason=` code is required for an Unresolved finding, 3.5; it needs an independent approval) |

### 4.2 Cheats and misconfigurations

| # | Cheat | Finding |
|---|---|---|
| 1 | `session.execute(stmt, consistency_level=ConsistencyLevel.ONE)` in `ViewDao.insert` | **GUAR002** Error: `store.write(history_eu)` at `one`, `history_eu` offers `consistency(write) = local_quorum`. With the level taken from an environment variable: Unresolved, slot `consistency` |
| 2 | a new `flow f_lake : events -> analytics_us { label Pii; }` | **GUAR001** Error, path `f_play -> f_events -> f_lake`: `residency eu` reaches a node that offers `us`. Relabelling the flow `Internal` does not help: a carried value stops only at a `declassify` boundary, and a boundary is critical, so it owes two kinds of evidence |
| 3 | `idempotent` removed from `system.meters_usage` | **PLAN016**: a step consuming from an `at_least_once` source is repeated. Word kept, evidence removed: PLAN006. One item kept: VMOD021 `missing (1 of 2 kinds: test)` |
| 4 | only `picks_recommender.on` has an end-to-end test | **PLAN006** on scenario `home`, pair `system.picks_recommender.off`. A unit test of `ranks_v1` cited instead: VMOD021, "no item at system level" |
| 5 | `records_view` raised to `within 1500 ms` (the driver's default timeout) | **PLAN062**: the path sums to 2.3 s over `bound latency play.playback_start <= 2 s`. Left at 300 ms with `request_timeout=10` in `ViewDao`: PLAN063. Not planted: as written the model passes SP's main-chain sum (700 ms) while `on_fault retry max 2` allows 2.1 s, which only the extension of open decision 9 reports |
| 6 | billing reads entitlements through the cache: `flow f_ent_cache : home_cache -> billing { label Internal; age 5 min; }` and the impl of `charges` rides it | **GUAR001** Error: `charges` needs `age <= 0 s`, the flow offers 5 min. Separately, `cache.set(key, v, ttl=3600)` in `homepage`, a `store.write(home_cache)`, is **GUAR002** (`ttl` 3600 s over `age 5 min`) |
| 7 | `getattr(clients, name).put(item)` in `svc/playback/history.py` | **CAP008** `cap-undecided` (SP: an Error for every atom and trust level). A resolved `boto3.client("dynamodb").put_item` is a `store.write` no grant of `playback` covers: **CAP001** denied. Granted as a bare `may store.write;` to quieten it: **GUAR002** Unresolved against `history_eu` and `events`, because the `store` slot is open |
| 8 | `eu/keyspace.cql` says `'eu-west': 2`; `topics.tf` says `min.insync.replicas = 1` | **GUAR003** Error twice: `rf` 2 under 3; `delivery = at_least_once` needs `min.insync.replicas >= 2` with `acks=all` |
| 9 | `producer.send("play-events", value=evt)` with no key | **GUAR002**: `events` offers `ordering = per_key`, slot `key` absent |
| 10 | `history_eu` set to `consistency(read) = local_one` while a step `needs session >= read_your_writes` | **GUAR004**: write 2 plus read 1 is not above `rf` 3 |
| 11 | `charge()` stops calling the audit logger | **CLAIM006** refuted, naming the impl whose summary lacks `audit.emit` |
| 12 | every `offers` deleted from `history_eu` to make findings go away | **GUAR001** Unresolved (required) on `records_view`: nothing offers `consistency`. Deleting the `needs` as well leaves an honest but empty model; `critical;` owners still owe their evidence |

## 5. Where static checking stops being honest

1. **The deployed cluster is not the repository.** GUAR003 proves the committed `.cql`, `.tf`, Helm values or `cassandra.yaml` agree with the model. It proves nothing about a keyspace altered by hand. We say so in the finding's help text, and we do not invent a pass: an offer with no config is Unresolved. If a project wants more, a frob evidence event (a drift check such as an empty `terraform plan`) can be required for critical offers through PM051; grimble reads none of it.
2. **Driver and session defaults.** A consistency level set once on a session, a profile or a config file is not at the call site. The ladder gives `config` (May) when the file is declared and `unknown` otherwise. Expect many Unresolved on first adoption; the fix is a literal at one wrapper declared with `provides ... via`, which is also better code.
3. **The guarantee's meaning.** The pack's order `one < local_quorum < quorum` is vocabulary. Whether the engine honours it under partition is a Jepsen-class question; only class C evidence speaks to it, and a mocked client below the DAO is invisible to the reach check (evidence-strength 4.1 states the same limit).
4. **Budgets are not measurements.** A `within` sum is the worst case the design allows, not a p99. No tail latency, capacity, stampede or hot-partition claim is proved here. `bound utilization` stays Unresolved.
5. **Runtime control planes.** Flag percentages, limiter values, mesh policy applied by an operator, DNS failover: if it is not a committed literal it is Unresolved or out of scope. A canary's analysis step can be bound only where it is a manifest in the repository.
6. **Pooled multi-tenancy.** A `carried` tenant dimension proves node-level separation. That every query in a shared table filters by tenant is a per-query data-flow fact; a pack detector can flag a missing key slot, and everything else is Unresolved. We do not claim row-level isolation.
7. **Idempotency under concurrency, fencing at the resource, consensus safety.** A twice-called test does not prove a dedupe race is absent. The second kind (property, or a proof harness) reduces the risk; it does not remove it.
8. **"Every large-company stack".** The grammar can state them all, because products are pack rows. The checking depth is per detector: a client library or language with no detector row is `no-detector` Unresolved, visible in the matrix, never clean.

## 6. Builds on, collides with, and slice order

| Planned work | Relation |
|---|---|
| evidence-strength slices 1-9 | builds on. `offers` obligations enter PLAN005 with the architecture promises of slice 7; nothing here changes slices 1-4 |
| step-properties.md (SP) | builds on, and shares its slice 0: the `store.read`/`store.write` atoms and callee rows, CAP008 for undecided uses, PLAN062/063 for budgets, the step body, and the `double` model item of EF 6.2 for test-defined stores (`double-undeclared`, `double-unverified`). SP's section 8 already lists ~8D47X8P, ~ZYFWQ88, ~870VBCF, ~DV558BD and ~AZ2MT42 as shared; the two pages agree |
| capabilities.md, ~FZ3G6WK, ~867GGVJ (core-effects pack), ~6ZD117V (effect summaries) | builds on: typed slots, the `config` rung, summaries for CLAIM006. GUAR002 is one more reader of the per-use slot values |
| ~5NR79CM and the embedded `grimble-sysdesign` pack (STORE101-105, SYSDESIGN101-104, GRAMMAR101-104 exist) | builds on: engine-specific arithmetic (GUAR004 rows) and product lints belong in that pack as GRL over the model |
| ~G99DAXB, ~43DYKWJ, ~JFZHKS8 (store, cache, queue and node clauses) | **collides.** They add about fifteen keywords, and their scopes name the v1 Python tree (`strata-core/...`, `src/frob/strata/_models.py`). Recommend re-scoping each to dimension rows in the pack |
| ~R23NRVT (SYSDESIGN503 no consistency), ~8D47X8P (SYSDESIGN410 consumer dedupe), ~ZYFWQ88 (hedge to a non-idempotent target), ~77ZBPRY (RPO without RTO), ~FFP9JWP (outbox relay) | **overlap.** 503 is GUAR001's unknown case; 410 and 303 are PLAN016 widened; the other two become pack rules over `offers`. One root cause, one finding: retire or re-point them |
| ~EMT1JYG (ConfigDoc contract), ~J4YX5HQ (Terraform ingestion), the Kubernetes and Helm readers under ~3M1J0DR | **prerequisite** for GUAR003, and also written against the Python tree; they need a Rust re-scope before slice D5 |
| ~DV558BD (store client kinds), ~AZ2MT42 (engine vocabulary) | SP slice 0 owns them; this page only adds slots to that one table |
| ~AGD0PHX and the `bound` tickets SP names (~XRZXC2Z, ~FJDDGRC, ~BFYVT02, ~JMWJ651); ~6ZD3259 (contract compat by member) | builds on; `bound age` for a cached read needs the first group |
| ~SF024AX (surface syntax for `stateful` and `idempotent`), ~5ZH9TDJ (PLAN016 handle-arm path) | touch the same PLAN016 repeated set; decide together with the widening |
| open questions 1 (lattices), 21 (delivery semantics), 22 (R7 through a queue) | 1 and 21 are answered here; 22 stays open and limits reach through `topic` waypoints |
| keyword-renames.md | independent |

Recommended order. Evidence slices 1 to 4 go first and unchanged; none of the slices below touches `plan.rs` evidence code before then.

| # | Slice | Where | Waits for |
|---|---|---|---|
| D1 | `dimension`, `offers`, `needs`: parse, fmt, kernel closure, GUAR001 | grimble-model | evidence slice 2 (both edit `parse`) |
| D2 | `dist-effects` pack: dimensions, the added slots, slot extraction for the first clients (Cassandra, Kafka, Redis in Python and Rust) | packs, gob-ir registry | SP slice 0, ~867GGVJ |
| D3 | GUAR002 | grimble-bind `caps.rs` | D1, D2, SP slice 1 (CAP008), evidence slice 4 (it reads the same CAP pass) |
| D4 | PLAN016 widening; the PLAN062 extension if accepted | grimble-model `plan_check.rs` | D1, SP slices 2 and 5 |
| D5 | `config` clause, config rows, GUAR003 (CQL and properties first, then HCL, then Kubernetes YAML) | grimble-model, gob config readers | ~EMT1JYG re-scoped |
| D6 | `always` claim, CLAIM006; GUAR004 rows | grimble-bind, sysdesign pack | ~6ZD117V |
| D7 | ~~`offers` as class C obligations~~ dropped (evidence-foundations.md decision 7) | - | - |

D1 alone gives residency and need-versus-offer checking with no code analysis, so it is the cheapest useful cut.

## 7. Open decisions for the user

1. **The words** `dimension`, `offers`, `needs`, `always`. Alternatives: `lattice`, `guarantees`, `expects`, `every`. `provides` and `requires` are taken.
2. **Where a step's `needs` is written**: in SP's step body (as above), or only on impls and flows.
3. **Critical for offers.** Proposed: an offer is critical when a `critical;` owner needs it. The alternative, every `consistency(write)` offer critical, marks most stores.
4. **Should an unknown offer gate at once?** Proposed yes (fail closed). The adoption cost is one finding per store the first time anything `needs` it.
5. **Retire or re-point the overlapping SYSDESIGN tickets** (section 6), and re-scope the three grammar tickets to pack data.
6. **GUAR004 arithmetic in core or in the sysdesign pack.** Proposed pack: it is per engine.
7. **A drift evidence event for critical offers** (section 5 item 1) through PM051: wanted, or leave the stated limit.
8. **`rf` as a dimension** (as written) or as a slot of `consistency`. A dimension keeps the config row simple.
9. **PLAN062 over repeats.** SP sums `within` on the main chain. Proposed: every path, multiplied by arm retries and by `on_fault retry`, since that is the latency a caller can see. It makes the section 4 model fail at 2.1 s.
