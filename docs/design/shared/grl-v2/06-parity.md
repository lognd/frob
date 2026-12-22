# 06. Parity architecture

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

Goal: every standard check keeps its fast native Rust implementation and also has a GRL definition. A harness
runs both over shared corpora and compares findings. Disagreement is a bug unless it is in a ticketed ledger.
This turns the GRL definitions into a living specification and the native code into an optimized implementation of
it, with each acting as the other's test oracle (Cedar's differential-testing model, chapter 02).

## 1. What is compared

Both forms run through one adapter layer and one fact extraction (the base facts: parsed nodes, config, model,
diff). Each produces a list of findings, normalized to:

```
(code, file, span, outcome, subject_count, message_key, fix_present)
  outcome       = fire | unresolved(reason) | clean
  message_key   = rule id + clause index (not the rendered text)
  span          = start/end byte offsets of the reported node
```

Rendered message text and `explain` prose are not compared (they may be edited without touching logic); the
message key must match. Fix presence is compared, fix content is compared only for `safe` fixes (the bytes after
applying must match).

Trust boundary: because base-fact extraction is shared, parity tests the rule logic, not the parser or adapter.
Adapter bugs are covered by adapter tests and by mdtest on real files. This is stated in every report so a clean
parity run is not mistaken for proof of end-to-end correctness.

## 2. Corpora

| tier | input | produced by | role |
|---|---|---|---|
| T1 | mdtest corpora (167 files, `crates/<crate>/tests/mdtest/<id>.md`) | existing | each case already states the expected outcome; both forms must also meet it |
| T2 | repo self-run: the frob repo itself, at fixed commits | checked out | realistic distribution; slow, nightly |
| T3 | token mutations of T1 inputs (delete, swap, duplicate a token or line) | generated, fixed seeds | finds boundary and Unknown cases |
| T4 | grammar-generated models for MDL, FLOW, VMOD, SYS | generator per family | model families have few mdtest cases; generation covers graph shapes |
| T5 | monotone-refinement checks: refine an Unknown fact to Yes or No; the outcome may only move toward Fire/Clean, never flip | property test | catches unsound Unknown handling in either form |

T3 and T4 use a fixed seed in CI (reproducible) plus one rotating seed nightly; a failing seed is minimized and
stored as a new T1-style case in the regression corpus, so a divergence found once is checked forever.

The oracle for T3-T5 is the other implementation. For the GRL form itself, a small reference interpreter (a direct
implementation of chapter 03 semantics, naive nested loops, in Python or Rust, under 500 lines; the toy script is
its seed) checks the production GRL engine, so a bug that exists only in the engine and also in the native form
cannot hide as agreement.

## 3. The divergence ledger

`parity-divergences.toml`, modeled directly on `tests/crunk-parity/divergences.toml` (the existing precedent):

```toml
[[divergence]]
id        = "PAR-TODO001-0001"
rule      = "TODO001"
cases     = ["todo001.md#block-comment-adjacent"]   # case ids or a glob
kind      = "extra-native"      # extra-native | extra-grl | span-differs | outcome-differs | fix-differs
reason    = "native strips a leading '*' in block comments before matching the marker"
ticket    = "<ULID of an existing ticket>"
expires   = "2027-03-31"
```

Rules for the ledger, all enforced by the harness:

1. **Never silent.** A divergence not in the ledger fails the harness.
2. **Ticketed.** `ticket` must resolve to an existing open ticket. The gate rejects a malformed or missing id.
3. **Not stale.** An entry whose cases no longer differ fails the harness (copied from crunk-parity), so fixing
   a bug forces deleting its entry.
4. **Shrink-only.** The count of entries may not exceed a baseline stored in the repo; raising the baseline needs
   an explicit owner-reviewed change. Entries expire; an expired entry fails.
5. **Native-only rules** (the inherently-procedural set) are recorded as `grl = none` in the registry with a
   reason and a ticket, not as divergences; they are skipped by the harness and counted in the report.

## 4. CI placement and time budget

| lane | what runs | budget | trigger |
|---|---|---|---|
| `ci required` | T1 mdtest parity for rules changed in the PR (`--changed`); registry completeness check | 90 s | every PR |
| main gate | T1 parity for all rules | 5 min | merge to main |
| nightly | T2 self-run; T3/T4 with the fixed seed and one rotating seed; T5 | 10-15 min | schedule |
| on demand | `frob rules parity --rule CODE --corpus fuzz --seed N` | n/a | developer |

The budget is allocated so the required lane stays well under the existing test time: T1 over the changed rules is
about 167 files total and each case is milliseconds. If a lane exceeds its budget the harness reports the slowest
rules rather than skipping them silently.

CLI: `frob rules parity [--corpus mdtest|fuzz|both] [--rule CODE] [--changed] [--seed N] [--json]`.

## 5. Forcing new rules to ship both forms

1. Registry metadata gains a field per rule: `grl = "packs/std/rules/CODE.grl"` or `grl = none(ticket)`.
2. A gate meta-rule (proposed code PARITY001, fails closed): a standard rule without a GRL path and without a
   ticketed `none` fails `frob check`. The rule scaffold (`frob rule new`) emits both the native stub and the GRL
   file, and the rule-authoring checklist (the "rule touches about 8 places" list in
   `notes/research/rule-authoring.md`) gains the GRL file as place 9.
3. The standard rule corpora (mdtest) are the single example store: the GRL file's own `example` blocks may
   reference mdtest cases instead of duplicating them (`example fire from "the todo001 mdtest page"`), so there is one
   place to add a case and both forms see it.
4. New primitives required by a rule are a prerequisite ticket, not an excuse: the rule ships `grl = none(ticket)`
   and the ticket points at the primitive slice.

## 6. Migration order, cheapest and highest value first

The mapping table (05a) drives the order. Value is (rules unlocked) divided by (cost class and primitive effort).

1. **C0 snippet and text families** that need only existing relations: TODO001, ERR, LOG-like, PATH where no
   dataflow is needed. Establishes the harness with the simplest cases.
2. **YAML-key families** (CI001-017, DK001-004, 21 rules): uniform, small, fully expressible; CI002 is the
   worked example.
3. **Config-table joins** (INV, SCOPE, SYS001, MDL parse-level): needs only TABLE and side relations in
   quantifiers.
4. **Aggregate families** (NEAT, size and ratio rules): needs AGG.
5. **Model families** (FLOW, VMOD, SYS, UNIT) once the model catalog lands.
6. **Evidence and plan families** with STAGE facts.
7. Procedural remainder stays native-only.

Each step is a ticket slice (chapter 07). A family is "done" when its rules appear in the parity run with an empty
or fully ticketed ledger.

## 7. When the GRL form could replace the native one

Never by decree; by evidence. A rule's native form may be deleted and replaced by compiled GRL when all hold:

- the ledger has had no entries for the rule for N consecutive nightly runs (proposed N = 30);
- the compiled plan (C0-C2 rules, via plan codegen) is within 1.5x of the native on the benchmark corpus, or
  within an absolute 5 ms per file on the repo;
- the rule's mdtest cases and the fuzz seeds pass in both forms, so removing native loses no coverage;
- an owner-reviewed ticket records the swap (so it is reversible).

Plan codegen means the GRL engine compiles a rule to a prefiltered per-subject loop for cost classes C0 and C1,
and to a hash-join plan for C2. C3/C4 rules and anything with a host function stay interpreted and are unlikely to
beat native; they keep both forms indefinitely and the native one remains the fast path.

Expected end state: most C0-C2 rules (a majority of the 236 expressible-today) run through compiled GRL, native Rust
remains for the C3/C4 and procedural rules, and the parity harness shrinks to the set where both still exist.
This end state is a hypothesis; the experiment list (chapter 07) measures the 1.5x claim before anyone commits.

First measurement (S15, `TODO001`, 3229 repository files): the compiled plan alone is 0.03x of native, but with the model build it is 3.58x (9.1 ms per file), so the bar does not hold end to end today and no native rule may be deleted on this evidence.

## 8. Risks and mitigations

| risk | mitigation |
|---|---|
| Parity passes because both forms share a wrong base fact | trust boundary stated; adapters have their own tests and mdtest on real files |
| Ledger becomes a dumping ground | tickets required, stale entries fail, count is shrink-only |
| Two forms double the maintenance of every rule | scaffold emits both; mdtest corpus shared; migration is incremental, native-only is legitimate |
| Fuzz inputs produce nonsense findings that mask real ones | T3 mutations are token-level, outputs are compared not judged; failing seeds minimized |
| GRL engine bug shows as native bug | reference interpreter as third voice |
| CI time creeps | `--changed` in the required lane; nightly for expensive tiers; slowest-rule report |
