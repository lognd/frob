# Grimble design: index

> **Status:** current | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

The map of the grimble design. One concept has one normative file. Section numbers are stable: code and tests cite "grmb-spec 6.5" or "binding.md section 7", and each hub file below carries a Contents table naming the file that now holds every section. Implementation status was set by comparing every rule id and feature with the code; the status words are implemented, partial and planned. N is normative (a statement a rule or a test enforces), I is informative.

Requirements and the V-model of grimble live in [system-requirements.md](system-requirements.md) (the human view) and `design/requirements.grmb` (the machine view, checked by `grimble check`).

## Concept to file

| Concept | File | N or I | Status |
|---|---|---|---|
| The language, scope and the section index | [grmb-spec.md](grmb-spec.md) | N | implemented |
| Lexical structure, keywords, `use`, versioning | [grmb-lexical.md](grmb-lexical.md) | N | implemented |
| Architecture entities (node, flow, contract, claim, vmodel, boundary, pack) | [grmb-entities.md](grmb-entities.md) | N | implemented |
| Templates, extend, ceilings, item EBNF, name scoping | [grmb-grammar-scoping.md](grmb-grammar-scoping.md) | N | implemented |
| Selectors, exceptions, directives in `.grmb` | [grmb-selectors-exceptions.md](grmb-selectors-exceptions.md) | N | implemented |
| Planning layer grammar | [grmb-planning-grammar.md](grmb-planning-grammar.md) | N | implemented |
| Planning semantics (sets, goals, scenario typing, error sets) | [planning-semantics.md](planning-semantics.md) | N | implemented |
| Planning binding, V-model, impl chains | [planning-binding-and-chains.md](planning-binding-and-chains.md) | N | implemented, chain rules planned |
| Ambient faults, holes, open sets | [planning-ambient-faults.md](planning-ambient-faults.md) | N | implemented |
| Every language rule table (MDL, SYS, FLOW, CLAIM, PLAN, AMB), graph JSON | [grmb-rules.md](grmb-rules.md) | N | partial (see the status note: PLAN021-026, PLAN030-034, PLAN040, PLAN050-056, PM040-PM049 planned) |
| Open questions, the model and the substrate | [grmb-model-substrate.md](grmb-model-substrate.md) | I | partial |
| Conformance corpus, worked example, milestones | [conformance.md](conformance.md) | N for 18.1, I otherwise | implemented |
| Binding: definitions, decisions | [binding.md](binding.md) | N | implemented |
| Binding: the four sources | [binding-sources.md](binding-sources.md) | N | partial (SCIP and LSP ingest planned) |
| Binding: identity, rename, cross-language | [binding-identity.md](binding-identity.md) | N | partial |
| Binding: SYS drift and binding rules | [binding-rules.md](binding-rules.md) | N | implemented |
| Binding: capability matrix | [binding-capability-matrix.md](binding-capability-matrix.md) | N | implemented |
| Binding: queries, examples, corpus, open questions | [binding-corpus-and-open.md](binding-corpus-and-open.md) | N and I | partial |
| Capability language (atoms, grants, providers, taint, exceptions) | [capabilities.md](capabilities.md) | N | partial (section 13 ids collide with shipped ids: see its status note) |
| Rule families: index and decisions | [rule-families.md](rule-families.md) | N | partial |
| NEAT | [rule-families-neat.md](rule-families-neat.md) | N | partial (see the status note in the file) |
| COH | [rule-families-coh.md](rule-families-coh.md) | N | implemented |
| CI and DK | [rule-families-ci.md](rule-families-ci.md) | N | implemented |
| Lint portability | [lint-classification.md](lint-classification.md) | I | implemented |
| Output atoms (LOG001, LOG002) | [output-atoms.md](output-atoms.md), [output-atoms-languages.md](output-atoms-languages.md) | I | partial |
| New-language research | [language-expansion.md](language-expansion.md), [language-expansion-grammars.md](language-expansion-grammars.md) | I | informative |
| System requirements | [system-requirements.md](system-requirements.md) | N | implemented |
| Use-case modeling | [use-case-modeling.md](use-case-modeling.md) | I | implemented |

## Stability

Intended to be frozen at 0.533 (changing it is a language major bump, grmb-lexical 3.4): the `.grmb` grammar and keyword table of major 2, every rule id that has code, the `grimble.toml` key names, the JSON envelope. Experimental: rule ids marked planned, taint and profile coverage per language, the planning-layer chain rules, `grimble.packs.lock` pack contents.
