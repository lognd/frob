# Language v2: one grammar and one build order for flows, cohesion and guarantees

> **Status:** draft | **Owner:** grimble | **Decisions:** section 9 open | **Audience:** contributor | **Implementation:** L20 in part (FLOW021 over signature digests pinned by `grimble ack flow/NAME`, ticket 01MAD3ZRHRYJNSXF54DKB870B6; see its row); L19 in part (the `config` node clause and GUAR005 over SQL `GRANT` rows, ticket 01MAD0CKDCFCNVZ7PWS0TD864E; see its row); L16 in part (the `erased` answer from Must SQL `DELETE`/`TRUNCATE` uses in bound units, ticket 01MACRJ7C10GMSW16V2DVHQGQF; see its row); L18 in part (the `double` item and FLOW017 reasons `signature`, `shape`, `type-unresolved` and Python `error-invented`/`error-missing`, tickets 01MACVB571YM1F9SA4MYJS39PD, 01MADAV7QCM2WDWPMCRDJ2Z4KK and 01MADJJ4ZGCEYC1AKH1Y2VMK8F; see its row) and L1 (flow verbs, `sends`/`returns`, `never A flows to B`, `A flows to B`, `never A depends on B`, deletion of `label`/`producer`/`consumer`/`noflow`/`reach`) and L2 (directional SYS013/SYS015) built; L3 (parse and format every production, refuse the unbuilt ones with MDL000 `not-built` naming the slice) and the section 3.7 respellings built (ticket 01MA2CWSTF9S54ACTJQ2NV3EYB); L4 (the crossing table in `grimble-bind/src/crossing.rs`; FLOW006 `flow-unearned`, FLOW007 `flow-dependency-cycle`) built (ticket 01MA2PM9096HBD96RX665J64MK); L13 (wire contracts and `ships with`) built in part (ticket 01MA781YQY7G2FHJ3T72VK0NDP): `ships with`, FLOW014 `flow-wire-uncontracted` over flows ending at a `store`, `queue`, `cache` or `external` node, FLOW016 `flow-ships-unbacked` (always a required Unresolved until DS D5), FLOW008 reason `ships`, the merged outage unit; the data-class link half of wire, the config reader and the `config-opaque` accept are not built; L15 (rest and erasure) built in part (ticket 01MA7EE2T7SXFP40FYB4CKTWQG): `erases`, the rest closure, FLOW013 reasons `no-erasure`, `no-delete`, `external-unacknowledged`, `explain rest`; the answers `held` (`exempt FLOW013` on a node), `expires` (as an unverified offer: `offers retention = Q;` is a required Unresolved until GUAR003 reads config) and the reasons `backup-outlives`, `queue-replays`, `unmodelled-sink` are built (this slice's second part), `erased` is L16; L11 (the count budgets `fan_out`, `fan_in`, `writers`, `units_used`: CLAIM001 above the bound, FLOW008 slack below it, CLAIM003 on a possible edge; `writers` counts the subjects of `writes` and `calls` flows) built (ticket 01MA5DR08428SVB225X3K8SCFH); L10 (grants on flows) built in part (ticket 01MA7668AFTXSQX5JPG4QAHTQG): `may` inside a flow, the slot form `only (slot=V)`, FLOW011 with the reason `op-against-verb` only, X2 as FLOW019 `grant-off-flow` and X3 as FLOW020 `offer-outside-surface`; the `store` slot, CAP008, `may ... via`, the codeless-object form of FLOW006 and the higher-approval-class pricing of a flow grant are not built; rest planned. L4 readings: the old contract-shape rule that held the id FLOW007 is renamed FLOW018 `flow-shape-type`; FLOW006 is not applicable where either end owns no code or is a `kind test` node (the codeless-object form waits for grants on flows), and is a required Unresolved when the subject has a May edge, a gap, a May-owned end or a file in a language no adapter reads; FLOW007 reads every flow whatever its verb, one finding per strongly connected component, the cheapest cut being the owner pair with the fewest Must crossing edges (ties by name). Stricter readings taken in the build (ticket 01MA25AVGCQ34VDGTM7HC8K94P): the new verbs (`calls`, `reads`, `writes`, `sends`, `returns`, `flows`, `depends`) are not reserved words, they are read by position; declassify accepts either the `sends` or the `returns` label of the flow; trust crossing and `rate` are checked per data direction; a `depends` claim is judged on the declared dependency graph and issues no static item (unknown fails closed); a flow binds no code, so SYS006/SYS009 are inapplicable and FLOW006 is rebuilt in L4 on the crossing; `against-direction` is reported whenever the only joining flow has the callee as its subject; a May or unresolved SYS013 edge is a required Unresolved at every trust level. L3 readings: `never uses A` keeps the old `forbid` tails (`except via SEL`, `except ATOM(ARGS)`, `at SEL`, keys) because capability checking reads them, while the list form `never uses A, B` takes no tail; `offers X = v` is a dimension offer and `offers X via SEL` a provider, told apart by the token after the atom; `accept ... for` takes an atom, a string literal (`unknown-callee`, `unbounded-effect/CAUSE`) or `*`, and `at` takes only a string literal, the old `atom=` and `at=` keys being refused; `accept ... for sends|returns|outage` parses and is refused as not built (L5, L18); `needs` takes `>=`, `=`, `<=` (`>=` is a new punctuation token); `bound fan_out|fan_in|units_used|writers` are read (L11) while `bound width|touches|targets` are refused with a fix line; a plan realization takes no `=` and a name is a word followed by a string (`handler "p"`, `cli check "p"`); a hop `via FLOW` parses and is refused (L7); `erases LABEL everywhere within Q` is read (L15); every refused old spelling of section 3.7 is MDL000 with a fix line and no alias; the internal AST names (`Forbid`, `Provides`, `Excuse`, the fold operators, `Scenario.realizes`) are unchanged so fingerprints stay stable; `stands_for` (L18) is not yet parsed

One purpose: merge [flows-v2.md](flows-v2.md) (FV), [cohesion.md](cohesion.md) (CO) and [design-guarantees.md](design-guarantees.md) (DG) into a single grammar, a single rule list and a single slice sequence, so that nobody builds from three pages that disagree. Where this page and one of the three differ, this page wins and section 2 says why; the reasoning for each design stays in its own page. It also reads [vmodel-v2.md](vmodel-v2.md) (V2), [evidence-strength.md](evidence-strength.md) (ES) and [LANGUAGE.md](LANGUAGE.md). A proposal: it edits no other page and no code (section 10 lists the edits owed). Other short names: BD boundaries, CAP capabilities, DF debt-forms, DS distributed-stacks, EF evidence-foundations, IA independent-approval, LK links, SP step-properties, LA language-audit, CP code-proofs.

Two rules hold on every line below. **Fail closed:** an unknown is never a pass; it is Unresolved and required, or it takes the value that fires. **No word without a consequence** (LA R2): the parser accepts a word only when a rule reads it (section 8, slice L3 says how the grammar can still land in one piece).

## 1. Defaults applied

These are taken as decided for this page. Each was an open decision in its source page; the recommended option is applied.

| # | Default | Source | Effect here |
|---|---|---|---|
| A1 | Arrows between nodes disappear | CO decision 1 | `noflow A -> B` is `never A flows to B`; `reach A -> B` is `A flows to B`. `->` joins steps (then) and levels (becomes), nothing else |
| A2 | `forbid` becomes `never` | CO decision 2 | `forbid`, `forbids` are deleted unbuilt; `never uses ATOM` is a body clause with the enclosing item as subject |
| A3 | One "meets" verb | CO decision 3 | `satisfies` on scenarios too; `realizes` is deleted |
| A4 | Dates only on debt words | CO decision 4 | `may ... until=` is refused (MDL013); a temporary widening is an `accept` |
| A5 | Evidence states `owed`, `cited`, `passing` | CO decision 5 | replace `planned`, `bound`, `verified` in V2 2.3 and in reports |
| A6 | A grant that names another node lives on the flow | CO decision 6 | `may` is a flow clause; a node-level grant whose slot names a declared node is X2 |
| A7 | Test code is a `kind test` node | CO decision 6, FV decision 3 | no `tests` marker, no test policy as carrier; `profile=` is for run-time environments only |
| A8 | A slot value names a node by the node's name or its `key` | CO decision 7 | `key "..."` on a node (LK's word) |
| A9 | One approval price list | CO decision 8 | section 5; priced by breadth, not by surface |
| A10 | Every critical goal owes an outage statement | DG decision 1 | FLOW012 |
| A11 | The exact `survives all but` form is kept | DG decision 2 | both claim forms exist |
| A12 | Erasure is owed once `Pii` rests anywhere | DG decision 3 | FLOW013 `no-erasure`; `Pii` only |
| A13 | A rule that would fail this repository's own models is held until its grammar lands | owner | section 6 |

Also taken from FV as recommended: three verbs (decision 1 A), a surface is required on every flow (2 A), widening needs independent approval (4 A), `gob-dev` is split out of node `gob` (7).

## 2. Conflicts between the three pages, resolved

| # | Conflict | FV | CO | DG | Ruling |
|---|---|---|---|---|---|
| M1 | data claims between nodes | keeps `noflow A -> B`, `reach A -> B` ("an arrow means data") | sentences | writes `noflow` in premise `I1` | CO (A1). DG's `I1` is printed on `never ... flows to` |
| M2 | which direction a boundary is about | `on sends` | `for sends` | - | CO: `on` takes a model item, `for` a part of one |
| M3 | scenario header | - | `satisfies` | `scenario close_account realizes ...`; "every scenario that realizes it" | CO (A3) |
| M4 | narrowing an `accept` | `accept` with keys only | clauses `for ATOM` and `at SEL`; no `atom=`, `at=` keys | `accept FLOW016 reason=config-opaque at=...` | CO: `accept FLOW016 on NODE at SEL reason=config-opaque owner= until= because=` |
| M5 | prohibiting an atom | - | `never uses` | survey row 17 names `forbid`, `ceiling ... forbids` | CO (A2) |
| M6 | `versioning` | - | `versioning(scheme=semver, current="1.2.0", compat=backward)` | key list without parentheses | CO G4 |
| M7 | price of widening | class `flow`, tier `review` | by breadth; a grant on a flow takes the higher class | class `flow` for a widened `all but`, `ships with`, FLOW016 | one list, section 5 |
| M8 | a flow into a node that owns no code | earned by a use whose slot names B, or a link; else SYS016 (Warn) | earned by a `may` under the flow; SYS016 is Error after the burn-down | - | CO: FLOW006 unless a grant under the flow is used; SYS016 needs a hop |
| M9 | operands of `only` | selectors | selectors, or slot constraints when the object owns no code | - | CO: `only (table="accounts")` |
| M10 | `only via` against `never ... except via` | positive form for nodes, with `vacuous` | "`only via M` is `never ... except via M`", both productions kept | - | **one spelling per verb.** `depends on` takes `only via` (no path at all is `vacuous`, which `never ... except` cannot say); `uses` takes `never ... except via`. The other combination is MDL000 with the fix line |
| M11 | `offers` | flow clause, "unchanged" (DS guarantee) | `offers ATOM via UNIT` (was `provides`) | `offers retention = 30 d` | one word, two forms told apart by shape: `via` (a capability door) or `=` (a DS guarantee). The `=` form is a third place for `name = value` that CO G4 did not list: allowed for DS dimensions only, until DS is decided (section 9, item 6) |
| M12 | where `critical` comes from | written on a flow; derived from `Pii` / `Secret` | derived for every `never` and `only via` sentence (R7) | FLOW012 reads "a goal marked `critical;`"; an `erases` scenario is derived critical | all four hold. FLOW012 reads the **derived tier** of a goal (written or inherited, ES 5), and a claim on a goal covers the goals that refine it. A `survives` claim is not derived critical: it is class A/B and owes no evidence |
| M13 | `exempt` | - | `exempt ATOM at SEL` | `exempt FLOW013 on NODE owner= because=` (DF's rule form, open in DF 8) | both forms in one production (section 3). The rule form waits for DF 8 item 1; until then a legal hold has no exit and FLOW013 stays an Error |
| M14 | the seam budget metric | `bound width FLOW` | - | adds `bound writers` | renamed `units_used` by the litmus (section 7); `writers` kept |
| M15 | test code | re-own under a `kind test` node | the `kind test` node carries its grants | row 25: `kind test` nodes need no flow, "not designed" | A7. New here, to keep it closed: a `kind test` node may be the **subject** of an edge with no flow, never the object. A Must edge from a product node into a `kind test` node is SYS013 and no flow licenses it |
| M16 | the word "owner" | `owner=` on `accept` | a person or role, key form only; ES's concept is "holder" | `owner=ID` | CO: `owner=` in syntax, **holder** in prose and `explain` output |
| M17 | evidence ends of a flow | the crossing | D1: ES and RR move | "the crossing of FV 3.1" | FV: a counting path traverses a crossing edge |

## 3. The grammar

Additions and replacements only; productions not shown are unchanged in the three grammar pages. All new words are contextual (as `uses` is today) except `flow` verbs, which are read only in a flow head.

```
item        = doc KIND name [ ":" ( class | sentence ) ] ( ";" | "{" { clause } "}" ) ;

(* structure *)
flow        = "flow" name ":" ref verb ref ( ";" | "{" { flow_cl } "}" ) ;
verb        = "calls" | "reads" | "writes" ;
flow_cl     = "sends" label [ "contract" ref ] ";"
            | "returns" label [ "contract" ref ] ";"
            | "only" part { "," part } ";"
            | permit | evidence | debt | "satisfies" ref ";"
            | rate | age | size | transport | needs | offer_g ;          (* unchanged; needs, offer_g are DS's *)
part        = selector | "(" slot "=" value { "," slot "=" value } ")" ;
node_cl    += "surface" selector { "," selector } ";"
            | "key" string ";"
            | "ships" "with" ref { "," ref } ";"
            | "offers" atomref "via" selector ";"
            | offer_g | permit | never_body ;
offer_g     = "offers" DIMENSION [ "(" name ")" ] "=" value ";" ;        (* DS 3.1 *)

(* authority *)
permit      = "may" atomref [ "at" selector ] [ "via" selector ] [ "because" "=" string ] ";" ;    (* never until= *)
never_body  = "never" "uses" atomref { "," atomref } [ "except" "via" selector ] ";" ;   (* node, policy, ceiling *)

(* claims *)
what        = "never" ref "depends" "on" ref ";"
            | ref "depends" "on" ref "only" "via" ref { "," ref } ";"
            | [ "never" ] ref "flows" "to" ref ";"
            | "never" ref "uses" atomref { "," atomref } [ "except" "via" selector ] ";"
            | "bound" metric ref "<=" number ";"          (* metric += fan_out | fan_in | units_used | writers *)
            | ref "survives" ref { "," ref } ";"
            | ref "survives" "all" "but" ref { "," ref } ";" ;

(* behaviour and proof *)
scenario    = "scenario" name "satisfies" ref "{" { scenario_cl } "}" ;
scenario_cl+= "erases" LABEL "everywhere" "within" quantity ";" ;
hop         = step "->" step [ "via" ref ] ;                             (* ref: a flow; written only when asked *)
boundary    = "boundary" name KIND ref [ "for" ( "sends" | "returns" ) ] ":" level "->" level ... ;
double_cl  += "stands_for" ref ";" ;                                     (* a unit, or a flow *)
evidence    = "verified_by" ( selector | "sorry" ) [ "for" part_name ] keys ";" | "critical" ";" ;
                                                                         (* part_name += outage | sends | returns *)
(* debt *)
debt        = "accept" RULE "on" ref [ "for" ( atomref | part_name ) ] [ "at" selector ] keys ";"
            | "exempt" ( RULE "on" ref | atomref ) [ "at" selector ] keys ";"
            | "assumed" [ string [ "on" ref ] ] keys ";" ;
keys        = { ( "because" | "owner" | "until" | "ticket" | "reason" ) "=" value } ;       (* always last *)
```

### 3.1 Sentences

The subject is written first, or is the enclosing item; it is always the side that acts and depends.

| Verb | Subject | Object | Where | Dependency | Data |
|---|---|---|---|---|---|
| `calls` | node | node | flow head | subject on object | both ways; `sends` and `returns` both required |
| `reads` | node | node | flow head | subject on object | object to subject; `returns` required, `sends` is MDL009 |
| `writes` | node | node | flow head | subject on object | subject to object; `sends` required, `returns` is MDL009 |
| `depends on` | node | node | `never`, `only via` | read on the declared graph, transitively | - |
| `flows to` | node | node | claim, positive or `never` | - | read on the data graph, transitively |
| `uses` | node (or the enclosing item) | atom list | `never` | - | - |
| `survives` | goal or scenario | outage units | claim | - | - |
| `satisfies` | flow, boundary, claim, scenario, impl, artifact | goal, artifact | clause; scenario header | - | - |

- **No arrow joins two nodes**, in a head or in a claim. No default verb, no inferred direction. Inverted control (a callback, a plugin) is written from the side whose code names the other.
- **A flow's ends are derived.** The crossing is the set of Must edges from a unit of the subject to a unit of the object. `label`, `producer`, `consumer` are deleted.
- **`reads` and `writes` treat the other direction's payload as `Public`** (keys, paths, acknowledgements). FLOW011 refutes what the tool can see; an author who cannot say so writes `calls`.

### 3.2 Scope words: four words, one job each

| Word | Job | On a flow | On a grant | On a debt line |
|---|---|---|---|---|
| `at` | where in the subject's code | on a `may` inside the flow | `may A at SEL` | `accept ... at SEL`, `exempt ATOM at SEL` |
| `only` | which part of the object | selectors (object owns code) or slot constraints (it does not) | - | - |
| `via` | every path passes through the operand | hop `a -> b via FLOW`; `only via NODE` | `may A via UNIT`; `except via UNIT`; `offers A via UNIT` | - |
| `for` | which part of the model item | - | - | `for ATOM`, `for sends`, `for outage`, `for OBLIGATION` |

`on` always takes a model item. The allowed surface of a flow is its `only` set when written, else the object's `surface`; with neither it is FLOW009, never "everything". `name=value` appears in slots, in the trailing debt keys, and in DS's `offers DIM = V` (M11); nowhere else.

### 3.3 Node clauses

| Clause | Says | Too little | Too much |
|---|---|---|---|
| `surface SEL, ...` | the units other nodes may touch. A model statement, not the language's own `pub` or `export` | SYS014 | none: an offered unit nobody uses yet is legal |
| `key "..."` | the name code uses for this node (a table set, a topic, a binary) when it differs from the node's name | a slot that names neither a node nor a key resolves to no node: Unresolved, never "no node named" | two nodes with one key: MDL009 |
| `ships with N` | one deployable with N: no version skew between them, and one outage unit. Symmetric | FLOW016 until config shows one deployable, or an approved `accept` | FLOW008 `ships` when no wire flow joins them |
| `offers A via UNIT` | UNIT is the door through which callers get capability A | the effect inside UNIT is judged on its owner; X3 when UNIT is outside `surface` | unused door: CAP002-style |
| `never uses A [except via UNIT]` | this node never uses A, by any path. Derived critical | CLAIM001, CLAIM004; a grant it contradicts does not load | none; X4 when no use needs the carve-out |
| `kind test` | the node is test code: its outgoing edges need no flow; its grants are written on it once | - | it is never the object of a product edge (M15) |

### 3.4 Claims

| Form | Refuted (CLAIM001) | Unresolved, required (CLAIM003) | Holds |
|---|---|---|---|
| `never A depends on B` | a declared dependency path, named | a possible edge at a node reachable from A; a degraded model | no path, and premise `E1` (FV 5.3) |
| `A depends on B only via C[, D]` | a path that avoids every mediator; no path at all (`vacuous`); FLOW010 | a possible edge before a mediator | every path passes one, `E1`, no FLOW010 |
| `never A flows to B` | a path on the data graph (`calls` both ways, `reads` and `writes` one); any code edge between their units, either direction (ES 4, decided) | an Unresolved edge at either node | none of those |
| `A flows to B` | no data path | a step or edge on the only path is Unknown | a path exists |
| `never N uses A [except via U]` | a use outside the carve-out | an undecided use (CAP008) | CAP 8.2, by certificate (CLAIM004) |
| `bound fan_out N <= K`, `fan_in`, `units_used FLOW`, `writers STORE` | measured value above K | a possible edge at the subject | at or below K; **above the measured value is FLOW008 slack** |
| `G survives B, ...` | B is in G's need set | a possible edge on the path; an undecided outage variant where some arm ends `ok` | B is outside the need set |
| `G survives all but L` | the need set has a node outside L | as above | need set inside L; **an entry of L outside the need set is FLOW008 `outage`** |

`units_used FLOW` counts the distinct units of the object that the crossing targets. `writers STORE` counts the nodes with a `writes` or `calls` flow into it. A `survives` operand that is not an outage unit (a linked library) is MDL009. A sentence that begins `never` or holds `only via` is derived critical unless proven by certificate, on every surface.

### 3.5 Scenarios, evidence, states

- `erases L everywhere within Q` obliges every node where label L rests, now and later, to have exactly one answer: **erased** (a Must delete in a step of this scenario), **expires** (`offers retention <= Q` shown by config, and `retention(backup)` when it has backups), **held** (`exempt FLOW013 on NODE`, a legal hold), or external (`assumed "..." on NODE` with `until=`, approved). An `erases` scenario is derived critical; a repeated step of it must be `idempotent` (PLAN016).
- A hop is an exercise of one flow. One candidate: inferred and printed. Several: the hop names it with `via`, else X1. Never "the first flow".
- `in node` on an impl is derived from `owns`; written only where nothing is bound.
- **`impl STEP for *` is today's form.** An impl binds code to a step and names its target with `for SCENARIO` or `for *` (every scenario that uses the step; a scenario-specific impl wins over `for *`), as in [grmb-planning-grammar 11.7](grmb-planning-grammar.md). This page changes nothing about it and the form is built. It is planned to go: the exploration branch `design/lang-explore` (`docs/design/grimble/language-v3-exploration.md`, not merged; read it on that branch) proposes that the step body is the impl, `in scenario NAME { ... }` is the scenario-specific override, and `impl STEP { ... }` survives only for split files, with fmt rewriting the old form for one release. Until that is decided and built, write `for *` and `for SCENARIO` as the docs and examples do.
- Evidence states, weakest first: `missing < stub < owed < stale < cited < passing`. `owed`: a written `sorry`. `cited`: a `verified_by` that resolves. `passing`: cited and a passing run is recorded.
- The **holder** of an obligation is the item whose body the promise is written in. `owner=` is a person or role and appears only as a key.
- A requirement satisfied only by a refuted or Unresolved claim is VMOD004: an undecided claim never lifts a row.

### 3.6 Debt lines

| Line | Required | Refused |
|---|---|---|
| `accept RULE on ITEM [for PART] [at SEL] owner= until= because=` | all three keys; `reason=` and `at` when the finding is Unresolved; `ticket=` for a compat window (FLOW015) | no date; a third renewal (EXC020); it never makes a `never`, `only via` or `survives` claim hold and never makes an evidence item count |
| `exempt ATOM at SEL because=` / `exempt RULE on ITEM owner= because=` | `because`; `owner` on the rule form | `until=` (an exemption is permanent; a temporary one is an `accept`) |
| `assumed ["S" on ITEM] owner= until= because=` | a pin or a date | under a critical obligation: VMOD022 |
| `verified_by sorry` | - | counts for nothing; Error at release |

`until=` on any other line is MDL013, and the message prints the `accept` to write instead.

### 3.7 Old and near-miss spellings

Pre-v1: no alias, no version switch. Each is MDL000 with a fix line; the parser knows the word only to print it.

| Written | Fix line names |
|---|---|
| an arrow in a flow head; `depends on`, `uses`, `imports`, `above`, `below` in a flow head | choose `calls`, `reads` or `writes` |
| `reads from`, `subscribes to`, `pulls from` / `writes to`, `publishes to`, `pushes to` | `reads` / `writes` |
| `label`, `producer`, `consumer`; `receives` | `sends` / `returns`; delete the ends |
| `noflow A -> B`, `reach A -> B`, `A reaches B` | `never A flows to B`, `A flows to B` |
| `forbid`, `forbids`, `must not use` | `never uses` |
| `never A depends on B except via C`; `N uses A only via U` | `A depends on B only via C`; `never N uses A except via U` |
| `provides`; `exports`, `exposes`, `public` on a node | `offers ... via`; `surface` |
| `realizes` | `satisfies` |
| `bound width`, `bound touches`, `bound targets` | `bound units_used` |
| `works without`, `tolerates`, `degrades when`, `optional` | `GOAL survives NODE` |
| `deletes`, `forgets`, `purges`; `erases L within Q` | `erases L everywhere within Q` |
| `retention` as a clause | `offers retention = Q` |
| `deploys with`, `deployed with`, `colocated`, `same release` | `ships with` |
| `waive`, `excuse`; `atom=`, `at=` keys; `on sends` | `accept`; `for ATOM`, `at SEL`; `for sends` |
| `handler = "p"`, `cli check = "p"`, `owner "x";`, `because "x";` | the same without `=`; the key form |

## 4. Rules

Severity is Error unless noted. "Unresolved" is always required and gates at every trust level. X ids are provisional and are allocated at build.

| Rule | Fires when | Unresolved when | Slice |
|---|---|---|---|
| SYS013 (restated) | a Must edge from a unit of A to a unit of B with no flow whose subject is A and object is B: `undeclared`, `against-direction`, `unapproved`, `into-test` | a May edge, a gap, a May-owned end | L2 |
| SYS015 (restated) | a step in X is followed by a step in Y and no flow carries data from X to Y; `data-against-verb` | a step's node is Unknown | L2 |
| FLOW006 `flow-unearned` | the crossing is empty; for a codeless object, no used `may` under the flow | an Unresolved edge or use that could be the crossing | L4 |
| FLOW007 `flow-dependency-cycle` | a cycle in the declared dependency graph; names the cheapest cut | never | L4 |
| SYS014 `sys-outside-surface` | a crossing edge, or a use's slot, outside the allowed surface; prints the legal route first | a May edge with a candidate outside; an unknown slot | L5 |
| FLOW008 `flow-slack` (Warn, Error by the burn-down) | an unused `only` operand; a budget above the measured value; a stale `all but` entry; a pointless `ships with` | an unknown that could be the use | L5, L11, L12, L13 |
| FLOW009 `flow-surface-missing` | no `only` and no `surface` on the object | - | L5 |
| SYS016 (Warn, Error by the burn-down) | a data direction of a flow that no hop exercises | a step's node is Unknown | L7 |
| X1 `hop-flow-ambiguous` | several flows fit a hop and none is named | - | L7 |
| FLOW010 `flow-mediator-leak` | a mediator's surface unit names a type the mediated node owns (only where an `only via` claim names the mediator) | an unresolved, `dyn` or unbounded generic type | L14 |
| FLOW011 `flow-data-against-verb` | signatures contradict the verb; `op-against-verb`: a grant on the flow whose op class does not fit the verb | a signature or op slot that does not resolve | L14, L10 |
| X2 `grant-off-flow` | a node-level `may` whose slot names a declared node | the slot does not resolve (CAP008) | L10 |
| X3 `offer-outside-surface` | `offers ... via U` with U outside `surface` | - | L10 |
| X4 `carve-unused` | an `except via` no use needs | an undecided use | L6, built as CLAIM006 |
| MDL013 (cases added) | `until=` on a line that is not debt; a missing required debt key | - | L9 |
| FLOW012 `flow-outage-unstated` | a goal whose derived tier is critical has no `survives all but` claim on it or above it; the fix line prints the computed list and never applies it | - | L12 |
| FLOW013 `flow-rest-unanswered` | a label rests at a node with no answer: `no-delete`, `backup-outlives`, `queue-replays`, `external-unacknowledged`, `unmodelled-sink`, `no-erasure` | an open summary; a templated retention; a possible edge on the label's path | L15, L16 |
| FLOW014 `flow-wire-uncontracted` | a direction of a wire flow has no contract, no `compat`, or is persisted with `forward` only | - | L13 |
| FLOW015 `flow-skew-unsafe` | a contract change that is unsafe for a reader under `compat`; `unversioned` | a change the classifier does not know; fidelity below F2; no pin | L17 |
| FLOW016 `flow-ships-unbacked` | - | `ships with` and no config row shows one deployable | L13 |
| FLOW017 `flow-double-drift` | a double of a flow differs from the contract or invents an error | an untyped double | L18 |
| VMOD021 (reasons added) | `fixture-stale`, `no-outage-case` | - | L18 |
| GUAR005 `infra-graph-mismatch` | `permits-undeclared`, `verb-wider`, `wildcard`, `denies-declared`, `shared-identity` | a templated or opaque allow rule (`config-opaque`) | L19 |

One derived fact, never written (DG 5): a flow is **linked** only when a crossing edge is a resolved call or import and none is a data-class link; otherwise **wire**, including `wire (mixed)` and `wire (unresolved)`.

## 5. One price list for permissions and their excuses

A flow, a grant, an `only` operand, an `all but` entry and a `ships with` are all permissions. The author never approves; an unapproved edit is judged as if absent.

| Edit | Tier |
|---|---|
| removing or narrowing anything | none |
| a new flow, a changed verb, a wider `only` or `surface` facet; a wider `all but` list; a deleted `survives` claim; a new `ships with` | `review` |
| a `may`, with or without an `at` site | `review` |
| a `may` of `process.spawn`, `eval` or an open host, and any permission of a `trusted` node | `dual` (two distinct independent reviewers; there is no `human` tier for a permission: [l9-l12.md](l9-l12.md) D6) |
| a `may` written on a flow | the higher of the flow's tier and the grant's |
| `accept` of a finding | the tier of the permission it stands in for, never cheaper; `review` when it stands in for none |
| `accept FLOW007` (a cycle); `accept` of FLOW013, or of FLOW015 on a `Pii` / `Secret` direction | `dual`, `until=` required |
| `exempt FLOW013` (legal hold); `assumed` on an external node that holds a label | `dual` |

## 6. Failing closed, and held rules

| Situation | Verdict |
|---|---|
| an edge that is May, a gap, or May-owned | SYS013 Unresolved. For every negative conclusion (`never`, `only via`, FLOW006, FLOW008, a budget, `survives`) it counts as an edge to anywhere it could go |
| a flow written the other way round | never licenses the edge: `against-direction` |
| a crossing with both kinds of edge, or an Unresolved one | wire |
| an outage variant that cannot be decided | every non-`ok` variant and the fault edge |
| a crossing in code bound to no step | ridden by every scenario of the node (`at-start`) |
| a label reaching a `store`, `queue`, `cache`, `external` node, or an unmodelled sink | it rests; FLOW013 until answered |
| a slot, a retention value, an allow rule or a deployable that does not extract | Unresolved where a word asked for it; a printed limit where nothing asked. Never a pass |
| a claim that is Unresolved | lifts no requirement (VMOD004) |
| a grant that contradicts a `never` | the grant does not load |
| a word parsed before its rule exists | MDL000 `not-built`, naming the slice (L3) |
| a node with no `config` | GUAR005 is silent and `explain` prints "permitted graph: not in the repository"; premise `I1` is required only where `config` is written |

**Held rules (A13).** "Held" means the rule does not exist yet, not that it exists at Warn. A rule that would fire on `design/**/*.grmb` lands only in the change that (a) follows the grammar its honest fix needs and (b) rewrites this repository's models so they are clean or carry dated, approved `accept` lines. No baseline entry is written for our own models, and no rule ships in a mode where it computes and stays silent.

| Rule | Expected on this repository | Released by |
|---|---|---|
| SYS013 `against-direction` | `gob-dev` and three test directories reach up into the products (FV W7) | L2, with the `gob_tools` split and the `kind test` re-owning in the same change |
| FLOW009 | no node has a `surface`; no flow has `only` | L5, with `surface` on `gob` and `only` on the two sibling flows |
| FLOW006, FLOW008 | FLOW006 built in L4 (this repository's models are checked in the same change); FLOW008 unknown until L5; flows were added to silence SYS013 | L4, L5: delete what is unearned in the same change |
| SYS016 as Error | unknown; Warn today | L7, after the hop inference prints which flows no hop exercises |
| X2 | `frob`'s `may process.spawn` covers the sibling spawn | L10, moving it onto `frob_hosts_grimble` and `frob_hosts_crunk` |
| MDL013 dated grant | seven `may ... until=` lines (l9-l12.md D9) | L9: six rewritten as `accept`s that name their sites with a `ticket=` exit; `model.grmb`'s open host narrowed to undated per-site `net.connect("*")` grants (tier `dual`) |
| VMOD004 through `satisfies` | `never grimble uses net, process` may be refuted by grimble's own pager grant (CO 8 row 8) | L8: the claim, the requirement text or the code is fixed first |
| FLOW012, FLOW013, FLOW014 | nothing expected (no `critical;` goal, no `Pii`, the sibling flows carry a versioned contract); from reading, not from a run | L12, L15, L13: confirm by a run before the rule merges |

Invariants for property tests, merged: (1) adding a flow, a wire flow, an allow row or a resting node never removes a SYS013 `against-direction`, FLOW007, FLOW013, GUAR005 or CLAIM001 finding; (2) replacing a decided fact by an unknown never turns a finding or an Unresolved into a pass; (3) reversing the subject and object of a flow with a non-empty crossing yields at least one Error; (4) deleting a `survives`, `erases` or `ships with` lowers the count only by findings that word alone caused, and deleting `erases` or a critical goal's claim raises it; (5) no `accept` changes the verdict of a claim.

## 7. Haiku litmus (2026-12-17)

**Method.** Nine fresh Haiku readers, no repository context, tools forbidden, each in its own prompt: two blind (snippets and a one-line hint, "what does this say"), two reverse (concepts in plain words, none of the design's spellings, "what would you write"), two head-to-head, three blind re-polls of renamed spellings. **One sample each: a signal, not a measurement.** A word **fails** when the blind reading is wrong, or when it is weak and the reverse poll offers the word neither first nor second. A blind pass with a different reverse first choice is kept and the first choice becomes an MDL000 fix line (3.7). The head-to-head prompts listed the known risks of both candidates, in one order only, so they lead the reader evenly but they do lead.

| Word or spelling | Blind | Reverse (first; runner-up) | Verdict |
|---|---|---|---|
| `calls` | pass | `calls` | keep |
| `reads`, `writes` | pass: dependency and data direction both right | `reads`, `writes` first (the earlier FV sample had `pulls from`, `pushes to` first) | keep; see head-to-head |
| `sends`, `returns` | pass | `sends`, `receives` (the FV sample: `send`, `return`) | keep `returns`: it pairs with `calls`. `receives` gets a fix line |
| `surface` | pass: "the public interface; the rest is private" | `exposes`; `public` (the FV sample: `exports`) | keep; see head-to-head |
| `only SEL` on a flow | pass, and placed the path in the object | `uses only` | keep |
| `only (table="accounts")` | pass | `tables` | keep: one word for "part of the object" |
| `may` inside a flow | pass; called dense | "on the connection, with `may`" | keep |
| `never A depends on B` | pass, transitive | `never needs`; `must not depend on` | keep (`needs` is DS's word) |
| `A depends on B only via C` | pass | `only through`; `via` | keep |
| `never A flows to B`, `A flows to B` | pass: read as data | `reaches`; `flows to` | keep. `reaches` was offered for dependency in the FV sample, so it names both relations |
| `never uses` as a body clause | pass, subject read as the node | `must not use`; `forbid` | keep |
| `except via` | pass | `except through`; `only via` | keep |
| `bound fan_out` | pass | `max dependencies` | keep (`fan_in` unpolled; mirror) |
| `bound width FLOW` | **fail**: "at most 5 distinct data items" | `max touches`; `max targets` | **renamed** |
| - `bound touches` (re-poll) | **fail**: "how many changes touch the flow" | - | rejected |
| - `bound targets` (re-poll) | weak: counted the offered units, not the used ones | - | rejected |
| - `bound units_used` (re-poll) | pass: "units the flow uses when it calls api; a sixth endpoint web calls breaks it" | - | **adopted** |
| `bound writers` | pass | `max writers` | keep |
| `ships with` | pass: released together, versions in lockstep. Did not volunteer "one outage unit" | `deployed with`; `bundled with` | keep; the doc line states the outage merge |
| `offers A via UNIT` | pass | `gateway`; `entry` | keep; reverse missed |
| `offers retention = 30 d` | weak: "keeps data for 30 days", not "at most" | `retains for at most` | DS's spelling, not renamed here; section 9, item 6 |
| `key "..."` on a node | pass | `known as` | keep (LK's word) |
| `kind test` | pass | `test` | keep |
| `survives` | pass | `survives`; `tolerates` | keep |
| `survives all but` | half: the promise read right; the exactness was not. Asked about a stale entry, the re-poll reader expected the tool to accept it | `survives any outage except` | kept (A11). The misreading ends in a FLOW008 with a fix line, not in a silent pass; the doc line says "needs exactly these" |
| `erases L within Q` | weak: "scope unstated" | `purge`; `erase` | **respelled** |
| - `erases L everywhere within Q` (re-poll) | pass: "every store the system holds"; predicted the finding for a new index | - | **adopted** |
| `satisfies` (scenario header, claim) | pass; a false claim "drops" the requirement | `satisfies`; `realizes` | keep |
| `owed`, `cited`, `passing` | pass, including cited against passing | `planned`, `claimed`, `proven`; `pending`, `named`, `passing` | keep: `planned` is the collision A5 removes |
| `holder` against `owner` | pass: "a thing in the system; a person" | `subject`; `target` | keep: "subject" is this grammar's own term |
| the `accept` line | pass, every word, and the lapse after the date | `waive CAP001 in api for fs.read at ... owner ... until ... because ...`; `accept` | shape confirmed (`for`, `at`, then keys). `waive` is first for the second sample running: section 9, item 7 |
| `exempt ATOM at SEL` | pass: broader, permanent | `exempt ... at ...` | keep |
| `for sends` | pass | `on request` / `on response` | keep |
| `stands_for FLOW` | pass | `stands in for` | keep |
| `for outage` | pass | `@far_end_down`; `@outage` | keep |
| hop `via FLOW` | pass | `via`; `over` | keep |

| Head-to-head | Result |
|---|---|
| `reads` / `writes` against `pulls from` / `pushes to` | read blind, both gave the same dependency and data direction. Told the meaning: **`reads` / `writes`, clear.** `pulls from` says who initiates, which is wrong for a subscription and for an in-process getter; `pushes to` was preferred for a queue publish only. The two-word form also invites `pulls cache` |
| `surface` against `exports` | read blind, both gave the same meaning and the same expected error. Told the meaning: **`surface`, slight.** `exports` is taken for the language's own keyword, so a reader assumes anything exported is allowed; beside `only` it reads as data sent out |

Three changes come out of the poll: `width` is `units_used`; `erases` takes `everywhere`; and the two open questions of FV's poll are closed in favour of `reads` / `writes` and `surface`. Unpolled: `fan_in`, the MDL000 fix lines, the reason codes, `explain` output.

## 8. Build order

One sequence. **Merges** names the source slices. **Lane** is file ownership: slices in one lane run in list order; slices in different lanes run in parallel once **Needs** is met. Lanes: **P** grimble-model parse, fold, fmt, `check.rs`, and the `.grmb` files; **C** grimble-model `claim.rs`, `plan_check.rs`; **E** grimble-bind `edges.rs` and the crossing table; **B** grimble-bind `behaviour.rs`, `plan.rs`; **K** grimble-bind `caps.rs` and packs; **A** grimble-bind `grant_ack.rs`; **V** kernel and `status --vmodel`; **S** gob-symbols; **G** gob-lock; **I** gob config readers; **D** docs.

| # | Slice | Merges | Lane | Size | Needs | Acceptance |
|---|---|---|---|---|---|---|
| L0 | **Record the litmus.** Section 7 into LANGUAGE.md as `planned` / `open` rows; the README index row | C0 | D | S | - | every word of section 3 has a row. C0 asked for five samples; one was taken |
| L1 | **Grammar A, respelling only.** Verb heads, `sends` / `returns`; delete `label`, `producer`, `consumer`; the shape pass (CO G2 to G5, G8); `realizes` to `satisfies`, `provides` to `offers`; `forbid` and `forbids` leave the word list; every fix line of 3.7; fmt; rewrite 65 flow heads in 41 files | F0, C1, the rename halves of C2 and C5 | P | L | L0 | corpus and repository models load; each old spelling prints its fix line (snapshot). **Merges only together with L2** |
| L2 | **Direction.** SYS013 and SYS015 as restated; Unresolved gates at every trust level; `into-test`; this repository's W7 fix | F1 | E, B | S | L1, same change | invariant 3 over the corpus; each `it/edges.rs` case has a reversed twin that is an Error; this repository is clean |
| L3 | **Grammar B, parse and refuse.** Parse and format every other production of section 3; `check.rs` refuses each with MDL000 `not-built` and the slice that will read it. Later slices delete one refusal each and do not touch the parser | the parse halves of F3, F4, F6, C2, C4, DG1, DG3, DG4, DG7 | P | M | L1 | every production round-trips through fmt; every one is refused; no rule changes verdict |
| L4 | **Earned and acyclic.** The crossing table; FLOW006, FLOW007 | F2 | E | S | L2 | FV bank rows 3 and 7; a gap edge turns FLOW006 into Unresolved; the cheapest cut is stable under edge reordering |
| L5 | **Seams, and wire or linked.** `only`, `surface`, SYS014 with route lines, FLOW008, FLOW009; evidence and boundary ends from the crossing; the derived fact of DG 5 | F3, DG0 | E | M | L3, L4; LK K1 for data-class links (without it such a crossing is `wire (unresolved)`) | FV bank row 1 (snapshot); every unused operand found; replacing a call edge by a gap never yields `linked`; binding this repository at most 5% slower |
| L6 | **Claims.** `never depends on`, `only via`, `flows to`, `never uses` as a body clause, `except`, X4, premise `E1`, the derived-critical rule; `explain flow`, `explain layers` | F4, C2 | C | M | L3, L4 | FV bank rows 4 and 6; CO 8 rows 2, 3, 10; a grant contradicting a `never` does not load; invariants 1 and 2 |
| L7 | **Derive, do not write.** `in node` from `owns`; hop to flow, `via`, X1; SYS016 to Error | C3 | B | S | L2, L3 | `flows.grmb` loses 17 lines and reports the same nodes; a two-flow fixture demands `via` |
| L8 | **Proof joins.** `satisfies` from a flow, claim or boundary; the states `owed`, `cited`, `passing`; "holder" in output | C5 | V | S | L6 | CO 8 row 8: `r_herm_1` reads the claim's verdict; an Unresolved claim gives VMOD004 |
| L9 | **Approval and dated debt.** Class `flow` and the facet fingerprint; the price list of section 5; MDL013 for `may ... until=`; an `accept` is never cheaper than the permission it replaces | F7, C6 | A, then P (`check.rs`) | M | L5; IA slice A4 | a widened `only` is inert until approved and a narrowed one needs nothing; the five dated grants become accepts with sites |
| L10 | **Grants on flows.** `may` in a flow, slot `only`, `key`, X2, X3, FLOW011 `op-against-verb` | C4 | K, E | M | L5, L9; SP slice 0 (store atoms) | CO 10 table rows 2, 6, 9; an unresolved slot is Unresolved, never "no node named" |
| L11 | **Budgets.** `fan_out`, `fan_in`, `units_used`, `writers`; slack | F6, DG9 | C | S | L5, L6 | FV bank row 8; two writer flows over a bound of 1 is CLAIM001; a bound above the count is FLOW008; any other metric stays Unresolved |
| L12 | **Outage.** Both `survives` forms, outage variants, the node-level lean, `at-start`, FLOW008 `outage`, FLOW012, approval of a widened list, `explain outage` | DG1, DG2 | C, A | M | L5, L6, L9 | DG bank rows 1 to 3 (snapshot); an undecided variant with an `ok` arm is CLAIM003, never Holds; the FLOW012 fix line parses |
| L13 | **Wire contracts and `ships with`.** FLOW014, FLOW016, the merged outage unit, FLOW008 `ships` | DG3 | E | S | L5; DS D5 for the config side (Unresolved until then) | a persisted flow between `ships with` nodes still owes its contract; DG bank row 7 |
| L14 | **Signature facts.** FLOW010, FLOW011 (a) to (c) | F5 | S, E | M | L6, L13 (lane) | FV bank row 5; per language one leak and one honest twin; an unresolved type is never clean |
| L15 | **Rest and erasure.** The rest closure, `erases`, FLOW013 with the answers `expires`, `held`, external; `explain rest` | DG4 | C | M | L5, L12 (lane); DS D1; DF 8 item 1 for `held` | DG bank rows 4 and 5; a `declassify` boundary removes the node from the closure; deleting `erases` gives `no-erasure` |
| L16 | **The erased answer.** Delete uses in effect summaries, pack `erase` rows | DG5 | K | M | L15, L10 (lane); SP slice 0 | a Must delete in a bound unit answers; the same delete in an unbound unit does not; an open summary is Unresolved |
| L17 | **Skew.** FLOW015, the window `accept` | DG6 | G | M | L13; ticket ~6ZD3259 | DG bank row 6; a defaulted member is clean; binding-rules 6.6 loses its Warn paragraph |
| L18 | **Flow doubles.** `stands_for FLOW`, `for outage`, FLOW017, two VMOD021 reasons, the recording pin | DG7 | C, E | M | L12, L15 (lane); EF slice 6 | DG bank rows 9 and 10; a contract change stales the double |
| L19 | **Infrastructure exactness.** Allow rows, GUAR005, premise `I1`; Kubernetes and SQL `GRANT` first | DG8 | I, K | L | L5; DS D5 | DG bank row 8; each reason has a fixture and an honest twin; a templated rule is Unresolved |
| L20 | **Seam drift.** Signature digests in the flow lock entry | F8 | G | M | L5, L17 (lane) | designed after L5 has run on this repository |

A slice that builds a production flips its tutorial topic: the landing change for any L-n whose words appear in a `docs/tutorial/` page edits that page (its `planned` status becomes `built` once the checker computes it so, docs/design/shared/tutorial.md section 4) and lists the page in its acceptance.

Earliest starts, by wave: (1) L0, then L1 with L2. (2) L3, L4, L7 in parallel. (3) L5 and L6. (4) L8, L9, L11, L13. (5) L10, L12, L14, L17, L19. (6) L15, then L16, L18, L20. L0 to L9 are the language; L10 to L20 each add one guarantee and can stop anywhere. The cheapest useful cut is L0 to L6.

### 8.1 Derived state of the slices

The table below is generated from `design/plan/language-v2.grmb` by `grimble docs plan language-v2` (work-truth.md 2.3); the state column is derived from the probes, never written by hand. The section 8 table above keeps the prose.

<!-- gen:plan language-v2 -->
| Item | State | Lane | Size | Needs | Ticket | Obligations |
|---|---|---|---|---|---|---|
| need_language_v2 | no-delivers | - | - | - | - | 0 |
| req_language_v2 | no-delivers | - | - | - | - | 0 |
| slice_l0 | no-delivers | D | S | - | - | 0 |
| slice_l1 | no-delivers | P | L | slice_l0 | - | 0 |
| slice_l2 | built | E, B | S | slice_l1 | - | 0 |
| slice_l3 | no-delivers | P | M | slice_l1 | - | 0 |
| slice_l4 | built | E | S | - | - | 0 |
| slice_l5 | built | E | M | slice_l3 | - | 0 |
| slice_l6 | no-delivers | C | M | slice_l3 | - | 0 |
| slice_l7 | built | B | S | slice_l3 | - | 0 |
| slice_l8 | no-delivers | V | S | slice_l6 | - | 0 |
| slice_l9 | built | A, P | M | - | - | 0 |
| slice_l10 | no-delivers | K, E | M | - | - | 0 |
| slice_l11 | planned | C | S | slice_l6 | - | 0 |
| slice_l12 | planned | C, A | M | slice_l6 | - | 0 |
| slice_l13 | built | E | S | - | - | 0 |
| slice_l14 | built | S, E | M | slice_l6 | - | 0 |
| slice_l15 | planned | C | M | slice_l12 | - | 0 |
| slice_l16 | no-delivers | K | M | slice_l15, slice_l10 | - | 0 |
| slice_l17 | built | G | M | - | - | 0 |
| slice_l18 | planned | C, E | M | slice_l12, slice_l15 | - | 0 |
| slice_l19 | built | I, K | L | - | - | 0 |
| slice_l20 | no-delivers | G | M | - | - | 0 |
<!-- /gen:plan -->

## 9. Owner decisions (answered 2026-12-17)

1. **FLOW010 scope: A** (only where an `only via` claim names the mediator).
2. **Contracts: yes, wherever possible.** Every wire flow owes a contract on day one, and a non-wire flow gets one wherever a shape can be stated. A contract's shape may be a schema file (ticket ~6ZD3259).
3. **Cycle exit: A, with `ticket=` and/or `until=`.** `accept FLOW007` at `dual` carries at least one of them; a cycle that must be fixed needs a ticket.
4. **The `human` tier is demoted.** There is no human-only tier: the top approval tier is an independent, capable, unbiased reviewer, which may be an agent (independent-approval.md rules). Breadth (`process.spawn`, `eval`, an open host) still selects that tier.
5. **Legal hold: A.** `exempt` is a rule form, and `exempt FLOW013 on NODE` is the exit. Debt-forms follows.
6. **Guarantee spelling: A** (`offers retention <= 30 d`).
7. **`accept` stays.**
8. **Item 8 as recommended.** Owner delegated every other open item to the coordinator, who takes the recommended defaults.

Original wording of the options, for the record:

Everything else above is applied as stated unless overturned.

1. **Scope of FLOW010** (FV 6). A: only where an `only via` claim names the mediator (**recommended**). B: every flow, which will fire widely on `gob` types.
2. **Does every wire flow owe a contract on day one** (DG 5)? A: yes (**recommended**). B: persisted flows and `Pii`-or-above directions only. Either way: may `sends` repeat per contract, or may a contract's shape be a schema file (ticket ~6ZD3259 plans the latter; **recommended**)?
3. **The exit for a cycle** (FV 5). A: `accept FLOW007` at `dual` with `until=` (**recommended**). B: none; a cycle never lands.
4. **The `human` tier of the price list.** A: by breadth only: `process.spawn`, `eval`, an open host (**recommended**, CO D8). B: also every grant on a `trusted` node, as IA 4 has it today.
5. **A legal hold** (DG 4). A: `exempt FLOW013 on NODE`, which needs DF's rule form of `exempt` decided yes (**recommended**). B: no exit until DF decides; a hold blocks the release.
6. **DS's guarantee spelling.** `offers retention = 30 d` read blind as "for 30 days", and it is the one `name = value` outside slots and keys. A: DS writes quantity dimensions as a comparison, `offers retention <= 30 d` (**recommended**; it reads as a cap and matches `bound`). B: keep `=` and say "at most" in the doc line.
7. **`accept` or `waive`.** Two independent reverse samples (FV's and this page's) chose `waive` or `excused` first; `accept` read correctly blind both times. A: keep `accept` (**recommended**: adopted, and DF's one debt vocabulary depends on it). B: rename before L9.
8. **Where GUAR005 gates** (DG 7), **an external node that holds a label** (DG 8), and **dead letters and one-off privileged code** (DG 9). **Recommended:** only where `config` is written; `assumed` under approval is enough; leave the last two listed and undesigned until L15 has run.

### 9.1 Owner decisions on slice L8 (2026-12-18, ticket 01MA5HBXZBJK5ZEJETHGRXQBD6)

1. **The vmodel states are not renamed now.** `missing < stub < planned < stale < bound < verified` stays; `owed`, `cited` and `passing` are not introduced, and "holder" is not added to output. The A5 rename would change the `--vmodel` text and JSON, which have no stated compatibility rule, so it waits for a slice that needs it.
2. **`passing` is not built.** No source of a recorded passing run exists, so nothing reads `verified` from a proposition. A proposition that holds is `bound`, never `verified`.
3. **Built instead:** `satisfies` accepted from a claim, a flow and a boundary to a requirement artifact; the requirement reads each such proposition's verdict as one evidence item (`bound` when it holds, `missing` when refuted, unresolved or unknown); a requirement left `missing` gives VMOD004. The verdict comes in through `VInput::verdicts` (`grimble-bind` `vmodel_status`); a proposition with no entry reads as Unresolved, never as holding.

## 10. Edits owed, and limits

- **Edits owed when a slice lands** (none made here): LANGUAGE.md sections 2, 3, 4, 7, 8, 9 (L0, then per slice); grmb-items 4.2, 4.4; grmb-grammar-scoping (`flow`, `what`, node clauses); grmb-planning-grammar 11.6, 11.7; binding-rules 6.6, 6.12a; grmb-rules 16.3; CAP 2, 5.3, 7, 8, 10, 11; BD 1, 3; ES 2.1, 3, 4, 5; V2 2.3, 7; DF 4.1, 4.3; IA 4; LK 6.2; DS 3.2, 3.4; EF 6.2; KR 3. FV 3.1, 4, 5.3, 5.4, 9, CO 6 and DG 6.1, 7.1, 8.2 take this page's spellings (`units_used`, `everywhere`, M10, M13, M14).
- **Not checked.** No code was read or run. What `edges.rs`, `claim.rs` and `caps.rs` do, the 65 heads, the 17 `in node` lines and the five dated grants are taken from FV, CO and DG. The "expected" column of section 6 is from those pages, not from a run.
- **Standing on drafts.** LK K1, DS D1 and D5, SP slice 0, EF slice 6, IA A4 and DF 8 item 1 are prerequisites named in section 8; where one is missing the slice lands with that half Unresolved, never passing.
- **The litmus is one sample per prompt.** A second sample could reverse any single row. The two renames rest on a blind failure followed by a blind pass of the replacement, which is the strongest evidence in the table and still one reader each.

## 11. Slice status, 2026-12-18

Read from `origin/dev-next` at `34d27402ed` (ticket 01MA5F92GVH1B44K3XGR1RXK5R); the L9, L10, L14, L15, `link`, `double` and `clearance` rows were refreshed to the code on 2026-12-23 (ticket 01MAJ03DGQKXD7P366HR2B1VQR). Evidence is code, rule pages, tests and the `MDL000` `not-built` refusals (`parse/unbuilt.rs`, `check.rs` `unbuilt_placement`, `plan_check.rs` `refuse_unbuilt`, `parse/plan.rs`). Nothing was run: the table reads source and tests, so a row says DONE only where code and a fixture exist. **UNKNOWN** means a half could not be verified from source.

| Slice | Status | Evidence | Open question or blocker |
|---|---|---|---|
| L0 | DONE | LANGUAGE.md carries rows for the litmus words (`surface` row 113, `sorry`, SYS014 row 369) | none |
| L1 | DONE | the Implementation header; fix lines of 3.7 print; `label`, `producer`, `consumer` are gone | UNKNOWN: whether all 65 flow heads in 41 files were rewritten (the corpus loads, so none uses an old spelling) |
| L2 | DONE | SYS013 and SYS015 directional (`grimble-bind/src/edges.rs`, `behaviour.rs` `has_flow`, `flow_against_verb`) | UNKNOWN: the W7 fix of this repository was not re-checked |
| L3 | DONE | `parse/unbuilt.rs`, `tests/it/language_v2_l3.rs` (each production refused naming its slice) | none |
| L4 | DONE | `grimble-bind/src/crossing.rs`; FLOW006, FLOW007; pages in `docs/reference/rules` | none |
| L5 | PARTIAL | SYS014, FLOW008, FLOW009 built (`eval.rs`, `budget.rs`); `surface`, `only` read; the boundary `for sends` / `for returns` part is read (ticket 01MA5F92GVH1B44K3XGR1RXK5R): `kernel.rs` judges FLOW001 and FLOW002 per direction and a boundary with a part acts on that direction only, the rest closure (`rest.rs` `arriving`) lowers a label only in the direction named, a part the flow does not carry is MDL009 `part-not-on-flow`, and two boundaries with one pair but different parts are not a repeat (MDL001) | PARTIALLY MEASURED (ticket 01MBAETKDWTS7BKPQ4X3AAY43S, follow-up 01MBAXSGX6YMZX972S8CG093SV): one release-build `grimble check` of this repository, read from the `bind stage` log (`FROB_LOG=grimble_bind=info grimble check`), spent 3003 ms building the shared crossing table (`crossing-build-shared`), 3175 ms building it a second time inside the L4 rule pass (`crossing-build`, which FLOW006 and FLOW007 need whether or not seams are on) and 125 ms in `seam-eval` (SYS014, FLOW008, FLOW009): at most 6.3 s of about 660 s summed top-level bind stages, under 1%. The 5% criterion as worded (median of 5 runs each with seam evaluation on and off) is NOT measured: there is no switch that turns seam evaluation off and one run takes about 20 minutes on a loaded machine; the slow stages are `sys013` (255 s) and `observe` (296 s, of which `function-values` 199 s), not the seam. Follow-up names the harness. UNKNOWN: the data-class `linked` half (LK K1) |
| L6 | PARTIAL | `A depends on B only via C` (ticket 01MA59CRV9S54ATG0RP6FH3J64), `never A flows to B`, `explain flow` and `explain layers` (01MA59QQTQQE4TDBAMK); built in ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH: `never N uses A except via SEL` (parsed, printed, folded, checked; CLAIM004 excuses a use whose effect is written inside SEL), X4 as CLAIM006 `claim-carve-unused` (Error; Unresolved while a carved use is only May or the node has a file no adapter reads), premise `E1` as the possible-edge half (a `depends` claim that holds on the declared graph is a required CLAIM003 Unresolved while a node it reads has a May edge, a gap, a May-owned end or an unreadable file), and the derived-critical flag on `never`, `never flows`, `depends` and `only via` claims (`Entity::derived_critical`) | Not built: the `E1` `proven` shortcut (a claim holding on `E1` owes no class C evidence) because the P1 and P2 certificate fact kinds do not exist; the FLOW010 leg of `only via`, which needs signature facts that gob-symbols does not record (L14); a consumer of `derived_critical` (the L8 holder and VMOD); "a grant contradicting a `never` does not load" not verified. Decisions taken: the carve-out is judged where the effect is written, not at the caller that reaches it, so a carried use whose effect lies outside SEL is not excused (fails closed); a selector that does not parse carves nothing; X4 gets the real id CLAIM006 (polarity P-, since 0.533.8) |
| L7 | DONE | `behaviour.rs` `derived_node` (an impl with no `in node` takes the node its code owns), hop `via FLOW` and the single-candidate inference, SYS017 `hop-flow-ambiguous`, SYS016 `severity = Error` (`rules/sys016.rs`); test `hop_via_is_read_and_an_unknown_flow_is_mdl006`; tickets ~PWXZSJC, ~7RXRCPS | `design/usecases/flows.grmb` still has 24 `in node` lines, so the "loses 17 lines" acceptance is not done (a clean-up, not a rule) |
| L8 | PARTIAL (the safe subset), ticket 01MA5HBXZBJK5ZEJETHGRXQBD6 | `satisfies` parses and checks on a claim, a flow and a boundary (target: a vmodel artifact; MDL014 otherwise; the `L8` MDL000 refusal and the claim's missing `allowed` entry are gone); `vmodel_status.rs` `collect_propositions` makes each such proposition a `proof/...` node under the requirement with one evidence item from `VInput::verdicts` (`PropVerdict`, `record_verdict`; absent means Unresolved), filled in production by ticket 01MA5M8VXEHXEYQ8R45PZG4K9H: `grimble-model` `check_model_facts` returns a `PropFacts` (each claim verdict the model checker reached, the flows its kernel rules judged, the boundary-to-flow links, and the claims a code rule also decides), and `vmodel_status::derive_verdicts` folds it with the binding's `CLAIM*` and `FLOW*` findings by entity anchor through `record_verdict`: Holds only when judged Satisfied and, for `never ... uses` (CLAIM004), `bound units_used` (FLOW008) and dependency claims (CLAIM003), the code rule was evaluated; a finding on the anchor makes it Refuted (Unresolved finding: Unresolved); a boundary reads its flow's verdict; a proposition no check reached has no entry and reads Unresolved; an unmet proposition is named in the VMOD004 message; tests `grimble-bind` `proof_joins.rs`, `grimble-model` `proof_joins.rs` | Not built: the states `owed`, `cited`, `passing` and "holder" in output (owner decision 9.1: no rename, no `passing`, because no passing-run source exists); a `passing` verdict (a holding proposition reads `bound`, never `verified`); question (4), whether a holding claim with no recorded run is `cited` or `passing`, is moot until `passing` exists; question (5), which of the holder's own findings turn an Unresolved claim into VMOD004, is answered only as "the requirement is `missing`, as for any unmet evidence" |
| L9 | PARTIAL (tickets 01MA5VEXCR9BQPCNGZMXKKZE1B, 01MA595M7KNSDR49R18) | independent approval A2 (`frob-approval`); `grimble-bind/src/flow_approval.rs`: class `flow`, tier `review`, subject `flow:SUBJECT:VERB:OBJECT`, fingerprint `verb=V;surface=A\|B;labels=X\|Y` read against the base ref, facets compared textually; an unapproved edit is judged as if absent (a new flow does not exist, a widened one keeps its base facets); a row is live on the one review path (`row_meets_review`) and never when the approver is a recorded author; MDL013 `dated-grant` (`may ... until=` is refused, a temporary widening is an `accept` with a `ticket=` exit) and the other dated-exception cases | Not built or not verified: the full price list of section 5 beyond the flow facets and the widened `survives`/`ships with` pricing; the five dated grants of this repository becoming accepts is a clean-up (UNKNOWN whether done); no git repository means the gate is off (logged) |
| L10 | PARTIAL (ticket 01MA7668AFTXSQX5JPG4QAHTQG) | `may ATOM(...)` inside a flow and `only (slot=value)` groups parse and fold; the grant is the subject node's grant tagged with the flow, and a flow judged absent by L9 grants nothing; `grimble-bind/src/flow_grants.rs`: FLOW011 reason `op-against-verb` (a `reads` flow with a state-changing grant, a `writes` flow with only read grants; an atom no registry names is Unresolved), FLOW019 `grant-off-flow` (X2), FLOW020 `offer-outside-surface` (X3) | Built: the node `key "..."` clause (parse, format, fold; FLOW019 matches a slot value against the key, A8; a duplicate key is not yet checked, its other consumers are the `store` slot and CAP008). Still refused `L10` (MDL000 not-built): `may ... via`; SP slice 0 store atoms |
| L11 | DONE | commit 34d27402ed; CLAIM001, CLAIM003, FLOW008 in `grimble-bind/src/budget.rs` | none |
| L12 | BUILT (ticket 01MA79RCS13FD7WCKEPH8YKKX2 for the open half) | `survives` and `survives all but` are parsed, folded, formatted and checked; `bind/outage.rs` judges them (CLAIM001, CLAIM003, FLOW008 reason `outage`), FLOW012 asks a `critical;` goal for its `all but` claim, and `explain outage NODE` lists the rows. `error_facts.rs` reads the facts of a Rust waypoint (`Result<T, E>`, closed `E`) from the code, so a decided variant set can Hold; any other waypoint stays undecided. `claim_approval.rs` prices a widened `all but` list, a shorter plain `survives` list, a changed form and a deleted claim as class `flow`, subject `claim:NAME`, fingerprint `survives=SET;all_but=SET`, on the one path (`grimble approve flows`, `row_live`); an unapproved edit is judged with the base claim | Open: Python and TypeScript error facts (`gob_symbols` has them, bind does not read them), the outcome-map `Conditional` decided by a live approval (an assumed set is still undecided), PLAN041 on the production facts, a retargeted claim subject is not priced, the last claim deleted in a repo with no goal. See design-guarantees.md 6 |
| L13 | PARTIAL (ticket 01MA781YQY7G2FHJ3T72VK0NDP) | `ships with` parses, formats, checks (MDL006 unknown node, MDL009 itself) and folds; `bind/wire.rs`: FLOW014 on a flow whose object is a `store`, `queue`, `cache` or `external` node (reasons `no-contract`, `no-compat`, `persisted-needs-backward`; a non-persisted wire between shipmates is exempt, a persisted one never), FLOW016 as a required Unresolved per pair, FLOW008 reason `ships`; `outage.rs` `merge_shipmates` and the model check treat shipmates as one outage unit; tests `grimble-bind/tests/it/wire.rs`, `outage.rs` | the LK K1 data-class half of wire (a flow between two nodes that own code is `wire (unresolved)` and not judged); the DS D5 config reader beyond the image form (FLOW016 is backed only when both shipmates' `config` clauses select one same Dockerfile, ticket 01MADV44YGJ67HMJPW5BDTXQTQ; compose, Kubernetes workloads and binary targets are not read) and `accept FLOW016 reason=config-opaque`; the `flow` approval class pricing of `ships with` (L9) |
| L14 | PARTIAL (ticket 01MA7BBWXF7HVW4TFX2KZ92V9R) | `gob_symbols::file_signatures` (the first signature facts: the type names of parameters and return, the return shape, the public fields of a declared type; Rust and Python); `bind/sig_index.rs` (declared types by name, owner by file, fail closed) and `bind/flow_sig.rs`: FLOW010 `flow-mediator-leak` over the public surface units of each mediator of an `only via` claim (parameter, return, one level of public fields of a mediator-owned return type); TypeScript and TSX read too (ticket 01MADM91Q2GGCYEGQEXXFBFSVG: `function`, exported arrow `const`, class methods with `private`, `protected` and `#` hidden, `interface` and object `type` members, `Promise<T>` unwrapped for the return shape, `any`, `unknown`, function types and type parameters opaque, the TS built-ins `Promise`, `Array`, `Record` and similar builtin; an unexported unit is not public), FLOW011 reasons `returns-data` and `contract-wrong-side` over the crossing callees of a flow; tests `grimble-bind/tests/it/flow_sig.rs`, rule pages and mdtests | FLOW011 (c) `async-returns-nothing` reads the callee's own `async` keyword (Rust `async fn`, Python `async def`, TypeScript `async`) in place of link facts: a `reads` flow whose crossing callees are all async and return nothing fires, a sync or data-returning callee clears it, an unresolved one is a required Unresolved; a `calls` flow is not checked until LK 3.1 link facts exist (a call that only enqueues is honest there); `gob_symbols::FnSignature.is_async`. Not built: Go, Java, C# and others ( a surface in such a language is a required Unresolved); following a re-export or an `as` alias (a name is resolved by its declaration, so an alias or a type of an external crate is Unresolved); FLOW010 reads the whole public surface of the mediator, not only the units a crossing edge reaches; a bounded generic parameter is Unresolved; overloads list only the first signature and a `.d.ts` or re-exported name is not followed (a name declared in more than one file is Unresolved); Python `TypedDict` functional forms and plain classes without class-level annotations list no fields. Decisions taken: a type name declared in files of different owners is Unresolved; a mediator with no `surface` is a required Unresolved; a Python function with an unannotated parameter or return is Unresolved; the claim's subject A is named in the message only (the check is per mediator) | L13 |
| L15 | PARTIAL (ticket 01MA7EE2T7SXFP40FYB4CKTWQG) | `erases LABEL everywhere within Q;` parses, formats, folds and indexes on the scenario (`PlanNode.erases`); `bind/rest.rs` builds the rest closure (a direction of a flow ends at a `store`, `queue`, `cache` or `external` node; a `declassify` boundary lowers the label) and FLOW013 reasons `no-erasure` (once per model, `Pii`), `no-delete` and `external-unacknowledged`; an owed label to an unresolved end is a required Unresolved; `grimble explain rest LABEL`. Second part: `exempt FLOW013 owner= because=` (in the node or `on` it at top level) is the `held` answer, permanent, named by `explain rest`; `offers retention = Q;` and `offers retention(backup) = Q;` are parsed on a node (other `offers DIM = V` stay refused as `DS`) and compared with the strictest `erases` window of the label: a primary offer within the window is a required Unresolved (`config-opaque`, GUAR003 is DS D5), a `queue` offer past it is `queue-replays`, a backup offer past it is `backup-outlives`, any other offer past it is `no-delete`, and an offer that does not compare is a required Unresolved; a node that is no keeping kind but holds an `fs.write`, `fs` or `log` grant keeps (`unmodelled-sink`). Decisions: an offer within the window is never a pass until config backs it (unknown fails closed); a hold answers every label at its node and also removes the node from the `no-erasure` count; the external `assumed` acknowledgement is still not built (exit is `held` or `accept`). Not built: the answer `expires` as a pass, an external `assumed` acknowledgement, PLAN065, PLAN016 for `erases`; bank row 5 (needs GUAR003) | DS D1; DF 8 item 1; L16 |
| L16 | PARTIAL (ticket 01MACRJ7C10GMSW16V2DVHQGQF) | The `erased` answer for SQL: a `DELETE` or `TRUNCATE` literal in code is a `db.exec` use flagged as a delete (`SqlFacts.deletes`, `Use.delete`, `Output.deletes`); `plan::erase_facts` takes the units a Must-bound impl of a step an erasing scenario uses (directly or through `includes`) surely binds, walks Must calls from them (`Reach::reached`), and a Must delete (owned code, certain receiver) of the table named like the resting node answers that node, so `rest::evaluate` runs after the plan evidence and the FLOW013 finding is dropped (`explain rest` says `erased`). The same delete in an unbound unit answers nothing; an unresolved or May call on the way, or a May, unowned or unseen delete, is a required Unresolved. Not built: non-SQL deletes (object delete, key shred, tombstone with compaction), `store.write(N, op=delete)` and pack `erase` rows (no such atoms exist yet), the `store` slot that binds a table to a node (the cut matches table name to node name), an external `assumed` acknowledgement (`expires` and `held` are built in L15), PLAN065 and PLAN016 | L15, SP slice 0 |
| L17 | PARTIAL (ticket 01MACSR191X642EF234Y9MBBMW) | `bind/skew.rs`: FLOW015 `flow-skew-unsafe` over each direction of a wire flow whose contract has `versioning compat=backward|forward|full`; the live members of the shape (Rust struct, Python class; `gob_symbols::Member`, required unless `Option`, `serde(default)`, a Python default or `Optional`) are diffed against the pin `grimble ack contract/NAME` writes as `[[contract_pin]]` in `grimble.lock`; a required member added breaks `backward`, one removed breaks `forward`, `full` both; a safe change with `versioning current` unmoved is `unversioned`; Unresolved reasons: `no-pin`, `diff-unknown` (a type change, an enum or tuple shape), `fidelity` (any other language), an unreadable lock; tests `grimble-bind/tests/it/skew.rs`, rule page and mdtest. Not built: TypeScript, Go and schema-file shapes (~6ZD3259); narrowing and widening of a member type (only the `Option`/`Optional` wrapper flip, with `required`, is read: ticket 01MACSR191X642EF234Y9MBBMW; every other type change stays `diff-unknown`); the `accept-critical` dual tier for `Pii`/`Secret`, and the window `accept` anchor is not verified end to end; linked (non-wire) data-class flows (LK K1); reader enumeration for persisted flows; signature digests (L20); a dedicated pin verb (pins ride on `grimble ack contract/NAME`); no pin is written when the members are unreadable | L13; ticket ~6ZD3259 |
| L18 | PARTIAL (ticket 01MACVB571YM1F9SA4MYJS39PD) | Built: the `double NAME { unit SEL; stands_for FLOW-or-unit; verified_by SEL for outage; assumed ...; }` item (parse, fold, format, check, `DoubleFacts` in bind); `grimble-bind/src/flow_double.rs` FLOW017 reasons `signature` (a double unit's parameter or return types against the crossing callee of the same name) `shape` (ticket 01MADAV7QCM2WDWPMCRDJ2Z4KK: a fake that declares its own copy of the contract's shape type, taken for `sends` or returned for `returns`, with a member the contract lacks or without a required one; unreadable members are a required Unresolved) and `type-unresolved` (a unit that selects no readable file, or an unreadable type; required Unresolved) and `no-counterpart` (ticket 01MACVB571YM1F9SA4MYJS39PD: the double's units are readable but none has the name of a crossing callee, so nothing was compared; a dynamic fake such as a `MagicMock` factory; required Unresolved) and, for Python and TypeScript, `error-invented` and `error-missing` (tickets 01MADJJ4ZGCEYC1AKH1Y2VMK8F and 01MADQ8QW2MNCXCMG8XHT8776P: the signature facts carry the errors a body raises directly and whether the set is closed; `error-invented` needs a closed real body, `error-missing` needs a fake that raises something and has a closed body, built-in exceptions are ignored, an unknown set is silent; TypeScript reads `throw new X(...)`, where a `throw` of anything else, a `try` or any call opens the set and `Error` with its built-in subclasses is ignored; Rust reads `Err(Kind)`, `Err(E::Kind(..))` and `Err(E { .. })` by the last path segment, ticket 01MADXQHEJQ4AMQBT10SFK80PM: a `?`, a macro or any call but a constructor opens the set). VMOD021 `no-outage-case` (ticket 01MADSSWAK9EBJA8ZYMTM60JEG, `double_outage.rs`): the item-to-double link is explicit, a waypoint item `verified_by SEL for STEP.VARIANT` (VARIANT a target of the waypoint's `=>` map) whose cited test reaches over resolved Must calls a unit the double's `unit` covers; a double with no `for outage` case then fires, and an open reach or a test that reaches no unit of the double is quiet. TypeScript doubles are tested for `signature`, `shape` and both error reasons, and the double's callees skip import edges (a TypeScript import ends at the file, not a unit). Deferred: VMOD021 `fixture-stale` (`double-unverified` does not exist); the recording pin and approval digest; `verified_by ... for sends|returns` (still refused `L18`); `accept ... for sends|returns|outage`; the store-double rules `double-undeclared` and `double-unverified` (EF 6.2); the `double` approval class for `assumed`. | L12, L15; EF slice 6 |
| L19 | PARTIAL (ticket 01MAD0CKDCFCNVZ7PWS0TD864E) | Built: the node clause `config SEL;` (parse, fold, format, check, `Entity.config` in bind); `grimble-bind/src/infra.rs` GUAR005 `infra-graph-mismatch` over SQL `GRANT` rows read by `infra_sql.rs` (gather, judge, emit split), reasons `permits-undeclared`, `verb-wider` (the row writes, every flow only reads; and the reverse, a `writes` flow whose caller has decided rows and none writes), `wildcard` (`PUBLIC` on a node whose trust is not `foreign`; a missing trust fires) and `denies-declared` (only when every row is decided), and the required Unresolved `config-opaque` (a templated or unparsable statement, a privilege with no row meaning, a role that names no node, a `config` selecting no file, a non-SQL file). The grant target is the node that writes `config`; a role is the node named like it. Deferred: `shared-identity` (needs a principal-binding syntax); table and object level rows; Kubernetes NetworkPolicy, IAM, Kafka ACLs and bucket policies; premise `I1` on `explain`; the `config-opaque` accept exit; applicability on `explain` ("permitted graph: not in the repository"). | L5 met; DS D5 |
| L20 | PARTIAL (ticket 01MAD3ZRHRYJNSXF54DKB870B6) | Built: `[[seam_pin]]` in `grimble.lock` (`gob-lock` `SeamPin`, `SeamUnit`), written by `grimble ack flow/NAME` (or the bare flow name) from `Binding.seam_now`; `grimble-bind/src/seam_pin.rs` computes a blake3 digest of each crossing unit's public signature (parameter types, return type, return shape; Rust and Python) from the crossing table; FLOW021 `flow-seam-drift` fires when a pinned unit's digest changed, a crossed unit is not pinned, or a pinned unit is no longer crossed or gone; Unresolved `type-unresolved` (an unreadable type) and `fidelity` (a crossing unit in another language); an unpinned flow is not read (the ack is the opt-in); tests `grimble-bind/tests/it/seam_pin.rs`, rule page and mdtest. A unit turning `async` or back to sync is drift (ticket 01MAD3ZRHRYJNSXF54DKB870B6; the digest text gains ` async` only for an async unit, so existing pins hold). TypeScript seams digest too (ticket 01MADQ8QW2MNCXCMG8XHT8776P: the primitives `number` and `string` are named types so changing one is drift). Deferred: the Contract-facet digests of the ends; per-end ownership and who must ack (the consuming end's owner); TypeScript, Go and other languages; changes inside a named type's body (only the names in the signature are digested); approval-class pricing of the ack; a dedicated pin verb. Built later (ticket 01MADBFVXY62FQ4X6FZS4GHME5): `grimble ack --all` re-pins every recorded pin (never creates one); a pin whose flow is gone from the model is reported by FLOW021 as orphaned and dropped by `grimble ack flow/NAME` or `--all`; the crossing table is built once per bind (`Cx::crossing_table`), shared by outage, FLOW017, FLOW010 and the seam pin. The seam is still computed on every bind of a repository with flows; the 5% bind-time budget of L5 is not measured. | L17; L5 met |

**Keyword removals (N07 remainder), not an L slice:** `namespace` (ticket 01MAN76VDAR02EM75NCR67PVHD) and `when` on a boundary (ticket 01MB96J9FHX1171H98636V9TEN) are refused with MDL000 and free as names; `template`, `dimension`, `decision`, `decides`, `supersedes`, the test-side V-model levels and `verified_by X for PART` are still parsed (ticket 01MAN76VDAR02EM75NCR67PVHD).

**Build brief for L9 and L12: [l9-l12.md](l9-l12.md)** (decisions D1 to D20, fixtures, files, order L9 then L12, owner questions Q1 to Q5).

Next build, in order of unmet prerequisites (L9 and L10 are built in part, see their rows): finish L6 (the `E1` `proven` shortcut; the FLOW010 leg is L14, built for Rust and Python) and give L8 a per-proposition verdict source; then the rest of L9 (the price list) and the L10 `may ... via` form. L12 is built, its approval half rides the class `flow` path. L8's state rename and `passing` are decided against for now (9.1).
