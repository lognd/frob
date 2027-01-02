# Flows v2: a flow says who depends on whom and which way data moves, and the model's graph is the code's graph

> **Status:** draft | **Owner:** grimble | **Decisions:** section 11 open | **Audience:** contributor | **Implementation:** planned

One purpose: turn `flow` from an accounting list that silences SYS013 into the place where project structure is decided and checked. It replaces [grmb-items.md](grmb-items.md) 4.2 (the flow item), [binding-rules.md](binding-rules.md) 6.12a (SYS013) and the direction sentence of grmb-rules 16.3 (SYS015); it extends the claim forms of grmb-items 4.4. A proposal; it edits no other page (section 9 lists the edits owed). Abbreviations: LK [links.md](links.md), ES [evidence-strength.md](evidence-strength.md), CP [code-proofs.md](code-proofs.md), DS [distributed-stacks.md](distributed-stacks.md), RR [reach-rules.md](reach-rules.md), BD [boundaries.md](boundaries.md), IA [independent-approval.md](independent-approval.md), EF [evidence-foundations.md](evidence-foundations.md), LA [language-audit.md](language-audit.md), SP [step-properties.md](step-properties.md). Examples use this repository's own model (`design/model.grmb`) and the bank of SP 7.

## 1. What is wrong today

| # | Fact | Where | Consequence |
|---|---|---|---|
| W1 | `flow NAME : A -> B` is "directed data movement"; SYS013 accepts a code edge in either direction of it | `edges.rs` `declared_pairs` inserts `(a,b)` and `(b,a)`; binding-rules 6.12a | one flow licenses both `A -> B` and `B -> A` code edges. A reverse dependency is never a finding |
| W2 | every flow of this repository is written against its code edges | `flow gob_to_crunk : gob -> crunk` with the doc "which calls it (SYS013 allows an edge in either direction of a flow)" | the arrow an author reads as "depends on" means the opposite |
| W3 | `noflow frob -> grimble` is cited to a test named `no_frob_crate_is_a_direct_or_transitive_dependency_of_a_grimble_crate` | `design/usecases/constraints.grmb` | the claim is about **dependency** and is written in the **data** direction, reversed. The language has one arrow for two relations |
| W4 | a call carries arguments one way and results the other; `label` is one label | grmb-items 4.2 | arguments are never labelled; FLOW001 and FLOW002 run on half of every call |
| W5 | `producer` and `consumer` name one file each, as tokens | `model.grmb:76-127` | they say nothing about which units may be touched; SYS013 allows every unit of the pair |
| W6 | a flow no code edge needs stays legal for ever | no rule | flows are added to silence SYS013 and are never removed; the list only grows |
| W7 | node-level cycles are invisible | the manifests: `gob-dev` depends on `crunk`, `crunk-check`, `grimble` and `grimble-check`; as dev-dependencies, `gob-product` on `crunk-check`, `gob-plan` on `grimble-check`, `gob-macros` on `frob-ledger`; every product crate depends on `gob-*` | "the shared substrate" holds one crate that sits above the products and three whose tests do. Today nothing says so (manifest reading only; the first v2 run confirms it on the symbol graph) |

W1 and W3 are the root: with one arrow, the tool cannot tell a legal edge from its reverse, so it allows both, so no graph property of the model (layering, acyclicity, "only via") means anything about the code.

## 2. Two relations, and the rule that follows

| Relation | Means | Witness in the code | Witness in behaviour |
|---|---|---|---|
| **dependency** `A => B` | code A owns names code B owns: A cannot be built, read or changed without B | a Must `Imports`, `Calls` (and, with LK K1, a derived link from an out port of A to an in port of B) from a unit of A to a unit of B | none |
| **data** `A ~> B` | a payload moves from A to B | the side of a crossing signature the payload sits on (parameter or return), the port direction of a link | a scenario step in A followed by a step in B (SYS015) |

They are independent: in `crunk` calling `gob-walk`, dependency is `crunk => gob` and the data that matters is `gob ~> crunk`. `=>` and `~>` are notation for this page only; neither is surface syntax.

**The exactness rule.** For every pair of code-owning nodes, the declared dependency edges equal the observed ones: an observed edge with no declared flow in **its** direction is an Error (SYS013), and a declared flow that no observed edge needs is an Error (FLOW006). Then every graph check on the model (a cycle, a path, a cut, a count) is a statement about the code, at the price of one premise: no Unresolved edge in the part of the graph the check reads. That premise is the fail-closed rule of section 6.

## 3. Surface: four candidates, one pick

What an agent writes from scratch for "crunk uses the substrate's walk and check pipeline, and gets results back", and what goes wrong.

| # | Candidate | An agent's first attempt | Verdict |
|---|---|---|---|
| A | arrows of two shapes: `=>` depends, `~>` data | `flow c : crunk -> gob;` (the habit), then guesses which arrow | **rejected.** In a dependency diagram `->` reads "depends on", in a data-flow diagram "sends to"; this is W2 again with more glyphs. A wrong arrow parses and passes |
| B | **verb head**: `flow NAME : A calls B` | `flow crunk_uses_gob : crunk calls gob { ... }` | **picked.** The subject of the verb is the dependent side, by English grammar, in every verb. A wrong direction reads wrong aloud ("gob calls crunk") |
| C | two clauses: `flow c : crunk, gob { depends crunk -> gob; data gob -> crunk; }` | writes both lines the same way round, or copies the first | rejected: two arrows to get wrong, and the head no longer says anything |
| D | layers only: `layers frob > crunk, grimble > gob > std_rules;` with every downward edge legal | `layers ui > domain > infra;` (natural, and popular) | rejected **as the carrier**: it licenses every downward pair at once, so an undeclared edge between two nodes is no longer an Error (owner requirement 3), and a skip-layer edge is silent. Its content is kept as derived output: `grimble explain layers` prints the ranks of the declared graph, and the constraints it expressed are the claims of section 5.3 |

### 3.1 Grammar

```
flow     = "flow" name ":" ref verb ref ( ";" | "{" { flow_cl } "}" ) ;
verb     = "calls" | "reads" | "writes" ;
flow_cl  = "sends" label [ "contract" ref ] ";"
         | "returns" label [ "contract" ref ] ";"
         | "only" selector { "," selector } ";"
         | rate | age | size | transport | needs | offers | critical | verified_by ;   (* unchanged *)
```

| Verb | Dependency | Data | Label clauses | Typical |
|---|---|---|---|---|
| `A calls B` | `A => B` | both ways | `sends` and `returns`, both required | a library call, an RPC, a spawn whose output is read |
| `A reads B` | `A => B` | `B ~> A` | `returns` required; `sends` is MDL009 | a query, a getter, a config read, a subscription |
| `A writes B` | `A => B` | `A ~> B` | `sends` required; `returns` is MDL009 | a sink, a log, a publish, a store write |

- **The subject always depends on the object.** There is no verb whose subject is the depended-on side, so direction has one reading. Runtime control that runs upward (a callback, a trait object, a plugin) is dependency inversion and is written from the side that names the other: the plugin `calls` the host that owns the trait. No fourth verb.
- **No arrow in a flow head.** `flow f : gob -> crunk` is MDL000: "a flow head has no arrow: write `crunk calls gob`, `crunk reads gob` or `crunk writes gob` (the subject is the side whose code names the other)". No default verb, no inferred direction.
- **One spelling.** `depends on`, `uses`, `imports`, `reads from`, `writes to`, `publishes to`, `subscribes to`, `above`, `below` in a flow head are MDL000 with a fix line naming the verb they mean (`publishes to` is `writes`; `subscribes to` and `reads from` are `reads`; `depends on` and `uses` are "choose `calls`, `reads` or `writes`"). The parser knows the words only to print that line.
- **`label`, `producer`, `consumer` are deleted** (MDL000 with fix lines). `label` becomes `sends` / `returns`, one per data direction (W4). The code ends are no longer written: the **crossing** of a flow is the set of Must edges from a unit of A to a unit of B, and `only` bounds its target side (5.1).
- **In claims and in SYS015 an arrow means data**, as today: `noflow A -> B`, `reach A -> B`, a scenario chain. Dependency is always a word (`depends on`, 5.3). The two are never spelled alike again (W3).
- `reads` and `writes` are honest about one limit: the arguments of a `reads` call (keys, paths, options) are data too. They are treated as `Public`. FLOW011 refutes the cases the tool can see (4); an author who cannot say "the arguments are public" writes `calls`.

### 3.2 This repository, rewritten

```
node gob { ...; surface attr(vis = "pub") & "crates/gob-*/src/**"; }

/// Crunk drives the substrate's walk and check pipeline and gets results back.
flow crunk_on_gob     : crunk calls gob     { sends Internal; returns Internal; }
flow grimble_on_gob   : grimble calls gob   { sends Internal; returns Internal; }
flow frob_on_gob      : frob calls gob      { sends Internal; returns Internal; }
/// frob check hosts crunk and reads its sibling document.
flow frob_hosts_crunk : frob calls crunk    { sends Internal; returns Internal contract sibling_document;
                                              only "crates/crunk/src/lib.rs::*", "crates/crunk-check/src/lib.rs::*"; }
flow frob_hosts_grimble : frob calls grimble { sends Internal; returns Internal contract sibling_document;
                                              only "crates/grimble/src/lib.rs::*", "crates/grimble-check/src/lib.rs::*"; }
flow std_rules_on_gob : std_rules calls gob { sends Internal; returns Internal; only "crates/gob-plan/src/**"; }

claim grimble_does_not_need_frob { never grimble depends on frob; verified_by "crates/grimble/tests/it/boundary.rs::..."; }
claim crunk_does_not_need_frob   { never crunk depends on frob;   verified_by "crates/crunk/tests/it/boundary.rs::..."; }
```

Expected on the first run (from W7, to be confirmed): SYS013 `against-direction` for `gob-dev -> crunk` and `gob-dev -> grimble`, and for the test code of `gob-product`, `gob-plan` and `gob-macros`, each today silently covered by a flow written the other way (`gob-macros -> frob-ledger` by none that this page could find, so it may be `undeclared` already or a test-path edge the graph drops). The honest fix is a model fact the old syntax could not hold: `gob-dev` is not substrate (`node gob_tools { owns "crates/gob-dev/**"; }`, which `calls` the products), and the three test directories are re-owned by a `kind test` node (section 4, last paragraph). Both claims then follow from the declared graph alone and are also refuted, as dependency claims, the day anyone declares `grimble calls frob`.

## 4. Direction rules

All rules read the one hop table of LK 2 (resolved and derived edges; a declared link as LK 6.2 says). "Unresolved" is always required (it gates at every trust level; today's "only below `trusted`" exception of `edges.rs:278` is removed, as CP F1 asks).

| Rule | Class | Sev | Fires when | Unresolved when |
|---|---|---|---|---|
| **SYS013** `sys-edge-undeclared` (restated) | B, P+ | Error | a Must edge from a unit of A to a unit of B, A and B different code-owning nodes, and no flow with dependency `A => B`. Reason `undeclared` when no flow joins the pair; reason `against-direction` when the only flows are `B => A`. Once per ordered pair, listing edges, as today | the edge is May, a gap, or an end is May-owned (the existing `unresolved-edge`, `may-only-owner`), counted per owner. **Never clean** |
| **SYS015** `sys-behavior-flow` (restated) | A, P+ | Error | a step in X is followed by a step in Y and no flow has data `X ~> Y`: that is `X writes Y`, `Y reads X`, or `calls` either way. Reason `data-against-verb` when a flow joins them and its data runs only `Y ~> X` | a step's node is Unknown (as today) |
| **FLOW006** `flow-unearned` | B, P- | Error | a flow `A => B` between two code-owning nodes whose crossing is empty: no Must edge needs it. Fix line: "remove the flow" | A has an Unresolved edge that could be the crossing (then it is not known to be unneeded). Not applicable when B owns no code (`kind external`, a managed store): such a flow is earned by a use whose slot names B (SP 2) or by a link, and with neither it is reported by SYS016 as today |
| **FLOW007** `flow-dependency-cycle` | A, P+ | Error | the declared dependency graph has a cycle. One finding per strongly connected component, naming the cycle and its **cheapest cut**: the flow with the fewest crossing edges, with their sites. Data cycles stay legal (`calls` is one by itself; grmb-items 4.2's note on cyclic flows now reads "data") | never: it reads declared flows only. By exactness a code cycle is either declared (this rule) or undeclared (SYS013) |
| **FLOW011** `flow-data-against-verb` | B, P+ | Error | the code contradicts the verb's data direction, from signature facts only: (a) `writes`, and a crossing callee returns a value other than unit, a boolean or an error-only result (`returns-data`: "write `calls` and label what comes back"); (b) the `contract` shape of a `sends` appears only in return position of the crossing callees, or that of a `returns` only in parameter position (`contract-wrong-side`); (c) every crossing edge is an async link (LK 3.1 `Sync = no`) and the verb is `reads` or `calls` (`async-returns-nothing`) | a crossing callee's signature does not resolve (`type-unresolved`) |

FLOW001 and FLOW002 are unchanged in statement and now run once per data direction: a `sends` label against B's clearance and trust, a `returns` label against A's. A boundary (BD) on a `calls` flow binds to the direction its level pair fits; when both fit, BD's MDL009 asks for `on sends` or `on returns` (an edit owed to BD).

Test code: an edge whose source unit is test code inside a product node is held to that node's flows like any other edge. A test that must reach against the dependency direction (an integration test in `gob-plan` that runs the compiled std rules) belongs to a `kind test` node, whose edges need no flow (the existing exemption, ticket 01M9PV5Z0Z3Y3XYVP4DBKT1VY2). So the fix is one `owns` line, and the dependency graph is never bent for a test (decision 3).

## 5. More static checking: five ideas, ranked

| Rank | Idea | Why it has teeth for design | New words | Designed in |
|---|---|---|---|---|
| 1 | **Exactness**: declared graph = code graph, in both directions, with a verb | every later check is a cheap graph check with code meaning; cycles become impossible to commit without a visible, named cut; flows stop being a list that only grows | 3 verbs (replacing `->`), `sends`, `returns` (replacing `label`) | sections 2 to 4 |
| 2 | **Seams**: the units of B that A may touch are exact, and the error hands over the legal route | reaching into another node's internals is the commonest way an agent ruins a design, and the quickest. After this it is the slowest; calling the existing surface costs nothing | `only` (flow), `surface` (node; exists, gains its rule) | 5.1 |
| 3 | **Mediators with a type check**: "A depends on B only via C", refuted by a path, by a possible edge, and by C handing B's types to A | an import linter stops at imports. A mediator that returns the mediated node's own types couples the two through field access and pattern matching, which no call or import edge shows | claim forms `depends on`, `only via` | 5.2, 5.3 |
| 4 | **Budgets that erode**: `bound fan_out`, `bound fan_in`, `bound width`, where slack is itself a finding | a hub or a wide seam is capped where it is, and every time it shrinks the cap follows; growing it again is a model edit under review. Gives `bound` its first computable metrics | three metric names | 5.4 |
| 5 | **Seam drift**: the signature digests of a flow's touched surface are a lock entry; a change needs the consumer side's ack | a seam change is seen by the node that depends on it, not found at build time | none (reuses the flow lock entry of binding.md 14 and SYS006) | sketch only: 5.5 |

Rejected: instability and abstractness metrics (Martin's I, A, D: numbers with no decided threshold, so they could only be advice; the budget of rank 4 is the checkable part); churn-weighted stability (reads history, so a verdict would not be a function of the snapshot); a "misplaced unit" detector (a unit whose edges all go to another node: a heuristic, never an Error; possible later as a Warn in `grimble-lints`); a `layers` item (3, candidate D).

### 5.1 Seams (SYS014, FLOW008, FLOW009)

The **allowed surface** of a flow `A => B` is its `only` set when written, else B's `surface`. The **width** is the number of distinct units of B the crossing targets.

| Rule | Class | Sev | Fires when | Unresolved when |
|---|---|---|---|---|
| **SYS014** `sys-outside-surface` (the reserved id, now defined) | B, P+ | Error | a crossing edge targets a unit outside the allowed surface | a May edge with a candidate target outside it; a selector operand that hides what it matches |
| **FLOW009** `flow-surface-missing` | A | Error | a flow whose B owns code has no `only`, and B has no `surface`. "Everything" is never the default (decision 2) | - |
| **FLOW008** `flow-slack` | B, P- | Warn, then Error by the warnings-to-errors burn-down | an operand of `only` that no crossing edge targets (`surface`); a `bound` of 5.4 above the measured value (`budget`). Fix line prints the tight form | A has Unresolved edges that could target the operand |

- **Teeth both ways** (LA R3): `only` may not be narrower than the code (SYS014) nor wider (FLOW008). A node's `surface` is exempt from slack: an offered API nobody uses yet is legal.
- **Good design is fewer lines.** A node that declares `surface` once makes every inbound flow a one-liner. A node with no facade makes each inbound flow list what it touches, and each new touched unit is a model edit.
- **The legal route is in the message.** SYS014 computes which units of the allowed surface Must-reach the target and prints them first; widening is offered last:

```
SYS014 Error  crates/frob-check/src/sibling/spawn.rs:88 -> crates/grimble-bind/src/eval.rs::bind_all
  flow frob_hosts_grimble allows only  crates/grimble/src/lib.rs::*, crates/grimble-check/src/lib.rs::*
  route   crates/grimble-check/src/lib.rs::check  reaches bind_all (2 hops): call it instead
  or      move the logic behind the surface: add a function to crates/grimble/src/lib.rs
  or      widen (needs review):  only ..., "crates/grimble-bind/src/eval.rs::bind_all";
```

- **Widening is reviewed, narrowing is free.** A flow's identity is `(A, verb, B)`; its fingerprint facets are `verb`, `surface` (the `only` operands or B's `surface` text) and `labels`. A new flow, a changed verb or a widened `surface` facet needs a live independent approval of class `flow` at tier `review` (a new IA 4 row, beside `grant`); the author never approves it. Removing a flow or an operand needs none. Unapproved is SYS013 or SYS014 as if the edit were not there, reason `unapproved` (decision 4).

### 5.2 The mediator leak (FLOW010)

`C` mediates `A` to `B` when a claim of 5.3 says so. Then for every crossing edge of a flow from a node on A's side into C:

| Rule | Class | Sev | Fires when | Unresolved when |
|---|---|---|---|---|
| **FLOW010** `flow-mediator-leak` | B, P+ | Error | the target unit's signature (parameters, return, and the public fields of a C-owned return type, one level) names a type owned by B. The finding names the unit, the type, and the claim it breaks | a signature type is unresolved, `dyn`, a generic parameter with no bound in C, or `Any`-like (`type-unresolved`); a re-export chain the adapter cannot follow |

```
FLOW010 Error  api/ledger/facade.py::get_account returns db.models.AccountRow   (owned by node db)
  breaks  claim web_through_api: web depends on db only via api
  why     web can read AccountRow's fields with no call or import the edge check sees
  fix     return a type api owns (a DTO); or, if web may know db's shape, drop the claim and declare `web reads db`
```

Why it is not covered already: when A *calls a method* on the leaked value, SYS013 sees a Must edge (Error) or a May edge (Unresolved). Field access, destructuring, serialising the value and passing it on produce no edge at all. FLOW010 decides the case at the seam, once, instead of at every use.

### 5.3 Dependency claims

```
what += "never" ref "depends" "on" ref ";"
      | ref "depends" "on" ref "only" "via" ref { "," ref } ";"
```

`depends`, `on`, `only` are contextual, like `uses`. Both are read on the declared dependency graph, transitively, and are class A **given exactness**.

| Proposition | Refuted (CLAIM001) | Unresolved, required (CLAIM003) | Holds |
|---|---|---|---|
| `never A depends on B` | a declared dependency path from A to B; the finding names it | some node reachable from A has an Unresolved SYS013 edge (a **possible edge**), or the model is degraded (`claim.rs` `degraded`) | no path, and the premise `E1` below |
| `A depends on B only via C[, D]` | a declared path from A to B that avoids every listed mediator; or no path at all (`vacuous`: write `never`); or FLOW010 | a node reachable from A without passing a mediator has a possible edge | every path passes a mediator, `E1`, and no FLOW010 |

`E1` (edge-closed) is one premise of a CP 3 certificate: every unit of every node in the read part of the graph is parsed (P1), Must-owned (P2), and has no Unresolved outgoing edge. With `E1` the claim is `proven` and owes nothing more (EF decision 5); without it the claim owes class C evidence as ES 5 says (this repository's manifest tests are that evidence). A gap edge is never "probably fine": LK 2's polarity rule, applied to the node graph.

`noflow A -> B` and `reach A -> B` keep their meaning and now read the **data** graph (`calls` contributes both directions, `reads` and `writes` one). The code-side `static` item of `noflow` is unchanged from the decided ruling: any code edge between A's units and B's, in either direction, defeats it, whatever the verb, because arguments are data (3.1, last bullet).

### 5.4 Budgets (reusing `bound`)

`bound fan_out NODE <= N;` (distinct nodes it depends on), `bound fan_in NODE <= N;` (distinct nodes that depend on it), `bound width FLOW <= N;`. Computed from the declared graph and the crossing: refuted when the measured value is above `N` (CLAIM001), Unresolved on a possible edge at the subject (CLAIM003), and **slack is FLOW008** when `N` is above the measured value, so a budget follows the code down and never drifts up unreviewed. No budget is required; none is defaulted.

### 5.5 Seam drift (sketch)

The flow lock entry of binding.md 14 pins the contract facet of each end. Extend it to the signature digest of each unit in the crossing's target set; a changed digest is SYS006-style skew that the owner of A acks. Not designed here; it waits for slices F1 to F3 and costs nothing until then.

### F4 decisions (ticket 01MBB9RKR7KR81HMRX2DM4895V)

The row's two leftovers were ambiguous; the smallest coherent reading was built.

- **`proven`** is a bind-level fact, `Binding::proven_claims` (anchors). A `never A depends on B` or `A depends on B only via C` claim is in it when: no declared path breaks it, at least one path exists for `only via` (no path is `vacuous`, never proven), no possible edge or blind file in the read part could end in B (the CLAIM003 test of `dep_claims.rs`, run to the same end), and no FLOW010 finding stands against it. The model checker's own verdict (CLAIM001, and CLAIM003 on a degraded model) is not visible to the bind, so the reader joins it: `grimble explain flow` calls a claim proven only when `proven_claims` holds it and no CLAIM001 or CLAIM003 finding names its sentence. The P1 and P2 premises have no fact kind yet, so `proven` here means `E1` as this repository can see it. "Owes nothing" is shown, not yet enforced: the judge (`judge.rs`) that would consume derived-critical claims is still an unwired seam, so no rule asks a claim for class C evidence today.
- **`explain flow NAME`** keeps the model-only page of `grimble-model/src/explain_view.rs` and appends the binding's lines from `grimble/src/explain_flow.rs`: the crossing (count, up to 3 sites, width as distinct target units, a note when an unplaced edge could add to it), each allowed operand (`only`, else the object's `surface`) marked `used` or `unused` (softened when an unplaced edge could use it), the approval state (`new` or `widened` when `grimble approve flows` is owed, else none pending) and the claims that read the flow: a dependency claim whose read part contains the flow's subject, a `noflow` over the pair in either direction, and a `bound` on the flow, its subject (`fan_out`) or its object (`fan_in`). An unknown flow name is refused with here, wants, got, fix and see lines.
- Deferred: a machine-readable (`--json`) shape of the page; enforcing "owes nothing" once the judge is wired.

## 6. Failing closed

| Situation | Verdict |
|---|---|
| Must edge between two nodes, no flow in its direction | SYS013 Error (`undeclared` or `against-direction`). A flow the other way round never licenses it |
| Must edge inside a flow, outside its surface | SYS014 Error |
| May edge, gap (`Dynamic`, `LocalValue`, in-repository `Unbound`), May-owned end | SYS013 Unresolved, required, at every trust level. For every negative conclusion (`never depends on`, `only via`, `noflow`, FLOW006 "unneeded", FLOW008 "unused", a budget holding) it counts as an edge to anywhere it could go |
| external gap (a package outside the repository) | not an edge between owners, as today (`is_external_gap`) |
| a flow head with an arrow, a missing verb, a missing `sends`/`returns` | MDL000 / MDL009; no default |
| no `only` and no `surface` | FLOW009 Error; never "all units" |
| a flow nothing needs | FLOW006 Error; never kept "in case" |
| an edit that widens, unapproved | judged as if absent |
| `accept` | an `accept` of SYS013, SYS014, FLOW007 or FLOW010 is class `accept` (`review`) with `owner`, `because` and a required `until`; for FLOW007 it is `dual` (decision 5). It never makes a claim of 5.3 hold: the accepted edge is still a declared path |

Invariants, for property tests: (1) adding a flow never removes a SYS013 `against-direction`, FLOW007 or CLAIM001 finding; (2) replacing a Must edge by a gap never turns a finding or an Unresolved into a pass; (3) reversing the subject and object of any flow whose crossing is non-empty yields at least one Error.

## 7. Evidence

| Owner | Owes | Changed how |
|---|---|---|
| flow | as ES 2.1 and RR 2 `subsystem`: a counting path that reaches both ends | "both ends" is now derived: the path **traverses a crossing edge** of the flow (or reaches a source unit and a target unit of one, when one end is by literal). No `producer` / `consumer` to cite; LK's `link-begs-flow` reads the crossing |
| flow, critical | two kinds when a `sends` or `returns` label is `Pii` or `Secret` (ES 5) | per direction; the contract named on that direction inherits it |
| `never depends on`, `only via` | nothing when `proven` on `E1`; else class C, derived critical like `never` and `noflow` | new claim forms, existing rule |
| direction, surface, cycle, leak, slack | nothing: class A or B, recomputed on every check | - |

`grimble explain flow NAME` prints the verb, both labels, the crossing (count, first sites, width), the allowed surface with unused operands marked, the approval, and the claims that read the flow. `grimble explain layers` prints the topological ranks of the dependency graph, which is where `above` and `below` live: as output.

## 8. Worked example: the bank

```
node web : authenticated { owns "web/**"; }
node api : trusted       { owns "api/**"; surface "api/routes.py::*"; }
node db  : trusted       { kind store; owns "db/**"; surface "db/models.py::*", "db/session.py::*"; }

flow f_web_api : web calls api { sends Pii contract transfer_request; returns Internal; }
flow f_api_db  : api calls db  { sends Pii; returns Pii; }
claim web_through_api { web depends on db only via api; }
claim api_fan_out     { bound fan_out api <= 1; }
```

| # | An agent, to finish a task quickly, | Finding |
|---|---|---|
| 1 | imports `api.ledger.transfer.move_funds` into a `web` server component | SYS014: outside `surface`; route line names `api/routes.py::post_transfer` |
| 2 | has `db/session.py` import `api.settings` for a connection string | SYS013 `against-direction` (only `api => db` is declared) |
| 3 | "fixes" 2 by adding `flow f_db_api : db reads api { ... }` | FLOW007: cycle `api => db => api`, cheapest cut `f_db_api` (1 edge, `db/session.py:3`); and the flow is `unapproved` |
| 4 | adds `flow f_web_db : web reads db { ... }` to query a table directly | CLAIM001: `web_through_api` refuted by path `f_web_db`; unapproved |
| 5 | returns `db.models.AccountRow` from `api/routes.py::get_account` | FLOW010 (5.2) |
| 6 | calls `getattr(db, name)(...)` from `web` to dodge the edge check | SYS013 Unresolved, required; `web_through_api` Unresolved (`possible-edge`) |
| 7 | leaves `flow f_api_cache : api reads cache` behind after removing the cache client | FLOW006 |
| 8 | adds `api calls paynet` | CLAIM001: `fan_out api` is 2 over the bound 1: a model edit under review, on purpose |
| - | makes the honest change: a new route in `api/routes.py` calling existing `db/models.py` functions | nothing written, nothing fires |

## 9. Migration cost, and edits owed

Pre-v1, no users, renames free (owner): **no compatibility machinery**. No alias for `->` in a flow head, no deprecated spelling of `label`, `producer` or `consumer`, no version switch; the old forms are MDL000 with a fix line and that is all.

| Cost | Size |
|---|---|
| the repository's `.grmb` text: 65 flow heads in 41 files (models, corpus, fixtures), by hand or by one throwaway script that is not shipped | S |
| this repository's own model: 6 flows rewritten (3.2), a `surface` on `gob`, the `gob_tools` split and the test re-owning of W7, `constraints.grmb` re-stated as dependency claims | S, plus whatever W7 turns up |
| code that reads `producer` / `consumer` (22 files under `crates/grimble-*/src`): boundary ports, evidence ends, lock entries move to the crossing | M |
| pages to edit: grmb-items 4.2 and 4.4, grmb-grammar-scoping (the `flow` and `what` productions), binding-rules 6.12a, grmb-rules 16.3, LANGUAGE.md rows for `flow`, `label`, `producer`, `consumer`, `surface`, SYS014; BD 3 (ports are found from the crossing; `on sends` / `on returns`); LK 6.2 row "ends in two nodes" (a link is a dependency edge from its out-port end); ES 2.1 and RR 2 (`subsystem`); IA 4 (class `flow`); CP 4 row `noflow` (reads the data graph) | S each |

## 10. Build slices

| # | Slice | Where | Size | Acceptance |
|---|---|---|---|---|
| F0 | **Verb head (built, ticket 01MA25AVGCQ34VDGTM7HC8K94P).** Parse `calls` / `reads` / `writes`, `sends` / `returns`; delete `label`, `producer`, `consumer`; MDL000 fix lines for arrows and the natural-language near misses; fmt; rewrite all 65 heads | grimble-model (parse, fold, fmt), `.grmb` files | M | every corpus model loads; each near miss of 3.1 gives its fix line (snapshot) |
| F1 | **Built with F0. Directional SYS013 and SYS015**, gating Unresolved at every trust level | grimble-bind `edges.rs`, `behaviour.rs`; grimble-model `plan_check.rs`, `claim.rs` (data graph) | S | invariant 3 as a property test over the corpus; this repository reports exactly the W7 edges or none; `it/edges.rs` cases gain a reversed twin that is an Error |
| F2 | **Built (ticket 01MA2PM9096HBD96RX665J64MK; `crossing.rs`, tests `it/crossing.rs`). FLOW006 and FLOW007** | grimble-bind (crossing table), grimble-model | S | bank rows 3 and 7; a gap edge in A turns FLOW006 into Unresolved; the cheapest cut is stable under edge reordering |
| F3 | **Built (ticket 01MA2PV2Y2V9H62AHATBXQZN6Z, language-v2 L5; `seam.rs`, `rules/sys014.rs`, `flow008.rs`, `flow009.rs`, tests `it/seam.rs`; the class `flow` approval of the widening: ticket 01MA5VEXCR9BQPCNGZMXKKZE1B, `flow_approval.rs`). Seams**: crossing-based ends for evidence and boundaries; `only`, `surface`; SYS014 with route lines; FLOW008; FLOW009 | grimble-bind | M | bank row 1 with the route line (snapshot); every unused operand found; binding this repository at most 5% slower (measured in part, not as worded: the seam stages cost at most 6.3 s of about 660 s, under 1%, in one instrumented run; the 5-run on/off median is open, see language-v2 L5 status row and ticket 01MBAETKDWTS7BKPQ4X3AAY43S) |
| F4 | **Built. Dependency claims** and premise `E1`; `explain flow`, `explain layers` (built: `A depends on B only via C[, D]` on the declared graph, CLAIM001 / CLAIM003; built later: `explain layers`, and `explain flow NAME` from the model alone (verb, labels, `only`, the object's `surface`); premise `E1` built in `grimble-bind/src/dep_claims.rs` (ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH; a claim that cannot be judged edge-closed is CLAIM003, and the FLOW010 leg is F5's `rules/flow010.rs`); built last (ticket 01MBB9RKR7KR81HMRX2DM4895V): the `proven` shortcut and the binding-backed half of `explain flow`, see the F4 decisions below) | grimble-model `claim.rs`, grimble-bind, grimble | S | bank rows 4 and 6; invariants 1 and 2; `constraints.grmb` holds as written in 3.2 |
| F5 | **Built (tickets 01MA7BBWXF7HVW4TFX2KZ92V9R Rust and Python, 01MADM91Q2GGCYEGQEXXFBFSVG TypeScript; `flow_sig.rs`, `sig_index.rs`, `rules/flow010.rs`, `rules/flow011.rs`, tests `it/flow_sig.rs`, mdtests `flow010.md`, `flow011.md`). FLOW010 and FLOW011** (signature facts across owners) | gob-symbols (signature type owners), grimble-bind | M | bank row 5; per language (Rust, Python, TypeScript) one leak and one honest DTO twin; an unresolved type is Unresolved, never clean |
| F6 | **Built (ticket 01MA5DR08428SVB225X3K8SCFH, language-v2 L11; `budget.rs`, tests `it/budget.rs`; a fourth metric `units_used` reads the crossing). Budgets**: three `bound` metrics, slack | grimble-model, grimble-bind | S | bank row 8; `bound` on any other metric still Unresolved as today |
| F7 | **Built (ticket 01MA5VEXCR9BQPCNGZMXKKZE1B, language-v2 L9; `flow_approval.rs`, fingerprint `verb=V;surface=A|B;labels=X|Y`, tests `it/flow_approval.rs`). Approval class `flow`** and the facet fingerprint | grimble-bind `grant_ack.rs` (with IA slice A4) | S | a widened `only` is inert until approved; a narrowed one needs nothing |
| F8 | Seam drift (5.5) | gob-lock, grimble-bind | M | designed when F3 has run on this repository |

Order: F0 and F1 together (F0 alone would land a verb nothing reads, against LA R2), then F2, F3, F4; F5 to F7 in any order. F1 is not shippable without the W7 fix to this repository's model in the same change.

## 11. Owner decisions

Only what this page cannot settle.

1. **The verb set.** A: `calls`, `reads`, `writes` (recommended). B: `calls` only, with `sends` / `returns` each optional; fewer words, but `reads` and `writes` then cannot be told apart at a glance and SYS015's data axis reads clauses, not the head. C: add a fourth verb for inverted control (`implements`); this page argues it is the same dependency as `calls`.
2. **Is a surface required on every flow** (FLOW009)? A: yes, `only` or the target's `surface` (recommended: "everything" is an unknown passing by default). B: optional; SYS014 and FLOW008 bite only where written.
3. **Test code that reaches against the dependency direction.** A: re-own it under a `kind test` node (recommended; no new word, the product graph stays a DAG). B: a `tests` marker on a flow that exempts it from FLOW007. C: exempt every test-path edge from direction, as `kind test` owners are today.
4. **Does widening need independent approval** (class `flow`, tier `review`)? A: yes (recommended; it is what makes the model diff the place where structure is decided). B: no approval; the model edit in the diff is enough.
5. **Exit for a dependency cycle.** A: `accept FLOW007` at `dual` with a required `until` (recommended, for a cycle being worked off). B: no exit: a cycle never lands.
6. **Scope of FLOW010.** A: only where an `only via` claim names the mediator (recommended; decided, low false-reject). B: every flow: a surface unit may name only types its own node owns or contract shapes, which is stricter and will fire widely on this repository's `gob` types.
7. **W7.** Split `gob-dev` out of node `gob` into its own node above the products (recommended), before F1 lands. The three test-only upward edges follow decision 3.

## Haiku litmus (one sample, 2026-12-17)

One Haiku reader with no repository context read eight snippets (blind) and named eight concepts (reverse) in a single prompt.

- **Blind:** all eight read correctly, including the direction of control and of data for `calls`, `reads` and `writes`, and the meaning of `only`, `never ... depends on`, `only via`, `bound fan_out` and `surface`.
- **Reverse first choices:** `calls`, `reads`, `only`, `never A depends on B`, `A depends on B only via C`, `bound fan_out` and `surface` all matched the design.
- **Cycle exception:** the reader chose `waive cycle A B until <date>`. The design keeps `accept` (one debt vocabulary, rule R5); the miss is noted, not acted on.
- **Caveat:** the reverse part came after the blind part in the same prompt, so the reader had seen the syntax. The reverse result is weak evidence. Re-poll the reverse part alone before the grammar slice lands.

### Clean reverse poll (one sample, 2026-12-17)

A second Haiku reader saw only ten concept descriptions, no flows-v2 syntax. This replaces the contaminated reverse result above.

| concept | first choice | design word | verdict |
|---|---|---|---|
| A calls B, data both ways | `A calls B` | `calls` | match |
| A only pulls from B | `A pulls from B` (runner-up `A reads B`) | `reads` | runner-up |
| A only pushes into B | `A pushes to B` (runner-up `A writes B`) | `writes` | runner-up |
| A may touch only named entry points | `A may use B.{...}` (runner-up `A calls B only [...]`) | `only` | not first |
| A never depends on B | `A never depends B` | `never A depends on B` | match |
| A reaches B only via C | `A reaches B only via C` | `depends on ... only via` | match on `only via` |
| cap on dependencies | `A max-deps 3` (runner-up `fan-out <= 3`) | `bound fan_out` | runner-up |
| entry points others may use | `B exports ...` | `surface` | not first |
| excused expiring cycle | `cycle A B excused until ...` | `accept` | `excused` is a signal |
| data class each way | `send=... return=...` | `sends` / `returns` | match |

Reading: the three direction verbs and the `sends`/`returns` split are right, and `reads`/`writes` is one step from the first choice (`pulls from`/`pushes to`). Open for the grammar slice: accept `pulls`/`pushes` as the spellings instead of `reads`/`writes` (they say direction, where `reads`/`writes` suggest I/O), and `exports` instead of `surface`. Decide by re-polling those two choices head to head, not by this sample alone.
