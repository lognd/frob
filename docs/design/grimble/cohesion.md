# Cohesion: flows, use cases, the V-model and capabilities as one language

> **Status:** draft | **Owner:** grimble | **Decisions:** section 12 open | **Audience:** contributor | **Implementation:** planned

One purpose: make the four surfaces of `.grmb` read as one language. They were designed at different times: structure ([flows-v2.md](flows-v2.md), F2), behaviour (the planning layer: [grmb-planning-grammar.md](grmb-planning-grammar.md), [step-properties.md](step-properties.md) SP), proof ([vmodel-v2.md](vmodel-v2.md) V2, [evidence-strength.md](evidence-strength.md) ES) and authority ([capabilities.md](capabilities.md) CAP, [debt-forms.md](debt-forms.md) DF). A proposal; it edits no other page (section 9 and 11 list the edits owed).

**Basis (owner clarification).** The audit reads the language **as it will be after both v2 designs land**: verb flow heads, `sends` / `returns`, `only` / `surface`, `never ... depends on`, `only via`, `bound` budgets (F2); derived obligations, owners, the critical tier, detected kinds, run records, `artifact` / `decision`, the VMOD rules (V2, ES). Today's shipped spellings (`flow A -> B`, `producer`, `consumer`, `noflow`, `vmodel { kind; level; }`) appear only as the "before" side of an example. Where the v2 pages disagree with each other or with CAP or planning, section 9 says which page moves.

Not available when this was written: `design-guarantees.md` does not exist yet, and `flows-v2.md` on disk has no Haiku poll section. Every new spelling below is therefore **unpolled**; slice C0 polls before code changes. Other short names: BD boundaries, LK links, RR reach-rules, IA independent-approval, KR keyword-renames, LA language-audit, DS distributed-stacks.

## 1. Verdict

The four surfaces already share one skeleton and hide it. Each says **who** (a subject) **may or must** do **what** (a verb) to **whom** (an object), **where** (a scope), **proved how** (evidence), and **excused how, until when** (debt). Each is deny-by-default and fails closed. What differs is spelling:

| Concept | Structure (F2) | Behaviour (planning) | Proof (V2, ES) | Authority (CAP) |
|---|---|---|---|---|
| subject | first ref of the head | the actor before the dot | the "owner" of an obligation | the enclosing node (implicit) |
| object | second ref | the next step | the target, the satisfied row | the atom and its slots |
| direction | the verb | `->` (then) | `satisfies`, `realizes` (lower meets higher) | none: the subject uses |
| scope | `only SEL` (object side) | `for VARIANT`, `in node` | `for OBLIGATION`, reach level | `at SEL` (subject side), slots, `via` |
| permit | the `flow` item | an arm in a `closed` set | nothing: promises are derived | `may` |
| prohibit | `never A depends on B`, `noflow` | `non_goal`, `closed` | nothing | `forbid`, `never N uses A`, `ceiling ... forbids` |
| evidence | `verified_by` | `verified_by ... for` | `verified_by`, kinds, runs | none (class B) |
| acknowledgement | approval class `flow` | none | approval of `accept`, `link`, `double` | approval class `grant` |
| excuse and expiry | `accept ... until=` | `sorry` | `sorry`, `accept`, `assumed` | `may ... until=`, `accept atom= at=` |

Three findings carry most of the work: (a) **prepositions drift** (`for`, `at`, `on`, `via`, `only` each mean two or three things, section 2); (b) **the same fact is written twice with no check between the copies** (an impl's node, a store write as both a flow and a grant, a requirement that a claim already proves, section 4); (c) **one lifecycle, four vocabularies**: undeclared, unused, widened, unknown and excused are the same five events on a flow, a grant, a surface and an evidence item, and are named and priced differently (section 5).

## 2. Vocabulary clashes

One spelling with several meanings, or one meaning with several spellings. "Moves" names what changes; nothing is renamed for taste (KR 1), only where two surfaces collide.

| # | Word | Meanings found | Ruling |
|---|---|---|---|
| V1 | `owner` | ES: the entity an obligation hangs off. DF: `owner=ID`, the person who carries a debt. V2: `owner "release_manager";` clause, a responsible role (VMOD009). `owns`: a node's code. Doc headers: the owning product | syntax keeps one meaning: **`owner=` is a person or role**, key form everywhere (V2's clause moves). ES's concept is renamed in prose and in `explain` output to **holder** ("the obligation is held by the scenario") |
| V2 | `bound` | F2 and claims: `bound fan_out api <= 1`. V2 2.3: evidence state `bound`. Planning: "the unit an impl binds" | the keyword keeps the claim. V2's state becomes **`cited`** |
| V3 | `verified` / `verified_by` | the clause cites; the V2 state `verified` means "cited and a passing run is recorded". A `verified_by` line yields state `bound`, not `verified` | V2's state becomes **`passing`**. The clause stays (KR 3) |
| V4 | `planned` | V2 state (a written `sorry`); LANGUAGE.md status column; the planning layer; `*_test_plan` levels | V2's state becomes **`owed`** (the first word of PLAN015 already) |
| V5 | `forbid`, `forbids`, `never`, `noflow`, `non_goal` | five negations. `forbid ATOM` and `never N uses ATOM` state the same proposition with different teeth; `forbid` has no parser (LANGUAGE 3.3) | **one negation: `never`**, as a claim or as a body clause with the subject implied (section 6). `forbid` and `forbids` are deleted before they are built; `noflow` becomes a `never` sentence (decision 1). `non_goal` stays: it is scope, not a prohibition on code |
| V6 | `reads`, `writes` | F2 flow verbs; atom names `fs.read`, `store.write`, `stdio.read`; op values `read`, `write` | kept, and **tied**: a flow verb and the op class of a grant on that flow must agree (section 4, R2) |
| V7 | `uses`, `use`, `depends on`, `needs`, `requires` | `never N uses ATOM`; `use NAME` (include); F2 `depends on` (structure); DS `needs` (a guarantee); goal `requires` (ordering) | `uses` takes atoms only, `depends on` takes nodes only (F2 already refuses `uses` in a flow head). `use` is include only. `needs` / `requires`: DS is open; when it is decided, `needs` must not take a node or an atom |
| V8 | `provides`, `offers`, `surface` | CAP: a unit that is the door to a capability. DS: a guarantee a node gives. F2: the units others may touch | `surface` is units. **`provides` is renamed `offers`** (one word for "this node gives its callers X", capability or guarantee; `provides` read weakly in LA). An `offers ... via S` unit must lie in the node's `surface` (R4) |
| V9 | `realizes`, `satisfies` | both "the lower thing meets the higher"; readers swap them (KR 3) | with V2 2.2 allowing a planning entity as a `satisfies` source they are one relation: **`satisfies` everywhere** (decision 3) |
| V10 | `->` | scenario: then. Boundary: level becomes level. `noflow A -> B`, `reach A -> B`: data between nodes. Shipped flow head: ambiguous (F2 W1) | **an arrow never joins two nodes.** It joins steps (then) and levels (becomes): both are before and after. The two claim forms become sentences (decision 1) |
| V11 | `kind`, `level` | node kind; detected evidence kind; atom slot `kind=`. Trust level; label; V-model level; reach level; log level | not renamed. Prose rule for every page and message: always qualified ("reach level", "evidence kind"), never bare |
| V12 | `system` | planning item; the pseudo-actor in `step system.x`; `system_spec` / `system_design`; reach level `system` | kept: the item and the pseudo-actor are the same thing acting. Levels are ES's |
| V13 | `critical` | ES tier (two kinds of evidence); read blind as "priority" (LA); CC "critical section" | kept (CP 12). One derivation rule across surfaces (section 5, E3) |
| V14 | `external`, `human` | actor class, node kind, approval principal, approval tier | consistent enough: each says "outside the code" or "a person". No change |

## 3. Grammar inconsistencies

| # | Inconsistency | Where | Ruling |
|---|---|---|---|
| G1 | relation spelled four ways: verb (`A calls B`), arrow (`noflow A -> B`), clause pair (`from X; to Y;`), key pair (`unit`, `stands_for`) | F2; claims; `link`; `double` | between **nodes**: always a verb sentence, subject first. Between **units**: `link` keeps `from` / `to` (the mechanism, not the author, fixes direction; F2 already reads a link as a dependency of its `from` end) |
| G2 | `for` has three meanings: an obligation (`verified_by T for idempotent`), a variant set (`impl S for *`), a set of code units (`exempt ATOM at SEL`) | ES 3; planning 11.7; DF 4.1 | **`for` names a part of the item**: an obligation, a variant, an atom, a data direction. Code position is `at`: `exempt ATOM at SEL` |
| G3 | the same narrowing is a clause in a grant and a key in an exception: `may fs.read("x") at "sel"` against `accept CAP001 for fs.read at "sel" ` (CAP 10 itself mixes `atom=` with a clause `at`) | CAP 2, CAP 10, SE 7.2 | **an exception is narrowed in the words of the permission it stands in for**: `accept CAP001 on api for fs.read("x") at "sel" ...`. `atom=` and `at=` keys are deleted |
| G4 | `name=value` is used for slots, for debt keys, and for three one-off clauses: `versioning(scheme=semver, current="1.0.0"`,, `handler, =, "path"`,, `cli, check, =, "path"`, |, CAP, 2); D160; contracts; impls | `name=value` appears in exactly two places: **slots inside parentheses**, and **the trailing debt keys** (`because`, `owner`, `until`, `ticket`, `reason`). `versioning(scheme=semver, current="1.0.0", compat=backward)`; realizations lose the `=`: `handler "path";`, `cli check "path";` |
| G5 | `because` is a key (`because="..."`), a clause (`decision d { because "..."; }`, ES 3) and a suffix (`supersedes X because ...`) | DF; ES 3; V2 2.2 | always the key, last on its line: `decides r_gate_exit because="...";` |
| G6 | scope sits on the subject side in a grant (`at`: the calling symbol) and on the object side in a flow (`only`: the touched units); neither surface has the other | CAP 5.1; F2 5.1 | both words on both surfaces, same meaning (section 6): `at` = where in the subject's code, `only` = which part of the object |
| G7 | `via` takes a unit (grant provider, boundary enforcer), a node (F2 `only via api`) or a negated provider (`except via S`) | CAP 5.3; BD 4; F2 5.3 | one meaning, already true: **every path passes through the operand**. Kept; the operand's type is what the sentence's object is (a unit under an atom, a node under `depends on`, a flow on a scenario hop, R1) |
| G8 | `on` takes an item (`accept RULE on REF`, `assumed "S" on N`), a page (`on page P`), a direction (F2: `on sends`) | SE 7.1; planning; F2 4 | `on` + a model item, always. A data direction is a part: `for sends` (section 9, D2). `on page` stays: a page is an item |
| G9 | expiry is `until=` on a debt line but also on a grant (`may net.connect("*") ... until=2027-06-30`), while a temporary flow is an `accept` | CAP 2; F2 6; DF 4.2 | DF's rule, applied once more: **`until=` is the mark of debt, and only the four debt words carry it** (decision 4) |
| G10 | a classifier after `:` on `node` (trust), `actor` (class), `artifact` (level), `link` (mechanism); a sentence after `:` on `flow`; a clause on `node` (`kind`) | all | kept. Rule for new items: after `:` comes what the item **is**: one class word, or for `flow` its sentence |
| G11 | exceptions inside a prohibition: `forbid X except Y`, `never N uses A except via S`; none on `never depends on` (it has `only via`) | CAP 8; F2 5.3 | `except` belongs to `never`, and `only via M` is defined as `never ... except via M`. The two F2 forms and the CAP form are one production (section 6) |

## 4. Reuse across surfaces

Each row is a fact one surface holds that another restates or ignores. "Teeth" says what fires in each direction, so the reuse is checked and not decorative. Ids are provisional (X1 to X8, allocated at build).

| # | Pair | Today (v2 basis) | Reuse | Teeth, both ways |
|---|---|---|---|---|
| R1 | behaviour, structure | SYS015 infers that a step in X followed by a step in Y needs a flow with data `X ~> Y`; the scenario never names it. SYS016 (a flow no hop exercises) is Warn | the hop **is** an exercise of one flow. With exactly one candidate it is inferred and printed by `explain scenario`; with several the hop names it: `a -> b via FLOW` (the BD 4 rule for `via`: written only when asked) | no flow: SYS015. Several and none named: X1 `hop-flow-ambiguous`. A flow with a data direction no hop exercises: SYS016, raised to Error by the burn-down, Unresolved while a step's node is Unknown |
| R2 | authority, structure | a store write is stated twice: `flow f : api writes ledger` and `may store.write(ledger) at ...`. F2 says such a flow is "earned by a use whose slot names B" but nothing ties the two lines | **a grant whose object is another declared node is written on the flow** (section 6): the subject is the flow's subject, the slot that names the object is filled from the flow, and the op class must fit the verb | a node-level `may` whose slot names a declared node: X2 `grant-off-flow` ("write it in flow F"). `reads` with a write op, `writes` with a read-only grant: FLOW011 gains reason `op-against-verb`. A flow to a codeless node with no grant under it: FLOW006. A slot that does not resolve: Unresolved, never "no node named" |
| R3 | authority, structure | `only` (F2) and slots (CAP) are both "which part of the object". A flow into a store has no units to select, so today its `only` cannot be written and FLOW009 has nothing to ask for | `only` takes **selectors when the object owns code, slot constraints when it does not**: `only (table="accounts")`. One word, one meaning: the allowed part of the object | outside it: SYS014 (code) or CAP001 (slots). Wider than used: FLOW008 slack in both. Missing with no `surface`: FLOW009 in both |
| R4 | authority, structure | `provides C via S` (CAP 5.3) and `surface` are unrelated; `may C via S` in node A with S owned by node B needs no flow | a provider is part of its node's surface; using one is a dependency | `offers ... via S` with S outside `surface`: X3. `may C via S` where S is B's and no flow `A calls B` allows S: SYS013 or SYS014, as for any edge |
| R5 | proof, structure, authority | a requirement that a claim already decides is restated as an artifact with `manual because=` (this repository: `r_herm_1` says "enforced by CAP001"); ES deletes `manual` and leaves the row with no evidence | **any item that can hold an obligation may be a `satisfies` source**: flow, boundary, claim, scenario, impl (V2 2.2 already lifts this for planning entities). The requirement takes the state of what satisfies it | a requirement satisfied only by a refuted or Unresolved claim is VMOD004; a `satisfies` to a row at the wrong level is VMOD008, with the item's level from ES 2.1's table |
| R6 | behaviour, structure | `impl S for * { in node gob; handler "crates/gob-check/..."; }`: the node is derivable from `owns`, written anyway, and checked for agreement (PLAN009) | derive it. `in node` is written only where nothing is bound (an actor that is a node, a codeless impl) | written and derivable: the PLAN065 treatment ("unneeded"). Not written and the bound units have two owners: Unknown, as today |
| R7 | proof, all | ES makes every `never` and `noflow` claim derived-critical; F2 adds `never depends on` and `only via` "like `never`" | one rule: **a sentence that begins `never`, or holds `only via`, is derived critical**, on every surface, including the body-clause form of V5 | a `never` proven by certificate (F2 `E1`, CLAIM004) owes nothing; without it, two kinds (ES 5) |
| R8 | all | undeclared, unused, widened, unknown, excused are named per surface | one lifecycle table (section 5) | - |
| R9 | proof, behaviour | an actor's class and a node's trust are unrelated; the first step of an `external` or `human` actor enters a node with no statement of what trust it arrives with | no new syntax: an actor step whose impl is an in port of a node above `foreign` is a flow end that BD already requires a boundary for, once the actor has `in node` or the port is public | reported by BD's FLOW002 as today; this page only asks that `explain scenario` print the boundary crossed beside the hop |

## 5. One set of concepts

**Sentence.** Subject, verb, object. The subject is written first, or is the enclosing item. The subject is always the side that acts and depends (F2's rule, extended to `uses`, `satisfies` and step hops).

**Scope.** Four words, one job each: `at` (where in the subject's code), `only` (which part of the object), `via` (what every path passes through), `for` (which part of the model item: an obligation, a variant, an atom, a direction).

**Permission lifecycle.** A flow, a grant, a surface operand and a declared `link` are all permissions. One table replaces four:

| Event | Flow (F2) | Grant (CAP) | Rule for all |
|---|---|---|---|
| used, not permitted | SYS013, SYS014 | CAP001 | Error |
| permitted, not used | FLOW006, FLOW008 | CAP002 | Error after the burn-down; Unresolved while an unknown could be the use |
| widened | approval class `flow` | approval class `grant` | a live independent approval; unapproved is judged as absent |
| narrowed, removed | free | free | free |
| undecided | SYS013 Unresolved, required | CAP008 | never clean; counted as a use that could go anywhere for every negative conclusion |
| contradicts a `never` | CLAIM001 | MDL: the grant does not load (CAP 7, ceilings) | the permission never wins |

**Evidence.** E1: one clause, `verified_by SEL [for PART]`, on every item (already true). E2: kind, level and strength are never written (ES). E3: critical is derived by R7 and raised by a written `critical;`, never lowered. E4: the holder (V1) of an obligation is the item whose body the promise is written in.

**Acknowledgement.** Independent approval (IA) at a tier, never the author. The classes `flow` and `grant` are one concept at two prices today (section 9, D8).

**Debt and expiry.** DF's four words on every surface, one shape (section 6), `until=` only there (G9), and no debt word ever makes a `never` hold or an evidence item count (F2 6, EF 3).

## 6. Unified grammar skeleton

```
item      = doc KIND name [ ":" ( class | sentence ) ] ( ";" | "{" { clause } "}" ) ;
sentence  = subject VERB object ;                              (* flow head *)
clause    = permit | prohibit | evidence | debt | fact ;

permit    = "may" atomref scope keys ";"                       (* in a node or policy: subject is the node;
                                                                  in a flow: subject and object are the flow's *)
prohibit  = "never" [ subject ] VERB object [ "except" carve ] scope keys ";"
          | subject VERB object "only" "via" ref { "," ref } ";"      (* = never ... except via *)
carve     = atomref | "via" ref ;
scope     = [ "at" selector ] [ "only" part { "," part } ] [ "via" ref ] ;
part      = selector | "(" slot "=" value { "," slot "=" value } ")" ;
atomref   = ATOM [ "(" [ value | slot "=" value ] { "," ... } ")" ] ;

evidence  = "verified_by" ( selector | "sorry" ) [ "for" part_name ] keys ";" | "critical" ";" ;
debt      = ( "accept" | "exempt" ) RULE [ "on" ref ] [ "for" part_name | atomref ] [ "at" selector ] keys ";"
          | "assumed" [ string [ "on" ref ] ] keys ";" ;
keys      = { ( "because" | "owner" | "until" | "ticket" | "reason" ) "=" value } ;     (* always last *)
```

| VERB | Subject | Object | Surface |
|---|---|---|---|
| `calls`, `reads`, `writes` | node | node | flow head |
| `uses` | node or selector | atomref list | `never` |
| `depends on` | node | node | `never`, `only via` |
| `flows to` | node | node | `never`, and positive (replaces `reach`; decision 1) |
| `satisfies` | any item that holds an obligation | goal, artifact | clause, and scenario header |
| `decides` | decision | artifact | clause |

A `never` written as a body clause of a node, policy or ceiling has the enclosing item as its subject: `never uses process.spawn;`. It is the same proposition as the claim form, with the same verdicts (CAP 8.2) and the same tier (R7), and a grant it contradicts does not load.

## 7. Reserved words

Only the words that cross surfaces. Surfaces: **S** structure, **B** behaviour, **P** proof, **A** authority, **D** debt. "Teeth" follows LA R3: what fires when the word claims too little, and when it claims too much.

| Word | Meaning | Surfaces | Too little (the code exceeds it) | Too much (nothing needs it) |
|---|---|---|---|---|
| `calls` `reads` `writes` | the subject depends on the object; data moves as the verb says | S, A | SYS013 `undeclared` / `against-direction`; FLOW011 | FLOW006; SYS016 |
| `sends` `returns` | the label of one data direction | S, P | FLOW001, FLOW002 per direction | MDL009 on the direction the verb lacks |
| `may` | the subject is permitted the atom | A, S (in a flow) | CAP001 | CAP002; X2 when it belongs on a flow |
| `never` | the sentence is false of code and model, always | S, A, P | CLAIM001, CLAIM004 | none: a `never` cannot be too strong, only unproven (CLAIM003, required) |
| `except` | a carve-out of a `never` | S, A | the use outside it refutes the `never` | X4 `carve-unused`: no use needs the carve-out |
| `at` | where in the subject's code | A, S, D | CAP001, SYS013 at the site outside it | slack (FLOW008, CAP002); MDL008 when it matches nothing owned |
| `only` | which part of the object | S, A | SYS014; CAP001 on a slot | FLOW008; FLOW009 when absent with no `surface` |
| `via` | every path passes through the operand | S, B, A, BD | CLAIM001 (a path around), FLOW010 (a leak), FLOW004 (bypass) | `vacuous`: no path at all, write `never` |
| `for` | which part of the item | P, B, D | PLAN006 / VMOD021 for the part left without evidence | VMOD006 when the part does not exist |
| `on` | which model item a line is about | D, BD | MDL006 | CAP009 `cap-accept-unused` |
| `surface` | the units a node offers to its callers | S, A | SYS014 | none: an unused offered API is legal (F2) |
| `offers` | a capability (or guarantee) the node gives through a unit | A, S | effect inside S judged on S's owner; X3 outside `surface` | CAP002-style: no caller uses the provider |
| `satisfies` | the lower item meets the higher | P, B, S, A | VMOD001, VMOD004 on the higher row | VMOD002, VMOD008 |
| `verified_by` | cites evidence for the holder | all | PLAN005, PLAN006, VMOD004, VMOD021 | VMOD006, VMOD014 |
| `critical` | two distinct kinds of evidence | P, S, B | PM051, VMOD021 | none: it only raises |
| `bound` | a budget on a measured quantity | S, B | CLAIM001 | FLOW008 `budget` slack |
| `accept` | a true finding stands until a date | D | the finding outside its `for` / `at` is live | CAP009; EXC016 on an Unresolved without `reason=` |
| `exempt` | a rule or atom does not apply, permanently | D | CAP004 when the atom is observed | CAP009 |
| `assumed` | a fact outside the tool's view | D, P | VMOD023 stale or unapproved | VMOD022 under critical |
| `sorry` | owed, not written | D, B, P | Error at release; taints | gone when the thing is supplied |
| `because` `owner` `until` `ticket` `reason` | the debt keys | D | MDL013 when a required key is missing | MDL013 when `until` is on a non-debt line (G9) |

Words that stay local and need no change: `node`, `owns`, `clearance`, `contract`, `actor`, `goal`, `step`, `scenario`, `impl`, `artifact`, `decision`, `link`, `double`, the step facts, the fault-policy words.

## 8. Renames and regroups, on this repository's models

"Before" is the shipped text; "after" is F2, V2 and ES plus this page. No aliases: an old spelling is MDL000 with a fix line (KR 1).

| # | File | Before | After | Source |
|---|---|---|---|---|
| 1 | `design/model.grmb` | `flow grimble_to_frob : grimble -> frob { producer "..."; consumer "..."; contract sibling_document; label Internal; }` | `flow frob_hosts_grimble : frob calls grimble { sends Internal; returns Internal contract sibling_document; only "crates/grimble/src/lib.rs::*", "crates/grimble-check/src/lib.rs::*"; }` | F2 3.2 |
| 2 | `design/usecases/constraints.grmb` | `noflow frob -> grimble; proof L2;` | `never grimble depends on frob;` | F2 3.2, ES 8 |
| 3 | same | `claim frob_hosts_grimble { reach grimble -> frob; proof L1; }` | `claim frob_hosts_grimble { grimble flows to frob; }` | V10, decision 1 |
| 4 | `design/model.grmb` | `may net.connect("*") because="...hosts are not statically resolvable yet" until=2027-03-31;` (node `repo_support`) | `accept CAP008 on repo_support for net.connect at SITES reason=arg-unresolved owner=lognd until=2027-03-31 because="...";` It was never a permanent permission; it is a vouched unknown (DF 4.4), and must now name its sites (SITES is whatever the first run lists; not known to this page) | G9, decision 4 |
| 5 | `design/caps/frob.grmb` | `may process.spawn at "crates/{frob,frob-check,...}/src/**" because="... the sibling and type-fact checkers frob check hosts (sibling/spawn.rs:218) ...";` | the node keeps the grant for `git`, `gh`, `cargo` and the pager; the sibling part moves: `flow frob_hosts_grimble : frob calls grimble { ...; may process.spawn at "crates/frob-check/src/sibling/spawn.rs"; }`, and the same line in `frob_hosts_crunk` | R2 |
| 6 | `design/usecases/flows.grmb` | `impl system.runs_check_pipeline for * { in node gob; handler "crates/gob-check/src/pipeline.rs"; verified_by "..."; }` (17 impls, 17 `in node` lines) | `impl system.runs_check_pipeline for * { handler "crates/gob-check/src/pipeline.rs"; verified_by "..."; }` | R6, G4 |
| 7 | same | `scenario frob_hosts_the_grimble_document satisfies ci.check_across_nodes { ... }` | `scenario frob_hosts_the_grimble_document satisfies ci.check_across_nodes { ... }` | V9, decision 3 |
| 8 | `design/requirements.grmb` | `vmodel r_herm_1 { kind artifact; level requirement_spec; ref "...#r-herm-1"; manual because="enforced by CAP001 over design/model.grmb: ..."; satisfies need_trust; }` | `artifact r_herm_1 : requirement_spec { ref "...#r-herm-1"; satisfies need_trust; }` and, in `model.grmb`, `claim grimble_has_no_network { never grimble uses net, process; satisfies r_herm_1; }`. The row's state is now the claim's verdict | R5, ES 3 |
| 9 | `design/model.grmb` | `versioning(scheme=semver, current="1.0.0", compat=backward);` | `versioning(scheme=semver, current="1.0.0", compat=backward);` | G4 |
| 10 | any policy (CAP 7's example; none in this repository yet) | `forbid stdio.write except via "src/log/**";` and `ceiling foreign forbids process.spawn;` | `never uses stdio.write except via "src/log/**";` and `ceiling foreign { never uses process.spawn; }` | V5 |
| 11 | CAP 5.3 example | `provides fs.write("data/**") via "src/store/fs.rs::Store.put";` | `offers fs.write("data/**") via "src/store/fs.rs::Store.put";` | V8 |
| 12 | CAP 10 example | `accept CAP001 on api for fs.read at "src/api/legacy.rs::load_cfg" owner=lognd until=... because="...";` | `accept CAP001 on api for fs.read at "src/api/legacy.rs::load_cfg" owner=lognd until=... because="...";` | G3 |
| 13 | DF 4.1, templates | `exempt ATOM at SEL because="...";` | `exempt ATOM at SEL because="...";` | G2 |
| 14 | V2 7 example | `owner "release_manager";` | `owner=release_manager` as a key on the item's closing line or on its `satisfies` clause | V1 |
| 15 | reports (`grimble status --vmodel`) | states `missing < stub < planned < stale < bound < verified` | `missing < stub < owed < stale < cited < passing` | V2, V3, V4 |

Row 8 widens the claim to `process` because R-HERM-1 says "starts no process"; the first run will show whether grimble's own `may process.spawn` grants (the pager, `gob_check::run`) refute it. If they do, the requirement text or the code is wrong today and nothing says so: that is the point of the row.

## 9. Where the v2 designs disagree

| # | Disagreement | Which moves | Default |
|---|---|---|---|
| D1 | ES 2.1 and RR 2 define a flow's evidence target as "producer and consumer units"; F2 deletes both words | ES and RR | F2 7: the counting path traverses a crossing edge (already listed as owed in F2 9) |
| D2 | BD's head is `boundary N endorse FLOW : A -> B` on one-label flows; F2 gives a `calls` flow two data directions and proposes `on sends` | BD, and F2's spelling | `boundary N endorse FLOW for sends : A -> B` (G8: a direction is a part). Written only when both directions fit the pair; BD's ports are found from the crossing |
| D3 | ES 4's automatic static item for `noflow` reads one direction of code edges; F2 5.3 (the decided ruling) says an edge in either direction defeats it | ES | F2 |
| D4 | V2 keeps the `vmodel { kind; level; }` syntax "exactly as is"; ES replaces it with `artifact` and `decision` (owner-decided) | V2's examples and section 7 | ES |
| D5 | V2's state names collide with F2's `bound`, with `verified_by` and with "planned" (V2, V3, V4) | V2 | `cited`, `passing`, `owed` (decision 5) |
| D6 | "owner" is an entity in ES and a person in DF, V2 and F2's `accept` | ES prose and `explain` output | "holder" (V1) |
| D7 | F2 FLOW006 (no code edge needs the flow) is Error; SYS016 (no step exercises it) is Warn and is F2's fallback for codeless objects | grmb-rules 16.3 | SYS016 is the behaviour half of "earned": Error by the burn-down; for a codeless object, FLOW006 needs a grant under the flow (R2) and SYS016 a hop |
| D8 | widening a flow is `review` (F2); widening a grant is `dual`, and `human` for any grant on a `trusted` node (IA 4) | IA 11 item 1 (open there) | price by breadth, not by surface: `review` for a narrowed-to-site permission, `dual` for a node-wide one, `human` for `process.spawn`, `eval` and an open host. A grant written on a flow (R2) takes the higher of the two classes |
| D9 | "test code is different" is said three ways: a `kind test` node (F2 4), a `test_scaffolding` policy pulled in by `use` (this repository's caps), `profile=test` (CAP 11) | CAP 11 and the caps files | the `kind test` node is the carrier, after F2's W7 re-owning; its grants are written on it once; `profile=` remains for run-time environments only (decision 6) |
| D10 | F2 keeps `critical` as a flow clause and derives it from `Pii` / `Secret` labels; ES derives it for every `never` and `noflow`; SP by need | none | consistent once R7 is the stated rule; ES 5's table gains F2's two claim forms and the body-clause `never` |

## 10. Worked example: frob hosts grimble, in four surfaces

The behaviour: CI asks `frob check` for the design stage; frob starts the grimble sibling, grimble emits its document, frob merges it. All names are this repository's; the grant's site is from `design/caps/frob.grmb`.

```
// structure
/// frob check hosts grimble: it starts the sibling and reads its document.
flow frob_hosts_grimble : frob calls grimble {
  sends Internal;
  returns Internal contract sibling_document;
  only "crates/grimble/src/lib.rs::*", "crates/grimble-check/src/lib.rs::*";
  may process.spawn at "crates/frob-check/src/sibling/spawn.rs";   // authority, on the edge
  verified_by "crates/frob/tests/siblings/web_conformance.rs::grimble_check_binds_the_tsx_components_and_reports_the_web_languages_it_read";
}

// structure, authority, proof
/// grimble must stay usable alone, and must stay hermetic.
claim grimble_does_not_need_frob { never grimble depends on frob; }
claim grimble_has_no_network     { never grimble uses net, process; satisfies r_herm_1; }
artifact r_herm_1 : requirement_spec { ref "docs/design/grimble/system-requirements.md#r-herm-1"; satisfies need_trust; }

scenario frob_hosts_the_grimble_document satisfies ci.check_across_nodes {   // behaviour
  ci.requests_grimble_document -> system.emits_grimble_document -> system.merges_sibling_documents -> end ok;
  verified_by "crates/frob/tests/siblings/web_conformance.rs::grimble_check_binds_the_tsx_components_and_reports_the_web_languages_it_read";
}
impl system.emits_grimble_document   for * { handler "crates/grimble/src/lib.rs"; }
impl system.merges_sibling_documents for * { handler "crates/frob-check/src/sibling/spawn.rs"; }
```

Read aloud, top to bottom: frob calls grimble, may spawn it from one file, touches only two facades, and gets an Internal sibling document back; grimble never depends on frob and never uses the network; that last fact satisfies R-HERM-1; and the scenario in which CI asks for the document runs a grimble step and then a frob step. One subject-verb-object order throughout, one `never`, one `satisfies`, one `verified_by`. What the tool derives and prints rather than asks for: the node of each impl (from `owns`), the flow the last hop exercises (the only flow with data `grimble ~> frob`), the holder and level of each obligation, and which obligations are critical (the two `never` claims).

| A change | Fires | Surface that catches it |
|---|---|---|
| `spawn.rs` calls `grimble_bind::eval::bind_all` directly | SYS014 with the route line | structure |
| a second file in frob-check spawns the sibling | CAP001 at that site: the flow's grant is `at` one file | authority |
| grimble imports a `frob-ledger` type | SYS013 `against-direction`; `grimble_does_not_need_frob` refuted | structure |
| grimble adds an HTTP client | CAP001; `grimble_has_no_network` refuted; `r_herm_1` drops to VMOD004 | authority, proof |
| the merge step is deleted from the scenario | SYS016: no hop exercises `returns` of `frob_hosts_grimble` | behaviour |
| the spawn is replaced by an in-process call | CAP002: the flow's grant is unused; remove the line | authority |
| the cited test is skipped | derived `sorry` on the flow and the scenario; `owed` at release | proof |
| an agent parks the SYS014 with `accept SYS014 on frob_hosts_grimble at "crates/frob-check/src/sibling/spawn.rs" owner=... until=... because="..."` | inert until independently approved; never makes a `never` hold | debt |
| the spawned program name is computed at run time | CAP008 Unresolved, required; `grimble_has_no_network` unaffected, FLOW006 for the grant's use Unresolved | fail-closed |

## 11. Fail-closed, restated for the joins

Nothing here relaxes a v2 rule. The joins add these, all "never clean":

| Join | Unknown case | Verdict |
|---|---|---|
| R1 hop to flow | a step's node is Unknown, or several flows fit and none is named | SYS015 Unresolved (as today); X1 Error. Never "the first flow" |
| R2 grant on flow | the slot that should name the object does not extract | CAP008; the flow's FLOW006 is Unresolved, not "earned" |
| R3 slot `only` | the use's slot is `unknown` | Unresolved for SYS014 / CAP001 and it blocks slack (FLOW008) for that operand |
| R5 `satisfies` from a claim | the claim is Unresolved | the requirement is VMOD004; an Unresolved claim never lifts a row |
| R6 derived node | bound units have two owners, or a May owner | Unknown, and every rule that reads the node is Unresolved (as PLAN009 today) |
| V5 body-clause `never` | a use is undecided | CLAIM003, required: stricter than `forbid`, which judged only decided direct uses |
| G9 dated permission | an old `may ... until=` | MDL013 with the `accept` text printed; the grant does not load |
| debt | an `accept` standing in for a permission | takes the approval tier of the permission it replaces, never a cheaper one (D8) |

## 12. Slices and owner decisions

| # | Slice | Where | Size | Acceptance |
|---|---|---|---|---|
| C0 | **Poll** the unpolled spellings blind and reverse, five samples each: body-clause `never uses`, `A flows to B`, `only (slot=...)`, `may` inside a flow, `offers`, `for sends`, `at` on `exempt`, the states `cited` / `owed` / `passing` | docs only | S | each word has a recorded result in LANGUAGE.md; a failed word returns here before it is built |
| C1 | **Shape pass** (no semantics): G2 to G5, G8; rows 6, 9, 12, 13, 14 of section 8; MDL000 fix lines; fmt | grimble-model parse, fmt; `.grmb` files | M | corpus and repository models load; each old shape prints its fix line (snapshot) |
| C2 | **One negation**: delete `forbid` / `forbids` from the design and the contextual word list; `never` as a body clause; `flows to`; one `except` production; R7 | grimble-model `claim.rs`, CAP pages | M | rows 2, 3, 10; a grant contradicting a `never` does not load; lands with F2 slice F4 |
| C3 | **Derive, do not write**: R6 (`in node`), R1 (hop to flow, X1, SYS016 as Error) | grimble-bind `behaviour.rs`, `plan.rs` | S | `flows.grmb` loses 17 lines and reports the same nodes; a two-flow fixture demands `via` |
| C4 | **Grants on flows**: R2, R3, R4 (`may` in a flow body, slot `only`, X2, X3, FLOW011 `flow-data-against-verb` (reason `op-against-verb`)); `provides` to `offers` | grimble-model, grimble-bind `caps.rs`, `edges.rs` | M | section 10's table rows 2, 6, 9; needs F2 slice F3 and SP slice 0 (store atoms) |
| C5 | **Proof joins**: R5 (`satisfies` from flow, claim, boundary), `realizes` to `satisfies`, state names, "holder" in output | grimble-model kernel, `status --vmodel` | S | row 8: `r_herm_1` reads the claim's verdict; with ES's `artifact` slice |
| C6 | **Debt as the only dated form**: G9, row 4; tier rule D8 | grimble-model `check.rs`, grimble-bind `grant_ack.rs` | S | the five dated grants of this repository become accepts with sites; an accept for a permission is never cheaper than the grant |

Order: C0 first. C1 can land alone. C2 with F2's F4; C4 after F3; C5 with ES's artifact slice; C3 and C6 any time after C1. Pages owed an edit when a slice lands: LANGUAGE.md (sections 2, 3, 4, 7, 9), CAP 2, 5.3, 7, 8, 10, F2 3.1, 4, 5.3, 9, BD 1, ES 2.1, 3, 5, V2 2.3, 7, DF 4.1, grmb-planning-grammar 11.6, 11.7, KR 3.

**Owner decisions.** Only what changes the language's feel or its price; every other ruling above is taken as stated unless overturned.

1. **Arrows between nodes disappear.** A: `noflow A -> B` becomes `never A flows to B`, `reach A -> B` becomes `A flows to B` (recommended: one negation, and the arrow keeps the single meaning before and after). B: keep `noflow` and `reach` as F2 does (KR 3 found `noflow` read correctly); cost: the data relation is the only one still spelled with an arrow.
2. **`forbid` is `never`.** A: delete `forbid` and `forbids` before they are built; `never uses ATOM` as a body clause, critical by derivation, undecided uses required (recommended). B: keep `forbid` as the cheap per-use form and `never` as the proven form; cost: two words for one sentence and a reader must learn which one is checked transitively.
3. **One "meets" verb.** A: `satisfies` for scenarios too, `realizes` deleted (recommended; reverses KR 3's "both kept"). B: keep both with the MDL000 hint.
4. **Dates only on debt.** A: `may ... until=` is refused; a temporary widening is an `accept` at the tier of the grant it replaces (recommended). B: keep dated grants and add `until=` to flows for symmetry; cost: a permission that silently stops being one, on two surfaces instead of one.
5. **Evidence state names**: `owed`, `cited`, `passing` (recommended), or keep `planned`, `bound`, `verified` and accept the three collisions.
6. **Grants that name another node live on the flow** (R2), and **test code is a `kind test` node** rather than a policy (D9). A: both (recommended; each removes a fact written twice). B: R2 only. C: neither; then X2 is not built and FLOW006 for codeless objects rests on SYS016 alone.
7. **How a slot value names a node** (R2 needs it for stores, hosts and spawned programs). A: by the node's name, or by a `key "..."` clause on the node, reusing LK's word (recommended). B: by name only; cost: a node must be named after its queue topic or binary.
8. **One price list for permissions** (D8): by breadth across flows and grants (recommended), or per surface as IA 4 has it now.
