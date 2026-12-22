# Rule family: COH function cohesion

> **Status:** draft | **Owner:** grimble | **Decisions:** D59, D60, D118, D120, D121 | **Audience:** rule author | **Implementation:** implemented

One purpose: the COH family (one job per function, effects, abstraction levels, vocabularies). Normative; implemented in grimble-check.

Split from [rule-families.md](rule-families.md) (ticket 01M962VX1CWZTAKRDFXDBDATY2); the section numbers are unchanged, so a citation of "rule-families.md N" names the section below. Other sections: see the [index in rule-families.md](rule-families.md#contents).

## 2. COH: function cohesion

### 2.1 Purpose

Provenance: accepted direction, owner questions 2026-10-08: "enforce a one
job per function rule, where we don't mix logic; how would you detect
that in the cross-language linter?" and "do we account for Python being
typed or untyped; will we ever mark something decidable as undecidable
because of types?" Builds on shared/universal-model.md (Bounds, May/Must,
section 4.6 annotate-or-opaque), section 1 of this file (effects, NEAT010-019,
NEAT031) and grmb-spec.md (layers). Reviewed by the formal review of 2026-10-08
(notes/review/formal-review-2026-10-08.md, section 5), whose findings
are applied here; citations are in its section 7. Beck's Composed
Method could not be fetched and is related work only.

"Does one thing" is not a syntactic property, so no single metric
decides it. It is decomposed into four signals, each a computable
question over U with Bounds, each its own rule so a finding says which
kind of mixing it saw. All are P+ (fire only on proof), report
Unresolved between their bounds. COH001-COH003 are Advisory until
measured precision (the precision ledger, N16) clears the ceiling: the
evidence is weak (five voices, no data; C21 is 0.5 percent and C23 0.4
percent of mined review comments), so Warn is earned, not defaulted. The
Bounds design is unchanged.


### 2.2 Rules

| Id | Mixing | Question over U | Needs |
|---|---|---|---|
| COH001 | independent jobs | the body's statements split into two or more data slices that share no variable other than parameters (output slices, Bieman and Ott 1994; Ott and Thuss 1993) | binders and refs (F2), def-use within the body, may-alias |
| COH002 | decision with effects | the unit both computes decisions (branches whose conditions depend on computed data) and performs effects in those branches, and is not marked `frob:shell` or `frob:dispatcher` (functional core, imperative shell; extends NEAT014-016) | effects capability, def-use; effect methods and trivial tables come from the `packs/core-effects/atoms.toml` registry |
| COH003 | mixed abstraction levels | the callees span layers further apart than `[coh] max_level_spread`: domain-level calls next to helpers of a lower project layer in one body (built-in operators and std string/slice methods are layer-neutral) (single level of abstraction; related to Beck's Composed Method) | apply_targets, layer of callee from the grimble model or module depth |
| COH004 | mixed vocabularies | identifiers and callees cluster into disjoint domain vocabularies (after the class-level conceptual cohesion of Marcus and Poshyvanyk 2005, applied to functions) | syntax; Advisory only (a heuristic, never Warn) |

NEAT031 (dispatch-site-owns-logic) stays the dispatcher-specific case.
COH adds no directive (section 2.4). A unit with a declared role
(`grimble:shell`, `grimble:core`) is judged against its role, so an
imperative shell may mix decisions and effects; the role claim itself is
verified by the effects rules. A unit that mixes on purpose without a
role (an intentional dispatcher, a deliberately fused hot loop) takes an
exception on the specific finding (`accept` with a reason, shared/rules.md),
which is visible, counted and expires; there is no opt-out marker.

#### COH001 with bounds

Definition (output slices, Bieman and Ott 1994): the outputs of a unit
are its returned values (each component of a returned tuple or record
separately), the parameters it writes, and each non-trivial effect it
performs. A job is a group of output slices connected by shared
statements; COH001 counts the groups.

The dependence graph is the program dependence graph (Weiser 1984;
Ferrante, Ottenstein and Warren 1987), not def-use alone:

- Statement granularity: a simple statement is a node; a compound
  statement's condition is a node and every statement in its body is
  control-dependent on it.
- Edges: data dependence (a read reached by a write, including every
  reaching definition across branches) and control dependence (a
  statement on its guarding condition). Both are Must: Must means a
  static dependence, not a certain execution.
- May edges are reserved for what static dependence cannot see:
  aliasing and heap writes, mutation through a method call on a
  parameter, closures captured by reference, dynamic attributes
  (`setattr`, `**kwargs`), and calls whose effects are unknown. The May
  edge set must be complete; an Unknown resolution widens to "may touch
  anything reachable" (it is never dropped; formal review H1).
- Glue: a parameter connects nothing only while no statement writes it
  or may write it; a written parameter is an output and its writes are
  ordinary edges.
- Trivial statements (calls in a configured vocabulary: logging,
  metrics, asserts) are removed before counting and add no edges, so
  logging never glues two jobs together (removing one can split a
  component; that is intended). A slice with no output is dead code,
  left to a dead-code rule. Slices below `[coh] min_slice_statements`
  do not count.

Let `k_must` be the number of groups using only Must edges and `k_may`
the number when every May edge also connects. Adding edges only merges
groups, so `k_may <= k_true <= k_must`: `lo = k_may`, `hi = k_must`.
COH001 fires when `lo >= 2` (two jobs in every completion of the May
edges), is clean when `hi <= 1`, and is Unresolved otherwise with the
May edges as witnesses ("these two parts look independent unless
`self.cache` aliases `buf`").

The fix COH001 suggests is the slice extraction itself (an extract-unit
edit per group), the slice-based extract-method refactoring of
Tsantalis and Chatzigeorgiou 2011.

#### Cross-language

Every input is a universal capability, so the rules are written once
(`applies = universal`, shared/rules.md) and run wherever the adapter
declares the capabilities: def-use needs F2, COH002 needs `effects`,
COH003 needs `apply_targets` and a layer source. A language without the
capability gets Unresolved with the missing capability named, never a
silent pass (Theorem 3).

The COH003 layer source (`grimble_check::layers`) is tried in this order
and the two are never mixed, because their scales are not comparable:

1. The grimble model. A `node` with `attr layer = N;` and `owns SEL;`
   puts every function defined in a file the selector surely matches on
   layer `N`. Nodes with a missing, non-numeric or repeated-different
   layer, or an unparsable selector, are skipped with a warning. A file
   owned by nodes with different layers has no layer. Once the model
   declares any layer it is the sole source: files it leaves out stay
   unplaced instead of falling back to depth.
2. Module depth, only when the model declares no layer. A deeper
   directory is a lower layer: the deepest file sits one above the
   primitive layer, each directory level up adds one, and equal depths
   share a layer. When every file has one depth (a single-module repo)
   depth says nothing and nothing is placed.

A callee is mapped by its last path segment to the layer of the files
defining it. A name defined in no walked file is external (a library call)
and is ignored; a name defined on several different layers, or in a file
no layer places, is left out: it cannot prove a spread, so it never fails
or warns (the names are logged at debug level). Built-in operators (`[]`,
slices) and std string/slice methods (`find`, `trim`, `strip`) are
layer-neutral, as is a method call on any receiver other than
`self`/`this`/`cls`; test files are not judged.


### 2.3 Knobs

Ownership note: grimble. The COH rules live beside NEAT in grimble-lints (they
judge code structure, not work accounting; docs/design/shared/charter.md section 1), with
knobs under `[coh]` in `grimble.toml`. frob runs them only through the
sibling protocol.

COH004 is a registered rule (`src/rules/coh004.rs`) run by the same pass. It is a heuristic with no knobs yet; because the severity model has no Advisory (rules.md 6.1.1) it reports each disjoint-vocabulary unit as Unresolved (reason `heuristic:vocabularies`), never as an Error. Test files and `#[test]`/`#[cfg(test)]` units are not judged (as for COH003): a test splits into fixture scaffolding and subject by design. The report cache key carries a `coh001-v4` tag.

Status: COH001 is a registered rule (`grimble-check`, `src/rules/coh001.rs`) run by the same
pass as COH002 and COH003 (`coh_pass::analyze`). Its knobs are `[coh] min_slice_statements`
(default 2) and `[coh] trivial`, which adds to COH001's built-in logging vocabulary. COH002 is a registered rule (`grimble-check`, `src/rules/coh002.rs`) run by
`grimble check`. COH002 decides what is an effect from the language's effects capability
(`gob-caps`, `src/effects.rs`, tables derived in `gob-ir`, `src/effects_capability.rs`), which classifies a call from its qualified path: `fs.write`,
`os.remove`, `subprocess.run` are effects, `console.log`, `logging.info` are trivial. Every fact
the capability holds is registry data: IO qualifiers from the fs/net/process atoms, and the
non-atom `coh002.methods`, `coh002.qualifiers` (persistence modules such as `sqlite3`,
`localStorage`), `coh002.trivial.qualifiers` and `coh002.trivial.names` vocabulary classes of
`packs/core-effects/atoms.toml`. A call the
capability cannot place (an aliased or imported bare name, an unknown receiver) leaves the verdict
Unresolved, and so does any language without an effects capability. The `[coh]` table holds two
keys, `effect_calls` and `trivial`: project overrides that add to the capability (matched on the
callee's last path segment); both default to empty, a name in both lists is trivial. Unknown
`[coh]` keys are rejected. The registry (`packs/core-effects/atoms.toml`) is the single source of the COH002 effect methods
and trivial tables; grimble-check holds no copy. The capability itself lives in grimble-check until
the adapters declare the `Effects` capability themselves.
The `[coh]` table also holds `max_level_spread` (default 1), the largest layer distance
COH003 tolerates between the callees of one unit; `min_slice_statements` (default 2) is the COH001
floor for a component to count as a job. COH003 is registered and runs in the same pass as COH002
(`coh_pass::analyze`): the pass first folds every file, collects the functions each defines, asks
`layers::coh003_options` for the callee layers (grimble model first, module depth otherwise),
then judges each unit. A repo where no layer source places a callee (no layered model node and
every file at one directory depth) raises no COH003 finding; the unplaced callees are only
logged at debug level. Callees that no walked file defines (`console.log`, library calls) are
external and never placed. The
report cache key carries a `coh001-v3` tag, the COH001 and COH002 vocabularies
`min_slice_statements` and `max_level_spread`, so a change to any of them (or to a `.grmb` file, which is part of the
walk digest) recomputes the report. Every cached grimble report (binding, architecture,
PATH-family, COH and LOG) is also keyed on a digest of its rule table (id, version, severity,
gates, nature, applicability), so adding or re-versioning a rule misses stale reports. A unit carrying a `grimble:core` or `grimble:shell`
directive on its function is judged against that role (COH002 reads it from the
directive; a unit with no directive is judged as written). Both on one unit is a
conflict and the stricter `core` wins. A `grimble:shell` claim is reported as
Unresolved until an effects rule verifies it.


### 2.4 Decided

#### Consequences

- New capability fields: `dependence(unit)`, the data and control
  dependence graph with Must/May edges (F2),
  `type_precision` on every type-dependent answer, Unknown reason
  classes (extending the typed Unresolved reason of ~YR7MCXF, D106).
- Python adapter: a bound-tool importer for ty or pyright types
  (hullbreach platform already has `ty.toml`); TypeScript: tsc types;
  C#: Roslyn semantic model through the dotnet adapter (shared/code-model.md).
- COH001-004 ship after the GRL executor so they are written in GRL
  where expressible (D76); COH001's component counting is a catalog
  relation (`slices(unit)`) the executor exposes.

#### Directive admission (D120)

Directives are the comment DSL every product reads, and each one is
something a user must learn, an agent must emit correctly and a parser
must keep. The same discipline as verb admission (shared/cli-contract.md 4.0, D104)
applies: a directive exists only if it passes all three tests, and a
registry test fails when a registered verb has no row naming them.

1. Not derivable: it states a fact the tools cannot compute from code,
   config or the model (a framework entry point that gob-frameworks
   detects is not a directive; an effect claim on an unanalysable body
   is).
2. Not an exception: if its only effect is to silence one rule at one
   place, it is an `accept` exception on that rule (shared/rules.md:
   reason, owner, expiry, counted), never a dedicated marker.
3. Consumed: at least two rules consume it, or it is a claim that a rule
   verifies (VERIFIED, CONTRADICTED or UNVERIFIED, section 1.2).

Namespace rule, restated: a directive is namespaced by its consumer.
Work accounting (tickets, todos, doc and test bindings, exceptions) is
`frob:`; claims about the design of code (effects, roles, model
bindings) are `grimble:`; design-system verdicts are `crunk:`. The
previous placement of claim verbs under `frob:` (shared/code-model.md section
4) is reversed: frob never consumes them.

Applied to the current registry (docs/design/shared/code-model.md section 4 milestone-2
table, docs/design/grimble/binding.md section 12 binding verbs):

| Verb today | Decision | Why |
|---|---|---|
| `frob:effects <set>` and `grimble:effect ATOM because` | merge into one `grimble:effects <set> [because "..."]` on a unit or a model node | the same claim about the same atom registry in two namespaces; consumer is grimble |
| `frob:pure`, `frob:honest` | drop (aliases) | two spellings of `grimble:effects none` and `grimble:effects honest`; one spelling per fact |
| `frob:core`, `frob:shell` | keep as `grimble:core`, `grimble:shell` | role claims consumed by NEAT014-016, COH002 and verified by the effects rules |
| `frob:dispatcher` | drop | its only effect is to silence NEAT031: an `accept` exception |
| `frob:trusted` | drop | an unverified claim the owner owns is an `accept` on the UNVERIFIED finding, with a reason and expiry |
| `frob:idempotent` | drop | the claim is discharged only by a `frob:tests` binding of kind `idempotent`; that binding already states it |
| `frob:hook [kind]` | drop, inferred | framework entry points come from gob-frameworks (`entrypoints`); an undetected framework is a gob-frameworks gap, bridged meanwhile by `accept` on NEAT030 |
| `frob:calls <symref>...` | keep as `grimble:calls` | not derivable (dynamic call targets); consumed by gob-ir resolution for every rule that reads call edges |
| `grimble:binds`, `grimble:node`, `grimble:channel`, `grimble:boundary` | keep | model bindings, not derivable, consumed by the SYS and binding rules |
| `frob:ticket`, `frob:todo`, `frob:doc`, `frob:tests`, `frob:describes`, `frob:waive`/`accept`/`defer`, `frob:quote` | unchanged here | accounting; reviewed separately against the same three tests |

Net: eight claim-verb spellings become three (`grimble:effects`,
`grimble:core`, `grimble:shell`) plus `grimble:calls`. Old spellings
parse for one minor release with DSL deprecation findings and an
automatic fix, then go.

#### Purity and honesty: inferred first, claimed only where inference cannot reach (D121)

Owner question 2026-10-08: "can we detect purity; is a purity or
honesty directive useless?" Definitions (notes/research/neatness.md
PF-1): pure = no effect at all (`none`); honest = touches the outside
world only through its parameters (it may mutate what it is given,
never globals, clock, randomness, IO or singletons).

Detection is the effects capability of section 1.2: `effects(unit)`
returns Bounds{lo, hi}. lo is what the body provably does; hi is the
closure over every callee, where an unresolved call, an opaque body
(FFI, `unsafe`, `eval`, reflection), a dynamic site (docs/design/shared/universal-model.md section 10) or an
external symbol without a vocabulary entry widens hi to `any`.

- Proven pure: hi = none. Proven honest: hi contains only effects on
  storage reachable from parameters (`writes(param)`), which needs the
  may-alias facts of section 2.2 to tell a parameter from a global.
- Proven impure or dishonest: lo exceeds the class.
- Otherwise Unknown, with the widening call sites as witnesses.

So yes, purity is detectable wherever the call closure is resolvable,
and every unit gets an inferred class with no annotation: in Rust most
safe code resolves (with a vocabulary for interior mutability: `Cell`,
`RefCell`, atomics, `static mut`); in C# and Java most of it does with
types; in Python and TypeScript precision follows docs/design/shared/universal-model.md section 10 (checked
types resolve dispatch; `Any` and dynamic attributes widen).

What an annotation adds, and why it passes D120's tests:

1. A boundary where inference cannot reach. A body that is FFI,
   generated, reflective or dynamically dispatched leaves every caller
   Unknown. A `grimble:effects none` claim on that boundary lets the
   callers' answers be computed as conditional answers: a caller is
   reported pure "assuming the claim at X" (reason `assumed:<claim>`),
   so honesty holds (Theorem 3: an answer derived from an unverified
   claim carries it as a premise, and a false claim can never produce
   an unconditional clean). The claim itself stays UNVERIFIED unless the
   body becomes analysable. Conditional answers count as clean in check
   and CI and as Unresolved at the release gate, like the human tier
   (crunk.md 4.1). This is the main use.
2. A contract on public API. A library promising its users that a
   function is pure states it; CONTRADICTED is an Error the moment a
   change adds an effect, at the function, not at some distant caller.

What it is not needed for: keeping an inferred-pure function pure.
That is a ratchet without annotation: NEAT037 (effect-row-widening)
fires when a unit's inferred class gets worse against the base branch
(`--base`), so a pure helper that starts reading the clock is caught in
review with no comment in the source. Projects that want the inferred
classes visible get them from `grimble explain UNIT` and the effects
column of `grimble graph show`.

Consequences: `grimble:effects` stays (one verb, D120) and its typical
density is low: boundaries and public contracts only. NEAT011
(effects-undeclared, off by default) must not require annotations on
units whose class is already proven; it applies only to public units
whose inferred class is Unknown, which is exactly where a claim helps.
A rule PURE-candidate is not added: "this function could be pure" is
just its inferred class, shown, not a finding.


### 2.5 Open

None recorded. COH001 to COH003 stay Advisory until the precision ledger
(N16) clears the ceiling.
