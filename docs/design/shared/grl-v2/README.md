# GRL v2: design from first principles

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

Branch `design/grl-v2` (local, not pushed). Docs and one standalone Python experiment script; no Rust was built or
run. GRL v2 is an evolution of the shipped GRL (`docs/design/shared/grl-spec.md`), not a replacement: v1 is already
a mature three-valued, bounded rule language, and the audit found its problems are gaps (fixes unapplied, tiny
side catalog, no severities), not a wrong foundation.

Read first: the GRL expressivity audit (ticket 01MADYT7SWNW836KT6EVTF6C0Q, branch dev/grl-audit,
`docs/audits/grl-expressivity-2026-12.md`). This design does not repeat it and does not edit its files. Where this
design agrees with the audit's decisions D1-D6 it says so; where it extends them it says why.

Interpretation note: "grimble lang" is read as GRL plus the model-level constraints the grimble families
(SYS, CAP, FLOW, MDL, UNIT, PLAN, VMOD, links) enforce in Rust.

## Chapters

| file | contents |
|---|---|
| [01-foundations.md](01-foundations.md) | the mathematics, each section ending in the decision it forces; decorative ideas listed and dropped |
| [02-prior-art.md](02-prior-art.md) | Souffle, Datomic, CodeQL, Rego, Cedar, CUE/Dhall, Flix/Ascent, Alloy, Prolog, Semgrep, ast-grep, tree-sitter, Comby: steal and avoid |
| [03-core.md](03-core.md) | abstract syntax, types, three-valued semantics, bounded evaluation and cost classes, fixes, testing model, decisions with for/against |
| [04-surface-syntax.md](04-surface-syntax.md) | five syntaxes times the same 12 rules, measurements, comparison, pick, error-message design |
| [05-grimble-unification.md](05-grimble-unification.md) | model families as GRL rules, primitives, procedural remainder |
| [05a-check-mapping.md](05a-check-mapping.md) | all 430 standard rules: family, class, primitive, native source, GRL form |
| [06-parity.md](06-parity.md) | harness, corpora, divergence ledger, CI budget, forcing both forms, migration order, compile-to-replace |
| [07-roadmap.md](07-roadmap.md) | 17 slices with points, dependencies and filed tickets; experiments |
| [experiments/grl_toy.py.txt](experiments/grl_toy.py.txt) | standalone stdlib Python; four experiments, stored as .txt so the repo checks do not treat it as product code; copy to `grl_toy.py` and run `python -I grl_toy.py` |

## Key decisions

| decision | one-line rationale |
|---|---|
| Evolve v1, do not replace | the engine, spec and shipped packs already work; gaps are catalog and features |
| `for x: Kind` plus `forbid`/`require` replaces the polarity header | removes the hardest v1 concept (P+/P-/P0/Pn/Pc); polarity falls out of the keyword; `find ... report` stays as sugar |
| Dual-pass three-valued evaluation | equals Kleene (0 of 3000 disagreements), sound (0 unsound), 0.73 percent incomplete, documented |
| No user recursion; built-in regular-path closure with walk semantics | keeps the termination promise; polynomial via product automaton; `within N` gives Unknown, never No |
| Cost classes C0-C4, pack width cap 4 | gives authors a predictable price; std uncapped but reported |
| Lattice sorts with built-in join only | finite height means trivially terminating; user joins cannot be checked |
| `let` unifies def, side relations and knob | one typed, non-recursive, stratified abstraction |
| Absent field read is Unknown, never false | the Rego `!=` trap; fail closed |
| Fixes are linear guarded span rewrites; overlaps rejected | decidable, confluent in batch; lenses and category theory rejected as not earning their keep |
| Every rule carries fire, clean, and optionally fixed/unresolved examples | the example is the test and the spec; mdtest is the shared store for std rules |
| Pick surface A (forbid/require) | reads as the policy sentence, clause equals check equals message; Datalog is the internal form only |
| Parity: native stays fast, GRL form is the spec, harness compares, ledger is ticketed and shrink-only | modeled on crunk-parity's divergence ledger and Cedar's differential testing |
| Only C0-C2 rules are candidates to be replaced by compiled GRL | evidence-based: empty ledger for N runs and within 1.5x |

## Findings worth knowing

- Of 430 standard rules, a first-pass classification found 236 expressible with existing or audit-planned relations,
  132 needing a named primitive (TABLE alone covers 194 uses), and 62 inherently procedural.
- The audit's claim that `.code ~ /regex/` is the main crutch is consistent with the surface comparison: pattern
  tools cannot do joins, SQL hides Unknown, Datalog needs recursion; none of them removes the need for decorator and
  call-argument relations (audit D6).

## Tickets filed (slices S1-S17)

See the table in [07-roadmap.md](07-roadmap.md); 17 tickets, 93 points. The changelog fragment is under S1.

## Not verified

- No cargo, `frob check` or `grimble check` was run, as instructed. The toy interpreter is a model of the
  semantics, not the product engine; its random formulas are not the distribution of real rules.
- The classification in 05a comes from delegated reviewers; many rows were judged from rule summaries and family
  shape, not the Rust line by line. The unsure families are listed at the end of that file.
- Rule forms for FLOW007, FLOW001, VMOD001 and VMOD018 in chapter 04 are sketches that use proposed relation names.
- Citations marked [unverified] in chapters 01 and 02 were recalled from memory; DOIs and years need checking.
  Semgrep and Opengrep version numbers conflicted between sources.
- Points are estimates, not calibrated. Parity time budgets (90 s, 10-15 min) are targets, not measurements.
- Not checked: whether the audit's tickets have moved since this design started.

## Open questions for the owner

1. Is "grimble lang" the GRL-plus-model reading used here, or a separate model-description language (`.grmb`)? If
   separate, chapter 05 needs a different treatment.
2. Is surface A (forbid/require) acceptable as the single authoring syntax, with the polarity header and `P0/Pn/Pc`
   removed in one step (free under the pre-v1 rename policy), or should v1 spellings be accepted for one release?
3. Should the parity gate (PARITY001) fail closed from the start, or warn for a trial period while wave 1 lands?
4. Is the proposed "replace native by compiled GRL" end state wanted at all, or should native remain the only
   runtime and GRL purely the specification and oracle?
5. May GRL rules be authored by packs with width above 4 via `allow_width`, or should that be owner-gated?
