# Design map

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** contributor

How frob, grimble and crunk are built, and why. These pages are for contributors; to use a product, start
at the [docs index](../README.md). Accepted decisions and their precedence are in the
[decision log](../decisions/README.md); each design page carries the records it owns under its
`Decision records` heading.

Read [shared/charter.md](shared/charter.md) first (goals, the three products, the monorepo, boundaries),
then [shared/architecture.md](shared/architecture.md) and [shared/cli-contract.md](shared/cli-contract.md).

## Shared substrate (`shared/`)

| Page | Covers |
|---|---|
| [charter.md](shared/charter.md) | goals, non-goals, principles; the product split and the placement test; monorepo layout and publishing; the crate table and dependency rules |
| [architecture.md](shared/architecture.md) | workspace layering, data flow, storage, errors, logging, config; git via gix, bounded spawns; the path and time disciplines |
| [cli-contract.md](shared/cli-contract.md) | verb surface, JSON envelope, exit codes, idempotency, jobs; diagnostics that teach; the web GUI and TUI |
| [code-model.md](shared/code-model.md) | symbols, symref grammar, digests and the lock, the directive DSL, one adapter chapter per language |
| [config-consolidation.md](shared/config-consolidation.md) | draft: every config, lock, baseline and ledger file surveyed; the target of one authored file, one lock and one baseline, with crunk folded in; requests in the config and approvals in the lock; no migration (old files are an error), slices; the settled vmodel v2 and reach-rules items |
| [universal-model.md](shared/universal-model.md) | the universal structural model U: scope graph, provenance, the answer lattice, the query interface |
| [rules.md](shared/rules.md) | rule derivation, families, the check pipeline, waivers and the ratchet, rule authoring and testing |
| [grl-spec.md](shared/grl-spec.md) | GRL, the grimble rule language |
| [packs-and-plugins.md](shared/packs-and-plugins.md) | the one extension mechanism: data packs, declarative plans, WASM rules, the drift-lock |
| [security.md](shared/security.md) | security of packs, plugins, tool stages and the mirror |
| [tutorial.md](shared/tutorial.md) | draft: the `tutorial` verb for all three products: choose-your-own-adventure topics, one shared engine in gob-cli, drift locks |
| [drift-lock-v2.md](shared/drift-lock-v2.md) | draft: audit of every drift mechanism (frob:doc, ack, GEN001, mirrors, tutorial manifest) and one lock model with reviewer identity, name-level anchors, `frob stale`, batch and revoke; test bank |
| [verb-cohesion.md](shared/verb-cohesion.md) | draft: audit of every verb and flag of the three products, one verb grammar (shared head, `noun verb`, one flag vocabulary), rename and move table, slices |
| [discoverability.md](shared/discoverability.md) | draft: audit, run against the binaries, of whether every frob, grimble and crunk feature is reachable from `--help` by breadcrumbs; journeys, a breadcrumb contract and its walk test, slices DS1 to DS17 |
| [refactoring.md](shared/refactoring.md) | draft: lock-in map for moves and renames, the pin inventory, blast radius, and the verbs (`refactor impact`, `mv`, `rename`, `move-symbol`) that earn their place |
| [adoption.md](shared/adoption.md) | draft: capability discovery for downstream users: gap findings (non-violation class), `frob next`, adoption ladder in frob.toml, when to fail closed, init scaffolds, fixture bank |
| [sibling-contract.md](shared/sibling-contract.md) | the sibling `--json` contract (`gob.sibling/1`, `grimble.graph/1`), see also [schemas/sibling.json](../schemas/sibling.json) |
| [build-test-ci.md](shared/build-test-ci.md) | build locality, test kinds, generated artifacts, CI budget, release and CI across the products |
| [release-reuse-dev-artifacts.md](shared/release-reuse-dev-artifacts.md) | design note, not implemented: release.yml reuses the same commit's dev artifacts (checksum and provenance verified) and builds Windows wheels from prebuilt binaries instead of rebuilding |
| [throughput.md](shared/throughput.md) | draft: dated audit (2026-12-18) of where development wall time goes (red CI, closing ceremony, evidence, builds, landing), the binding constraint on one host, and an ordered plan with estimated gains |
| [throughput-2026-12/](shared/throughput-2026-12/00-START-HERE.md) | agreed on 25 December 2026, not built yet: quick checks before landing, all tests afterwards in batches, builds on GitHub instead of the PC; 13 decisions, tickets, evidence |
| [open-points-2026-12/](shared/open-points-2026-12/00-START-HERE.md) | decided on 25 December 2026, not built yet: crunk, the rule language on one page, what stayed open in the model language and in frob, all commands of the three programs; 48 decisions, tickets, evidence |
| [pages-2026-12/](shared/pages-2026-12/README.md) | agreed, not built yet: every fact has one home, a page stays while something needs it, the model names its page; 6 decisions, tickets, the list of pages that go |
| [smell-litmus-research.md](shared/smell-litmus-research.md) | research proposal: which smells have a mechanical litmus test; co-change and structure rules (HIST001-004, DUP007, STAB001, COH005), an experiment on this repository, disputes, name polls and an 11-ticket plan |
| [documentation.md](shared/documentation.md) | one home per kind of knowledge, generated versus written pages, ADRs, rustdoc discipline, the navigation contract |

## frob (`frob/`, `mirror/`)

| Page | Covers |
|---|---|
| [tickets.md](frob/tickets.md) | the ledger, ids, data model, workflow, leases, evidence, landing, the ticket branch and the tracker mirror |
| [distributed-tickets.md](frob/distributed-tickets.md) | many people and agents on one ledger: claims, leases, freshness, sync, land divergence |
| [pm-and-releases.md](frob/pm-and-releases.md) | user stories, definition of ready/done, cycles, forecasts, WIP; the scrumban release flow |
| [output.md](frob/output.md) | draft: pretty TTY output, stage events, logging |
| [update.md](frob/update.md) | `frob self update`: build identity and order, release source and cache, consent, checksum, the executable swap, exit codes |
| [migration.md](frob/migration.md) | what migrates from v1 and the compatibility promises |
| [mirror/model.md](mirror/model.md) | the formal TLA+ model of the one-way ticket mirror, with its TLC configs |

## grimble (`grimble/`, `dup.md`)

The language specification, binding semantics, rule families, output atoms and capability language live under
`docs/design/grimble/`, indexed by [grimble/README.md](grimble/README.md) (reading order, page status, normative or
informative). Every fact of the language (keyword, clause, debt and evidence form, rule id, rename) is defined once,
in [grimble/LANGUAGE.md](grimble/LANGUAGE.md); the design pages hold the rationale; the requirements are in
[grimble/system-requirements.md](grimble/system-requirements.md). The order and layout `grimble fmt` enforces is
[grimble/fmt-canonical.md](grimble/fmt-canonical.md). The rule language itself is
[shared/grl-spec.md](shared/grl-spec.md). Planned work (slices, planned rules and syntax, audits, tickets) as one model with derived built-ness:
[grimble/work-truth.md](grimble/work-truth.md) (draft, decided). How audits, surveys, agent reports and owner questions enter the corpus: [grimble/authoring-surface.md](grimble/authoring-surface.md) (draft). Duplicate-code tiers and their cost are in [dup.md](dup.md). How the workspace reuses its own crates (a dated audit): [library-reuse-audit.md](library-reuse-audit.md) (historical). Design branches not yet merged (read them by branch name, they are not on dev-next): `design/lang-explore` (language-v3-exploration.md), `design/platform-stress` (platform model, stress findings, scalability), `design/best-practices-survey`, `design/units-from-lithos`.

## crunk (`crunk/`)

| Page | Covers |
|---|---|
| [crunk.md](crunk/crunk.md) | crunk as an agent-first design tool: text sources, check tiers, solve and render, agent verbs, lint families, the review lock |
| [research/run1-ai-slop-and-designers.md](crunk/research/run1-ai-slop-and-designers.md) | crunk research run 1: AI-site tells, vetted designers, first principles (draft) |
| [research/run2-process-motion-i18n-trust.md](crunk/research/run2-process-motion-i18n-trust.md) | crunk research run 2: process, motion, i18n, trust (draft) |
| [research/run3-gaps-and-structure.md](crunk/research/run3-gaps-and-structure.md) | crunk research run 3: gaps, structure, accessibility (draft) |
| [research/tooling.md](crunk/research/tooling.md) | crunk tooling candidates and verdicts (draft) |
| [research/synthesis.md](crunk/research/synthesis.md) | crunk synthesis: vision, rule catalogue, architecture, work breakdown, risks (draft) |
| [research/tickets.md](crunk/research/tickets.md) | crunk ULID map of the filed crunk tickets (draft) |
