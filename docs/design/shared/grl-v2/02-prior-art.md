# 02. Prior art: what to steal and what to avoid

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

Two research passes: one on Datalog-family and policy languages (pages fetched), one on pattern-matching tools and
theory (three searches, thin verification). Links are listed where the page was read. Items marked [unverified]
come from memory. This chapter does not repeat the existing 17-system survey in `notes/research/rule-languages.md`
(lessons L1-L15, pitfalls P1-P15); it adds what that survey lacked or what changed.

## Query and Datalog systems

### Souffle
Steal: lazy provenance (rule id plus derivation height, `explain`, `explainnegation`), used for GRL `explain` and
`--why` computed only on request. Subsumption as a canonical-form tool for deduplicating findings.
Avoid: magic sets (the prefilter covers it), subsumption without crisp semantics.
Source: https://souffle-lang.github.io/provenance, https://souffle-lang.github.io/subsumption

### Datomic and DataScript
Steal: required-binding annotations on rule heads (we get the same from GRL021/023); "all `or` branches must bind
the same variables" (GRL022); `as-of` as a database filter (time is a filter on the fact base, used for the ledger
and baseline); `pull`-style output for structured `explain`.
Avoid: heuristic-only clause reordering (users cannot predict the cost; we publish a cost class instead).
Source: https://docs.datomic.com/query/query-data-reference.html, https://docs.datomic.com/reference/filters.html

### CodeQL
Steal: stratification check with a path in the diagnostic, "no base case means empty" diagnostic, finiteness
(every variable bound by a finite range), monotonic aggregates, `cached`-style memoization of shared `let`s.
Avoid: the class system (inheritance and charpreds are a second language), and non-monotone aggregate surprises
(CodeQL documents recursion through aggregates carefully; we forbid it).
Source: https://codeql.github.com/docs/ql-language-reference/recursion/, .../expressions/

### OPA Rego and Regal
Steal: partial evaluation as the model for Unknown (a query with unknown inputs returns residual conditions, which
is what Unresolved should carry); linting rules written in the language itself with categories; `todo_`-prefixed
skipped tests (our `example known-gap`).
Avoid: undefined as silent false (`!=` over an undefined operand silently does not fire, a notorious trap; GRL's
Absent reads are Unknown, never false); the `=`, `:=`, `==` triple (GRL has one `=`); the ban on negating `every`.
Source: https://www.openpolicyagent.org/docs/policy-language, .../policy-testing, https://github.com/StyraOSS/regal

### Cedar
Steal: forbid-overrides-permit as a fixed combining rule (in GRL, Fire beats Unresolved beats Clean; one total
order, no per-rule priority); schema-validated policies (our catalog and table typing, GRL032); differential testing
against a reference interpreter (the Cedar team found 4 validator bugs by proof and 21 by differential testing;
this is the model for parity, chapter 06); analyses as separate products.
Avoid: per-policy error swallowing (an evaluation error makes that policy not apply, which is fail-open; GRL
reports Unresolved); SMT in the CLI path (offline `rule analyze` only).
Source: https://docs.cedarpolicy.com/policies/syntax-policy.html, https://arxiv.org/abs/2407.01688,
https://www.amazon.science/publications/how-we-built-cedar-a-verification-guided-approach

### Dhall and CUE
Steal: meet-based merging (CUE values unify to the most specific consistent value) for config such as baselines,
waivers and knob overrides, with an error naming the conflicting path; totality as a guarantee (Dhall programs
always terminate, exactly the promise GRL makes).
Avoid: CUE disjunction default-marking (subtle), and a blunt recursion ban with no closure primitive (Dhall: leaves
users unable to express reachability; we provide `reaches`).
Source: https://cuelang.org/docs/concept/the-logic-of-cue/, https://dhall-lang.org/

### Flix, Ascent, Crepe, DDlog
Steal: lattice columns with built-in join (Flix, Madsen/Yee/Lhotak PLDI 2016, doi 10.1145/2908080.2908096
[unverified]); index selection from query patterns (Ascent, Crepe), which our planner mirrors.
Avoid: trusting user-supplied lattice functions (Flix does not check monotonicity); DDlog (repository archived,
Haskell/JDK toolchain); macro-time compilation (Ascent, Crepe compile Rust at build time; GRL packs load from disk).
Source: https://github.com/s-arash/ascent, https://github.com/ekzhang/crepe,
https://github.com/vmware-archive/differential-datalog

### Alloy 6
Steal: relational join and closure vocabulary; a counterexample as the unit of output (our `explain` shows the
witness); per-check explicit bounds (`within`, `scope`).
Avoid: treating "no counterexample in scope" as proof (it must be bounded-clean or Unknown, never Clean); SAT cost
unpredictability.
Source: https://alloytools.org/alloy6.html (checked)

### Prolog, tabling, miniKanren
Steal: tabling gives three-valued answers (true/false/undefined) under well-founded semantics (Chen and Warren,
JACM 1996, doi 10.1145/227595.227597 [unverified]), the same shape as Unknown; Datalog as the safe core.
Avoid: unification and function symbols (break finiteness), cut, and search-order semantics; microKanren (Hemann and
Friedman 2013, http://webyrd.net/scheme-2013/papers/HemannMuKanren2013.pdf [unverified]) is elegant but its
interleaving search has nothing to offer a finite fact base.

## Code-pattern tools

### Semgrep and Opengrep
Steal: taint labels with `requires: A and not B` as the model for evidence polarity (a label set with conditions);
metavariables with `...` for syntactic holes (GRL snippet patterns). Opengrep is the community fork (the repository dates from 2024-12-14); version numbers conflicted between sources, check releases before depending on either.
Avoid: YAML as the host for logic (nested boolean trees are unreadable; our rules are text with conditions);
evaluation order hidden in `patterns` lists.
Source: https://github.com/opengrep/opengrep

### ast-grep
Steal: relational rules `inside`, `has`, `follows`, `precedes`, with `field` selectors; the Rust crates
`ast-grep-core` and `ast-grep-config` (docs.rs `ast-grep-config` 0.44.0) as a possible embedded matcher.
Avoid: `stopBy` defaulting to `neighbor`: a silent trap, since `has` looks only one level deep unless told
otherwise. GRL `inside`/`has` are transitive, and `directly` is the explicit one-level form.
Source: https://ast-grep.github.io/guide/rule-config/relational-rule.html

### tree-sitter queries
Avoid: predicates are evaluated by the host and unknown predicates are silently ignored; a typo disables the rule.
GRL fails closed on any unknown word (project rule "unknown fails closed").
Steal: S-expression captures as a compact surface for single-node patterns (GRL snippet patterns cover this).

### Comby
Steal: delimiter-aware matching works with no grammar, a useful fallback for languages lacking an adapter.
Avoid: no AST, so no kinds, no joins; not a base for the language.

### rust-analyzer structural search and replace
Avoid depending on `ra_ap_ide_ssr`: unstable API and only for Rust. Useful as an inspiration for pairing a search
template with a replacement template, which is what `fix` does.

### Coccinelle
Steal: the semantic patch as a declarative before/after tied to a pattern (EuroSys 2008 [unverified]).
Avoid: its control-flow-sensitive matching engine; out of scope.

## What the survey changes about GRL v2

| lesson | source | where it lands |
|---|---|---|
| Absent must not mean false | Rego | GRL030, Absent reads are Unknown |
| One total combining order | Cedar | outcome lattice |
| Differential testing against a reference interpreter | Cedar | chapter 06 harness oracle |
| Provenance on demand | Souffle | `explain`, `--why` |
| Fail closed on unknown words | tree-sitter (negative), project rule | GRL032, load-time errors |
| Default relation depth is transitive | ast-grep (negative) | `inside` transitive, `directly` explicit |
| Lattice with built-in join only | Flix (negative) | no user join functions |
| Meet-merging config | CUE | baselines, waivers, knob overrides |
| Totality | Dhall | bounded-evaluation guarantee |
| Bounded search is not proof | Alloy | `within` yields Unknown |
| Linting rules in the language itself | Regal | chapter 05, rule-lint packs |

Verification status: Datalog-family claims come from pages fetched during research. Pattern-tool and theory
claims were checked far more thinly (three searches, no page fetches); all `[unverified]` DOIs and years need
confirmation before this chapter is quoted.
