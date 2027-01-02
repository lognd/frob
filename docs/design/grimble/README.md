# Grimble design: index

> **Status:** current | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

The map of the grimble design, and the one rule that keeps it from scattering.

## The rule: one source of truth

**A fact of the `.grmb` language is DEFINED in exactly one place: [LANGUAGE.md](LANGUAGE.md), or its generated twin.** A fact is a keyword, an item head, a clause or key, a default, a debt or evidence form, a rule id, or a rename.

- A design page holds the rationale: the problem, the options, the argument, the worked example, the slices. It names a fact and links to LANGUAGE.md; it does not restate the fact's definition, and a table of keywords or rule rows in a design page is a draft to be moved, not a second source.
- A new or changed fact is first a row in LANGUAGE.md, marked `planned` or `open`, with a link to the page that argues for it. It becomes `adopted` in the commit that builds it.
- What code already knows is generated, not written: the keyword lists come from `crates/grimble-model/src/keywords.rs`, a built rule from its declaration (`docs/reference/rules/`). Until the generated twin exists those two are the record and LANGUAGE.md follows them.
- Syntax (EBNF) stays in the three grammar pages named below; LANGUAGE.md links to a production and does not copy it.
- Places that still break this rule, and the check that will enforce it, are in [SOURCE-OF-TRUTH-CHECKLIST.md](SOURCE-OF-TRUTH-CHECKLIST.md).

Section numbers are stable: code and tests cite "grmb-spec 6.5" or "binding.md section 7", and each hub file carries a Contents table naming the file that holds every section. N is normative (a statement a rule or a test enforces), I is informative.

## Reading order

1. [LANGUAGE.md](LANGUAGE.md): every word, form and rule id on one page, with its status.
2. [grmb-spec.md](grmb-spec.md): purpose, scope, layers, the section map.
3. Syntax: [grmb-lexical.md](grmb-lexical.md), [grmb-grammar-scoping.md](grmb-grammar-scoping.md), [grmb-planning-grammar.md](grmb-planning-grammar.md).
4. Meaning: [grmb-items.md](grmb-items.md), [grmb-selectors-exceptions.md](grmb-selectors-exceptions.md), [planning-semantics.md](planning-semantics.md), [capabilities.md](capabilities.md), [binding.md](binding.md).
5. Rules: [grmb-rules.md](grmb-rules.md), [binding-rules.md](binding-rules.md), [rule-families.md](rule-families.md), and `docs/design/shared/rules.md` for the pipeline and the EXC family.
6. The review that started the cleanup: [language-audit.md](language-audit.md). A later one, still a proposal and not the current language: [review-2026-12/00-START-HERE.md](review-2026-12/00-START-HERE.md).
7. The designs in flight, in dependency order: [evidence-strength.md](evidence-strength.md), [evidence-foundations.md](evidence-foundations.md), [reach-rules.md](reach-rules.md), [links.md](links.md), [independent-approval.md](independent-approval.md), [debt-forms.md](debt-forms.md), [boundaries.md](boundaries.md), [step-properties.md](step-properties.md), [code-proofs.md](code-proofs.md), [concurrency.md](concurrency.md), [distributed-stacks.md](distributed-stacks.md), [work-truth.md](work-truth.md) (how planned work, audits and tickets are checked against the code), [authoring-surface.md](authoring-surface.md) (how audits, reports and owner questions enter it).

Requirements and the V-model of grimble itself live in [system-requirements.md](system-requirements.md) (the human view) and `design/requirements.grmb` (the machine view, checked by `grimble check`).

## Page status

Design status: **adopted** (the page describes the language as built, or every decision it asked for is recorded), **open** (at least one owner decision is pending; LANGUAGE.md 10 lists them), **superseded** (replaced in whole or in part; the replacement is named). Built is the implementation status: implemented, partial, planned. This column is about the design; the `Status:` header of each page keeps the documentation vocabulary (`current`, `draft`, `historical`, `generated`, `superseded-by`).

### The reference

| Page | Holds | Design status |
|---|---|---|
| [LANGUAGE.md](LANGUAGE.md) | the canonical reference: every language fact, one line each | adopted as the source of truth; a skeleton until the generated twin exists |
| [SOURCE-OF-TRUTH-CHECKLIST.md](SOURCE-OF-TRUTH-CHECKLIST.md) | duplicate definitions, contradictions, the generated split, the drift check | open (a work list) |

### The specification (the language as built)

| Concept | File | N or I | Design status | Built |
|---|---|---|---|---|
| The language, scope and the section index | [grmb-spec.md](grmb-spec.md) | N | adopted | implemented |
| Lexical structure, keywords, `use`, versioning | [grmb-lexical.md](grmb-lexical.md) | N | adopted (the three renames are on dev-next) | implemented |
| Architecture entities (node, flow, contract, claim, vmodel, boundary, pack) | [grmb-items.md](grmb-items.md) | N | adopted; boundary, `clearance`, `vmodel` and `proof` have decided changes not yet applied | implemented |
| Templates, extend, ceilings, item EBNF, name scoping | [grmb-grammar-scoping.md](grmb-grammar-scoping.md) | N | adopted | implemented |
| Selectors, exceptions, directives in `.grmb` | [grmb-selectors-exceptions.md](grmb-selectors-exceptions.md) | N | adopted; section 7 is to be rewritten around the four debt words (debt-forms slice D6) | implemented |
| Planning layer grammar | [grmb-planning-grammar.md](grmb-planning-grammar.md) | N | adopted | implemented |
| Planning semantics (sets, goals, scenario typing, error sets) | [planning-semantics.md](planning-semantics.md) | N | adopted | implemented |
| Planning binding, V-model, impl chains | [planning-binding-and-chains.md](planning-binding-and-chains.md) | N | adopted | implemented, chain rules planned |
| Ambient faults, holes, open sets | [planning-ambient-faults.md](planning-ambient-faults.md) | N | adopted | implemented |
| Rule tables (MDL, PLAN, SYS015 and SYS016, AMB, PM), graph JSON | [grmb-rules.md](grmb-rules.md) | N | adopted | partial (see its status note) |
| Open questions, the model and the substrate | [grmb-model-substrate.md](grmb-model-substrate.md) | I | adopted | partial |
| Conformance corpus, worked example, milestones | [conformance.md](conformance.md) | N for 18.1, I otherwise | adopted | implemented |
| Capability language (atoms, grants, providers, taint, exceptions) | [capabilities.md](capabilities.md) | N | adopted; section 13 ids collide with shipped ids (see its status note) | partial |
| System requirements | [system-requirements.md](system-requirements.md) | N | adopted | implemented |
| Use-case modeling | [use-case-modeling.md](use-case-modeling.md) | I | adopted | implemented |

### Binding

| Concept | File | N or I | Design status | Built |
|---|---|---|---|---|
| Definitions, decisions | [binding.md](binding.md) | N | adopted | implemented |
| The four sources | [binding-sources.md](binding-sources.md) | N | adopted | partial (SCIP and LSP ingest planned) |
| Identity, rename, cross-language | [binding-identity.md](binding-identity.md) | N | adopted | partial |
| SYS drift and binding rules | [binding-rules.md](binding-rules.md) | N | adopted | implemented |
| Capability matrix | [binding-capability-matrix.md](binding-capability-matrix.md) | N | adopted | implemented |
| Queries, examples, corpus, open questions | [binding-corpus-and-open.md](binding-corpus-and-open.md) | N and I | adopted | partial |

### Code rule families and atoms

| Concept | File | N or I | Design status | Built |
|---|---|---|---|---|
| Rule families: index and decisions | [rule-families.md](rule-families.md) | N | adopted | partial |
| NEAT | [rule-families-neat.md](rule-families-neat.md) | N | adopted | partial (see the status note in the file) |
| COH | [rule-families-coh.md](rule-families-coh.md) | N | adopted | implemented |
| CI and DK | [rule-families-ci.md](rule-families-ci.md) | N | adopted | implemented |
| Lint portability | [lint-classification.md](lint-classification.md) | I | adopted | implemented |
| Output atoms (LOG001, LOG002) | [output-atoms.md](output-atoms.md), [output-atoms-languages.md](output-atoms-languages.md) | I | adopted | partial |
| New-language research | [language-expansion.md](language-expansion.md), [language-expansion-grammars.md](language-expansion-grammars.md) | I | adopted | informative |

### Designs in flight (rationale; none is a source of language facts)

| Concept | File | Design status | Built |
|---|---|---|---|
| Audit of every word; owner decisions A to F | [language-audit.md](language-audit.md) | open (decision F); its section 3 is superseded by boundaries.md | review only |
| Ten reserved words with no meaning: keep with a rule or delete | [reserved-words.md](reserved-words.md) | draft | planned |
| Pilot: code-illion, a practice-programming service that never runs a submission (expressivity test) | [pilot-code-illion.md](pilot-code-illion.md) | draft | planned |
| The three keyword renames | [keyword-renames.md](keyword-renames.md) | adopted | on dev-next |
| Debt forms: `sorry`, `accept`, `exempt`, `assumed` | [debt-forms.md](debt-forms.md) | open (its section 8) | planned |
| Boundaries: flow, level pair, enforcer, evidence | [boundaries.md](boundaries.md) | open (its section 14); rulings A, B, C, E applied | planned |
| Evidence strength: obligations, tiers, `artifact` and `decision` | [evidence-strength.md](evidence-strength.md) | open (the two words) | partial (VMOD014 and `for idempotent` on dev-next) |
| Evidence foundations: the decisions behind the evidence design | [evidence-foundations.md](evidence-foundations.md) | adopted (decision 11 is interim) | planned |
| Reach rules: when a test reaches what it is cited for | [reach-rules.md](reach-rules.md) | open (its section 8 items 3, 5, 6); superseded in part by links.md and evidence-foundations.md | partial |
| Links: edges the call graph cannot see | [links.md](links.md) | decided | planned |
| Independent approval | [independent-approval.md](independent-approval.md) | open (its section 11 items 1, 4, 5, 6) | planned |
| Work truth: plan, audits, tickets as items; built-ness derived | [work-truth.md](work-truth.md) | decided 2026-12-17 (14 of 14 adopted) | planned |
| Authoring surface: where audits, surveys, reports and owner questions enter the corpus | [authoring-surface.md](authoring-surface.md) | open (sections 12 and 13.7, 15 items) | planned |
| Unbounded effects (`unbounded-effect/<cause>`, formerly unknown callees): bypass analysis, site-pinned vouches, taint | [unknown-callee.md](unknown-callee.md) | open (its section 9) | planned |
| Step properties: `idempotent`, `atomic`, `compensate`, `within` | [step-properties.md](step-properties.md) | open (its section 10) | planned |
| Code proofs and keywords with teeth | [code-proofs.md](code-proofs.md) | open (its section 13, remaining); its boundary parts are superseded by boundaries.md | planned |
| Concurrency: `exclusive`, `shared`, RACE rules | [concurrency.md](concurrency.md) | adopted (all seven decided) | planned |
| Distributed stacks: `offers`, `needs`, GUAR rules | [distributed-stacks.md](distributed-stacks.md) | open (its section 7) | planned |
| vmodel v2: a type-checked specification | [vmodel-v2.md](vmodel-v2.md) | open (its section 12 items 14 to 17); superseded in part by evidence-strength.md and evidence-foundations.md | partial (slice 1) |
| Canonical declaration order and layout enforced by `grimble fmt` | [fmt-canonical.md](fmt-canonical.md) | adopted | built |
| Cohesion: flows, use cases, the V-model and capabilities as one language | [cohesion.md](cohesion.md) | open (its section 12) | partial |
| Claim compaction: one quantified `where` claim for a layer fence, and the rest of lithos's boilerplate | [claim-compaction.md](claim-compaction.md) | open (D1 to D7 decided; its section 11 open) | planned (ticket 01MB9C04G3TTWZ8GXEZ4892CAZ; slices S2 to S9 ticketed) |
| Load-time evaluation (Zig-style comptime), declared attr types and interfaces, and the error rules for them; raw polls and bibliography in [comptime-polls.md](comptime-polls.md) | [comptime.md](comptime.md) | open (D1 to D18 decided; its section 13 open) | planned (ticket 01MBACM33QG0VES6135RPP9RAB; slices CT0 to CT10) |
| Grimble's type system aligned to quartzite: quantities as primitive types, dimension algebra, kinds, affine and log units, ranges, the UNIT error family and its polls; amends comptime.md D13 and D17 | [types-quartzite.md](types-quartzite.md) | open (Q1 to Q16 decided; its section 11 open) | planned (ticket 01MBAEB9VSEAHMJ90SD19J3AR0; slices QZ1 to QZ10) |
| Flows v2: who depends on whom, which way data moves, FLOW rules | [flows-v2.md](flows-v2.md) | open (its section 11) | partial (L1 to L4 built) |
| Language v2: one grammar and one build order for flows, cohesion and guarantees | [language-v2.md](language-v2.md) | open (its section 9) | partial |
| Language v3 exploration: system, actor, goal, step, scenario, impl and where evidence lives | [language-v3-exploration.md](language-v3-exploration.md) | draft (its section 11 open) | planned |
| Design guarantees: what a product may promise about flows, nodes and boundaries | [design-guarantees.md](design-guarantees.md) | open (its section 13) | planned |
| Capability narrowing audit: which atoms narrow by a static argument | [capability-narrowing-audit.md](capability-narrowing-audit.md) | draft | review only |
| Evidence judge: open questions | [evidence-judge-notes.md](evidence-judge-notes.md) | draft | planned |
| Test scope: which code is test code and the proof it does not ship | [test-scope.md](test-scope.md) | draft | planned |

## Stability

Intended to be frozen at 0.533 (changing it is a language major bump, grmb-lexical 3.4): the `.grmb` grammar and keyword table of major 2, every rule id that has code, the `grimble.toml` key names, the JSON envelope. The keyword table is not frozen in practice: before v1 a word is renamed or removed with no alias ([keyword-renames.md](keyword-renames.md) 1), which the checklist records as contradiction 20. Experimental: rule ids marked planned, taint and profile coverage per language, the planning-layer chain rules, `grimble.packs.lock` pack contents.
