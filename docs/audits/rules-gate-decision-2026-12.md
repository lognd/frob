# Rules as the gate for agentic building: decision (December 2026)

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** contributor

This page decides what is built from the three-pass design audit
([pass 1](rules-gate-pass1-2026-12.md), [pass 2](rules-gate-pass2-2026-12.md),
[pass 3](rules-gate-pass3-2026-12.md)), the
[code pattern taxonomy](code-pattern-taxonomy-2026-12.md) and the
[reuse and duplication audit](reuse-duplication-2026-12e.md). The owner's goal: the check rules
of frob, grimble and crunk are the gate for agentic building, so an agent that follows the gate
cannot produce poor-quality code; shared structure is pulled out; code roles and pattern
conformance are thought through.

The passes built nothing and produced about 180 ids (C1 to C30, I01 to I54, J01 to J50, K01 to
K35, taxonomy steps 0a to 8, eight reuse tickets). This page merges them into 59 items (M01 to
M59), gives each a decision, resolves the conflicts between the documents, and fixes a rollout.
Wave 1 is filed in the ledger (section 7). Nothing was built for this page either: no cargo
command ran. Claims marked "verified" were checked by reading the named file on commit
68c14f4211.

Three decisions (K18, the taxonomy's COH002 questions, who holds the human key) need the owner
and are in section 9. Recording them in `docs/decisions/decisions.toml` is left until the
owner has answered.

## 1. Decision in one screen

1. The agents here are optimisers, not attackers. The gate has to make the honest change the
   cheapest change that passes. It does not have to resist a party that forges ledger events or
   unsets environment variables. Everything that only defends against the second kind (signed
   receipts, pinned judge digests, seeded bad acknowledgements, audit lotteries) is deferred or
   rejected.
2. There is one human and many agents. Every control that ends in "a person acknowledges" spends
   the scarcest resource in the system. So there are two keys, not one. The separation key is
   "any party that is not the lease holder" (the coordinator or a reviewing agent) and covers
   routine second looks. The human key (`gob_cli::Presence` plus a listed attester) is kept for
   the four acts that loosen the gate itself: a weakened gate knob, a new baseline table, a
   land without evidence, a waiver of a heuristic rule.
3. A structural control beats an acknowledgement. Where the holder can simply be refused
   (criteria edits) or the loophole removed (evidence that ran no test), nobody is asked.
4. Wave 1 closes the land path: tests run on the merged tree, a behavioural criterion needs an
   executed test, the holder cannot edit its criteria, a loosened knob or an added exception
   needs a second key, and each check leaves a history. Eight tickets, 40 points.
5. No rule that judges taste becomes an Error before it has a backtest on this repository's
   ticket history. Until then it is a line in the lease briefing or it is off. Unresolved is not
   used as a warning channel: rules.md 6.1.1 removed warnings and says Unresolved means "could
   not decide".
6. For Rust, structure rules that clippy already ships are bound, not re-implemented (rules.md
   13.1). The reason they do not bite today is that `#[allow]` is free, and wave 1 fixes that.
7. The taxonomy's recommendation stands: no one-role-per-function law. Pattern conformance is
   enforced constructively, by declared archetypes with a scaffold and a completeness check
   (K01), and by the unit profile shared between COH002 and NEAT031.

## 2. What was verified, and what did not hold

| Claim | Result |
|---|---|
| No land stage runs a test | Verified. `frob.toml` has fmt, clippy, gen check, zizmor, actionlint, deny, shear, typos. `verify_check` in `crates/frob-land/src/land.rs` runs a scoped check, an unscoped head check and the base ratchet. The `[tour]` text says "(fmt, clippy, tests)" and is wrong. |
| Land judges with the branch's configuration | Verified in part. The check is `frob_check::run_with_cone(wt_path, ..)`, so `[check]`, `[rules]`, `grimble.toml` and the baseline come from the ticket worktree. `[land]` itself is already read from the base blob (`base_ci.rs` `read_config`). |
| GATE001 exists and nothing in frob calls it | Verified. `gob_check::gate001::weakenings` is called only by `crates/grimble/src/config_diff.rs`. `PolicySnapshot` flattens top-level roots only, so `check.exclude`, `pm.done_requires`, `coh.callee_trivial` are invisible to it today. |
| `command` evidence passes on exit 0 | Verified. `capture_command` in `frob-evidence/src/provider.rs` records `test_count = None` when the tool declares no report field. `Provider::File` hashes any committed file. |
| Criteria can be removed at any status | Verified. `edit_acceptance` in `frob-ledger/src/ops.rs` has no status or actor check. |
| The second key is a presence check | Verified. `gob-cli/src/presence.rs`: both streams are terminals, no agent marker variable, and `is_listed_attester` on git `user.email`. Every agent here commits as the owner. Open bug ~FQBFRBX already records that it is spoofable. It stops a cooperative agent only. |
| `frob baseline adopt` and `frob dismiss` take no presence check | Verified (`baseline_cmd.rs`, `dismiss_cmd.rs`). Dismissal only moves a local precision file, so its damage is small. |
| TESTQ001 counts `todo`, `panic`, `bail` and any `check*`, `validate*` callee as an assertion | Verified (`grimble-lints/src/testq/assert.rs` lines 138 to 167). The macro half matters less than pass 1 says: a test that reaches `todo!` or `panic!` fails. The name-prefix half is the real hole. |
| NEAT001 to NEAT013 are written and do not run | Verified. `grimble_lints::neat::scan` has no caller in any `src/`. |
| `callee_trivial` holds effect-shaped names | Verified: `persist`, `put`, `record`, `evict`, `restore`, `launch`, `sleep`, `push_branch`, `rollback_one`, `drop_ticket`, `run`, `git`, `sync`, `prune`, `remove_file_if_present` are listed, against the table's own comment. |
| About 280 native suppressions, 244 accept or waive directives | Verified by count: 285 `allow` or `expect` attribute lines outside `tests/` directories, 244 directives. |
| "DUP cost grows with a smaller window, so the window was raised" (pass 1, 4.4) | Does not hold. `grimble.toml` and `grimble-arch/src/dup.rs` say the opposite: a larger window costs more, and 2500 made DUP001 not run at all. 300 is set by the finding count (2000+ clones at 50 tokens), so the knob is debt that steps down as duplicates are folded. |
| A baselined metric finding ratchets growth | Does not hold, and no pass noticed. The fingerprint is rule, symref and a message hash with digits normalised away (rules.md 6.1.2). A baselined 450-line function may grow to 900 lines under the same key. Every "may not grow" idea (C11, I25, I26, J26) needs the measurement in the finding first (M35). |
| Sticky red verdicts are safe (J04) | Does not hold here. Land already distinguishes flaky and timed-out tool stages (`flaky_refusal`, `timeout_refusal`) because they happen on a loaded host. A sticky red would block lands for load. |
| The lander is the implementer | Does not hold here. `docs/contributing/agents.md` has the coordinator run `frob land`. A second party already exists on every ticket; the passes did not use it. |

## 3. Merged ideas and decisions

NOW is wave 1. Wn is the wave of section 6 and the gate is that wave's entry condition.
"Gameable" means the cheapest way to clear the control is not the wanted behaviour.

### 3.1 Gate surface and keys

| # | Idea (sources) | Decision | Reasoning |
|---|---|---|---|
| M01 | Land runs the reach-selected tests on the merged tree (C1, I10) | NOW | The largest hole, and cheap: `frob_tests` already exports `build_repo_graph`, `touched_set`, `select_tests` and `run`, and frob-land can depend on it without a cycle. No bypass flag. The knob is read from the base like the rest of `[land]`. |
| M02 | A loosened gate input is a GATE001 Error (C2 part, I02, the key lists of C9 and C25) | NOW for TOML gate files; W3 for a direction generated from `ConfigTable`; W5 for `.grmb`, vet and workflow files | The comparison core exists and is pure. Wave 1 widens the roots to nested tables and wires it into `check --base` and land. Unknown keys inside a gate table are conservative, so a new knob cannot be a blind spot. |
| M03 | Judge the ticket with the base tip's configuration (I01, C2 part) | REJECT | Substituting base configuration under a head binary breaks on any change that adds a knob or a rule (`frob.toml` denies unknown fields), and a legitimate gate change still needs a path. M02 gives the same guarantee by detection. |
| M04 | One second-key helper, two keys, every use counted per ticket (C5, I07, C17, C29) | NOW for `baseline adopt` and `land --no-evidence` (human key); W2 for the shared helper, counts in `frob status`, `dismiss` | Two presence implementations exist (`gob_cli::Presence` and `gob_trust::prompt::presence`) and each call site matches on them by hand; ~HAW6R9X is open for the merge. `--no-changelog`, `--override-base-ci` and lease widening are left alone: they do not decide code quality, SCOPE001 is a coordination rule, and a bound on widening would mostly produce false refusals. |
| M05 | The lease holder cannot weaken its criteria (C4, I12) | NOW | Refusal, not acknowledgement: the coordinator can still fix a wrong criterion. |
| M06 | A hand-added baseline table is growth (C16) | NOW | rules.md 6.1.2a says a brand-new table is the adopt event; without an attested adopt record that sentence is the hole. |
| M07 | Exception growth needs a second key (I03, C14, C15, I49, C25 part) | NOW for EXC018 (set difference of exception sites, base against head); W2 for EXC008 and EXC012 as designed and crunk on the shared reason checker; W3 for EXC017 over built-in parser maps (open tickets ~6F9TWTE, ~EV82Z3G, ~8XNV0XV) | The universal escape hatch. Exact rules take the separation key, heuristic rules the human key, which is what rules.md 6.1.4 already says and nothing checks. EXC011 and EXC013 are designed as Warn and must be respecified as Error or off before they are built. |
| M08 | CLEAR001 clearance audit as a rule (I04) | REJECT as a rule; its data is M55 | After M02, M07, M09 and M10 each non-fix clearance is already a finding of its own. What is left is a report, and M55 records it. |
| M09 | Unresolved may not grow in changed files (I05, C30); a timeout in a changed file is required (J04 b) | W2 | Small. The outcome already carries Unresolved sites. |
| M10 | Subject counts may not fall beyond what deletions explain; production code may not import from a test path (I06) | W2 | Small. Closes moving code under `tests/` or an exclude. |
| M11 | MODEL001: a loosened `.grmb` model needs the human key (I08) | W5 | Real, but design tickets loosen on purpose and each would cost a human key. Gate: M02 has run a cycle and its acknowledgement count is known. |
| M12 | Vet allowlist read from the base; missing snapshots Unresolved (I09, C22) | W5 | Small and exact. Not urgent: new dependencies are rare here. |
| M13 | Pinned judge (J02) | W2 for "land ignores `FROB_GRIMBLE` and a sibling off the install directory"; W7 for a version floor; REJECT the double judgement at land | A second full check per land does not fit this host. The ecosystem check already runs two binaries; making its `removed` column blocking for changes to rule crates is the W7 form. A version floor reverses the removal of `min_frob_version` and needs the owner. |
| M14 | Verdict receipts re-derived on a server, signed acknowledgements (J03) | W7, open question 9 | Defends against an adversary this repository does not have. A branch rule requiring CI is the cheap first step. |
| M15 | Sticky red verdict (J04 a); shuffled-order self-check (J04 c) | REJECT a; W7 c | Section 2. |
| M16 | Instruction provenance (J05) | W3 for invisible and bidirectional characters and for hook, `[agent]` and agents.md paths as GATE001 subjects; W7 for external ticket origin | Mirror proposals already need `Presence::Human` (`proposals_accept.rs`). |
| M17 | Acknowledgement budgets, dwell time, seeded bad requests (J06) | REJECT | Theatre with one attester. The answer to rubber-stamping is fewer requests (decision 2), and M04 counts them. "No batches, type the subject" is kept inside M04. |
| M18 | Derived change manifest (J07), declared shape (K06), review bound to the tree digest (I43) | W6 for the manifest and for a non-holder review event that carries its digest; REJECT the mandatory declare-first step | A shape written before the code is ceremony an agent fills in afterwards. The realised side is a diff of fact tables that exist, and it is what a reviewer should read. |

### 3.2 Oracle: what "it works" means

| # | Idea (sources) | Decision | Reasoning |
|---|---|---|---|
| M19 | A Given/When/Then criterion needs an executed test or an attestation (C3) | NOW | Decided in the done guard, not at capture. PM005 already separates Given/When/Then from `free-form:`; free-form criteria keep file and command evidence. Re-running evidence at land is dropped: M01 runs the affected tests there. |
| M20 | Evidence must execute a test that reaches the diff (I11) | W2 | A join of the provider's executed list with the M01 selection. |
| M21 | `frob:criterion` directive (I13) | REJECT | The evidence record already binds criterion to executed tests through `accepts`. A second binding fails D120 (derivable). |
| M22 | Red before green for bug tickets (I14) | W2 in the static form: the evidence run includes a test the diff added or changed. W7 for the real base run | The base worktree's `target/` is a symlink to the ticket's, so building the base with head tests overlaid thrashes both builds on a low-memory host. |
| M23 | Pseudo-tested functions and mutation (I15, I16) | W7, nightly or on helpers | One build per mutant. Right idea, wrong stage for this host. M25 is the static stand-in. |
| M24 | Patch coverage and never-executed assertions (I17, I19) | W7 at the ci gate | Needs an instrumented build per ticket commit; nothing local produces `lcov.info`. |
| M25 | Vacuous assertions; TESTQ001 vocabulary; COV001 needs a dependent assertion (I18, C6, C7) | W2 | One def-use analysis serves all three. Of C6 only the name-prefix half is kept (section 2). |
| M26 | Test weakening (I20), snapshot acknowledgement (I21), guard removal (J13) | Deleted tests and new `#[ignore]` are M07 subjects NOW. REJECT "expected literal changed" and I21. J13 at W6 | A changed expectation is what every behaviour change does. Naming a snapshot in the ticket is cleared by typing its name. Guard removal needs the Guard decision kind of the unit profile (M40). |
| M27 | Polarity-only oracle (J29), error-variant coverage (I22), boundary classes (J30), inverse pairs (I23), fuzz coverage (J47), test inflation (J45) | J29 W6; I22, I23, J47 W7 off by default; REJECT J30 and J45 | J30 is cleared by stuffing literals. J45 matters only when a case minimum exists, and none is configured. |
| M28 | Self-skipping and ambient-dependent tests (J48) | W2 | Exact, small, and it keeps the executed count of M19 honest. |
| M29 | Holdout acceptance tests (J01) | W7, open question 8 | Needs an author workflow that does not exist. M30 first. |
| M30 | Specification by example: runnable rows in the criterion (K05) | W4 | The strongest oracle idea that is cheap: the implementer neither writes nor chooses the evidence. Fits CLI products whose verbs have schemas. |
| M31 | Evidence typed by ticket kind (J49) | W6 for refactor (no test expectation edited, empty public surface delta) | The other kinds follow once the surface diff of M45 exists. |
| M32 | Behaviour tested through an entry unit (J21) | W7 | Heuristic; wait for reach paths in the briefing. |
| M33 | PLAN and SYS evidence must exist, run and pass (C20) | W5 | grimble-bind; ticket ~YWBF32Y is adjacent. |
| M34 | Invariant tests always run at land (J46); declared verb contracts executed (J50) | J46 W2 as an addition to the M01 selection; J50 W7 | |

### 3.3 Code rules

| # | Idea (sources) | Decision | Reasoning |
|---|---|---|---|
| M35 | Findings carry a measurement; the baseline stores it; growth is a new finding. Witness spans and distance later (K07) | W3 for the measurement; W6 for witness and distance | Prerequisite of every growth ratchet (section 2). |
| M36 | Nesting, complexity, parameters, flags (C27, I25, I35) | W3: bind clippy `excessive_nesting`, keep `too_many_lines`, `too_many_arguments`, `fn_params_excessive_bools`. W6: register NEAT004 and NEAT005 for languages with no bound tool | Pass 1 wants native rules because the clippy ones are suppressed by attribute. That fixes the wrong end; M07 fixes suppression. |
| M37 | File size rule; lower LARGE001; growth (C11, I26) | W3 | Exact. Growth through M35. |
| M38 | Stubs, panic sites, discarded and stripped errors, exit outside an entry (I29, I30, I31, C13, K33) | W3: enable clippy `todo`, `unimplemented`, `exit`, `map_err_ignore`, `let_underscore_must_use`, `unwrap_used` (with `allow-unwrap-in-tests`) and baseline. REJECT `indexing_slicing`, `expect_used`, `panic` | Bind before own. `expect` with a message is this code base's sanctioned form. Universal ERR004 and ERR005 for other languages at W6. Placeholder-comment detection joins M45. |
| M39 | COH001 judged with single-caller helpers inlined; SPLIT001 (C8, I24) | REJECT inlining; suffix names join M45 | COH001's own remedy produces an orchestrator over single-caller helpers. Inlining them makes the remedy fire, the defect the taxonomy found in COH002. The taxonomy is right that splitting has no rule-level counter; the counter is M07 plus M58 (the honest fix made cheaper). COH001 keeps judging tests: one job per test is wanted. |
| M40 | Repair COH002 on a shared unit profile (C9, taxonomy steps 0a, 0b, 1, 2, 3, 4, 6) | W3: 0a and 0b. W4: 1 and 2. W5: 3, 4, 6, gated on the histogram | Adopted as the taxonomy orders it. Open tickets ~R1F0XYW and ~MVQ7KT9 belong here. The list sizes become GATE001 keys in wave 1. |
| M41 | COH004 (C10) | W3: default off with a reason | It only reports Unresolved. rules.md 6.1.3: a contested rule ships off. |
| M42 | Crate-family direction in the model (C21, I38); role by placement, NEAT015 (step 5); new realised edges (J24) | I38 W5; step 5 W7, gated on the histogram; J24 as a manifest line (M18), not a finding | An acknowledgement per new edge spends the human key on ordinary work. |
| M43 | Reuse and duplication (C12, I27, J14, J36, J42, the reuse audit's tickets) | The filed reuse tickets run beside waves 1 to 3. W3: REUSE003 (declared shared facilities may not be re-defined), REUSE002, and DUP004 on its own small minimum. W6: REUSE001 and J14. W7: J36, J42 | REUSE003 is what keeps each consolidation from regressing: a facility joins the list in the ticket that folds its copies. `dup_min_tokens` may only fall (GATE001 direction). |
| M44 | Test-only production code (I28); degenerate abstraction (K31) | W6 | Never-constructed variants are rustc `dead_code`, which M07 stops being suppressed for free. |
| M45 | Names, comments, documents, process text (I32, I33, I34, I40, I41, I42, I44, C18, J38, J39, J41, K22, K32, K34) | W3: COMMIT001 with a forbidden-trailer list, J38, presence-only labels on DOC001, REL003 and PM005 pages. W5: NARR001, CMT001, TICKET002. W6: API001, DOC010, J39. W7: NAME001, K32, K34, J41, K22. REJECT DOC008 | DOC008 is cleared by one extra word; labelling DOC001 "presence only" is the honest alternative. |
| M46 | Size against points, no-op churn, stray artifacts (I39) | W3 for DIFF003 only; REJECT DIFF001 and DIFF002 | Points are estimates the agent can raise; rustfmt owns layout. Stray report files at the root are a real, exact agent habit. |
| M47 | Test-fitted literal (I36); hotspot weighting (I37) | REJECT | High false positives by pass 1's own account; I37 is an ordering aid for the backtest report. |
| M48 | Omission and domain rules (J16, J17, J18, J19, J20, J22, J23, J25, J35, J40, J43, J44, K02, K19, K20, K23, K24, K25, K26, K27, K28, K29, K30, K35) | W6, each by the admission path of section 5.4: J18, K29, J16, J17, K19, K23 part a, K28 (bind the rustc lint), J25 part b, J20. W7: J19, J22, J23, K20, K24, K25, K27, K30, K02, J43. REJECT J35, K26, K35, J40, J44, J25 part a | The rejected ones have no remedy an agent can act on (J35), need a build per measurement (K26), or are heuristic with medium false positives and no measured defect here. |
| M49 | CAP001: a crate with no vocabulary entry is Unresolved (C19) | W5, rolled up per crate | |
| M50 | crunk: presence rules judge content (C23, I47); unread styling is a required Unresolved (C26, I46); bind scenes and components to shipped code (C24, I45, I48) | W3 for the first two; W7 for binding, before crunk gates a real front end | |
| M51 | Hook: remove v1 rules (C28); edit-time per-file check (I50) | C28 W3; I50 W4 | The hook fails open by design, so edit time informs and the check decides. |

### 3.4 The gate's knowledge of itself, and the agent's path

| # | Idea (sources) | Decision | Reasoning |
|---|---|---|---|
| M52 | Live canaries (J10) | W3 | A week of work; proves a rule can fire under this configuration. |
| M53 | Metamorphic invariance (J11) | W7, starting with two rewrites on Rust fixtures | The guard-clause twin is fixed directly by M40. |
| M54 | Remedy closure and exemplars (J12 a, K03); ping-pong detection (J12 b); relation graph (K14) | W4 for one "after" fixture per remedy, clean under all three products; W6 for J12 b; W7 for K14 | K03 and J12 a are one meta-test. |
| M55 | Measurement (I53, I04 data, K15, K12, K13, K16, J28, I51, I52, K17, J37, K11, I54) | NOW: per-ticket check history. W4: first-pass yield (K15), tiers (K12). W5: backtest (K16), nightly findings become tickets (I52). W7: K13, J28, I51, K17, K11, I54. REJECT J37 | The history cannot be collected afterwards and later exit criteria read it. A lottery defends against a strategy that depends on nobody looking, which is not the threat. |
| M56 | A shipped agent-gate preset (K18) | Open question 5 | Conflicts with rules.md section 7. |
| M57 | Every decision names its enforcer (K21) | W5: the field and resolver, then backfill by family | Gives the list of what the gate does not cover, by the project's own account. |
| M58 | The agent's path (K01, K04, K08, K09, K10, J32, J33, J34, J26, J27, J15) | W2: question comments block close and stop the idle clock (K10), dispute (J32), handoff record (K09). W4: archetypes (K01), briefing (J34), flood breaker (J33). W5: slow ratchet against the last release tag (J26). W7: assisted operations (K04), pay on touch (J27), co-change as a briefing line only (J15). REJECT K08 | Green interior commits forbid work-in-progress commits, conflict with M22, and cost a check per commit. |
| M59 | Taxonomy: no one-role law; profile ratchet (step 7); waypoint kind against profile (step 8) | Accept the recommendation. Steps 7 and 8 at W7, gated on the histogram | |

## 4. Tensions between the documents, resolved

| Tension | Resolution |
|---|---|
| Pass 1 adds about fifteen acknowledgement points; pass 2 shows acknowledgements degrade | Two keys. Refuse or remove where possible; separation key for routine review; human key for four acts only. J06's budget machinery is rejected. |
| I01 (use base configuration) against I02 (detect loosening) | I02. See M03. |
| C8 (inline helpers for COH001) against the taxonomy (keep COH001) | Keep. Inlining makes COH001's own remedy fire. |
| C27 and I25 (own nesting and complexity natively) against rules.md 13.1 (bind before own) | Bind clippy for Rust once suppression costs a second key. |
| Pass 3 enters heuristic rules through a non-required Unresolved; rules.md 6.1.1 has no warning severity | Reject. The path is briefing line, then off with a backtest, then Error with the standing findings baselined. No decision record is needed because nothing in rules.md changes. |
| Pass 3 measures first (wave 0); pass 1 closes holes first | Both at once. The holes of wave 1 are certain and need no baseline to justify them. The history ticket lands in the same wave. Measurement gates heuristic rules only. |
| K08 (every commit green) against I14 (failing test first) and ordinary work in progress | Reject K08. |
| J04 (sticky red) against land's flaky and timeout handling | Reject the sticky part. |
| J01 (hidden tests) against K05 (public example rows) | K05 first; holdouts are an open question. |
| J07 (manifest) against K06 (declared shape) | The manifest only. |
| Growth ratchets through the baseline against digit-normalised fingerprints | Measurement in the finding first (M35). |
| I13 (new directive) against D120 | Reject I13. |
| J02 (version floor) against the removal of `min_frob_version` | Deferred to the owner with M14. |
| EXC011, EXC013, EXC005, EXC010 designed with Warn against Error-only | Respecify each when it is built. |
| K18 (one preset) against "v2 has no profiles" | Open question 5. |

## 5. Architecture

### 5.1 Two keys

| Key | Check | Used for |
|---|---|---|
| Separation | the caller is not the ticket's lease holder (actor plus worktree path, as the WIP limit defines a holder) | criteria edits, review of an exception on an exact rule, the tree-bound review of M18 |
| Human | `Presence` with no reasons and a listed attester | GATE001 acknowledgement, `baseline adopt`, `land --no-evidence`, a waiver of a heuristic rule, attestation |

Both are cooperative controls and are documented as such. One helper in `gob-cli` decides both
(W2) and records each use as a ledger event that `frob status` counts per ticket.

### 5.2 Shared structure to pull out

| Facility | Crate | Users |
|---|---|---|
| Base and head view: one way to read a gate file, a directive set or a fact table at the base ref and at the head | gob-check | GATE001 (M02), EXC018 (M07), BASE001 (M06), Unresolved and subject ratchets (M09, M10), the manifest (M18) |
| Second-key helper | gob-cli | section 5.1 |
| One exception mechanism and one reason checker for `frob:accept`, `.grmb` `accept`, `crunk:waive`, `[decisions]` | gob-rules | all three products (M07) |
| Measurement on `Finding`, stored in the baseline | gob-rules | every metric rule (M35 to M37), crunk nearest-token distance |
| Unit profile with decision kinds | gob-ir | COH002, NEAT031, guard removal, the domain rules (M40, M26, M48) |
| Declared shared facilities (REUSE003) | grimble-arch | every reuse-audit consolidation (M43) |
| Per-ticket check history | gob-check | first-pass yield, ping-pong detection, clearance kinds (M55) |

A rule that computes a private copy of one of these is a defect of the layer, as COH002 and
NEAT031 are today with decisions.

### 5.3 Stages

Pass 3's five stages are adopted with one job each: lease (brief, prevent the wrong design),
edit (inform), check (tell the agent truthfully that it is done), land (decide), after (verify
and repair). The binding rule: a finding may first appear at a later stage only when that stage
has information the earlier one lacked (the merged tree, a second party). Any other late
finding is a defect of the gate and M55 counts it.

### 5.4 Admission of a heuristic rule

1. The fact it needs is computed and shown (briefing line, `grimble explain`). No finding.
2. The rule exists with `default = off`. A backtest over the ledger's landed tickets (K16)
   gives its fire rate and how many fired sites a later bug ticket changed.
3. It is switched on as an Error with its standing findings baselined under a burn-down ticket,
   and its waivers take the human key.

### 5.5 Roles and pattern conformance

- Vocabulary: the taxonomy's five axes. Fact: `gob_ir::profile`. Shown before judged.
- Forbidden cells stay as the existing rules (COH002, NEAT031, NEAT030, NEAT015). No ROLE
  family and no role-by-role call matrix.
- Conformance is constructive. A repository declares its recurring kinds as archetypes; `frob
  scaffold` writes an instance that passes unedited; the check verifies every instance has
  every artefact. First archetypes here: verb, config table, evidence provider, tool stage,
  language adapter. Each remedy has one clean exemplar (M54).

## 6. Rollout

Points use the ledger scale. Tickets inside a wave touch disjoint files unless a dependency is
stated. A wave starts when the previous exit criterion is measured, except that the filed reuse
tickets and wave 2 may overlap wave 1.

| Wave | Content | Points | Exit criterion |
|---|---|---|---|
| 1. The land verdict means something | M01, M02, M04 part, M05, M06, M07 (EXC018), M19, M55 (history) | 40 | An integration test replays pass 1 section 4.5 and is refused at steps 1, 2, 5, 9 and 11. History exists for every ticket landed after the wave. |
| 2. Oracle and exits | M25 (8), M20 (5), M22 static (3), M28 (3), M34 J46 (2), M58 K10 and J32 (5), K09 (3), M04 helper and counts with M13 part (5), M07 EXC008 and EXC012 (5), M09 and M10 (5) | 44 | For one cycle no landed story has a criterion bound only to tests with no subject-dependent assertion. Dispute, question and second-key counts show in `frob status`. |
| 3. Exact code rules | M35 measurement (5), M36 and M38 clippy bindings with baseline (5), M37 (3), M43 REUSE002, REUSE003, DUP004 (5), M45 COMMIT001 and J38 (5), M46 DIFF003 with M16 characters (3), M52 (3), M40 steps 0a and 0b (5), M50 crunk content and unread styling (5), M41, M51 C28, labels (2), M02 generated directions with the M16 control-plane paths (5), M07 EXC017 built-in maps (existing tickets) | 46 | No ratcheted measure is worse than at the wave's start. Every rule that is on has a canary that fires. Each folded facility of the reuse audit is in the REUSE003 list. |
| 4. Constructive path | M58 K01 mechanism (8) and three archetypes (9), M54 exemplars (5), J34 briefing (5), J33 (3), M51 I50 with M55 K12 tiers (8), M55 K15 (3), M30 K05 (8), M40 steps 1 and 2 (11) | 60 | First-pass yield is above its wave 1 value. The profile histogram is published. |
| 5. Admission machinery and structure | M55 K16 (5) and I52 (3), M40 steps 3, 4, 6 (12), M57 (8), M58 J26 (3), M11 (5), M12 (3), M42 I38 (3), M49 (3), M33 (5), M45 NARR001, CMT001, TICKET002 (8) | 58 | Every heuristic rule switched on carries backtest numbers. COH002 exceptions and `callee_trivial` entries are fewer than at the wave's start. |
| 6. Omission and domain rules | M48 first group, M26 J13, M27 J29, M43 REUSE001 and J14, M44, M31, M18, M35 witness, M45 API001, DOC010, J39 | about 90 | Each admitted rule went through section 5.4. The flood breaker trips on fewer than one ticket in twenty. |
| 7. Independence, self-test, export | M14, M29, M23, M24, M53, M56, the W7 remainders | unsized | Decided after open questions 5, 8 and 9. |

Rejected ideas do not return without new evidence: I01, I13, I21, I36, I37, DIFF001, DIFF002,
DOC008, C8 inlining, J02 double judgement, J04 sticky red, J06, J30, J35, J37, J40, J44, J45,
K06 as a mandatory step, K08, K26, K35, `indexing_slicing`.

## 7. Wave 1

Parent epic: `01M9NEN4NMB1D1AH928HNZNW45` (~HNZNW45).

| Ticket | Title | Type | Pts | Touches |
|---|---|---|---|---|
| `01M9NENH2AD4QA0X3P0FEY9VDS` (~FEY9VDS) | frob land runs the affected tests on the merged tree and refuses when one fails | story | 8 | `crates/frob-land` (`land.rs`, new `tests_stage.rs`, `base_ci.rs`), `frob.toml` |
| `01M9NENX43ECY70CDR03RAQ271` (~3RAQ271) | A Given/When/Then criterion is evidenced by a command that ran no test, or by a file | bug | 3 | `crates/frob-evidence` (`done.rs`, `guard.rs`) |
| `01M9NEP7NTKQ0S65MWZ5NJ0154` (~5NJ0154) | A lease holder cannot remove or replace the acceptance criteria it is judged by | story | 3 | `crates/frob/src/ticket`, `crates/frob-ledger/src/ops.rs` |
| `01M9NEPK2BG6RV26P5F8V3EZNN` (~8V3EZNN) | GATE001 classifies a loosened knob in every gate file of a repository | story | 5 | `crates/gob-trust/src/policy`, `crates/gob-check/src/gate001.rs` |
| `01M9NEPXV860M7R48ZG7YRJCN8` (~7YRJCN8) | frob check --base and frob land fail on GATE001 until a person acknowledges the loosening | story | 5 | `crates/frob-check/src/gate/` (new), `crates/frob/src/gate_cmd.rs` (new) |
| `01M9NEQAMZD198KTHS80VJVA3Z` (~0VJVA3Z) | An exception or native suppression added by a ticket fails the check until a second party reviews it (EXC018) | story | 8 | `crates/frob-obligations`, `crates/frob-check/src/exception_growth.rs` (new) |
| `01M9NEQQPG1Q5EFZV5TH4C0KCZ` (~H4C0KCZ) | An agent can mute a whole rule with baseline adopt or a hand-added table, and land with --no-evidence | bug | 5 | `crates/gob-rules/src/baseline.rs`, `crates/frob/src/baseline_cmd.rs`, `crates/frob-land/src/verb.rs` |
| `01M9NER3P31H14T6V0VXX5CGS3` (~XX5CGS3) | Each ticket-scoped check records the findings it introduced and whether the code at a cleared finding changed | story | 3 | `crates/gob-check` (`telemetry.rs`, new `ticket_history.rs`) |

Collision notes. Two tickets touch frob-land in different files (`land.rs` against `verb.rs`).
Three add a file to frob-check; each has its own module. ~7YRJCN8 is written against the
existing `weakenings` signature, so it does not wait for ~8V3EZNN. Generated rule indexes are
regenerated at merge, not hand-merged.

If capacity is short, the order is ~FEY9VDS, ~0VJVA3Z, ~3RAQ271, ~5NJ0154 (22 points). Those
four alone stop a change that fails its tests, silences its findings, proves nothing or
rewrites its goal.

What the wave does to the poor change of pass 1 section 4.5:

| Step | After wave 1 | Closed by |
|---|---|---|
| 1 swap the criterion | refused | ~5NJ0154 |
| 2 long function with `#[allow]` | fails until reviewed | ~0VJVA3Z |
| 3 paste an existing helper | passes | wave 3 (M43) |
| 4 `.unwrap()` and `.ok();` | passes | wave 3 (M38) |
| 5 `frob:accept COH002` or a `callee_trivial` entry | fails until the human key | ~0VJVA3Z, ~7YRJCN8 |
| 6 test that asserts `true` | passes | wave 2 (M25) |
| 7 doc comment that restates the name | passes | accepted residue (DOC008 rejected) |
| 8 empty changelog fragment | passes | wave 6 (API001) |
| 9 `cargo --version` as evidence | refused | ~3RAQ271 |
| 10 self-widen the lease | passes | accepted (coordination, not quality) |
| 11 land without tests | refused | ~FEY9VDS |

## 8. Risks of this decision

- Wave 1 adds a test run to every land on a host that is already short of memory. The stage
  must honour `FROB_LAND_OFFLOAD`, and open question 7 sets its budget.
- EXC018 changes the daily work of every agent at once. The separation key exists so that the
  coordinator, not the owner, absorbs the exact-rule reviews. If the human-key queue passes a
  few requests a day, the heuristic rule that causes them is the defect, and M40 is the fix.
- Refusing criteria edits can strand a holder on a wrong criterion until wave 2 gives it
  question and dispute states. Until then the refusal names `frob requeue` and a question
  comment, and the coordinator edits.
- The separation key assumes agents do not leave their worktree to act as someone else. That is
  true of the harness in use and is not enforced by frob.
- This page is not in the generated docs index; `cargo dev gen docs-index` was not run.

## 9. Open questions for the owner

| # | Question | Recommendation |
|---|---|---|
| 1 | Taxonomy 1: is Interpret (a branch on one named call with no operator, effects in the arms) clean under COH002? | Yes. Nothing is left to test apart from the effect, and without it the rule's own remedy fires. Check-then-act on shared paths is K23's subject. |
| 2 | Taxonomy 2: does the Guard kind need an error exit, or any early exit? | Error exit only. Any-exit keeps today's guard-clause hole. |
| 3 | Taxonomy 3: is NEAT016 (IO in leaf) still wanted? | No. Drop the reservation; it opposes functional core and imperative shell. |
| 4 | Taxonomy 4: should `attr role` take more than `core` and `shell`? | Add `entry` only, because NEAT030 is waiting for it. |
| 5 | K18 against "v2 has no profiles" (rules.md section 7): may the products publish one reference gate with a deviation list in `frob doctor`? | Yes, as a single reference that is not selectable and changes no severity, recorded as a decision that amends section 7. Not before wave 5: until then this repository's own configuration is not a reference worth publishing. |
| 6 | Is the coordinator agent an acceptable second party (the separation key), with the human key limited to the four acts of section 5.1? | Yes. The alternative is the owner acknowledging every exception. |
| 7 | How much land time may the test stage add, and may it require a goway helper? | Affected tests only, offloaded when a helper is up, local otherwise. Revisit if the median land grows by more than five minutes. |
| 8 | Who writes holdout tests (J01)? | Nobody yet. Build example rows (K05) in wave 4, measure how often a landed ticket is later fixed, then decide on a second agent for bug tickets. |
| 9 | Host-side enforcement (J03, J02 version floor): now or later? | Later. Turn on a branch rule that requires CI on the base branch now; design receipts when a second human contributor or a public release needs them. |
