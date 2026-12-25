# 04. Surface syntax experiments

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

The semantics in chapter 03 is independent of spelling. This chapter writes the same twelve rules in five
surface syntaxes, compares them, picks one, and designs the error messages.

The twelve rules were chosen to span the families and the hard cases: three single-file pattern rules, three
config or table joins, two model joins, two graph rules, one lattice rule, one aggregate-free coverage rule.

| # | rule | what it stresses | source |
|---|---|---|---|
| 1 | TODO001 bare work marker | text match, adjacency, negation | `packs/std`, spec 12 |
| 2 | DOC002 broken markdown link | file join, two reports, derived predicate | spec 12 |
| 3 | COV001 untested public function | bounded reachability, May edges | spec 12 |
| 4 | INV002 forbidden import | config table join, invalid-row Unknown | spec 12 |
| 5 | SCOPE001 path outside lease | non-code subjects, set membership | spec 12 |
| 6 | CI002 permissions declared | YAML keys, witness, nested negation | spec 12 |
| 7 | NEAT031 dispatch site owns logic | aggregate ratio over children, `let` | spec 12 |
| 8 | SYS001 unowned | model join, ownership | spec 12 |
| 9 | FLOW007 dependency cycle | closure self-reach, canonical representative | grimble FLOW family |
| 10 | FLOW001 label exceeds clearance | lattice order, reach avoiding a boundary | grimble FLOW family |
| 11 | VMOD001 orphan requirement | model relation, existence | grimble VMOD family |
| 12 | VMOD018 evidence does not reach unit | reach with a bound, May edges | grimble VMOD family |

Rules 9 to 12 are sketches: their semantics come from the rule summaries in `docs/reference/rules/README.md`
and the grimble design docs, not from reading the Rust, and the relation names (`depends`, `Flow`, `Trace`)
are the ones chapter 05 proposes, not existing catalog words. Examples and `explain` text are identical across
syntaxes and are elided below; each syntax would carry them as in spec section 9.

The five syntaxes:

- **A, forbid/require** (the v2 proposal). `for x: Kind`, then clauses `forbid C` or `require C` with their own `report`.
- **B, v1 find/where** (baseline). The shipped GRL: `find`, `where`, `polarity`, `report`.
- **C, Datalog**. `violation(Subject, Message) :- body.` with stratified negation and aggregates.
- **D, SQL-like**. `SELECT x FROM kind x WHERE ...` with `NOT EXISTS` and a `REACHES` extension.
- **E, pattern-first** (ast-grep or Semgrep YAML style). Match a source pattern, filter with `inside`/`has`/`not`.

`n/a` means the syntax cannot express the rule without an extension; the reason follows.

## 1. The twelve rules

### 1. TODO001 bare-work-marker

```grl-a
rule TODO001 "bare-work-marker" {
  severity error
  for c: Comment where c.text ~ knob.markers
  require exists d: Directive("todo") where d adjoins c
       or c.text ~ /\b[A-Z]+\([0-9A-Z]{26}\)/
  report c "bare work marker: file a ticket, then add `frob:todo <ulid>`"
}
```

```grl-b
rule TODO001 "bare-work-marker" {
  lang *  severity error
  knob markers: regex = /\b(TODO|FIXME|XXX|HACK)\b/ "words that need an owner"
  find c: comment where c.text ~ knob.markers
  where not c.text ~ /\b[A-Z]+\([0-9A-Z]{26}\)/
  no d: directive "todo" where d adjoins c
  report c "bare work marker: file a ticket, then add `frob:todo <ulid>`"
}
```

```datalog
owned(C)     :- comment(C), directive(D, "todo"), adjoins(D, C).
owned(C)     :- comment(C), text(C, T), match(T, "\\b[A-Z]+\\([0-9A-Z]{26}\\)").
violation(C, "bare work marker...") :- comment(C), text(C, T), marker(T), !owned(C).
```

```sql
SELECT c, 'bare work marker: file a ticket...'
FROM comment c
WHERE c.text ~ :markers
  AND NOT c.text ~ '\b[A-Z]+\([0-9A-Z]{26}\)'
  AND NOT EXISTS (SELECT 1 FROM directive d WHERE d.kind = 'todo' AND adjoins(d, c))
```

```pat
id: TODO001
rule:
  kind: comment
  regex: '\b(TODO|FIXME|XXX|HACK)\b'
  not:
    any:
      - regex: '\b[A-Z]+\([0-9A-Z]{26}\)'
      - follows: { kind: directive, pattern: 'frob:todo $ID', stopBy: neighbor }
message: bare work marker
```

### 2. DOC002 broken-markdown-link

```grl-a
rule DOC002 "broken-markdown-link" {
  severity error
  for l: Link where l.target is relative
  let dest(l) = exists f: File where f.path = resolve(l.target.path, l.file)
  require dest(l)
    report l "link target {l.target.path} does not exist"
  require absent(l.target.anchor) or exists h: Heading
          where h.file.path = resolve(l.target.path, l.file) and slug(h.text) = l.target.anchor
    report l "no heading #{l.target.anchor} in {l.target.path}"
}
```

```grl-b
rule DOC002 "broken-markdown-link" {
  lang markdown  severity error
  find l: link where l.target is relative
  def dest_exists(l) = some f: file where f.path == resolve(l.target.path, l.file)
  report l "link target {l.target.path} does not exist" when not dest_exists(l)
  report l "no heading #{l.target.anchor} in {l.target.path}"
    when exists l.target.anchor
     and no h: heading where h.file.path == resolve(l.target.path, l.file) and slug(h.text) == l.target.anchor
}
```

```datalog
dest(L, F)  :- link(L), target_path(L, P), file_of(L, LF), resolve(P, LF, R), file(F), path(F, R).
violation(L, "link target does not exist") :- link(L), relative(L), !dest(L, _).
violation(L, "no such heading")
  :- link(L), relative(L), anchor(L, A), dest(L, F), !heading_with_slug(F, A).
```

```sql
SELECT l, 'link target does not exist' FROM link l
WHERE l.target.relative AND NOT EXISTS (SELECT 1 FROM file f WHERE f.path = resolve(l.target.path, l.file))
UNION ALL
SELECT l, 'no heading' FROM link l
WHERE l.target.relative AND l.target.anchor IS NOT NULL AND EXISTS (SELECT 1 FROM file f WHERE ...)
  AND NOT EXISTS (SELECT 1 FROM heading h WHERE h.file = f AND slug(h.text) = l.target.anchor)
```

```pat
n/a: a link target is a cross-file fact (does the resolved path exist, does it contain a heading); a single-file
     pattern cannot refer to another file. Needs a project-wide relation, which is the very thing patterns avoid.
```

### 3. COV001 untested-public-function

```grl-a
rule COV001 "untested-public-function" {
  severity error  scope repo
  knob depth: int = 12 "call levels a test may go through"
  for f: Function where f is public and not f inside Test
  require exists t: Test where t REACHES f VIA calls+ within knob.depth or t tests f
  report f "public {f.kind} `{f.name}` has no test that reaches it"
}
```

```grl-b
rule COV001 "untested-public-function" {
  lang *  polarity P-  severity error  scope repo  must_measure
  knob depth: int = 12 "call levels a test may go through"
  find f: function where f is public and not f inside test
  where any { some t: test where t reaches f via calls within knob.depth,
              some t: test where t tests f }
  report f "public {f.kind} `{f.name}` has no test that reaches it"
}
```

```datalog
reached(F)  :- test(T), calls_plus(T, F).         % calls_plus needs recursion
reached(F)  :- test(T), tests(T, F).
violation(F, "no test reaches it") :- function(F), public(F), !in_test(F), !reached(F).
```

```sql
SELECT f, 'no test reaches it' FROM function f
WHERE f.public AND NOT f.in_test
  AND NOT EXISTS (SELECT 1 FROM test t WHERE t REACHES f VIA calls+ WITHIN 12 OR tests(t, f))
```

```pat
n/a: reachability through calls is a graph fact, not a source pattern.
```

### 4. INV002 forbidden-import

```grl-a
rule INV002 "forbidden-import" {
  severity error  scope repo
  table forbid_imports(from: Glob, to: Module, reason: Str) from config.invariants.forbid_imports
  for i: Import
  forbid exists row: forbid_imports where i.file.path ~ row.from and i.target under row.to
  report i "{i.file.path} imports {i.target}: {row.reason}"
}
```

```grl-b
rule INV002 "forbidden-import" {
  lang *  severity error  scope repo  reads config
  find row: config.invariants.forbid_imports
  find i: import where i.file.path matches row.from and i.target under row.to
  report i "{i.file.path} imports {i.target}: {row.reason}"
  unresolved when not row.from is valid_glob because "invalid glob in [invariants] forbid_imports"
}
```

```datalog
violation(I, R) :- import(I), file_path(I, P), target(I, T),
                   forbid_imports(From, To, R), glob_match(From, P), under(T, To).
% an invalid glob row: no way to say Unknown; the row silently never matches.
```

```sql
SELECT i, row.reason FROM import i JOIN config.invariants.forbid_imports row
ON i.file.path LIKE_GLOB row.from AND under(i.target, row.to)
```

```pat
n/a: the rule is a join between source facts and a config table. Pattern syntaxes have no join.
```

### 5. SCOPE001 path-outside-lease

```grl-a
rule SCOPE001 "path-outside-lease" {
  severity error  scope repo
  for p: ChangedPath
  require exists g: lease_glob where p ~ g.glob
       or exists s: config.lease.shared_files where p ~ s.glob
  report p "{p} is outside the scope lease of {lease.ticket}"
  fix review "widen the lease with `frob lease widen`, or move the change to a ticket that owns the path"
}
```

```grl-b
rule SCOPE001 "path-outside-lease" {
  lang -  severity error  scope repo  reads diff, lease, config
  find p: diff.changed
  where not p matches lease.globs and not p matches config.lease.shared_files
  report p "{p} is outside the scope lease of {lease.ticket}"
  fix manual "widen the lease with `frob lease widen`, or move the change to a ticket that owns the path"
}
```

```datalog
allowed(P) :- changed(P), lease_glob(G), glob_match(G, P).
allowed(P) :- changed(P), shared_file(G), glob_match(G, P).
violation(P, "outside the scope lease") :- changed(P), !allowed(P).
```

```sql
SELECT p, 'outside the scope lease' FROM changed p
WHERE NOT EXISTS (SELECT 1 FROM lease_glob g WHERE p LIKE_GLOB g.glob)
  AND NOT EXISTS (SELECT 1 FROM config.lease.shared_files s WHERE p LIKE_GLOB s.glob)
```

```pat
n/a: the subjects are file paths from a diff, not syntax nodes.
```

### 6. CI002 permissions-declared

```grl-a
rule CI002 "permissions-declared" {
  severity error
  for w: File where w.path ~ ".github/workflows/*.{yml,yaml}"
  forbid no Key(path = "/permissions") inside w
     and exists j: Key(path = "/jobs/*") inside w where no Key(name = "permissions") directly inside j
  report w "workflow has no top-level permissions and job {j.name} declares none"
}
```

```grl-b
rule CI002 "permissions-declared" {
  lang yaml  severity error
  find w: file where w.path matches ".github/workflows/*.{yml,yaml}"
  no k: key(path = "/permissions") inside w
  some j: key(path = "/jobs/*") inside w where no p: key(name = "permissions") directly inside j
  report w "workflow has no top-level permissions and job {j.name} declares none"
}
```

```datalog
has_top(W)   :- file(W), key(K, "/permissions"), inside(K, W).
job_bare(J, W) :- key(J, "/jobs/*"), inside(J, W), !has_perm(J).
has_perm(J)  :- key(P, "permissions"), directly_inside(P, J).
violation(W, "no permissions") :- workflow(W), !has_top(W), job_bare(J, W).
```

```sql
SELECT w, j.name FROM file w, key j
WHERE w.path LIKE_GLOB '.github/workflows/*.{yml,yaml}' AND j.path LIKE '/jobs/%' AND j INSIDE w
  AND NOT EXISTS (SELECT 1 FROM key k WHERE k.path = '/permissions' AND k INSIDE w)
  AND NOT EXISTS (SELECT 1 FROM key p WHERE p.name = 'permissions' AND p DIRECTLY INSIDE j)
```

```pat
id: CI002
language: yaml
rule:
  kind: document
  not: { has: { pattern: 'permissions: $_', stopBy: neighbor } }
  has:
    pattern: 'jobs: $JOBS'
    # per-job check: needs a second pass; the nested "some job lacking permissions" is not expressible
```

### 7. NEAT031 dispatch-site-owns-logic

```grl-a
rule NEAT031 "dispatch-site-owns-logic" {
  severity error
  knob ratio: float = 0.7 "share of statements that are calls or guarded calls"
  let peer_call(s)    = s is Call and exists p: Function where s resolves to p and p peer of s.unit
  let guarded_call(s) = s matches rust`if $C { $F($$$A) }` and exists k: Call where k directly inside s and peer_call(k)
  for d: Function
    where count(s: Stmt directly inside d where peer_call(s) or guarded_call(s))
          >= knob.ratio * count(s: Stmt directly inside d)
  forbid exists b: Branch|Loop where b in unit d and not guarded_call(b)
  report b "{d.name} dispatches to peers; this {b.role} does more than guard a call"
}
```

```grl-b
rule NEAT031 "dispatch-site-owns-logic" {
  lang *  severity error
  knob ratio: float = 0.7 "share of statements that are calls or guarded calls"
  def peer_call(s) = s is call and some p: function where s resolves to p and p peer of s.unit
  def guarded_call(s) = s is rust`if $C { $F($$$A) }` as roles and some k: call where k directly inside s and peer_call(k)
  find d: function
  where count(s: stmt directly inside d where peer_call(s) or guarded_call(s))
        >= knob.ratio * count(s: stmt directly inside d)
  find b: (branch | loop) where b in unit d and not guarded_call(b)
  report b "{d.name} dispatches to peers; this {b.role} does more than guard a call"
}
```

```datalog
nstmt(D, count(S))      :- function(D), stmt(S), directly_inside(S, D).
npeer(D, count(S))      :- function(D), stmt(S), directly_inside(S, D), (peer_call(S) ; guarded_call(S)).
dispatcher(D)           :- nstmt(D, N), npeer(D, M), M * 10 >= 7 * N.
violation(B, "does more than guard") :- dispatcher(D), (branch(B) ; loop(B)), in_unit(B, D), !guarded_call(B).
% two aggregates plus a join: requires the aggregate-stratification pass; legible but long.
```

```sql
SELECT b FROM function d, (branch UNION loop) b
WHERE b IN UNIT d AND NOT guarded_call(b)
  AND (SELECT COUNT(*) FROM stmt s WHERE s DIRECTLY INSIDE d AND (peer_call(s) OR guarded_call(s)))
      >= :ratio * (SELECT COUNT(*) FROM stmt s WHERE s DIRECTLY INSIDE d)
```

```pat
n/a: needs a ratio over children and name resolution across units.
```

### 8. SYS001 unowned

```grl-a
rule SYS001 "unowned" {
  severity error  scope repo
  for a: Artifact where not a.path ~ config.grimble.exclude
  require exists u: Unit, n: Node where u inside a and u owned by n
  report a "no node owns any part of {a.path}"
}
```

```grl-b
rule SYS001 "unowned" {
  lang *  polarity P-  severity error  scope repo  rollup directory  reads model, config
  find a: artifact where not a.path matches config.grimble.exclude
  where some u: unit where u inside a and some n: node where u owned by n
  report a "no node owns any part of {a.path}"
}
```

```datalog
owned(A)     :- artifact(A), unit(U), inside(U, A), node(N), owned_by(U, N).
violation(A, "no node owns any part") :- artifact(A), !excluded(A), !owned(A).
```

```sql
SELECT a FROM artifact a
WHERE NOT a.path LIKE_GLOB config.grimble.exclude
  AND NOT EXISTS (SELECT 1 FROM unit u, node n WHERE u INSIDE a AND u OWNED BY n)
```

```pat
n/a: ownership is a model fact; the subject is a whole file.
```

### 9. FLOW007 dependency-cycle (sketch)

```grl-a
rule FLOW007 "dependency-cycle" {
  severity error  scope repo
  let same_cycle(a, b) = a REACHES b VIA depends+ and b REACHES a VIA depends+
  for n: Node
  forbid n REACHES n VIA depends+
     and no m: Node where m.id < n.id and same_cycle(m, n)         -- one report per cycle
  report n "dependency cycle through {n.name}"
}
```

```grl-b
n/a: v1 `reaches` over model nodes has no `depends` relation (audit section 4), and whether self-reach holds
     is unverified. The canonical-representative trick needs `m.id < n.id` over node ids, absent.
```

```datalog
cyc(N)       :- depends_plus(N, N).                   % recursion in depends_plus
rep(N)       :- cyc(N), !smaller_in_cycle(N).
smaller_in_cycle(N) :- depends_plus(M, N), depends_plus(N, M), M < N.
violation(N, "dependency cycle") :- rep(N).
```

```sql
SELECT n FROM node n
WHERE n REACHES n VIA depends+
  AND NOT EXISTS (SELECT 1 FROM node m WHERE m.id < n.id AND m REACHES n VIA depends+ AND n REACHES m VIA depends+)
```

```pat
n/a: graph property.
```

### 10. FLOW001 label-exceeds-clearance (sketch)

```grl-a
rule FLOW001 "label-exceeds-clearance" {
  severity error
  for s: Source, k: Sink
  forbid s.label > k.clearance                       -- Label is a lattice sort: not (<=)
     and s REACHES k VIA flow+ AVOIDING e: Flow where e.declassified
  report k "{s.label} data from {s.name} reaches {k.name} cleared for {k.clearance} with no declassify boundary"
}
```

```grl-b
n/a: no flows relation, no ordering on labels (strings compared by enumerated allowed pairs would be a
     table of every pair), and no way to say "reach avoiding a node kind".
```

```datalog
safe_reach(S, K) :- source(S), flow(S, K), !declassified(S, K).     % one rule per hop length is not possible;
safe_reach(S, K) :- safe_reach(S, M), flow(M, K), !declassified(M, K).   % so recursion is required
violation(K, "label exceeds clearance")
  :- source(S, L), sink(K, C), safe_reach(S, K), label_gt(L, C).
```

```sql
SELECT k FROM source s, sink k
WHERE s.label > k.clearance AND s REACHES k VIA flow+ AVOIDING (e WHERE e.declassified)
```

```pat
n/a: graph property.
```

### 11. VMOD001 orphan-requirement (sketch)

```grl-a
rule VMOD001 "orphan-requirement" {
  severity error
  for r: Requirement
  require exists t: Trace where t.from = r or t.to = r
  report r "requirement {r.id} is not traced to any test, design element or waiver"
}
```

```grl-b
n/a: `reads model` exposes only model.nodes and model.selectors; no requirement kind, no trace relation.
```

```datalog
traced(R)     :- requirement(R), trace(R, _).
traced(R)     :- requirement(R), trace(_, R).
violation(R, "orphan requirement") :- requirement(R), !traced(R).
```

```sql
SELECT r FROM requirement r
WHERE NOT EXISTS (SELECT 1 FROM trace t WHERE t.from = r OR t.to = r)
```

```pat
n/a: model fact.
```

### 12. VMOD018 evidence-does-not-reach-unit (sketch)

```grl-a
rule VMOD018 "evidence-test-does-not-reach-unit" {
  severity error
  for e: Evidence where e.kind = "test"
  require e.test REACHES e.bound_unit VIA calls* within 12
  report e "test {e.test.name} is cited as evidence for {e.bound_unit.name} but makes no call that reaches it"
}
```

```grl-b
n/a: no evidence relation; `reaches ... via calls within N` exists but needs the model binding.
```

```datalog
reaches(T, U)  :- calls_star(T, U).                         % recursion
violation(E, "test does not reach unit") :- evidence(E, "test"), test_of(E, T), unit_of(E, U), !reaches(T, U).
```

```sql
SELECT e FROM evidence e WHERE e.kind = 'test' AND NOT (e.test REACHES e.bound_unit VIA calls* WITHIN 12)
```

```pat
n/a: graph property over model facts.
```

## 2. Measurements

Counts below are computed from this file by a script (nonblank lines of the fenced block per syntax, `n/a`
blocks excluded from the line total and counted separately). They are crude proxies, not a user study.

<!-- COUNTS-BEGIN -->
| syntax | rules written | n/a | nonblank lines | lines per written rule |
|---|---|---|---|---|
| A forbid/require | 12 | 0 | 90 | 7.5 |
| B v1 find/where | 8 | 4 | 63 | 7.9 |
| C Datalog | 12 | 0 | 40 | 3.3 |
| D SQL-like | 12 | 0 | 38 | 3.2 |
| E pattern-first | 2 | 10 | 17 | 8.5 |
<!-- COUNTS-END -->

Honest reading of what the counts can and cannot say:

- **Expressiveness.** A and D cover all twelve (D needs the same extensions as A: `REACHES`, `AVOIDING`, lattice
  `>`). B covers eight, and the four model rules need relations the catalog lacks, not syntax. C covers all twelve
  only by adding unrestricted recursion for closure (rules 3, 9, 10, 12), which breaks the termination promise and
  loses "Unknown" on invalid rows (rule 4). E covers two rules plus a fragment of a third.
- **Concision.** C is the shortest on joins and the longest on aggregates (rule 7). A is the shortest overall once
  `let` and the rule headers are counted, because one clause is both filter and message site.
- **Fidelity to K3.** In A, B and D the K3 reading is attached to quantifiers and atoms; in C negation and absence
  are one thing (`!p`), so "absent because unknown" and "absent because false" cannot be told apart without
  encoding both bounds as separate predicates, which is what the dual evaluation does internally. C is the best
  internal form (chapter 03, section 2.2) and the worst authoring form for that reason.

## 3. Comparison

| criterion | A forbid/require | B v1 find/where | C Datalog | D SQL-like | E pattern-first |
|---|---|---|---|---|---|
| Newcomer legibility | high: reads as the policy sentence ("every Requirement must have a Trace") | medium: `polarity P-` inverts how `where` reads | low for non-logicians; recursion and `!` surprise | high for people who know SQL, medium otherwise | highest for single-node rules, collapses beyond them |
| Where the message lives | at the clause, next to the condition | at the end, may be far from the bad branch | in the head string, detached | separate select column, detached | `message:` field, detached |
| Two checks on one subject | multiple clauses, one subject count | `report ... when` workaround | two rules, subject accounting lost | `UNION ALL`, subject accounting lost | two rules |
| Fits K3 (Unknown) | yes, direct | yes | needs dual encoding | partly: SQL NULL semantics are famously not certain answers (Libkin 2015) | fine for single patterns, nothing for joins |
| Termination / cost class | decidable by syntax (C0..C4) | same | needs recursion check | needs recursion check | trivially bounded |
| Error message quality | good: every clause is a named construct | good | poor: unsafe rule errors cite variables, not concepts | medium | good for patterns, poor for filters |
| Tooling (fmt, LSP, completion) | straightforward: keyword-led | exists | head/body is easy; semantics checks hard | keyword-led, but SQL expectations (NULL, joins) mislead | YAML tooling exists, no schema for relational parts |
| Familiarity cost | reuses v1 vocabulary | zero (shipped) | needs Datalog | needs SQL | needs ast-grep or Semgrep |
| Migration from today | mechanical | none | rewrite | rewrite | rewrite |

Reasons to reject each runner-up:

- **B (v1).** The defect is not the grammar, it is the header: `polarity` asks the author to say whether `where`
  describes the good or the bad thing, and to pick among five labels, three of which only name a formula shape.
  The measurements show B is also the longest single-subject spelling once a negative existence is involved
  (rules 1, 6, 8). B's four missing rules are catalog gaps, not syntax gaps, so B is not rejected for expressiveness.
- **C (Datalog).** Recursion is the wrong default for a language promised to terminate, and negation does not carry
  Unknown. We keep Datalog as the internal form (the dual-pass plan) and for the parity reference (chapter 06),
  not as authoring syntax.
- **D (SQL).** The surface is familiar, but familiarity misleads exactly where it matters: SQL's three-valued logic
  `NULL = NULL` is Unknown, `NOT IN` over NULLs surprises everyone, and its `WHERE` collapses Unknown to false. A
  language whose job is to keep Unknown visible should not borrow a syntax that hides it.
- **E (pattern-first).** The best possible syntax for the 60 percent of rules that look at one node, and we keep it
  inside A as `s matches rust`...``/snippet patterns and the `Key(path = ...)` shorthand. Beyond one node it
  has no joins, no aggregates and no cross-file facts, so it cannot be the language.

## 4. Decision: form A, with `find ... where` sugar

Pick A. Reasons, in order of weight: (1) the policy sentence reads as English ("for each Requirement, require a
Trace"), which is the owner's intuitive test; (2) polarity and subject accounting fall out of the keywords with no
header; (3) one clause equals one check equals one message, so error positions and `explain` attach naturally;
(4) it is the smallest change from v1, so the formatter can migrate every shipped rule; (5) it keeps the property
that makes rules reviewable: the first line says what is examined and the next says what is wrong.

Sugar, so simple rules do not grow:

```
find c: Comment where C report c "msg"          ==  for c: Comment forbid C report c "msg"
```

Reserved words: `rule for forbid require report let table knob exists no all certainly possibly inside directly
before after reaches via avoiding within count sum min max by fix example explain`. v1 words removed:
`polarity`, `rollup`, `must_measure`, `find`-as-keyword stays only as sugar, `def` (renamed `let`), `reads` (the
catalog is typed and tables are declared with `table ... from`), `any { }` (use `or`).

A rule says what to report (`forbid`, `require`); a model says what must be true (`never`).

Grammar deltas from v1 section 5, in prose: a rule has one `for`, one or more `forbid|require` clauses each followed
by a `report` (and optional `fix`), zero or more `let` and `table` and `knob`, and the examples. A clause body
is a condition; quantifiers are `exists y: Sort [where C]`, `no y: Sort [where C]` (sugar for `not exists`),
`all y: Sort [where C] . C`; `exists y, z: K` introduces several variables. `a REACHES b VIA P [within N]
[AVOIDING v: K where C]` is an atom. Lattice comparisons are `<=`, `<`, `>=`, `>`, and `join(a, b)`, `meet(a, b)`.
Operators are words where a word reads better (`inside`, `adjoins`, `owned by`) and symbols only for
comparison (`=`, `<`) and match (`~`). `=` is equality, never assignment (Regal's `use-assignment-operator`
lesson: do not offer three equals).

Why `forbid`/`require` and not `deny`/`allow`: allow-lists suggest a default-deny engine, which is Cedar's model
and not ours; here the default is Clean and a rule only narrates a violation.

## 5. Error-message design

Principles, each from a failure mode in chapter 02:

1. **User words, not theory words.** "this condition ties nothing to the thing you are checking" not "negation
   is not guarded"; "unknown field `line`; did you mean `start_line`?" not "unbound identifier". Theory terms
   appear only in `--explain-error` pages.
2. **Show the span and the fix.** Every error names a file position, underlines the smallest culprit, and ends with a
   `help:` line that is runnable or copyable. No error ends with "invalid rule".
3. **One error code, one explain page, one golden test.** `frob explain GRL0nn` renders the page; CI fails if a
   code lacks a page, a golden test, or a did-you-mean case (v1 already requires golden tests per code, spec
   section 10).
4. **Did-you-mean from the catalog.** Misspelled kinds, fields, relations and host functions suggest the nearest
   catalog word by edit distance, restricted to the sort that fits the position (a field after `.`, a kind after `:`).
5. **Never silent.** Anything that would make a rule silently never fire is an error or a lint at load time: unknown
   word, an empty table column, a regex that cannot match, a `where` that is always false, a field read that can be
   Absent without `present(...)`, an unreachable `or` branch.
6. **Runtime messages carry the K3 reason.** A finding's Unresolved reason is one of a closed, documented set
   (`missing-info`, `budget`, `incomplete-universe`, `assumed:<claim>`, `parse-error`, `adapter-missing`) and the
   message says what to do ("resolve the May edge, or add `frob:tests`").

Format (rustc-like, deliberately familiar):

```
error[GRL021]: this check is not tied to the thing you are looking at
  --> packs/acme/rules/ACME001.grl:7:11
   |
 7 |   require exists d: Directive("todo")
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^ `d` is never related to `c`
   = help: add a link such as `where d adjoins c`, or `where d inside c.file`
   = explain: frob explain GRL021
```

Catalog of new and changed codes (v1 GRL001-GRL019 keep their numbers where the construct survives):

| code | meaning, in user words | example help line |
|---|---|---|
| GRL020 | clause has neither `forbid` nor `require`, or both | "a clause either forbids a thing or requires it; split it into two clauses" |
| GRL021 | unanchored negation or `all`: a variable is not related to anything in scope | "add a relation to `c`, or this would range over everything" |
| GRL022 | `or` branches bind different variables | "both sides of `or` must mention `d`, or move `d` out of the `or`" |
| GRL023 | unbound variable (used before it is introduced) | "introduce it with `exists d: Kind` before using it" |
| GRL024 | recursion or a negative cycle among `let`/`table`/aggregates, with the path | "`a` uses `b`, `b` uses `a` (with `no`); break the cycle or merge them" |
| GRL025 | cost: width above the pack cap, or a closure with no `within` | "this joins five things at once; name the middle with `let` or add `within 12`" |
| GRL026 | sort mismatch (comparing `Label` with `Severity`, adding `ms` and `px`) | "`Label` and `Severity` are different scales; compare against a `Label`" |
| GRL027 | lattice comparison with `=` on an order sort, or a declared order that is not a lattice | "write `a <= b`; `a = b` ignores the order" |
| GRL028 | reserved: GRL017 (`certainly`/`possibly` under negation) keeps its v1 number; this slot is unused | "move it out of the `no`" |
| GRL029 | fix is not linear, overlaps another fix, or `fixed` example is not clean | "the fixed example still fires `X`; fix the fix or the example" |
| GRL030 | unreadable field: may be Absent and neither `present(...)` nor `unresolved when absent` is used | "`c.owner` may be missing; test `present(c.owner)` first or mark the rule unresolved when absent" |
| GRL031 | rule has no `fire` or no `clean` example (v1 GRL011 retained) | "add an example that fires and one that stays clean" |
| GRL032 | schema: table column or config key not found | "config has `invariants.forbid_import`; did you mean `forbid_imports`?" |
| GRL033 | a clause that can never fire (always-false filter) or never be clean (always-true) | "`knob.depth < 0` is never true; check the default" |

A handful of full examples (the golden tests would store these verbatim):

```
error[GRL023]: `d` is used before it is introduced
  --> rules/X.grl:5:18
   |
 5 |   require d adjoins c
   |           ^ not introduced
   = help: write `require exists d: Directive where d adjoins c`
```

```
error[GRL022]: the two sides of `or` look at different things
  --> rules/X.grl:9:3
   |
 9 |   require exists d: Directive where d adjoins c
10 |        or exists e: Comment where e adjoins c
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `e` is only here
   = help: if you want "either kind of neighbor", use `exists n: Directive|Comment where n adjoins c`
```

```
warning[GRL030]: `m.owner` may be missing
  --> rules/Y.grl:4:21
   |
 4 |   forbid m.owner = ""
   |          ^^^^^^^ no value when the model omits an owner
   = help: `forbid present(m.owner) and m.owner = ""` or `forbid not present(m.owner)`
```

Runtime (finding) messages in the same spirit:

```
unresolved[budget]: VMOD018 on test t_login for unit auth::login
  the search for a call path stopped after 12 levels; 3 call edges beyond are unexplored
  help: raise `knob depth`, or link the test with `frob:tests auth::login`
```

Message templates (`report x "..."`) are type-checked at load: `{x.f}` must be a field of `x`'s kind,
`{row.reason}` must come from a variable in scope, and a template that names a Maybe-Absent field renders `(none)`
instead of the empty string (a finding that says nothing is a bug).

Editor tooling follows from the keyword-led shape: completion after `for x:` lists catalog kinds; after `x.` lists
that kind's fields; after `REACHES ... VIA` lists edge labels; `frob rule fmt` is canonical and idempotent; hover
shows the cost class and prefilter. Verified: nothing here was built or measured beyond the line counts.
