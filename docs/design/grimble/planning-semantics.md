# The .grmb planning layer: semantics, binding, impl chains and ambient faults

> **Status:** draft | **Owner:** grimble | **Audience:** rule author

Sections 12-15 of the [.grmb language specification](grmb-spec.md), moved here verbatim by ticket ~EBGD47R to keep that file under 2500 lines. The section numbers are unchanged, so a citation such as "12.8" or "14.7" names the section below. Sections 1-11 and 16-21 stay in the specification.

## Contents

Normative: sections marked normative state the language or its checks; informative sections explain or record. Implementation status is per file (implemented, partial, planned).

| Sections | File | Purpose | Implementation |
|---|---|---|---|
| 13, 14 | [planning-binding-and-chains.md](planning-binding-and-chains.md) | Planning binding, the V-model, impl chains and required waypoints | implemented |
| 15 | [planning-ambient-faults.md](planning-ambient-faults.md) | Ambient policy, faults, holes, unknown and open sets | implemented |

## 12. Planning semantics

Stated as relations over the model term, in the style of 10;
each failed condition names its rule (section 16).

### 12.1 Sets

- `Sys`, `Act` with `kind : Act -> ActorKinds`.
- `G`, the goals, with `parent : G -> Act + G`; `sub(g)` is g and its
  descendants; `L = { g in G | no variant set at g }` are the leaves.
- `St`, the steps, with `owner : St -> Act + {system}` and
  `Out : St -> P(V)`, a non-empty finite set of variant names; `ok in V`
  is distinguished.
- `Sc`, the scenarios, with `realizes : Sc -> P(G)` and
  `F : Sc -> P(V) + {undeclared}`.
- `Im`, the impls, `Im subset St x (Sc + {*})`.
- `Pg`, the pages, with `Entry subset Pg` and `From subset Pg x Pg`
  (`(a, b)` when `page b { from a; }`).

### 12.2 Goals: refinement, precedence, realization, coverage

- `Req subset G x G` from `requires`; its transitive closure `Req+` must
  be irreflexive (MDL030). Consumers: `frob ticket plan` orders tickets by it
  (blocked-by, 17.6), and `grimble status` shows it; no check reads it
  at run time (a goal is not a state).
- `Covers(s) = L intersect union { sub(g) | g in realizes(s) }`.
- EXHAUSTIVENESS: the scenarios form a match over the goal enum. A leaf
  `l` with `l not in Covers(s)` for every s is UNREALIZED: obligation
  `unrealized_goal`, rule PLAN001 (a planning obligation, not a parse
  error: the design is incomplete, not wrong). EXCEPT the leaves of a
  `one_of` group with at least one realized alternative: the group is
  satisfied (it rolls up with the join, 12.8), so its unrealized
  alternatives carry no obligation (neither PLAN001 nor PLAN005); a group
  with none realized is PLAN018 (D173).
- A scenario that satisfies a goal with children covers the whole subtree
  like a binding `PlaceOrder(_)`; it hides a refinement added later, so it
  is PLAN002 (Warn), for the same reason as the `_` arm (MDL028).

### 12.3 Scenario typing

Let `e` range over chain elements. `Out(e)` is the step's outcome for a
step element and `Out(include s') = Eok(s') + E(s')` for an include
(12.4), where `Eok(s')` is `{ ok }` when some path of s' ends `end ok`,
else empty. A `sorry` element has `Out = Unknown` and adds no `Succ` pair
and no step use. A `sorry` element or terminal makes `E(s)` Unknown only
when `F(s)` is undeclared (a declared `fails with` bounds the hole,
12.4), and a terminal makes `Eok(s)` Unknown when no other path ends `end
ok`. An element with `Out = Unknown` (a `sorry` element, or an include of
a sorry-bodied scenario or of one whose `E` or `Eok` is Unknown) makes
every rule reading its outcome or a pair derived from it Unresolved at
that subject: MDL024, MDL022 after it, MDL023, MDL025 on the pairs it
collects and the handle arms over them, PLAN006 on its pairs, and
PLAN016, AMB004 on a retry targeting it; the set is Unknown as a whole
(D196, D197). A PAIR is `(e, v)` with `v in Out(e)`; patterns match
pairs.

Operators:

| Token | Meaning | Condition (else MDL024) | Effect | Rust / Zig analogue |
|---|---|---|---|---|
| `e -> c` | sequence | `Out(e) = { ok }` | none | plain call |
| `e -!> c` | continue on `ok`, collect the rest | `ok in Out(e)` | `Col += { (e, v) : v in Out(e) \ { ok } }` | `?` / `try` with an inferred error-set union |
| `e => { arms }` | immediate exhaustive match | every `v in Out(e)` matched (MDL022); every arm reachable (MDL025) | arms are typed recursively; nothing is collected by the match itself | `match` / `switch` |
| `handle { arms }` | end-of-scenario exhaustive match | 12.4 | | `catch \|e\| switch (e)` |
| `fails with { ... }` | declared error set | 12.4 | propagation | function returning `!T` / `Result` |
| `include s` | invoke a scenario as a step | include graph acyclic (MDL026) | `Out = Eok(s) + E(s)` | UML include, a call |
| `end ok`, `end err(v)` | terminal | `v in F(s)` if declared (MDL023) | adds to the ending set | `return` |
| `retry [e] max N [within T] [else c]` | bounded loop | 12.5 (MDL027) | | OTP restart intensity (E34) |

Arm matching. The arm for pair `(e, v)` in a `=>` block or a `handle`
is the most specific arm whose pattern matches it: a `pair` (`e.v`,
where `e` is written exactly as a chain element names the step or
included scenario, `customer.pays.declined`, and resolves by 5.3) beats
`v` beats `_`. A `pair` is the ONE spelling of a step-qualified variant:
in patterns, after `verified_by ... for`, and in arm anchors; `grimble
fmt` prints the shortest step reference that resolves (D172). Two arms of equal specificity matching one pair, and an arm that
matches no pair of the block's domain (an unknown variant, a variant not
collected, or one always taken by a more specific arm), are MDL025. Arm
order carries no meaning, so `grimble fmt` may sort arms (section 9). A
`_` arm is accepted and is MDL028 (Warn): it hides a variant added later,
which is exactly the design change this layer exists to propagate.

Chains are typed in one of two contexts: the MAIN chain and the arm
chains of `=>` blocks reachable from it collect into `Col(s)`; HANDLE arm
chains collect into `Colh(s)`.

### 12.4 Error sets, handle and propagation

- If `F(s)` is declared, the error set `E(s) = F(s)` and every
  `end err(v)` in s needs `v in F(s)` (MDL023). If undeclared,
  `E(s) = { v | end err(v) occurs in s }` plus Unknown when a `sorry`
  element or terminal occurs (12.3), counting the implicit ends of
  12.5 (Zig's inferred error set), and nothing propagates.
- Every pair `(e, v) in Col(s)` is HANDLED (a handle arm matches it) or
  PROPAGATED (`F(s)` declared, `v in F(s)`, no handle arm matches);
  otherwise MDL023. A handle arm that matches no pair of `Col(s)` is
  MDL025; a scenario with handle arms and empty `Col(s)` reports MDL025
  on each arm.
- Handle arms cannot nest a handle: every pair of `Colh(s)` must
  propagate (`v in F(s)`), else MDL023. This is Zig's `try` inside a
  `catch` body.
- A propagated variant joins `E(s)`, so `Out(include s)` in an including
  scenario carries it and the includer must handle it in turn: the change
  travels up the include graph until something matches it.

### 12.5 Retry

`retry [e] max N [within T] [else c]` appears only as the tail of an arm
chain (MDL027 elsewhere). It is the one bounded-repeat form; the ambient
policies of 15.1 use the same `max N [within T] else` grammar (D153; OTP
restart intensity, E34).

- TARGET. Omitted, e is the DEFAULT TARGET: for a `=>` arm, the element
  the arm matched; for a handle arm, the element that produced the matched
  pair (one element, else the target must be written: MDL027). Written, e
  must be on the chain path from the start of the main chain to the
  matched element, inclusive (`=>` arm), or precede on every path each
  element that produces a pair the arm matches (handle arm); otherwise
  MDL027. A written target equal to the default is printed without it.
  10 of 12 retries in the repository target the matched element (U2).
- BOUND. `N` is a number of at least 1; `max` is required (an unbounded
  loop is MDL027). `within T` (a time quantity) bounds the whole repeat
  in time as well: the `else` runs when either bound is reached first.
  grmb does not model time (19), so `within` is checked for its type
  (MDL009) and carried to renderings and `bound` claims, not evaluated.
- MEANING. Execution resumes at e; the arm's match is evaluated again; on
  the (N+1)-th arrival at this arm the `else` chain runs instead. Without
  `else`, the default is `end err(v)` where v is the arm pattern's variant,
  and it is never spelled (`grimble fmt` drops an `else end err(v)` equal
  to it); an arm whose pattern is `_` or `unknown` has no single variant, so it
  needs an explicit `else` (MDL027).
  The default end counts toward `E(s)`.
- NO PLACEHOLDER. A chain threads no value (only the outcome flows, and
  the matcher handles it), so grmb has no `$` or `_` placeholder for "the
  element just matched": the default target is the only shorthand (D154;
  E44 shows a placeholder token is contested even where values flow).

### 12.6 Paths, start, succession, termination

- A PATH of s is a sequence of elements from the first element of the
  main chain to a terminal, following links, `=>` arms and, after a
  collecting element, the handle arm that matches the collected pair;
  `include` is one element (its inside is the included scenario's path).
- START: the first element of the main chain is a step whose owner is an
  actor, or an include of a scenario that starts that way (MDL029). The
  TRIGGER is the actor of that first step through leading includes;
  includers are never consulted (D190). A leading `sorry` element or
  include of a sorry-bodied scenario gives an Unknown trigger: MDL029 is
  Unresolved for that scenario (a whole-body `sorry` has no trigger and no
  MDL029, 15.3); PLAN007 (on an impl) is Unresolved only when its kinds
  need the timer/device clause and no scenario using the step has a known
  other trigger, which would make the Warn definite (D199).
- `Succ(s) subset St x St`: `(a, b)` when b immediately follows a on some
  path of s, through a link, into the first element of a matched arm, or
  from a collecting element into the first element of the handle arm that
  matches its pair. Retry adds `(last element of the arm, e)`. `Succ` is
  what SYS015 (13.5) and the sequence rendering (section 17.7) read.
- TERMINATION: the grammar forces every chain to end in a terminal or a
  `=>` block, retries are bounded and the include graph is acyclic
  (MDL026), so every path is finite. MDL026 also reports a chain left
  unterminated by error recovery (a `hole`).

### 12.7 Pages

`Reach = { p | some From-path from a page in Entry reaches p }`. For an
impl clause `on page x`, `Path(x) = { p in Reach | x is reachable
from p by From }`, the pages on some navigation path from an entry to x.
`x not in Reach` is PLAN008 (Warn). The requirement is transitive: the
impl is `bound` only when every page in `Path(x)` is bound (12.8). This is
the mockup's "transitively requires home page, order browser".

### 12.8 Status

DESIGN STATUS is computed per planning entity in the order `declared <
bound < covered` (D151), from the `lo` of the selector answers (6.4); the
same computation over `hi` gives the high status. They differ only where a
selector is May or Unknown, and the JSON carries both as `status`
and `status_hi` (17.1).

- impl and page. `bound` iff the entity has at least one realization
  clause or waypoint (a flat impl is a one-waypoint chain, 14.1), every
  realization or waypoint resolves (a selector non-empty; a `route` or
  `topic` name when the adapter matches at least one site, Unknown
  otherwise, which lands in the high status only; D183), and (impl) every
  page in `Path(x)` of each `on page x` is bound. `covered` iff bound and
  it has OWN EVIDENCE (defined below).
- step use. `Impl(st, s)` is the specific impl, else the `for *` impl,
  else none (status `declared`).
- scenario. The meet of `status(Impl(st, s))` over the steps it uses and
  of every scenario it includes; over no step use and no include it is
  `declared` (the whole-body `sorry` and any all-`sorry` chain, D199);
  `covered` also needs OWN EVIDENCE.
- goal. A leaf: the meet over scenarios that cover it (none: `declared`),
  capped at `bound` without OWN EVIDENCE. An inner goal: the meet over its
  children and the same cap, except that a `one_of` group (exclusive or
  not) rolls up with the JOIN, "any one alternative holds" (D162, E29).
- system and actor: no status; rollup counts only.

`covered` means "verification is bound". OWN EVIDENCE is the set of the
entity's Evidence rows (8.3): one per test unit a `verified_by` selects
or a `frob:tests` names it on, one per `manual` clause, one unit counted
once; a `planned` clause adds none (D200, D202); "has OWN EVIDENCE" means
non-empty. grimble never runs tests (D130); only frob's overlay (17.3)
says `verified`: `covered` and every row passes (D201), verdicts `pass
fail inconclusive error` (SysML, E25) and `not-run`. A test row's verdict
is its latest frob record (frob/tickets.md 9), `inconclusive` when the records
in its WINDOW disagree (flaky, PM049): those whose stored entity
`body_digest` (frob stores the `grimble graph show --json` value,
shared/sibling-contract.md 3.7, on each record) equals the current one, and
whose commit is the newest first-parent commit from HEAD that changed the
test unit's file or a descendant of it (a commit outside HEAD's history
is outside the WINDOW). An entity's "semantic digest" (PLAN022, PLAN052)
is that `body_digest` (D206, D207). Status: the record field is frob work
in ticket ~AMNDCCT; a record without it is outside every WINDOW and never
makes PM048's digests "differ".
A `manual` row instead passes when a passed attestation on a live ticket implementing the entity
or a design ancestor (PM037) carries its anchor
`kind/full-name/verified_by[i]` (9.1) as a fact, else `not-run` (D202).
Status: frob accepts that fact shape and reads it as the row verdict in
ticket ~AMNDCCT (`frob ticket plan --from-design` lists each row; the export's
`plan.manual_rows` names the manual clause indices); with no matching
attestation every `manual` row is `not-run` (D203).

### 12.9 The Laws (rev 2, C10)

The gradual guarantee: adding a hole never turns a Pass elsewhere into a
Fail, and removing a `sorry` never does so without a named finding.

1. A model with holes never reports a vacuous Pass: unresolved subjects
   are Unresolved, not Pass (corpus f15).
2. Each level is optional (C1): a goals-only model reports PLAN001 and
   PLAN005, an impls-only model PLAN013, never an Error.
3. One finding per root cause (C11).
4. A rule that ships Advisory (C35) cannot fail the default gate.
5. Incremental re-check cost is bounded by the touched set (C33).

## Section map

Each numbered section below lives in the file named under it; the numbers are the citation numbers of this document ("planning-semantics.md section N").

## 1 Purpose and scope
In [grmb-spec.md](grmb-spec.md#1-purpose-and-scope).

## 9 The U encoding
In [grmb-spec.md](grmb-spec.md#9-the-u-encoding).

## 10 The formal relation to code
In [grmb-spec.md](grmb-spec.md#10-the-formal-relation-to-code).

## 18 Conformance, example and milestones
In [grmb-spec.md](grmb-spec.md#18-conformance-example-and-milestones).

## 2 Grammar
In [grmb-spec.md](grmb-spec.md#2-grammar).

## 3 Atom vocabulary and argument types
In [grmb-spec.md](grmb-spec.md#3-atom-vocabulary-and-argument-types).

## 4 Extracting a call-site argument
In [grmb-spec.md](grmb-spec.md#4-extracting-a-call-site-argument).

## 5 Symbol-granular grants: `at`, `via`, `provides`
In [grmb-spec.md](grmb-spec.md#5-symbol-granular-grants-at-via-provides).

## 6 Effect transitivity and polymorphism
In [grmb-spec.md](grmb-spec.md#6-effect-transitivity-and-polymorphism).

## 7 Policies, composition and trust ceilings
In [grmb-spec.md](grmb-spec.md#7-policies-composition-and-trust-ceilings).

## 8 Negative guarantees
In [grmb-spec.md](grmb-spec.md#8-negative-guarantees).

## 11 Environments and profiles
In [grmb-spec.md](grmb-spec.md#11-environments-and-profiles).

## 13 New and changed rules
In [grmb-spec.md](grmb-spec.md#13-new-and-changed-rules).

## 14 Prior art and implementation split
In [grmb-spec.md](grmb-spec.md#14-prior-art-and-implementation-split).

## 15 Worked examples index
In [grmb-spec.md](grmb-spec.md#15-worked-examples-index).

## 16 Rules
In [grmb-spec.md](grmb-spec.md#16-rules).

## 17 Graph JSON, the frob join and renderings
In [grmb-spec.md](grmb-spec.md#17-graph-json-the-frob-join-and-renderings).

## 19 Open questions
In [grmb-spec.md](grmb-spec.md#19-open-questions).

## 20 The model and the substrate
In [grmb-spec.md](grmb-spec.md#20-the-model-and-the-substrate).

## 21 What frob gets from the model
In [grmb-spec.md](grmb-spec.md#21-what-frob-gets-from-the-model).
