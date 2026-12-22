# 03. The GRL v2 core

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

Status: design, pre-v1, nothing here is implemented. This chapter is the normative core; chapter 04 chooses the
surface syntax, so rules in this chapter are written in the chosen surface (form A) and explained.

GRL v2 evolves GRL v1 (`docs/design/shared/grl-spec.md`). It does not replace it. v1 already has the hard part
right: a three-valued semantics with an information order, per-relation (lo, hi) structures, interval counts,
conditional answers and a budget. The v2 changes are few and structural:

| v1 | v2 | why (section) |
|---|---|---|
| `polarity P+/P-/P0/Pn/Pc` header | `for ... forbid/require` | the header was a formula-shape label users got backwards (3.1) |
| `def`, side relations, `knob` as three mechanisms | one `let` (typed, stratified derived relation) plus `table` for data | one concept for reuse (3.4) |
| `count` over kinds only | `count/sum/min/max` with `by` grouping over any relation | audit gap 7 (3.5) |
| scalar and string sorts | declared lattice sorts and dimensioned quantities | FLOW labels, UNIT (3.3) |
| `reaches ... within N` | regular path expressions, walk semantics | CYCLE, FLOW, VMOD (3.6) |
| fix parsed, never applied | fix is a linear span rewrite with a checked postcondition | audit gap 1 (3.8) |
| per-rule severity header ignored | severity honored; `must_measure` and `rollup` removed | audit D3 |
| no native twin | every std rule carries a GRL form, parity-tested | chapter 06 |

What does not change: no user-defined recursion, no side effects, NotApplicable decided per (rule, language) from
the capability matrix, `explain` with a `## Remedy`, mandatory examples.

## 1. Abstract syntax

Surface spelling is chapter 04. The abstract syntax is what the checker and planner see.

```
Rule      ::= id, slug, severity, scope, subject, body, report, fixes, examples, explain
scope     ::= lang-set | role-set | applicability-predicate
subject   ::= for x : Kind [ where Cond ]            -- what "applies to" means (subject accounting)
body      ::= forbid Cond | require Cond             -- exactly one
Cond      ::= Atom | not Cond | Cond and Cond | Cond or Cond
            | exists y : Sort [ where Cond ] . Cond  -- "some"
            | forall y : Sort [ where Cond ] . Cond  -- "no" is not exists, "all" is forall
            | certainly Cond | possibly Cond          -- positive positions only
            | Cmp(Agg, Agg) | Pred(Term*)
Atom      ::= Term = Term | Term in Set | Rel(Term*) | x.field op Term
            | x REACHES y VIA PathRe [ within N ]     -- closure atom
Agg       ::= count | sum | min | max  over  ( y : Sort [ where Cond ] [ by Term* ] . Term )
PathRe    ::= edge-label | PathRe PathRe | PathRe '|' PathRe | PathRe '*' | PathRe '+' | PathRe '?' | '(' PathRe ')'
Let       ::= let name ( params ) : Ret = Cond | Term | RelationBody        -- derived, stratified
Table     ::= table name ( col : Sort, ... ) [ from config.key | rows ... ]  -- data, including knobs
Report    ::= report x [ at Term ] message-template [ fix FixRef ]
Fix       ::= fix name { replace Span with Template | delete Span | insert at Pos Template } guard Cond
Example   ::= example (fire | clean | unresolved | notapplicable | known-gap | fixed) { source, markers }
```

Notes on what is deliberately absent: no function symbols over nodes (only scalars from fields and tables, so the
universe stays finite), no user recursion, no assignment, no mutation, no I/O, no time, no randomness.
Host functions (`glob`, `slug`, `resolve`, `digest`, `parse_semver`, `contrast`) are a closed, versioned,
total, pure set declared by the product (section 3.7), not defined in GRL.

## 2. What a rule means

A GRL rule is a decision procedure over a finite structure that returns, per subject, one of five outcomes.

```
outcome ::= Fire | Unresolved(reason) | CleanAssumed(claims) | Clean | NotApplicable
```

### 2.1 Structures

A structure `S = (U, K, R, F)`:

- `U` finite universe of nodes (syntax nodes, files, model nodes, tickets, config rows),
- `K : Kind -> (lo, hi, open)` the node sets per kind (lo certainly members, hi possible members, `open` true when
  the adapter could not enumerate, as in v1 Bounds),
- `R : Rel -> (R_lo, R_hi)` per relation with `R_lo <= R_hi`; Must edges in lo, May edges in hi minus lo,
- `F` total field functions from node to scalar-or-Absent. `Absent` is not a value: a field read of an Absent
  field is Unknown (never `false`), the Rego pitfall (rego `!=` over undefined silently not firing).

The adapter hypothesis (v1 H): the true relation lies between lo and hi. Rule answers are about what is certain
or possible under H.

### 2.2 Three-valued semantics and dual evaluation

Values `{No < Unknown < Yes}` with Kleene strong connectives (and = min, or = max, not swaps Yes/No), quantifiers
as big and/or over `U`. This is v1 7.0 unchanged. v2 adds an implementation fact that v1 left implicit:

> Kleene evaluation of a formula over an (lo, hi) structure equals two classical evaluations of its negation
> normal form: a *certain* pass that reads positive atoms from `lo` and negated atoms from `hi`, and a *possible*
> pass that reads positive atoms from `hi` and negated atoms from `lo`. Yes = certain; No = not possible;
> Unknown = possible and not certain.

Consequences, all measured in `experiments/grl_toy.py.txt` E1 (3000 random formulas, depth 2 to 4, three nodes,
at most twelve undecided facts, compared with a brute-force oracle that enumerates every completion between lo and hi):

- Direct Kleene and the dual passes agreed on all 3000 (0 disagreements). They are one semantics.
- Never unsound: 0 formulas answered Yes when some completion is false, 0 answered No when some completion is true.
- Incomplete in the expected, bounded way: 22 of 3000 (0.73 percent) answered Unknown where every completion
  agreed. The textbook case is `P(x) or not P(x)` with `P(x)` undecided: Kleene says Unknown, the truth is Yes.
  Gap by depth: 0.20 percent (depth 2), 1.08 percent (depth 3), 0.91 percent (depth 4).
- 314 of 3000 formulas are genuinely Unknown under the oracle, so the K3 answer is tight on the large majority of
  undecided inputs.

Decision (for/against in 3.9, D2): keep Kleene and accept the gap, because a sound answer that errs toward
Unknown is the fail-closed direction (an Unknown is surfaced, never a silent clean) and exact certain-answer
computation is coNP-hard for general queries (Imielinski and Lipski 1984; Libkin 2016). The planner may later
close common correlated cases by syntactic rewriting (`p or not p` to true) without changing the semantics.

The two-pass view also gives the executor shape: a rule compiles to one classical plan run twice with different
relation views, so the engine needs no three-valued operators. This matters for the parity story (chapter 06):
the native Rust rule and the GRL rule both consume (lo, hi) pairs.

### 2.3 `forbid` and `require`: polarity without a header

v1 used a header `polarity P-` (where describes the bad thing) or `P+` (where describes the good thing), and
three more shape labels. v2 states the intent directly:

```
rule TODO001 "bare-work-marker" {
  for c: Comment where c.marker in {"TODO","FIXME","XXX","HACK"}
  forbid not exists d: Directive where d.kind = "todo" and d owns c
  report c "bare {c.marker}; attach it to a ticket or remove it"
}
```

Semantics. Let `subj = { x in K(kind) : Cond_filter(x) }` evaluated under K3 and `body(x)` the body condition.

- `forbid C` fires on subject `x` when `C(x)` is Yes, is Unresolved when `C(x)` is Unknown, and is Clean when No.
- `require C` fires on `x` when `C(x)` is No, is Unresolved when Unknown, and is Clean when Yes.

So `require C` is exactly `forbid not C` and the compiler may normalize to the second; the two spellings exist
because authors think "every service must declare an owner" and "no service may lack an owner" differently, and
the error message (section 6 of chapter 04) uses the author's own spelling.

Subject accounting (the denominator behind "this rule checked N things", used by `must_measure` removal and by
the coverage reports): the subject set `for x: Kind where Filter` is the denominator. The filter is evaluated in K3
too: a subject that is Unknown to belong contributes its body answer capped at Unresolved. NotApplicable and
zero-subject are distinct: zero subjects with a known-complete kind (`open = false`) is Clean with count 0; zero
subjects with an open kind is Unresolved(`incomplete-universe`).

Why this removes P0, Pn and Pc. In v1 they are formula shapes (P0 is a bare predicate, Pn a counted shape, Pc a
conditional shape). Under v2 they are all `forbid` or `require` over a body that is a comparison of aggregates or
a certainty-wrapped condition. No separate header is needed because the evaluator only ever needs the outcome map above.

### 2.4 Conditional answers: `certainly` and `possibly`

Kept from v1, restricted to positive positions of the body (GRL017). `possibly C` is `C` read on `hi`, `certainly C`
is `C` read on `lo`. A finding that depends on an `assumed:<claim>` reason yields `CleanAssumed` or a Fire capped
at Advisory. They are the only non-monotone constructs in the language, and their restriction to positive
positions is what keeps the refinement property: if more facts become known (lo grows, hi shrinks), no Fire
turns into Clean without cause and no Clean turns into Fire except through `certainly/possibly`.

### 2.5 Outcome rollup as a lattice

Per-rule and per-run rollup uses the finite chain

```
Clean  <  CleanAssumed  <  Unresolved  <  Fire         (NotApplicable is the identity, not a point on the chain)
```

with join as the rollup. Join is associative, commutative and idempotent. Consequences: the order of subjects,
files, shards and threads cannot change the rollup; incremental re-evaluation can recompute only changed subjects
and join with the cached rest; and `--changed` runs are sound (a partial run's rollup is a lower bound of the full
one, never a higher one). Fire dominates Unresolved because a definite violation must not be hidden by a
neighbor that is merely unknown. This is the same argument as abstract interpretation's join of control paths
(Cousot and Cousot 1977), used here with a four-element chain, which is why we do not need a Galois connection
(chapter 01, section on lattices).

### 2.6 Provenance

Each Fire and Unresolved carries a why-provenance: the set of base facts and Unknown facts it depends on, as a
semiring annotation (Green, Karvounarakis, Tannen 2007) using the sets-of-sets semiring (which-provenance
sufficient for `rule why`). It is computed lazily, only on `explain` (Souffle's lazy proof trees, chapter 02), by
re-running the plan with provenance tracking for the one subject. `explain` for a Clean subject is the negation
case ("why not a violation"), which is the question users ask most and Souffle calls `explainnegation`.

## 3. Types

### 3.1 Sorts

Four families of sort. A sort is closed: a rule cannot invent one, a pack may declare lattice sorts (3.3).

| family | members | operations |
|---|---|---|
| node kinds | `Comment`, `Fn`, `Service`, `Requirement`, ... declared by adapters in the catalog | equality, field access, relations |
| scalar | `Bool`, `Int`, `Dec` (18 places), `Str`, `Path`, `Glob`, `Regex` (literal only) | comparison, `~`, `in` |
| lattice | declared `lattice Label { Public < Internal < Secret }` | `<=`, `join`, `meet`, comparison only through these |
| quantity | `Q[dim]`, for example `Q[ms]`, `Q[px]`, `Q[ratio]` | arithmetic checked by dimension |

Fields have a fixed sort and a nullability: a field is `required` (the adapter always supplies it for that kind) or
`optional` (may be Absent, reading it is Unknown when Absent and the rule says `unresolved when absent`). The
catalog (`rule words`) is the single source for the kind and field table; the spec's hand-maintained table (audit
docs gap) goes away.

Metavariables in snippet patterns are typed by the syntactic position they occupy (expression, statement, name,
type, sequence). Repeated metavariables mean structural equality (v1; Angluin pattern language, already cited in
the spec for the sequence case). Unchanged from v1.

### 3.2 Typing rules that carry weight

These are the checks the compiler enforces. Each maps to an error code (chapter 04, section on errors).

1. Every variable is bound by a positive atom or an `exists`/`for` range of a finite kind before use
   (range restriction; the CodeQL "every variable bound by a finite range" check). Violation: unbound variable.
2. Every negation and every `forall` is guarded: its free variables all occur in a positive atom in scope
   (guarded negation: Barany, ten Cate, Segoufin 2015). This is what makes `not exists d: Directive` safe and
   what rejects "not exists anything in the whole universe".
3. `or` branches must bind the same variable set (Datomic rule; kills silent-empty bugs).
4. Comparison operands are the same sort; lattice sorts compare only by `<=` or `join/meet`; quantities compare and
   add only with equal dimension, and `*` and `/` derive a dimension.
5. A field read of an `optional` field must be inside `unresolved when absent` or be tested with `present(x.f)`,
   else a lint (this is where Rego's undefined-is-false trap would live; we make it loud).
6. `certainly/possibly` only in positive positions (GRL017).
7. `let` definitions are non-recursive; the dependency graph of `let`, `table` and aggregates is stratified
   (section 4.4).
8. Every `table` column is typed and every referenced config column exists (schema-checked rules, Cedar's lesson:
   a typo must be a load error, not a silent clean).

### 3.3 Lattice sorts

```
lattice Label { Public < Internal < Confidential < Secret }
lattice Evidence { None < Declared < Tested < Proven }
```

A lattice sort is a finite poset with a declared top and bottom whose `join` and `meet` are computed from the
order (finite lattices: both exist, checked at load with a clear error if the declared order is not a lattice).
The operations are the only way to compare. This is the one place we take a page from abstract interpretation
and CUE: values carry an order, combination is a join or meet, and monotonicity is guaranteed by construction
because user code cannot supply the join (Flix lets users supply it and does not check monotonicity; we
forbid that). FLOW001 ("label exceeds clearance") becomes `flow.label <= sink.clearance` with `Label`.

Rollup of evidence strength ("weakest-of") is `meet` over the obligations a claim depends on, which turns
`docs/design/grimble/evidence-strength.md`'s rollup rule into a one-line aggregate: `meet(e.level by claim)`.

### 3.4 `let`: one construct for derived relations, predicates and parameters

v1 had `def` (predicate with parameters), side relations (`reads model`), and `knob` (project-tunable integers).
v2 collapses them:

```
let exported(f: File) = exists m: Module where m.exports contains f
let transitive_dep(a: Pkg, b: Pkg) = a REACHES b VIA (depends)+
table budget(layer: Str, max_loc: Int) from config.layers
```

- `let` with a Bool body is a predicate; with a tuple head it is a materialized relation. The planner decides
  whether to inline or materialize by use count and cost class (section 4.2).
- `table ... from config.<key>` binds rows from the project's config (a column per field), replacing `knob`:
  a knob is a one-row, one-column table. The compiler type-checks overrides against the declared sort.
- `table ... rows` supplies inline data (for example the TODO marker word list) and is how packs ship tables.
- `let` is non-recursive. It may use closure atoms and aggregates, and is stratified (4.4).

### 3.5 Aggregation

```
count(e: Evidence where e.claim = c)  >= 2
min(r.slack by phase)  < 0
sum(t.points where t.epic = e) > e.budget
```

Aggregates return a value or an interval. Under K3 an aggregate over a relation with (lo, hi) members returns
`[l, h]`: `count` is `[|lo|, |hi|]`; `sum` over non-negative values is `[sum lo, sum hi]`; `min` is
`[min hi, min lo]`; `max` mirrors. A comparison of an interval with a bound is Yes when every point satisfies it,
No when none does, Unknown otherwise (v1 7.0 count semantics generalized). `by` groups yield one row per group
present in `hi`; a group present only in `hi` is Unknown to exist. This is positive-existence reasoning only, so
aggregate atoms are monotone in the information order, and stratified (an aggregate never appears in its own
dependency cycle; CodeQL's "monotonic aggregate" warning, avoided by banning recursion through aggregates).

### 3.6 Closure atoms: regular path expressions

```
a REACHES b VIA (calls | imports)+ within 12
a REACHES a VIA (depends)+                      -- cycle
src REACHES sink VIA flow* AVOIDING boundary    -- path not through a node satisfying boundary
```

The path expression is a regular expression over edge labels (RPQ). Evaluation is the product of the graph with
the expression's NFA by BFS, polynomial in `|E| * |NFA|`, under walk semantics (nodes may repeat; simple-path
semantics is NP-hard in general, Mendelzon and Wood 1995). The K3 reading uses the two passes: `lo` graph for
certain, `hi` graph for possible; E2 in the toy script cross-checks the product against bounded naive walk
enumeration (400 of 400 agree) and shows the three-way answer on a Must-Must-May chain (Yes, Yes, then Unknown for
the node behind the May edge, No for the start node under `a+`). `within N` bounds the walk length; truncation
yields Unknown(`budget`), never No (v1). `AVOIDING P` is the standard way to express "declassify boundary":
reachability in the subgraph induced by nodes not satisfying `P`; it is an RPQ on a restricted graph, not
negation inside the closure, so stratification is untouched.

Conjunctions of closure atoms are CRPQs (conjunctive regular path queries): NP-complete in combined complexity,
polynomial for fixed rules, which is the same cost story as plain conjunctive queries (section 4).

### 3.7 Host functions

The product supplies pure, total functions with declared signatures: `glob(Path, Glob) -> Bool`,
`slug(Str) -> Str`, `resolve(Path, Path) -> Path`, `semver_cmp`, `digest`, `contrast(Color, Color) -> Q[ratio]`,
`unit_convert(Q, Unit) -> Q`. A function can return Unknown (for example `resolve` on an unreadable path), which
flows as K3. They are not rules and they are not user extensible, so the language stays total and fast. Chapter 05
lists the functions the std rules need (CAP and UNIT use unit algebra; the toolchain parsers' findings are
base facts, not functions).

## 4. Bounded evaluation and cost classes

### 4.1 The guarantee

> Every GRL rule terminates, within a polynomial in the size of the structure whose degree is the rule's
> reported width, and under a hard evaluation budget that turns exhaustion into Unresolved(`budget`).

Why it holds: no function symbols over nodes, no user recursion, closures evaluated by product BFS, all
quantifiers over finite kinds, aggregates stratified. The combined complexity of non-recursive first-order with
counting is PSPACE (Vardi 1982), so the budget remains the operational guard; the width classification below
is what makes the typical rule cheap and what lets the planner say so in advance.

### 4.2 Classes

The planner builds the rule's primal graph (variables as vertices, an edge between variables that co-occur in an
atom) after normalization, computes a cheap upper bound on width, and assigns:

| class | shape | cost | typical |
|---|---|---|---|
| C0 | one subject variable, no joins; all atoms on `x` or its fields | linear in subjects, no index | CAP001, SCOPE001 |
| C1 | per-file: subjects plus joins confined to one file or one parent | linear per file, parallel over files | TODO001, NEAT031, DOC002 |
| C2 | acyclic (alpha-acyclic hypergraph, or a tree) | linear in input plus output (Yannakakis 1981) | VMOD001 orphan requirement |
| C3 | bounded width `k`, `k <= 4` for packs | `O(n^k)`, worst-case-optimal join (Ngo, Porat, Re, Rudra 2012) | CAP001 grants join |
| C4 | contains closure atoms or width above 4 | polynomial per closure, product BFS; budgeted | FLOW007 cycle, VMOD018 reach |

The class is computed by `gob_plan::codegen::class::classify` (S15); a `no` or `some` over another kind is a join, so TODO001 is C1.

Width is the largest number of simultaneously live variables in the join plan (v1 already reports this). The
class is displayed by `rule check` and `rule catalog` and is part of the registry entry. Policy:

- std rules (native twins exist) may be any class, and the class is reported;
- packs have a hard cap: C3 with `k <= 4`, C4 only with a declared `within` on every closure, otherwise
  load error GRL-COST ("this rule joins six things at once; split it with `let`");
- a rule's class gates parallel and incremental strategy: C0 and C1 shard by file, C2 runs once per run, C4 is cached
  by closure.

Hypertree decompositions beyond a cheap upper bound and full width optimization are decorative here (chapter
01); computing optimal width is NP-hard and the cheap bound (greedy elimination order, min-fill) is enough for
the class label.

### 4.3 Prefilters

Every rule exposes a prefilter: the set of kinds and the literal tokens a file must contain for the rule to
possibly fire (v1 has this for `find`). For `forbid`, the prefilter is derived from the body's positive literals;
for `require`, from the subject's `for` kind only. The prefilter is the main reason the fast native path and the
GRL path can have comparable cost on C0 rules.

### 4.4 Stratification

Dependencies: `let`, `table`, aggregates and negation form a graph; an edge is "negative" through `not`,
`forall`, `no`, and through aggregates (an aggregate needs its inputs complete). Reject at load if a negative edge
lies on a cycle, reporting the path (E3 in the toy script prints
`p -not/agg-> q ... back to p via p <- r <- q`). Positive-only cycles cannot occur because `let` is non-recursive,
so in practice the check catches only mutual references through `let` and aggregates; the check is retained
because pack authors can write them. Strata are the longest chain of non-positive edges and are the evaluation
order for materialized `let` relations.

### 4.5 Why no user recursion (D3 below)

Closures cover the recursion real rules need (reachability, ancestry, cycle). The remaining uses of general
Datalog recursion (least fixpoint of a relation defined by itself over several relations, for example
points-to analysis) belong to analysis engines (CodeQL, Soufflé), not to a lint-rule language that must
promise to terminate in milliseconds. v1 made the same call; v2 keeps it.

## 5. Fixes as rewriting

### 5.1 Model

A fix is a guarded, linear rewrite of one span of one file:

```
fix drop_marker { delete c.span } guard c.marker in {"TODO","XXX"} and not c.has_text_after
fix "use-https" { replace u.scheme_span with "https" } guard u.scheme = "http"
```

Linear means: the right-hand side uses each captured span at most once and creates no new structure outside its
span. The rewrite acts on source text through spans (the engine reparses afterwards), not on a tree algebra, so
we take the useful part of term rewriting (critical pairs, termination, confluence reasoning) and not its
machinery (Baader and Nipkow 1998; Visser's strategies, Stratego, are the model for composing a guard with a
rewrite, and Coccinelle's semantic patches for the diff-shaped intent).

### 5.2 Rules

1. A fix declares its applicability: `safe` (machine applicable, no semantic change), `review` (needs a human),
   `unsafe`. Only `safe` is applied by `frob check --fix`; others are shown. (Audit D1.)
2. Within one batch, fixes must not overlap (two fixes overlapping is a critical pair). The batch builder rejects the
   later fix and reports it; the next run picks it up. E4 demonstrates detection on a synthetic clash.
3. After applying a batch, the same rules re-run, to a fixed number of rounds (default 3). Termination is by
   construction: each round must strictly reduce the finding count for the fixed rule, else the loop stops and the
   remaining finding is reported with `fix-stalled`.
4. Fix postcondition, enforced as a test: the rule's `fixed` example, applied to the `fire` example, must produce a
   source that is Clean for the same rule (idempotence plus effectiveness). `example fixed` is therefore a first-class
   example kind (audit gap 1).
5. Cross-rule fix interference (rule A's fix triggers rule B) is detected by the repo-wide run of all examples:
   applying every `safe` fix of every rule to every `fire` example of the pack must leave no new Fire from any rule
   in the same pack. This is the practical substitute for confluence, which is undecidable in general (Newman's
   lemma needs termination and joinable critical pairs; we check termination by the round bound and joinability by
   example).

Lenses and bidirectional transformations were evaluated and rejected: a fix is a one-way text edit and the engine
reparses, so the round-trip laws buy nothing (chapter 01, section on categories).

## 6. The testing model

Every rule ships its own evidence, and the language refuses a rule without it.

- `example fire`: a source and the expected finding markers. Must produce exactly those findings.
- `example clean`: must produce none (and a subject count above zero where the rule declares `subjects>=1`).
- `example unresolved`: an input in which an adapter has Unknown, and the expected reason.
- `example notapplicable`: a language or capability for which the rule is not applicable.
- `example fixed`: the post-fix source for a `fire` example (5.2 rule 4).
- `example known-gap`: input where the rule is known to be wrong, with a ticket; passes while wrong, fails when it
  starts passing (so gaps are never forgotten and never silent).
- Positive-control rule (existing mdtest policy): each rule needs one fire and one clean.
- Mutation check (new): the harness may flip each comparison and each polarity in a rule and require at least one
  example to fail. A rule whose examples survive a mutation has a hole. Opt-in per pack, default for std.

The unit of reuse between GRL rules and the native twins is the same example text: the mdtest corpus
(`crates/<crate>/tests/mdtest/<id>.md`) already stores fire and clean cases in a fenced-block format. v2 treats the
mdtest file as the canonical example store for std rules, and the `example` blocks inside a `.grl` as the store for
pack rules, with one loader producing a common `Case` for both. That is what makes parity testing (chapter 06)
free of new fixtures.

## 7. Decisions, each with the case for and against

### D1. Replace the polarity header with `for ... forbid/require`

For: authors get "what is the subject, what is forbidden or required" directly; the P+/P- confusion (does `where`
describe the good thing or the bad thing) disappears; subject accounting maps onto `for`; Cedar's `forbid ...
unless` proves the shape scales. The header's other three values were formula shapes, not semantics.
Against: it is a source-incompatible change to every existing `.grl` file (about 50 shipped rules, all positive
polarity); one more reserved word pair; `find ... where ... report` is smaller to read for the 90 percent of rules
that simply flag a pattern.
Decision: adopt. Pre-v1 renames are free; migration is mechanical (`find x: K where C report` becomes
`for x: K forbid C report`) and the formatter can do it. The short form `find x: K where C report ...` stays as
sugar for `for x: K forbid C`, so simple rules do not grow (chapter 04).

### D2. Keep Kleene K3 and accept incompleteness

For: sound, fail-closed, compositional, implementable as two classical passes, and the gap is measured at 0.73
percent on random formulas (less on real rules, which rarely correlate unknowns). Exact certain answers are
coNP-hard in general.
Against: a rule author who writes a tautology over an unknown gets Unknown and cannot tell why; stronger
(possible-world) reasoning would be exact on small cases.
Decision: K3, plus a lint for the obvious correlated shapes (`C or not C`, `x = x`, repeated unknown atom under
both polarities), plus an `analyze` mode (offline, may use brute-force completion up to a small bound, in the
style of Alloy's scopes) that reports "this rule is incomplete here". The oracle is already the test harness (E1).

### D3. No user-defined recursion

For: termination and cost predictability are the product promise of a rule language shipped in a CLI with a
millisecond budget; closures (RPQ) cover reachability, ancestry, cycles; stratified aggregates cover rollups.
Against: some analyses (points-to, taint with sanitizer labels, transitive closure with a join over a second
relation each step) need general recursion; CodeQL users lean on it; Soufflé is built on it.
Decision: no. Offer a single escape: a host-provided analysis as a base relation (`flows`, `calls`) computed by
dedicated code, and consumed by GRL as an edge relation. This matches the audit's recommendation (share model
structs, call the solver as a host function, do not reimplement unit algebra).

### D4. `let` unifies `def`, side relations and `knob`

For: one concept to teach, one planner path, one place for stratification and type checking, and it removes the
audit's top limitation (side relations only in a top-level `find`).
Against: a knob is a very simple thing and "a one-row table" is heavier to explain; tables from config introduce
schema coupling.
Decision: unify, with `knob name: Sort = default` kept as sugar for a one-row table (so the newcomer path is
unchanged).

### D5. Lattice sorts with built-in join and meet only

For: FLOW labels and evidence strength are lattices, and giving them an order makes `<=` the primary comparison
instead of enumerations of allowed pairs; built-in join keeps monotonicity by construction.
Against: another sort family to teach; the few lattices (Label, Evidence, Severity) could be encoded as integers with a
documented order.
Decision: adopt, because integers lose the compile-time error "comparing Label with Severity" and because
declared lattices let the planner prove aggregates monotone.

### D6. Aggregates with `by`, interval semantics, stratified

For: the audit's gap 7; VMOD021 (two evidence kinds), budgets, counts over configurations.
Against: sum and avg over (lo, hi) with signed values need care; each aggregate widens the planner.
Decision: adopt `count`, `min`, `max`, `sum` (non-negative or sign-split intervals); no `avg` (derive from sum and
count with an explicit division host function if needed).

### D7. Fix model: linear span rewrites, batch with recheck, no confluence proof

For: matches how products work (reparse after edit), is checkable, and mirrors ESLint's multi-pass.
Against: no global guarantee; a bad pack can ping-pong (bounded by the round limit).
Decision: adopt, with the example-based cross-rule interference test as CI for packs.

### D8. Hard width cap for packs, none for std

For: user-supplied rules must not be able to hang the CLI, and the error "this rule joins six things" is
actionable; std rules are reviewed code.
Against: a cap can block legitimate model rules (a join over capability, grant, port, cell is already width 4).
Decision: cap at 4 for packs with an explicit override flag `allow_width = 5` that the pack must justify (reviewed
as part of the pack), reported in the catalog.

## 8. Worked rule in the chosen surface, with its classification

```
rule VMOD001 "orphan-requirement" {
  severity error
  for r: Requirement
  require exists t: Trace where t.from = r or t.to = r
  report r "requirement {r.id} is not traced to any test, design element or waiver"
  example fire  { requirement R1 "must log in" }
  example clean { requirement R1 "must log in"; trace R1 -> T1 }
}
```

Subject: every `Requirement`. Body: a guarded `exists` over `Trace` (guard: `t` is bound by the positive atom
`t.from = r`). Class C2 (acyclic, two variables). Prefilter: kind `Requirement`. K3: a May trace edge makes the
`exists` Unknown, so the requirement is Unresolved, not clean. Provenance: the matching trace (clean) or the
absence set (fire). This is the shape the chapter 05 table calls expressible-today with a model side relation.
