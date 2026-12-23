# The .grmb planning layer: binding, verification and impl chains

> **Status:** draft | **Owner:** grimble | **Audience:** rule author | **Implementation:** implemented

One purpose: how planning entities bind to code and evidence, the V-model levels, and impl chains. Normative.

Split from [planning-semantics.md](planning-semantics.md) (ticket 01M962VX1CWZTAKRDFXDBDATY2); the section numbers are unchanged, so a citation of "planning-semantics.md N" names the section below. Other sections: see the [index in planning-semantics.md](planning-semantics.md#contents).

## 13. Planning binding, verification and the V-model

### 13.1 Binding

Realization clauses and waypoints add rows to B (10.2, binding.md 1.2)
with role `realization` and the clause's or waypoint's KIND (D183); `verified_by` adds rows with
role `verified_by`. Sources and ranks are those of 10.3 (a
`grimble:binds` directive naming an impl is rank 1). Nothing else changes:
an empty realization selector is SYS004, a changed bound body SYS007, a
rename SYS008, and `grimble ack` records them.

### 13.2 verified_by and arms

`verified_by SEL;` is the Evidence relation of 8.3 with the
planning entity as subject; `frob:tests <symref>` naming a planning entity
is the same relation from the test side. With `for STEP.VARIANT` on a
scenario, the evidence covers the arms whose pattern matches that pair
(a `=>` arm or a handle arm); the arm anchors are
`scenario/S.NAME/arm[OWNER.STEP.VARIANT]` (section 9.4). Evidence for a
pair is owned (evidence-strength.md 2.1): a `verified_by ... for PAIR` on
the scenario covers the arm, and one on the waypoint or flat impl that
holds the outcome map covers that map entry; one owner's evidence never
answers another owner's obligation. A pair with no
covering evidence is ONE PLAN006 obligation (Advisory), whose detail
names the pair, the uncovered arm and map entries (D184). An `unknown` arm is not a coverage subject (it matches no
KNOWN pair, 15.4); a `_` arm is the covering arm of every known pair no
more specific arm takes, so each such pair is a PLAN006 subject anchored
on `arm[OWNER.STEP._]` whose detail names the PAIR (D191, D196).

### 13.3 Derived V-model

Each planning entity, and each flow and contract, is a V-model artifact by
construction. This table is the ONE pairing; its level vocabulary is that
of 4.5:

| Entity | Level | Paired test level of its `verified_by` (reading) | Derived link (the surface word, D164) |
|---|---|---|---|
| goal whose parent is an actor | `requirements` | `customer_test` (acceptance) | - |
| goal whose parent is a goal | `requirement_spec` | `customer_test_plan` | `refines` its parent goal |
| scenario | `system_spec` | `system_integration_test_plan` (system or e2e) | `realizes` each goal in `realizes` |
| flow, contract | `system_design` | `subsystem_integration_test_plan` (integration or contract test) | - |
| page | `system_design` | `subsystem_integration_test_plan` | `on_page` from each impl naming it |
| impl, waypoint | `component_design` | `component_unit_test` (unit) | `impl_for` its scenario (`for *`: each scenario using the step), `impl_of` its step |
| system, actor, step | no level (context) | - | - |

The derived links are the edges of the graph JSON (17.1) under the same
names, so one fact has one name in the source, the V-model and the
export.

The kernel's closure rules (orphan requirement, unjustified design,
untested artifact, orphan test, trace cycle; ids open, 19) run over
`vmodel` entities and these derived artifacts together. One root cause,
one finding: for a planning entity the PLAN rule is reported (PLAN001 for
an orphan requirement leaf, PLAN010 for an unjustified scenario, PLAN005
for an untested artifact) and the kernel closure finding on the same
anchor is suppressed. A `vmodel` link may target a planning entity (a
`vmodel` design decision that `decides` a scenario).

The pairing is the DEFAULT reading of the trace, not a constraint (R2
verification, I1-I12): evidence whose own scope (a unit test cited as
acceptance evidence) differs from the paired level is not a finding of its own: the evidence counts only if it reaches the
owner's target at the owner's level (evidence-strength.md 2.1), so a unit
test cited as acceptance evidence does not count. PLAN050 was never built
and is removed. Verification OBLIGATIONS are created when a level is
written: a `verified_by` that does not resolve yet is `planned`, and a
whole-body `sorry` (15.3) stands in for the evidence until tests exist. `grimble trace` shows goal,
scenario, waypoints and code with the paired verification state per row
(`uncovered` for no row, `planned` for a planned clause, and per row a
verdict of 12.8 from frob; flaky evidence is PM049 and shows as the
verdict `inconclusive`; suspect evidence is PLAN052, not a state).

### 13.4 Location of an impl

`node(i)` is the `in node` clause if present; otherwise `owner(u)`
(6.5) when all bound identities u of the impl's realizations
have one owner, else Unknown. A declared `in node` that differs from a
Must owner of a bound identity is PLAN009 (Warn). For a step of an actor
with `in node N`, `node` is N. For a step use, `node(st, s) = node(Impl(st,
s))`, or the actor's node. With a waypoint chain (14), each waypoint has
its own node (the owner of its bound identities); `node(i)` is then the
node of the FIRST waypoint (the entry), which is what SYS015 reads between
step uses, and an `in node` clause must agree with it (PLAN009); the hops
inside the chain use the per-waypoint nodes (14.2).

### 13.5 Behaviour implies data flow (SYS015)

For every `(a, b) in Succ(s)` with `node(a, s) = X`, `node(b, s) = Y`,
both known and `X != Y`, the model must declare a `flow` from X to Y
(direction matters: the behaviour moves data from X to Y). Missing is
SYS015 (Error, P+). A pair where either node is Unknown is Unresolved,
never clean. This is where the planning layer meets the node and flow
model, and the reason an impl names its node. The brief stated this for
consecutive system steps; a human step realized by a `ui` component in a
frontend node is the same data movement, so the rule reads every step use
with a known node.

## 14. Impl chains and required waypoints

An `impl` that only binds a step to one selector says nothing about HOW
the step reaches code. Rev 2 lets an impl carry an ORDERED CHAIN of
waypoints: the path a step takes from the user-visible entry to the last
effect, across layers and languages. The chain is a claim, checked
against the code graph; it is never a second copy of the code.

### 14.1 Syntax

```
impl customer.pays for checkout {
  chain {
    ui    pay_button "src/Pay.tsx::PayButton";
    call  post_pay "src/api.ts::postPay";
    route pay_route "POST /orders/{id}/pay";
    call  charge "payments/client.py::charge" {
      PaymentDeclined, 402 => declined;
      TimeoutError => timeout;
      verified_by "tests/api/test_pay.py::test_declined" for customer.pays.declined;
    }
    store orders     = "db/orders.py::save";
  }
}
```

The grammar is `impl_cl` and `waypoint` of 11.1. A chain is an ORDERED
statement list (waypoint names unique per chain, MDL008): the order of the statements is the order of the path
(the U term is an ordered group, 9.5), so no arrow is needed between
waypoints and `->` keeps its single meaning (D152). A waypoint body holds
its OUTCOME MAP, one entry `SOURCE, ... => VARIANT;` per variant, read left
to right like an arm ("this failure becomes that variant"), with `_` on
the source side as the pattern for every other producible error; and its
own `verified_by` clauses. The right-hand side is a selector, except for
the two NON-CODE kinds, whose string is a name matched by the adapter:
`route` (`"METHOD /path"`, matched to server routes) and `topic` (a
channel name, matched to publish and subscribe sites); MDL005 never
applies to them (D178). Waypoint kinds are `ui`, `route`, `call`,
`store` plus the realization kinds of 11.7 (`handler`, `isr`, `driver`,
`topic`, ...). Flat realization clauses of 11.7 stay legal: a flat impl is
a one-waypoint chain.

### 14.2 Reach semantics

Adjacent waypoints `a`, `b` must be connected by REACH: b is reachable
from a over the CODE GRAPH (call edges and framework edges such as route
dispatch, event subscription, DI), not only by a direct call. Reach over
an unresolved edge is Unresolved (opaque-cone, binding.md), never a
silent pass.

- Per-hop `verified_by`: a waypoint may carry its own evidence (8.3). A
  clause with `for STEP.VARIANT` evidences one mapped arm.
- Hop reachability is checked per pair; a break reports PLAN031 at the
  first pair that fails.
- Cross-language hops. A `route` waypoint is matched to the client
  `call` waypoints that hit it by HTTP METHOD and ROUTE (path template
  after normalising parameters), between client call sites in one
  language and server routes in another. No call edge exists between
  them, which is exactly the transport gap R3 (14.7) names.
- Cross-node hop. A hop whose two waypoints sit in different nodes X and
  Y must be carried by a declared flow from X to Y; grimble finds it from
  the waypoints' nodes, exactly as SYS015 does between step uses (13.5),
  and a missing flow is SYS015. The hop never names the flow (the
  pre-cycle-1 `via FLOW` was never parsed and is MDL000): naming it
  restated what the model already says (Structurizr requires behaviour to
  instance declared relations without restating them, E26). When two
  flows from X to Y exist, the hop is carried by either.

### 14.3 Reuse, not new entities

Chains reuse entities and add none: ownership crossings read node `owns`
(R2), cross-node hops the `flow` found between the nodes (SYS015), effect
waypoints the `may` grants (CAP rules), payload types contracts, trust
crossings boundaries (R6), per-hop evidence `verified_by` (PLAN006). The
impl block owns only in-node waypoints and outcome maps: bind by
selector, never restate.

### 14.4 Outcome maps and fidelity

An outcome map entry `error type or status => variant` says which
code-level failure becomes which step variant. It is checked BOTH WAYS at the
fidelity of the binding (Exact, May, Unknown, from the error-flow facts of
ticket ~589WNWE):

- PLAN041 (Error): a PRODUCIBLE error of the waypoint's unit that no
  mapped source covers (unmapped producible error).
- PLAN042 (Warn): a mapped source the unit cannot produce, or a variant
  with no source (unproducible variant).

| Language | Error-set fidelity |
|---|---|
| Rust (closed enums) | Exact; `Box<dyn Error>`, `anyhow` Unknown; foreign non_exhaustive: Exact plus open remainder |
| Java | checked Exact upper bound; unchecked May |
| Swift, Zig | Exact (typed); untyped Unknown |
| Python, C#, Go (sentinels) | May, with a reason naming the widening cause |
| TypeScript | Unknown |
| C++ `noexcept` | an unverified claim, treated like a D121 claim |

Weak languages are NOT a tolerated gap. When a waypoint's error set
cannot be determined exactly (Python raise sets, TS throw), the check
reuses the opaque/Unresolved mechanism of binding.md: the cone is opaque
and a required Unresolved of PLAN041, anchored on the waypoint (`wp[..]`, 9.4), fails the
gate (PLAN011 stays the Advisory about a KNOWN failure no variant models;
D185). The DECLARED outcome map is the
explicit error-set claim, so every answer resting on it is CONDITIONAL
under D121 (clean in CI, Unresolved at release) until per-arm
`verified_by` tests exercise each mapped error (PLAN006, `uncovered_arm`,
13.2: one obligation per pair, however many entries map to it). A `_` source on an open set is the explicit `other` arm
(PLAN044 otherwise). Ambient types never enter an outcome map
(AMB005, 16.4).

### 14.5 `grimble trace` and pinning

`grimble trace STEP|SCENARIO` shows the DERIVED FULL PATH from goal to
scenario to waypoints to code, with the paired verification status (13.3).
The derived path is computed from the code graph, so it is longer than
the declared chain. Pinning is SUGGEST-ONLY: the tool suggests which
derived waypoints to add to a chain (the required set of 14.7), never
every hop, and a suggestion is never machine-applicable (C25).

### 14.6 File convention

Impl blocks may live anywhere in the system. The convention is a sibling
file `X.impl.grmb` next to `X.grmb`: design (goals, steps, scenarios) in
one file, code bindings in the other. `grimble fmt` does not move items;
PLAN040 (Advisory, off by default) notes an impl in a design file when a
sibling `.impl.grmb` exists.

### 14.7 Required waypoints

For each step use, the DERIVED CODE CONE is the code reached from the
step's entry up to the next step's entry or the actor's return, over call
and framework edges, across ALL routes. A chain is complete when it
contains every REQUIRED waypoint of the cone:

| Id | Required waypoint | Why |
|---|---|---|
| R1 | entry: the actor-kind specific handler (`ui` for human, `handler` for external, `isr` for device, timer callback) | where the step starts |
| R2 | ownership crossing: between two nodes that `owns` the units | architecture boundary |
| R3 | transport gap: a hop with no call edge (HTTP, RPC, queue, IPC, FFI, DB) | the edge the graph cannot see |
| R4 | effect site of a granted capability atom (`may`) | the checked side effect |
| R5 | error origin of each non-ok variant, and of any producible unmapped escaping error | outcome map anchor |
| R6 | boundary-entity crossing (trust) | security review point |
| R7 | hand-off continuity to the next step | the chain meets the next step's entry |

VERBOSITY IS A FUNCTION OF DECLARED NODE GRANULARITY: a system declared
as one node has no R2 or R3; splitting it into nodes adds exactly the
crossings between them. Coarse models stay short by construction.
