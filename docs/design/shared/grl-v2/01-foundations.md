# 01. Foundations from mathematics

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

The rule here is: borrow a piece of mathematics only when it fixes a concrete decision in GRL. Each section ends
with "what it decides". Pieces that decide nothing are listed at the end as decorative and dropped.

Citation status: entries marked **[checked]** were seen during research; entries marked **[unverified]** were
recalled from memory and their DOIs or years have not been confirmed. Check them before quoting outside this repo.

## 1. Relational algebra and Datalog

A GRL rule is a query over a finite relational structure (the catalog: kinds, fields, relations). Codd's
relational algebra and its calculus form give the exact meaning of `exists`, `no`, `all` over typed tables.
Datalog adds recursion; stratified negation (Apt, Blair and Walker 1988 [unverified]) says negation and
aggregation are well defined when no predicate depends on its own negation. Semi-naive evaluation
(Bancilhon and Ramakrishnan 1986 [unverified]) is the standard way to compute closure without recomputing old
facts.

Monotonicity is the property that matters most: if adding facts can only add conclusions, then incremental
and partial evaluation are sound. Negation breaks monotonicity, so it is confined to lower strata, and
aggregates are confined the same way.

What it decides:

- No user-written recursion (a closure is a built-in atom), but stratification is still checked because `let`,
  `table` and aggregates form a dependency graph (error GRL024, experiment E3).
- Range restriction: every variable is bound by a positive finite atom (error GRL023).
- Internally, a rule compiles to a Datalog-like plan; authoring syntax is not Datalog (chapter 04).

## 2. First-order fragments and decidability

Unrestricted first-order logic over finite structures is fine for evaluation (the data are finite); what we
want is a fragment where rules are cheap and where errors like "this negation ranges over everything" are
detectable. The guarded fragment (Andreka, van Benthem, Nemeti 1998 [unverified]; Gradel 1999 [unverified])
requires every quantifier to be guarded by an atom that mentions all its free variables; guarded negation
(Barany, ten Cate, Segoufin, JACM 2015, doi 10.1145/2701414 [unverified]) allows negation only on subformulas
whose free variables are covered by a positive atom. Rule authors do this naturally: `no d: Directive where d
adjoins c` is guarded by `adjoins`.

Data complexity of non-recursive first-order queries with counting is in a low parallel class (AC0 without
counting, TC0 with); combined complexity for a rule plus data is PSPACE-complete in general (Vardi 1982
[unverified]). So the engineering claim is: for a fixed rule, polynomial in the data, with the exponent being the
rule's join width. This is what the cost classes (chapter 03 section 4) report.

What it decides:

- The typing rule "guarded negation" (GRL021): a `no` or negated atom must be anchored to a bound variable.
- Quantifier syntax is the guarded form, `exists y: K where C`, not a bare `exists y . C`.
- Libkin's locality results (Libkin 2004 text, [unverified]) justify the neighborhood prefilter: for first-order
  conditions, what a subject satisfies depends only on a bounded neighborhood, so rules can be evaluated per
  subject without a global pass (C0 and C1).

## 3. Kleene and Belnap logics; how Unknown fits

GRL's Unknown is the middle value of Kleene's strong three-valued logic K3 (Kleene 1952 [unverified]): `No <
Unknown < Yes`, conjunction is min, disjunction is max, negation swaps ends. Facts come with a lower and upper
bound `(lo, hi)` from the adapter hypothesis (the adapter promises `lo <= truth <= hi`). Evaluating the rule twice
(a certain pass using lo for positive atoms and hi for negated ones, a possible pass the other way) gives a
sound three-valued answer, exactly equal to Kleene evaluation (experiment E1: 0 disagreements in 3000 formulas).

Two caveats the math forces:

1. **K3 is sound but not complete for certain answers.** Over an incomplete database, the true certain answer is
   what holds in every completion (Imielinski and Lipski, JACM 1984, doi 10.1145/1634.1886 [unverified]; Libkin
   2015/2016 [unverified]). K3 says Unknown for `P or not P` when `P` is undecided, though it is true in every
   completion. E1 measured the gap on random formulas: 0.73 percent. We accept it and document it: Unknown is
   conservative, never wrong in the unsafe direction (zero unsound Yes or No across 3000 formulas).
2. **Never collapse Unknown to No inside a rule body.** SQL does (`WHERE` drops NULL rows), which is the exact
   mistake the design must not repeat. An Unknown clause is an Unresolved finding, not a clean pass.

Belnap's four-valued logic adds a "both" value for contradictory sources. GRL has no contradictory sources
(an adapter that disagrees with itself is a bug, reported as such), so four values are decorative.

The well-founded semantics (Van Gelder, Ross, Schlipf, JACM 1991, doi 10.1145/116825.116838 [unverified]) and
Fitting's three-valued fixpoint (Fitting 1985, "A Kripke-Kleene semantics for logic programs", Journal of Logic Programming 2(4)) are the principled way to give meaning to programs with
negation through recursion. We do not need them because we forbid that recursion, but they are the fallback
if user recursion is ever added: the well-founded model is three-valued, which lines up with Unknown.

What it decides: dual-pass evaluation; outcome lattice `Clean < CleanAssumed < Unresolved < Fire`; the
`certainly`/`possibly` modalities (project the pair `(lo, hi)`); no four-valued logic.

## 4. Lattices and abstract interpretation

Two parts of GRL are naturally lattice-valued: the outcome of a rule (above) and the labeled values in
information-flow rules (`Public < Internal < Secret`). A finite lattice with monotone operations has fixpoints
by Tarski (1955 [unverified]); abstract interpretation (Cousot and Cousot, POPL 1977, doi 10.1145/512950.512973
[unverified]) is the general pattern of computing on lattice approximations.

For GRL this reduces to a small, sufficient mechanism: **declared finite lattice sorts with built-in `join`,
`meet`, `<=`**, and aggregate functions that are monotone on them. Because the lattice is a finite chain or
product of chains, fixpoint termination is trivial (finite height). We do not need Galois connections, widening
or domain products; they are decorative here.

User-defined join functions are forbidden: the engine cannot check monotonicity of arbitrary code (Flix trusts
the author here; we will not), so only built-in joins exist.

What it decides: `lattice` sorts (GRL026-027), FLOW001 as a lattice comparison, rollup of outcomes as a join,
monotone aggregation (`count`/`sum`/`min`/`max` over finite sets).

## 5. Graph query theory

Reachability rules (`reaches`, `via`) are regular path queries (RPQ): does a path exist whose label sequence is in
a regular language over edge labels (Cruz, Mendelzon, Wood, SIGMOD 1987 [unverified]). A rule body is a
conjunction of such atoms, a conjunctive regular path query (CRPQ; Barcelo, PODS 2013, doi 10.1145/2463664.2465216
[unverified]).

- Under walk semantics, RPQ evaluation is polynomial: build the product of the graph with the automaton of the
  expression and run reachability. Under simple-path semantics it is NP-hard in general (Mendelzon and Wood
  1995 [unverified]). So GRL fixes walk semantics. Experiment E2 verifies the product construction against naive
  bounded walks (400 of 400 agree).
- Conjunctive query evaluation is governed by the query's structure: acyclic queries evaluate in time linear in
  input plus output (Yannakakis 1981 [unverified]); bounded hypertree width gives polynomial time with the
  exponent being the width (Gottlob, Leone, Scarcello, JCSS 2002, doi 10.1006/jcss.2001.1809 [unverified]; Grohe
  JACM 2007, doi 10.1145/1206035.1206036 [unverified]). The AGM bound (Atserias, Grohe, Marx, FOCS 2008
  [unverified]) and worst-case optimal joins (Ngo, Porat, Re, Rudra PODS 2012 [unverified]; Veldhuizen,
  Leapfrog Triejoin arXiv 1210.0481 [unverified]) bound the output of cyclic joins.

The practical content is the cost class: classify a rule by the shape of its variable-interaction graph (C0
per-node, C1 per-file, C2 acyclic, C3 bounded width up to 4, C4 containing closures). Rules are accepted in a pack
only up to a width cap. We use hypertree width only as a cheap bound (a greedy elimination order), not as an
exact computation.

What it decides: walk-semantics `reaches`; `within N` truncation yields Unknown(`budget`) not No; the
`AVOIDING` clause (a product with a forbidden-state restriction, still polynomial); cost classes C0-C4 with the
width cap; a planner that orders joins by the greedy elimination order.

## 6. Term rewriting for fixes

A fix is a rewrite of source text. Term-rewriting theory (Baader and Nipkow 1998 [unverified]) gives the two
properties we need: termination (no infinite chain of fixes) and confluence (order does not matter). Strategic
rewriting (Visser, ICFP 1998, doi 10.1145/289423.289425 [unverified]) separates the rewrite rules from the
traversal strategy; Coccinelle's semantic patches (Padioleau et al., EuroSys 2008, doi 10.1145/1352592.1352618) are the closest prior art for "declarative patch tied to a pattern".

GRL's fixes are deliberately less than general rewriting: each fix is a **linear, guarded span rewrite** (the new
text uses each captured part at most once; applies only where the rule fires). Overlap of two fix spans is
decidable by sorting spans (E4). A batch of non-overlapping fixes is confluent trivially; a bounded recheck loop
(three rounds) handles fixes that enable other fixes.

What it decides: fix applicability tiers (safe, review, unsafe); overlap rejection; the `fixed` example as the
postcondition; cross-rule interference tested by applying all safe fixes to all fire examples.

## 7. Provenance

Why-provenance and provenance semirings (Green, Karvounarakis, Tannen, PODS 2007 [unverified]) say each answer
carries the set of source facts that explain it. GRL records, per finding, the witnesses (for an `exists`) or the
absence set (for a `no`). This powers `explain` and `--why`, and is computed lazily (only on request), the way
Souffle does.

## 8. Category-style composition: rejected

Category theory would give a vocabulary for composing rules (functors for adapters, natural transformations for
migrations). We looked for a place where it fixes a decision and found none: adapters are plain functions, rule
composition is conjunction and the outcome join, migrations are mechanical rewrites. Lenses (Foster et al.,
TOPLAS 2007 [unverified]) for bidirectional fixes were rejected for the same reason: an autofix is a one-way text
edit with a postcondition test, not a bidirectional transformation.

## 9. Decorative, deliberately dropped

| idea | why dropped |
|---|---|
| Galois connections, widening | finite lattice chains need only monotone plus finite height |
| Belnap four values | no contradictory sources by construction |
| DBSP, differential dataflow | useful only if incremental evaluation becomes a bottleneck; not now |
| Exact hypertree width | NP-hard to compute; a greedy bound suffices |
| Lenses | fixes are one-way |
| SAT/SMT in the CLI path | cost unpredictability; allowed only as an offline `rule analyze` and host-function solvers |
| Unification, function symbols (Prolog/miniKanren) | not needed; they break finiteness |
| Magic sets | rules are small and evaluated per subject; the prefilter does the same job |

## 10. Summary table: math to decision

| area | result used | GRL decision |
|---|---|---|
| Relational algebra / Datalog | stratification, semi-naive, range restriction | no user recursion; GRL021/023/024 |
| Guarded fragments | guarded negation, locality | anchor negation; per-subject evaluation |
| K3, certain answers | Kleene evaluation, incompleteness of K3 | dual pass; 0.73 percent measured gap documented |
| Lattices | finite chains, Tarski | lattice sorts; outcome join |
| RPQ/CRPQ, width | walk semantics PTIME; acyclic linear; bounded width poly | `reaches`, cost classes, width cap |
| Term rewriting | termination, confluence of linear rules | fix model and overlap check |
| Provenance | why-provenance | lazy witnesses for `explain` |

The experiment script `experiments/grl_toy.py.txt` checks four of these claims empirically on small models (E1 dual
evaluation versus brute-force completions; E2 RPQ product; E3 stratification; E4 fix overlap). It is a model of
the semantics, not the product engine.
