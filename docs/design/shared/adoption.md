# Adoption: the tools find the user

> **Status:** draft | **Owner:** gob | **Decisions:** owner adopted every section 11 default on 2026-12-17 ("adopt it"); slices AD1 and AD2 are built, AD3 is partial (section 10 marks each slice) | **Audience:** contributor

One purpose: a downstream user must get the whole power of frob, grimble and crunk without knowing it exists: they will not know they need a grimble model, a vet request, a ticket branch or evidence. The [tutorial](tutorial.md) serves people who look; this page designs how the tools look for the user. Written 2026-12-17 against `origin/dev-next`, docs only; nothing was built or run. It reuses findings, rule ids, `frob.toml`, the ack engine ([drift-lock-v2.md](drift-lock-v2.md), [independent-approval.md](../grimble/independent-approval.md) = IA), `RemedyCommand` and the tutorial command strings. The verb names it uses (`next`, `status`, `ack`, `approve`) follow [verb-cohesion.md](verb-cohesion.md).

## 1. The one distinction that decides everything

The standing principle is **unknown fails closed**: when the code does something the model cannot decide (an opaque SQL string, an unknown callee), the answer is a finding, and the exit is `accept` via an approved reason. That principle is about **what the code does**. A repository with code and no model is a different kind of unknown: it is an unknown about **what the owner wants**. A tool that fails a build because it *guesses* the owner wants a model is wrong in the same way a linter that fails on missing comments is wrong: it is a heuristic, and heuristics cry wolf, so people turn the tool off.

> **Rule A.** A finding may fail a build only for a **fact** (the repository itself declared something and nothing backs it, or the code did something no declaration covers). A **guess** about what the owner needs is a **gap**: it never fails, it only offers the exact command. The owner may convert gaps into facts by **opting in** to a level (section 4); after that a regression is a fact.

Facts that already fail today and stay: an `accept` with no reviewer (CAP005), a criterion with no evidence (PM rules), a lock row for a vanished dependency (VET001), `E-NO-CONFIG`. Heuristics that must never fail: file counts, "tests exist, so evidence should", "a lockfile exists, so vet should be requested", "CI exists but no check step".

## 2. Gap findings: a distinct non-violation class

The severity model is `Error | Unresolved` and Warn and Advisory were removed on purpose (rules.md 6.1.1), so a gap must not be a third severity (that would reintroduce Advisory under a new name). It is a separate **class**:

- A **gap** is a finding with `class: "gap"`, a rule id in a new family `ADOPT` (ADOPT001...), a rule page (`frob explain ADOPT001`), and **no severity**. It is emitted in a separate `next[]` array of the check document (`gob.sibling/1` gains an additive field), never in `findings[]`, never counted by `fail_on` or `fail_on_unresolved`, never baselined, never in `required-unresolved`.
- Every gap carries the three things a user needs: `fact` (what was seen: "47 `.rs` files under `crates/`, 112 `#[test]`, no `*.grmb`"), `command` (the exact copyable command), `topic` (`grimble tutorial first`). `command` is a `RemedyCommand`, so `Cli::check_remedy` already proves in a test that the verb exists and accepts every flag it names; a second test proves `topic` is a real tutorial id.
- Turning one off is the existing rule switch: `[rules.ADOPT003] severity = "off"` with the existing `reason` field (a gap has no severity, so the key is accepted for the class and means "do not detect"); this is the cheap permanent dismissal. The reasoned, shared dismissal is section 5.

Detectors are pure functions of repo facts: file lists (gob-walk, no parsing), `Cargo.lock`/`package-lock.json` presence, `.github/workflows`, the tickets branch ref, config tables. Budget: under 50 ms, no network, no spawn, read-only.

| Id | Fact seen (all deterministic) | Command offered | Topic |
|---|---|---|---|
| ADOPT001 | code in a supported language, no `.grmb` and no `grimble.toml` | `frob init --with grimble` | `grimble tutorial first` |
| ADOPT002 | tests found, a model exists, no `verified_by` or evidence bound to them | `grimble status --view vmodel` | `grimble tutorial verification` |
| ADOPT003 | a lockfile, no vet snapshot or request | `grimble vet` | `grimble tutorial vet` |
| ADOPT004 | CI workflow present, no step runs `frob check` | `frob next --ci` prints the step | `frob tutorial ci` |
| ADOPT005 | active git history (more than one author or agent trailers), no tickets branch | `frob ticket branch init` | `frob tutorial tickets` |
| ADOPT006 | agent harness files (`.claude/`, `AGENTS.md`, `.cursor/`), no `frob agent install` and no brief block | `frob init --agent` | `frob tutorial agents` |
| ADOPT007 | `.css`/`.tsx` design files, no `crunk.toml` | `crunk init` | `crunk tutorial first` |
| ADOPT008 | standing Error findings at `check`, no baseline file | `frob baseline adopt RULE --reason R --ticket T` | `frob tutorial ratchet` |
| ADOPT009 | markdown docs name code symbols, no `frob:doc` links | `frob stale` | `frob tutorial drift` |
| ADOPT010 | release tags exist, no release scope or exit criteria | `frob release status` | `frob tutorial release` |

## 3. When to fail on "we think something is missing" (the owner's direct question)

Answer: **never on a heuristic, always on a fact, and on a heuristic only after the repository opted in.** Four zones:

| Zone | Example | Behaviour | Why |
|---|---|---|---|
| Guess, no opt-in | code and tests, no model | gap, exit 0 | the owner may use only frob; failing teaches people to disable the tool |
| Declared intent, no backing | `[release]` scope or a tier promises "models verified", a milestone criterion names evidence none exists | Error (existing rules, plus `ADOPT-CLAIM` below) | a fact: the repository contradicts itself |
| Opted in, regression | `[adoption] level = 3` and the model disappeared | Error `ADOPT-REGRESS` | a fact: the repo said it holds this and no longer does |
| Code does something undecidable | opaque SQL, unknown callee in a modelled node | existing fail-closed finding | the original principle, unchanged |

`ADOPT-CLAIM` is the only new fact rule beyond the ladder: a key that **claims** a capability (a tier, release scope, `[approvals]`, `[evidence] reviewer_agents` naming agents when no agent has ever approved) fails when what it names is absent. It reads declared keys only; it does not infer anything. Cost note: this reuses the unknown-fails-closed machinery, not a new heuristic; the safe default is that most repositories never reach it.

A guess is allowed to become loud in exactly one way, and only on request: `frob check --strict-adoption` (or `[check] strict_adoption = true`, set by the owner) makes every gap at or below the declared level an Error. It is a switch the owner flips, never a default and never inferred.

## 4. The adoption ladder

`frob.toml` gains one table (CC keeps one authored file; no new file):

```toml
[adoption]
level = 2                       # the highest level this repository holds; absent = no ratchet
skip  = [{ capability = "crunk", reason = "no UI", ticket = "01M..." }]   # waived by approval, section 5
```

Each level names the capabilities it requires; each requirement is a machine predicate over repo facts (so `ADOPT-REGRESS` can say which one broke):

| Level | Name | Requires | Predicates |
|---|---|---|---|
| 0 | Observe | `frob.toml` parses, `frob check` runs | `config.parses` |
| 1 | Gate | CI runs `frob check` as required; standing debt is baselined | `ci.runs_check`, `baseline.file` |
| 2 | Track | the tickets branch exists, `frob land` is the landing path, a ticket per change | `tickets.branch`, `land.used` |
| 3 | Model | a grimble model parses and owns every top-level source dir; `grimble check` clean | `model.parses`, `model.owns_all`, `grimble.check_clean` |
| 4 | Prove | every model goal and scenario is bound to evidence; locked dependencies are vetted; doc links exist for modelled symbols | `vmodel.verified`, `vet.clean`, `drift.rows` |
| 5 | Release-grade | independent approval configured (attesters or listed reviewer agents), release scope declared, crunk when UI files exist | `approval.configured`, `release.scope`, `crunk.clean_if_ui` |

**Ratchet only goes up.** `frob check` compares `[adoption].level` at the base ref with the working tree: lower is Error `ADOPT-REGRESS` unless the lowering carries an approved waiver (section 5). Raising is free and one command (`frob init --level N`, which refuses unless every predicate of N holds today, so the file never lies). A predicate that stops holding at the declared level is `ADOPT-REGRESS` naming the predicate and the command that restores it. `frob next` shows, for a repo without `[adoption]`, the level it would pass today and the one command that locks it in (`frob init --level N`): this is the opt-in offer, itself a gap (ADOPT000).

## 5. Waivers and dismissals ride the ack engine

Two actions, two tiers, both the existing `[[approval]]` row (IA 6):

| Action | Command | Tier | Stored |
|---|---|---|---|
| "This gap does not apply here" (not opted in) | `frob ack adopt:ADOPT003 --reason "no third-party deps" [--until DATE]` | `self` | a `frob.lock` row, class `adoption`, with a fingerprint of the detector's input bucket; resurfaces when the bucket changes (code size doubles, a new lockfile appears) or `until` passes |
| "We choose to lower or skip a requirement we opted into" | `frob approve adopt:skip:crunk --reason R --ticket T` | `review` (independent reviewer, IA 4; never the author) | row class `adoption-waiver`; listed by `frob status`; counted at release like IA's single-member override |

A waiver without a reason, a ticket, or an independent approver does not take effect and the finding stays (fails closed). `frob stale` lists adoption rows like any other drift row.

## 6. `frob next`: the one entry verb

Naming: `next` is added; `doctor` stays read-only environment health; `init` ends by printing `next`; `status` is the standing. Rejected: folding into `doctor` ("never fails on findings" and toolchain scope would be diluted) and into `check` (it must also work on a repo where nothing is installed). `grimble next` and `crunk next` are the same verb filtered to that product (shared macro, verb-cohesion G2).

```
frob next [--json] [--all] [--ci] [--for agent|human]
```

Reads: config, git refs, file lists, a cached last-check summary under `.frob/` (never runs a full check itself). Prints at most 3 steps, ordered by (1) regressions, (2) the cheapest step that reaches the next ladder level, (3) detected gaps by impact. `--all` lists everything. Exit 0 always; read-only and idempotent; works with no `frob.toml` (it is the verb that explains why, as `E-NO-CONFIG` does today in `first_run.rs`).

```
level 1 of 5 (declared 1) · 2 gaps · nothing failing
1. Model your code (47 .rs files, no .grmb)   frob init --with grimble      learn: grimble tutorial first
2. Request dependency vetting (Cargo.lock)    grimble vet                    learn: grimble tutorial vet
lock in your level: frob init --level 1       dismiss: frob ack adopt:ADOPT003 --reason "..."
```

`--json` is `gob.next/1` (listed by `--schema`): `{level, declared, regressions:[], steps:[{id, why, fact, command, topic, effort, product}], waived:[], dismissed:[]}`. **Agent-aware**: when `GOB_AGENT` or a known harness variable is set (the switch `frob agent` and `tutorial --for` share), text drops prose to `id, command, topic` lines, never prompts, and prints only commands that are non-interactive; steps that need a person at a terminal (`frob trust`, crunk `gallery triage`) are listed with `needs: human` so an agent hands them back instead of failing.

## 7. `init` scaffolds and the agent snippet

`frob init` today writes knobs, ignores `.frob/`, installs the ledger merge driver. It becomes the one front door, still idempotent, still `--dry-run`:

- `frob init --with auto` (the default) writes only files that **cannot fail the gate on day one**: `frob.toml` with `[adoption] level = 0` for an existing repository (a new, empty one gets `level = 1`), the CI step as a printed snippet (never edits workflows), and the agent block. `--with grimble|crunk|ci|all` adds the rest.
- **Draft grimble model from the code layout.** `--with grimble` writes `design/model.grmb` with one `node` per crate or package or top-level source dir and its `owns` globs, from `Cargo.toml` workspace members, `package.json` workspaces, `go.mod`, or top-level `src/*`; dependency edges from the manifests become declared `uses`. It writes no grants, no accepts and no exceptions (an agent-written `accept` needs independent approval, IA), only the keywords grimble accepts today, headed by a comment stating it is a generated draft. The repository stays at its declared level until a person or reviewer runs `grimble check` clean and raises it; the draft's findings are the ordinary SYS/COH ones, with the `fix` hint. `crates/grimble-arch` already derives structure from layout; whether it can feed the drafter is unverified.
- **Agent block.** `frob init --agent` (exists; extended) writes, or refreshes between `<!-- frob:agent-begin -->` and `<!-- frob:agent-end -->` markers, a snippet in `AGENTS.md` and `CLAUDE.md`:

```
This repo uses frob. Start with: frob next --json
Gate: frob check --summary    Explain a finding: frob explain <ID>
Pick work: frob ticket list --doable    Land: frob land <ticket>
Model/design questions: grimble tutorial first    Never edit *.lock by hand: frob ack
```

The block is generated from the command registry (every command in it passes `check_remedy`), carries a digest, and `frob stale` flags it when the registry moved (drift row class `generated`). Hand edits outside the markers are never touched.

## 8. Surfacing where users already look, and noise control

| Place | What shows | Mechanism |
|---|---|---|
| `check` summary footer | one line: `adoption: level 1 of 5, 2 gaps: frob next`; only when no Error is failing | `check_view` footer, from `next[]` |
| Refusals and errors | `E-NO-CONFIG`, `E-NO-MODEL`-style guards name `learn: <product> tutorial <topic>` | `RemedyCommand` gains an optional `topic`; every guard refusal in the registry must set one (test) |
| `--help` | epilog `See also: frob tutorial <topic>`, generated from verb metadata, so it cannot rot | one `topic` field per verb in the registry, used also by the verb-admission test |
| CI | `$GITHUB_STEP_SUMMARY` section `Adoption: level N, next steps`; no per-line annotations (gaps are not defects) | `frob check` when `GITHUB_STEP_SUMMARY` is set |
| Agent session | `frob agent hook` SessionStart answers with `next --json` (hook already fails open) | existing hook |

Noise rules: (1) the footer shows a gap **once per change**: a local, git-ignored `.frob/seen.json` keys `ADOPT id + input fingerprint`; `frob next` always shows everything (an explicit ask). (2) At most one footer line; never in `-q`; never in the JSON `findings[]`. (3) Dismissal is `frob ack adopt:ID --reason`, shared by the team in the lock. (4) `[adoption] hints = false` silences footer and CI summary (never `frob next`, never `ADOPT-REGRESS`). (5) Agent mode shows the footer every session start but only the top step, since an agent has no habituation.

## 9. Testing: a bank of fixture repos

`crates/frob/tests/fixtures/adoption/<name>/` holds a tree plus `expect.next.json`; the harness copies it to a temp git repo, runs `frob next --json` and `frob check --json`, and compares. Each fixture also asserts the exit code and that every `command` passes `check_remedy` and every `topic` exists.

| Fixture | Contents | Expected `next` | Exit of `check` |
|---|---|---|---|
| `bare` | empty git repo | `frob init` only | 3 (`E-NO-CONFIG`, existing) |
| `docs-only` | markdown, no code | ADOPT009 not raised (no symbols); `frob init` | 3 |
| `rust-only` | workspace, no tests, no CI | ADOPT001, ADOPT003 | 0 |
| `rust-tests` | adds 100 tests | ADOPT001, ADOPT003 (ADOPT002 waits for a model) | 0 |
| `rust-tests-ci` | adds a workflow with no check step | ADOPT004 first | 0 |
| `ui-only` | tsx and css | ADOPT007 | 0 |
| `agent-repo` | `.claude/` and `AGENTS.md` | ADOPT006 | 0 |
| `partial` | `level = 3` declared, model deleted | regression `model.parses`; command restores | 1 (`ADOPT-REGRESS`) |
| `partial-waived` | same, with an approved waiver row | no regression, listed under `waived` | 0 |
| `full` | level 5, every predicate true | `next` empty, "nothing to do" | 0 |
| `dismissed` | ADOPT003 acked with a reason | absent; resurfaces in `dismissed-stale` when the lockfile bucket doubles | 0 |

Property tests: (a) **heuristic never fails**: for every fixture without `[adoption]`, `frob check` exit equals the exit with all `ADOPT` rules off; (b) **determinism**: two runs give byte-equal `next`; (c) **noise**: the footer prints once, is silent on a second run, reprints after the fact fingerprint changes; (d) **agent mode** emits no prose and no interactive command; (e) a detector over budget (50 ms on the largest fixture) fails the test.

## 10. Slices

| Slice | Content | Points | Needs |
|---|---|---|---|
| AD1 | `class: gap`, `next[]` in the check document, the `ADOPT` family with four detectors (001, 003, 004, 007), rule pages, `check_remedy` test | 5 | none (built: rule pages ADOPT001, 003, 004 and 007, tests crates/frob/tests/it/adoption_gaps.rs) |
| AD2 | `frob next` (text, `--json`, `gob.next/1`, agent mode), `grimble next`, `crunk next` over the shared macro | 5 | AD1 (built: crates/frob/src/next_cmd.rs, crates/grimble/src/next_cmd.rs, crates/crunk/src/next_cmd.rs over crates/gob-product/src/next_cmd.rs) |
| AD3 | fixture bank and property tests (a) and (b), eleven fixtures | 3 | AD2 (partial: eight fixtures in crates/frob/tests/fixtures/adoption with properties (a) and (b) in crates/frob/tests/it/adoption_fixtures.rs; the other three wait on AD5 level 5 and AD6 waiver rows) |
| AD4 | footer, `topic` on refusals and `--help` epilogs, CI step summary | 3 | AD2 (mostly built: the Next, Learn and Example crumbs in crates/gob-cli/src/crumbs.rs) |
| AD5 | `[adoption]` ladder, predicates, `ADOPT-REGRESS`, base-ref ratchet, `init --level` | 5 | AD2 (partial: `[adoption] level`, rule `LADDER001`, predicates of levels 0 and 1 and the base-ref ratchet landed under ticket 01MA567V9PQ0KZY3ARC2VS2NWF, level 2 under 01MA5HPV1SY00HT06BKTEWB76D; levels 0 to 4 are built in crates/frob-check/src/ladder.rs (`MAX_LEVEL` 4) and `frob init --adoption-level N` exists; level 5 remains; waivers landed with AD6) |
| AD6 | dismissal and waiver rows (`ack adopt:`, `approve adopt:skip:`), `.frob/seen.json` noise state (built: crates/frob/tests/it/dismiss.rs) | 3 | AD5, drift-lock DL3, IA reviewer path (done, ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8; decisions in section 11) |
| AD7 | `init --with` scaffolds, draft model from layout, agent block with digest | 5 | AD2 |
| AD8 | remaining detectors (002, 005, 006, 008, 009, 010) and `ADOPT-CLAIM` | 5 | AD1, AD5 (partial: 006, 009 and 010 are built, 006 and 009 under ticket 01MA51K4DADE0MDE59KV7BYHH7, and 002, 005, 008 and `ADOPT-CLAIM` are not built; decisions in section 11) |

Total 34. **Cheapest cut: AD1 + AD2 + AD3 (13 points)**: four detectors, `frob next`, the fixtures; read-only, nothing can fail a build, and it already answers "the user did not know". AD4 (3) is the next cut because it puts the hint where users look. Everything that can fail a build (AD5, ADOPT-CLAIM) waits until the gaps have been seen in real use.

## 11. Owner decisions (with defaults)

Evaluation decisions for levels 2 and 3 (2026-12-18, ticket 01MA5HPV1SY00HT06BKTEWB76D). A predicate that cannot be evaluated (git fails, the ledger config is unreadable) counts as unmet, so the finding fires rather than the level being trusted.

- `tickets.branch` holds when the ledger ref (`[tickets] branch` in orphan mode, else the configured ref) resolves locally or as its `origin` remote-tracking twin. A clone that has fetched neither fails it.
- `land.used` is read as "the history shows the landing path was used": a commit among the newest 500 of the `[check] base` ref names a ticket (a ULID after `ticket ` or `~`, which includes a `Frob-Ticket:` trailer). Safest reading: the doc does not say how `frob land` leaves a trace, and a ticket-less history never satisfies it; it does not prove every change had a ticket (that stays a PM-rule fact).
- Level 3 (ticket 01MADSN5E16BKQXRY16NQCBRDF) runs `grimble check` once in process and reads three facts. `model.parses`: at least one `.grmb` file and none refused by the parser. `model.owns_all`: no standing SYS001 (any severity); this is stricter than "every top-level source dir" because it covers every walked file, chosen because it needs no definition of a source dir and fails closed. `grimble.check_clean`: no standing Error finding (an Unresolved one does not count, as a missing tool is not a fact about the repo). A grimble run that cannot be made counts every one as unmet.
- Level 4 (ticket 01MADW6FRVTZN0QQQ2RADX9Y5C) reads the same one in-process `grimble check` (run with the `[check] base` ref so VET001 and VET003 diff the lockfile) plus the `frob-ack` rules. `vmodel.verified`: no standing `VMOD` finding of any severity; the doc says "every model goal and scenario is bound to evidence", and the VMOD family is where an unbound or insufficiently evidenced goal is reported. A model with no vmodel entities holds it vacuously. Crunk `SCENE` rules are not part of it (they belong to the crunk product). `vet.clean`: no standing `VET` finding of any severity (an Unresolved one is an unmet claim, stricter than `grimble.check_clean`); a repository with no lockfile has nothing to vet and holds it. `drift.rows`: the doc says "doc links exist for modelled symbols", which cannot be decided symbol by symbol, so the strict reading is at least one well-formed `frob:doc` binding and no standing `DRIFT` finding of any severity (a repository with no binding does not hold it). Level 5 stays refused (LADDER001) until specified: `release.scope` has no matching key in `[release]` (`products` is the nearest), and `crunk.clean_if_ui` needs a crunk run `frob-check` does not link.

AD6 decisions (2026-12-23, ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8). Where section 5 left a point open, the safest reading was taken.

- A dismissal needs an open gap: `frob ack adopt:ID` refuses a rule that is not a gap now (it names the open ones), so a typo or a stale habit records nothing. A reason is required; `--until YYYY-MM-DD` is optional.
- The bucket is hashed by magnitude, not exactly: ADOPT001 and ADOPT007 move when the file count crosses a power of two ("doubles"), ADOPT003 when the set of lockfile names changes, ADOPT004 when the set of workflow file names changes. One new file never resurfaces a gap; a forged or empty fingerprint never silences one.
- A waiver takes effect only through `[adoption] skip = [{ capability, reason, ticket }]` in the working-tree `frob.toml` (all three non-empty) plus an approval row whose fingerprint is the hash of exactly those three fields; editing any of them voids the approval.
- The approver is judged under the **base ref's** policy (a principal in `[approval]` or `[evidence] attesters` there), so a branch cannot add its own reviewer, and must not be an author of `frob.toml` by commit history. A shallow clone sees fewer authors, which weakens that check; it stays as strict as the history available.
- The tier is at least `review` whatever the policy says (the policy may raise it, never lower it). An agent session cannot satisfy it alone (`gate_session`).
- `capability` covers its own name and `capability.` predicates (`ci` waives `ci.runs_check`). The special capability `level` waives one lowering of `[adoption] level`; its fingerprint pins "level was -> now|removed", so it cannot be reused for a deeper lowering.
- `.frob/seen.json` is local and git-ignored, keyed by rule to bucket fingerprint. The footer prints a gap once per bucket, never under `-q` or `--json`; `frob next` ignores it and always lists every open gap, plus `dismissed` and `waived` lines. `[adoption] hints = false` silences the footer only.
- Not done here: `frob status` and `frob stale` do not yet list adoption rows, and releases do not yet count waivers like the single-member override.

AD8 decisions, detectors ADOPT006 and ADOPT009 (2026-12-23, ticket 01MA51K4DADE0MDE59KV7BYHH7). The table in section 2 left both loosely worded; the conservative reading was taken. Still open under AD8: `ADOPT-CLAIM` (ADOPT002, 005 and 008 landed under ticket 01MB8VE73VJFRH6WVGGMVSF1RF: see the three decisions after the ADOPT009 line below) (ADOPT010 landed under ticket 01MB75HPDAJYRGMSYN0V5Q24X3: a version-looking tag in `.git/refs/tags` or `packed-refs`, `N.N` after an optional prefix, and no `[release]` table in `frob.toml`; "exit criteria" is not read because milestone criteria live in tickets; bucket: tag count by magnitude).

- ADOPT006 harness set: `.claude/`, `AGENTS.md`, `CLAUDE.md` and `.cursor/` (a `CLAUDE.md` alone counts, since `frob init --agent` writes it). "No `frob agent install`" cannot be read: those hooks live in the user's home, so the detector never sees them and never claims them. The gap is answered only by project files `frob init --agent` writes: the `frob:agent-begin` block in `AGENTS.md` or `CLAUDE.md`, or a `frob` entry in `mcpServers` of `.claude/settings.json`. A malformed settings file counts as not wired, so the gap speaks and the command repairs it. Bucket: the set of harness names.
- ADOPT009 symbols: "names code symbols" is read without a symbol index. A symbol is an inline single-backtick span outside fenced blocks that is `a::b`, `f()`, `snake_case` (an underscore, over three characters) or `CamelCase` (two or more capitals); words, flags, paths and commands are not. It speaks at ten or more distinct symbols across the first 200 markdown files (256 KiB each), only when a code file exists (so `docs-only` stays silent, as the fixture table says), and only when no markdown or code file (first 4000, 256 KiB each) contains the text `frob:doc`. Any link anywhere silences it: the gap is "you have none", and a repository with a few links is already on the drift path. The command is `frob stale` as listed; because it only lists drift, the topic `frob tutorial drift` is the real remedy and the fact sentence says what a link is. Bucket: the symbol count by magnitude.
- ADOPT002: "tests found" is at least three test files by name (under `tests/` or `test/`, or `*_test.*`, `test_*`, `*.test.*`, `*.spec.*`); "a model exists" is any `.grmb` file; "bound" is any `verified_by` in the first 400 models or an `[[evidence.runner]]` in `frob.toml` or `grimble.toml`. No parsing. The topic is `grimble tutorial vmodel` (there is no `verification` topic). Bucket: test count by magnitude.
- ADOPT005: "active" is more than one author email, or an agent `Co-Authored-By` trailer (Claude, Copilot, Codex, Gemini, Cursor, Aider, Devin), within the last 100 first-parent commits read through gix. The tickets branch is `[tickets] branch` (default `frob-tickets`), local or on any remote; a `[tickets] ref_mode` other than `orphan` never speaks. Bucket: author count capped at 2.
- ADOPT008: the detector never runs a check. An unscoped `frob check` saves `{errors, top_rule}` of its live Error findings to `.frob/last-check.json` (local, git-ignored); the gap speaks when `errors > 0` and `frob-baseline.toml` does not exist, and names `frob baseline adopt <top_rule>`. Until a check has run there is no tally and it is silent. Bucket: error count by magnitude.
- Both are gaps only: no severity, never baselined, `[rules.ID] severity = "off"` dismisses, `frob ack adopt:ID` dismisses with a reason. Every gap carries a verified command and an existing tutorial topic, checked by the shared remedy and topic tests.

| # | Decision | Default |
|---|---|---|
| AD-1 | Gaps are a class outside severity, in `next[]`, not a third severity | yes |
| AD-2 | Never fail on a heuristic; fail on declared intent without backing and on regression of an opted-in level | yes |
| AD-3 | Opt-in is an explicit `[adoption] level`; existing repos get none, new repos from `init` get 1 | yes |
| AD-4 | Lowering a level or skipping a capability needs an independent approval (`review` tier) with reason and ticket | yes |
| AD-5 | `frob next` is a new verb; `doctor` stays read-only environment health | yes |
| AD-6 | `init` default is `--with auto` (safe files only); the draft model needs `--with grimble` | yes |
| AD-7 | A dismissed gap is a committed `ack` row (team shared), resurfacing when its input bucket changes | yes |
| AD-8 | Footer on by default, once per change, off by `[adoption] hints = false`; never silences regressions | yes |
| AD-9 | `strict_adoption` exists as an owner-set switch, never default | yes |
| AD-10 | The ladder has six levels (0 to 5) as in section 4; the predicate names are final only after AD5 | yes, adjustable |

Not verified: no code or command was run; the `check` document and `RemedyCommand` shapes are read from design pages, not source; whether `frob init --agent` already writes an AGENTS snippet, whether `grimble-arch` can draft a model, and whether `frob.toml` rejects an unknown `[adoption]` table today (it must, by unknown-fails-closed, so AD5 adds it to the schema first) were not checked; the 50 ms budget and the detector facts are design targets.
