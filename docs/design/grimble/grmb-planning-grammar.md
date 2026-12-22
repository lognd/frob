# The .grmb planning layer: grammar and entities

> **Status:** draft | **Owner:** grimble | **Decisions:** D6, D58, D65, D70-D74, D77, D124-D133, D139-D207 | **Audience:** rule author | **Implementation:** implemented

One purpose: the grammar and entities of the planning layer. Normative; semantics are in planning-semantics.md.

Split from [grmb-spec.md](grmb-spec.md) (ticket 01M962VX1CWZTAKRDFXDBDATY2); the section numbers are unchanged, so a citation of "grmb-spec.md N" names the section below. Other sections: see the [index in grmb-spec.md](grmb-spec.md#contents).

## 11. Planning layer: grammar and entities

Part II: the planning layer (sections 11-19). Part I (sections 1-10) is the
architecture layer; sections 20-21 are the model overview.

The planning layer adds seven entity kinds to the eight of section 4:
`system`, `actor`, `goal`, `step`, `scenario`, `impl`, `page`. All live in
the one namespace of 5.1; anchors are `kind/full-name` (5.5):
`goal/web_app.customer.place_order`. It is ADDITIVE to major 2 (3.4):
every text that was valid before keeps its meaning, because its words are
contextual (2.6) and its tokens were lexical errors before (2.2). Cycle 1
respelled several planning forms (D150-D165); every spelling the shipped
P1 parser reads keeps its meaning through major 2 with MDL012 (the bridge
list of 11.1 and 3.4, D168).

### 11.1 Grammar (EBNF)

The one grammar of the planning layer, over the tokens of 2.2; `name`,
`ref`, `qname`, `string`, `number`, `quantity`, `date` and `selector` are
those of 2.2, 2.7 and 6.1; `common`, `alias_etc`, `attr_cl` and `item`
are the productions of 4.10, which this grammar extends; a `///` doc
comment may precede any item.

```
item        = ... | plan_item ;                     (* the item of 4.10, which already names plan_item *)
plan_item   = system | actor | goal | step | scenario | impl | page | top_never ;
top_never   = "never" ref "uses" ref { "," ref } ";" ;   (* an actor, then steps; an actor that resolves to none is MDL006 *)
body(C)     = "{" { C } "}" | sorry ";" ;           (* a planning body or a hole, 15.3 *)

system      = "system" ( ref ";" | name "{" { sys_member } "}" ) ;   (* marker or declaration, 11.2 *)
sys_member  = ( item - use ) | on_fault | "non_goal" name ";" | alias_etc
            | verified_by ;                         (* bridged: ignored with MDL012, 11.1; no `use`, D181 *)

actor       = "actor" name ":" ident ( ";" | "{" { actor_cl } "}" ) ;
actor_cl    = "in" "node" ref ";" | "never" "uses" ref { "," ref } ";"
            | "channel" name { "," name } ";" | alias_etc ;   (* channel: the realization kinds this actor may use, PLAN074 *)

goal        = "goal" ref "{" { variant | group | attr_cl } "}" ;   (* attr_cl: the `attr` clause of 4 *)
group       = "one_of" [ "exclusive" ] "{" { variant } "}" ;
variant     = name [ "requires" ref { "," ref } ] ( ";" | "{" { common | critical | bound_g | survives } "}" ) ;
bound_g     = "bound" metric "<=" quantity ";" ;    (* metric: age, rate, latency or size; checked on every scenario that satisfies the goal *)
survives    = "survives" ref { "," ref } ";" ;

step        = "step" step_name [ ":" outcome_set ] { step_fact } ( ";" | "{" { alias_etc } "}" )
            | "step" owner "{" { name [ ":" outcome_set ] { step_fact } ( ";" | "{" { impl_cl | arm_line | in_scenario } "}" ) } "}" ;   (* grouped form: each member is the step OWNER.name *)
arm_line    = ( name | "idempotent" ) "verified_by" selector { "," selector } ";"
            | ( name | "idempotent" ) "{" { verified_by } "}" ;   (* evidence for one outcome arm, written once on the step *)
in_scenario = "in" "scenario" ref "{" { impl_cl } "}" ;       (* an override for one scenario *)
step_name   = owner "." name ;
owner       = "system" | ref ;                      (* ref resolves to an actor *)
outcome_set = [ "closed" | "open" ] "{" outcome_v { "," outcome_v } [ "," ] "}" ;
outcome_v   = name [ "(" ref ")" ] ;                (* ref resolves to a contract *)
step_fact   = "idempotent" ;

scenario    = "scenario" name [ "satisfies" ref { "," ref } ] [ fails ] body(sc_member) ;
fails       = "fails" "with" "{" name { "," name } [ "," ] "}" ;
sc_member   = chain_stmt | handle | on_fault | critical | common ;
chain_stmt  = chain ( ";" | (* nothing when the chain ends with "}" *) ) ;
chain       = { elem [ "via" ref ] link } tail ;   (* via FLOW after a hop adds that flow's declared delay to a latency bound; no such flow is MDL006; the hop exercises that flow for SYS015/SYS016, and several carrying flows with no via is SYS017 *)
link        = "->" | "-!>" ;
elem        = step_ref | "include" ref | sorry ;
step_ref    = [ "::" ] [ "system" "." ] qname ;     (* resolves to a step *)
tail        = elem "=>" arms | terminal ;
terminal    = ( "end" "ok" | "end" "err" "(" name ")" ) [ "verified_by" selector { "," selector } ] | repeat | sorry ;   (* terminal evidence: no `;` of its own, the chain's ends it *)
repeat      = "retry" [ step_ref ] [ "max" number ] [ "within" quantity ] [ "else" chain ] ;   (* max required: MDL027 *)
arms        = "{" { arm } "}" ;
arm         = pattern "=>" chain_stmt ;
pattern     = "_" | "unknown" | name | pair ;     (* a variant, or a step-qualified variant *)
pair        = step_ref "." name ;                (* the LAST segment of a dotted pattern is the variant, the rest the step_ref *)
handle      = "handle" arms ;

impl        = "impl" step_ref [ "for" ( ref | "*" ) ] body(impl_cl) ;   (* without `for` the impl serves every scenario; `for` is read for one release *)
impl_cl     = realization | "on" "page" ref ";" | "in" "node" ref ";"
            | "chain" "{" { waypoint } "}" | critical | common ;
realization = ident [ name ] "=" ( selector | route ) ";" ;   (* the kind decides: route/topic take a name, 14.1 *)
waypoint    = ident [ name ] "=" ( selector | route ) ( ";" | "{" { wp_cl } "}" ) ;
route       = string ;                              (* a name, not a selector: "METHOD /path" for route, a channel for topic *)
wp_cl       = source { "," source } "=>" name ";" | verified_by ;
source      = ident | number | "_" ;                (* error type, status, or the rest *)

page        = "page" name ( ";" | body(page_cl) ) ;
page_cl     = "entry" ";" | "from" ref { "," ref } ";" | realization | critical | common ;
critical    = "critical" ";" ;                      (* the owner's obligations need two kinds of evidence: evidence-strength.md 5 *)

on_fault    = "on_fault" policy ( ";" | "{" { verified_by } "}" ) ;
policy      = "propagate" | "terminate"
            | ( "retry" | "restart" ) [ "max" number ] [ "within" quantity ] [ "else" policy ] ;   (* max and else required: AMB003 *)
verified_by = "verified_by" ( selector [ "for" ( pair | "idempotent" ) ] | "manual" "because" "=" string ) ";" ;
sorry       = "sorry" { debt_key } ;                (* the debt key set of section 7 *)
debt_key    = ( "because" | "ticket" ) "=" string | "until" "=" date | "owner" "=" ident ;
```

Notes on the productions.

- A clause of an `impl` or `page` body that starts with an identifier
  which is not a planning word is a realization clause. Because `chain` is
  a planning word and no realization kind may equal one (2.6), `chain {`
  is never a realization.
- `ok` is a name in `outcome_v` and `pattern`; it is the distinguished
  success variant. A step without `: outcome_set` has outcome `{ ok }`.
- `->` and `-!>` appear only between chain elements; `=>` only after a
  matched element, after an arm pattern and in an outcome-map entry (2.2).
- `retry` without `max` is parsed (so the message is specific) and
  reported MDL027, not MDL000. There is no placeholder token: a retry
  target defaults to the matched element (12.5, D154).
- Two-word spellings: an underscore joins the parts of ONE keyword
  (`verified_by`, `one_of`, `non_goal`, `renamed_from`); a space separates
  a PHRASE of keywords each of which keeps its meaning (`fails with`,
  `in node`, `on page`, `part of`, `end ok`) (D161).
- THE BRIDGE (D168). The closed list of major-2 spellings that keep their
  meaning through major 2, each reported MDL012 (Warn) naming the
  replacement; it is exactly what the shipped parsers read before cycle 1:
  `include "path"` for `use` (3.2); `evidence tests SEL;` and `evidence ref
  "S";` on a claim and the test vmodel of 4.5 for `verified_by` (8.3);
  `review=` for `until=` (7); `step S -> { .. }` for `step S : { .. }`;
  arm `p -> c` for `p => c`; `title "t";` for a `///` line; `requires page
  P;` for `on page P;`; actor `node N;` for `in node N;`; `verified_by` on
  a `system` (the clause is ignored, a system has no status, 12.8); `goal P
  as K { }` for `goal P { attr dimension = K; }` (11.4). Nothing else is
  bridged: the pre-cycle-1 waypoint forms (`outcome { v <- S; }`
  and the `->` hops of an impl `chain`) were never parsed, so they are MDL000
  like any unknown text. (`via FLOW` is not among them: it is read after a
  scenario hop, see 11.6; it picks the flow the hop exercises, SYS015/SYS016/SYS017.) A written retry target equal to the default is not a
  deprecated spelling: it is valid, and only `grimble fmt` drops it (9.6).

### 11.2 system: an entity with an interior

`system NAME { ... }` declares an entity and a containment prefix, like a
`namespace` that has an identity: items inside get the prefix `NAME.`, and
its body holds the system's own clauses (`on_fault`, `non_goal`). More
files join a system in one of two ways (D157):

1. MOUNT: `use "web_app/flow.grmb" as web_app;` gives the file's items the
   prefix; a mount prefix or namespace whose full name equals a system's
   full name is that system's interior, not an MDL001 collision.
2. MEMBERSHIP: a file whose top level declares exactly one system, either
   by the marker `system REF;` or by one braced `system NAME { ... }`,
   places its other top-level planning items in that system, as if they
   were written inside the braces. A system has at most one braced
   declaration (MDL001 on the second) and any number of markers (at most
   one per file).

One precedence joins the two (D167). Let M be the file's mount prefix
(empty when no `use ... as` reaches it). A braced `system NAME { }` in the
file is a declaration like any other, so its full name is `M.NAME` and the
file's items become `M.NAME.X`. A marker's REF is a reference, resolved by
5.3 from M:

- Unmounted file (M empty): REF resolves from the root; when it resolves
  to nothing, the marker declares the system REF (one segment) at the
  root.
- Mounted file: the marker never declares. REF must resolve to a system
  whose full name equals M or is a proper prefix of M; the marker is then
  redundant (the items keep the mount prefix `M.X` and belong to that
  system by the longest-prefix rule below, never `M.REF.X`). Any other
  result is MDL031 "a mounted file names a different system" (remedy:
  drop the marker or the `as`).

So `use "flow.grmb" as web_app;` with `system web_app;` in flow.grmb
gives `web_app.X` (the marker resolves to the root `web_app`, equal to
M), and `use "x.grmb" as api;` with `system web_app;` in x.grmb is
MDL031.

Every actor, goal, step, scenario, impl and page belongs to exactly one
system: the system whose full name is the longest proper prefix of the
item's full name after the rules above. A planning item with no enclosing
system, or at the top level of a file that declares two or more systems,
is MDL031 (the message names the remedy: nest it, mark the file, or split
it). Architecture entities (nodes, flows, contracts) may live anywhere;
they do not belong to systems. Membership is per file, not per position,
so order independence (3.3) holds.

`system` has ONE sense, the enclosing system entity: `system.X` in a step
name is the reaction step `S.system.X` of the system S that the item
belongs to. `system` is a planning word, so that segment never collides
with a user name; the former actor kind `system` is spelled `external`
(D143).

### 11.3 actor

```
actor customer : human;
actor payments : external { in node payment_api; }
actor tick : timer { attr period = 1 s; }
```

| Field | Clause | Required | Meaning |
|---|---|---|---|
| name | `actor NAME` | yes | full name `S.NAME` |
| kind | `: KIND` | yes | from the actor-kind vocabulary: core `human`, `external`, `timer`, `device`; a pack may add kinds (D126). Unknown is MDL031 |
| node | `in node REF;` | no | the node that IS this actor (typically `kind external` or a device driver node); its steps are then located in that node for SYS015. Same spelling as on an impl (D161) |
| attrs | `attr K = V;` | no | a timer's period is `attr period = Q;` (no clause of its own) |

Actors are the only irreducible event generators (D126): every scenario
starts with an actor step (MDL029); `system` steps are reactions.

### 11.4 goal: keyed variant sets

```
goal customer {
  attr dimension = action;
  browse_items;
  place_order requires browse_items;
  track_order requires place_order;
}
goal customer.place_order { guest; account; }
```

A `goal PATH { variants }` block declares a VARIANT SET at PATH, which
resolves to an actor or a goal (MDL006 otherwise). Each variant is a goal
entity with full name `PATH-full-name.VARIANT`
(`web_app.customer.place_order`). The Rust reading is `enum Customer {
BrowseItems, PlaceOrder(Path), TrackOrder }` with `enum Path { Guest,
Account }`. The optional `attr dimension = KEY;` names the dimension for
reports (the mockup's `with key "action"`); it is metadata, so it is an
`attr`, and `as` keeps its one meaning, a mount prefix (D176). The
major-2 `goal PATH as KEY { }` is bridged (11.1).

- An actor's variant set may have a single variant (an actor with one use
  case is a legal design); a goal refined into ONE sub-goal, or a `one_of`
  with one alternative, is PLAN014 (D187).
- Several blocks on one PATH are additive (one variant set, as `extend`);
  two different `dimension` values on one PATH are MDL031.
- Nesting refines: a block at a goal path enumerates the variants of
  that goal (a keyed variant set). A group of siblings defaults to `all`;
  `one_of { ... }` with an optional `exclusive` flag selects among
  alternatives (15.5; a `one_of` rolls up with the join, 12.8). There are
  no AND/OR formulas; `one_of` is a group inside the block, never a
  header word. A choice made by the
  INPUT is a goal variant; a choice made by the OUTCOME is an arm (C34,
  PLAN020 flags a variant duplicated as an arm). LEAVES are goals with no
  variant set.
- `requires X` is a precondition: X must have been achieved before. X
  resolves to a goal of the same system (MDL031 across systems). The
  relation is transitive and acyclic (MDL030).
- Goals and steps under one actor share the actor's prefix; a goal and a
  step with the same name are MDL001 (goals name outcomes, steps name
  actions, so a collision is a naming smell anyway).

### 11.5 step

```
step customer.submits_cart;
step customer.enters_payment : { ok, declined(decline_reason), timeout };
step system.queries_products : { ok, no_item_found } idempotent;
step payments.charges : open { ok, declined };
```

A step is declared once, with its OUTCOME TYPE, and then used by any
number of scenarios. Full name: `OWNER-full-name.NAME` for an actor owner,
`S.system.NAME` for a reaction. The outcome is a finite set of variant
names, default `{ ok }`; a variant may carry a payload that is a
`contract` entity (4.3): the UML class-diagram role is the
existing contract, bound to a code type, and there is no new type system.
A variant name may repeat across steps; equal names mean the same error
(Zig error-set semantics, 12.3). `:` reads "has type", as on nodes,
actors and flows (2.2; AADL `name : kind`, E39). A trailing `idempotent`
is a step fact read by PLAN016; `open` marks an outcome set
owned outside the model (15.4).

The outcome is part of the step's Sig facet (section 9): adding a variant
changes the step's signature, which is exactly the change this layer
exists to propagate.

### 11.6 scenario

```
scenario checkout satisfies customer.place_order {
  customer.submits_cart
    -> system.shows_total
    -> customer.enters_payment => {
         ok => system.confirms_order -> end ok;
         declined => retry max 3;
         timeout => end err(timeout);
       }
}
```

| Field | Clause | Required | Meaning |
|---|---|---|---|
| name | `scenario NAME` | yes | full name `S.NAME` |
| satisfies | `satisfies G, ...` | no | goals this scenario satisfies (UML realization of a use case; `realizes` was renamed and is refused); a scenario that satisfies nothing and that no scenario includes is PLAN010 |
| fails with | `fails with { v, ... }` | no | the declared error set; collected variants listed here propagate to an including scenario instead of being handled (12.4) |
| main chain | one `chain` statement | yes, exactly one (or the whole-body `sorry`, 15.3) | the main success scenario with its alternates; zero or several are MDL026 and MDL031 |
| handle | `handle { arms }` | no, at most one | end-of-scenario exhaustive match over the collected set |
| verified_by | `end ok verified_by SEL, SEL;` | list | acceptance tests written on the terminal the journey ends in. Evidence for one outcome arm of a step is written once, on the step: `ok verified_by SEL;` or `declined { verified_by SEL; }` inside the step's body, and `idempotent verified_by SEL;` for a repeat-the-call test (PLAN006). The older `verified_by SEL for STEP.VARIANT;` and `for idempotent` are still read and are rewritten by `grimble fmt` |

`scenario` is the construct name because `flow` is taken (data movement,
4.2). A grmb scenario is a USE-CASE-LEVEL flow: one triggering actor step,
a main success path and its alternates. What BDD and Gherkin call a
Scenario is ONE path (E22, E23), which here is one arm path; `frob ticket plan`
writes one Given/When/Then per arm (17.6). The mapping is 11.10 (D163).
v1's unused `scenario` keyword was a different construct and stays
dropped.

### 11.7 impl: a step bound to code

The v3 spelling groups a step with its code and its evidence, and writes
the evidence for each outcome arm once, on the step (every form below is
accepted by the parser tests of `lang_v3.rs`):

```
step charge {
  pay : { ok, declined } {
    handler "a.py::pay";
    ok verified_by "t.py::ok";
    declined verified_by "t.py::no", "t.py::no2";
    in scenario sc { handler "b.py::pay"; }
  }
  refund;
}
impl charge.refund { handler "a.py::refund"; }
actor customer : human {
  never uses charge.refund;
  channel cli, api;
}
never customer uses charge.refund;
```

`grimble fmt` prints this form and rewrites `impl S for *`,
`impl S for SC` and `verified_by T for S.V;` into it when that loses
nothing. Evidence for the step properties `atomic`, `within` and
`compensate` is refused ("not built yet"), not ignored.

```
impl system.shows_total for checkout {
  handler "api/orders.py::compute_total";
  in node backend;
  verified_by "tests/api/test_orders.py::test_total*";
}
impl customer.submits_cart for * {
  on page order_page;
  ui order_button "src/frontend/components/order/OrderButton.tsx::OrderButton";
}
```

| Field | Clause | Required | Meaning |
|---|---|---|---|
| step | `impl STEP` | yes | the step realized |
| target | `for SCENARIO` or `for *` | no | one scenario, or every scenario that uses the step; written without `for` it serves every scenario (same as `for *`), and a specific impl wins for its scenario. The one-scenario override has the grouped spelling `in scenario SC { ... }` inside the step |
| realization | `KIND [NAME] = SELECTOR;` | list | KIND from the realization vocabulary: core `ui api cli handler isr driver topic`, plus pack kinds (a page is bound by its own `page` entity, never by a realization kind, D176) (never grammar, as node kinds, D127; never equal to a planning word, 2.6); the right-hand side is a selector (6), so B, SYS004, SYS007, SYS008 and `grimble ack` apply unchanged |
| chain | `chain { waypoints }` | no | the ordered waypoints from entry to last effect (14) |
| pages | `on page P;` | list | the step happens on page P (`page` here is the planning word of 2.6, D181); transitive navigation requirement (12.7). `requires` is reserved for goal precedence (D161, E40) |
| node | `in node N;` | no | declared location; when absent it is the owner of the bound identities (13.4) |

Full name (an entity needs one, 9.2 has no anonymous units):
`S.SCENARIO.OWNER.STEP` for a specific impl
(`web_app.checkout.system.shows_total`), and `S._.OWNER.STEP` for `for *`
(`_` is a planning word, so no scenario can be named `_`). An impl whose
step its NAMED target scenario never uses is MDL031 (a contradiction); an
impl `for *` whose step no scenario uses is PLAN013 (Advisory: code bound
ahead of its design, legal by law 2 of 12.9; D174).

### 11.8 page: the navigation graph

```
page home { entry; ui "src/frontend/pages/Home.tsx::Home"; }
page catalogue { from home; ui "src/frontend/pages/Catalogue.tsx::Catalogue"; }
page order_page { from catalogue; ui "src/frontend/pages/Order.tsx::OrderPage"; }
```

Pages are entities so that the mockup's "transitively requires home page,
order browser" is computable: `from` edges form a navigation graph (cycles
allowed: navigation goes back), `entry` marks where a user starts. A
missing page is MDL006; reachability and the transitive requirement are
12.7. `page` is in the core vocabulary because navigation is generic
(screens on a device menu are pages too); what realizes a page is pack
vocabulary.

### 11.9 Common planning clauses

- `/// text`: the human label and description (Doc facet; relabelling
  never makes the entity changed). It replaces `title "..."` (D159).
- `verified_by` (8.3): list; on goals, scenarios, impls, pages and
  waypoints. Not accepted on actors and steps (MDL000): a step is
  verified through the impls and scenarios that use it. On a system it is
  ignored with MDL012 (a bridged spelling, 11.1): a system has no status
  (12.8). A goal block holds variants, not clauses: evidence for a leaf goal
  is written inside its variant (`check { verified_by "..."; }`); a bare
  `verified_by` directly in a `goal PATH { }` or `one_of { }` body is MDL000
  naming this rule (11.4).

### 11.10 UML and Gherkin mapping

| UML or BDD concept | Planning construct | Note |
|---|---|---|
| system boundary (use-case diagram) | `system` | interior prefix |
| actor | `actor NAME : KIND` | the only event generators |
| use case | goal leaf | variant of the actor's goal enum |
| use-case generalization | goal refinement (`goal G { attr dimension = K; ... }`) | keyed variant set; `one_of` for alternatives |
| use-case precedence | `requires` | acyclic, transitive |
| include | `include S` in a chain | outcome is the included scenario's ending set; SysML v2 keeps `include` for this (E24) |
| extend | `=>` arms and `handle` arms | an extension point is a step variant; exhaustiveness replaces the free-form extension condition |
| realization (use case to collaboration) | `scenario ... realizes G` | |
| activity diagram | scenario chain | arms are decisions, `end` is a final node, `retry` a bounded loop |
| sequence diagram | `Succ(s)` with `node(st, s)` | lifelines are actors and nodes |
| alt / opt / loop fragments | `=>` / `-!>` with handle / `retry ... max` | |
| exception handler | `handle` | |
| signal or operation result | step outcome | Zig error set, Rust enum |
| class, data type | `contract` (4.3) | payload of a variant |
| component | `node` | |
| component realization | `impl ... for` | with pack realization kinds |
| deployment, state machine | out of scope; open (19) | |
| Gherkin `Feature` / BDD story | a scenario (or the goal it realizes) | one story, several paths (E23) |
| Gherkin `Rule` | a goal leaf | the business rule the paths illustrate (E22) |
| Gherkin `Scenario` / `Example` | one arm path of a scenario | Given the path to the step, When it yields the variant, Then the arm's terminal (17.6) |
