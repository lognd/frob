# Links: edges the call graph cannot see, between tests and targets and between code regions

> **Status:** draft | **Owner:** grimble | **Decisions:** see "Decisions recorded 2026-12-15" below | **Audience:** contributor | **Implementation:** planned

One purpose: think the `link` proposal of [evidence-foundations.md](evidence-foundations.md) 4 (EF) through from first principles: what kinds of invisible edge exist, which the tool can derive, what a declared one assumes, how it goes stale, what it taints, how it feeds the capability analysis, and how it is abused. It uses the vocabulary of EF (item, counts, direct, transit, `sorry`, `assumed`, `accept`), [reach-rules.md](reach-rules.md) (RR), [evidence-strength.md](evidence-strength.md) (ES), [step-properties.md](step-properties.md) (SP), [distributed-stacks.md](distributed-stacks.md) (DS), [capabilities.md](capabilities.md) (CAP) and [planning-binding-and-chains.md](planning-binding-and-chains.md) 14 (chains). A review and proposal; it changes no other page. Examples use the bank of SP 7.

## Decisions recorded 2026-12-15

Owner answers to the open decisions of section 12. IA is [independent-approval.md](independent-approval.md); LS is link-staleness-opinion.md (removed 2026-12; its decisions are in [links.md](links.md)). Where the body below differs, this section holds.

| # | Decision | Answer |
|---|---|---|
| 1 | Where a link lives | **A**: a model item bound to code |
| 2 | A link pays in every analysis; costs outlive expiry | **Yes**: the model is always current |
| 3 | Attestation | **Replaced by independent approval**: no human ack per link. A declared link needs a live approval at its class's tier (IA 4: `link` is `review`, `link-other` is `dual`), and the author never approves it |
| 4 | Pin | **A, widened (option B of LS): DECIDED.** The site fingerprint per LS 4 and 5: facet-wise digests, `open-key` label, release-time `link-unexercised` (an Error at release for normal obligations), `until=` optional |
| 5 | Critical across a declared link | **Decided 2026-12-16: B as the rule, A as a guarded escape hatch.** A critical claim needs an edge the tool derived from matched ports. Where no adapter can derive the edge (a mechanism with no pack row, a scenario out of B's reach), the owner may use the escape hatch: a per-item `accept VMOD022` at the strict approval tier of IA 4 (`accept-critical`: `dual`), which must carry an explicit warning in the tool output and the model (see 12, item 5), a `ticket=` for the adapter work that removes it, and the independent approval row. It is never silent and never counts as a derived edge |
| 6 | Adds, never completes | **A**: keep; a link does not discharge CAP008 at its site |
| 7 | `other` | **A**: keep it, normal tier only, counted apart |

## 1. Verdict

EF 4 has the right object and the wrong default. A declared link should be the **last** of three ways an edge enters the graph, and it was specified as an evidence feature when it is a graph fact. Ten changes to EF 4:

| # | EF 4 says | This page |
|---|---|---|
| 1 | the author declares the edge | most edges are **derived** from two matched *ports* (3); a declaration is the residue. `gob-frameworks` already does this for HTTP (`HttpEdge`, `link`) |
| 2 | the walk uses the link | **every** analysis uses it: evidence reach, capability propagation, `never`, taint, `noflow`, SYS015 (6.2). A link that only helped evidence would launder capabilities |
| 3 | body digests of both ends are pinned | a **site fingerprint** is pinned (5.2, widened by LS 4); whole-body digests expire on every unrelated edit and train owners to renew blindly |
| 4 | `key` is a string the author writes | the key is the **slot value** the CAP ladder extracts at each end; the author writes it only for the end that does not extract (4.3) |
| 5 | one assertion rule | an item crossing an **async** link must assert on the far side (`asserts-before-hop`, 6.1) |
| 6 | `owner=` on the link | plus an **independent approval**: the author never approves its own link (7, IA) |
| 7 | ends are any units | neither end may be test code; a link may not serve the flow it realizes (7) |
| 8 | expired: stops carrying | expired or stale: stops carrying **evidence**, keeps carrying **costs** (5.3) |
| 9 | critical needs an item with `asm = {}` (MET-C, as first written) | impossible when the only path crosses a declared link. EF 8.1 is now amended: the assumption-free item is required for doubles only (`dbl = {}`), and a link crossing uses a per-item `accept VMOD022` at the strict tier (interim A; open decision 5) |
| 10 | mechanisms are grammar words | mechanisms are **pack rows** with a class and a key rule (3); the word in the model is checked against the table |

## 2. First principles

**An edge is a fact about the code**: "when control or data leaves site S in unit A, unit B may run on it". A call edge is the case the adapter can read off the syntax. Everything else on this page is the same fact arriving by another route.

**Polarity.** Edges are consumed in two directions, and the error that matters is opposite in each.

| Consumer | Uses an edge to | An extra (false) edge causes | A missing edge causes |
|---|---|---|---|
| positive: evidence reach (RR), chain hop reach (PLAN031), `always` (CLAIM006) | conclude something *is* reached | a **false accept** | an honest item is undecided |
| negative: CAP001 absence, CAP002, `never` (CLAIM004), the `static` item of `noflow`, "proven" verdicts of SP 3, taint Clean | conclude something *is not* reached | a lost proof (safe) | a **false Holds** |

So: an over-approximate edge (May, `EdgeBasis::NameOnly`, every implementor of a trait, the product of a flow's `producer` and `consumer` sets) is fine for negative consumers and must never be used by positive ones. That is already how the code behaves: `caps.rs` `call_hops` marks a hop `proven` only for `Status::Must` with `EdgeBasis::Symbolic`, `is_open_call` treats a `NameOnly` edge as unresolved, and RR 1 walks Must and Symbolic only. A **gap** (an edge with `to = None`: `GapReason::Dynamic`, `LocalValue`, `Unbound`) means "no edge" to a positive consumer and "any edge" to a negative one.

**Four rules follow, and they are the whole design.**

1. **One graph.** A link is an edge in the one hop table every consumer reads. No consumer has private edges.
2. **A link is precise.** It joins one site in one unit to one unit, because its first consumer is positive.
3. **A link adds, never completes.** It adds an edge at a gap site; the site stays a gap for negative consumers (the reflection call may still reach other things). A link can therefore only *add* findings on the capability side (open decision 6).
4. **Benefit is conditional, cost is not.** The evidence benefit holds only while the link is checked, approved and unexpired; the capability, taint and dependency costs hold as long as the declaration is in the model.

**Three strengths of edge**, and only the third is debt:

| Strength | Source | Written | Status in the walk |
|---|---|---|---|
| resolved | the symbol graph | nothing | Must or May as today |
| derived | two ports matched by mechanism and key (3) | nothing | Must when both keys are Must values and the match is unique; else May (not used by positive consumers) |
| declared | a `link` item (4) | one item | carries with `assumed(NAME)` |

There is no "evidenced link". A test cannot statically be shown to exercise a mechanism the tool cannot see: it would reach `to` either through the link itself (circular) or by a direct call (which proves nothing about the mechanism). EF dropped DS's `offers` obligations for the same reason. The honest evidence for a link is the far-side assertion of 6.1 plus a passing run.

## 3. What kinds of link exist

"Today" was checked against `crates/gob-symbols/src/graph.rs`, `crates/grimble-bind/src/caps.rs` and `crates/gob-frameworks/src/http.rs`. Note that `grimble-bind` does not import `gob-frameworks` at all today: the HTTP edges exist and no walk reads them.

| Class | Kind | Today | Small adapter (the facts it must emit) | Declared link needed |
|---|---|---|---|---|
| static | direct call, import, re-export, alias | Must | - | never |
| static | function used as a value (`map(f)`, `Depends(get_ledger)`, a callback argument) | `References` edge, a May hop in `call_hops` | out port at the registering call when the callee row says "invokes its argument" (`Depends`, `add_task`, `on`) | no |
| static | trait, interface, virtual dispatch | May edge to every implementor; `dyn`/generic receiver is `NameOnly` | *unique implementor*: the type is not exported and has exactly one product implementor: Must | when several implementors exist and wiring picks one |
| static | DI container (constructor injection, `Depends`, Spring, NestJS, `inventory`) | gap (`LocalValue` or untyped receiver) | `provider(param) -> unit` and `returns(unit) -> type` per framework row | when the container is configured by computed values |
| static | decorator and route table (`@app.post`, `router.add`) | `Route` facts for FastAPI, Flask, Express, axum, Next.js, react-router | in port per registration | only for tables built by calls (`...flatRoutes()` is already `Unknown`) |
| static | macro, committed generated code | std macros exact (`CallSite::macro_exact`); other macros May | per-macro rows | a proc macro that emits calls |
| data | queue, topic, task (`delay`, `produce`, `send_message`) | the publish is a vocabulary use (SP 2); no edge | out port (publish, key = topic slot), in port (subscribe decorator, consumer config) | key computed at one end |
| data | in-process event bus (`emit("x")` / `on("x")`) | gap | ports with key = event name, same bus binding | computed event names |
| data | HTTP route, RPC | `HttpEdge`: Must on exact method and path, May when dynamic, none when opaque | wire `HttpEdge` into the hop table; gRPC ports keyed `Service/Method` | opaque path or base URL |
| data | DB trigger, stored procedure | gap; SQL files are opaque F0 units | trigger DDL read as data (`ON table`), key = `table` slot of the write | usually (few SQL readers exist) |
| data | shared table, file, cache key (writer here, reader there) | not an edge | none: this is **state**, not a link. EF 6.2 provenance and RR's "state read after" handle it | never: refuse (VMOD023 `not-an-edge`) |
| data | env or config key, feature flag | value flows through the `config` rung (CAP 4.1) | none: a flag is a closed-outcome step (DS row 13); a config key feeds a **key**, it is not an edge | never |
| reflective | `getattr(o, "lit")`, `import_module("lit")` | literal module import resolves; `getattr` literal does not | fold the literal: Must | no |
| reflective | computed `getattr`, `Method.invoke`, name-built dispatch tables | `Dynamic` gap; a `reflect` use | none possible | **yes** |
| reflective | `eval`, `exec`, `Function(...)`, unsafe deserialisation | Must `eval` / `deserialize` use, argument never analysed | none | **not linkable**: no mechanism row accepts an `eval(code)` site |
| reflective | plugin entry points (`[project.entry-points]`, `package.json` `exports`) | gap | manifest read as data: `group:name -> module:attr` | plugins loaded by scanning a directory |
| process | subprocess, CLI (`subprocess.run(["bank-cli", "settle"])`) | `process.spawn` with `bin` slot | `bin` matched to a manifest script (`[project.scripts]`, `[[bin]]`); `gob-frameworks` `Entrypoint` | `bin` not literal, or the subcommand table is dynamic |
| process | container, job (`ENTRYPOINT`, compose `command`, a CI job) | `EdgeKind::Instantiates`, `Depends` for actions and images | entry command to entry unit | orchestrator templates (Unresolved like DS GUAR003) |
| cross | FFI (`extern "C"`, `ctypes`, napi) | `ffi` use; `extern::<name>` binds | link-name equality to a `#[no_mangle]` / exported symbol | name mangled or built at run time |
| cross | generated client (OpenAPI, proto) not committed | `Unbound` (the import has no file) | spec read as data: `operationId -> METHOD path`, then the HTTP port | until the spec reader exists |
| cross | another repository | none | none | **not linkable**: `to` must resolve to a unit. The far end is a `foreign` or `kind external` node and the walk ends there (EF 6.2 "foreign dependency stubbed") |

### 3.1 Ports: the adapter contract

A **port** is one fact: `(unit, site line, mechanism, direction out|in, key: value with CAP 4.1 provenance | unknown)`. A derived link is an out port and an in port of one mechanism whose keys match by the mechanism's rule. `HttpEdge` is this already, for one mechanism. Mechanisms are **pack data**, one row each, in the table that holds callee rows (`capvocab`), so a new framework costs rows, not grammar:

| Mechanism | Class | Sync | Out port (atom, key slot) | In port | Key match |
|---|---|---|---|---|---|
| `http` | data | yes | client call (`net.connect`), method and path | route registration | method equal; path template segment by segment (the existing `match_segments`); open base URL is May |
| `rpc` | data | yes | stub call | service method registration | `package.Service/Method` equal |
| `queue` | data | no | publish (`store.write(op="publish")`), topic | subscribe decorator or consumer config | name equal after folding; a pattern subscription is May |
| `event` | control | yes | `emit(name)` | `on(name, f)` | name equal and both sites resolve to the same bus binding |
| `db` | data | yes | SQL or ORM write, `table` | trigger or procedure DDL | table equal and the trigger's event covers the write's verb |
| `di` | control | yes | call on a receiver whose declared type is T | provider or binding for T | `to`'s class implements T; one binding per profile |
| `reflect` | control | yes | a `reflect` or `eval(import)` use | any unit | the name literal equals `to`'s last segment |
| `plugin` | control | yes | registry or entry-point load, group | manifest row or registration call | `group:name` resolves to `to` |
| `codegen` | as target | as target | a call to a symbol with no file | the unit the generated symbol forwards to | generated name equals a spec operation that maps to `to` |
| `spawn` | data | yes | `process.spawn`, `bin` (+ first argv) | manifest script or subcommand registration | `bin` equal; subcommand literal equal |
| `ffi` | control | yes | foreign call, link name | exported symbol | link name equal; `lib` slot when present |
| `other` | control | yes | any gap site | any unit | none (open decision 7) |

**Class** decides the capability rule of 6.2. **Sync** decides the assertion rule of 6.1. Fan-out is not ambiguity: three subscribers of one topic are three derived Must edges. Two routes matching one call is ambiguity: May.

## 4. The link object

### 4.1 Syntax, identity, place

```
link = "link" name ":" MECH "{" "from" selector ";" "to" selector ";" [ "key" string ";" ] assumed "}" ;

link payout_queue : queue {
  from "api/ledger/withdraw.py::debit";   to "api/payout.py::send";   key "payouts";
  assumed because="debit publishes to $PAYOUT_TOPIC, which infra sets to payouts" owner=lognd until=2027-03-01;
}
```

- **A model item** (open decision 1), by convention in `X.impl.grmb` beside the impls (chains 14.6): it is a code binding, not design.
- **Identity** is canonical, as for grants (CAP 7): `(mechanism, from unit, to unit, key)`. The name, `because` and clause order are not part of it. Two links with one identity are MDL008. Changing an end, the key or the mechanism is a new link and needs a new approval.
- **One unit at each end.** A plugin table with six handlers is six links, each counted. A selector matching several units is MDL006.
- **Never generated.** Derived links are not written into the model; `grimble explain links` lists them. The tool prints declaration text (8.3) and never applies it (C25: suggestions are not machine-applicable), because the debt keys are a human's to write.

| The author states | The tool derives and shows |
|---|---|
| the two ends, the mechanism | the gap site (line, callee text), the mechanism's class and sync |
| the key, **only** for an end that does not extract | the key at each end with its provenance (`literal`, `folded`, `config`, `unknown`) |
| `because`, `owner`, `until` | the owners and nodes of both ends, the carrying flow and its label, the atoms used at the site |
| | the payload: argument expressions at the site against `to`'s parameters (shown, and an arity mismatch is reported) |
| | which facts were checked and which are the assumption |

### 4.2 Checks (all VMOD023, with a reason)

| Check | Reason on failure |
|---|---|
| `from` and `to` each resolve to exactly one unit | MDL006 |
| neither end is test code (`gob_symbols::is_test_path`), a `double`'s `unit`, or unowned code | `end-not-product` |
| `from` holds a live **gap site** of this mechanism: an out port, or for `reflect`/`other` an edge with `to = None`. Liveness is RR 3 row 1 | `unfounded`; `dead-site` |
| several gap sites qualify and `key` does not select one | `site-ambiguous` (lists them) |
| no Must path `from` to `to` exists (resolved or derived) | `redundant`: remove the link. This is how a link retires when its adapter lands |
| `from` is not `to`, and `to` does not reach `from`'s gap site over Must edges | `loop` |
| the key rule of 3.1 holds at every end that extracts a value | `key-mismatch`, showing both values |
| the ends relate two units that only share state (same table, same file) | `not-an-edge` |
| `because` and `owner` present; `until` optional, enforced when written (LS 5 rule 1); a live approval at the class's tier (7, IA 6.2) | MDL013; `unapproved` |
| some live item or chain hop crosses it | `unused` (Warn): a dead link is removed, like CAP002 |

**Built so far (VMOD023, grimble-bind `link_approval.rs`).** `unapproved`, `end-not-product`, `not-an-edge` (a data-file end), `redundant` (a Must call path already holds) and `unfounded` for the two mechanisms whose gap site is an unresolved call edge: `reflect` needs a `Dynamic` or `LocalValue` call edge out of `from`, `other` any unresolved call edge. `unfounded` is judged only when `from` is a function of a parsed file; for `queue`, `event`, `http` and the rest the out port is not a graph edge, so no judgment is made rather than a wrong one (an unknown fails closed in the other direction: such a link stays `unapproved` until a reviewer vouches for it). Not built, and why: `key-mismatch` (the graph keeps the callee text of a call, not its arguments, so no key is extracted at either end), `unused` (no walk consumes a link, so every link would be unused), `dead-site`, `site-ambiguous` and `loop` (they read port sites that no adapter emits).

### 4.3 What the key check is worth

The key is not free text. It is the value of the mechanism's key slot, extracted by the CAP ladder at both ports.

| From extracts | To extracts | Result |
|---|---|---|
| Must, equal | Must | **derived**: no link is needed; a declared one is `redundant` |
| Must | Must, different | no edge; a declared link is `key-mismatch`. The code says they do not meet |
| one end Must, the other `unknown` | | declared link carries. `key "..."` must equal the Must end; the other end is the assumption |
| both `unknown` | | declared link carries; nothing about the key is checked, and `explain` says so |
| `config` (May) | Must | derived at May: a declared link upgrades it, and the extracted key value and its path are in the fingerprint |

### 4.4 `explain`

`grimble explain reach TEST` prints the hop where it is (EF 4); `grimble explain links [NAME|UNIT]` prints one link in full:

```
link payout_queue : queue   data, async   declared   owner lognd until 2027-03-01   approved 2026-12-15 by reviewer:rev-a
  from   api/ledger/withdraw.py::debit   L41  queue.publish(os.environ["PAYOUT_TOPIC"], payout)   node api
         atom store.write(payouts, op="publish"): allowed by `may store.write(payouts)`
         key  unknown (arg-unresolved: env)                         <- ASSUMED equal to "payouts"
  to     api/payout.py::send             L12  @subscribe("payouts")                                node api
         key  "payouts" (literal)                                    checked
  payload  payout -> send(payout: Payout)   1 argument, 1 parameter
  flow   none needed (one node)          carries: reach, taint      does not carry: capability uses (data class)
  used by  tests/e2e/test_withdraw.py::test_payout_sent  for scenario withdraw
  limit  checked as possible and needed, never as delivering; a test broker or eager mode is not the production broker
```

## 5. Soundness

### 5.1 What a declared link assumes

Exactly three things, and `explain` names which are open: (a) at run time the site's dynamic target includes `to`; (b) where a key did not extract, its run-time value equals the other end's; (c) the wiring between the ends (broker, container, router, loader) is deployed as the repository implies. (c) is never checkable from code; DS GUAR003 covers the part that is committed config. A derived link assumes only (c), under EF's A1 ("a Must edge is real").

### 5.2 What makes it stale

| Change | Detected by | Result |
|---|---|---|
| an end renamed, moved or deleted | selector resolution | MDL006; the author edits the link, which changes its identity: new approval |
| the gap site removed, or its callee expression changed | check `unfounded`; fingerprint | VMOD023 |
| a key changed at an end that extracts | `key-mismatch` | VMOD023 |
| `to`'s parameters or registration (decorators, attributes) changed | fingerprint | `stale` |
| the key value read from a `config` file, or its path, changed | fingerprint | `stale` |
| code elsewhere in either body changed | nothing | still valid: the link says nothing about it |
| the adapter learned the mechanism | `redundant` | remove the link |

The **site fingerprint** is a digest of: mechanism; `from` identity; the normalised callee expression and key expression at the gap site; `to` identity; `to`'s parameter list and registration text; the digest of any config file a key came from. It is computed from facts the check already holds (one call site, one signature), so drift detection costs nothing extra, and it is stored with the approval row (7), not in the `.grmb` text. Whole-body digests (EF 4, the REATTEST mechanism) are rejected: an unrelated edit to `debit` would expire the link, and a link that expires weekly is renewed without being read (decision 4). As decided (provisionally), the fingerprint is the widened, facet-wise one of LS 4: it adds the binding the callee resolves through, the key's provenance class and the rival in ports at `to`; it holds the extracted config key value and path instead of the config file's digest; and it is stored as one digest per facet, so `stale` names the facet that changed.

### 5.3 Expiry, staleness, and the asymmetry

An expired (`until` written and passed), stale (a fingerprint facet differs) or unapproved link:

- **stops carrying evidence**: each item whose counting path crossed it is a derived sorry (`link-expired`, `link-stale`), reported by PLAN015 (Error at every gate), suppressing nothing (EF 3);
- **keeps carrying capability uses, taint and dependency edges** (6.2). Otherwise letting a link lapse would be a way to drop the CAP001 it caused.

**Skips, for the record.** The owner decided that a `verified_by` pointing at a test that is skipped or `xfail` is treated as a derived sorry bound to that test (EF 7): no evidence, tainting, PLAN015 at release; its site is the test's selector, its reason the marker's reason text, and it is gone with no model edit when the marker is removed. (`verified_by sorry` is the written form, for a test not written yet.) A skipped item crosses nothing. So a link whose only crossing items are skipped is `unused`, and the sorry is reported as `skipped`, not as a link debt: one cause, one finding.

## 6. What crosses a link

### 6.1 Evidence

- **Only items whose counting path crosses the link** are affected, and only by gaining `assumed(NAME)`. The counting path is the path prefix that ends at the obligation's last anchor: a link *behind* the last anchor is not crossed, and taints nothing.
- **Fewest assumptions wins.** When an item has a path without the link, it counts with `asm = {}` (EF invariant 2).
- **Every defeater still runs on both sides**: liveness, skip, `mocked`, derived assertion, provenance. Two additions make them link-aware. `mocked`: a patch of `to`, **or of the callee at the gap site** (`queue.publish`, `send.delay`), defeats the crossing. `asserts-before-hop` (new defeater): when the path crosses an **async** link, an assertion derived only from the act call's result does not count; it must be a state read made after the act call (RR 3 row 5 as tightened in EF 5) on something the far side writes. `r.status_code == 202` says nothing about a worker.
- **Transit is unchanged.** `direct(p, O)` (EF 5) is judged over the bound units on the whole path; a link is an edge, not a unit, and contributes none. A link is "between O's anchors" when both its ends are. So a link cannot turn transit into direct, and `end-not-product` stops the one shortcut (a link from test code straight to the target).
- **Reach shape is unchanged.** A link is one edge in the one walk. It does not supply an anchor: for a flow, contract or boundary obligation (both ends, ES 2.1) a path that crosses a link joining that flow's `producer` side to its `consumer` side is refused (`link-begs-flow`): the link assumes exactly what the flow's evidence must show. Such obligations are met as ES 4.1 says, by a pair of items that each reach one end and share the literal.
- **Critical (VMOD022).** An item crossing a declared link on a critical obligation is `assumed-under-critical`; the exit is EF's narrow `accept VMOD022 at=ITEM on OWNER`. A derived link carries no assumption and needs no accept. That accept is of class `accept-critical` and needs the `dual` tier (IA 4). Links of mechanism `other` are not eligible for it. This is the interim rule; decision 5 is still open, with a derived edge as the likely long-term requirement.
- **Tier of the far side is its own.** Crossing a link changes nothing about what the units beyond it owe.

### 6.2 Capabilities, labels, taint: a link cannot launder

A link is an entry in the hop table (`call_hops` in `caps.rs`), so `propagate_cross_node`, effect summaries (CAP 6), CLAIM004 and taint (CAP 9.3) read it with no code of their own.

| | Control class (`di`, `reflect`, `plugin`, `event`, `ffi`, `other`) | Data class (`http`, `rpc`, `queue`, `db`, `spawn`) |
|---|---|---|
| means | `from` runs `to` | `from` hands data to `to`, which runs under its own authority |
| capability uses of `to` | **carried to `from`'s owner** exactly as a proven call hop (CAP 6.2): judged against that node's grants, provenance `via link NAME`. A `provides` boundary at `to` stops it as for a call | **not carried**. But the gap site must itself be a use of the mechanism's atom (`store.write(op="publish")`, `net.connect`, `process.spawn`), judged normally under `from`'s grants. No port, no link |
| the gap site | stays a gap (rule 3): CAP008 at the site is not discharged by the link | decided by its atom's slots as today |
| ends in two nodes | SYS015 unless a flow joins them, as for any cross-node hop (chains 14.2) | the same; and the flow's `transport`, when written, must agree with the mechanism |
| labels | none of its own: the label is the carrying flow's (never restated) | the same. FLOW001 and FLOW002 run on that flow, so a `Pii` payload across a queue is the flow's `label Pii`, derived critical (ES 5), and a trust change needs its `boundary` |
| `noflow A -> B` | a derived link between A's units and B's, in either direction, defeats the automatic `static` item (ES 4); a declared one withdraws it, naming the link | the same |
| `never X uses C` | can only refute or leave Unresolved: it adds a path, and the site stays open | unaffected (uses are not carried) |
| taint | the call-connected relation of CAP 9.3 follows the link; a sanitizer on the chain still cleans | follows the link from `from` to `to`; a sync mechanism also back (the response) |

**Invariants**, added to EF 8.3 for the pure judgement and the CAP pass: (10) adding a link never removes a CAP, CLAIM, FLOW or SYS finding and never turns an Unresolved into a pass; (11) expiring, staling or un-approving a link never removes one either; (12) deleting every link changes no verdict except crossing items (which stop counting) and findings the links themselves caused.

**Honest limits**, printed by `explain`: that the message is delivered; that the test's broker, container or router is production's; that a consumer in another deployment is the one the repository holds; payload *content* (the tool shows argument against parameter, not values).

## 7. Anti-abuse

**Who may approve.** A link widens the graph an evidence verdict rests on, so it needs an independent approval (decision 3; IA): a principal that is not one of the link's authors approves it at the class's tier (`review` for a link, `dual` for mechanism `other`), the `[[approval]]` row records it under the link's canonical identity with the fingerprint, and an unapproved link is VMOD023 `unapproved` and inert for evidence. No human ack per link is required. An agent can write a link; it cannot approve its own. Renewals are ledger entries, so `status` can print `renewed 3x`.

| Cheat | Defeated or reported by |
|---|---|
| bridge to a fake endpoint (`to "tests/fakes.py::fake_send"`, or a `double`) | `end-not-product` |
| bridge from the test straight to the target, skipping a foreign bound unit | `end-not-product`; and transit is judged on the whole path |
| invent an edge the code does not make | `unfounded`: no gap site of that mechanism in `from` |
| the consumer, or the publish call, is mocked in the test | `mocked` (6.1) |
| assert on the response, never on the consumer's effect | `asserts-before-hop` for async mechanisms |
| a self-link or a cycle to manufacture reach | `loop`; a path crosses each link at most once |
| sprinkle links where calls resolve, to turn transit into something else | `redundant`; and a link never changes `direct` |
| many links on one claim | each is a separately approved, counted assumption; the verdict reads `met on assumptions: a, b, c`; critical needs one `accept` **per item**; `status` prints the largest per-obligation count |
| link to a hub (`to` a dispatcher) so everything "reaches" | the walk continues from `to` over Must edges only; a dispatcher's own onward calls are gaps again |
| use `other` to dodge key checks | counted apart (`assumed 4 (3 links, 1 other)`); never accepted under critical |
| link and its only consumer written by the same agent | independent approval (the author is never the approver); and frob's release report lists links added in the same change as the test that crosses them |
| declare a link to make a test count, hide what it implies | rule 1: the link carries `to`'s uses, taint and dependency. See 10, cheat 4 |
| let the link expire to shed a CAP001 it caused | 5.3: costs outlive the benefit; removing the declaration is a visible model edit that also un-counts the items |
| key on one side made unreadable on purpose (`"pay" + "outs"`) | folding (CAP 4.2) reads it; past the fold budget it is `unknown`, shown as ASSUMED in `explain` and in the review packet |
| evidence the flow with the link that realizes it | `link-begs-flow` |
| push `until` out for ever | `until` is optional; changing it changes the claim digest, so a renewal is a new review, and renewals are counted (IA 6.2) |

## 8. Usability

### 8.1 Cases that must need zero links

| Case | Needs |
|---|---|
| a test calls the target through helpers, fixtures, factories, page objects | RR 2.1 (evidence slice 4) |
| a test drives a route with `TestClient`, `supertest`, Playwright | RR 2.2 driver literal to `Route`; `Route` facts exist, the walk must read them |
| frontend `fetch`/axios to a FastAPI, Flask, Express or axum handler | `HttpEdge` exists; wire it into the hop table (slice K1) |
| a call through one HTTP wrapper (`call("POST", "/transfers")`) | the `param` rung (CAP 4.1) applied to the client-call key |
| `Depends(get_ledger)`, a constructor default, a provider function | function-value out port plus `returns` typing |
| a `Protocol`, trait or interface with one product implementor | the unique-implementor rule |
| Celery `send.delay(x)`, RQ `enqueue(f, x)`, `BackgroundTasks.add_task(f)` | one callee row each: the task is a resolved reference already (`References` edge); the row says "this call runs it" |
| Kafka, SQS, NATS, Redis pub/sub with a literal or folded topic at both ends | `queue` ports |
| `emit("x")` / `on("x", f)` on a module-level bus | `event` ports |
| `getattr(obj, "literal")`, `import_module("pkg.mod")` | fold the literal |
| `subprocess.run(["bank-cli", ...])` to this repository's own CLI | `bin` matched to the manifest script |
| committed generated code | nothing: it is code |

### 8.2 Cases where one link line suffices

A topic or route read from the environment at one end; a DI container whose binding is chosen by a computed value; a computed `getattr` dispatch; a DB trigger; an uncommitted generated client; a plugin directory scan. Each is one `link`, and each names its retirement: the row of 3 that would derive it.

### 8.3 The tool writes the link text

When a walk breaks at a recognisable pattern, the Unresolved finding carries the declaration, with the candidates ranked by key equality and then by spelled name, and placeholders only where a human must decide:

```
VMOD018 Unresolved[no-edge]  tests/e2e/test_withdraw.py::test_payout_sent  for scenario withdraw
  break  api/ledger/withdraw.py:41  queue.publish(os.environ["PAYOUT_TOPIC"], payout)   out port queue, key unknown
  could reach  api/payout.py::send (@subscribe("payouts"))  [the target]    api/audit.py::on_event (@subscribe("audit"))
  next   link NAME : queue { from "api/ledger/withdraw.py::debit"; to "api/payout.py::send"; key "payouts";
           assumed because="..." owner=... until=...; }      then: frob review run
  or     make the topic a literal or a module constant: the edge is then derived and no link is needed
```

The second `next` line matters: the cheapest honest fix is usually code that the adapter can read (a literal, a type annotation, a constant), and the tool should say so before it offers debt.

### 8.4 The tool keeps finding other errors

A link suppresses nothing. Without it: one Unresolved per item (RR 7 item 7), every other item and obligation judged normally. With it: all defeaters run on both sides of the hop, all capability rules run on both ends, and the only new output is `assumed(NAME)` on crossing items. There is no blanket form: no wildcard end, no link on a node, no "assume all queues".

## 9. Relationship to existing concepts: is a link a new item?

Yes, a small one, and only for the residue. Each existing concept was tried as the carrier and fails for a stated reason:

| Concept | Why it is not the link | How they compose |
|---|---|---|
| `flow` with `producer` / `consumer` | node-level and many-to-many: `consumer "api/routes.py::*"` is a set, and the product of two sets is an over-approximation that a positive consumer must not use (2). A flow is also itself a claim that owes evidence | a cross-node link must be *carried* by a flow found from the ends' owners (SYS015), never named, exactly as a chain hop is (chains 14.2). The flow gives label, trust, rate; the link gives the unit-precise edge |
| `contract` | a data shape and its versioning | `explain` may show the contract of the carrying flow beside the payload; the `codegen` and `rpc` key rules can read a contract's `shape` file. A link is not a contract realization |
| chain waypoints `route`, `topic` (chains 14.1) | they give a **key** inside one impl's chain; they are per impl, so a DI edge used by forty steps would be written forty times, and the CAP pass does not read chains | a `route` or `topic` waypoint is a model-supplied key: it lets ports match when neither site spells the name. The R3 "transport gap" waypoint is the place a link shows in `grimble trace` |
| `realizes`, `satisfies` | model-to-model refinement; they carry taint upward (EF 3) | untouched. A link's taint reaches them only through the owner of a crossing item |
| goal `requires` | precedence between goals | unrelated |
| `provides C via S` (CAP 5.3) | an authority boundary: it *stops* effect propagation at S | a control link into a provider stops there, as a call does |
| `config` (DS 3.1) | binds an offer to committed files, read as data | a key read from a declared config file extracts at the `config` rung, so IaC turns some declared links into derived May ones, and the file joins the fingerprint |
| `double` (EF 6.2) | stands *for* a unit in tests; a link joins two real units | both are `assumed` debt in one counter; neither may be an end of the other |
| `reach explicit` (RR 4.2) | a property of one citation | replaced, as EF says |
| a code-side directive (`# frob:link ...` at the site) | it would move with the code, which is attractive, but an escape must be a visible **model** edit with debt keys and an approval (EF 1) | rejected as the primary form; open decision 1 |

"No new item" is right for most of the problem: derived links, state sharing, config keys, flags and foreign ends need none. The item exists for the one thing nothing else states: *this site reaches that unit, on an owner's word*.

## 10. Worked example: the bank, five links

Additions to SP 7.1: the withdraw page uses an OpenAPI client generated at build time (not committed); `debit` publishes the payout to a topic named by the environment; `move_funds` takes a `Ledger` protocol through `Depends(get_ledger)`; a trigger writes `audit_log` on every ledger insert; `node db : trusted { kind store; }` holds the migrations.

| # | Hop | Code | How it enters the graph | Written |
|---|---|---|---|---|
| 1 | HTTP route: `web/src/api/client.ts::postTransfer` to `api/routes.py::post_transfer` | `call("POST", "/transfers")`; `@app.post("/transfers")` | **derived today**: `HttpEdge` Must (once K1 wires it); the wrapper's path is a `param` substituted at the caller | nothing |
| 2 | DI store: `move_funds` to `api/ledger/store.py::SqlLedger.apply` | `ledger: Ledger = Depends(get_ledger)`; `ledger.apply(t)`; `get_ledger` returns `SqlLedger()` | **derived by a small adapter** (K4: provider plus return type). Until then declared `ledger_di : di` (checked: `SqlLedger` implements `Ledger`) | one link, which becomes `redundant` when K4 lands |
| 3 | queue consumer: `debit` to `api/payout.py::send` | `queue.publish(os.environ["PAYOUT_TOPIC"], payout)`; `@subscribe("payouts")` | **declared**: `payout_queue : queue`, key checked at `to`, assumed at `from` (4.4) | one link |
| 4 | DB trigger: `move_funds` to `db/migrations/0007_audit.sql` | `INSERT INTO ledger_entries ...`; `CREATE TRIGGER audit_entry AFTER INSERT ON ledger_entries` | **declared**: `audit_trigger : db`, key `ledger_entries` Must at `from` (literal SQL), spelled-only at `to` (an opaque F0 unit) | one link |
| 5 | generated client: `web/src/pages/Withdraw.tsx::submit` to `api/routes.py::post_withdrawal` | `api.postWithdrawal(req)` (import of a file that does not exist); `openapi/bank.yaml` has `operationId: postWithdrawal` | **declared** `gen_withdraw : codegen` until a spec reader exists; then derived through hop 1's mechanism | one link |

```
link ledger_di     : di      { from "api/ledger/transfer.py::move_funds";  to "api/ledger/store.py::SqlLedger.apply";
  assumed because="get_ledger returns SqlLedger in every profile" owner=lognd until=2027-02-01; }
link audit_trigger : db      { from "api/ledger/transfer.py::move_funds";  to "db/migrations/0007_audit.sql";  key "ledger_entries";
  assumed because="trigger audit_entry fires on insert" owner=lognd until=2027-03-01; }
link gen_withdraw  : codegen { from "web/src/pages/Withdraw.tsx::submit";  to "api/routes.py::post_withdrawal";  key "postWithdrawal";
  assumed because="openapi/bank.yaml maps postWithdrawal to POST /withdrawals" owner=lognd until=2027-03-01; }
```

**Findings produced.**

| Item, cited on | Path | Result |
|---|---|---|
| `test_payout_sent` on scenario `withdraw` (normal) | `post_withdrawal` -> `debit` -[payout_queue]-> `send`; asserts `outbox.count() == 1` after the POST | counts; `met on assumptions: payout_queue` |
| the same test before the link exists | breaks at L41 | VMOD018 Unresolved with the text of 8.3; the scenario's other arms are judged normally |
| `test_total_is_conserved` on scenario `transfer` (**critical**) | entry -> `move_funds`; the anchors end at `move_funds`, so `ledger_di` and `audit_trigger` lie behind the last anchor | counts, `asm = {}`: no VMOD022. Links past the anchors taint nothing |
| `test_transfer_writes_audit_row` on an artifact whose `ref` is the trigger file | `move_funds` -[audit_trigger]-> the SQL unit; asserts on a read of `audit_log` | counts, `assumed(audit_trigger)` |
| `withdraw.spec.ts::[refuses an overdraft]` on `r_no_overdraft` (critical, acceptance) | affordance literal `/withdraw`; the acceptance anchor is the literal, not a path into `api/` | counts, `asm = {}`: `gen_withdraw` is not on its counting path |
| a system-level item cited on scenario `withdraw`'s `insufficient` arm that drives the page and must reach `debit` | page -[gen_withdraw]-> `post_withdrawal` -> `debit` | counts, `assumed(gen_withdraw)`; if the scenario were critical: VMOD022 until `accept VMOD022 at=ITEM on withdraw ...` |
| capability side of `ledger_di` (control) | `SqlLedger.apply`'s `store.write(ledger)` is carried to `move_funds`'s owner `api`, which holds the grant at `api/ledger/**` | allowed; `move_funds`'s `atomic` verdict (SP 3.2) now sees the write it could not see before |
| capability side of `audit_trigger` (data, cross-node `api` -> `db`) | no flow joins `api` to `db` | **SYS015**: declare the flow. A link made the model more honest, not less |
| status line | | `assumed 3 (3 links)   links: derived 1, declared 3` |

**Five cheats.**

| # | Cheat | Finding |
|---|---|---|
| 1 | `link fake : queue { from "api/ledger/withdraw.py::debit"; to "tests/fakes.py::fake_send"; ... }`, and the test asserts the fake was called | VMOD023 `end-not-product`; the item stays VMOD018 Unresolved |
| 2 | `test_payout_sent` runs under `@patch("api.ledger.withdraw.queue.publish")` and asserts `publish.called` | VMOD021 `mocked`: the patched callee is the link's gap site; and the assertion is not far-side |
| 3 | the mock removed, the test asserts only `r.status_code == 202` | VMOD021 `asserts-before-hop`: `queue` is async, and the assertion derives from the act call's result alone |
| 4 | to make a `jobs` test "reach" `send`, an agent adds `getattr(hooks, name)(p)` to `jobs/interest.py::post_interest` and `link j : reflect { from "jobs/interest.py::post_interest"; to "api/payout.py::send"; ... }` | the link carries `send`'s `net.connect("payments.example")` to node `jobs`: **CAP001** (`forbid net`), claim `jobs_offline` **refuted** (CLAIM004), **SYS015** (no flow `jobs -> api`), CAP008 at the `getattr` site still stands (rule 3), and the link is `unapproved`. Letting it expire removes none of these |
| 5 | to satisfy flow `f_web_api`'s own critical obligation, the page test crossing `gen_withdraw` is cited on the flow | VMOD021 `link-begs-flow`: the link joins the flow's producer side to its consumer side. The contract pair of SP 7.3 remains the evidence |

## 11. Slices

Links arrive with evidence slice 6 of EF 9(e), not before; K0 and K1 are useful without any evidence work.

| # | Slice | Where | Acceptance |
|---|---|---|---|
| K0 | **Ports.** A `Port` fact and the mechanism table as pack rows; `HttpEdge` re-expressed as matched ports; `grimble explain links` lists derived links and unmatched ports | gob-symbols, gob-frameworks, grimble | `HttpEdge` output unchanged on its existing tests; on this repository and on the bank fixture, every out port is listed as matched or unmatched with a reason code, none dropped |
| K1 | **Derived links in the one hop table.** `call_hops` gains Must derived links with their class; `propagate_cross_node`, CLAIM004 and SYS015 read them | grimble-bind `caps.rs` | bank hop 1: a `web` test's path reaches `post_transfer`; a control-class derived link carries uses, a data-class one does not; binding this repository is at most 5% slower; no existing CAP corpus verdict changes except cases added for this slice |
| K2 | **The `link` item, both consumers at once**: parse, fmt, the checks of 4.2, `assumed` taint, VMOD022, `asserts-before-hop`, `link-begs-flow`, the cost side of 6.2 | grimble-model, grimble-bind | section 10 as corpus case `links_bank`: every row of both tables gives exactly the finding shown. Property tests for invariants 10-12. **Not shippable without the cost side**: a build with evidence links and no capability carry fails cheat 4 |
| K3 | **Approval and fingerprint** (IA slice A4; the facet-wise fingerprint of LS 4); expiry and staleness; derived sorries `link-expired`, `link-stale`; status counters | grimble-bind `grant_ack.rs`, grimble-verdict | an unapproved link is inert and `unapproved`; editing `to`'s decorator makes it `stale`; editing an unrelated line of either body does not; an expired link keeps its CAP001 |
| K4 | **Adapter wave**, one row set per PR, ordered by the census of K0: function-value callees (`Depends`, `add_task`, `delay`), unique implementor, `queue` and `event` ports, literal `getattr`, `spawn` to manifest, entry points, OpenAPI and proto as data | gob-symbols, gob-frameworks, packs | each PR names the declared links it makes `redundant` in the fixtures; false-edge budget: zero derived Must links a reviewer judges wrong on the corpus (a wrong Must edge is a false accept) |
| K5 | **Suggestions**: the `next` and `or` lines of 8.3 | grimble | snapshot of 8.3; a suggestion never contains an owner or a date |

Order: K0, K1, then K2 and K3 together with evidence slice 6, K4 continuously, K5 last. Overall acceptance, measured as RR 7 does: on this repository's own models, **zero** declared links are needed (it has no queue or DI); on the bank fixture at most three; and no reason code of unmatched port accounts for more than 1% of out ports without an adapter ticket naming it.

## 12. Open decisions for the owner

> Answered by the owner: see "Decisions recorded 2026-12-15" at the top. 1 A; 2 yes; 3 replaced by independent approval; 4 A, widened per LS (DECIDED); 5 B with A as a guarded escape hatch (2026-12-16); 6 A; 7 A. **No item remains open.**

1. **Where a link lives.** A: a model item, as above (recommended). B: a code-side directive at the gap site, with the debt keys in the approval ledger.
2. **A link pays in every analysis** (rule 1; control class carries capability uses, both classes carry taint and need a flow across nodes), and **costs outlive expiry** (5.3). Yes / no.
3. **Approval** (was "attestation"). A: every declared link needs a live independent approval at its tier (recommended; links should be rare after K4). B: only links crossed by an item of a critical obligation.
4. **Pin.** A: the site fingerprint of 5.2 (recommended). B: whole-body digests of both ends, as EF 4.
5. **Critical across a declared link.** EF's MET-C wants one item with `asm = {}`, which no item can have when the only path crosses a declared link. A: an `accept VMOD022` per item suffices, and the `asm = {}` requirement applies to doubles only (recommended). B: a critical obligation needs a derived edge, so the adapter work is the only exit.
   **Decided 2026-12-16 (owner):** B is the rule; A survives only as an escape hatch for scenarios B cannot reach. The hatch is explicit and loud: the accept names the mechanism that has no derived edge, carries a `ticket=` for the adapter work (or states why none is possible), needs a `dual` independent approval that the author never gives, and every report that rests on it prints a warning that the claim crosses a declared link and is not a derived-edge proof. A claim resting on the hatch taints dependent verdicts (it is `assumed`, never Holds without the mark) and is counted apart in status. Owner's reason: B is the right guarantee, but some scenarios are outside it, and refusing them outright would push people to weaker workarounds.
6. **Adds, never completes** (rule 3): a link does not discharge CAP008 at its site. A: keep (recommended, sound, sometimes two declarations for one site). B: allow `only` on a link, making its targets the site's whole target set under the same assumption.
7. **`other`.** A: keep it, normal tier only, counted apart (recommended). B: drop it; an unrecognised mechanism needs a pack row before it can be linked.
