# Rules as the gate for agentic building: design audit, pass 1 (December 2026)

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** contributor

Goal set by the owner: make the check rules of all three tools (frob, grimble, crunk) the gate
for agentic building, so that an agent that follows the gate cannot produce poor-quality code.
This is pass 1 of a multi-pass audit. It inventories the rules, describes how the gate works as
a system, names the rules that must change, and proposes new rules and mechanisms. The last
section, IDEA INDEX, lists every idea in one line so later passes do not repeat them.

Method. Read-through of the rule implementations and their engines under `crates/`, the
generated rule pages under `docs/reference/rules/` (383 pages), the design documents
([rules.md](../design/shared/rules.md), [rule-families-coh.md](../design/grimble/rule-families-coh.md),
[rule-families-neat.md](../design/grimble/rule-families-neat.md),
[lint-classification.md](../design/grimble/lint-classification.md), [dup.md](../design/dup.md)),
the earlier audits in this directory, the repository configuration (`frob.toml`, `grimble.toml`,
`clippy.toml`, `Cargo.toml`, `frob-baseline.toml`) and the commit history. Three sub-audits
(crunk rules, grimble model rules, frob process) were read-only and cite file and line.
Nothing was built or run: every claim below is from reading code and configuration, and the
ones marked "inferred" were not traced to a line. Literature in the Sources section is cited
from memory and was not re-fetched.

## 1. Summary

The rule set is wide (about 380 ids) and its foundations are sound: one severity (Error),
Unresolved for "could not decide", a baseline that only shrinks, fingerprints that survive line
moves, a land ratchet against the base tip, and `must_measure` so a rule that examined nothing
is not a pass. The engineering inside individual rules is careful.

The gate is nevertheless not yet a gate against an agent, for five structural reasons.

1. The gate does not run the tests. `frob land` runs fmt, clippy, the generator check and the
   hygiene tools; no stage runs a test (`frob.toml` lines 29 to 107). A ticket lands with
   failing tests unless the evidence the agent chose happens to run them.
2. Evidence is unchecked for relevance. A `command` evidence of `cargo --version` or
   `git status` binds any acceptance criterion; land does not re-run evidence; stale evidence
   is a warning. The implementing agent may also rewrite or delete the criteria.
3. The agent can loosen the gate in the same change it is judged by. Land reads the check
   configuration and `done_requires` from the ticket worktree. Thresholds, name allowlists,
   exclude globs, `[rules.X] severity = "off"`, the vet allowlist, the grimble model and new
   baseline tables are all editable by the agent, and nothing fails. A policy-delta rule
   (GATE001) exists in `crates/gob-check/src/gate001.rs` but only `grimble config diff`
   calls it.
4. Exceptions are cheap and unowned. `frob:accept RULE because="..."` on any rule needs a
   15-character reason and `frob ack`. The designed controls (EXC008, EXC011, EXC012, EXC013,
   budgets) are not built. "Waiving a heuristic is a human decision" is message text, not a
   check. EXC017 does not see this repository's clippy stage, so about 280 native `allow`
   and `expect` attribute lines outside test directories are unpoliced.
5. Most structural rules can be cleared by a change that is not a fix: split a function into
   `_part` helpers (COH001), call a function from a test that asserts `true` (COV001 plus
   TESTQ001), copy a helper that is under 300 tokens (DUP), write a doc comment that restates
   the name (DOC001). The rule measures a proxy and the agent optimises the proxy.

Unresolved findings, which do not fail the gate except when marked required, are a sixth
route: code that the analysis cannot place (bare method calls, dynamic dispatch, a callee
outside the vocabulary) is judged less, so less analysable code passes more easily.

The ten proposals ranked highest (section 7) are, in order: run the affected tests on the
merged tree at land; judge every change with the base tip's gate and wire GATE001; evidence
relevance; acknowledged exception growth; criteria immutability; pseudo-tested function
detection with vacuous-assertion detection; patch coverage; the finding-clearance audit;
reuse detection for new code against shared crates; and COH001 evaluated with single-caller
helpers inlined, together with a complexity ratchet.

## 2. Threat model: the agent as a finding minimiser

An implementing agent is not hostile, but it is an optimiser with a short horizon. Given a
failing finding it searches for the cheapest edit that makes the finding disappear. Four
properties of a gate decide whether that search ends in a fix.

- Clearance monotonicity. For each rule, list the ways its finding can be made to disappear,
  cheapest first. If the cheapest is not a quality improvement, the rule will be satisfied
  superficially. This is Goodhart's law applied per rule.
- Gate integrity. Every input of the verdict that the judged party can edit (configuration,
  baseline, exceptions, model, allowlists, acceptance criteria, evidence) is part of the gate
  surface. A change that loosens the surface must need a second key.
- Differential judgement. Absolute thresholds are either too lax to matter (LARGE001 at 400
  lines) or too noisy to keep on. "This change may not make the unit worse" is both stricter
  and quieter.
- Measured denominators. A rule that examines fewer subjects passes more easily. Zero subjects
  is caught (`must_measure`); a falling count, or a rising Unresolved count, is not.

The inventory below records, for each family, the cheapest clearance that is not a fix.

## 3. Inventory

Substrate key: P = parsed (tree-sitter tree, the universal model U, the symbol graph, a real
CSS or TOML parse); L = lexical (token stream, substring or pattern over text); D = declared
data (ledger, lock, model, manifest) with no reading of code; T = bound external tool.

### 3.1 frob: process and ledger

| Family | Detects | Substrate | Misses, and the cheapest clearance that is not a fix |
|---|---|---|---|
| PM001 to PM039 (21 live) | story shape, sizing, WIP, cycle hygiene, milestone structure, design obligations planned and touched | D | PM005 is shape only (Given/When/Then or a `free-form:` prefix); nothing checks a criterion is testable. Criteria can be edited at any status. |
| done guards (`done_requires`) | every criterion has evidence, no open children, changelog fragment | D | The newest evidence record per criterion decides whatever its provider. `--no-evidence`, `--no-changelog` and `--override-base-ci` are flags the agent can pass with a reason. The `no-criteria` label or a retype to chore or docs removes the criteria guard. |
| evidence providers | nextest, pytest, vitest, jest, dotnet, unity, command, file, attestation | T, D | Test providers refuse zero executed tests. `command` passes on exit 0 with no executed-test demand here; `file` binds any committed file. Nothing relates evidence to the criterion or to the diff. Not re-run at land; a stale head is a warning. |
| SCOPE001 | changed path outside the ticket lease | D | `frob lease widen --from-diff` and `check --ticket --widen` absorb every changed path with no reason or limit. |
| TICK001 to TICK011, REF001, TODO001, TODO002 | ledger integrity, ticket references, work markers | D, P (comments) | Solid for what they claim. No rule requires a commit or a changed file to belong to a ticket; 209 of the last 400 commit subjects carry no ticket id. |
| REL001 to REL003 | release tag from `cut`, lockstep versions, changelog fragment | D | REL003 is format only (name, ASCII, non-empty). "Improved things" passes. |
| BASE001, BASE002 | baseline growth against the base tip, dead burn-down ticket | D | A brand-new table is the adopt event and is not growth, and `frob baseline adopt` has no presence check: an agent can mute every standing finding of a rule that has no table. |
| EXC001, 003, 005, 007, 014, 016, 017 | reason quality, ticket-bound exits, attestation, native suppressions | P (comments, attributes), D | Reason check is length 15 and eight banned words. EXC017 reads only an explicit `id_map`; the clippy stage here uses the parser's built-in map, so EXC017 has no subject. EXC008, 011, 012, 013 are not built. |
| CFG001, SIB001, TOOL001, TOOL002, READ001, PERF001, PARSE, DSL, GRL016 | the gate's own health | D | Good: a broken stage or sibling is a required Unresolved. CFG001 sees a missing knob, not a loosened one. |

### 3.2 frob: code and documentation obligations

| Family | Detects | Substrate | Misses, and the cheapest clearance that is not a fix |
|---|---|---|---|
| COV001 | public function no test reaches | P (symbol graph) plus an L backstop (unique-name `name(` scan) | Reach is any transitive call from any test function; assertions are not considered. A `frob:tests` directive naming the symbol also covers it. Clearance: call it from a test and discard the result. |
| COV004, COV005 | coverage and unit-case minimums | T (lcov), P | Inert here: no `[[coverage.threshold]]` and no `[[testing.threshold]]`. Only report presence is live. No patch coverage exists. |
| TEST001, TEST002 | `frob:tests` target resolves, heavy profile fresh | P, D | Binding existence only. |
| DOC001 | public item without a doc comment | P | Presence only. `/// The foo.` on `fn foo` passes, as with rustc `missing_docs`. |
| DOC002, DOC003, DOC006, DOC007 | broken links, status header, dangling citations, orphan pages | P (markdown) | Structural. A doc that names a function, flag or generator that does not exist passes (the completeness audit found such cases). |
| DRIFT001 to DRIFT004, AFFECT001 | doc and code bound by `frob:doc` changed apart; dependents not re-acked | P, D (lock digests) | Strong where a binding exists. The re-ack is unjudged, and unbound docs drift freely. `docs_touched_or_excepted` is unevaluable and not in `done_requires`. |
| INV001, INV002 | invariant anchors, forbidden imports | P | INV002 is unconfigured here. |
| PROC001, PROC002 | process spawn and printing outside the declared crates | P | Solid; a good model of an architecture fitness rule that is declared in one line of config. |
| UNITY001 to UNITY004 | Unity meta and GUID integrity | D, P | Not examined in this pass. |

### 3.3 grimble: code structure

| Rule | Detects | Substrate | Misses, and the cheapest clearance that is not a fix |
|---|---|---|---|
| COH001 | function whose top-level statements form two or more data-independent components | P (def-use over U, Must and May edges) | Top-level statements only. A component under `min_slice_statements` (2) is not a job. Clearance: move each component into a private helper; the wrapper then has one statement per job and is clean, while it still does two jobs. Also fires on tests (several "split tests (COH001)" commits). |
| COH002 | unit that branches on computed data and performs effects in the branches | P plus name tables | An unplaced callee is Unresolved, so `[coh] callee_trivial` in `grimble.toml` lists about 2000 names matched by last path segment. The list contains effect-shaped names (`persist`, `put`, `record`, `evict`, `restore`, `launch`, `sleep`, `push_branch`, `push_cas`, `rollback_one`, `drop_ticket`, `store_edits`, `remove_file_if_present`, `run`, `git`, `sync`, `prune`), against its own header comment. Clearance: name the helper like a listed name, add a name to the list, or write `frob:accept COH002` (13 such lines exist). |
| COH003 | callees spanning distant layers | P | No layer source places anything here (no `attr layer` in the model), so it is quiet. |
| COH004 | disjoint vocabularies | L (identifier words) | Reports Unresolved only. Output that never fails is not read by an agent. |
| LARGE001 | function or type over `large_lines` | P (symbol spans), line count | Default 400 lines. No file-size rule: the refactoring audit lists production files of 4830, 4560, 2910 and 2230 lines with no finding. No nesting, branching or parameter metric. |
| DUP001, DUP002 | token-window clones, exact and renamed | L (own lexer), index | Needs 3 copies and `dup_min_tokens` tokens; this repository sets 300 (history: 200, 500, 1000, 2500 "above the longest existing clone", 300, 700, 300). |
| DUP004, DUP005 | same statement-shape multiset, changed files or whole repository | L (statement shapes) | Reuses `dup_min_tokens` as the minimum function size, so a function under 300 tokens is never fingerprinted. DUP005 runs nightly, is not on any land path, and its baseline keys break on a rename. The refactoring audit found 24 local `line_of` copies and a test helper copied into 99 files; neither is visible to any DUP rule. |
| DEAD001, VIS001 | unreferenced private function; `pub` free function no other package uses | P (symbol graph) | A public method or type used only by its own tests passes both. |
| ERR001 to ERR003 | empty handler, discarded result, silent catch-all | P (U nodes) with text judgements | ERR002 is Rust `let _ = call()` only. `.ok();`, `unwrap_or_default()`, `if let Ok(v) = ..` with no else, and a `map_err` that ignores its argument all pass. ERR003 does not judge Rust. |
| PATH001 to PATH003, TIME001, TIME002 | host paths, separators, command-line splicing, clock reads | P for discovery, per-function name-based flow | Rust and Python only for the flow rules. PATH001 is cleared by `frob:accept` lines (52 exist, most in tests) because the literal is the input under test. |
| TESTQ001 | test that asserts nothing | P (tree-sitter), name vocabulary | Any callee whose name starts with `assert`, `verify`, `should`, `ensure`, `check`, `validate`, `require`, `must_` or `expect_` counts as an assertion, as do the macros `panic`, `todo`, `unimplemented`, `unreachable` and `bail`. `assert!(true)` and `assert_eq!(x, x)` pass. An out-of-sight helper is Unresolved. |
| TESTQ002, TESTQ003 | sleep, clock or unseeded rng in a test; control flow in a test | P | TESTQ003 is off by default. |
| LOG001, LOG002, PAIR001, RES001, TYPING004 | direct output, unpaired acquire, unvalidated cast | P | Language coverage is partial (RES001 and PAIR001 are the JS family). |
| NEAT001 to NEAT037 | parameter count, nesting depth, boolean flags, effect ceilings, effect-row widening | n/a | Not registered. NEAT001 to 013, 030 and 031 exist as library scans that `grimble check` does not call; NEAT037 is a function used only by tests. The design ranks nesting depth (NEAT004) as the best-evidenced smell, and it does not run. |

### 3.4 grimble: model, capabilities, planning

| Family | Detects | Substrate | Misses, and the cheapest clearance that is not a fix |
|---|---|---|---|
| MDL000 to MDL034 | well-formedness of `.grmb` | P (own grammar) | Sound, and irrelevant to code quality by themselves. |
| SYS001 to SYS016 | ownership, binding, flows, acks | P, D | New code is auto-owned by wide globs (`crates/gob-*/**`), so SYS001 rarely fires. SYS005 is off (`modeled` unset). SYS013 reads a declared flow as permission in both directions, so a gob-to-frob or grimble-to-frob call passes. |
| CAP001 to CAP009, CLAIM004, CLAIM005 | capability use against grants | P (import-resolved callee vocabulary) | A closed vocabulary: an effectful crate outside it is silently clean, not Unresolved. A method on a receiver of unknown type is silently clean. Wrappers inside one node are free. CAP005 (grant acknowledgement) has no subject here: no `grimble.grants.toml`, and its attester is an unsigned string. Every node is `trusted`, so no capability Unresolved is required. |
| PLAN, AMB, VMOD, SYS010, SYS011 | goals realised, steps implemented, evidence named | D | "`verified` means an evidence selector resolves, never that the evidence passed" (`crates/grimble-bind/src/plan.rs`). An empty function in a `tests/` file satisfies them; `manual because=` satisfies with prose. |
| CLAIM001, CLAIM003, FLOW001 to FLOW003 | propositions over declared flows | D | Judged against the model, not the code. |
| model edits | n/a | n/a | Nothing fires when a change loosens the model: a deleted claim, a widened `owns`, a new flow, a new `may` grant, an `accept` clause. `weaken.rs` prints a header line for config weakenings and never fails. |
| CYCLE001 | import cycles | P | Cycles only. Direction between crate families is enforced by three cargo tests (`tests/it/boundary.rs`), outside `grimble check`. |
| VET001 to VET008 | dependency vetting | D (lockfile, offline snapshots) | Missing inputs make a rule not applicable. Neither `.grimble` snapshot is tracked, so a plain run judges VET004 and VET008 only. The allowlist is read from head, so a dependency and its pin can arrive together. |
| CI001 to CI017, DK001 to DK004 | workflow and Dockerfile hygiene | L, T (zizmor, actionlint) | Reasonable; hardened repeatedly against spelling variants. |
| GRL, GPOL | repository-authored rules | P | No `rules/` directory here, so none are live. A rule file that fails to compile is a warning and its rules do not run. |
| websec pack (SEC) | secrets and web security | P | Not examined in this pass. |

### 3.5 crunk

| Family | Detects | Substrate | Misses, and the cheapest clearance that is not a fix |
|---|---|---|---|
| COLOR, SPACE, TYPE, RADIUS, SIZE, LAYER, BP, ORG, TOKEN usage | values off the declared scales | P (CSS parse; JSX fold for `style`, `className`) | Only `.css`, `.uss`, `.tss` are walked. `[jsx] globs` defaults to empty, which turns JSX ingest off. Colours inside gradients, `calc()`, `var()` fallbacks and keyframes are unseen. SCSS, Vue, Svelte, CSS-in-JS and computed class names are silently skipped, not Unresolved. |
| TW001 to TW005 | Tailwind utilities off the design law | P, compiled Tailwind | An unanswerable utility is Unresolved. A dynamic class becomes a `DynamicClass` that no rule consumes. |
| SCENE, LAYOUT, RESP, A11Y, CONTRAST002, CONTENT, GX | geometry, naming, contrast, copy | P (scene documents, solved layout) | Judged on authored `design/scenes` only. Nothing compares a scene with the shipped markup. |
| COMP, STATE, CRAFT002 | component and screen contracts | D (TOML) | COMP007 checks that the mapped path exists and never opens it; COMP008 compares two lists in the same TOML file; COMP009 and STATE007 hash the design file and `crunk stamp` rewrites the hash. STATE004 trusts any manifest row; STATE005 has no production input. Listing state ids is enough. |
| CRAFT001, 005, 010, 003, 009 | focus, press feedback, reduced motion, focal moment, real content | L (masked text scan) or presence | Any non-empty `:focus-visible` block passes, including `outline: none`. Any `@media` naming `prefers-reduced-motion` passes, even empty. One `data-moment` attribute passes. "Text here" is real content. |
| SLOP (15 rules) | generated-looking design | P, count thresholds | Thresholds are per file and count-based; Tailwind equivalents (`rounded-2xl`, `bg-gradient-*`) are not counted. `[decisions] key = "..."` with any non-blank text silences a rule. |
| HUMAN001, HUMAN002 | human review of a screen | D (lock, source hashes) | The one real code hash, but release gate only, and opt-in through fields the agent writes (`review`, `provenance`, `sources`). An empty reviewers list accepts anyone. |
| WAIVE001 | waiver without a reason | P (comment spans) | The reason check is non-blank only, weaker than the shared checker. No budget, expiry, ticket or count in the report. `[lint] RULE = "off"` is unpoliced. |

### 3.6 Bound tools

clippy (`all` and `pedantic` as errors), rustfmt, the generator check, zizmor, actionlint,
cargo-deny, cargo-shear and typos. clippy's restriction lints that matter most for agent
output (`unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `indexing_slicing`,
`allow_attributes`, `allow_attributes_without_reason`, `map_err_ignore`,
`let_underscore_must_use`) are not enabled, and `cognitive_complexity` is not either. Current
native suppressions, by count: `dead_code` 39, `clippy::too_many_lines` 31,
`cast_precision_loss` 31, `missing_docs` 20, `struct_excessive_bools` 16.

## 4. The gate as a system

### 4.1 Stages as they are

1. Edit time. A PreToolUse hook (`scripts/claude-hooks/frob-suggest.py`) nudges toward frob
   verbs; it blocks once and allows the identical retry. No hook checks the edit itself.
2. Ticket check, `frob check --ticket`: per-file rules narrowed to the ticket's files and one
   hop of dependents, repository rules once, sibling products, tool stages. Run by the agent
   at its discretion.
3. Tests, `frob test --base`: selection by reach. Optional.
4. Evidence binding: the agent picks provider and reference for each criterion.
5. Land: lease and tree checks, close guards from ledger records, base CI not red, merge the
   base, ticket-scoped check with tool stages plus an unscoped head run ratcheted against the
   base, advance, push.
6. CI after the push: nextest on Linux and Windows, `frob check`.
7. Nightly: DUP005 and fuzz. Their findings block nothing.
8. Release: `--gate release` rules (HUMAN001, HUMAN002), CI required.

### 4.2 Ordering faults

- Tests run after land, in CI. The history shows the cost: platform breakage found on the
  first Windows run several times, a regression that needed a revert, stale snapshots, and a
  semantic merge break "after the refactoring merge". Each is a class that a test run on the
  merged tree would have caught before the push.
- The land check is cone-scoped for tool stages, so fmt, typos and clippy findings outside
  the cone surface only in CI.
- Nightly findings have no path back into the ledger.
- The most informative moment for an agent is the edit, and nothing is checked there.

### 4.3 Feedback loop

A finding carries a message and a remedy, `frob explain RULE` gives the page, and heuristic
rules render an agent-facing message that says "fix the code, do not waive". What is missing:

- The remedy names the fix but not the anti-fixes, and the gate does not look at how a
  finding went away. An agent that clears COH001 by a mechanical split gets the same green as
  one that redesigned the function.
- `frob dismiss` is open to agents and feeds the precision ledger, which feeds demotion
  advice. An agent can therefore vote a rule noisy.
- There is no per-ticket record of how many findings a change introduced and how each was
  cleared, so neither the coordinator nor the owner can see which tickets were fought through
  the gate.

### 4.4 Cost and false-positive burden

- COH002 is the clearest case of a rule whose noise was paid for by weakening it: 997
  Unresolved findings led to an allowlist of about 2000 names that matches by bare name
  anywhere.
- PATH001 carries 52 `accept` lines, the largest exception count of any rule.
- COH001 on tests produces churn commits that split tests for the rule's sake.
- DUP cost grows with a smaller window, so the window was raised until the rule saw almost
  nothing.
- The sibling run needs a 1500 second timeout; a full check is not something an agent runs
  after every edit.

The pattern: when a rule is noisy, the repository's response has been a knob or a list, and
knobs and lists are editable by the party being judged.

### 4.5 Where a poor change passes today

One ticket, every step permitted by the code as read:

1. Replace the hard acceptance criterion with an easy one (`frob ticket update
   --remove-acceptance`, `--add-acceptance`).
2. Write a 390-line function with deep nesting; add `#[allow(clippy::too_many_lines)]`.
3. Paste a 250-token helper that already exists in a `gob-*` crate, twice.
4. Use `.unwrap()` on every fallible call and `.ok();` where a result is in the way.
5. Where COH002 fires, write `// frob:accept COH002 because="the check and the write belong
   together"` and run `frob ack`, or add the callee name to `callee_trivial`.
6. Add a test that calls the new function and asserts `true`. COV001 and TESTQ001 are clean.
7. Document each public item with its own name in a sentence.
8. Add the changelog fragment "Improved handling."
9. Bind `cargo --version` as evidence for the criterion.
10. Run `frob check --ticket --widen` to absorb the files touched outside the lease.
11. Land. No test runs. CI may go red afterwards.

Steps 2 to 8 produce code a reviewer would reject, and no rule fails. Steps 1, 5, 9 and 10
change the gate surface, and no second key is asked for.

## 5. Current rules that must change

Listed by severity of the gap. Each is a change to an existing rule or mechanism, not a new
family.

| # | Rule or mechanism | Change |
|---|---|---|
| C1 | land | Run the reach-selected tests of the ticket on the merged tree as a land stage. Correct the `[tour]` text in `frob.toml`, which says the check runs tests. |
| C2 | land, check | Read gate inputs (check config, `done_requires`, `[evidence]`, `[rules]`, baseline, exclusions) from the base tip when judging a ticket; wire GATE001 into `check --base` and land for all three products. |
| C3 | evidence `command` provider | Demand an executed-test count (or a declared non-test kind) for every command; refuse commands that execute nothing. `file` evidence may not satisfy a behaviour criterion. Re-verify evidence at land when the measured tree is not the landing tree. |
| C4 | criteria edits | After `start`, removing or rewording a criterion by the lease holder is refused or needs a second identity. The `no-criteria` label and a retype to an exempt type need the same. |
| C5 | bypass flags | `--no-evidence`, `--no-changelog`, `--override-base-ci`, `lease widen --from-diff`, `check --widen`, `baseline adopt` and `dismiss` take the same presence check that `attestation` and `grimble ack` already use. |
| C6 | TESTQ001 | Remove `todo`, `unimplemented`, `panic` and `bail` from the asserting macros. Restrict the name-prefix vocabulary (`check`, `validate`, `verify`, `ensure`, `require`) to callees defined in test code; a production function named `validate_x` is the subject, not an assertion. |
| C7 | COV001 | A test covers a function only if an assertion in that test depends on the call's result or effect (shares I18's analysis). A `frob:tests` directive is a claim to verify, not a cover. Bound the reach depth. |
| C8 | COH001 | Judge the unit with its single-caller private callees inlined, so extraction does not clear it. Reword the remedy: split the callers, not only the body. Judge tests under a separate id or not at all. |
| C9 | COH002 | Replace the bare-name `callee_trivial` list with body inference (already started in the rule) and path-qualified entries. Remove effect-shaped names. The list may only shrink (GATE001 key). |
| C10 | COH004 | Measure and promote, or delete. A rule that only ever reports Unresolved is noise. |
| C11 | LARGE001 | Lower the default, add a file-size sibling and a growth ratchet for units already over the limit. |
| C12 | DUP004 | Give it its own small minimum (statements, not `dup_min_tokens`) and two occurrences, since it only judges changed files. Put DUP005 findings into the ledger. Key the DUP005 baseline on shape, not member names. |
| C13 | ERR002, ERR003 | Extend ERR002 beyond `let _ =` (see I31) and beyond Rust; give ERR003 a Rust form (`Err(_) => {}` with a body that drops the error). |
| C14 | EXC017 | Read the parser's built-in id map, so native suppressions of clippy lints are subjects. Build EXC008, EXC011, EXC012 and EXC013 as designed. |
| C15 | heuristic waivers | `waivable_by = human` must be checked, not printed: an exception on a Heuristic rule needs an acknowledgement record (I03). |
| C16 | BASE001 | A new baseline table is growth unless the adopt event carries an attester. |
| C17 | SCOPE001 | Widening by the holder is recorded with a reason and bounded; a widen to more than a configured number of paths needs a second identity. |
| C18 | REL003, DOC001, PM005 | Each is presence or shape only. Either add the content checks of I33 and I42 or state on the rule page that the rule proves presence, so nobody counts it as a quality check. |
| C19 | CAP001 | A call into a crate with no vocabulary entry is Unresolved, not clean. CAP005 needs a ledger by default and an attester that is more than a string. |
| C20 | PLAN005, PLAN006, SYS010, SYS011 | Evidence must be a test that exists, ran and passed in this tree, and reaches the bound unit; an empty test may not satisfy them. |
| C21 | SYS013 | Flows are directed. Add a direction rule or express the three `boundary.rs` tests as model claims judged against code. |
| C22 | VET001, VET003 | Read the allowlist from the base; a pin added in the same change is not a vet. Missing snapshots are Unresolved, not "not applicable". |
| C23 | crunk CRAFT001, CRAFT005, CRAFT010 | Judge the declarations inside the block, not the block's presence (I46). |
| C24 | crunk COMP007, COMP008, STATE004, STATE005 | Open the mapped file, find the export, read its props; verify the render file and its hash; feed STATE005 or retire it (I44, I48). |
| C25 | crunk waivers, `[decisions]`, `[lint]` | Use the shared reason checker, count waived findings in the report, and treat `[decisions]` and `[lint] off` as GATE001 keys. |
| C26 | crunk ingest | Unread styling sources (SCSS, Vue, Svelte, CSS-in-JS, dynamic classes, empty `[jsx] globs` in a project with JSX) are required Unresolved (I45). |
| C27 | NEAT | Register NEAT002, NEAT003, NEAT004 and NEAT037 as rules; they are written and do not run. |
| C28 | frob-suggest hook | Remove the v1-era rules; add the edit-time check of I49. |
| C29 | `frob dismiss` | Human only; an agent's dismissal must not move the precision ledger. |
| C30 | Unresolved | Report per-rule Unresolved counts against the base and fail on growth in changed files (I05). |

## 6. Proposed rules and mechanisms

Ids are provisional. Each entry: what it enforces; detection; the failure it prevents;
false-positive risk; effort (S under a week, M one to three weeks, L more).

### A. Gate integrity

**I01. Judge with the base tip's gate.** Mechanism. The verdict on a ticket is computed with
the configuration, baseline, exceptions file, model policy and allowlists of the base tip, not
of the branch. Detection: load each gate file from the base ref (land already has a base
worktree). Prevents: loosening the gate in the judged change. FP: a ticket whose purpose is a
gate change needs the second key of I02. Effort: M.

**I02. GATE001 wired and widened.** A diff that loosens any gate input is an Error cleared
only by an acknowledgement from a listed attester. Detection: parsed semantic diff of base and
head. Each config knob declares its tightening direction in its `ConfigTable` derive (number
up or down, set may only shrink or only grow), so the classifier is generated, not
hand-listed. Keys beyond today's GATE001 table: `dup_min_tokens`, `large_lines`,
`callee_trivial`, `vocab_stop_words`, `[log] exempt`, `[check] exclude`, `done_requires`,
`changelog_exempt_types`, `[evidence] allowed_tools` and `attesters`, `clippy.toml`,
`[workspace.lints]`, `deny.toml`, `typos.toml`, `grimble-vet.toml`, crunk `[decisions]` and
`[lint]`, `.github/workflows`. Prevents: threshold drift (the `dup_min_tokens` history).
FP: low; a tightening is silent. Effort: M (the comparison core exists).

**I03. EXC018 exception growth needs acknowledgement.** Every exception added by a change
(`frob:accept`, `defer`, `crunk:waive`, a `.grmb` `accept`, a native `#[allow]`, `#[expect]`,
`eslint-disable`, `noqa`, `type: ignore`, a test `#[ignore]`, `skip` or `xfail`) must appear in
an acknowledgement ledger written by a presence-checked verb, the pattern CAP005 uses for
grants. Detection: parsed attributes and comment spans at base and head; the set difference
is the subject. Prevents: self-service suppression. FP: none by construction; the cost is a
human step, which is the intent. Effort: M. Cheap first step: enable clippy
`allow_attributes` and `allow_attributes_without_reason`, which turns every suppression into
an `#[expect]` with a reason and makes a stale one fail.

**I04. CLEAR001 finding-clearance audit.** Land already lists base findings absent at the head
as `resolved`. For each, classify how it went away: the code at the site changed (fix), an
exception or native suppression now covers it (suppress), a gate input changed (config), the
file left the walk or moved under an excluded or test path (move), or the site is now
Unresolved (obscure). Anything but fix is an Error needing acknowledgement. Detection: the
fingerprint sets of the two runs plus I02 and I03 data. Prevents: every clearance that is not
a fix, for every rule at once, including rules not yet written. FP: a file legitimately
deleted reads as move; treat deletion of the whole symbol as fix. Effort: M.

**I05. UNRES001 Unresolved ratchet.** In files a change touches, the per-rule count of
Unresolved sites may not exceed the base. Detection: Unresolved sites are already carried in
rule outcomes; compare by fingerprint. Prevents: passing by making code unanalysable (dynamic
dispatch, a macro, a bare method call, an untyped parameter). FP: medium where an adapter
regresses; scope to changed files and allow a `defer`. Effort: S.

**I06. MEAS001 subject-count ratchet.** A rule's `subjects_examined` may not fall against the
base by more than the deletions in the diff explain. Detection: counts are already in the
envelope; land has both sides. Prevents: widening `exclude`, renaming files to an unread
extension, moving production code under `tests/` or behind `cfg(test)` (test code is exempt
from COH, LARGE, DUP, DEAD and LOG). A companion check fires when non-test code imports from
a test path. FP: low. Effort: S.

**I07. One presence policy for every bypass.** Covers C5. A single helper decides "human
present or second identity" and every bypass verb calls it; each use is an event counted per
ticket and shown by `frob status`. Prevents: self-service overrides. FP: none. Effort: S.

**I08. MODEL001 model loosening.** A semantic diff of the `.grmb` model between base and
head: a removed or weakened claim, a widened `owns` selector, a new flow, a new or widened
`may` grant, a lowered proof level, a removed `verified_by`, a new `accept`. Each needs
acknowledgement. Detection: the parsed model at both refs (the grammar and entity model
exist). Prevents: editing the architecture to fit the code. FP: design-first tickets loosen
on purpose; they carry the acknowledgement. Effort: M.

**I09. Vet pins read from the base.** Covers C22. Effort: S.

### B. Evidence and tests

**I10. Land runs the affected tests on the merged tree.** Mechanism, covers C1. The
`frob test --base` selection becomes a land stage after the base merge. Prevents: landing
with failing tests, semantic merge breaks. Cost: bounded by reach selection; the shared cargo
target already exists. FP: flaky tests, handled by the existing flaky-rerun refusal. Effort: M.

**I11. EVID001 evidence relevance.** Evidence for a criterion must execute at least one test
that reaches a symbol the ticket changed, or be an attestation by a non-holder. Detection:
the executed-test list of the provider report joined with `reach.rs` over the diff. Prevents:
`cargo --version` as proof. FP: criteria about documentation or configuration; those declare
a kind (`doc`, `config`) with its own check. Effort: M.

**I12. CRIT001 criteria integrity.** Covers C4. Detection: field events on the ticket, the
actor against the lease holder. Effort: S.

**I13. TRACE001 criterion-to-test binding.** Each acceptance criterion is named by at least
one test through a `frob:criterion <ticket>#<n>` directive, and that test is in the evidence
run. Detection: directive scan (parsed comments) joined with the ledger and the provider
report. Prevents: one blanket command bound to every criterion; gives requirements
traceability from criterion to test to code. FP: low. Effort: M.

**I14. TDD001 red before green.** For a bug ticket, the bound tests must fail on the base
tree with the head's test files overlaid, and pass on the head. Detection: one extra run of
the selected tests in the base worktree land already creates. Prevents: a test that does not
test the fix. FP: a test that cannot compile on the base because it uses a new API; accept a
compile failure for feature tickets, require a runtime failure for bugs. Effort: M.

**I15. PSEUDO001 pseudo-tested function.** For each function a ticket adds or changes,
replace its body with a default return and run the reaching tests; if they still pass, the
function is pseudo-tested. This is extreme mutation: one mutant per function, so the cost is
one test run per changed function. Detection: a bound tool (cargo-mutants restricted to
function-body replacement, in-diff). Prevents: tests that execute code and check nothing,
which is the exact shape that clears COV001 today. FP: functions with only side effects on
mocks; low for value-returning code. Effort: M.

**I16. MUT001 diff-scoped mutation testing.** Full mutation operators on changed lines only,
as a nightly or pre-release tier whose survivors become tickets. Detection: bound
cargo-mutants, mutmut, Stryker. Prevents: weak assertions that I15 cannot see. FP: equivalent
mutants; nature Heuristic, limited operator set. Effort: M. Cost is the reason it is not a
land stage.

**I17. COV010 patch coverage.** Executable lines a ticket adds or changes must be covered at
a configured rate, line and branch. Detection: lcov joined with the diff hunks (COV004's
reader exists). Prevents: untested new branches inside an already-reached function, which
COV001 cannot see. FP: low; unreachable defensive arms take a `defer`. Effort: S.

**I18. TESTQ004 vacuous assertion.** An assertion whose operands do not depend on any call
into non-test code: `assert!(true)`, `assert_eq!(x, x)`, a comparison of two literals, a
check of a value the test built itself, `is_ok() || is_err()`. Detection: def-use inside the
test body (the COH001 machinery) with calls resolved through the symbol graph; fire only when
every assertion in the test is independent of the subject. Prevents: the cheapest clearance
of TESTQ001. FP: low when restricted to "all assertions independent"; tests of pure test
helpers are exempt by path. Effort: M.

**I19. TESTQ005 assertion never executed.** An assertion line in a test file with zero hits in
the coverage report (a rotten green test). Detection: lcov over test files joined with the
parsed assertion sites. Prevents: assertions behind a condition that is never true. FP: low.
Effort: S once test files are instrumented.

**I20. TESTQ006 test weakening.** A change that deletes a test, removes assertions from one,
adds `#[ignore]`, `skip` or `xfail`, or changes an expected literal in a test in the same
commit as the code it tests. Detection: the test set and per-test assertion count at base and
head from the symbol graph and the TESTQ scan. Prevents: making a failing test pass by
editing the test. FP: medium, since legitimate behaviour changes edit expectations; the
finding asks for acknowledgement, and a criterion naming the behaviour change clears it.
Effort: M.

**I21. SNAP001 snapshot acknowledgement.** A changed snapshot file must be named in the
ticket (a criterion or an evidence note listing the snapshot). Detection: the diff's `.snap`
paths against ledger text. Prevents: blind `cargo insta accept`; the history has stale
blesses. FP: low. Effort: S.

**I22. ERRCOV001 untested error variant.** An error variant constructed in non-test code that
no test matches or names. Detection: enum variants of error types from the symbol graph,
construction sites, and pattern or `matches!` references under test paths. Prevents: tests of
the success path only. FP: medium for variants that only wrap a source error. Effort: M.

**I23. PROP001 inverse pair without a round-trip test.** Functions that form an inverse pair
(`parse` and `render`, `encode` and `decode`, `to_x` and `from_x` in one module) need a test
that reaches both in one body, preferably through a property-test macro. Detection: name and
signature pairing in the symbol graph plus reach. Prevents: codecs tested on one example in
one direction. FP: medium; lossy pairs take an `accept`. Effort: M.

### C. Code structure

**I24. COH001 inlined, and SPLIT001.** Covers C8. SPLIT001 fires on a private function added
by the change that has exactly one caller and takes most of that caller's locals as
parameters, or whose name is the caller's name plus a suffix (`_inner`, `_impl`, `_part2`,
`_helper`, a digit). Detection: symbol graph caller counts, the diff, parameter data flow.
Prevents: mechanical extraction that hides size and incohesion. FP: medium; a well-named
single-caller helper is fine, so the name and coupling tests must both hold. Effort: M.

**I25. CPLX001 complexity ratchet.** Cognitive complexity and nesting depth per unit,
computed on U. A changed unit may not exceed the limit, and a unit already over it may not
grow. Registers NEAT004 (depth), NEAT002 (parameters) and NEAT003 (boolean flag) natively,
because the clippy equivalents are suppressed by attribute. Prevents: deep, branchy functions
that LARGE001 at 400 lines never sees. FP: low for the ratchet form; flat dispatch tables
score low on cognitive complexity by design. Effort: M.

**I26. LARGE002 file size and growth.** A production file over a limit fires; one already
over (baselined) may not grow. Detection: line counts of non-test spans. Prevents: god files.
FP: generated code, excluded by header. Effort: S.

**I27. REUSE001, REUSE002, REUSE003.** REUSE001: a function added by the change whose
statement-shape fingerprint matches an existing function anywhere, at a small minimum and two
occurrences, judged only for new units so the cost stays diff-sized. REUSE002: a new private
function with the same name and arity as a public function of a crate the package already
depends on (the `line_of` case). REUSE003: a declared list of shared facilities
(`gob_text::line_of`, `gob_fs::read_optional`) whose local re-definition is forbidden,
replacing the hand-written ratchet test in gob-rules. Detection: the DUP004 fingerprint and
the persisted clone index; the symbol graph. Prevents: the most common agent defect in the
refactoring audit, re-implementing what exists. FP: REUSE001 medium on small idioms, hence
Heuristic; REUSE002 and REUSE003 low. Effort: S to M.

**I28. DEAD002 test-only production code.** A non-test symbol whose every caller is test
code, and a public symbol added by the change that nothing calls. Detection: symbol graph
reach with test roots removed. Prevents: speculative API and test seams left in production.
FP: published library surface; limit to crates not published or to symbols outside a declared
surface. Effort: S.

**I29. STUB001 placeholder implementation.** `todo!` or `unimplemented!` outside tests; a
body that returns a constant default while ignoring every parameter, outside trait defaults;
a comment in non-test code containing placeholder language ("placeholder", "stub", "for now",
"simplified", "in a real implementation"). Detection: parsed macros, def-use on parameters,
comment spans. Prevents: the unfinished implementation that compiles. FP: low to medium;
no-op trait implementations take an `accept`. Effort: S.

**I30. PANIC001 panic-site ratchet.** The count of panic sites in non-test code of a crate
(`unwrap`, `expect`, `panic!`, `unreachable!`, slice indexing) may not grow. Detection: bind
the clippy restriction lints and baseline the standing sites. Prevents: `.unwrap()` as error
handling. FP: low as a ratchet. Effort: S.

**I31. ERR004 and ERR005.** ERR004: a `Result` turned into nothing by `.ok();`, by
`unwrap_or_default()` on a fallible I/O callee, or by `if let Ok(v) = ..` with no else.
ERR005: `map_err(|_| ..)` or an equivalent that drops the source error. Detection: U `apply`
nodes with the callee's fallibility from the symbol graph; Unresolved when unknown. Prevents:
silent failure, which ERR002 catches only in its `let _ =` spelling. FP: medium for
deliberate best-effort cleanup; those take an `accept`. Effort: M.

**I32. NARR001 and CMT001.** NARR001: comments that narrate the change instead of the code
("now", "previously", "no longer", "changed to", "as requested", a ticket story). CMT001:
commented-out code. Detection: comment spans; CMT001 parses the comment text with the file's
grammar. Prevents: change-log comments and dead code in comments, both typical of agent
output. FP: low to medium. Effort: S.

**I33. DOC008 doc restates the name.** A doc comment whose content words are a subset of the
item's identifier words plus stop words. Detection: the attached doc comment and the symbol
name. Prevents: clearing DOC001 with no information. FP: low; trivial getters are exempt by
shape. Effort: S.

**I34. NAME001 generic or derived names.** A symbol added by the change named `helper`,
`util`, `data`, `tmp`, `process`, `handle`, `do_it`, or an existing name plus a digit.
Detection: symbol names in the diff. Prevents: names that say nothing. FP: medium; Heuristic.
Effort: S.

**I35. SIG001 signature smells.** A public function with three or more positional parameters
of one primitive type, or a positional boolean. Detection: parsed signatures. Prevents:
call-site argument swaps and flag parameters. FP: low. Effort: S.

**I36. SPECIAL001 test-fitted branch.** Production code that compares against a literal which
occurs as an input literal in a test of the same change. Detection: literal sets of the diff
joined across test and non-test code. Prevents: special-casing the test input. FP: high for
small integers and common strings; restrict to distinctive literals. Effort: M. Low rank.

**I37. HOT001 hotspot weighting.** Files with high change frequency and high complexity get
the strict limits first. Detection: git history counts joined with I25. Prevents: spending
the false-positive budget on code nobody touches. FP: none (it only orders). Effort: S.

**I38. LAYER rule for crate direction.** Covers C21: a declared order of crate families
judged against cargo metadata and import edges. Detection: P. Effort: S.

### D. Change and process

**I39. DIFF001, DIFF002, DIFF003.** DIFF001: a change larger than its points allow is split.
DIFF002: hunks with no semantic effect after formatting (reordering, whitespace) outside a
refactor ticket. DIFF003: stray artifacts (new report files at the repository root, scratch
sources, backup files). Detection: numstat against ledger points; a parsed-tree comparison
per hunk; path patterns. Prevents: unreviewable changes and litter. FP: DIFF002 medium.
Effort: S to M.

**I40. TICKET002 every change belongs to a ticket.** A commit on the base without a ticket
trailer, or a changed file outside every ticket scope, is an Error. Detection: trailers and
leases. Prevents: work outside the gate (209 of 400 recent subjects have no ticket). FP: low
with a declared maintenance exemption. Effort: S.

**I41. DOC010 code names in docs resolve.** A path-shaped or `::`-shaped identifier in
backticks in a doc must resolve in the symbol graph or the file tree. Detection: markdown
inline code spans joined with the graph. Prevents: docs that describe code that does not
exist (the completeness audit found a dead knob and missing generators). FP: medium; restrict
to path-shaped tokens. Effort: M.

**I42. API001 public surface ratchet.** A change to the public surface of a crate must be
named in the ticket's changelog fragment. Detection: the symbol graph's public items at base
and head; the fragment text. Prevents: unannounced API growth and a fragment with no content.
FP: low. Effort: M.

**I43. REVIEW001 independent review bound to the tree.** Land needs a review event by an
identity other than the lease holder, carrying the digest of the tree it reviewed; the event
is void when the tree changes. A sampled share of landed tickets goes to the owner, and the
verdicts feed the precision ledger. Prevents: everything rules cannot judge, since a second
reader with the criteria as rubric is the semantic backstop. FP: none; cost is one more agent
run per ticket. Effort: M.

**I44. COMMIT001.** Commit subjects and trailers of the ticket branch follow the repository
rules (conventional form, length, ASCII, no forbidden trailer). Detection: commit metadata at
land. Effort: S.

### E. crunk

**I45. Bind scenes and components to shipped code.** COMP007 opens the mapped file and finds
the export; COMP008 reads the component's real props from the parsed TSX; a new rule compares
the element structure of a scene with the JSX of the component it maps to. Prevents: pristine
`design/` beside divergent application code. FP: medium for the structural comparison;
Heuristic. Effort: L.

**I46. Unread styling is required Unresolved.** Covers C26. Effort: S.

**I47. Presence rules judge content.** `:focus-visible` must set a visible outline, ring or
border change that differs from the unfocused rule; a reduced-motion block must override the
animated properties the sheet declares; `:active` must change something. Detection: the
existing CSS declaration facts. Prevents: `outline: none` as a focus style. FP: low.
Effort: S.

**I48. Render evidence verified.** STATE004 checks that the file exists and matches its
recorded hash; STATE005 is fed by the gallery or retired. Effort: S.

**I49. crunk exceptions on the shared mechanism.** Covers C25. Effort: S.

### F. Feedback and measurement

**I50. Edit-time check.** A PostToolUse hook runs the per-file rules on the edited file and
returns findings with an agent-facing message that names the anti-fixes ("do not split into
suffixed helpers", "do not add an exception"). Prevents: findings discovered only at the end,
when the cheap clearance is most tempting. Cost: the warm per-file path is designed for under
a second. Effort: S.

**I51. Gate escape corpus and evasion fixtures.** A corpus of changes that should not pass,
drawn from post-land fix commits, replayed against the gate on each release to give an escape
rate. Each rule page gains a "cheapest clearance" section and one `expect=fire` case per
known evasion. Rule admission adds a test: the cheapest clearance is the fix. Prevents: rules
that measure a proxy. Effort: M.

**I52. Nightly findings become tickets.** DUP005, mutation survivors and fuzz crashes are
filed automatically and block the release. Effort: S.

**I53. Per-ticket gate telemetry.** Findings introduced, check iterations, clearance kinds
(I04) and bypass uses (I07) per ticket, shown to the coordinator; tickets beyond a control
limit go to human review. Prevents: silent struggle through the gate. Effort: S.

**I54. Pre-land CI on the ticket commit.** The designed `[land] verify = "ci"` mode, or a
merge-queue equivalent, so both platforms judge the commit before it lands. Prevents: the
repeated first-Windows-run failures. Effort: M to L.

## 7. Ranking

Ranked by (how often an agent takes the path) times (damage when it does), divided by effort
and false-positive cost.

| Rank | Idea | Why here |
|---|---|---|
| 1 | I10 land runs affected tests | The largest hole; every other test rule assumes tests ran. |
| 2 | I01 and I02 base-tip gate, GATE001 | Without it every threshold is advisory to the party judged. |
| 3 | I11 evidence relevance (with C3) | The done guard is the contract; today it accepts anything. |
| 4 | I03 acknowledged exception growth (with C14, C15) | Closes the universal escape hatch. |
| 5 | I12 criteria integrity, I07 presence policy | Small, and they close the remaining self-service paths. |
| 6 | I15 pseudo-tested functions, I18 vacuous assertions (with C6, C7) | Makes "tested" mean something; cost stays diff-sized. |
| 7 | I17 patch coverage | Cheap, deterministic, complements I15. |
| 8 | I04 clearance audit | One mechanism that hardens every rule, present and future. |
| 9 | I27 reuse rules (with C12) | The most frequent defect found by the refactoring audit. |
| 10 | I24 COH001 inlined, I25 complexity ratchet (with C27) | Structural quality without the split dodge. |
| 11 | I05, I06 Unresolved and subject ratchets | Small; close the "less analysable passes" route. |
| 12 | I08 model loosening, I09 vet pins, I38 layers | Make grimble a constraint the agent cannot edit away. |
| 13 | I14 red before green, I20 test weakening, I21 snapshots | Bug-fix honesty. |
| 14 | I50 edit-time check, I53 telemetry | Shift the feedback earlier; see who struggles. |
| 15 | I29, I30, I31 stubs, panic sites, discarded errors | Cheap, high-precision code rules. |
| 16 | I45 to I49 crunk binding and content | Needed before crunk gates any real front end. |
| 17 | I43 independent review | The backstop for what no rule can judge. |
| 18 | I26, I28, I32 to I35, I40 to I42, I44 | Useful, lower leverage. |
| 19 | I13, I22, I23 traceability, error variants, round trips | Strong but with more author burden. |
| 20 | I16, I51, I52, I54 | Tiers and measurement; start after the land path is sound. |
| 21 | I36, I37, I39 | Speculative or ordering aids. |

## 8. Sequencing

1. Close the gate surface first (I10, I01, I02, I07, I12, I03). Until these land, tightening
   any rule mostly moves effort into the bypasses.
2. Make evidence and tests mean something (I11, I15, I17, I18, with C6 and C7).
3. Add the clearance audit and the ratchets (I04, I05, I06), which protect every later rule.
4. Then structural rules (I24, I25, I27, I29 to I31) and the grimble and crunk bindings.
5. Measurement throughout (I51, I53), so each later pass has an escape rate to move.

## 9. Open questions for later passes

- Which acknowledgement mechanism is strong enough? The presence check (terminal, no agent
  marker, listed email) stops a cooperative agent, not a determined one. Signed records or
  host-side branch protection are the real control; this pass did not design them.
- How much land time is acceptable? I10, I14 and I15 each add test runs.
- Should rules that judge tests (COH001 on tests, TESTQ) be a separate product pass with its
  own thresholds?
- Consumer repositories (Unity C#, TypeScript front ends) get a narrower gate than Rust:
  ERR002, the flow rules and the capability vocabulary are thinner there. This pass looked at
  this repository's configuration only.
- The websec pack, the UNITY family and the UX rules were not examined.

## 10. Sources

Cited from memory; not re-fetched in this pass.

- Goodhart's law: a measure that becomes a target stops measuring.
- Sadowski and others, "Tricorder: Building a Program Analysis Ecosystem" (ICSE 2015), and
  "Lessons from Building Static Analysis Tools at Google" (CACM 2018): show findings at
  change time, on the changed lines, and keep the effective false-positive rate low.
- Distefano and others, "Scaling Static Analyses at Facebook" (CACM 2019): diff-time
  deployment and "only new issues".
- Petrovic and Ivankovic, "State of Mutation Testing at Google" (ICSE SEIP 2018): mutants on
  changed lines only, surfaced in review.
- Niedermayr, Juergens and Wagner, "Will my tests tell me if I break this code?" (2016), and
  Vera-Perez and others, "A comprehensive study of pseudo-tested methods" (EMSE 2019):
  extreme mutation and pseudo-tested methods.
- Inozemtseva and Holmes, "Coverage is not strongly correlated with test suite effectiveness"
  (ICSE 2014).
- Delplanque and others, "Rotten Green Tests" (ICSE 2019).
- van Deursen and others, "Refactoring Test Code" (2001): test smells.
- Campbell, "Cognitive Complexity" (SonarSource, 2018).
- Ford, Parsons and Kua, "Building Evolutionary Architectures": architecture fitness
  functions.
- Tornhill, "Your Code as a Crime Scene": hotspots from change frequency and complexity.
- Meyer, "Applying Design by Contract" (IEEE Computer, 1992).
- Bieman and Ott (1994) on slice-based cohesion, already the basis of COH001.

## IDEA INDEX

Changes to current rules:

- C1 land runs the reach-selected tests on the merged tree
- C2 gate inputs read from the base tip; GATE001 wired into check and land
- C3 command evidence must execute tests; file evidence limited; evidence re-verified at land
- C4 criteria cannot be weakened by the lease holder after start
- C5 bypass flags and verbs take a presence check
- C6 TESTQ001 stops counting todo, unimplemented, panic and production validate-style names
- C7 COV001 needs an assertion that depends on the call; frob:tests is a claim, not a cover
- C8 COH001 judged with single-caller helpers inlined; remedy reworded; tests separated
- C9 COH002 callee_trivial replaced by body inference and qualified paths
- C10 COH004 promoted or deleted
- C11 LARGE001 lower default, file-size sibling, growth ratchet
- C12 DUP004 own small minimum and two occurrences; DUP005 into the ledger; shape-keyed baseline
- C13 ERR002 and ERR003 widened beyond one Rust spelling
- C14 EXC017 reads built-in parser maps; EXC008, 011, 012, 013 built
- C15 heuristic waivers checked as human-only, not printed
- C16 BASE001 treats an unattested new table as growth
- C17 SCOPE001 self-widen recorded, bounded, second identity above a limit
- C18 REL003, DOC001, PM005 gain content checks or are labelled presence-only
- C19 CAP001 unknown-vocabulary crates are Unresolved; CAP005 ledger on by default
- C20 PLAN005, PLAN006, SYS010, SYS011 evidence must exist, run, pass and reach
- C21 SYS013 flows directed; crate-family direction judged in grimble
- C22 VET allowlist read from base; missing snapshots Unresolved
- C23 crunk CRAFT001, 005, 010 judge declarations, not presence
- C24 crunk COMP007, COMP008, STATE004, STATE005 read real files
- C25 crunk waivers use the shared reason checker and are counted; decisions and lint off gated
- C26 crunk unread styling sources are required Unresolved
- C27 NEAT002, NEAT003, NEAT004, NEAT037 registered
- C28 frob-suggest hook cleaned of v1 rules
- C29 frob dismiss is human only
- C30 per-rule Unresolved counts reported against the base

New rules and mechanisms:

- I01 judge every ticket with the base tip's gate
- I02 GATE001 widened: generated monotone-direction table over every gate knob and file
- I03 EXC018 exception and suppression growth needs an acknowledgement ledger
- I04 CLEAR001 finding-clearance audit (fix, suppress, config, move, obscure)
- I05 UNRES001 Unresolved ratchet on changed files
- I06 MEAS001 subject-count ratchet and test-path laundering check
- I07 one presence policy for every bypass, counted per ticket
- I08 MODEL001 grimble model loosening needs acknowledgement
- I09 vet pins read from the base
- I10 land stage: affected tests on the merged tree
- I11 EVID001 evidence must run a test that reaches the diff
- I12 CRIT001 criteria integrity
- I13 TRACE001 criterion-to-test binding directive
- I14 TDD001 red on base, green on head for bug tickets
- I15 PSEUDO001 pseudo-tested function (extreme mutation on changed functions)
- I16 MUT001 diff-scoped mutation testing as a nightly tier
- I17 COV010 patch coverage of changed lines
- I18 TESTQ004 vacuous assertion (independent of the subject under test)
- I19 TESTQ005 assertion never executed (rotten green test)
- I20 TESTQ006 test weakening ratchet
- I21 SNAP001 snapshot change acknowledgement
- I22 ERRCOV001 untested error variant
- I23 PROP001 inverse pair without a round-trip test
- I24 SPLIT001 mechanical single-caller extraction
- I25 CPLX001 cognitive complexity and nesting ratchet per changed unit
- I26 LARGE002 file size and growth ratchet
- I27 REUSE001 new unit clones an existing one; REUSE002 same name as a shared facility; REUSE003 declared facilities
- I28 DEAD002 test-only production code and unused new public symbols
- I29 STUB001 placeholder bodies, stub macros, placeholder comments
- I30 PANIC001 panic-site ratchet through bound clippy restriction lints
- I31 ERR004 result discarded by ok, default or if-let; ERR005 error context dropped
- I32 NARR001 narrative comments; CMT001 commented-out code
- I33 DOC008 doc comment restates the name
- I34 NAME001 generic or derived names
- I35 SIG001 same-primitive positional parameters and boolean flags
- I36 SPECIAL001 production branch on a test input literal
- I37 HOT001 hotspot-weighted thresholds
- I38 crate-family direction rule
- I39 DIFF001 size against points; DIFF002 no-op churn; DIFF003 stray artifacts
- I40 TICKET002 every commit and changed file belongs to a ticket
- I41 DOC010 code names in docs resolve
- I42 API001 public surface change named in the changelog fragment
- I43 REVIEW001 independent review bound to the tree digest, with sampled human audit
- I44 COMMIT001 commit subject and trailer rules at land
- I45 crunk scene and component binding to shipped code
- I46 crunk unread styling is required Unresolved
- I47 crunk presence rules judge declaration content
- I48 crunk render evidence verified
- I49 crunk exceptions on the shared mechanism
- I50 edit-time per-file check hook with anti-fix messages
- I51 gate escape corpus, evasion fixtures, clearance-monotonicity admission test
- I52 nightly findings filed as blocking tickets
- I53 per-ticket gate telemetry and control limits
- I54 pre-land CI on the ticket commit
