# The .grmb language: open questions, the model and the substrate

> **Status:** draft | **Owner:** grimble | **Decisions:** D6, D58, D65, D70-D74, D77, D124-D133, D139-D207 | **Audience:** rule author | **Implementation:** partial

One purpose: the open questions of the language (informative), and the kernel and substrate the language sits on (informative).

Split from [grmb-spec.md](grmb-spec.md) (ticket 01M962VX1CWZTAKRDFXDBDATY2); the section numbers are unchanged, so a citation of "grmb-spec.md N" names the section below. Other sections: see the [index in grmb-spec.md](grmb-spec.md#contents).

## 19. Open questions

The one open-questions list of the language (it replaces the old
grmb-spec 14.2, the planning layer's two open-question lists and the corpus GAPS.md). An
item is closed by a decision in decisions.toml and removed here.

Architecture layer:

1. Lattices: is a pack the right owner of a fifth trust level, or
   should a model file have a `lattice` item (4.1)?
2. Cross-model references: roots are isolated (3.1); two models sharing
   a contract need a cross-root reference or one root.
3. Selector text is sliced from the .grmb token stream and re-parsed by
   gob-walk (G07); is that enough for span fidelity?
4. Ids of the kernel verdicts and the five V-model closure rules
   (review M3); MDL014 covers construction errors only.
5. The discharge conditions of the proof ladder `L1`..`L5` (G03).
6. Model exceptions are clauses (MDL013 refuses directives), so frob's
   `accept` verb must edit a .grmb file; is `exceptions.toml` the better
   home?
7. `until=` is a date only; a metric target is not expressible.
8. A `growth` period: add `w` and `mo` to the time units, or keep `%/d`?
9. Claim verbs (`grimble:effects`, ...) are inert on .grmb units; keep,
   or make them MDL013?
10. A glob `use` silently admits a new file; require a count marker?
11. Exact `pack` pins need a model edit for a security fix; may
    `grimble packs update` rewrite the pin?
12. Is `renamed_from` enough for the ack planner, or should lock entries
    also key on a generated entity id stored in the file?

Planning layer (G-ids are the corpus gap ids the mockups cite):

13. G1: fork/join and fire-and-forget; `->` serializes them (f05, d04).
14. G2: a loop over a SUCCESS outcome (pagination, polling) (f06, d11).
15. G4: state machines and modes across scenarios (d06, d07).
16. G5: per-item partial failure (d08); G7: generic payloads (d11).
17. G6: prose-to-grmb authoring; renderings are read-only (f16).
18. G8: cross-cutting properties that are not a path (d09, d10).
19. G9: preemption, priority and hard deadlines (d02, d07).
20. G10: branching code paths inside one impl chain; until decided every
    branch needs its waypoints (14.7).
21. G11: delivery semantics (at-least-once, ordering) (d03, d04).
22. Async hand-off: whether R7 holds through a queue or task spawn.
23. Which atoms count as observable effects for R4 (logging, metrics).
24. Whether `sorry` needs `draft` sugar (D142), and how `vmodel kind
    decision`, `frob:decision` and decisions.toml relate (D145).
25. Actor as stakeholder (an actor that is not an event generator).
26. Two acceptance channels: a scenario's `verified_by ... for` arms and
    the acceptance criteria of the story `frob ticket plan` seeds from it
    (frob/pm-and-releases.md, PM015 vs PLAN006, PM038 vs PLAN004) judge one fact
    from two sides; the reconciliation is open.
27. `module`/`part of` and `system` both say "the unit this file belongs
    to"; a one-system-per-module model writes the name twice.
28. `flow ... condition on_ok|on_err` (4.2) is a second, untyped outcome
    mechanism next to step outcomes; whether it stays.
29. Whether a grmb `scenario` should be renamed (`use_case`) for Gherkin
    interop (D163 keeps it).

## 20. The model and the substrate

This section is the grimble model overview that stood in docs/design/grimble/grmb-spec.md section 20
(removed by ticket ~CTVPW94): what the model is, its
kernel, and how it meets the substrate. The binding relation, identity and
the capability matrix are in [binding.md](binding.md) (sections 12 to 15
and 7). Provenance: written under T-0001 (a v1-format id that migrates
with an alias); ownership after shared/charter.md: the grimble model is a new
language, v1 strata is deprecated and has no migration path (D136), crates
`grimble-model` (which holds the kernel; there is no `grimble-kernel` crate), `grimble-bind`. Inputs: notes/v1/strata.md
(surface grammar, kernel, 12 binding mechanisms, rule inputs, measured
adoption), the binding requirement in shared/charter.md, shared/code-model.md. Milestone 2
or later (D36).

### 20.1 What the model is

#### In one sentence

A typed architecture graph (nodes, flows, boundaries, claims, and a
V-model of requirements, designs, tests) whose elements bind to code
SYMBOLS in any language, checked by a small semantic kernel, with every
optional vocabulary (threat catalogs, reliability markers, compliance,
hosts) loaded as data packs rather than grammar.

Measured v1 adoption drives the cut: every consumer uses node, flow,
code, may, assert/assume, waive (now the exception kinds); two use the V-model; zero use policy,
scenario, refine, entity/architecture/configuration, host, Kerberos,
deploy, or the six-phase boundary grammar. 79 of 139 v1 keywords never
reached the prover.

The planning layer (sections 11-17, D124-D133) adds the left arm of
the V above the architecture: actors, goal variant trees, scenarios of
steps with typed outcomes and exhaustive handling, and impl blocks that
bind steps to code; it is the one behaviour construct, kept because it
is checkable.

#### Kernel

The kernel was planned as a crate `grimble-kernel` (never created); the built
part lives in `grimble-model` (`kernel.rs`: label closure, trust crossings and
flow rate; `claim.rs`: claim verdicts). Ported from the v1 strata kernel (Rust
already): label closure over flows with
boundary endorse/declassify, then **Status: planned**: SCC longest-path age, summed demand and
capacity utilisation, V-model closure (paired levels, five structural
rules, milestone known gaps), claim verdicts PROVED / REFUTED(witness) /
UNPROVABLE with auto-generated assumes, assume ownership and expiry.
An assumption that states no flow (a CWE weakness, a PII duty) is an
statement-form `assumed "..."` claim: owner and `until` date mandatory, Unresolved until
evidence, REFUTED once overdue, never a false `noflow` (section 4.4).
Everything else is a join between the model and the code graph.

#### Data packs

Threat obligations, reliability markers, compliance views, CVE
fingerprints, PII categories and every other optional vocabulary ship as
data packs, never as grammar; milestone 2 or later (D36). A pack
contributes capability atoms, detectors, callee vocabularies, inference
rules, claim templates, node kinds and (decision pending) lattice
extensions. packs-and-plugins.md (G04) is the definition: the pack format and its
JSON Schema, where packs live (built-in as inventory entries of the
shared registry crate, repository `packs/`, external by URL and digest),
the drift-lock `grimble.packs.lock`, materialization, how detectors
become matrix cells, and the three built-in packs `core-effects`,
`ci-github` and `rust-ecosystem`. This file does not repeat it.

#### Registry drift-lock

Kept in spirit: a registry row names a concept and its disposition
(`handled_by RULE`, `deferred ticket=<ulid>` with the ticket opaque to
grimble, `duplicate_of`, `out_of_scope caught_by`). In v2 the registry is generated from rule metadata plus
pack data, and the only hand-written part is dispositions for concepts
with no rule yet. Rows whose deferred ticket closes go red, as in v1.

#### Decided

Decided 2026-10-02: `.grmb` is its own language with its own parser
(leaf crate, spans for every construct, JSON export on day one, editor
grammar generated from the keyword table); FOREIGN symbols are Warn
until `[grimble] strict = true` in `grimble.toml`.

#### Corpus severities (decision, 2026-10-31)

The conformance corpus (`crates/grimble-model/tests/corpus`) expects only `error` and `unresolved`. Commit d7ea79ce8e retired Warn and Advisory (shared/rules.md 6.1.1), so every MDL rule that once warned (MDL005, MDL008 on `may` without a reason, MDL010, MDL012, MDL015, MDL017, MDL019) now reports as `error`; the stale `warn:` and `advisory:` expectations were rewritten, not the rules. The corpus parser rejects the retired keys so the test stays strict.

### 20.2 The model meets the substrate

The revision of 2026-10-04 audited the model against shared/universal-model.md
(notes/review/grimble-review.md found 4 HIGH, 12 MEDIUM and 7 LOW gaps) and
set the frame for the milestone-2 design tickets G01-G04: the full .grmb
specification (this file), binding semantics ([binding.md](binding.md)),
the sibling JSON contract (shared/sibling-contract.md), and packs and the
drift-lock (packs-and-plugins.md). The decisions below are D58.

#### The .grmb adapter

grimble-model owns a U adapter for .grmb at fidelity F4: entities are
`unit` nodes (kinds node, flow, contract, claim, vmodel, pack, template), selector
expressions are `apply(kind=select)` with May edges to the units they
match, and the four exception kinds are `attr` nodes (a matrix-build `template` is a unit of kind template whose `exempt` clauses are `attr` nodes), and
directives (`frob:doc`, `frob:ticket`, `grimble:...`) bind to entities
exactly as they bind to code units, so inside grimble every rule that
works on code works on the model, and `grimble fmt` is the alpha-normal
printer. frob cannot link grimble-model (products never depend on each
other, D28), and the substrate `Language` registry cannot name a
product adapter; so frob binds a `frob:` directive in a .grmb file only
from `grimble graph show --json` (schema `grimble.graph/1`, generated at
docs/schemas/ next to sibling.json): the entity list with spans and
Body and Doc facet digests, from which DRIFT between a design doc and
its entity and REF from an entity to a ticket are evaluated. A frob
without grimble sees .grmb as F0 opaque, and a `frob:` directive inside
it is reported Unresolved, never silently unbound. The grammar specification is this file (G01). Which files form a model is decided by
declared roots (`[grimble] models`), not by the walk: only files reachable
from a root through `use` load, an unreachable file is the orphan
finding MDL019 (error), and an include may not climb above its own directory
without the `outside` marker (section 3, D77).

#### The sibling contract and absence

`grimble check --json` emits a versioned document, `gob.sibling/1` (schema in
docs/schemas/sibling.json, hand-written until the derive generates it)
whose fields, version negotiation, merge rules and failure cases are
defined once in shared/sibling-contract.md; the `grimble.graph/1` export of the .grmb adapter above is section 3.8 there. frob validates the schema version and the compute
digest. When grimble.toml exists and the binary is absent
or incompatible, `frob check` emits one Unresolved finding per missing
product marked `required`, so the gate fails with exit 1 under the
default `[check] fail_on_unresolved = "required"` and `[check]
require_siblings = true` (both materialized); docs/design/shared/cli-contract.md section 2 is the
one definition of this mechanism and it closes the audit's "absent
grimble passes" hole. A standalone grimble run applies the same
mechanism to its own required Unresolved findings.

#### Report caching and batched reads

The architecture and PATH reports are pure in the walked file digests, the
lock file and the `[grimble]` knobs (plus `large_lines`), so `grimble check`
stores them as artifacts under the same digest as the binding summary
(`grimble-check::report_cache`). A hit reads and parses no file. On a miss
both passes share one git content reader (`Core::with_content`) instead of
reopening the repository per file, and the PATH scan runs per file in
parallel with a sequential, deterministic fold.

#### Orchestration and crates

The check pipeline (walk, inputs, per-file and repo rules, exceptions,
render) moves from frob-check into the substrate crate `gob-check`
that both frob and grimble drive; exception matching moves into
gob-rules (today it lives in frob-obligations' `apply_exceptions`;
ticket G06 moves it). grimble depends on gob-walk, gob-cache, gob-exec,
gob-ir, gob-symbols, gob-lock, gob-check and gob-rules, never on a frob
crate. The verbs are check, status, graph, shrink, init, doctor, fmt,
packs, explore, ack, exceptions and serve --mcp; `vet`
follows the cut (docs/design/shared/cli-contract.md section 1.4). The milestone-2 order, the 19
tickets G01-G19 and the critical path are stated once in
shared/build-test-ci.md, Milestone 2; this file does not repeat them. Crate
owners per shared/charter.md, including grimble-lints (NEAT) and the new
grimble-ci crate (CI, DK).

#### What grimble needs from U

A stable identity separate from the content hash (done in
shared/universal-model.md 2.2); selector semantics as a U query; detector and
atom registries in shared crates (docs/design/grimble/binding.md section 7.5); the `contract` facet in the
adapter contract (universal-model.md 7.1; replaces the earlier
normalized-signature query); a build-manifest reader (Cargo.toml,
pyproject, package.json, and the repository's CI files for CI012) as an
F2 manifest adapter so ownership can follow packages and CI can be
joined to the repository; polarity and subject count on Rule and
Finding types (docs/design/shared/rules.md section 2).

## 21. What frob gets from the model

grimble never knows about tickets.

- Tickets link to grimble entities with an `implements` link
  (`design:node/cli`); frob validates the target only through
  `grimble graph show --json` (Unresolved when grimble is absent). An epic can
  be "implement flow f_parse", and the flow's SYS005 finding closes when
  the ticket lands.
- Planning entities (`goal/...`, `scenario/...`, `impl/...`) are
  `implements` targets too; grimble emits their `status` and
  `obligations` in the graph export and frob adds the close guard
  `design_bound`, PM037-PM039, PM046-PM049 and `frob ticket plan --from-design`
  (section 17).
- Exceptions that name a ticket (`defer`, `hotfix`): grimble parses the
  `ticket=` value as opaque and emits it in `--json`; standalone grimble
  reports such an exception as UnresolvedExit, and frob evaluates the
  exit and the close guard from that JSON (docs/design/shared/rules.md section 10.2).
- The V-model is the requirements-to-tests traceability Jira lacks:
  requirement -> design decision -> ticket -> test, all symbols, all
  checked.
- `grimble status` renders the model with per-node drift counts;
  `grimble graph show --dot|--json` exports it; the frob GUI (shared/cli-contract.md) shows
  the same through grimble's `--json`.
