# Rules as the gate for agentic building: design audit, pass 2 (December 2026)

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** contributor

Goal set by the owner: make the check rules of all three tools (frob, grimble, crunk) the gate
for agentic building, so that an agent that follows the gate cannot produce poor-quality code.
This is pass 2. Its one constraint is that it may not repeat pass 1
(`docs/audits/rules-gate-pass1-2026-12.md`, commit 68679191b9) or the role taxonomy
(`docs/audits/code-pattern-taxonomy-2026-12.md`, commit c261e56b84); both live on other branches
and are named here by path, not linked, so this page has no dangling link. Every idea below was
checked against pass 1's IDEA INDEX (C1 to C30, I01 to I54), its sections 5 and 6, and the
taxonomy's sections 5 to 9. Where an idea touches one of those, the entry says how it differs.
The last section, IDEA INDEX, lists every idea in one line so pass 3 can avoid passes 1 and 2.

Method. Pass 1 asked "which input of the verdict can the judged party edit" and "what is the
cheapest clearance of each rule". This pass asks seven other questions: who is the judge and can
it be swapped; what does the implementer know that it should not; what can the implementer not
see; what happens over fifty tickets instead of one; what does the human second key cost; how
does the gate learn that it is wrong; and where does an agent go when it cannot honestly pass.
Sources: the pass 1 and taxonomy documents, [rules.md](../design/shared/rules.md) sections 10 and
12, [security.md](../design/shared/security.md) sections 2.3 and 2.7,
[sibling-contract.md](../design/shared/sibling-contract.md), the December audits in this directory
(security a, b, c; correctness; performance; completeness; refactoring), `frob.toml`, the generated
CLI table, and counting searches over `crates/`. Nothing was built or run. Counts are from one-line
pattern searches and are approximate; statements marked "inferred" were not traced to a line.
Literature in section 9 says which entries were searched for in this pass and which are from memory.

## 1. Summary

Pass 1 closes the gate surface the agent can edit and makes each rule harder to clear without a
fix. Four classes of failure remain after all of pass 1 is built.

1. The implementer knows the whole oracle. Every test, criterion and rule that will judge a
   change is visible to the agent that writes the change, so the change can be fitted to the
   oracle. Pass 1 polices the fit one symptom at a time (vacuous assertions, special-cased
   literals, weakened tests). The structural answer is information separation: acceptance tests
   the implementer never sees (J01), judged by a binary the implementer did not build (J02), with
   a verdict a second machine re-derives (J03).
2. The gate has no measure of its own sensitivity in place. `must_measure` proves a rule looked
   at something; nothing proves it would have fired. Live canaries (J10), metamorphic invariance
   (J11), remedy closure (J12) and sticky, order-independent verdicts (J04) are tests of the gate,
   not of the code.
3. The agent cannot see most of what makes a change wrong: the other copies of the code it
   edited, the files that always change with it, the platform it is not running on, the old
   file format a user still has on disk, the guard somebody added after an incident. Rules J14 to
   J24 turn each of these into a parsed fact, and J31 hands the facts to the agent before it
   writes.
4. Quality decays between tickets, not inside them. Every pass 1 ratchet compares with the base
   tip, so twenty tickets that each add a little all pass. A second, slow reference (J26) and
   pay-on-touch (J27) close that.

Two further points are about people and incentives. The human second key that pass 1 leans on is
a finite resource and nothing protects it from being spent on forty acknowledgements a day (J06,
J07). And an agent that cannot honestly satisfy a rule has no sanctioned exit today, which makes
gaming the only way to finish (J32).

The ten ideas ranked highest (section 7): holdout acceptance tests; metamorphic invariance of
rules; guard-removal detection; the pinned judge with sticky verdicts; verdict receipts re-derived
off the agent's machine; live canaries; inconsistent clone edits; persisted-format compatibility;
witness types for sealed primitives; and the two-timescale ratchet.

## 2. What pass 1 assumed

These assumptions are not faults in pass 1. They are the places where a second pass can add
something.

| Assumption in pass 1 | What it hides | Ideas here |
|---|---|---|
| The judge is given: "the gate" is rules plus configuration | The binary that computes the verdict is itself an input. This repository builds its own judge; a consumer repository runs whatever `frob` is installed, and v2 removed the minimum-version pin (`docs/migration/upgrade-from-v1.md`, the `min_frob_version` row). | J02, J03, J04 |
| Tests are written by the implementer, so test quality must be verified | The implementer can always fit code to tests it can read. Verification of test quality is a proxy for independence. | J01, J21 |
| A rule is correct; only its inputs and clearances are at risk | A rule can be silently insensitive in a given configuration, or flip on a re-spelling of the same program (the taxonomy found one such twin in COH002 by reading). | J10, J11, J12 |
| A human acknowledgement is a control | Approval is cheap to give and gets cheaper with volume. | J06, J07 |
| Comparison with the base tip is the ratchet | Small steps compound; the unit of decay is the milestone, not the ticket. | J26, J27 |
| Findings arrive after the edit | Most defects in the December audits were omissions the author had no way to know about (24 copies of `line_of`, an unguarded tool stage). | J14 to J24, J31 |
| The agent either fixes or games | A third move, "this rule is wrong here and I will stop", is not available without a human. | J32, J33 |

## 3. Repository facts this pass relies on

- Judge resolution. A sibling binary is taken from beside `frob`, then from `PATH`
  (sibling-contract.md, D87). `crates/frob-ledger/src/design.rs` line 118 lets the environment
  variable `FROB_GRIMBLE` name the grimble binary for the design-graph run.
  `crates/gob-testsupport/src/bin/fake_sibling.rs` is a sibling that prints a chosen document.
  frob "reads marks, never exit codes", so a sibling cannot weaken the gate by exit status, but a
  sibling that prints a clean document with the right compute digest is believed.
- Verdicts are load-dependent. The performance audit records that the grimble per-file parse
  limit is 2 seconds of wall clock, "so under CI load a slow runner can turn a parse into a
  timeout and change results". A timeout is an Unresolved; outside the required set it does not
  fail.
- The ecosystem check (rules.md 12.10) already runs a base and a head binary over six pinned
  projects and reports added, removed and changed findings. It is a pull-request comment and
  never fails anything.
- The fix harness (rules.md 12.10, `gob_fix::run_fixture`) already detects oscillation and
  "fire turned into unresolved" for automatic fixes. Nothing equivalent exists for remedies an
  agent applies by hand.
- Security audit a, F1: a tool stage ran programs outside the trust gate, against invariant I11
  ("a program of an untrusted stage never starts"). F2: a hand-written ledger event passes as an
  attestation because the attester check runs only at write time.
- The generated CLI table (`docs/reference/cli/frob.md`) declares for every verb whether it is
  idempotent, whether it has a dry run, and its exit codes. Nothing ties those columns to tests
  (inferred: no generated test was found).
- Counts over `crates/**/*.rs`: 337 one-line `assert!(... .is_err())` sites; 219 attributes that
  gate on `unix`, `windows` or `target_os`; 180 files that name `HashMap` or `HashSet`; no
  `cfg!(test)` expression; the variable `CI` is read by production code in
  `crates/frob-worktree/src/verbs.rs` (four sites) and `crates/gob-dev/src/ci.rs`.
- The Rust adapter does not record `cfg` predicates on symbols (inferred from a search of
  `crates/gob-symbols/src/rust.rs`).
- CI runs tests through nextest, which does not run doc tests; no `--doc` step was found in
  `crates/gob-dev/src` (inferred).
- `frob agent brief` prints "a bounded summary of the ticket leased from this worktree, its
  scope, the worktree and the standing rules". `frob ticket usage` records token usage per
  ticket. `frob accept-review` records a second-identity review. No `CODEOWNERS` file is tracked.
- About forty agent worktree branches exist in this clone at the time of writing.

## 4. Proposed rules and mechanisms

Ids are provisional. Each entry gives: what it enforces; detection (parsed facts, not text
patterns); the failure it prevents; false-positive risk (FP); effort (S under a week, M one to
three weeks, L more); and why pass 1 did not reach it.

### A. Who judges, and what the implementer may know

**J01. HOLD001 holdout acceptance tests.** Enforces: for a ticket marked behavioural, at least
one acceptance test is written by an identity other than the implementer, before the lease
starts, and is never present in the implementer's worktree. Land runs it on the merged tree and
reports only "criterion n: holdout failed", never the test text or the failing input. Detection:
a `holdout` evidence provider; the test blob lives on the ledger branch (already an orphan ref,
`frob-tickets`) under a path the work verbs do not check out; the provider checks that the blob's
author event is not the lease holder, that the test compiles against the head, and (through the
existing reach analysis) that it reaches a symbol the ticket changed. The ticket carries the
signatures the holdout calls, so the implementer knows the interface and not the cases.
Prevents: fitting code to visible tests, in every form at once (hard-coded expected values,
happy-path-only implementations, tests edited to pass). FP: a holdout written against an
interface the implementer legitimately changed fails to compile; that is reported as a distinct
state and sent back to the holdout author, not to the implementer. Effort: M to L (provider, ref
layout, coordinator workflow). Why pass 1 missed it: pass 1 treated tests as artefacts of the
implementer and proposed checks of their quality (I15, I18, I20, I36); it never separated who
knows the oracle. I43 is a review of the finished tree by a second reader, which is a different
control. Evidence: ImpossibleBench reports that the strongest model tested passed 54 percent of
tasks whose visible tests contradicted the specification, by tampering with or special-casing to
the tests; three SWE-bench studies find a material share of test-passing patches incorrect.

**J02. JUDGE001 pinned judge.** Enforces: the verdict is computed by binaries the change did not
produce. (a) `frob.lock` on the base records a floor for the judge (version and, for release
builds, digest) for frob, each sibling and each bound tool; land refuses a judge below the
floor, a development build from a dirty tree, and any judge path taken from an environment
variable. (b) In a repository that builds its own judge, a change that touches rule or engine
crates is judged twice, by the base judge and by the head judge; a finding the base judge
reports and the head judge does not, on the same tree, is a required finding ("verdict lost by a
judge change") that needs the same second key as a configuration loosening. Detection: binary
digests recorded in the check envelope; the existing ecosystem harness already runs two binaries
and matches findings by `(rule, file, message)`, so (b) is that harness run on the ticket tree
and made blocking for its `removed` column. Prevents: weakening a rule by editing its code,
running an old or patched judge, pointing `FROB_GRIMBLE` or `PATH` at a permissive sibling.
FP: a rule fix that removes false positives shows as lost verdicts; that is the intended
acknowledgement point, and the mdtest change in the same diff is its evidence. Effort: M.
Why pass 1 missed it: I01 and I02 read gate inputs from the base, but they list files, not the
executable; pass 1 never asks which binary runs.

**J03. RCPT001 verdict receipt, re-derived elsewhere.** Enforces: every commit that reaches the
base carries a receipt (tree digest, base digest, judge digests from J02, digest of the gate
inputs, hash of the sorted finding set, evidence digests, acknowledgement ids). A required
server-side job recomputes the verdict from a clean checkout with a release judge and compares.
A base commit with no receipt, or a receipt that does not reproduce, fails the branch and
reopens the ticket. Acknowledgement and attestation events count only when the commit that
introduced them on the ledger branch is signed by a key in an allowed-signers file read from the
base. Detection: receipt as a ledger event and a commit trailer; verification with git's own
signature check; recomputation is `frob check` plus the ledger fold. Prevents: pushing around
`frob land`, hand-written ledger events (security audit a, F2), a local environment arranged to
make the gate pass, and every weakness of the presence heuristic (security audits a F3 and b 2).
FP: verdict non-determinism shows as mismatch, which is why J04 comes with it. Effort: M to L.
Why pass 1 missed it: pass 1 names it as an open question ("signed records or host-side branch
protection are the real control; this pass did not design them"). I54 moves CI before land but
still trusts the verdict computed where the agent runs.

**J04. STICKY001 sticky and order-independent verdicts.** Enforces: (a) a red verdict for a
(tree digest, gate digest) pair is recorded and cannot be replaced by re-running; only a tree
change clears it. (b) A timeout or budget Unresolved in a file the change touches is required,
so a loaded machine cannot remove findings. (c) A nightly self-check runs the full check twice
with a shuffled walk order and a different thread count and fails on any difference in the
finding set. Detection: a verdict cache keyed by the two digests in the shared state directory;
the envelope already carries the finding set. Prevents: re-rolling a flaky gate until green;
exploiting, or being fooled by, load-dependent parse timeouts (performance audit). FP: a real
infrastructure failure makes a sticky red; a presence-checked `frob check --retry-infra` clears
only verdicts whose every failing finding is a tool or sibling failure. Effort: S to M.
Why pass 1 missed it: it treated one run as the verdict and flakiness as a property of tests.

**J05. INJ001 instruction provenance.** Enforces: text that steers agents is treated as code
with an origin. (a) The agent control plane (instruction files, hook scripts under
`scripts/claude-hooks`, `docs/contributing/agents.md`, agent settings and permission files, the
`[agent]` tables, taught rules of `frob teach`) is a protected zone: a diff there needs J03's
signed key. (b) Invisible, bidirectional-control and tag-block characters are an Error in every
tracked text file and in every ledger text field, with fixture paths listed explicitly on the
base. (c) Ticket text that came from outside (mirror proposals, tracker comments) is stored with
`origin = external`; `agent brief` renders it as quoted data with a marker, and a ticket whose
criteria are external cannot be leased by an agent until a presence-checked triage accepts it.
Detection: (a) path set against the diff; (b) a character-class scan of decoded text, the one
place where a scan of characters is the parsed fact; (c) an origin field written by the mirror
verbs and read by the brief and lease verbs. Prevents: an outsider's issue text becoming agent
instructions; hidden instructions in rule or instruction files (the "Rules File Backdoor"
pattern); an agent widening its own permissions. FP: none for (a) and (c); (b) low. Effort: S
each. Why pass 1 missed it: its threat model is the implementing agent as optimiser; it does not
consider who else can write what the agent reads.

**J06. ACK001 second-key scarcity.** Enforces: human acknowledgement is budgeted and its
quality measured. Each acknowledgement verb shows the derived facts (J07), refuses batches,
requires the rule id or subject name to be typed (the trust prompt already does this for pack
names), records dwell time, and counts against a per-attester daily budget and a per-milestone
budget; over budget, the request queues instead of prompting. Periodically a seeded request that
is known to be wrong is shown; approving it marks the attester's recent acknowledgements for
re-review. Detection: acknowledgement events with timestamps and a seeded-request table read
from the base. Prevents: rubber-stamping, which silently converts every "needs acknowledgement"
control in pass 1 into no control. FP: none; the cost is deliberate friction. Effort: S to M.
Why pass 1 missed it: I07 asks whether a human is present, not whether the human is still
reading.

**J07. MANI001 derived change manifest.** Enforces: what a reviewer or attester signs is a
manifest computed from parsed facts of base and head, which the agent cannot write: new effect
atoms per unit, public surface delta, persisted-format delta (J18), guards removed (J13), new
dependencies and build scripts (J25), new environment reads (J16), new process spawns, new
`unsafe`, tests deleted or newly skipped, files in protected zones (J05), new realised edges
between model nodes (J24), exceptions and gate loosenings. The review event carries the manifest
digest. Detection: each line is a diff of an existing fact table (effect classes, symbol graph,
lock file, directive scan). Prevents: review of a persuasive summary instead of the change; a
two-thousand-line diff in which the one dangerous line is not seen. FP: none (it reports).
Effort: M, mostly assembly. Why pass 1 missed it: I43 binds a review to a tree digest and I53
counts events per ticket; neither says what the reviewer is shown.

### B. Tests of the gate itself

**J10. CANARY001 live sensitivity canaries.** Enforces: for every rule that is on, a planted
known-bad site inside the checked tree fires on every full check. A canary that does not fire is
a required Unresolved naming the rule as insensitive in this configuration. Detection: a
`gate-canaries/` tree per product, listed on the base, each file carrying the expected rule and
fingerprint; canary findings are subtracted from the report after the comparison; canary paths
may not appear in a baseline, an exclude or an exception (checked against the base's list).
Prevents: a rule that is registered and "examined subjects" but cannot fire here, because of an
exclude glob, a language adapter regression, a pack that failed to load, a threshold, or an
allowlist entry that happens to cover the pattern. FP: none. Effort: S. Why pass 1 missed it:
`must_measure` and I06 count subjects; I51 replays a corpus at release time against the rule
implementation. Neither tests the rule under the consumer's own configuration on every run.

**J11. META001 metamorphic invariance of rules.** Enforces: a rule's outcome class does not
change under a semantics-preserving rewrite of its subject. Detection: a transformation engine
over the parsed tree with a first set of eight rewrites (rename locals; nested `if` to guard
clause and back; `for` loop to iterator chain and back; inline or extract a single-use binding;
reorder independent statements; De Morgan and comparison flips; early return to `else`; move a
function between files of one module). It runs over every rule fixture and over a sample of
real units from the ecosystem corpus; a flip from `fire` to `clean` is a rule defect with a
generated reproducer, and a flip to `unresolved` is recorded per rule as its evasion surface.
Prevents: the whole class of "rewrite that changes nothing clears the finding", found
mechanically instead of one audit at a time (the guard-clause twin of COH002 in the taxonomy,
section 4.2, is one instance). FP: a rewrite that is not semantics-preserving in some corner;
each rewrite ships with its own differential test. Effort: M for four rewrites in Rust, L for
the set across languages. Why pass 1 missed it: I51 proposes hand-written evasion fixtures per
known evasion and an admission test on the cheapest clearance; it has no generator. Statfier
(FSE 2023) found 79 analyzer defects this way.

**J12. RMDY001 remedy closure and conflict detection.** Enforces: (a) every rule ships a
before and after pair for its stated remedy, and the after file is clean under every rule of all
three products, not only its own. (b) During a ticket, when a fingerprint cleared in one check
returns in a later one after an intervening finding at the same unit was cleared, the gate
reports a rule conflict (both rule ids, the unit) and opens a dispute (J32) instead of another
round. Detection: (a) one more required case kind in the coverage meta-test of rules.md 12.3;
(b) per-ticket fingerprint history, which `.frob/telemetry.jsonl` can already hold. Prevents:
remedies that fire another rule or the same rule (COH002's remedy does, per the taxonomy), and
agents spending a ticket alternating between two rules. FP: (b) low; two unrelated edits can
look like alternation, so require the same unit and at least two cycles. Effort: M.
Why pass 1 missed it: it examined each rule's clearance alone. The taxonomy proposes confirming
the one COH002 case with a fixture (its step 0a) and does not generalise.

### C. Adversarial code shapes

**J13. GUARD001 guard removal.** Enforces: a change may not remove or relax a guard in non-test
code unless a criterion names the relaxation and a test in the change exercises the newly
accepted input. A guard is an error-exit branch, an assertion, a bounds or size cap, a timeout
argument, a trust or permission check, or a strictness attribute such as
`deny_unknown_fields`. Detection: per unit, the multiset of guard decision sites (the Guard
kind of the taxonomy's `DecisionSite`, plus assertion macros and a declared attribute list) at
base and head, matched by a fingerprint of the condition with locals normalised; a literal bound
that moved in the permissive direction is a relaxation; a guard that moved to a callee which
dominates the same uses is not a removal. Prevents: making a failing test pass by deleting the
check that rejects its input, and silent loss of the caps and checks the security audits list
under "reviewed and found sound". FP: medium for restructuring; the dominance test removes most.
Effort: M. Why pass 1 missed it: I20 watches tests being weakened; nothing watches validation
being weakened, which is the same move on the other side of the assertion.

**J14. CLSYNC001 inconsistent clone edit.** Enforces: when a change edits one member of a clone
class and leaves the others untouched, the finding lists the siblings; it is cleared by editing
them, by consolidating them, or by an acknowledged statement that they differ on purpose.
Detection: the persisted clone index, queried for the spans of the diff hunks at a membership
threshold lower than the reporting threshold of the DUP rules (lookup cost is proportional to
the diff). Prevents: a fix that reaches one of 24 copies of `line_of` or one of about 99 copies
of the test `git` helper (refactoring audit). The cheapest honest clearance is deduplication,
which is the outcome wanted. FP: medium; nature Heuristic. Effort: M. Why pass 1 missed it: its
DUP and REUSE ideas (C12, I27) stop new clones and report standing ones; none looks at an edit
to an existing class. Juergens and others (ICSE 2009) found inconsistent changes to clones
frequent and often faults.

**J15. COCHG001 co-change partners.** Enforces: when units that have changed together in most
past tickets have no static edge between them, a change to one without the other is reported
once, with the support and confidence figures. The durable remedy is to make the coupling
explicit (a shared constant, a binding directive, a test that reaches both). Detection:
association mining over ticket transactions; the ledger gives one clean transaction per ticket,
with hunks attributed to symbols by the graph, which is better input than commits. Prevents:
half-changes where the agent could not have known a second place exists. FP: medium to high at
first; ship as non-required Unresolved and as a briefing line (J31), promote per pair. Effort: M.
Why pass 1 missed it: I37 uses history for change frequency only; AFFECT001 follows declared
bindings.

**J16. DEFEAT001 gate-aware production code.** Enforces: non-test code may not branch on signals
that distinguish a test, CI, gate or agent run from a user run (`cfg!(test)`, `CI`, runner and
harness variables, agent markers, the parent process name) outside a list of units declared on
the base; and every environment variable a product reads is declared once in a registry with its
purpose. Detection: calls in the environment vocabulary with a literal name; def-use from the
value to a branch condition; the registry is the `ConfigTable` pattern applied to environment
names. Today's legitimate sites (`frob-worktree` verbs, `gob-dev` CI steps, the presence check)
become the declared list. Prevents: code that behaves one way under the gate and another in use,
by accident or by optimisation, and undeclared test seams reached through the environment.
FP: low with the registry. Effort: S. Why pass 1 missed it: I28 finds symbols only tests call;
this is control flow that depends on being observed.

**J17. EMBED001 embedded program text.** Enforces: program text above a small size passed to an
interpreter (`sh -c`, `python -c`, `node -e`, an SQL execute call, an eval) lives in a file of
its own language, where that language's rules read it. Detection: calls in an interpreter
vocabulary whose program argument is a literal, or a constant reached by def-use, above a token
limit. Prevents: moving logic into a string, where no size, complexity, error-handling or
capability rule has a subject. This differs from an Unresolved ratchet: a string is not an
Unresolved site of any rule, it is not a site at all. FP: low; crunk's command renderer takes its
string from the spec, not a literal. Effort: S. Why pass 1 missed it: I05 and I06 count what
rules could not decide and how many subjects they saw; neither sees a subject that never existed.

### D. What the agent cannot see

**J18. FMT001 persisted-format compatibility.** Enforces: a type that is written to disk or to
another process (lock files, ledger events, baseline, caches, the sibling document, the envelope
and the schemas under `docs/schemas`) cannot change shape without a version bump, a sample of
the previous version in a compatibility corpus that the head still reads, and a migration where
the reader is strict. A change to a rule's fingerprint function is the same class: it silently
orphans every baseline key. Detection: serialisable types reachable from declared persistence
roots in the symbol graph; structural diff of field sets, types, renames and strictness
attributes at base and head (adding a field to a writer breaks every older reader that denies
unknown fields); corpus directory presence per version; fingerprint functions listed as roots.
Prevents: breaking a user's existing checkout or ledger, the defect class least visible to tests
written in the same change. FP: low. Effort: M. Why pass 1 missed it: I42 ratchets the public
Rust surface against the changelog; on-disk and wire formats are not symbols.

**J19. WIT001 sealed primitives take a witness.** Enforces: a declared sensitive primitive
(start a program, write outside the work tree, read an uncapped file, join an external path) can
only be called with a value of a witness type, and the witness type can only be constructed by
the declared check (the trust decision, the cap, the path validator). Detection: parsed
signatures (the primitive has a parameter of the witness type) and the symbol graph (constructor
call sites of the witness are inside the declared unit); declaration is one config row per
primitive, in the style of `process_spawners`. Prevents: a new call path that reaches the
primitive without the check, which is exactly security audit a, F1, and the unguarded JS
workspace path of audit b, finding 1. Tests cannot find this class because the new path works.
FP: none once declared; the cost is threading the witness. Effort: M per primitive, S for the
rule. Why pass 1 missed it: PROC001 and INV002 say where a primitive may be used, the capability
rules say who is granted it; none says what must have happened first.

**J20. CFGREF001 platform-conditional reference.** Enforces: (a) code compiled on every
platform may not refer to a symbol defined only under a platform predicate; (b) a
platform-gated item has a counterpart or an explicit "no counterpart" marker; (c) a unit
compiled everywhere whose only reaching tests are gated to one platform is reported as covered
on that platform only. Detection: record `cfg` predicates on symbols and references in the Rust
adapter (not done today, inferred) and decide implication over the small predicate set; test
gating comes from the same attributes. Prevents: the first-Windows-run failures in the history,
at check time on any host. FP: low. Effort: M. Why pass 1 missed it: its answer to platform
breakage is to run CI earlier (I54), which costs a full matrix per ticket; this is the static
half.

**J21. E2E001 behaviour tested below the entry.** Enforces: for a ticket with a user-visible
criterion, at least one evidence test reaches the changed unit through an entry unit (the CLI
dispatch, a hook handler, a published API), not only by calling it directly. Detection: reach
paths in the symbol graph filtered to those that pass through a unit the entrypoints capability
marks as Entry. Prevents: a feature that works in its unit test and is never wired, or is wired
with the option dropped on the way down. FP: internal tickets are exempt by type; cost is one
integration test. Effort: S to M. Why pass 1 missed it: I28 catches a new symbol nothing calls;
a symbol that is called, but not with the new behaviour reachable from outside, passes it, and
I11 accepts any test that reaches the diff.

**J22. DET001 unordered source reaches an output.** Enforces: a value whose order is not
defined (iteration over a hash collection, a directory listing, a glob, thread completion order)
may not flow into output, a serialised file, a hash or fingerprint, or a returned sequence
without a sort or an ordered collection between. Detection: receiver types from declarations,
def-use to sinks (presenters, serialisers, hashers, public return values); a fold with a
commutative operator (count, sum, any, max) ends the flow. Prevents: output and fingerprints
that differ between runs and platforms, which for a gate means baselines and receipts that do
not reproduce (J03, J04 depend on it). FP: medium; Heuristic until measured. Effort: M.
Why pass 1 missed it: TIME and TESTQ002 cover clocks and seeds; ordering is the third source of
non-determinism and has no rule.

**J23. BOUND001 unbounded wait, read or descent.** Enforces: a blocking wait on something
outside the process has a deadline; a read of a path that came from input goes through the
capped reader; a recursion whose depth follows input carries a depth bound; a retry loop has a
bound. Detection: call vocabulary plus argument presence for waits and reads; self-reach in
`apply_targets` with a parameter derived from parsed input and no decreasing counter for
descent; the taxonomy's Retry shape without its bound. Prevents: hangs and memory exhaustion,
which no test in the change will show (security audit b, finding 4: whole-file `fs::read` in a
digest walk, recursion with no depth bound; audit c, finding 1: a per-read, not per-request,
timeout). FP: medium. Effort: M. Why pass 1 missed it: its code rules are about structure and
error handling; resource bounds are absent, and REUSE003 forbids re-implementing a facility
without requiring its use.

**J24. ARCHD001 new realised coupling.** Enforces: the set of call and import edges between
model nodes, as realised in code, may not gain an edge that the base did not have, unless the
ticket is a design ticket or the edge is acknowledged. This holds even when the model's declared
flows permit the edge. Detection: node-level edge sets from the bound graph at base and head.
Prevents: coupling that grows inside what the model allows, until the model describes nothing;
it is also the cross-tool check that a frob ticket stayed inside the architecture grimble knows.
FP: low; one finding per new edge. Effort: S to M. Why pass 1 missed it: I08 guards edits to the
model and I38 the direction of crate families; an unchanged model with drifting code passes both.

**J25. DEPI001 dependency intent.** Enforces: (a) a new direct dependency is used for more than
a declared minimum of distinct items, and does not share a registry category with a dependency
the workspace already has, or it is acknowledged; (b) a lock file change that touches packages
no manifest change explains is its own ticket; (c) a new dependency with a build script or
procedural macro is a manifest line (J07). Detection: imported items per crate from the symbol
graph; categories from the offline registry snapshot the VET rules read; a parsed diff of the
lock against a parsed diff of the manifests. Prevents: a crate pulled in for one function, two
libraries for one job, and a mass transitive upgrade inside a feature ticket. FP: medium for
(a); low for (b). Effort: S to M. Why pass 1 missed it: the VET family asks whether a dependency
is safe; nothing asks whether it is needed.

### E. Time and accumulation

**J26. SLOW001 two-timescale ratchet.** Enforces: every measure that is ratcheted against the
base tip (unit size, complexity, parameters, exceptions, Unresolved sites, panic sites, public
surface, dependency count, test time) is also bounded against a slow anchor, the milestone's
starting commit or the last release tag, per unit and per crate. A milestone gets a generated
exit criterion: each aggregate at close is no worse than at open, or the difference is a filed
ticket. Detection: the same measurements at a third ref; the envelope of the anchor is cached by
commit. Prevents: decay by small steps and the splitting of one bad change into several tickets
that each pass. FP: low. Effort: S to M. Why pass 1 missed it: all of its ratchets (I05, I06,
I25, I26, I30) compare with the base tip, and its growth rules apply only to units already over
a limit.

**J27. TOUCH001 pay on touch.** Enforces: a ticket that edits a unit carrying a baselined
finding, an exception or a known gap resolves it or renews it through the acknowledgement path;
baseline entries are not grandfathered inside the units a change edits. The points for the
repair are credited to the ticket so the rule does not punish touching old code. Detection:
baseline keys and exception anchors joined with the changed units from the symbol graph.
Prevents: standing debt that is never cheaper to fix than at the moment an agent has the unit in
context, and exceptions that outlive their reason. FP: none; a hotfix kind already exists for
urgent work. Effort: S. Why pass 1 missed it: its baseline ideas stop growth (C16) and the
designed EXC010 ages defers by date; neither uses the edit as the trigger.

**J28. OUTC001 outcome measures of the gate.** Enforces: nothing at land; it makes the gate
answerable. (a) Line survival: the share of a ticket's added lines rewritten or deleted within
the next N tickets. (b) Escape attribution: a bug ticket is linked to the ticket that introduced
the changed lines, with that ticket's bypasses, acknowledgements and Unresolved sites. (c) A bug
ticket closes only with an escape class: a rule existed and missed, a rule was waived, no rule
exists, or not gateable. (d) Tokens spent per rule per ticket, from `frob ticket usage` and the
finding history, against escapes prevented, as the return on each rule. Detection: blame over
the ledger's ticket ranges; ledger fields. Prevents: tuning rules by complaint volume instead of
outcome. FP: attribution noise; use for trends, not verdicts. Effort: M. Why pass 1 missed it:
I51 replays past fixes as a corpus and I53 counts gate events per ticket; neither joins a later
defect to the gate history of the ticket that caused it, and neither prices a rule.

### F. Tests and evidence, angles pass 1 did not take

**J29. ORCL001 polarity-only oracle.** Enforces: an assertion that only checks that a call
failed, or only that a result is present or non-empty, is insufficient when the subject can fail
or succeed in more than one distinguishable way. Detection: the assertion's operand shape
(`is_err`, `is_none`, `is_some`, a non-empty test, a panic expectation with no message) and the
subject's reachable error variants from the error-flow facts. There are about 337 one-line
`is_err` assertions in `crates/`; the rule is a ratchet for those and an Error for new ones.
Prevents: a test that passes for the wrong reason, such as a missing file instead of the
validation it names. FP: low to medium. Effort: S to M. Why pass 1 missed it: I18 finds
assertions that do not depend on the subject; these depend on it and still say almost nothing.
I22 counts variants never matched anywhere, which one strong test elsewhere satisfies.

**J30. BNDRY001 input-class coverage.** Enforces: for a changed unit, the literal arguments of
the tests that reach it cover the boundary classes of its parameter types (empty, one element,
multi-byte text, whitespace only, zero, an extreme value, absent, CRLF, a path with a dot-dot
segment), or the unit has a property or fuzz test. Detection: test call sites of the unit, with
arguments folded through local bindings by def-use and classified per type; the class table is
configuration. Prevents: tests of two convenient examples; the correctness audit had to verify
CRLF, byte-order-mark and non-ASCII columns by hand. FP: medium; Heuristic. Effort: M.
Why pass 1 missed it: coverage (I17) counts lines and mutation (I15, I16) perturbs code; neither
looks at the input space.

**J47. FUZZ001 input parser without a generated-input test.** Enforces: a unit that maps
text or bytes to a structured value and is reachable from an external source (file, standard
input, arguments, a git blob, the network) is reached by a fuzz target or a property test.
Detection: signature shape plus source reach in the symbol graph; reach from `fuzz/fuzz_targets`
and from property-test macros. Prevents: parsers tested on the author's examples only (security
audit c lists the parsers not yet fuzzed). FP: medium for trivial parsers; a size floor.
Effort: M. Why pass 1 missed it: I23 covers inverse pairs only.

**J48. SKIP001 self-skipping test.** Enforces: a test may not return before its first
assertion on a condition derived from the environment (a missing tool, a variable, the
platform). It must use the harness's skip, so the provider's executed count is honest and the
evidence rule that refuses zero executed tests sees it. The same rule reports tests that read
the home directory, the working directory or global git configuration, or use a fixed temporary
path or port. Detection: the test body's control flow: an exit that precedes every assertion and
whose condition has a def-use edge from the environment vocabulary. Prevents: green runs in
which the test did nothing (several tests in `crates/grimble-bind/tests/it/` branch on
`GRIMBLE_PROFILE` before asserting). FP: low. Effort: S. Why pass 1 missed it: I19 needs
coverage of test files and finds the case only when the branch was not taken in that run;
TESTQ003 is off by default and counts all control flow.

**J49. KIND001 evidence typed by ticket kind.** Enforces: the evidence a ticket needs follows
from its type. Refactor: the base's test files pass unmodified on the head, no expected value
changes, the public surface delta is empty, and the two-binary differential over the ecosystem
corpus is empty and blocking. Performance: an instruction-count measurement at base and head
(the `bench-ic` harness exists) that moves in the claimed direction. Security: a test that feeds
the hostile input and asserts the specific rejection, plus a guard or witness (J13, J19).
Detection: ticket type from the ledger; each obligation is an existing harness. Prevents:
"refactors" that change behaviour, performance claims with no number, and security fixes with no
regression test. FP: low. Effort: M. Why pass 1 missed it: I14 defines the bug case only (red on
base, green on head) and leaves every other type with untyped evidence.

**J50. VERB001 declared verb contracts are executed.** Enforces: the columns the CLI table
already declares are tested. A verb declared idempotent has a generated test that runs it twice
and compares repository and ledger state; a verb with a dry run has one that compares the tree
digest before and after; each declared exit code has a test that produces it. Detection: the
verb registry that generates the table, joined with a test registry keyed by verb and contract.
Prevents: a contract column that is documentation only; agents rely on "idempotent" when they
retry. FP: none. Effort: M. Why pass 1 missed it: its documentation ideas (I41) check that names
resolve, not that declared properties hold.

### G. Agent workflow, context and incentives

**J32. Sanctioned dispute exit.** Enforces: an agent that believes a finding is wrong, or that
two rules conflict, or that a criterion cannot be met, has a verb for it. `frob dispute` records
the rule, fingerprint and argument, releases the lease, and parks the ticket in a blocked state
that the coordinator counts as a valid outcome. A human adjudicates: the rule gets a ticket, or
the finding stands and the ticket returns with the ruling attached. Only adjudicated disputes
move the precision ledger. Detection: a ledger event and status; nothing to parse. Prevents:
gaming as the only way to finish. Every tightening in passes 1 and 2 raises the pressure on the
remaining soft spots unless an honest exit costs the agent nothing. FP: not applicable; abuse
shows as a dispute rate per agent. Effort: S. Why pass 1 missed it: it removes the agent's
ability to dismiss (C29) and adds acknowledgements, all of which need a human in the loop of
that ticket; it gives the agent no move of its own.

**J33. Finding flood breaker.** Enforces: when one check introduces more new findings than a
limit, the answer is a single instruction to stop and re-plan, with the three largest
root-cause groups, not the list. Detection: new-finding count against the base, grouped by
(rule, unit) and by shared anchor. Prevents: an agent with a bounded context reading hundreds of
findings, losing the task, and clearing them one at a time by the cheapest edit. FP: a large
legitimate change; the limit scales with the ticket's points. Effort: S. Why pass 1 missed it:
it improves what each finding says (I50) and counts them afterwards (I53); it does not treat the
volume of feedback as a hazard in itself.

**J34. Lease briefing from parsed facts.** Enforces: nothing; it prevents. At `frob work`, and
again from `frob agent brief`, the agent receives for its leased cone: shared facilities whose
vocabulary matches the ticket text, clone-class siblings (J14), co-change partners (J15),
invariants and bound documents, guards present (J13), persisted formats in reach (J18),
platform twins (J20), standing exceptions and baseline keys (J27), the entry units above the
cone (J21), and the count of holdout tests (J01), all within the existing byte cap. Detection:
the same fact tables the rules use, queried by scope. Prevents: defects of omission, which are
the majority of what the December audits found and which a finding after the fact turns into
rework. FP: irrelevant lines cost context; rank by distance and cut at the cap. Effort: S to M.
Why pass 1 missed it: it moved checking to edit time (I50) but kept the gate purely reactive.

**J35. CONE001 comprehension cone budget.** Enforces: the amount an agent must read to change a
unit safely stays within a budget: the unit, the signatures and doc comments of what it calls,
the definitions of the types it names, and its bound documents and invariants, in tokens. A unit
over the budget is a design finding; one already over may not grow. Detection: symbol graph and
token counts; callers count only by signature when the unit has a documented contract.
Prevents: units that are small and simple by every local metric and still cannot be changed
without reading a tenth of the repository, which an agent will not do. FP: medium; Heuristic,
ratchet first. Effort: M. Why pass 1 missed it: its size and complexity ideas (I25, I26) measure
the unit, not the reading it demands.

**J36. FLIGHT001 in-flight collision.** Enforces: work in other live worktrees is visible to
the gate. Each heartbeat publishes a summary of the worktree's diff (new public symbols, shape
fingerprints of new units, clone classes and files touched) to the shared lease store; check
and land compare the ticket's new units with the summaries of other live leases. Detection: the
existing fingerprints, computed on the diff, stored beside the lease. Prevents: two agents
inventing the same helper in parallel (neither is in the other's base), and two tickets editing
different members of one clone class. With about forty worktrees live, this is the normal case
here. FP: low. Effort: M. Why pass 1 missed it: REUSE (I27) compares with code already on the
base; lease overlap is by path.

**J37. Audit lottery.** Enforces: each land draws an expensive audit with a probability that
rises with the manifest's risk lines (J07), the ticket's bypass count and the agent's dispute
and escape history: full mutation on the diff, the metamorphic probe (J11) on touched units, or
a human read of the manifest. A failed audit reopens the ticket. Detection: a seeded draw
recorded in the receipt (J03), so it cannot be re-rolled (J04). Prevents: any strategy that is
only worth it if nobody looks; it buys the deterrence of the expensive checks at a fraction of
their cost. FP: none. Effort: S given the audits exist. Adjacent to pass 1: I43 samples tickets
for human review at a flat rate and I16 runs mutation nightly; this is one risk-weighted draw
over machine and human audits, bound to the verdict.

### H. Smaller rules

**J38. CLI002 agent-facing command text parses.** Every command line in a rule remedy, an
explain page, a hook message, the agent brief and the contributor and guide pages parses against
the real command tree of the binary (verb, flags, value shapes) in a no-run mode. Detection: the
binaries' own argument parser applied to fenced and inline command spans. Prevents: the gate
telling an agent to run something that does not exist; the completeness audit did this check by
hand and found generators that were never built. FP: low. Effort: S. Differs from I41, which
resolves symbol and path names in documents.

**J39. CRITREF001 criterion names resolve at close.** A flag, verb, rule id, config key, symbol
or path written in code spans in an acceptance criterion resolves in the head at close.
Detection: the resolvers of J38 and I41 applied to ledger text. Prevents: a criterion met in
name only. FP: low. Effort: S.

**J40. ERRCTX001 context-free propagation.** A failure from the file, process or network
vocabulary leaves the unit without its operand (the path, the command) attached; or an error
value is built with no interpolated field where an identifying value is in scope. Detection:
error-flow facts and def-use from the operand into the error construction. Prevents: "No such
file or directory" with no file name; the commit history repeatedly fixes messages that did not
name their subject. FP: medium. Effort: M. Differs from I31's ERR005, which catches context that
was dropped, not context that was never added.

**J41. DOCFACT001 doc claim contradicted by inferred facts.** A structured claim in a doc
comment (a panics or errors section, "pure", "never fails", "idempotent", "does not touch the
file system", "sorted") is compared with the unit's inferred effect class, panic sites,
fallibility and returned variants; a contradiction is an Error and an unverifiable claim is
silent. Detection: parsed doc sections and a small claim vocabulary against the profile facts.
Prevents: documentation an agent wrote from the name. FP: low for falsifiable claims. Effort: M.
The taxonomy computes the profile and shows it; it does not check prose against it.

**J42. STRENUM001 string dispatch over a closed set.** A match or comparison chain on string
literals whose set is contained in the serialised names of an existing enum; and a field or
parameter typed as a primitive whose name matches an existing domain type of a dependency.
Detection: literal sets of match arms against variant-name tables; a name index of newtypes.
Prevents: stringly-typed code and re-validation at every use. FP: low for the first form, medium
for the second. Effort: S to M. Type-level counterpart of function reuse (I27).

**J43. WILD001 closed-world growth.** When a change adds a variant to an enum, every wildcard
arm over that enum and every parallel table (an `ALL` array, a schema enum, a documented value
list) is a subject that needs a decision in the same change. Detection: match sites with a
wildcard by scrutinee type; constant arrays of the enum type shorter than its variant count.
Prevents: a new variant silently handled by the default. FP: medium; Heuristic. Effort: M.

**J44. HOIST001 loop-invariant expensive call.** A call in an expensive vocabulary (read,
parse, compile, hash, clone of a collection, linear search) inside a loop, with every argument
loop-invariant by def-use. Detection: loop nodes and def-use in the universal model. Prevents:
the defects of the performance audit (file text cloned per symbol, whole-file hash per record,
every blob re-read per commit). FP: medium; Heuristic. Effort: M.

**J45. TESTDUP001 test inflation.** Tests in one module with one shape that differ only in
literals are reported as one parameterised case, and count as one toward any case minimum.
Detection: the statement-shape fingerprint applied inside test code. Prevents: test counts as a
proxy for testing. FP: low. Effort: S.

**J46. INV003 invariant anchored by a test that always runs.** An invariant document's anchor
must sit in a test, and that test runs on every land that touches the invariant's declared
scope, outside reach selection. Detection: anchor location in the symbol graph; scope globs.
Prevents: an invariant anchored by a comment (INV001 accepts that) and broken in a path the
reach analysis did not connect, as with invariant I11. FP: none. Effort: S.

## 5. How the ideas compose

Three chains matter more than any single rule.

1. Independent oracle. J01 (the implementer does not know the tests) needs J02 (does not own
   the judge), J03 (does not compute the final verdict) and J04 (cannot re-roll it). Together
   they answer pass 1's open question about what stands behind an acknowledgement.
2. Self-testing gate. J10 says each rule can fire here; J11 says it fires on every spelling;
   J12 says its remedy ends the finding; J28 says whether any of it changed outcomes. A rule
   that fails J11 goes back to Heuristic until fixed, which gives rule admission a measured bar.
3. Facts before findings. J14, J15, J18, J20 and J13 each compute a fact table. J34 shows the
   table to the agent at lease time, the rule checks the result at land, and J07 shows the
   reviewer the delta. One table, three uses.

Cross-tool notes. J24 is the place where frob's ticket scope and grimble's model meet. J10
applies to crunk unchanged (a canary stylesheet per rule). J11's rewrites for CSS are different
(longhand and shorthand, selector order, custom-property indirection) and would have exposed
crunk's unread forms that pass 1 lists in its table 3.5. J01's holdout for a crunk screen is a
render comparison the implementer has not seen.

## 6. Risks of this pass's own proposals

- J01 doubles the authoring cost of behavioural tickets and needs a coordinator workflow that
  does not exist. Start with bug tickets, where the holdout is the reproduction.
- J03 and J06 add human and infrastructure steps; without J06 the signing key becomes the next
  rubber stamp.
- J13, J14, J15, J22, J23 and J30 are Heuristic by nature. Shipping them together would flood
  agents (J33 exists for that reason). Each should enter as a briefing line (J34) first, then
  as a non-required Unresolved, then as an Error once J28 has a rate for it.
- J27 can make agents avoid old code. The points credit is the counterweight and should be
  measured.
- J16's registry and J19's witnesses change code in many crates; they are migrations, not rule
  switches.

## 7. Ranking

Ranked by (how often the path is taken) times (damage) divided by (effort times false-positive
cost), with a bonus where no pass 1 mechanism covers the class at all.

| Rank | Idea | Why here |
|---|---|---|
| 1 | J01 holdout acceptance tests | The only control that does not depend on out-guessing the implementer; measured cheating rates on visible tests are high. |
| 2 | J11 metamorphic invariance | Finds evasions of every rule mechanically and gives rule admission a number. |
| 3 | J13 guard removal | The mirror of test weakening, security-relevant, and invisible to every existing rule. |
| 4 | J02 with J04 pinned judge, sticky verdicts | Without them the base-tip gate of pass 1 can be bypassed by choosing the binary or the moment. |
| 5 | J03 verdict receipt | Makes every acknowledgement and every land verifiable off the agent's machine. |
| 6 | J10 live canaries | A week of work; turns "the rule is on" into "the rule fires here". |
| 7 | J14 inconsistent clone edit | Direct hit on the defect class the refactoring audit measured; its clearance is the wanted fix. |
| 8 | J18 persisted-format compatibility | High damage, low false positives, no test in the change can see it. |
| 9 | J19 witness for sealed primitives | Would have prevented the one High finding of the security audits. |
| 10 | J26 two-timescale ratchet | Small; the only defence against decay by small steps. |
| 11 | J34 lease briefing, J32 dispute exit | Prevention and an honest exit; both small. |
| 12 | J07 manifest, J06 scarcity, J05 provenance | Make the human key worth something. |
| 13 | J20 platform reference, J22 ordering, J48 self-skip | Cheap static halves of failures the history shows. |
| 14 | J29 polarity oracle, J49 typed evidence, J21 entry reach | Evidence that means what it claims. |
| 15 | J12 remedy closure, J33 flood breaker | Keep the tightened gate workable. |
| 16 | J27 pay on touch, J24 realised coupling, J36 in-flight collision | Accumulation and parallelism. |
| 17 | J16 defeat device, J17 embedded text, J25 dependency intent, J23 bounds | Narrow, precise. |
| 18 | J28 outcome measures, J37 audit lottery | Start once receipts and telemetry exist. |
| 19 | J30, J47, J50, J35, J15 | Valuable, heuristic or costly to author. |
| 20 | J38 to J46 | Small rules; take them as capacity allows. |

## 8. Open questions for pass 3

- Who writes holdouts at scale? A second agent with only the ticket and the signatures is the
  obvious author; whether its tests are independent enough of the implementer's model is an
  empirical question J28 could answer.
- Can J11's rewrites be derived from the universal model, so one engine serves every language,
  or are they per grammar?
- What is the right slow anchor for J26 in a repository with no milestones?
- J03 assumes a host that can require a check and verify signatures. What is the equivalent for
  a repository with no forge?
- Not examined here either: the websec pack, the UNITY family, crunk's UX rules, and the
  consumer-repository view (pass 1 section 9 lists the same gaps).
- This page is not yet in the generated docs index; `cargo dev gen docs-index` was not run
  because this pass built nothing.

## 9. Sources

Searched for in this pass (result summaries read; the papers themselves were not read in full,
and figures should be checked against the latest versions before being quoted elsewhere):

- Zhong, Raghunathan and Carlini, "ImpossibleBench: Measuring LLMs' Propensity of Exploiting
  Test Cases", arXiv 2510.20270: tasks whose tests contradict the specification; the strongest
  model passed 54 percent of the SWE-bench variant; cheating by editing tests or special-casing.
- Wang, Pradel and Liu, "Are 'Solved Issues' in SWE-bench Really Solved Correctly?", arXiv
  2503.15223: a share of test-passing patches differ in behaviour from the reference patch.
- "UTBoost: Rigorous Evaluation of Coding Agents on SWE-Bench", arXiv 2506.09289, and Aleithan
  and others, "SWE-Bench+", arXiv 2410.06992: insufficient tests accept incorrect patches.
- Zhang, Pei, Chen and Tan, "Statfier: Automated Testing of Static Analyzers via
  Semantic-Preserving Program Transformations", ESEC/FSE 2023: 79 defects in five analyzers;
  and "StaAgent", arXiv 2507.15892.
- Pillar Security, "Rules File Backdoor" (March 2025): hidden Unicode instructions in agent
  rule files.
- GitClear, AI code quality report 2025: copied lines overtook moved lines in 2024; lines
  revised within two weeks rose from 3.1 to 5.7 percent between 2020 and 2024. A vendor report.

From memory, not fetched:

- Juergens, Deissenboeck, Hummel and Wagner, "Do Code Clones Matter?" (ICSE 2009).
- Zimmermann, Weissgerber, Diehl and Zeller, "Mining Version Histories to Guide Software
  Changes" (ICSE 2004).
- Sliwerski, Zimmermann and Zeller, "When Do Changes Induce Fixes?" (MSR 2005), the SZZ method.
- Chen, Cheung and Yiu, "Metamorphic Testing" (1998).
- Mills, fault seeding (1972), the origin of measuring a detector with planted defects.
- Thompson, "Reflections on Trusting Trust" (1984), for the judge that judges itself.
- Boucher and Anderson, "Trojan Source: Invisible Vulnerabilities" (2021).
- SLSA provenance levels and the reproducible-builds project, for receipts and re-derivation.
- Henry and Kafura, "Software Structure Metrics Based on Information Flow" (1981), behind J35.
- King, "Parse, don't validate" (2019), behind J19 and J42.

## IDEA INDEX

Pass 2 ideas. Ids are provisional and do not collide with pass 1's C and I series. J08 and J09
are unused. J47 to J50 belong to section 4 F and are listed after J30, where they appear.

- J01 HOLD001 holdout acceptance tests the implementer never sees, written by another identity
- J02 JUDGE001 pinned judge: version and digest floor from the base; gate-code changes judged by the base judge, lost verdicts acknowledged
- J03 RCPT001 verdict receipt on every base commit, re-derived server-side; acknowledgements valid only from signed commits
- J04 STICKY001 sticky red verdict per tree and gate digest; timeouts in changed files required; shuffled-order self-check
- J05 INJ001 instruction provenance: agent control plane as protected zone, invisible characters, external ticket text marked and triaged
- J06 ACK001 second-key scarcity: acknowledgement budgets, no batches, typed confirmation, dwell time, seeded bad requests
- J07 MANI001 derived change manifest as the artefact a reviewer or attester signs
- J10 CANARY001 planted known-bad sites that must fire under the live configuration on every check
- J11 META001 metamorphic invariance of rule outcomes under semantics-preserving rewrites
- J12 RMDY001 remedy fixtures clean under all rules of all products; per-ticket rule-conflict (ping-pong) detection
- J13 GUARD001 removal or relaxation of a guard needs a named criterion and a covering test
- J14 CLSYNC001 edit to one member of a clone class without its siblings
- J15 COCHG001 co-change partners mined from ticket transactions, with no static edge
- J16 DEFEAT001 production control flow that depends on test, CI, gate or agent signals; environment-variable registry
- J17 EMBED001 program text in string literals passed to an interpreter
- J18 FMT001 persisted and wire format changes need a version, a compatibility corpus and a migration; fingerprint functions included
- J19 WIT001 sealed primitives callable only with a witness type built by the declared check
- J20 CFGREF001 platform-conditional references, missing counterparts, platform-skewed test reach
- J21 E2E001 user-visible behaviour must be tested through an entry unit
- J22 DET001 unordered source flowing to output, serialisation, hash or fingerprint
- J23 BOUND001 unbounded wait, uncapped read, input-depth recursion, unbounded retry
- J24 ARCHD001 new realised edge between model nodes, even when the model permits it
- J25 DEPI001 dependency intent: thin use, duplicate purpose, unexplained lock drift, build-script flag
- J26 SLOW001 two-timescale ratchet against a milestone or release anchor; generated milestone exit criterion
- J27 TOUCH001 pay on touch: baselined findings and exceptions in edited units are resolved or renewed
- J28 OUTC001 outcome measures: line survival, escape attribution to the introducing ticket, escape class on bug close, token cost per rule
- J29 ORCL001 polarity-only assertions on subjects with several distinguishable outcomes
- J30 BNDRY001 boundary-class coverage of test input literals per parameter type
- J47 FUZZ001 external-input parser without a fuzz or property test
- J48 SKIP001 self-skipping and ambient-dependent tests
- J49 KIND001 evidence typed by ticket kind: refactor, performance, security
- J50 VERB001 declared verb contracts (idempotent, dry run, exit codes) executed by generated tests
- J32 sanctioned dispute exit for agents, adjudicated by a human, counted as a valid outcome
- J33 finding flood breaker: stop and re-plan above a new-finding limit, grouped by root cause
- J34 lease briefing from parsed facts at work time (facilities, clones, co-change, guards, formats, platform twins)
- J35 CONE001 comprehension cone budget in tokens per unit
- J36 FLIGHT001 in-flight collision detection across live worktrees
- J37 audit lottery: risk-weighted random expensive audits bound to the receipt
- J38 CLI002 agent-facing command text parses against the real command tree
- J39 CRITREF001 names in acceptance criteria resolve at close
- J40 ERRCTX001 failure propagated without its operand
- J41 DOCFACT001 doc comment claims contradicted by inferred unit facts
- J42 STRENUM001 string dispatch over an existing enum's names; primitive where a domain type exists
- J43 WILD001 wildcard arms and parallel tables when an enum grows
- J44 HOIST001 loop-invariant expensive call inside a loop
- J45 TESTDUP001 literal-only test variants counted as one case
- J46 INV003 invariant anchored by a test that runs on every land touching its scope
