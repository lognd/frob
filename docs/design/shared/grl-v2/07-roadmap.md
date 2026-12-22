# 07. Implementation roadmap and experiments

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

Slices are small and independently shippable. Points are rough estimates on the project's scale (3 = a day or two,
5 = a few days, 8 = about a week); they have not been calibrated against these tasks. Every slice has a filed
ticket. Slices S1-S6 are language; S7-S10 are parity infrastructure; S11-S13 are port waves; S14-S17 are support.

## Slices

| slice | title | pts | depends on | ticket |
|---|---|---|---|---|
| S1 | forbid/require surface with find/where sugar and pack migration | 5 | none | 01MADZGF0R19HXK50TC30DCPAM |
| S2 | typing pass: range restriction, guarded negation, stratification, cost class, width cap | 5 | S1 | 01MADZGYMN8ZWVKEMBYS4K8FAA |
| S3 | model catalog relations (node, unit, artifact, flow, requirement, trace, evidence) | 5 | audit side-relations ticket 01MADYTK8PXCMRECGB0WGDSH79 | 01MADZGZ7EYNRTHZTZS53R1R5B |
| S4 | lattice sorts, dimensioned sorts, stratified aggregates | 5 | S2 | 01MADZGZTK6ZQRERW096ZBD4Y8 |
| S5 | regular-path closure atom with within and AVOIDING | 5 | S2 | 01MADZH0DDF0C730P6CCEQCNSF |
| S6 | fix tiers, overlap rejection, interference test | 3 | audit fixes ticket 01MADYTJKVFXH33RCN8T2D1028 | 01MADZH0ZFZ73REJBQZ536FA8X |
| S7 | parity harness core and `frob rules parity` | 8 | S1 | 01MADZH1J3NCN4NEJT4YQPMRNQ |
| S8 | divergence ledger, registry `grl` field, PARITY001 gate | 3 | S7 | 01MADZH23Z9J7S0QC18494G0KM |
| S9 | reference interpreter, mutation fuzz, nightly lane | 5 | S7 | 01MADZH2P3MK15B9MZYZT3NBSF |
| S10 | model generators and monotone-refinement properties | 5 | S3, S9 | 01MADZH38CVSBJXGPXVFR662YD |
| S11 | port wave 1: snippet and YAML-key families | 8 | S7, S8 | 01MADZH3TCG0QAF5F5XWQ19VRM |
| S12 | port wave 2: config-table and aggregate families | 5 | S11, S4 | 01MADZH4C96BHVCPH4Z5YFX2MW |
| S13 | port wave 3: FLOW, VMOD, UNIT, MDL | 8 | S3, S4, S5, S10, S12 | 01MADZH4YNT7ETYXS4AQJMSRND |
| S14 | host relations (stage, fs, digest, text, diff, tool) | 5 | S3 | 01MADZH5H49T0J6DB95ZYAHWZ7 |
| S15 | plan codegen C0-C2 and compile-to-replace benchmark | 5 | S11 | 01MADZH6318A3GJQQ393GVDBC9 |
| S16 | GRL lint pack | 3 | S1 | 01MADZH6NJDYA4EM1XC2H83MBE |
| S17 | spec rewrite and migration guide | 3 | S1, S2, S4, S5 | 01MADZH77RHZE02XRVRXHP31H9 |

S4 status: the `lattice NAME { A < B < C }` header, its checker (GRL026) and `LatticeSort` join/meet/leq landed.
Deferred to later S4 work: lattice-typed field comparison, `min`/`max`/`sum` aggregates (plan IR and executor),
partial-order lattices with a computed join, and dimensioned sorts `Q[dim]`.

S7 status: the harness core landed as `frob_check::parity` (`Observed` = rule, path, line; `grl_observed`, `diff`,
`Parity::assert_agrees` with a `Known` hook that S8 replaces by the ticketed ledger; a stale `Known` fails). First pair:
native TODO001 vs `packs/std/rules/TODO001.grl` (`crates/frob-check/tests/it/parity.rs`). Deferred to later S7 work:
the `frob rules parity` command, mdtest corpora (T1) as fixtures, outcome/unresolved/fix comparison, message keys,
`--changed` selection, and more pairs (only TODO001 has a shipped std GRL rule today).
S8 status: the ledger landed as `frob_check::parity_ledger` and the repo-root `parity-divergences.toml` (shipped
empty): entries name `id`, `rule`, `side` (`native`|`grl`), `path` (exact or `prefix*`), optional `line`, `reason`,
`ticket` and optional `expires`; `Ledger::validate` rejects a non-ULID, closed, missing or unreadable ticket (via
`gob_ticket_standing::Lookup`) and an expired entry; `Parity::failures` takes the ledger entries instead of the
inline `Known` and still fails on a stale one. Deferred to later S8 work: the shrink-only baseline count, the
`kind` field beyond `extra-native`/`extra-grl` (case ids come with mdtest corpora), the registry `grl` field
(`grl = none` for native-only rules), the PARITY001 gate, and calling `validate` against the real ticket ledger
from a command or CI lane.

S9 status: the reference interpreter landed as `gob_plan::reference` (naive nested loops over parsed rule and a
comment-fact table, shares no executor code; refuses any construct outside its subset with a named error) and the
mutation fuzz as `frob_check::parity_fuzz` (seeded token and line mutations; `FROB_PARITY_SEED`, `FROB_PARITY_ROUNDS`).
`crates/frob-check/tests/it/parity_fuzz.rs` checks reference = engine exactly and native = reference modulo the ledger
on mutants of three TODO001 fixtures (native only on line-level mutants), and that a flipped negation is caught. The fuzz found three native-versus-GRL differences of TODO001 that have no ledger entry yet and are skipped in the native comparison: a multi-line block comment is reported at its last line by the native rule and its first by GRL, a `frob:todo` directive on the line below a marker owns it in GRL (`adjoins` is symmetric) but not natively, and the native rule validates the directive's ULID where GRL accepts any `directive "todo"`; each needs a ticketed ledger entry or a fix. The nightly lane is a step of
`.github/workflows/fuzz-nightly.yml` that runs those tests with `FROB_PARITY_SEED` set to the run id. Deferred to
later S9 work: kinds beyond `comment`/`directive` (calls, units, snippets, side relations, aggregates, `reaches`,
K3 Unknown), mutation of mdtest corpora (T3 proper, needs S7's corpus fixtures), failing-seed minimization and
storing a minimized case as a regression fixture, the rotating-seed lane inside `frob rules parity --corpus fuzz`
(the command itself is S7 work), and a reference for rules other than TODO001 (only it ships as std GRL).

S10 status: the T4 graph-shape generator and the T5 monotone-refinement property landed in `crates/gob-plan/tests/it`
(`model_gen.rs`, `monotone_refinement.rs`; spec section 11.2): seeded call/test graphs with Must and May edges, every May
edge refined to Must and to absent, and no Fire or Clean binding may change (only Unresolved moves); six P+/P- plan shapes
pass and a `certainly` plan is shown to be flagged. The nightly lane runs it with `FROB_PARITY_SEED` set to the run id.
Deferred to later S10 work: generators for the FLOW, VMOD, UNIT and MDL families (they need the S3 catalog relations, which
have not landed), refinement of Unknown field data and of unread regions (only May edges are refined), running the same
property on the GRL-compiled plans of shipped rules and on the native form (only TODO001 ships as GRL and it has no May
facts), the oracle comparison of generated worlds against the reference interpreter (its subset has no graph relations),
and failing-seed minimization with a stored regression case.

S11 status: the first wave landed as `packs/std/ported/CI001.grl` and `CI003.grl` (YAML-key family) with parity tests The slice also implements the documented-but-missing `key.value` field in the executor (`key_scalar` in `gob-plan`): the inline scalar of a key, comment and quotes removed, absent for collections and block scalars.
against the native `grimble-ci` rules (`crates/frob-check/tests/it/parity_ci.rs`, spec section 11.3) and their own
examples. The ports sit outside `packs/std/rules` on purpose: promoting one there needs `cargo dev gen std-rules`, the
conformance `compiled()` registration and a decision that the rule runs once, not beside its native twin. Deferred to later
S11 work: the other 15 CI rules and DK001-DK004 (Dockerfile kinds are a new primitive), the `allow_tag_pins_for` and
`max_timeout` knobs for CI001 and CI005, `CI002`/`CI004` (the native finding anchors at the `jobs:` or `on:` line, the GRL
form at the key or file, so each needs a ledger entry or a matching anchor), the snippet and text families (ERR, LOG,
PATH001) which need source-AST relations in the std pack, UNITY003, and the registry `grl` field.

S12 status: the config-table family landed in part: `SCOPE001` (`path-outside-lease`) has a GRL form in
`packs/std/ported/SCOPE001.grl` with a parity test against native `frob_lease::scope001` over the same diff, lease and
`config.lease.shared_files` inputs (`crates/frob-check/tests/it/parity_scope.rs`, spec section 11.3 rows W5 and W6). The
slice adds `frob_check::parity::grl_side_observed`, the side-table counterpart of `grl_observed` (a `lang -` rule over
`SideData`, each finding observed at the key of its row). Deferred to later S12 work: `INV001`/`INV002` (the native
`INV002` matches a bare crate name anywhere in the path, folds `-` to `_` and compares `::` segments over the Rust
symbol graph, none of which the spec form does, and the harness has no import-edge fixture), `SYS001` and the MDL
parse-level rules (they need the S3 `model.*` fixtures in the harness), the native `SCOPE001` own-changelog-fragment
exemption and its skip of globs that cover other tickets' fragments (the GRL form has neither, so a parity fixture
must not contain a `changelog.d` path), and the whole aggregate family: the only native rules that count or size are
`LARGE001` and `DUP001`-`DUP006` (Pn, measured in lines and tokens, which the catalog has no field for) and no native
`NEAT` rule exists to compare `count(...)` against, so an aggregate port waits for a line or token measure (S4 follow-up)
or for `NEAT031` to gain a native twin.

S13 status: the model families landed in part: `VMOD001` (`orphan-requirement`) and `VMOD002` (`unjustified-design`) have GRL forms in
`packs/std/ported/VMOD001.grl` and `VMOD002.grl` over `model.requirements`, `model.artifacts` and `model.traces`, with a parity test against the
native `grimble-model` kernel over the same grmb text (`crates/frob-check/tests/it/parity_vmod.rs`, spec section 11.3 rows W7 and W8). The slice
adds the example-runner hook `gob_plan::examples::install_artifact_reader` (reader `grimble_check::example_model::read_example_artifacts`):
an example `model` now also fills the three V-model tables, each `satisfies` link resolved with the native name resolution (a link that
resolves to nothing is no trace, as natively). `model.artifacts.kind` holds the canonical level and `model.requirements.text` is empty.
Deferred to later S13 work: FLOW001-003 (the verdict comes from the product pipeline's label, trust and rate closure; `model.flows` has
only `from`, `to` and `label`, with no node clearance, trust or `rate`, so a port first needs those columns and a flow reader), UNIT001-008
(the closed unit table and quantity parsing live in the checker, with no relation over quantities), the MDL parse-level rules (MDL001-MDL028
read the file table, includes and packs, none of which the catalog has), VMOD003 onward (`verified_by`, evidence and obligations need S10's
model generators and the `model.evidence` reader), a `model.units`, `model.flows` and `model.evidence` reader, and the generators for the
FLOW, VMOD, UNIT and MDL families named under S10.

S14 status: the host relations landed in part: side relations `fs.files`, `digest.files`, `stage.facts`, `tool.results`, `diff.removed` and
`diff.renamed` under new `reads` roots `fs`, `digest`, `stage` and `tool` (plan `Read` grows to eight bits), and an unavailable-source form,
`SideData::insert_unavailable`: one all-Unknown row, so a rule over it is Unresolved and `x in rel.col` is Unknown (table in
`05a-check-mapping.md`). Deferred to later S14 work: the feeds (the walker, hasher, stage and tool runners that fill the tables; today the caller supplies
rows), TEXT host functions beyond the existing `slug` (edit distance, normalization), `fs.files` rows for globs listing, the base-version `diff` ledger
columns, and Unknown for a glob-set match (`matches ... in rel.col`) over an unavailable table (it sees an empty set).

S15 status: plan codegen landed in part (01MADZH6318A3GJQQ393GVDBC9). `gob_plan::codegen::class::classify` computes the cost class C0 to C4 of section 4.2 from a lowered plan
(one binder and no joins is C0; per-file joins C1; a GYO-acyclic hypergraph with a side-relation binder C2; cyclic with width at most 4 C3; any `reaches`
closure or width above 4 C4), and `gob_plan::codegen::compiled::Compiled` fixes the strategy once per plan: C0 and C1 run the prefiltered per-subject
loop, C2 the equality-join index, C3 and C4 the interpreter, with answers equal to the plain executor (tests hold each). Over the 16 shipped rules and
cases the distribution is C0 6, C1 8, C2 1, C3 0, C4 1. `TODO001` classifies C1, not the C0 the table named, because its `no d: directive where d adjoins c`
is a per-file semi-join. Benchmark (`crates/frob-check/benches/grl_vs_native.rs`, release, 3229 repository `.rs` files, loaded shared machine, best of 5):
native `TODO001` 2.56 ms per file; GRL plan with models prebuilt 0.07 ms per file (0.03x); GRL end to end including the model build 9.14 ms per file (3.58x).
So the 1.5x bar does not hold end to end, and the 5 ms per file alternative does not either; it holds for the plan alone, because the model parse is the cost,
not the rule. The corpus had no marker findings, so the run measures cost only; parity is covered by S11. Deferred: a separate generated evaluator,
caching `Prepared` across files, a hash-join generator beyond the existing index, a compiled-form `generate`, analysis of `def` bodies for the class,
a corpus with real findings, and any native deletion (none was made).

S16 status: the lint pack landed in part (01MADZH6NJDYA4EM1XC2H83MBE). The catalog exposes a parsed pack as three side relations under the `model` root:
`model.grl_rules` (id, slug, lang, line, clean_examples, fire_examples, reports), `model.grl_clauses` (rule, kind, line, text) and `model.grl_examples` (rule, outcome, lang, line), filled by
`gob_plan::lintpack::{tables, fill}`. The example runner reads a `model` input as pack text when a plan names a `model.grl_*` relation, so lint rules carry
ordinary examples (an example's inner pack may omit `explain`, since a `"""` block cannot nest). The lowerer has no side relation inside a quantifier, so the
lints read per-rule counts on `model.grl_rules` instead of `require some e: model.grl_examples`. Four policy lints ship in `packs/std/lint/` (not loaded by the repository checker): GRL101 every rule has a clean example, GRL102 every rule has a
fire example, GRL104 every rule has a `report`, GRL105 no `.code ~` regex on call text. They check clean, their examples pass, and they fire on no shipped
std or ported rule. The planned "every rule has an explain" lint is not written: the parser already refuses a rule without `explain`. The relations went under
`model`, not a new `grl` root, because a ninth `Read` root means widening `ReadSet`, a plan codec bump and regenerated frozen std digests. Deferred: that `grl` root,
a `frob rules lint` command or CI wiring of the pack, side relations inside quantifiers (so a lint can join `model.grl_examples` directly), a real `grl` example input block, and lints on slugs, ids and
a rule's `lang` against its examples.

S5 status: `reaches X via PATH [within N] [avoiding OBJ]` parses and prints (`|`, `*`, `+`, `?`, sequence, groups;
plain verb lists keep the v1 meaning), GRL034 flags `p+*` style repetition and duplicate branches, and
`check::reach` is a tested reference evaluator (Yes, Maybe, No, Budget; `avoiding` as an induced subgraph).
The code is GRL034 because GRL027 to GRL033 are taken in the 04 table. Lowering takes `verb` and `verb+` only.
Deferred, needs executor work: the path closure over a product of graph and automaton, lowering of `*`, `?`,
alternation, sequence and `avoiding`, K3 lo/hi bounds in the executor, and the C4 declared-within rule.

S6 status: GRL029 landed (`gob_plan::check::fix_linear`): a `[machine]` fix that uses one named metavariable twice
(not linear), and two `[machine]` fixes of one rule that edit the same place of the same variable with different text
(a critical pair; `fix before`, `fix after` and a rewrite or delete are three separate places). Tiers today are the
shipped applicabilities: `machine` is the design's `safe` and is the only one applied, `maybe-incorrect` and
`has-placeholders` are the design's `review` and are shown. Overlap between fixes of different variables stays the
runtime check of `exec::fix_batch`. Deferred to later S6 work: renaming the applicabilities to `safe`/`review`/`unsafe`
and an `unsafe` tier, the cross-rule interference test (apply every safe fix of every rule to every `fire` example and
require no new Fire), the bounded re-run loop with `fix-stalled`, and a product `--fix` verb (ticket
01MADYTJKVFXH33RCN8T2D1028).

S17 status: the migration guide landed in part (01MADZH77RHZE02XRVRXHP31H9). `08-migration.md` pairs v1 and v2 spellings of two rules (a
`find`/`no` marker rule against `for`/`forbid`, and an anchored `no` against `require some`), maps v1 clauses to v2, and lists the
checker codes that exist; `crates/gob-plan/tests/it/migration_guide.rs` parses, checks and runs every block of it, requires each
`pair=` to keep its rule id and example count, and proves the unanchored form is GRL021. `grl-spec.md` gained the GRL021-GRL025
rows of the section 10 table and a section 16 pointing at the guide. Deferred to later S17 work: rewriting sections 1 to 15 of
`grl-spec.md` in v2 spelling (the ten rules of section 12 are still v1), the audit docs-drift list (ticket 01MADYTPKG86T6YENHSAA91V7Z),
pairs for lattices, regular paths, aggregates and fix tiers (each waits on its executor work), table rows for the unemitted codes
GRL020, GRL027, GRL028 and GRL030-GRL033, running the spec's own fenced rules through GRL016, and a `frob rules migrate` rewriter.

Total: 93 points across 17 slices. Critical path to first parity value: S1, S7, S8, S11 (24 points). Language
features S2-S6 can proceed in parallel with the parity infrastructure once S1 is in.

Overlap with the audit: the audit's own tickets (fixes, side relations, severity, field coverage, repo-rule
execution, GPOL deprecation, docs drift, porting backlog) are prerequisites or siblings and are not duplicated:
01MADYTJKVFXH33RCN8T2D1028 (fixes), 01MADYTK8PXCMRECGB0WGDSH79 (side relations), 01MADYTKXNB3PQKJ5SWC9FK5ZW
(`frob check` executes repo rules), 01MADYTMJ7RNB3BWW7R6XC3ENS (severity), 01MADYTN683DVDMAKBH65VJBP7 (field
coverage), 01MADYTPKG86T6YENHSAA91V7Z (docs drift), 01MADYTQ79566S34BZ5E5SPQDQ (porting backlog). S11-S13 refine
that porting backlog with the parity requirement; whoever picks them up should read the audit ticket first.

## Suggested order

1. S1, S7 in parallel (surface and harness are independent: the harness can start on v1 forms).
2. S8 then S11 (first parity value: wave 1 families pass with a ledger).
3. S2, S4, S5, S6 as language capacity allows; S9 for the third voice.
4. S3 then S14, S10, S12, S13 (model families last because they need the catalog and generators).
5. S15 after wave 1 gives data; S16 and S17 any time after S1/S2.

## Experiments that need no large build

Each is a standalone script or a hand calculation; none needs cargo.

| id | question | method | done in this design? |
|---|---|---|---|
| X1 | Is dual-pass K3 equal to Kleene and sound against brute-force completions? | `experiments/grl_toy.py.txt` E1 | yes: 0 unsound, 0 disagreement; 0.73 percent incomplete |
| X2 | Does the product automaton equal naive bounded walks? | E2 | yes: 400 of 400 |
| X3 | Does the stratification check catch negative cycles and print the path? | E3 | yes |
| X4 | Do overlapping fixes get detected and do batches reach a fixed point? | E4 | yes |
| X5 | What fraction of std rules are C0, C1, C2, C3, C4? | script over the 430 mapping rows plus rule bodies; needs the rule bodies parsed, not just the table | no; the mapping table has no cost class column |
| X6 | How wide are real shipped GRL rules (largest variable-interaction clique)? | parse the shipped `.grl` packs with a throwaway script | no |
| X7 | How often do shipped rules use `.code ~` regex on call text? | `grep` over `packs/**/*.grl`; the audit already counted this qualitatively | partly (audit) |
| X8 | Would the K3 gap matter on real data? | run E1 with formulas sampled from the shipped rule shapes rather than random | no |
| X9 | Does a compiled plan reach 1.5x of native on a C0 rule? | S15 measured it: plan alone 0.03x, end to end 3.58x because the model build dominates (see S15 status) | no |
| X10 | Are the mdtest corpora rich enough to distinguish native from GRL? | mutate a rule's GRL form (flip a negation) and count how many mdtest cases fail: if zero, the corpus is blind | no; proposed as the "mutation check" in chapter 03 section 6 |

X5, X6, X8 and X10 are the next cheap steps and could be done by whoever picks up S2 or S7.

## What is not in scope

- Replacing the grimble model description language (`.grmb`) is not proposed; see README open questions.
- Incremental evaluation (DBSP-style) is not scheduled; revisit when a nightly rule exceeds its budget.
- SMT-based rule analysis (shadowing, subsumption) is a possible later offline tool, not on this roadmap.
