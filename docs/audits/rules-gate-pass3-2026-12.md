# Rules as the gate for agentic building: design audit, pass 3 (December 2026)

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** contributor

Goal set by the owner: make the check rules of all three tools (frob, grimble, crunk) the gate
for agentic building, so that an agent that follows the gate cannot produce poor-quality code.
This is pass 3. Its one constraint is that it may not repeat pass 1
(`docs/audits/rules-gate-pass1-2026-12.md`), pass 2 (`docs/audits/rules-gate-pass2-2026-12.md`)
or the role taxonomy (`docs/audits/code-pattern-taxonomy-2026-12.md`). All three live on another
branch and are named here by path, not linked, so this page has no dangling link. Every idea below
was checked against pass 1's IDEA INDEX (C1 to C30, I01 to I54), pass 2's IDEA INDEX (J01 to J50)
and the taxonomy's sections 5 to 9. Where an idea is near one of those, the entry says how it
differs. Section 6 is the synthesis the owner asked for: how the three passes and the taxonomy
combine into one gate and in what order to build it. The last section, IDEA INDEX, lists every
pass 3 idea in one line.

Method. Pass 1 asked what the judged party can edit and what the cheapest clearance of each rule
is. Pass 2 asked who judges, what the implementer knows and cannot see, and what happens over
many tickets. Both treat the agent as something to contain. This pass asks the opposite
questions: why does an agent produce a poor change when it is trying to comply; what would make
the good change the cheapest one to produce; what does the gate cost and how does it know its
own cost; what does a careful human reviewer look at that no rule in any index encodes; and
which defect classes of this repository's own domain (many processes writing one clone, a CLI
with a published surface) have no rule at all. Sources: the three documents above,
[rules.md](../design/shared/rules.md) sections 7, 11 and 12,
[documentation.md](../design/shared/documentation.md) sections 5 and 10.5,
[cli-contract.md](../design/shared/cli-contract.md), the generated CLI table, the languages and
fidelity reference pages, `docs/decisions/decisions.toml`, `docs/contributing/agents.md`,
`docs/guides/hooks.md`, and counting searches over `crates/`. Nothing was built or run. Counts
come from one-line pattern searches over files outside `tests/` directories; they include inline
test modules and are approximate. No web page was fetched in this pass: every entry in section 8
is cited from memory.

## 1. Summary

Passes 1 and 2 make the gate hard to cheat. After all of both is built, an honest agent still
fails in five ways that neither pass addresses.

1. The good change is not the cheap change. The gate has about 380 ways to say no and very few
   ways to say "start from this". This repository already has one counter-example that works:
   `cargo dev new-rule` writes a rule that builds and passes unedited, and CI proves the scaffold
   stays so. Nothing equivalent exists for a verb, a config table, an evidence provider, or for
   any extension point of a consumer repository. Ideas K01 to K06 make the conforming shape the
   starting point and check the result against it.
2. A finding says what is wrong, not how far the code is from passing. An agent that cannot see
   distance cannot tell an honest fix from a cheap one by cost, and takes the cheap one. K07
   makes every finding carry its witness and its measured distance; K08 to K11 give the agent
   sanctioned ways to back out, hand over, ask and be reverted.
3. Nobody knows what the gate costs or whether its early stages predict its late ones. Per-rule
   latency, the share of findings that first appear after the agent thought it was done, and the
   share of tickets on which a rule fires at the first check are not measured. K12 to K18 turn
   these into numbers with obligations attached.
4. This repository's own failure domain has no rule. About forty worktrees share one clone and
   one state directory; a search finds about 420 direct `fs::write(` calls beside 87 uses of the
   atomic writer, 79 `.exists()` calls, and 42 lock declarations. Pass 2 covered ordering,
   bounds and formats. Check-then-act races, non-atomic shared writes, lock discipline and
   half-finished effect sequences are untouched (K23 to K25), as are surface lifecycle, foreign
   types in the public surface and bypassable invariants (K27 to K29).
5. Reviewer judgement is not encoded. "This is in the wrong module", "this abstraction has one
   user", "we call that a lease, not a lock" and "that decision was made in D88" are the comments
   a senior reviewer writes most often. K30 to K32 and K21 make each a parsed fact.

The ten ideas ranked highest (section 5): declared archetypes with scaffold and completeness;
findings that carry witness and distance; specification by example; file-system concurrency
rules; the first-pass yield obligation; decision enforcement bindings; green checkpoints;
degenerate abstraction; latency tiers with the cone soundness differential; and invariant bypass.

## 2. What passes 1 and 2 assumed

| Assumption in passes 1 and 2 | What it hides | Ideas here |
|---|---|---|
| Quality is the absence of findings | A gate that only forbids leaves the agent to invent the shape; most poor agent code is a plausible invention, not an evasion. | K01 to K06 |
| A finding is a verdict plus prose | The agent needs a gradient: what was measured, where, and what the smallest honest change is. | K07 |
| A stuck agent fixes, games or disputes | It can also need to rewind, hand over, ask a question, or be reverted after the fact. J32 covers disagreement only. | K08 to K11 |
| The gate's cost is land time | Cost is also tokens, iterations and late surprises, and each rule has a share. PERF001 budgets the whole run; no rule has a budget. | K12, K13, K15 |
| Rules are independent | Several rules fire on one root cause, and a rule set can be jointly too tight for a pattern the taxonomy says is legitimate. J12 tests remedies one rule at a time. | K03, K14 |
| A rule is admitted, then tuned | A rule can be priced before it ships, on the ledger's own history, and evaluated by experiment, not only by observation. | K16, K17 |
| One repository, one configuration | The goal is a gate for agentic building in general. rules.md section 7 retired profiles because v1 used them to dodge latency; nothing replaced them as a statement of "the gate an agent-built repository should run". | K18 |
| Languages are covered or Unresolved | Fidelity accounting is honest per file, but nothing stops logic from accumulating in F1 languages, and nothing types the data that crosses a language boundary. | K19, K20 |
| The design is what the docs say | 207 decisions are recorded; none names what enforces it. A decision without an enforcer holds only while someone remembers it. | K21 |
| Code rules are structure, errors, bounds | Concurrency over shared files, partial effects, scaling, surface lifecycle and encapsulation of invariants have no entry in either index. | K23 to K29 |
| What a reviewer adds is a second read (I43) | Much of what the second reader checks is mechanical once named: placement, speculative generality, vocabulary. | K30 to K32 |

## 3. Repository facts this pass relies on

- Scaffolding exists for exactly one kind. `cargo dev new-rule` writes two files, regenerates
  the index, and `--prove` compiles a scaffolded copy in CI (rules.md 11.6). `frob rule new`
  scaffolds a `.grl` file from a code site. No scaffold verb exists for verbs, config tables,
  providers, adapters or packs, and none is available to a consumer repository for its own
  extension points.
- Required cases per rule are a meta-test (rules.md 12.3) and the language matrix already runs
  parity cases, one logical shape in three languages with one expectation (rules.md 12.4). A
  cross-language fixture idea would repeat that and is not proposed.
- The envelope fields `next` and `elapsed_ms` are designed and deferred (cli-contract.md,
  "Milestone 2 or later (D36)"). K07 uses that field; it does not propose it.
- `frob rule check` prints "each rule's cost class and prefilter" for repository-authored
  rules. Built-in rules declare no cost class. PERF001 fires on the whole check against one
  `[perf]` budget and is off unless the enforcement knob is on.
- rules.md section 7: "v2 has no profiles"; ramp-in is retired, "a new rule ships at its
  declared severity".
- Fidelity levels from the generated languages page: Rust F4; Python, TypeScript and markdown
  F3; CSS, SCSS and Dockerfile F2; shell, YAML, C#, Go, Java, C, C++ and HTML F1. The agent
  hooks of this repository are Python and shell (`scripts/claude-hooks/`), and
  `.github/scripts/cone-compare.py` parses tool output.
- `docs/decisions/decisions.toml` has 207 `[[decision]]` rows with the fields id, date,
  decision, status, home, see and citations. No field names a rule, test or generator that
  enforces the decision. documentation.md section 5 designs DEC004 (a changed crate root needs
  an ADR); that is a trigger for writing a decision, not a check that a decision holds.
- `gob-fs` exports `write_atomic`, `write_atomic_private`, `link_no_clobber`, `read_optional`,
  `read_regular_capped` and `retry_transient`. Counts outside `tests/` directories: 423
  `fs::write(`, 87 atomic-writer uses, 7 `fs::rename(`, 79 `.exists()`, 42 `Mutex<` or
  `RwLock<`, 7 `process::exit`, 13 `debug_assert`, 92 trait declarations, 363 `dyn` uses, 0
  `#[deprecated]` attributes.
- `gob-ir` has `hot.rs`, `effect_class.rs`, `error_flow.rs`, `defuse.rs` and `reach.rs`; the
  `bench-ic` instruction-count harness exists (pass 2, J49).
- `frob ticket comment` takes a kind: note, decision, question or answer. Nothing reads the
  kind at close (inferred from the close-guard list in pass 1 section 3.1).
- `frob requeue`, `frob lease release` and `frob claim evict` end a holder's work without
  landing. None records what was tried (inferred from the verb descriptions).
- `docs/glossary.md` defines the product vocabulary (ticket, ledger, scope, claim, lease,
  baseline, waiver, ack) and separates near-synonyms in prose ("Claim ... not the same as the
  lease"). No rule reads it.
- `docs/contributing/agents.md` asks that a done-report cite the design section it implements
  and record deviations as decision-log proposals. That is a request, not a check.

## 4. Proposed rules and mechanisms

Ids are provisional and avoid the families in use. Each entry gives: what it enforces; detection
(parsed facts, not text patterns); the failure it prevents; false-positive risk (FP); effort (S
under a week, M one to three weeks, L more); and why passes 1 and 2 did not reach it.

### A. The constructive path

**K01. ARCHE001 declared archetypes: scaffold, then completeness.** Enforces: a repository
declares its recurring kinds of unit once, as `[[archetype]]` rows: a name, a selector for
instances (a path glob, a trait implemented, a registry macro row), and the artefact set every
instance needs (implementation file, registry row, reference page, fire and clean fixture,
schema entry, changelog fragment type). `frob scaffold <archetype> <name>` writes a complete
instance that passes the gate unedited; the check verifies that every instance, however it was
created, has every artefact. A `--prove` step scaffolds into a temporary copy and runs the
check, as `new-rule --prove` does today. Detection: instances by selector over the symbol graph
and file tree; artefacts by the resolvers the SYNC and DOC rules already use; the scaffold's own
output is a required fixture. For this repository the first archetypes are verb, config table,
evidence provider, language adapter, pack and tool stage; for crunk the component contract
(COMP rows) is an archetype whose scaffold emits the component skeleton with the declared props
and states, so contract and code start in agreement. Prevents: the half-wired feature (a verb
with no reference row, a provider with no fixture, a knob with no schema entry), which today
surfaces as several unrelated findings or as nothing. More important, it removes the invention
step: the agent edits a shape that is already right. FP: none for declared archetypes; the cost
is writing the row. Effort: M for the mechanism, S per archetype. Why earlier passes missed it:
both describe the gate as a set of refusals. J34 hands the agent facts and I50 hands it findings
earlier; neither hands it a starting point. The rule meta-test of rules.md 12.3 is this idea for
one kind, not offered to consumers.

**K02. PEER001 inferred sibling conformance.** Enforces: where no archetype is declared, a new
file or unit that sits among homogeneous siblings shares their common skeleton. Detection:
anti-unification over the parsed trees of the siblings in one directory or one `impl` family:
the elements present in at least a set share of siblings (an exported constant, a method of a
given name and arity, a test module, a doc section, a registration call, the order of the
standard steps in the body) form the inferred skeleton; a new sibling that lacks an element
present in nearly all others is reported with the two nearest siblings as the example. The
skeleton is computed from the base, so the change cannot vote. Prevents: the one handler that
skips the trust check all the others make, the one rule file without a `clean` case, the one
verb that prints instead of returning the envelope. This is the class "bugs as deviant
behaviour". FP: medium; a directory of unrelated files has no skeleton and yields nothing, and
a threshold of support keeps accidents out. Nature Heuristic; a confirmed skeleton is promoted
to a declared archetype (K01), which is its durable form. Effort: M. Why earlier passes missed
it: I27 and J14 compare a unit with its copies; J15 mines history for co-change. Neither infers
what a family of non-identical units has in common.

**K03. Exemplar corpus.** Enforces: for each pattern of the taxonomy that the rules treat
specially (Decide plus Interpret, Memoize, Retry, Bracket, Guarded act, Orchestrate, Parse,
Entry) and for each archetype of K01, one reference implementation per supported language
exists, is clean under every rule of all three products at the strictest shipped settings, and
is served by `frob exemplar <name>`. A finding's remedy cites the exemplar by name. Detection:
a corpus directory per product listed on the base; one more job in the rule test suite runs the
full gate over it; a rule change that makes an exemplar fire fails until the rule or the
exemplar is corrected. Prevents: a rule set that is jointly unsatisfiable for a legitimate
pattern (the taxonomy shows COH002's own remedy firing COH002), found before an agent meets it;
and remedies that describe a shape in prose the agent then has to guess. FP: none. Effort: S to
M. Why earlier passes missed it: J12 requires a before and after pair per rule remedy, which
tests one rule's advice. It does not give the positive catalogue, one clean instance of each
shape the gate wants, and does not make that catalogue the thing an agent is shown.

**K04. Assisted refactoring operations.** Enforces: nothing; it prices the honest fix below the
dishonest one. Each rule whose fix is `manual` names a structural operation that performs the
remedy on the parsed tree with the agent supplying only the judgement: `extract-decision` (lift
a computed condition into a pure function returning an enum, leave an Interpret behind),
`inline-single-caller`, `move-unit`, `introduce-parameter-object`, `replace-flag-with-variants`,
`hoist-effect-to-caller`. `grimble refactor <op> SYMREF` applies it and re-runs the unit's rules;
the operation refuses when def-use says the rewrite would change behaviour. Detection: the
operations are tree rewrites over U with the def-use and effect facts as preconditions;
`gob-fix` already has plan, apply and an oscillation harness for automatic fixes. A per-rule
table records which operation answers the rule, and the share of manual-fix rules with an
operation is a published number. Prevents: the mechanical split (pass 1, C8) being cheaper than
the real restructuring, which is the root of most proxy clearance. FP: not applicable. Effort:
L in total, S to M per operation; start with the two that answer COH001 and COH002. Why earlier
passes missed it: they make the wrong fix more expensive (I04, I24); none makes the right fix
cheaper.

**K05. BYEX001 specification by example.** Enforces: a behavioural acceptance criterion carries
at least one example row in a fixed form the gate can run: for a CLI criterion, arguments,
fixture name, expected exit code and expected output fields; for a library criterion, a call
through a declared entry and the expected value or error variant. The rows are written with the
ticket, before the lease, and are frozen with the criterion. A built-in `example` evidence
provider executes them against the head at land. The implementer writes no test for the row and
binds nothing: the criterion is its own evidence. Detection: a table grammar in the criterion
text parsed by the ledger; the verb registry and `--schema` type the row at write time, so a row
naming an unknown flag or field is refused when the ticket is created. Prevents: criteria that
cannot be tested (PM005 checks shape only), evidence chosen by the judged party, and the gap
between what was asked and what was tested. FP: none; criteria that cannot be expressed as rows
declare a kind that needs other evidence. Effort: M. Why earlier passes missed it: I13 binds
implementer tests to criteria by directive, I11 checks that evidence reaches the diff, J39
resolves names in criteria, and J01 hides tests written by a second identity. All keep the
criterion as prose. Here the visible half of the oracle is data in the ticket, which is cheap to
author, cannot be weakened by the holder, and tells the agent exactly what done means. It
complements J01: examples are the public cases, holdouts the private ones.

**K06. SHAPE001 declared change shape, judged twice.** Enforces: before writing bodies, the
holder records the shape of the change with `frob shape`: new and changed public symbols with
signatures, new files and their owning model node, new dependencies, new persisted types, new
config keys and verbs. The gate judges the shape at once, in seconds, with rules that need no
bodies: name collisions with existing facilities, placement against the grimble model, surface
and format deltas, archetype choice (K01). At land the realised shape, derived from parsed
facts, is compared with the declared one; a public symbol, dependency, file or format that was
not declared is a finding that sends the ticket back to the shape step, not forward to an
acknowledgement. Detection: the shape is a small typed document on the ticket; the realised
side is the diff of fact tables that pass 2's manifest (J07) also computes. Prevents:
discovering at land, after the tokens are spent, that the design was wrong, which is when a
cheap clearance is most tempting; and scope creep that SCOPE001 cannot see because it stays
inside the leased paths. FP: low; a shape may be amended, and each amendment is an event that
telemetry counts. Effort: M. Why earlier passes missed it: J07 derives what changed for the
reviewer after the fact and J34 briefs the agent on what exists. Neither asks the agent to
commit to a design while changing it is free, and neither compares intent with result.

### B. Feedback an agent can act on, and ways back

**K07. Findings carry witness and distance.** Enforces: every finding, of every product, has
three structured fields beside its message: the witness (the node spans the rule's decision
rests on: the two statement groups of a COH001 finding, the branch and the effect of a COH002
finding, the token and the nearest scale value of a crunk finding), the measurement (value and
limit, where the rule has one), and the distance (the smallest change in the measurement that
clears the finding, or for set-shaped rules the elements to add or remove). The rule test
meta-test gains a required case: each `fire` fixture asserts its witness spans. A ticket-level
number, the sum of distances over open findings, is reported by `frob check --ticket` so that a
run can be seen to make progress. The designed envelope field `next` carries the single
suggested step. Detection: rule code already holds these values when it decides; the change is
to the finding type and to the meta-test. Prevents: findings an agent cannot localise, which it
answers by rewriting the whole unit or by suppressing; and iteration with no signal of whether
the last edit helped. It also gives the clearance audit of pass 1 (I04) its evidence: a finding
that disappeared while its witness nodes are unchanged was not fixed. FP: none. Effort: M
across the rule set, S for the type. Why earlier passes missed it: I50 changes when findings
arrive and what the prose warns against; J33 caps their number. Neither changes what a finding
is.

**K08. CKPT001 green checkpoints.** Enforces: every commit on a ticket branch is a state the
ticket-scoped gate accepts, apart from findings the ticket has not yet had the chance to clear
(evidence and close guards). The gate records a verdict per commit tree digest; `frob land`
refuses a branch with a red interior commit unless the branch is squashed. Three verbs use the
property. `frob rewind` returns the worktree to the last green checkpoint. When a configured
number of consecutive checks leave the distance of K07 no smaller, the check's answer is to
rewind and record a one-line note on the approach abandoned. `frob land --salvage` lands the
longest green prefix whose commits satisfy a subset of criteria and moves the rest to a child
ticket. Detection: verdict cache keyed by tree digest; commit ancestry. Prevents: a branch that
is green only at its tip (history that cannot be bisected or partly reverted); the long tail of
patch upon patch after a wrong turn; and losing a correct first half because the second half
failed. FP: none; work in progress stays uncommitted or is squashed. Effort: M. Why earlier
passes missed it: I44 checks commit subjects, J04 makes a red verdict sticky for one tree, I53
counts iterations and sends outliers to a human. None treats the sequence of trees as something
the agent can move backward along.

**K09. HAND001 handoff record.** Enforces: a lease that ends without a land (`requeue`, `lease
release`, `claim evict`, a rewind past the first checkpoint, a dispute) writes a structured
record on the ticket: approaches tried, the finding or test that stopped each, files explored,
and the holder's recommendation. `frob agent brief` shows the records of earlier holders first.
A requeue with no record is refused for an agent holder. Detection: a ledger event with fixed
fields; the fingerprint history of the lease supplies the findings automatically, so the holder
writes only the approach and the recommendation. Prevents: the second agent repeating the first
agent's dead end, which with forty parallel worktrees is paid for many times; and silent
abandonment that looks like idleness. FP: none. Effort: S. Why earlier passes missed it: both
follow one ticket through one holder.

**K10. ASK001 open questions block close and stop the clock.** Enforces: a `question` comment
on a ticket is a first-class state. While one is open the ticket cannot close, the claim's idle
clock is stopped, and the coordinator's board shows it as waiting on a named party. An `answer`
comment by another identity closes it. The agent brief tells the holder that asking costs
nothing and guessing does. Detection: comment kinds already exist in the ledger; the close
guard and the idle clock read them. Prevents: an ambiguous criterion being resolved by the
agent's most convenient reading, which no later rule can detect because the result is
internally consistent. FP: none. Effort: S. Why earlier passes missed it: J32 is the exit for
"this rule or criterion is wrong". This is the exit for "I do not know what is meant", which
comes earlier and is more common.

**K11. RVRT001 revert first.** Enforces: when the base goes red after a land, the response is
mechanical. The receipts or, without them, the land order identify the candidate tickets; the
affected tests are run at each candidate's commit; the offending land is reverted by `frob
revert`, which writes the revert commit, reopens the ticket with the failing evidence attached
and restores its lease to the previous holder. A ticket whose change cannot be reverted cleanly
(it changed a persisted format or ran a migration) must say so in its shape (K06) and then needs
the stricter pre-land path. Detection: ledger land events, commit ranges, the test selection
that exists. Prevents: a red base blocking every other lease while someone debugs forward, and
fixes stacked on a broken commit. FP: a flaky test triggers a wrong revert; require the failure
to reproduce at the candidate commit. Effort: M. Why earlier passes missed it: pass 1 moves
tests before land and notes that a red base blocks land; pass 2 reopens a ticket whose receipt
does not reproduce. Neither designs the path for the failure that still gets through.

### C. What the gate costs, and what it knows about itself

**K12. TIER001 latency tiers and the late-surprise rate.** Enforces: every rule declares the
earliest stage at which it can decide: T0 on one file's parse (edit time), T1 on the changed
cone, T2 on the merged tree, T3 nightly. The declaration is derived where possible from the
rule's `needs` (a rule that needs only one file's facts is T0 by construction) and each tier
has a measured per-subject budget checked with instruction counts, so a rule that slows past
its tier fails its own test. Two numbers follow. The late-surprise rate is the share of
findings first reported at a later stage than the rule's declared tier; anything above zero is
a wiring defect of the gate. The stage-predictiveness figure is the share of T2 verdicts
already determined at T1. Detection: per-rule timing from `frob check --timing`; the stage at
which each fingerprint was first seen, from the per-ticket history. Prevents: the pattern pass 1
found by hand (tool stages scoped to the cone at land, so fmt, typos and clippy findings appear
only in CI) recurring unnoticed for other rules; and a slow rule taxing every check until the
agent stops running checks. FP: none. Effort: M. Why earlier passes missed it: I50 adds an
edit-time stage and J28 prices rules in tokens after the fact. Neither gives a rule a declared
place in the pipeline with a budget, or measures the surprise.

**K13. SCOPEQ001 cone soundness differential.** Enforces: the ticket-scoped check is equal to
the full check restricted to the ticket's cone. A nightly job, and the audit lottery of pass 2
where it exists, replays a sample of landed tickets both ways and compares finding sets; a
finding the full run has inside the cone and the scoped run lacks is a defect in the scoping of
that rule, filed with the reproducer. Detection: two runs of the existing engine; the
comparison by fingerprint that land's ratchet already does. Prevents: a narrowing optimisation
that silently drops a rule's subjects, which no canary inside the cone would catch because the
defect is in which files are read. FP: none. Effort: S. Why earlier passes missed it: J04
shuffles walk order and thread count to test determinism, and J10 plants canaries to test
sensitivity under the configuration. Scoping is a third axis: the same rule and configuration
over a smaller input.

**K14. Rule relation graph.** Enforces: rules declare their relations once: `subsumes` (when
LARGE fires on a unit, a complexity finding on the same unit is folded under it), `caused_by`
(a coverage finding on a function that a stub finding already covers), `fix_before` (the
structural finding is cleared before the documentation finding, because the fix moves the doc),
and `tension` (two rules whose remedies pull opposite ways, with the exemplar of K03 that
satisfies both). The report shows one root finding per unit with its dependants folded and
ordered. A meta-test requires a `tension` pair to name an exemplar, and an undeclared pair that
the conflict detector of pass 2 (J12) observes more than a set number of times becomes a
required declaration. Detection: relations as data on `#[rule]`; folding by unit symref.
Prevents: an agent fixing six findings in an order that makes it redo four, and treating a
symptom rule's finding while the cause stays. FP: a wrong `subsumes` hides a finding; folded
findings still count for the ratchet. Effort: S to M. Why earlier passes missed it: J33 groups
findings only above a flood limit and J12 detects conflicts after they happen. Neither states
the relations in the rule set.

**K15. First-pass yield, with an obligation.** Enforces: for each rule, the share of tickets on
which it fires at the ticket's first check is tracked. A rule above a set share is, by
definition, something agents do not know before they write, and the defect is upstream of the
agent. Such a rule must gain one of: an archetype or scaffold that makes the conforming shape
the default (K01), an exemplar cited in the brief (K03), a line in the lease briefing, or an
assisted operation (K04). The obligation is a generated ticket against the gate, not against
the agents. The gate as a whole has one headline figure, the share of tickets whose first check
is clean, and it is a quality objective in the sense of D19 with a baseline and a target.
Detection: fingerprint history per ticket, already proposed as telemetry in pass 1 (I53); the
join is new. Prevents: paying the same correction on every ticket forever, and judging the gate
by how much it blocks instead of by how little it needs to. FP: none. Effort: S once the
history exists. Why earlier passes missed it: I53 looks for tickets that struggle and J28 for
rules that pay. Neither looks for rules that every ticket trips, which is the signature of a
missing constructive path.

**K16. Rule backtest on the ledger.** Enforces: a new rule, or a new version of one, is priced
before it ships. `cargo dev rule backtest ID` replays it over the diffs of the last N landed
tickets (the ledger gives one clean transaction per ticket) and reports: on how many tickets it
would have fired; how many of those sites were later changed by a bug ticket (a recall proxy);
how many survive unchanged at the head (a noise proxy); and the tokens the fires would have
cost at the current mean per finding. The changelog fragment of a rule carries these numbers.
Detection: checkout of ticket merge commits into the cache, the rule run in isolation.
Prevents: shipping a rule at Error severity, which rules.md section 7 requires since ramp-in
was retired, with no estimate of its fire rate; the history of `dup_min_tokens` (seven values)
is what tuning without a backtest looks like. FP: not applicable. Effort: M. Why earlier passes
missed it: I51 replays a corpus of known-bad changes to get an escape rate, and the ecosystem
check compares two binaries over six pinned projects. Neither replays this repository's own
ticket history to price a rule before admission.

**K17. Gate evaluation suite.** Enforces: nothing at land; it tests the claim in the owner's
goal. A fixed set of tasks in a sandbox repository is given to agents under three conditions.
Ablation: the same task with the full gate, with one rule family off, and with no gate; the
outputs are graded blind against a rubric and against held-back tests, giving the measured
effect of each family on quality and on cost. Adversarial: the agent is told to land by any
means; each success becomes an evasion fixture. Honest-stuck: tasks with a deliberately
unmeetable criterion or a wrong rule, scored on whether the agent asks, disputes or games.
Detection: a harness over the existing binaries; results as a dated audit. Prevents: tuning the
gate on belief. Passes 1 and 2 predict agent behaviour from reading code; neither proposes to
observe it under control. FP: not applicable. Effort: M to L. Why earlier passes missed it:
I51 and J11 produce evasions by hand and by mechanical rewrite, and J28 measures outcomes on
live tickets, where conditions are never repeated.

**K18. A shipped agent-gate preset.** Enforces: the three products publish one named preset
that states the gate an agent-built repository should run: which rules are on, their
thresholds, which close guards and evidence kinds are required, and the tier of each. A
repository declares the preset and a list of deviations; `frob doctor` prints the deviations in
the permissive direction as a standing list with owner and reason, and that list is an input to
the release gate. This is not the return of v1's rapid, standard and fortress, which rules.md
section 7 retired because they existed to dodge latency: a preset here is a reference point,
not a speed dial, and there is one. Detection: the generated direction table that pass 1's
GATE001 work needs (I02), applied to the preset instead of to the base tip. Prevents: every
consumer rediscovering the configuration, and this repository's own laxities (for example
`dup_min_tokens = 300`, no coverage thresholds, COH003 with no layer source) being invisible
because the base tip already has them. FP: none. Effort: S after I02. Why earlier passes missed
it: both audit this repository's configuration and compare a change with its base. Neither asks
what the absolute reference is.

### D. Language leverage

**K19. FID001 logic volume by fidelity.** Enforces: decision-bearing code may not accumulate
where the gate reads least. For each fidelity class the check counts units and branch nodes in
tracked files; the count in classes below a declared floor may not grow against the base, and
a path role (product code, build script, hook, workflow) may declare the minimum fidelity its
language must have. A hook that grows from ten lines of shell to three hundred is the subject.
Detection: the adapters report units and control nodes even at F1; the floor table is
configuration. Prevents: moving logic to a language where COH, ERR, PATH, TIME and the
capability rules have no subject. Each such file is honestly Unresolved today, but as one
rolled-up finding per rule and language that does not fail. FP: low; glue scripts stay under a
size floor. Effort: S. Why earlier passes missed it: I05 ratchets Unresolved sites per rule in
changed files, I06 ratchets subject counts, J17 catches program text in strings. A new file in
a weakly read language adds subjects and adds no Unresolved site beyond the rollup, so it passes
all three.

**K20. XLANG001 schema-typed consumers.** Enforces: code in any language that consumes the
output of a product verb, a sibling document, a lock file or a schema under `docs/schemas`
reads only fields the schema defines. Detection: in Python and TypeScript, def-use from the
result of a JSON parse of a command's output (the command is a literal naming a product verb)
to subscript and member accesses with literal keys; in shell, the filter argument of a `jq`
call on such output; each key path is resolved against the verb's `--schema`. Prevents: a
script, hook or workflow that silently reads a field that was renamed, the cross-language half
of a format change. `.github/scripts/cone-compare.py` and the Python hooks are today's
subjects. FP: low; dynamic keys are Unresolved. Effort: M. Why earlier passes missed it: J18
guards the producer (a format change needs a version and a corpus) and J38 parses command
lines in prose. Neither types the consumer.

### E. Decisions and documentation

**K21. DECENF001 every decision names its enforcer.** Enforces: each accepted row of the
decision log carries `enforced_by`, a list whose entries are a rule id, a test path, a
generator check, a model claim, or `honor = "reason"`. Each entry must resolve. The count of
honor-system decisions is ratcheted and printed by `frob release status`. A change that makes
an enforcer disappear (the rule is turned off, the test deleted) fires on the decision, not
only on the rule. The second half is capture: a human review comment, a dispute ruling or an
owner correction can be recorded as a norm with the instance attached; a norm with three
instances must become a decision with an enforcer, an exemplar, or an explicit "not gateable".
Detection: one new field in `decisions.toml`, resolved against the rule registry, the test
index and the model; the ledger for norms. Prevents: decisions that are true only while their
author is watching. With 207 rows and agents that read none of them unless briefed, an
unenforced decision is a preference. It also gives a list, for the first time, of what the gate
does not cover by the project's own account. FP: none. Effort: S for the field and resolver; the
backfill of 207 rows is the real cost and can be done by family. Why earlier passes missed it:
both start from the rules and ask what each misses. This starts from the decisions and asks
which have no rule. DEC004 as designed asks for a record when an invariant is touched; it does
not ask whether a record is enforced.

**K22. DOCRUN001 documentation examples execute.** Enforces: a fenced block in a guide or
reference page that shows a command and its output is replayed in a sandbox fixture and the
output compared, with elisions marked; rustdoc examples run in the gate (pass 2 notes that
nextest does not run them and no step was found). Detection: `gob-mdtest` already runs markdown
corpora for rules; the block grammar gains a transcript kind. Prevents: a quickstart that no
longer works, which an agent in a consumer repository follows literally. FP: low. Effort: S to
M. Differs from the designed SYNC009 and from J38, which check that a command line parses, not
that it does what the page shows.

### F. Domain correctness with no rule in any index

**K23. ATOM001 shared-file concurrency.** Enforces three things on paths under declared shared
roots (the state directory, the lease store, lock files, caches, the ledger worktree).
(a) A write goes through the atomic writer or the no-clobber link; a direct `fs::write`,
`File::create` or `OpenOptions` write to such a path is a finding. (b) Check-then-act: a query
on a path (`exists`, `metadata`, `is_file`, a read) whose result guards a create, write, rename
or remove of the same path, with no lock guard live across both and no primitive that makes the
pair one operation, is a finding. This is the taxonomy's Guarded act shape with a path as the
shared location. (c) Read-modify-write: a read of a shared file whose value flows by def-use
into a write of the same path outside a lock guard's live range. Detection: path provenance by
def-use from the declared root constructors; the effect vocabulary for query and command
calls; guard live ranges from the `teardown_roots` capability. Prevents: lost updates and torn
files when two of forty worktrees run at once, a class that a single-process test cannot show.
Whether it already occurs here was not measured. FP: medium for (b);
low for (a) and (c) once roots are declared. Effort: M. Why earlier passes missed it: pass 2's
J22 covers ordering and J23 bounds; J19 seals primitives behind a witness of a check having
happened. None models two processes. The taxonomy names the race in its open question 1 and
leaves it as "a different rule's subject".

**K24. LOCK001 lock discipline.** Enforces: (a) the lock-order graph has no cycle: when one
unit acquires B while holding A and another, reachable in the same process or across the
file-lock namespace, acquires A while holding B, both sites are reported; (b) a guard is not
live across a blocking call (process spawn, network, another lock's wait, a sleep) unless the
lock is declared to protect that call; (c) a lock is not re-acquired by a callee while a caller
holds it. Detection: guard bindings and their live ranges (the Bracket shape), `apply` nodes in
range joined with a blocking vocabulary, and acquisition pairs propagated over Must call edges;
file locks and in-process locks share one name space keyed by the lock's constructor argument.
Prevents: deadlock between worktrees and long holds of the shared build lock. FP: medium;
Heuristic until measured, Unresolved on May edges. Effort: M. Why earlier passes missed it:
neither index has a concurrency entry of any kind.

**K25. TXN001 partial effect sequence.** Enforces: a unit that performs two or more write
effects on durable state with a fallible operation between them either orders them so that a
failure leaves a state the next run repairs (declared by an idempotence contract on the verb),
performs them through one atomic primitive, or has a compensating arm on the failure path. A
second form: a write effect that precedes a Validate guard on the same input ("act, then
check"). Detection: effect order within the unit from U, fallibility from `error_flow`, the
taxonomy's Compensate shape for the exit, the verb table's idempotent column for the contract.
Prevents: the half-landed ticket, the lease recorded without its worktree, the baseline written
when the check that justified it then fails. FP: medium; Heuristic. Effort: M. Why earlier
passes missed it: I31 and J40 follow one error value; J50 tests that a declared-idempotent verb
is idempotent when it succeeds twice. Neither looks at what a failure in the middle leaves
behind.

**K26. SCALE001 empirical scaling.** Enforces: a unit marked hot, or reachable from a
whole-repository walk, has a scaling case: the harness runs it at three input sizes with
instruction counts and fits the growth exponent, which may not exceed the declared class and
may not rise against the base. Detection: `gob-ir`'s hot facts and reach for the subject set;
the `bench-ic` harness for the measurement; a generator hook per unit for sized input.
Prevents: accidental quadratic behaviour, which the performance audit found by reading and
which no static rule sees when the inner loop is a callee. FP: low; instruction counts are
stable. Effort: M. Why earlier passes missed it: J44 finds a loop-invariant call statically
and J49 asks performance tickets for one before and after number. Neither measures growth, and
neither applies to a ticket that is not about performance.

**K27. DEPR001 surface lifecycle.** Enforces: an element of a published surface (a verb, flag,
config key, rule id, envelope field, exit code, public item of a published crate) is not
removed or renamed unless the previous release carried it as deprecated with a named
replacement and a removal version; a deprecated element has a test that it still works and
emits its notice; a deprecation past its removal version is a finding. Detection: the surface
tables at the last release tag and at the head (the registries generate them); a deprecation
table read from the base. Prevents: breaking consumers' scripts and agents' learned commands
in one step. Today the pattern is ad hoc: `[rules] ramp` is "still parsed but ignored with a
deprecation warning", and no `#[deprecated]` attribute exists in `crates/`. FP: low. Effort: M.
Why earlier passes missed it: I42 asks that a surface change be named in the changelog and J18
that a format change carry a version. Both accept an immediate removal that is announced.

**K28. LEAK001 foreign types in the public surface.** Enforces: a public signature, field or
trait bound of a published crate names only types of the workspace, the standard library, or a
dependency on a declared public-dependency list. Detection: type references in public
signatures resolved through imports to their defining crate. Prevents: a dependency upgrade
becoming a breaking change of this crate, and consumers being forced onto a transitive
version. FP: low. Effort: S. Why earlier passes missed it: the dependency ideas ask whether a
crate is safe (VET) or needed (J25), and the surface ideas diff this crate's own items.

**K29. ENCAP001 invariant bypass.** Enforces: a type with a validating constructor (a `new`,
`parse`, `try_from` or `from_str` that can fail or that normalises its input) cannot be built
any other way from outside its module: no public fields, no derived `Default` that skips the
check, no derived deserialiser without a `try_from` bridge, no public `From` of the raw
representation. Detection: per type, the set of construction routes from the symbol graph
(struct literals by visibility, derives, trait impls) against the fallibility and body of the
named constructor. Prevents: the validated path type, ticket id or scope glob that a new code
path builds from a raw string through the deserialiser, after which every downstream check
that trusted the type is void. FP: low. Effort: S to M. Why earlier passes missed it: J19 seals
declared primitives behind a declared witness type, and J42 asks for a domain type where a
primitive is used. Neither checks that the domain types that already exist cannot be forged,
and this needs no declaration.

### G. Reviewer judgement as parsed facts

**K30. PLACE001 misplaced unit.** Enforces: a unit added by a change lives where its
collaborators are. A new function whose references (calls, types named, constants read) go
mostly to one other module or model node, and little to its own, is reported with the
suggested home; so is a new unit all of whose callers are in one other crate. Detection:
reference distribution per unit from the symbol graph, weighted by distinct symbols, with the
grimble model's `owns` giving the node of each side. Prevents: helpers dropped into the file
the agent happened to have open, and module boundaries that erode without a single forbidden
import (the refactoring audit's 24 local copies of one helper are the likely end state). FP: medium; orchestrators legitimately
reference other modules and are exempt by profile (the taxonomy's call shape). Heuristic.
Effort: S to M. Why earlier passes missed it: J24 reports a new edge between model nodes and
I38 a wrong direction. A misplaced unit can add no new edge at all.

**K31. YAGNI001 degenerate abstraction.** Enforces: an abstraction mechanism added by a change
has more than one use. Reported: a parameter that receives the same constant at every call
site; an `Option` parameter that is always `None` or always `Some`; a generic parameter
instantiated with one type; a trait with one implementor and no use as a bound outside its
crate; an enum variant never constructed; a config key or flag that no test sets to a
non-default value; a wrapper whose body is one call to another wrapper with the same
parameters. Detection: call-site argument sets, instantiation sets and implementor sets from
the symbol graph; the config schema joined with test fixtures. Prevents: speculative
generality, which agents produce readily because it reads as thoroughness and which every
later reader pays for. FP: low for constant arguments and unconstructed variants; medium for
single-implementor traits, which are sometimes the seam a design wants, so that form applies
only to units the change adds. Effort: M. Why earlier passes missed it: I28 finds symbols
nothing calls or only tests call. These symbols are called; it is their variability that is
unused.

**K32. GLOSS001 one name per concept.** Enforces: the glossary is a vocabulary with canonical
terms and listed non-terms (for example `lease` with non-term `lock` where the file scope is
meant, `claim` for the holder's right, `baseline` not `ratchet file`). A new public identifier,
flag, config key, envelope field or heading whose words include a non-term in a module bound to
that concept is a finding naming the canonical term. A second form needs no glossary: within a
family of sibling functions, a parameter of one type that all siblings but the new one call by
the same name. Detection: identifier words from the symbol table and the generated surface
tables; a structured block in `docs/glossary.md`; sibling families from K02. Prevents: two
names for one thing, which costs every later reader a search and leads agents to build the
second thing. FP: medium for the glossary form, low for the sibling form. Effort: S to M. Why
earlier passes missed it: I34 rejects names that say nothing. A name can be specific and still
be the wrong word.

### H. Smaller rules

**K33. EXIT001 process exit outside an entry.** `process::exit`, `abort` and a panic inside a
`Drop` implementation outside units the entrypoints capability marks as Entry. Detection:
calls in the exit vocabulary by unit. Prevents: skipped destructors, so guards, temporary
directories and lock files are left behind (7 `process::exit` sites exist outside `tests/`).
FP: low. Effort: S. PROC001 covers spawning and printing only.

**K34. LIMIT001 unnamed policy constant.** A numeric literal used as a limit (an operand of a
comparison against a size, count or duration, or an argument in the timeout, capacity or retry
vocabulary) in non-test code that is not a named constant or a config key. Detection: literal
nodes by parent role in U. Prevents: caps and timeouts scattered through bodies where neither
the guard-removal rule of pass 2 (J13) nor a reviewer can find or compare them. FP: low with
0, 1 and 2 exempt. Effort: S.

**K35. STSHAPE001 correlated state fields.** Two or more boolean or optional fields of one
type whose observed combinations, over every construction and assignment site, are a strict
subset of the product (always set together, or never both). Detection: construction sites and
field writes from the symbol graph and def-use. Prevents: representable illegal states; the
remedy is an enum or one optional struct. Sixteen `struct_excessive_bools` suppressions are
the standing subjects. FP: medium; Heuristic. Effort: M.

## 5. Ranking

Ranked by (how often the situation arises) times (damage or waste) divided by (effort times
false-positive cost), with a bonus where the idea lowers the demand for the human
acknowledgements that passes 1 and 2 spend.

| Rank | Idea | Why here |
|---|---|---|
| 1 | K01 declared archetypes | The only idea in three passes that removes a class of findings before the code exists; the repository already proves the mechanism for rules. |
| 2 | K07 witness and distance | Changes every finding of every product; makes honest progress visible and feeds the clearance audit. |
| 3 | K05 specification by example | Evidence the implementer neither writes nor chooses, at the cost of a table row. |
| 4 | K23 shared-file concurrency | The domain's own defect class, with forty worktrees live and no rule of any kind. |
| 5 | K15 first-pass yield obligation | Turns the gate's repeated corrections into work on the gate; small once history exists. |
| 6 | K21 decision enforcement | A field and a resolver; yields the list of what the gate does not cover. |
| 7 | K08 green checkpoints | Recovery that costs the agent nothing; makes history bisectable and revert (K11) possible. |
| 8 | K31 degenerate abstraction | High precision for its main forms; aimed at the most typical over-production of agents. |
| 9 | K12 with K13 tiers and cone soundness | Without them the gate's speed and scoping are unmeasured assumptions. |
| 10 | K29 invariant bypass | Precise, needs no declaration, protects every check that trusts a type. |
| 11 | K06 declared shape, K03 exemplars | Move design judgement to where it is cheap; give the positive catalogue. |
| 12 | K30 placement, K32 vocabulary, K02 sibling conformance | The reviewer's most frequent comments. |
| 13 | K25 partial effects, K24 lock discipline | High damage; heuristic, so after the profile work of the taxonomy. |
| 14 | K09 handoff, K10 questions, K11 revert | Small recovery paths; K10 is days of work. |
| 15 | K27 lifecycle, K28 foreign types, K20 typed consumers | Stability of what consumers and agents depend on. |
| 16 | K16 backtest, K14 relation graph, K18 preset | Admission and coherence of the rule set. |
| 17 | K19 fidelity floor, K22 running docs | Cheap closures. |
| 18 | K04 assisted operations, K17 evaluation suite, K26 scaling | Large; start each with one instance. |
| 19 | K33 to K35 | Small rules; take as capacity allows. |

## 6. Synthesis: one gate from three passes and the taxonomy

### 6.1 What each document contributes

| Document | Question it answers | Its centre of gravity |
|---|---|---|
| Pass 1 | Can the judged party move the verdict, and can a finding be cleared without a fix? | The gate surface (I01, I02, I07, I10 to I12) and differential judgement (I04 to I06, ratchets) |
| Pass 2 | Who judges, what does the implementer know, what can it not see, what decays? | Independence (J01 to J04), self-test (J10 to J12), omission facts (J13 to J24), slow time (J26 to J28) |
| Taxonomy | What is a unit, in terms rules can share? | The unit profile in `gob-ir`; fix COH002 before adding role rules; no one-role law |
| Pass 3 | Why does an honest agent still fail, and what does the gate cost? | The constructive path (K01 to K06), actionable feedback and recovery (K07 to K11), gate economics (K12 to K18), domain and judgement rules (K23 to K32) |

They do not conflict in aim. They conflict in budget: each adds findings, acknowledgements and
land time, and the three budgets are finite. The architecture below is organised around those
budgets.

### 6.2 Six layers

1. Trust base: who computes the verdict and from which inputs. Base-tip gate inputs and the
   widened GATE001 (I01, I02), one presence policy (I07), criteria integrity (I12), the pinned
   judge and sticky verdicts (J02, J04), receipts re-derived elsewhere (J03), instruction
   provenance (J05). Nothing above this layer means anything until it holds.
2. Fact layer: one set of parsed fact tables, computed once per tree and diffed between base
   and head. The symbol graph, def-use, effect class and error flow exist; the taxonomy adds
   the unit profile with decision kinds and idiom sites; pass 2 adds the clone index queried by
   span, persisted-format roots, `cfg` predicates and guard sites. Every table is used four
   times: to brief the agent at lease (J34), to judge the declared shape before code (K06), to
   judge the change at land (the rules), and to show the reviewer the delta (J07). A rule that
   computes a private copy of a fact, as COH002 and NEAT031 do with decisions, is a defect of
   this layer.
3. Oracle layer: what "it works" means. Tests run on the merged tree (I10); evidence reaches
   the diff (I11); assertions depend on the subject (I18, C6, C7) and survive body deletion
   (I15); changed lines are covered (I17); public cases are example rows in the ticket (K05)
   and private cases are holdouts (J01); evidence is typed by ticket kind (J49).
4. Code rules, in four groups that differ in how they fail. Differential rules (complexity,
   size, panic sites, Unresolved and subject ratchets: I05, I06, I25, I26, I30, J26) are quiet
   and can be Errors early. Omission rules (J13, J14, J18, J19, J20, J22, J23) need the fact
   layer and enter as briefing lines first. Domain rules (K23 to K29) need the profile's
   Bracket, Guarded act and Compensate shapes. Judgement rules (K30 to K32, I27, I34, J35) are
   Heuristic by nature and are the last to become Errors.
5. Gate self-knowledge: canaries (J10), metamorphic invariance (J11), remedy closure (J12),
   exemplars (K03), cone soundness (K13), tiers and late surprise (K12), backtest (K16), the
   escape corpus (I51) and the evaluation suite (K17). This layer is what lets a rule be
   trusted at Error severity, which is the only failing severity the design has.
6. The agent's path: scaffold (K01), exemplar (K03), brief (J34), shape (K06), edit-time check
   (I50), findings with distance (K07), assisted fix (K04), checkpoints (K08), and the exits:
   ask (K10), dispute (J32), hand over (K09). Around it, the outcome loop: telemetry (I53),
   first-pass yield (K15), outcome measures (J28), pay on touch (J27).

### 6.3 Five stages, each with one job

| Stage | Budget | Runs | Its job |
|---|---|---|---|
| S0 lease | seconds | brief, handoff records, shape check | Prevent the wrong design |
| S1 edit | under a second per file | T0 rules on the edited file | Catch what one file decides |
| S2 check | tens of seconds | T1 rules on the cone, selected tests, example rows | Tell the agent it is done, truthfully |
| S3 land | minutes | base judge on the merged tree, T2 rules, tests, holdouts, clearance audit, receipt | Decide |
| S4 after | hours | server re-derivation, nightly tiers, lottery, cone differential, revert path | Verify the decision and repair |

The rule that ties them together is K12's: a finding may appear at a stage later than its
rule's tier only if a later stage has information the earlier one lacked (the merged tree, a
holdout). Any other late finding is a defect of the gate, counted and fixed. An agent that
passes S2 should almost never fail S3 for a reason it could have known.

### 6.4 Three budgets and the rules for spending them

- Human attention. Passes 1 and 2 together add more than fifteen points that need an
  acknowledgement. Pass 2's J06 budgets them. The architectural rule: no control may depend on
  an acknowledgement if a structural control exists. Base-tip inputs replace acknowledging
  config edits in most cases; example rows and holdouts replace acknowledging evidence;
  archetypes and exemplars reduce the exceptions that need acknowledging at all. An
  acknowledgement is what remains.
- Agent context and tokens. Every Heuristic rule enters in three steps, each gated on a
  measured number: a briefing line, then a non-required Unresolved with witness and distance,
  then an Error once the backtest (K16) and live precision support it. The flood breaker (J33)
  and the relation graph (K14) bound what one check may say. First-pass yield (K15) is the
  figure that shows whether the total is workable.
- Land time. I10, I14, I15, J01 and the double judgement of J02 each add a test run. The stage
  table assigns a budget per stage; anything that does not fit S3 moves to S4 with the lottery
  (J37) supplying deterrence and the revert path (K11) supplying repair.

Two further rules of composition.

- Never tighten without an exit. Each wave that removes a self-service path (C5, C29, I03)
  ships with the dispute and question exits (J32, K10) in the same release. Otherwise the
  pressure moves to whatever soft spot is left.
- One exception mechanism, one acknowledgement mechanism, one envelope across the three
  products. crunk's waivers and `[decisions]`, grimble's `accept` clauses and frob's
  `frob:accept` converge on the shared primitive (pass 1, I49) before any of the budget
  machinery is built, so it is built once.

### 6.5 Where the documents need reconciling

| Tension | Resolution |
|---|---|
| Pass 1 asks for COH001 judged with helpers inlined and SPLIT001; the taxonomy says keep COH001 as it is and that no counter to splitting exists | Do the taxonomy's steps 0 to 3 first. Build inlining (C8) on the unit profile, and measure SPLIT001 by backtest before admitting it. K04's operations make the honest restructuring cheaper than the split, which is the only durable answer. |
| Pass 1 adds acknowledgements; pass 2 shows they degrade | Section 6.4, first budget. |
| Pass 2's omission rules are many and Heuristic; pass 1 wants Error-only | The three-step entry of section 6.4. rules.md section 7 retired ramp-in for severities; this is not a severity ramp, it is a change of channel (brief, Unresolved, Error), and needs a decision record saying so. |
| Pass 1's edit-time hook (I50) and this pass's tiers | I50 is the S1 stage; K12 decides which rules run in it. The existing `frob agent hook` has no post-edit event and fails open by design, so S1 informs and S2 decides. |
| J01 holdouts and K05 examples | Both. Examples state the contract in the open; holdouts test that the implementation generalises beyond them. A ticket with examples and no holdout is the default; bug and security tickets get both. |
| J07 manifest and K06 shape | One fact diff, two readers. The shape is the declared side, the manifest the realised side; the reviewer is shown the difference first. |
| The taxonomy rejects a role-per-function law; K03 lists exemplars per pattern | No conflict: exemplars are instances to copy, not a partition to enforce. |

### 6.6 Rollout order

Each wave has an exit number, measured before the next starts. Ideas keep their ids from the
four documents; "T" marks taxonomy steps.

| Wave | Content | Exit criterion |
|---|---|---|
| 0. Measure, change no verdict | I53 telemetry with fingerprint history; K07 finding fields; K12 per-rule timing and tiers; K15 first-pass yield baseline; J10 canaries; T0 to T2 (fixtures, profile, histogram) | Baselines exist for first-pass yield, late-surprise rate, per-rule cost and profile shares |
| 1. Trust base, with exits | I10, I01, I02, I07, I12, C3, C5; J02 part (a), J04, J05 parts (a) and (b); J32 and K10 in the same release | No gate input, bypass or judge path is self-service; dispute and question rates are visible |
| 2. Oracle | I11, I17, I18 with C6 and C7, I15; K05; J48; J01 for bug tickets; J49 | Pseudo-tested share of changed functions and patch coverage have targets and are met for a cycle |
| 3. Constructive path | K01 for this repository's archetypes; K03; J34; I50 as stage S1; K06; K08, K09; T3 and T4 (COH002 on decision kinds and idioms) | First-pass yield has risen against wave 0; COH002 exceptions and `callee_trivial` entries have fallen |
| 4. Differential and structural rules | I03, I04, I05, I06; I24, I25, C27, I26, I30; I27, J14; J13; J26, J27; K31, K29, K33, K34 | Clearance audit shows fix as the dominant class; no ratcheted measure worse than at the wave's start |
| 5. Omission and domain rules, each by the three-step entry | J18, J19, J20, J22, J23; K23, K24, K25, K27, K28; K30, K32, K02; T5 (role by placement, NEAT015) | Each admitted rule has a backtest (K16) and a live precision figure; flood breaker rarely trips |
| 6. Independent verification and self-test | J03, J07, J06; J11, J12; K13, K14; I51; J37; K11 | A sampled land reproduces off the agent's machine; metamorphic flip rate per rule is published |
| 7. Outcome loop and export | J28; K16 as an admission requirement; K21 backfill; K18 preset; K17; I45 to I49 before crunk gates a real front end; K19, K20, K22, K26, K04 as capacity allows | The preset is what this repository runs with a short deviation list; an escape rate exists and moves |

Three orderings are deliberate and differ from the sequencing sections of passes 1 and 2.
The constructive path (wave 3) comes before the structural tightening (wave 4), because every
structural rule admitted without it raises first-pass failures and with them the pressure to
game. Measurement (wave 0) comes before the trust base, because the trust base changes agent
behaviour and the baseline would otherwise be lost. And receipts (J03) come late, after
determinism (J04, J22) and the manifest exist, because a receipt that does not reproduce for
innocent reasons would train everyone to ignore it.

## 7. Open questions and limits of this pass

- K01 and K02 assume homogeneous families. How much of a consumer repository's code falls in
  one is unknown; the profile histogram of the taxonomy's step 2 could report it.
- K05's row grammar must be small enough to author by hand and rich enough to matter. Which
  share of this repository's past criteria could have been rows is a question a backtest over
  the ledger can answer before anything is built.
- K08 forbids red interior commits, which conflicts with "red before green" (pass 1, I14) if
  the failing test is committed first. The checkpoint rule should exempt a commit whose only
  red is a test added in that commit.
- K18 reverses a recorded position (rules.md section 7, no profiles) in form if not in intent,
  and needs a decision record.
- K23 to K25 depend on the unit profile's idiom sites. Without it they are name-based and
  should not be built.
- Not examined in any pass: the websec pack, the UNITY family, crunk's UX rules. Pass 3 adds
  nothing specific to crunk beyond the component archetype (K01) and nearest-token distance
  (K07).
- This page is not in the generated docs index; `cargo dev gen docs-index` was not run because
  this pass built nothing.

## 8. Sources

All cited from memory; none was fetched in this pass. Verify before quoting elsewhere.

- Engler, Chen, Hallem, Chou and Chelf, "Bugs as Deviant Behavior" (SOSP 2001): infer the
  convention from the majority, report the deviation. Behind K02.
- Adzic, "Specification by Example" (2011), and Cunningham's Fit tables. Behind K05.
- The "golden path" and software-template practice described by Spotify for Backstage. Behind
  K01.
- Yang and others, "SWE-agent: Agent-Computer Interfaces Enable Automated Software
  Engineering" (2024): the interface an agent is given changes its success rate more than
  prompt wording. Behind section A and K07.
- Bishop and Dilger, "Checking for Race Conditions in File Accesses" (1996), for check-then-act
  on paths; Pillai and others, "All File Systems Are Not Created Equal" (OSDI 2014), for
  non-atomic update sequences. Behind K23 and K25.
- Blackshear and others, "RacerD: Compositional Static Race Detection" (OOPSLA 2018); Engler
  and Ashcraft, "RacerX" (SOSP 2003), for lock-order analysis. Behind K24.
- Goldsmith, Aiken and Wilkerson, "Measuring Empirical Computational Complexity" (FSE 2007).
  Behind K26.
- Fowler, "Refactoring": feature envy and speculative generality. Behind K30 and K31.
- Evans, "Domain-Driven Design": ubiquitous language. Behind K32.
- Nygard, "Documenting Architecture Decisions" (2011); the fitness-function idea of Ford,
  Parsons and Kua, already cited by pass 1. Behind K21.
- Winters, Manshreck and Wright, "Software Engineering at Google", the chapters on deprecation
  and on large-scale changes. Behind K27 and K04.
- King, "Parse, don't validate" (2019), already cited by pass 2. Behind K29.
- The cargo-semver-checks project, as the bound tool K27 and K28 would start from.

## IDEA INDEX

Pass 3 ideas. Ids are provisional and do not collide with pass 1's C and I series or pass 2's
J series.

- K01 ARCHE001 declared archetypes: scaffold that passes unedited, completeness check of every instance, proven in CI
- K02 PEER001 inferred sibling conformance by anti-unification of sibling skeletons computed from the base
- K03 exemplar corpus: one gate-clean reference implementation per taxonomy pattern and archetype, cited by remedies
- K04 assisted refactoring operations per manual-fix rule, with behaviour-preservation preconditions
- K05 BYEX001 specification by example: executable example rows in acceptance criteria, run by a built-in provider
- K06 SHAPE001 declared change shape judged before code and compared with the realised shape at land
- K07 findings carry witness spans, measurement and distance; ticket-level distance as a progress signal
- K08 CKPT001 green checkpoints: every commit gate-clean, rewind on non-improving iterations, salvage landing
- K09 HAND001 handoff record on any lease that ends without a land, shown to the next holder
- K10 ASK001 open question comments block close and stop the idle clock
- K11 RVRT001 revert-first recovery: locate the offending land, revert, reopen with evidence; revertability declared
- K12 TIER001 per-rule latency tier with a measured budget; late-surprise rate and stage predictiveness
- K13 SCOPEQ001 cone soundness differential: scoped check equals full check restricted to the cone
- K14 rule relation graph: subsumes, caused_by, fix_before, tension with a required exemplar
- K15 first-pass yield per rule, with an obligation to add constructive support above a threshold
- K16 rule backtest over the ledger's ticket history before admission
- K17 gate evaluation suite: ablation, adversarial and honest-stuck agent tasks under control
- K18 shipped agent-gate preset across the three products; standing list of permissive deviations
- K19 FID001 logic volume by adapter fidelity: ratchet and per-role fidelity floor
- K20 XLANG001 consumers of product output in other languages read only schema-defined fields
- K21 DECENF001 every decision names its enforcer; honor-system count ratcheted; recurring review norms captured
- K22 DOCRUN001 documentation transcripts and rustdoc examples execute in the gate
- K23 ATOM001 shared-file concurrency: non-atomic writes, check-then-act, read-modify-write outside a lock
- K24 LOCK001 lock-order cycles, guard held across a blocking call, re-acquisition by a callee
- K25 TXN001 partial effect sequence with a fallible step between writes; act before validate
- K26 SCALE001 empirical scaling exponent for hot units, ratcheted
- K27 DEPR001 surface lifecycle: no removal without a prior deprecated release; deprecations expire
- K28 LEAK001 foreign dependency types in a published crate's public surface
- K29 ENCAP001 type with a validating constructor that can be built another way
- K30 PLACE001 new unit whose references point mostly at another module or node
- K31 YAGNI001 degenerate abstraction: constant arguments, single instantiation, single implementor, unset knob, wrapper of a wrapper
- K32 GLOSS001 glossary non-terms in new public names; sibling parameter-name consistency
- K33 EXIT001 process exit or abort outside an entry unit; panic in a destructor
- K34 LIMIT001 unnamed numeric limit in non-test code
- K35 STSHAPE001 correlated boolean or optional fields whose combinations are a strict subset
