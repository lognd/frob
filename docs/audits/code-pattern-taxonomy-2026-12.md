# Code pattern taxonomy and role enforcement, December 2026

> **Status:** current | **Owner:** grimble | **Decisions:** none | **Audience:** maintainer

A study of one question from the owner: what does code generally do, and can that taxonomy become
structure the tools enforce? It reads the COH and NEAT rules as built, the universal model, GRL and
the grimble planning layer, compares them with the outside literature, and ends with a recommendation
and an incremental design. It proposes; it decides nothing. Nothing here was measured by running
`grimble check`: every statement about the code comes from reading it, and the two behaviours called
defects in section 4 should be confirmed by a test before a ticket is sized.

Placement note: by the placement test of [charter.md](../design/shared/charter.md) section 4.1 this
is grimble work ("is the code shaped the way the design says"). frob enforces it only by running
grimble through the sibling protocol, as it does for COH today.

## 1. Summary

1. "What a function does" is not one list. It is a position on five independent axes: control shape,
   effect class, data shape, call shape and state. The owner's WORK, SPLIT and DELEGATE are three
   values on two of those axes. The named patterns (cache, retry, parse, adapter, ...) are regions of
   the product, and several of them overlap by construction.
2. Therefore "each function is exactly one role" is not well defined as a flat partition, and the
   literature that tried it (method stereotypes, role stereotypes, IOSP) reports multi-label units and
   warns against strict application. What is well defined is: one value per axis, and a short list of
   forbidden combinations.
3. The existing rules already are that list. COH001 counts jobs (an axis of its own). COH002 forbids
   one cell (decide with effect). NEAT031, NEAT019, NEAT030, NEAT015 and COH003 forbid others. A role
   system adds value by sharing one inferred fact, the unit profile, between them, not by adding a
   role-per-function law.
4. Reading COH002 against the taxonomy shows three concrete problems: the rule's own remedy produces
   a caller that still fires; a `grimble:shell` claim can never be verified, so it turns an Error into
   a permanent Unresolved; and the rule sees only effects written inside a branch body, so the
   guard-clause spelling of the same logic passes.
5. A separate control-flow model (a `model.grmb` for roles) fails the directive admission test of
   D120: the role graph is derivable from code. Show it and ratchet it. The one thing worth declaring
   is role by placement (`attr role` on a model node), which gives the long-reserved NEAT015
   (core-calls-shell) something to check.

## 2. What was read

| Source | What it contributes |
|---|---|
| [rule-families-coh.md](../design/grimble/rule-families-coh.md), `crates/grimble-check/src/coh00{1,2,3,4}.rs`, `coh_pass.rs`, `unit_role.rs`, `callee_effects.rs` | COH as specified and as built |
| [rule-families-neat.md](../design/grimble/rule-families-neat.md), `crates/grimble-lints/src/neat/` | honesty, core and shell, NEAT031 dispatcher, reserved NEAT014 to NEAT019 |
| [universal-model.md](../design/shared/universal-model.md), `crates/gob-ir/src/{operator,defuse,effect_class,error_flow,hot}.rs` | the thirteen U operators, role attributes, Must/May/Unknown, the answer lattice |
| [grl-spec.md](../design/shared/grl-spec.md) 7.3 and section 12 | `as roles` snippets, `peer of`, NEAT031 as a ratio over statements |
| [planning-binding-and-chains.md](../design/grimble/planning-binding-and-chains.md) section 14 | impl chains: ordered waypoints with kinds, checked by reach |
| `grimble.toml` `[coh]`, changelog fragments, [grimble-pilot-2026-12.md](grimble-pilot-2026-12.md) | what COH cost this repository in practice |
| Outside work (section 12) | IOSP, method and role stereotypes, functional core and imperative shell, CQS, effect systems, ArchUnit |

Facts from this repository that shape the conclusions:

- `[coh] callee_trivial` in `grimble.toml` lists 1982 callee names, each reviewed by hand as a
  non-effect, because the Rust adapter cannot place bare method calls and COH002 was Unresolved on
  997 findings. The names match on the last path segment only.
- COH004 split about 5.7k Rust functions into "vocabularies" before a stop list and a five-word
  floor were added.
- No production function in `crates/` carries `grimble:core` or `grimble:shell`. The role directives
  exist and are read, and the repository that built them does not use them.
- `UnitRole::Shell { verified: true }` is matched in `coh002.rs` and constructed nowhere outside
  tests. `declared_roles` always yields `verified: false`.

## 3. The taxonomy

### 3.1 Five axes

A flat list of patterns mixes questions. Separated, they are:

| Axis | Question | Values | Read from |
|---|---|---|---|
| C control | what is the body's control skeleton | straight, select, iterate, recurse, bracket | role attributes on `group`, `bind`, adapter branch and loop operators (`DefUseSyntax.branches`, `.loops`, `.arm_binds`) |
| E effect | what does it touch outside its values | pure, honest, reads, writes, unknown | `gob_ir::effect_class` (inferred, Bounds), effects capability |
| D data | how do outputs depend on inputs | one-to-one, narrowing, many-to-one, one-to-many, pass-through, none | def-use edges, output slices of COH001, `type_of` fallible |
| K call | whom does it call | leaf (external only), integrator (peers only), mixed, single delegate | `apply` nodes, `apply_targets`, `project_model` (peer or external) |
| S state | does it remember | stateless, reads state, steps state, owns a resource | scope graph (mutable globals, `self` fields), `teardown_roots` |

Control has a completeness argument: sequence, selection and iteration are a basis for control flow
(Bohm and Jacopini), and Jackson's structured programming pairs them with the shapes of data:
sequence with product, selection with sum, iteration with list. That is the owner's intuition
stated exactly: a function that eliminates a sum type SPLITS, one that builds a product from the
results of several calls DELEGATES, one that consumes a list ITERATES, and the leaf operations on
scalars are WORK. Recursion over a recursive type is the fourth pairing. The other four axes are
what that picture leaves out: a selection can be pure or can launch missiles, and the type of the
data does not say which.

### 3.2 The patterns

Each pattern is a region of the product. "Recognised from" names U structure, never identifier
text; where recognition needs a capability the language may lack, the answer is Unknown there, not
"no". `peer` means a callee that resolves (Must) to a unit of the same package, `external` any other
resolved callee, as in GRL's `peer of`.

Computation leaves (K = leaf, E = pure):

| # | Pattern | Definition | Recognised from | Composes as |
|---|---|---|---|---|
| 1 | Compute (work) | derives a value by operators and external pure calls; no peer call, no effect | no `apply` resolving to a peer; effect `hi = none`; at least one operator node | closed under composition: compute of compute is compute |
| 2 | Transform | total one-to-one mapping from the parameters to the result | one output slice; every output has a def-use path from a parameter; not fallible; C is straight or select | pipelines; the argument of Iterate |
| 3 | Predicate | Transform whose result is a truth value or a small closed enum | as 2 with a bool or enum result type (types capability), else Unknown | the condition of a Split or a Search |
| 4 | Validate (guard) | rejects or passes its input unchanged or narrowed | every branch arm is an error exit (`raise`, `Err`, `?`) or falls through; result is the parameter or a wrapper of it; pure | prefix of any unit; sequence of guards is a guard |
| 5 | Parse | fallible mapping from a less structured to a more structured type | Validate plus Transform with parameter type text or bytes (types capability); otherwise only "fallible transform" is provable | boundary inward: IO read, then Parse, then core |
| 6 | Render | total mapping from structured to text or bytes | result type text or bytes, or writes only to a formatter parameter (honest); Rust `impl Display::fmt` is exact | boundary outward: core, then Render, then IO write |
| 7 | Construct | builds and returns a new value of a named type | tail expression is a record or constructor `apply(kind=instantiate)`; pure | wiring; the product half of Delegate |
| 8 | Access | returns a part of a parameter or of `self` | body is one member access; no call | free; never a subject of any role rule |

Control (the C axis made into roles):

| # | Pattern | Definition | Recognised from | Composes as |
|---|---|---|---|---|
| 9 | Decide (split) | selection on computed data where every arm yields a value of one result type; no effect | a branch whose condition has a def-use edge from a local or holds an operator; every arm is an expression of the result; effect `hi = none` | the pure middle of the sandwich; its result is data for an Interpret |
| 10 | Interpret | selection on an already-made decision: the condition is one ref or one call with no operator, the arms act | branch condition subtree holds no operator node, only `ref` or one `apply`; arms hold calls | the shell half that consumes a Decide |
| 11 | Dispatch | Interpret whose scrutinee is a parameter and whose arms are each one peer call | scrutinee is a `ref` resolving to a parameter (def is the unit); each arm is one `apply` to a peer (NEAT031's shape) | routers, visitors, command tables |
| 12 | Orchestrate (delegate, integrate) | a sequence of peer calls wired by local bindings; no operator, no loop | `group(sequence)` whose statements are peer `apply` nodes or `bind(let)` of one; share of such statements at or above a ratio (GRL NEAT031 uses 0.7) | the only pattern whose callees may be anything; its body is the flow diagram |
| 13 | Pipeline | Orchestrate whose def-use graph is a chain | each call's result has exactly one use, the next call; or one method chain | equals function composition |
| 14 | Iterate (traverse) | applies one unit to each element | a loop or `bind(for)` whose body is one `apply`; or a `map`/`for_each` call taking a unit | takes the E value of its argument (effect polymorphic) |
| 15 | Fold (aggregate) | many-to-one with an accumulator | a loop-carried def-use edge: a variable defined before the loop, written in it from its own value, read after it | Iterate then Fold is map-reduce |
| 16 | Search (select) | iteration with an early exit on a predicate | a loop holding a branch whose arm exits the loop or unit with a value | Predicate inside Iterate |
| 17 | Recurse | calls itself on a part of its input | the unit is in its own `apply_targets` at Must | the fold of a recursive type |
| 18 | Step (state machine) | selects on a state value and produces the next state | scrutinee reads a location that an arm writes (a `self` field or a loop-carried local), or the result type equals the scrutinee type | a loop around a Step is a machine; Rust `Iterator::next` is exact |

Effect and boundary (E above pure):

| # | Pattern | Definition | Recognised from | Composes as |
|---|---|---|---|---|
| 19 | Query | reads the outside world and returns it; no write | effect `lo` holds only read atoms (`fs.read`, `env`, `clock`, a global read); returns a value | top slice of the sandwich |
| 20 | Command | changes the outside world; returns nothing or an acknowledgement | effect `lo` holds a write atom; result unit or fallible unit | bottom slice of the sandwich |
| 21 | Adapt (wrap) | exactly one significant call; parameters flow into it and its result flows out, each possibly converted | one non-trivial `apply`; every parameter has a def-use path into its arguments; its result has one into the return | takes every axis value from its callee; a module of these is a facade |
| 22 | Bracket (resource scope) | acquire, use, release on every path | a `bind` or `region` the `teardown_roots` capability pairs (Rust guard binding, `with`, `using`, `defer`, try and finally) spanning the rest of the body | wraps any pattern; the wrapped body keeps its own role |
| 23 | Retry | repeats a fallible call until success or a bound | a loop holding a fallible `apply`, an exit on its success arm, a back edge on its failure arm, and a bound (counter or clock) | higher-order: effect polymorphic in the attempt |
| 24 | Memoize (cache) | returns a stored result for a key or computes and stores it | a branch whose condition reads a keyed location; the miss path writes the same location and returns the written value | wraps a Compute or a Query; honest or impure by necessity |
| 25 | Guarded act | a precondition query, then a command (check-then-act, lazy init, idempotent create) | a branch whose condition is one Query call and whose arm is one Command | shell only |
| 26 | Compensate | acts on the failure of an earlier effect (rollback, cleanup, error mapping with a side effect) | a branch on a fallible result whose error arm holds an effect | shell only |
| 27 | Observe | logging, metrics, tracing | calls in the trivial vocabulary classes of `packs/core-effects/atoms.toml` | glue; removed before every other judgement, as COH001 already does |

Structure and wiring:

| # | Pattern | Definition | Recognised from | Composes as |
|---|---|---|---|---|
| 28 | Entry (hook) | where a framework or the OS calls in | `entrypoints` capability (gob-frameworks), `main`, test attributes | should be Parse, Orchestrate, Render and nothing else (NEAT030) |
| 29 | Wire (composition root) | constructs units and hands them to each other | Orchestrate whose calls are Constructs and whose arguments are units or closures | called once from Entry |
| 30 | Concur | starts, joins or selects over concurrent work | `group(concurrent)`, spawn and join atoms, lock guards (a Bracket) | wraps Orchestrate |
| 31 | Table | no control at all: constants, static maps, declarative data | a unit with no branch, loop or call; or a non-function unit | data for a Dispatch |
| 32 | Opaque | generated, FFI, macro-defined | `opaque`, unexpanded `phase`, `region(ffi)` | Unknown on every axis |

### 3.3 What the table shows

- Patterns 9 and 10 are different things that COH002 treats as one. Deciding is computing a
  discriminant. Interpreting is acting on one. Functional core and imperative shell moves 9 into the
  core and leaves 10 in the shell; it does not and cannot remove 10.
- Patterns 23 to 26 are decide-with-effect by definition. A cache cannot be written without a branch
  whose outcome picks between an effect and no effect. These are the standing false positives of any
  rule that forbids that cell outright, and the reason a tight structural definition of each is worth
  having: it turns "accept with a reason" into a named, checked shape.
- Patterns 14, 21, 22 and 23 are effect polymorphic. An Iterate over a Command is a Command; an
  Adapt of a Query is a Query. In a real effect system this is a row variable (Koka types `map` with
  the effect of its argument). A role that fixes the effect of such a unit in advance is wrong for
  half its uses, which is one more reason the axes must stay separate.
- Only axis K says anything about "roles may only call certain roles". Axis E is not a role at all:
  it is closed upward over calls, so a unit's effect class is a consequence of its callees, not a
  choice.
- Rust gives some roles for free and exactly: the trait a method implements (`Display::fmt` is
  Render, `From::from` is Transform, `Iterator::next` is Step, `Drop::drop` is the release half of
  Bracket, `FromStr::from_str` is Parse). The same holds for Python dunder methods and C# interface
  members. These are parse-tree facts (`unit` inside `rust.impl` with a trait ref) and should seed the
  profile before any shape heuristic runs.

### 3.4 Composition

The laws that hold and that a checker can rely on:

1. Purity composes: units 1 to 9 calling only units 1 to 9 stay pure. (Already inferred, D121.)
2. Effects propagate to every caller. So "the shell is at the roots" is the only stable layering,
   and "core calls shell" (NEAT015) is the only call restriction that follows from the semantics
   rather than from taste.
3. The sandwich: `Entry -> Orchestrate( Query ; Decide ; Interpret(Command) )`. Seemann's impureim
   sandwich is this exact term. It fails where the decision needs data that only a further effect can
   fetch (pagination, interactive loops, optimistic retry); those stay interleaved in any language
   without first-class effects.
4. Wrappers are transparent: `Bracket(p)`, `Retry(p)`, `Memoize(p)`, `Adapt(p)`, `Iterate(p)` take
   the E value of `p`. They should be judged as their shape plus their argument, never as a new
   mixed unit.
5. An Orchestrate body is the flow. Its statements, read in order, are the control-flow role graph
   of the module one level up. This matters for section 6.

## 4. Enforcing one role per function

### 4.1 What the existing rules already are

| Rule | In taxonomy terms |
|---|---|
| COH001 independent-jobs | cardinality, not role: the D axis holds two or more unconnected output groups. Two Transforms in one body fire; one unit that is Fold and Decide at once does not. Its remedy output is an Orchestrate, which is why the `min_slice_statements` floor of 2 matters: it is what keeps the remedy from firing again. |
| COH002 decision-with-effects | the forbidden cell (C = select on computed data) and (E above pure, in the arms). It does not separate pattern 9 from 10, or exempt 23 to 26. |
| COH003 mixed-levels | K axis: callees span layers. |
| COH004 mixed-vocabularies | none of the axes; a lexical proxy for COH001. |
| NEAT031 dispatch-site-owns-logic | K = integrator by shape (ratio of peer calls) and a branch that carries Compute. The integration half of IOSP, with a guard allowance. |
| NEAT030 thin-hook | Entry holding anything but Orchestrate. |
| NEAT019 command-query-separation (off) | Query and Command in one unit. |
| NEAT013, NEAT010 | E axis against a claim. |
| NEAT014 to NEAT016 (reserved) | shell depth, core calls shell, IO in leaf: the K-by-E restrictions. |
| NEAT006 raw-loop (off) | Iterate whose body is not one call. |

So the tools already enforce "one value per axis, with forbidden cells", rule by rule. What is
missing is not more cells. It is that each rule recomputes its own slice of the profile: COH002
finds decisions over U in `coh002.rs`, NEAT031 finds them again over tree-sitter in
`neat/dispatcher.rs` with its own weight function, and the two cannot agree on what a guard is.

### 4.2 Three problems in COH002 that the taxonomy exposes

These come from reading `crates/grimble-check/src/coh002.rs` and `unit_role.rs`.

1. The remedy fires. The rule page says: return the decision from a pure function and perform the
   effect in the caller. The caller is then `if should_send(x) { sink.send(x) }` or
   `match decide(x) { Send(m) => sink.send(m), Skip => {} }`. `is_computed` is true for any condition
   that contains a call or reads a body-defined local, so the caller is a "computed decision with
   effects" and fires. The refactoring the rule asks for cannot make the finding go away; only moving
   the branch behind a parameter can (which trades it for a flag parameter, NEAT003). This is
   pattern 10 being judged as pattern 9.
2. The shell claim is never verified. `declared_roles` returns `Shell { verified: false }` and
   nothing upgrades it, so the remedy's second half ("or mark a deliberate shell with
   `grimble:shell`") converts Fire into `UnverifiedShell`, an Unresolved that no code change clears.
   The design says the claim is "verified by the effects rules" but does not say what would
   contradict a shell claim, and nothing can: a shell may do anything. A claim with no
   falsifier is an opt-out marker, which D120 test 2 forbids. Keeping it Unresolved is honest, and
   also means the directive has no use, which matches its zero uses in this repository.
3. Containment, not control dependence. Effects are collected from `d.bodies` only. The pair

   ```text
   if x > 3 { sink.send(x); }          // fires

   if x <= 3 { return; }               // clean: the send is not inside the branch
   sink.send(x);
   ```

   is one program. COH001 is specified over the program dependence graph, where the `send` is
   control-dependent on the guard in both spellings; COH002 is not. Guard clauses are the house style
   in Rust, so the rule under-reports in idiomatic code and the cheapest way to clear a finding is a
   rewrite that changes nothing. `crates/frob-lease/src/overlap.rs::cached_matcher` is a Memoize that
   is clean today only because its hit path returns early.

A fourth, smaller one: `[coh] trivial`, `callee_trivial` and `effect_calls` match the callee's last
path segment for every receiver in the repository. One reviewed-pure `apply` or `update` launders
every other method of that name. With 1982 names listed, collisions are likely.

### 4.3 Should each function be exactly one role?

No, for four reasons, in order of weight.

1. It is not well defined. The patterns overlap (a Parse is a Validate and a Transform; a Retry
   around a Command is both). Any partition must rank them, and the ranking is taste. The method
   stereotype work (Dragan, Collard and Maletic; the Stereocode tool) infers roles for C++, Java, C#
   and Python from structure alone and allows several labels on one method;
   Wirfs-Brock says the same of object roles. Exclusive roles are a property of the taxonomy's
   author, not of code.
2. The strict form is known to be too strict. IOSP is this proposal: a function is an integration
   (peer calls only) or an operation (logic only). Its second edition counts every `if`, `for` and
   `try` as logic, so an integration may not contain a branch at all; its own proponents say not to
   apply it dogmatically. In Rust `?` is a branch. NEAT031 exists because the realistic rule is "an
   integrator's branches only guard calls", with a weight knob.
3. It rewards the wrong edit. NEAT records Ousterhout's objection (the family never penalises small
   functions and never demands more of them). A one-role law is cleared by extraction, and
   extraction is free: `f_part1`, `f_part2`, a closure, a one-line predicate. The result passes and
   is harder to read. COH001 has the same exposure and bounds it with a statement floor; a role law
   over 32 patterns has 32 such exposures.
4. Precision is the constraint, not coverage. The answer lattice is honest, so every axis the
   adapter cannot place becomes Unresolved. COH002 alone needed 1982 hand-reviewed names to quiet
   one axis in one language. A rule that needs all five axes proven on every unit would be
   Unresolved on most units in most languages.

### 4.4 Should roles restrict whom they call?

Only where the semantics forces it. The candidates:

| Restriction | Verdict |
|---|---|
| a pure unit must not call an effectful one | not a rule: it is the definition of pure. Already inferred; the ratchet is NEAT037. |
| a unit placed in the core must not call one placed in the shell | yes. This is NEAT015, reserved and unbuilt. It is the one restriction with a falsifier and a cost for the claimant. |
| a splitter decides but does not work | this is COH002, once it separates Decide from Interpret. No new rule. |
| a delegator does not compute | this is NEAT031. Keep the weight allowance; do not adopt IOSP's zero. |
| an Entry only orchestrates | NEAT030. |
| a leaf does no IO (IO in leaf, NEAT016) | contradicts functional core: effects belong in thin leaves called from the shell. Recommend dropping the reservation or inverting it to "IO in a unit that also computes". |
| a full role-by-role call matrix | no. Outside the core and shell edge every cell is taste, and wrappers (3.4 law 4) make the matrix effect polymorphic. |

## 5. The unit profile

The useful generalisation is to compute the axes once, as a fact, and let rules read it.

```text
// gob-ir, beside defuse.rs and effect_class.rs
pub struct UnitProfile {
    pub control: ControlShape,            // counts of select, iterate, recurse, bracket nodes
    pub decisions: Vec<DecisionSite>,     // condition node, kind, arms, dependents
    pub effect: Inferred,                 // existing: class with Bounds and premises
    pub calls: CallShape,                 // peer, external, unresolved; peer statement ratio
    pub data: DataShape,                  // output groups (k_may, k_must), loop-carried, pass-through
    pub state: StateShape,                // reads, steps, owns
    pub idioms: Vec<IdiomSite>,           // Memoize, Retry, Bracket, Guarded act, ... with witness nodes
    pub trait_role: Option<TraitRole>,    // exact, from the implemented trait or protocol method
}

pub struct DecisionSite {
    pub node: NodeId,
    pub kind: DecisionKind,   // Guard (error exit), Dispatch (parameter), Interpret (no operator), Decide
    pub weight: u32,          // the NEAT031 weight, defined once
    pub dependents: Answer<Vec<NodeId>>,  // statements control-dependent on it, early exits included
}
```

Properties:

- Every field is an `Answer` or carries Bounds. A profile on a language without def-use has
  `control` and `calls` Exact and `data` Unknown; rules that need `data` are Unresolved there, as
  today.
- `DecisionKind` is where COH002 and NEAT031 stop disagreeing. Guard: one arm only exits with an
  error (`?`, `raise`, `return Err`), so the statements after it are not "inside a decision" even
  under control dependence; without this, every Rust statement after a `?` would depend on a computed
  decision. Dispatch: the scrutinee is a parameter. Interpret: the condition holds no operator node
  and at most one call, and that call resolves to a named unit (not a closure, so a decision cannot be
  laundered through `let go = || x > 3`). Decide: everything else.
- `idioms` are recognised only by the tight definitions of 3.2 (the write is to the location the
  condition read; the back edge is on the failure arm of the same call). A near miss is not an
  idiom.
- Roles are derived, as a set: `roles(profile) -> Bounds<RoleSet>`, where `lo` holds the patterns
  the shape proves and `hi` those it does not exclude. Nothing stores "the" role of a unit.

The profile is shown before it is judged, by the precedent of D121 ("this function could be pure is
its inferred class, shown, not a finding"): one more block in `grimble explain UNIT`, and a role
column in `grimble graph`.

## 6. A role and flow model per module

Three options were considered.

| Option | What is declared | Verdict |
|---|---|---|
| A. Nothing: derive the role graph | nothing | do this first |
| B. Role by placement | `attr role = core;` on a model node, next to `attr layer` | do this second |
| C. A control-flow role model | a per-module chain such as `parse -> validate -> decide -> act`, checked against code | do not build as a new language; see below |

Why not C as its own model:

1. It is derivable. By 3.4 law 5 the order of roles in a module is the body of its Orchestrate
   units. A model that restates it is a second copy of code, which the impl chain design rules out
   in so many words ("the chain is a claim, checked against the code graph; it is never a second copy
   of the code"), and it fails D120 test 1 (not derivable). Layers are different: which crate may
   depend on which is a decision the code does not contain, so `model.grmb` earns its place there.
2. Order is not checkable the way reach is. Impl chains check that waypoint b is reachable from
   waypoint a over call edges. The slices of a sandwich are siblings under one caller, not a reach
   chain; checking their order needs intra-unit sequencing of calls, exact only in an Orchestrate and
   Unknown as soon as there is a loop or a callback.
3. The architecture-level version already exists. An impl chain is an ordered list of waypoints
   whose KIND (`ui`, `route`, `call`, `store`, `handler`, pack kinds) is a role claim on the bound
   unit. What it lacks is agreement between kind and profile: a `store` waypoint bound to a unit
   whose effect `hi` holds no write, or a pack kind `decide` bound to a unit whose effect `lo` is not
   pure, is a contradiction nothing reports today. That check is small, reuses PLAN binding, and is
   the right size for "a model of flow roles that code is checked against".

What option A gives without any declaration: `grimble graph --roles` prints, per module, its Entry
units, the Orchestrate units under them and the role sequence of each body. Review reads it; a
ratchet in the style of NEAT037 (effect-row-widening against `--base`) reports a unit whose profile
got worse (a Decide that gained an effect, an Orchestrate whose peer ratio fell below the knob)
without any annotation in the source.

What option B adds: the only role fact the code cannot state, which is intent. A node with
`attr role = core` says "units owned here are meant to stay pure", a node with `attr role = shell`
says "effects live here". `attr K = V` is existing grammar and COH003 already reads `attr layer`
through `grimble_check::layers`, so this is a second attribute on the same path, not a language
change. It also resolves 4.2 problem 2: shell by placement has a falsifier (a core unit calls it)
and a cost (core cannot use it), so it is a claim and not an opt-out.

## 7. Failure modes

### 7.1 Gaming

| Move | Hits | Counter |
|---|---|---|
| guard-clause rewrite: exit early, then act | COH002 today | control dependence with the Guard kind (section 5) |
| launder the decision through a closure or a one-line helper | any Interpret allowance | Interpret requires a named unit; a named, separately testable predicate is the remedy, not an evasion |
| launder the effect through a callback, a trait object or a macro | COH002, NEAT013 | already Unresolved, never clean; cost is noise, not a silent pass |
| move the branch to the caller as a bool parameter | COH002 (parameter guards are exempt) | NEAT003 boolean-flag-parameter; keep the two rules on by default together |
| stuff `[coh] trivial` or `callee_trivial` | COH001, COH002 | match on resolved symref or qualified path, not last segment; count the list in `grimble check` output so growth is visible |
| mark everything `grimble:shell` | COH002, NEAT013 | role by placement; per-unit shell stays Unresolved |
| split into `part1` and `part2` | COH001, any role law | no counter exists; this is why role purity must not be a goal in itself |
| write a near-idiom (a "retry" that also mutates other state) | idiom allowance | tight definitions; a near miss is judged as plain decide-with-effect |

### 7.2 False positives

- The intrinsically mixed patterns 23 to 26, plus progress reporting inside a decision, fetch loops
  whose next request depends on the last response, and transactions with optimistic retry.
- Error handling. Every `?`, `raise` and `throw` is a branch. Without the Guard kind, control
  dependence makes most effectful Rust functions fire.
- Iterator chains. `xs.iter().filter(|x| x.0 > 3).for_each(|x| sink.send(x))` is clean because each
  closure is its own unit, and the equivalent `for` loop fires. The rule then pushes toward the
  chain, which is the opposite of what NEAT006 (raw-loop) intends only by accident.
- Macros. `ensure!`, `bail!`, `matches!`, `select!` and `write!` hide branches and effects in
  unexpanded `phase` nodes. Unknown is correct and noisy.
- Trait-shaped units. `Iterator::next`, `Drop::drop`, `Future::poll` and visitor methods have a
  shape the trait dictates. `trait_role` should exempt them from shape rules.
- Tests, builders, `main`, generated code. COH003 and COH004 already skip tests; the profile pass
  should carry one shared test-unit predicate instead of one per rule.

### 7.3 Rust only or universal

| Axis | Universal part | Needs per language | Today |
|---|---|---|---|
| C control | role attributes on U nodes | `DefUseSyntax` branch, loop and arm names | Rust, Python, TypeScript |
| K call | `apply` and its head | `apply_targets`, `project_model` for peer or external | Rust good; Python and TypeScript by import resolution; method calls on unknown receivers Unknown everywhere |
| D data | def-use, output groups | F2 binders and refs | Rust, Python, TypeScript |
| E effect | atom registry, Bounds | effects capability, callee vocabulary | Rust, Python, TypeScript; C# and Go named in the design, not declared |
| S state | scope graph | mutable-global and field-write facts | Rust (`static`, interior mutability); partial elsewhere |
| trait role | `unit` inside an impl or class with a protocol ref | protocol vocabulary per language | none yet; cheap for Rust |

The taxonomy is universal; proof is per language. Three language facts bend it:

- Expression languages (Rust, and TypeScript in part) make Decide-as-value natural (`match` yields
  the sum). Python has no cheap sum type, so decisions travel as bools and strings and the Decide
  and Interpret pair is harder to see and to write. Expect a lower Interpret rate there, not a rule
  difference.
- In untyped code Predicate, Parse and Render degrade to "Transform", and fallibility is Bounds
  (explicit `raise` in `lo`, callees in `hi`), as `error_flow.rs` already models.
- Class languages (C#, Java) carry roles on the class (Wirfs-Brock) as much as on the method.
  Role by placement on a model node covers that without a class-level taxonomy.

CSS, HTML, markdown, TOML and `.grmb` units are NotApplicable on every axis, so by 4.2 of the
universal model they produce no findings and no Unresolved.

## 8. Incremental design

Every step is independently shippable and each later step is gated on the measurement of the one
before. Points use the scale of the other audits.

| Step | Change | Where | Rule ids | Points |
|---|---|---|---|---|
| 0a | Confirm the three COH002 behaviours of 4.2 with fixtures (the remedy's caller; a shell claim; the guard-clause twin) | `crates/grimble-check/tests/it/` | none | 2 |
| 0b | Match `[coh]` vocabulary on the resolved symref or qualified path; keep last-segment matching only for unresolved callees; print the list sizes in the check summary | `grimble-check` (`config.rs`, `coh002.rs`) | COH002 version bump | 3 |
| 1 | `gob_ir::profile`: `UnitProfile`, `DecisionSite` with `DecisionKind` and one weight function; port COH002's decision finder and NEAT031's weight onto it; no verdict changes (golden files must not move) | `gob-ir`, callers in `grimble-check`, `grimble-lints` | none | 8 |
| 2 | Show the profile: a block in `grimble explain UNIT`, `--roles` on `grimble graph`; publish the histogram for this repository in a follow-up audit | `grimble` | none | 3 |
| 3 | COH002 reads `DecisionKind`: Guard and Dispatch are not decisions, Interpret is not a decision, dependents come from control dependence with early non-error exits included | `grimble-check` | COH002 version bump | 5 |
| 4 | Tight idioms: Memoize, Retry, Bracket, Guarded act recognised; COH002 reports them under a distinct anchor and message, and a knob `[coh] idioms = ["memoize", "retry"]` lists the ones a project treats as clean | `gob-ir`, `grimble-check` | COH002 | 5 |
| 5 | Role by placement: `attr role` (`core` or `shell`) on nodes through `grimble_check::layers`; NEAT015 core-calls-shell over Must call edges (P+, Unresolved on May); a unit owned by a core node with effect `lo` above honest fires NEAT010 with the node as the claim | `grimble-check`, `grimble-lints` | NEAT015, NEAT010 | 8 |
| 6 | Deprecate per-unit `grimble:shell` (DSL deprecation finding, as D120 did for the older spellings); keep `grimble:core` as a public-API contract | `gob-directives` | DSL | 2 |
| 7 | Optional: profile ratchet against `--base` (extend NEAT037 from effect class to decision kind and peer ratio) | `grimble-check` | NEAT037 | 5 |
| 8 | Optional: waypoint kind against profile for impl chains | `grimble-bind` or `grimble-check` | one PLAN id | 5 |

Notes on the choices:

- Annotation or inference: inference for every fact the code contains (the profile), declaration
  only for intent (placement). No new directive, so D120 needs no new row; one directive is retired.
- Rule ids: no new family. Every proposed check fits an existing or reserved id. A `ROLE` family
  would suggest the one-role law this audit recommends against.
- Crate: the profile is a substrate fact used by two grimble crates, so it belongs in `gob-ir`
  beside `defuse`, `effect_class` and `error_flow`, with per-language syntax tables in `gob-symbols`
  as `def_use.rs` has them. Judgement stays in `grimble-check` and `grimble-lints`.
- Migration: step 1 is behaviour-preserving. Steps 3 and 4 change COH002 in both directions (fewer
  findings on Interpret and idioms, more on guard-clause twins), so they ship behind a rule version
  bump, with the before and after counts for this repository in the changelog fragment and a
  `baseline` for projects that adopted the old version.
- Cost at run time: one more linear walk per unit over a term that is already folded and a def-use
  graph that is already built; peer or external needs the symbol graph that `callee_effects` already
  loads. The COH report cache key gains a profile version tag.
- Severity: the model has only Error, Unresolved and off. Steps 5 and 7 ship off by default until
  the precision ledger has a rate for this repository.

What to measure at step 2, because it decides everything after it: the share of units whose
`roles.lo` is one pattern, several, or empty; the share of decisions by kind; the share of COH002
Unresolved that is due to method calls on unknown receivers. If single-pattern units are a small
minority, as the stereotype literature suggests they will be, that settles the one-role question
with this repository's own data.

## 9. Recommendation

1. Do not adopt "each function is exactly one role" or a role-by-role call matrix. The idea is IOSP
   and method stereotypes under another name; both report that real units carry several roles, the
   strict form bans every branch from a delegator, and the only reliable way to satisfy it is
   mechanical extraction.
2. Do adopt the taxonomy as vocabulary and as one shared fact: the five-axis unit profile in
   `gob-ir`, shown in `grimble explain` and `grimble graph` before anything judges it.
3. Fix COH002 before adding anything. Its remedy produces a caller that fires, its shell claim
   cannot be verified, and the guard-clause spelling escapes it. Separating Guard, Dispatch,
   Interpret and Decide, and reading dependents from control dependence, fixes all three.
4. Keep COH001 as it is. It counts jobs, which is orthogonal to roles, and no role rule subsumes it.
5. Give the effectful idioms (Memoize, Retry, Bracket, Guarded act) tight structural definitions so
   that they are named shapes with a per-project knob instead of anonymous `accept` exceptions.
6. Declare roles by placement only: `attr role` on model nodes, checked by NEAT015 (core calls
   shell). Retire per-unit `grimble:shell`, which has no falsifier and no users.
7. Do not build a control-flow role model. The role graph is derivable, so derive it, print it and
   ratchet it. If an architecture-level flow claim is wanted, it is an impl chain, and the missing
   check there is waypoint kind against profile.
8. Gate each step on numbers from this repository. Steps 0 to 2 of section 8 are about 16 points and
   change no verdict; they produce the histogram that says whether steps 3 to 8 are worth their
   remaining 30.

## 10. Open questions for the owner

1. Is Interpret (a branch on one named call, no operator, effects in the arms) acceptable as clean
   under COH002? It makes `if path.exists() { remove(path) }` clean. The argument for: there is no
   logic left to test apart from the effect. The argument against: check-then-act races hide there,
   which is a different rule's subject.
2. Should the Guard kind require an error exit, or any early exit? Error-only keeps the guard-clause
   twin of a decision firing; any-exit keeps today's behaviour and today's hole.
3. Is NEAT016 (IO in leaf) still wanted? As named it opposes functional core and imperative shell.
4. Should `attr role` take more than `core` and `shell`? `entry` is the one further value with a
   rule waiting for it (NEAT030).

## 11. What this audit did not do

- No `grimble check` run and no build: the machine budget ruled out compiling the workspace. The
  COH002 behaviours in 4.2 are read from the source and the existing tests, not reproduced.
- No histogram of profiles for this repository; section 8 step 2 exists to produce it.
- The generated docs index (`docs/README.md`, `cargo dev gen docs-index`) was not regenerated and
  does not list this file yet.
- Citations marked "from memory" in section 12 were not fetched.

## 12. Outside work

Fetched or searched for this audit:

- Ralf Westphal, "IOSP 2.0": an integration is "a function composed only of calls to functions in
  the same code base", an operation only of calls into another; operators and control structures
  count as calls into another code base.
  <https://ralfwestphal.substack.com/p/iosp-20>
- Stefan Lieser interview, "Three questions about the IOSP": do not apply it dogmatically.
  <https://t2informatik.de/en/blog/three-questions-about-the-iosp/>
- Dragan, Collard and Maletic, "Reverse Engineering Method Stereotypes", ICSM 2006: a taxonomy of
  method stereotypes inferred by lightweight static analysis.
  <https://www.cs.kent.edu/~jmaletic/cs63902/Papers/Dragan06.pdf>
- Stereocode (srcML): the current tool for that taxonomy; C, C++, C#, Java, Python, JavaScript and
  TypeScript; an element may carry several stereotypes. <https://github.com/srcML/stereocode>
- Wirfs-Brock and McKean, role stereotypes (information holder, structurer, service provider,
  coordinator, controller, interfacer); objects often carry more than one. Taken from search
  summaries of "Object Design"; the book itself was not fetched.
- Leijen, "Koka: Programming with Row-Polymorphic Effect Types", 2013: effects as rows with inferred
  row variables, so `map` takes the effect of its argument.
  <https://www.microsoft.com/en-us/research/publication/koka-programming-with-row-polymorphic-effect-types/>
- ArchUnit user guide: layer and onion rules over package dependencies, and `FreezingArchRule` with
  a violation store for gradual adoption (the same idea as `baseline`).
  <https://www.archunit.org/userguide/html/000_Index.html>

From memory, not fetched (verify before citing elsewhere):

- Bohm and Jacopini 1966, sequence, selection and iteration as a basis for control flow.
- M. A. Jackson, "Principles of Program Design", 1975: program structure follows data structure.
- Bernhardt, "Boundaries" (functional core, imperative shell); Seemann, "Impureim sandwich".
- Meyer, command-query separation; Young, CQRS as its architectural form.
- Meyer, design by contract: Validate as a precondition, which belongs to the caller's side of the
  boundary under parse-don't-validate (King).
- Ousterhout, "A Philosophy of Software Design": deep modules, against extraction for its own sake.
- Bieman and Ott 1994 and Weiser 1984, already cited by the COH design.
- The stereotype names of the 2006 taxonomy (accessor, mutator, creational, collaborational,
  degenerate) and any figure for how many methods carry several labels.
