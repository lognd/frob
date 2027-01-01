# CLI contract, diagnostics and GUI

> **Status:** current | **Owner:** frob | **Decisions:** D78, D36 | **Audience:** contributor

The command-line contract (part 1), the diagnostics and fixes it renders (part 2), and the stateless GUI
over the same handlers (part 3, draft, milestone 2 or later). Merged from the former cli.md, diagnostics.md
and cli-contract.md.

## 1. CLI contract and verb surface

Provenance: written under T-0001 (a v1-format id that migrates with an alias). Inputs: notes/v1/cli-surface.md (51 verbs, 243
parser nodes), notes/v1/agent-usage.md (36,610 agent calls over 34
days; 30,467 process calls over 13 days).

### 1.1 What the usage data says

- Concentration: 14 verbs are 79 percent of agent calls (check, land,
  show, evidence, scope, new, done-report, work, body, start, metadata
  setters, promote). 20 verbs cover 99 percent. Six ticket verbs and
  nine top-level verbs were never used.
- Exit codes are overloaded: `check` exits 1 on 98 percent of calls and
  `verify status` on 88 percent, meaning "findings exist" or "not
  ready", not "tool failed". Agents cannot tell the two apart.
- Half of failures are blind retries with identical arguments; `work`
  on an already-started ticket errors instead of returning the lease.
- Draft ids cost 958 promote calls at 62 percent failure, 59 hand
  repairs, and 100 "exists only on this branch" refusals.
- Half of all process invocations were `land --status` polls (v2 has no
  land status to poll: `land` is synchronous, section 1.3).
- Metadata ceremony: 3,149 one-field setter calls at 5 to 13 s each.
- `--json` on 3 percent of calls; agents scraped text with grep, tail,
  sed. The most common line agents saw was an informational notice
  prefixed "ERROR:".
- 8 percent of agent calls were `--help`; 2,642 usage dumps.

### 1.2 Output contract

Every verb, every time:

```json
{"verb": "ticket.update", "already": false, "ok": true, "data": {...},
 "findings": [], "warnings": [], "error": null, "schema_version": 1}
{"verb": "ticket.start", "already": false, "ok": false, "data": null,
 "findings": [], "warnings": [],
 "error": {"code": "E-LEASE-HELD", "message": "...",
           "remedy": "frob work --here ~6C0D1E2 --wait 60",
           "retryable": true},
 "schema_version": 1}
```

- The envelope is `gob_diagnostics::Envelope` (`ok`, `data`,
  `findings`, `warnings`, `error`, `schema_version`); `gob-cli` wraps it
  with two fields in front, `verb` (the dotted verb path) and `already`.
  A success may carry `next_command` (a `RemedyCommand`, set with
  `Payload::with_next`), omitted when absent; the text view prints it as
  one final `next: <command>` line, in place of the product presenter's
  line. `init` (all three products), `ticket new`, `ticket list`,
  `ticket list --doable`, `board`, `land`, `status`, `status --view stats` and `refresh` set
  it, and an empty list or board names `frob ticket new` (DS7 of
  discoverability.md). The fields `elapsed_ms`, `retry_after_ms` and `holder` shown in
  earlier drafts are not modelled yet; frob-lease adds the holder and
  retry hint, and `elapsed_ms` is Milestone 2 or later (D36).
- Output is chosen by `--format json|text|auto`; `auto` (the default) is
  JSON when stdout is not a TTY and text when it is. `--json` and
  `--text` are aliases of `--format json` and `--format text`. Text
  rendering is a view over the same envelope, so nothing exists in text
  that is absent from JSON.
- A verb whose gate fails with findings (`check`, exit 1) returns `ok`
  false with every finding as a structured record in `findings`, the
  verb `data` kept, and a one-line `error.message` summary; the finding
  lines are text-view detail only (`CliError::Findings`). Sibling
  products keep the `ok` true document-on-exit-1 form (`CliError::Gate`).
- Exit codes are one table, implemented as `gob_diagnostics::RefusalClass`
  (`DomainNegative` 1, `UsageError` 2, `GuardRetryByWaiting` 3 with
  `retryable`, `GuardNeedsAction` 3, `Timeout` 3 with `retryable`,
  `Internal` 4); `ExitCode` converts to `i32` because the crate may not
  name `std::process`, and the `frob` binary builds the process exit.
  Agents branch on the code, not on prose.
  `retryable` means exactly one thing: the same argv may succeed later
  without any other action by the caller.

| Code | Class | `retryable` | When | Examples |
|---|---|---|---|---|
| 0 | ok | not present | the verb did what was asked; domain states that are answers are not failures | `check` with findings and no `--fail-on` (and no required Unresolved, see below); an idempotent repeat (`already: true`); `cycle assign` within capacity; `forecast` below `min_history` (reported as Unresolved with the sample count) |
| 1 | domain negative | false | the caller asked for the verb's yes/no answer as an exit code and the answer is no | `check --fail-on error` (or `[check] fail_on`) with a finding at or above the level; `check` with a required Unresolved finding under `[check] fail_on_unresolved`; `test run` when a selected test fails |
| 2 | usage | false | bad flags, unknown verb, input that fails its schema | `E-USAGE` with did-you-mean |
| 3 | guard, clears by waiting | true | a guard that clears without caller action; `retry_after_ms` is set | `E-LEASE-HELD` (holder named), land lock held, ledger CAS lost after `[git] cas_retries`, `E-WAIT-TIMEOUT` (a `--wait <secs>` expired before the lock freed) |
| 3 | guard, needs action | false | a guard that needs the caller to change something; `remedy` is the exact command | `ticket close` with missing evidence (`E-CLOSE-EVIDENCE`), dirty root, `E-STATE-TRACKED` (git tracks a state or cache directory), empty scope, `cycle assign` over capacity (remedy `--over-commit --reason`), `land` whose check failed (`E-LAND-CHECK`), stale plan token (`E-PLAN-STALE`), a file changed between `check` and `check --fix` (`E-FIX-STALE`, remedy rerun `frob check` then `--fix`) |
| 4 | internal error | false | a bug, with a report path in the envelope | `E-INTERNAL` |

- `E-NO-CONFIG` (exit 3, guard that needs action) is what a verb that
  reads `frob.toml` gets when the file is absent. The remedy is `frob
  init` inside a git work tree, or `git init` first when the directory
  is not in one. The verbs that work without `frob.toml` are `doctor`,
  `init`, `schema`, `config show`, `config sync` and `ledger merge`, plus
  `--help` and `--schema` on any verb.
- There is no "job failed" class in milestone 1: `land` is synchronous
  (D25, as amended by D137: the train driver also runs in the foreground), so a failed check inside `land` is a guard that needs action.
- The environment never changes the exit contract. The earlier CI
  environment switch is gone: set `[check] fail_on` in `frob.toml`
  (materialized, docs/design/shared/architecture.md section 1.6) or pass `--fail-on <severity>`.
- Unresolved and the gate (the one mechanism; docs/design/shared/rules.md section 4 step 8,
  charter.md, grimble/grmb-spec.md 20.2 and universal-model.md
  4.2 refer here). `Unresolved` is a finding severity orthogonal to the
  `Error` threshold (`error` or `none`): `--fail-on` and `[check] fail_on`
  never count it. A materialized knob `[check] fail_on_unresolved =
  "required" | "never" | "all"` (default `"required"`) adds a second
  test to the gate: under `"required"`, a finding that is Unresolved and
  marked `required` fails the gate with exit 1 (a negative domain
  answer), never exit 3, which stays reserved for refusals; `"all"`
  fails on any Unresolved and `"never"` on none. The required
  Unresolved findings are five (`sibling_missing`, `annotation_required`,
  `zero_subjects`, `evaluation_failed` and `tool_failed`): (a) a configured sibling
  product that is unusable, in any of five reasons, all required:
  `absent` (not installed), `incompatible` (`--json` with another
  `schema_version` or a different `[compute]` digest), `failed` (exit 2,
  3 or 4, a failure envelope or a spawn error), `timeout` (`[check]
  sibling_timeout_secs` elapsed) and `malformed` (stdout not exactly one
  schema-valid document, or over the output cap), reported as one
  `SIB001` per product (docs/design/shared/sibling-contract.md section 6);
  `[check] require_siblings`, default true, is what makes a configured
  sibling required; (b) an `annotation-required` opaque on the public
  surface when `[compute]` requires the declaration (universal-model.md
  4.6); (c) a rule flagged `must_measure` that examined zero subjects;
  (d) `evaluation_failed`: a rule that could not be evaluated (an unreadable
  ledger, config or milestones), so its silence is not a pass; (e) `tool_failed`:
  a configured tool stage that could not run, exited abnormally, or printed
  output its parser cannot read; (f) `unreadable_file`: a tracked file the
  gates could not read (`READ001`), named by path.
  Every other Unresolved is reported, counted in the summary, and does
  not fail under `"required"`. The `required` mark travels on the
  finding record and in sibling JSON, so frob applies it to a sibling's
  findings without re-deriving it. Landed state: `gob-diagnostics`
  (`exit.rs`) skips Unresolved today; changing it is the first item of
  build-test-ci.md Milestone 2.
- `grimble ack --grants --reason TEXT` approves capability grants. A new
  `may` atom, a broader `at` selector (or a node whose `owns` grew under a
  whole-node grant) and a new node grant are findings (CAP005, Error) until
  an approval is in `grimble.grants.toml`; narrowing or removing a grant
  needs none, and the next ack prunes the approval of a gone grant. The
  verb refuses without a person at a terminal or with an agent marker set
  (`E-ATTEST-NOT-HUMAN`) and when git `user.email` is not in frob.toml
  `[evidence] attesters` (`E-ATTEST-NOT-ATTESTER`; an empty list means nobody
  may). The check is a snapshot against the ledger, not a diff against git,
  so a merge commit is judged on the merged result and a renamed node is a
  new identity that needs a re-ack. It is opt-in: a repository with no
  `grimble.grants.toml` raises nothing, the first `ack --grants` creates it,
  and deleting it turns the check off again, as deleting `grimble.lock`
  does. An approval whose attester has left the list counts as none.
- `grimble shrink` is dry-run by default: it prints a diff that removes each
`may` grant CAP002 reports as declared-unused (Exact absence only) and
writes nothing until `--apply`. Each proposed removal carries the
`excuses ATOM because="..."` clause to write instead when the grant is
kept on purpose. The verb is implemented (`crates/grimble/src/shrink_cmd.rs`) over the
planner `grimble_bind::shrink::plan_with_owns`. It also proposes
`owns "<dir>/**";` clauses (`owns_additions`) for each directory SYS001 reports
unowned, written beside the `owns` clauses of the node whose selectors share the
longest directory prefix; a directory no node is near is listed under `skipped`.
An interactive excuse prompt is not implemented yet.

`frob check` merges sibling findings under this same contract; crunk
  and grimble adopt it (crunk's v1 0/1/2 contract maps onto it: exit 1
  only through `--fail-on`).
- `--schema` on any verb prints the bare JSON schema of that verb's
  data payload (not of the envelope or its inputs) and exits; `frob
  schema` dumps all. Generated from the handler types. `--schema` waives
  every required positional and flag of the verb (the root rebuilds the
  clap tree with arguments optional when argv carries `--schema`), so
  `frob work --schema` prints the schema and exits 0.
- Every error names the exact corrected command in `remedy`.
- Every error carries the command to run next as data in
  `error.next_command` (a `gob_diagnostics::RemedyCommand`: `product`,
  `verb` words, `flags` as `{name, value}` with `value` null for a
  switch, and `args`). When the remedy is a command, `remedy` is its
  rendering (`product verb args --flag value`). A usage error with no
  did-you-mean verb gets the verb's (or verb group's) registry `example`
  as `next_command`, and its text as `error.example`; any other error
  that names no command gets `<product> next`. `next_command` is omitted
  only when `requires_human` is set (an agent stops there) or the
  product has no `next` verb. The human text prints `example:` for a
  usage error and `next:` when there is no `remedy` line.
  `Cli::check_remedy` validates a `RemedyCommand` against `verb_flags()`:
  the verb path must exist and accept every flag it names, so a test can
  prove a quoted remedy is runnable.
- No prefix abbreviation of flags (clap `infer_long_args = false`);
  did-you-mean on unknown verbs and flags. A did-you-mean verb becomes
  the remedy only when it is within one edit per four typed characters
  (plus one) of the word typed, so a far match (`next` -> `export`) is
  never offered as the command to run; it is placed under the verb group
  it was typed in (`ticket shox` -> `ticket show`).
- A verb path may have any number of words (`ticket show`, `graph why`,
  `ticket evidence add`): the `gob-cli` command tree nests one clap
  subcommand per word. `ticket evidence add|list|fetch` are three real
  verbs with their own `--help`, `--schema` and verb names
  (`ticket.evidence.add` in the envelope).
- `--dry-run` is a per-verb opt-in declared in the verb's metadata
  (`#[derive(Command)]`), not a global flag; a verb that does not opt in
  rejects it as a usage error.

### 1.3 Verb semantics

- Idempotent mutations: repeating a request that already holds returns
  `ok: true, already: true` and exit 0. `work` and `work --here` are
  idempotent only for the same holder (actor plus worktree path): the
  holder gets the existing lease and worktree back; any other caller
  gets exit 3 `E-LEASE-HELD` naming the holder. `new` creates a distinct
  ticket unless the call carries `--idempotency-key K` (stored on the
  created event; the same key returns the same ticket) or is an
  identical full request (same type, title, body, scope and links);
  two tickets with the same title and different bodies are two tickets.
- Worktrees: `frob work <ticket>` creates `../<repo>-wt/<handle>` (the
  parent is `[worktree] dir`, default `../{repo}-wt`; `<handle>` is the
  `~handle` without the `~`, which git refs forbid) on branch
  `ticket/<handle>`, records that path in the lease, and on a repeat by
  the holder reuses the worktree found through the lease (or, if the
  lease is gone, through the branch name). `frob work --here` (hidden alias `start`) takes the
  lease for the current checkout and records that checkout's root as the
  holder path, and pins the commit it started from on the lease (`base`, the
  first pin is kept). `frob check --ticket` diffs against that base (an explicit
  `--base` wins, `[check] base` is the fallback), and `frob test run --base <rev>`
  uses it when `<rev>` is the current HEAD. An unknown key in `frob.toml` is
  refused with `E-CONFIG` by `init`, `doctor` and `check` alike. `frob work --next` takes no ticket: it picks the best
  doable ticket, claims it, and when the claim race is lost or the
  ticket is leased or not workable it re-queries and tries the next
  candidate (at most 8 attempts, never waiting). When nothing is
  claimable it refuses with `E-NO-DOABLE-TICKET` (remedy `frob ticket
  doable`). `--next` conflicts with a ticket argument and with `--here`.
  `work` and `start` first probe the remote within `[sync] foreground_budget_ms`
  and refuse `E-SYNC-STALE` (remedy `frob remote refresh`) when the cached view is
  older than `[sync] stale_error`; `--offline --reason TEXT` claims without
  syncing, logs the reason and returns it in a `W-SYNC-OFFLINE` warning.
  `frob work <ticket> --anyway --reason TEXT` is the escape valve over
  another clone's claim (`E-CLAIM-LOST`): nothing is pushed and no claim
  transfers; the work proceeds, optionally limited to `--anyway-scope
  GLOB` (repeatable, replaces the ticket scope for the lease), and a note
  on the ticket records the reason, scope and an expiry (`--anyway-days
  N`, default 7). `land` shows `worked over the claim on <branch>:
  <reason>`, flagging an expired escape.
- Acceptance: `ticket update <id> --add-acceptance TEXT` (repeatable,
  the text is taken whole, commas included), `--remove-acceptance N`
  (repeatable, 1-based as `show` and `brief` number them) and
  `--clear-acceptance`; each command writes one `field` event carrying
  the old and new lists and an index map (frob/tickets.md section 2.4), and
  removing a criterion that has bound evidence reports that evidence.
- Batching: `ticket update <id> --set priority=high --set points=3
  --add-label x --link blocks:01J9QKX3M8Z4T7N2V5B6C0D1E2` is one commit,
  one lock. `frob batch` (Milestone 2 or later (D36)) reads JSON lines
  of verb calls from stdin, accepts only ledger-only verbs (`ticket
  new|update|link|unlink|comment|body|accept`), and is all or nothing:
  one lock, one commit, and any failing line aborts and writes nothing.
  Verbs with side effects outside the ledger (`work`, `land`,
  `check --fix`) are refused inside a batch.
- Preview: `--dry-run` on the mutating verbs that opt in returns the planned
  changes in the same envelope in milliseconds and a `plan` token. A
  plan token is the BLAKE3 digest of the request, the inputs it read
  and the planned diff; it is stored nowhere. `--apply <plan>`
  recomputes the digest and refuses with `E-PLAN-STALE` (exit 3, needs
  action) if any input changed.
- Waiting: `land` is synchronous and prints LAND-PROOF; there are no
  job records and no job verbs in milestone 1 (D25; the land train of D137 adds per-ticket queue files, not jobs). `--wait <secs>` on
  `land` and on lease-taking verbs bounds lock acquisition only; when it
  expires the verb exits 3 `E-WAIT-TIMEOUT` with `retryable: true`. If
  jobs ever exist they arrive with the daemon and a job store under
  `.git/frob/jobs/`. No polling loops.
- `check --ticket <id>` adds the ticket's scope-and-lease context and
  narrows per-file rules to the ticket's files plus `[check]
  ticket_hops` hops of dependents (docs/design/shared/rules.md section 4 is the single
  definition). The text view leads with findings on paths in the
  ticket's diff (the same branch-changes set SCOPE001 judges), always
  prints errors, required and gate-failing findings in full, and folds
  the rest into one count line per rule and severity; `-v` lists them
  all and `--json` is unchanged (every finding present).
- `ticket evidence add --ref` (~XR3342F): the value is taken whole even
  when it starts with `-`. For `nextest` it is the filter arguments for
  `cargo nextest run`; for `command` it is the command line. Both are
  tokenized with POSIX shell quoting and never reach a shell: whitespace
  separates words, `'...'` is literal, `"..."` honours backslash only
  before `"`, `\`, `$`, backtick and newline, and an unquoted backslash
  escapes the next character. No expansion happens (`$`, `|`, `;`, `*`
  and `#` are ordinary characters), and the words go to the tool as an
  argument vector. An unterminated quote or a trailing backslash is a
  usage error (exit 2, `E-EVIDENCE-REF`) and records nothing. `file`
  takes the value as a path, untokenized.
- Reads never take locks or commit; they are served from the index.

### 1.4 Verb surface

#### 1.4.1 Verb admission (D104)

A verb exists only for its own effect (it writes something), its own
policy (semantics of its own, such as the board's WIP limits shared with
PM013 or doable's lease-aware dispatch order) or its own object (a noun:
cycle, release, lease). A different presentation of an existing query is a
flag (`--tree`, `--brief`, `--format md`, `--live`), never a verb; an
analysis of an object lives under that object's noun; each metric family
and each forecast is computed in exactly one place and only displayed
elsewhere. The v1 usage data (section 1.1: six ticket verbs and nine
top-level verbs never used) is the reason. A test fails when a registered
verb has no row below naming its justification (effect, policy or object).
Removed verbs keep a hidden alias for one minor release, then go.

One table is the source of truth: every verb, the product that ships
it, the crate that owns the handler, whether a repeat of the same
request is safe, the exit codes it can return (table in section 1.2), and
the milestone that builds it (D36), and the justification (`effect:`, `policy:` or `object:` and the reason, D104). The test `crates/frob-docgen/tests/it/verb_admission.rs` fails when a registered verb has no row, when a row has no justification, or when a milestone 1 row names a verb that is not registered. Verbs marked 2 are designed here and
described in their own files, and are Milestone 2 or later (D36).

| Verb | Product | Crate | Idempotent | Exit codes | M | Justification |
|---|---|---|---|---|---|---|
| `init` | frob | frob (bin) | yes, adds only missing knobs; a missing `[tickets] ref` is written as `refs/heads/<default branch>` and a missing `[check] base` is that default branch: the remote HEAD of `origin` when present, else a local `main`, else the checked-out branch (an unborn branch counts, a detached HEAD is refused with `E-DETACHED-HEAD`); `--ledger-ref refs/heads/<branch>` overrides the ref; `config sync` detects both the same way; an existing value is never changed; the merge driver is written as bare `frob` only when `frob` on PATH (resolved without a shell) is the running executable (same canonical path, else same version), otherwise as the running executable's absolute path, and the output says why; `--driver-command TEXT` overrides; an existing driver that resolves to the running frob is left alone, one that resolves to a different frob is reported and rewritten only with `--fix-driver` | 0 2 3 4 | 1 | effect: writes frob.toml knobs and the ledger merge driver |
| `doctor` | frob | frob (bin) | yes; reports a ledger merge driver that resolves to a different frob than the running one (or to nothing) with the exact fix command (`<running frob> init --fix-driver`); reports each sibling binary (`siblings`: location `beside-frob`, `path` or `absent`, its version, and a second copy with a different version, D87); reports each corrupt lease file (`leases.corrupt`: path and parse error) as a warning with its remedy; `--fix` installs the merge driver and moves corrupt lease files aside as `<name>.toml.corrupt` (`leases.quarantined`), never deleting them | 0 2 4 | 1 | effect: with `--fix` writes the merge driver and quarantines corrupt leases |
| `next [--all] [--ci] [--for WHO]` | frob | gob-product (`next_verb!`) over gob-check adoption detectors | yes, read-only; prints at most three adoption steps (all with `--all`), works without `frob.toml` (adoption.md section 6) | 0 2 4 | 1 | object: the adoption gaps of the repository, the one entry verb that says what to do next |
| `doctor --languages` | frob | frob (bin) | yes, read-only; prints per-language fidelity level, capability precision and the rules that are NotApplicable once per language (universal-model.md 3.3, 4.2) | 0 2 4 | 2 | object: the language fidelity report of the doctor noun |
| `init --ci` (open question, docs/design/grimble/rule-families.md section 3.5) | frob | frob (bin) | yes, adds only missing files | 0 2 4 | 2 | effect: writes the CI workflow files |
| `audit --online` (open question, docs/design/grimble/rule-families.md section 3.5: the online action-currency and advisory check) | frob | frob-check | yes, read-only | 0 2 3 4 | 2 | object: the audit of action currency and advisories |
| `config show --effective` | frob | gob-config | yes, read-only | 0 2 4 | 1 | object: the effective configuration |
| `config sync` | frob | gob-config | yes | 0 2 4 | 2 | effect: writes the detected config knobs |
| `doc remap` | frob | frob (bin) | yes | 0 2 3 4 | 2 | effect: rewrites doc references to the anchors named in `docs/MOVED.toml` |
| `refactor list` | frob | frob (bin) | yes, read-only | 0 2 4 | 2 | object: the refactor noun; lists every pin a file move or symbol rename would break |
| `refactor move` | frob | frob (bin) | no, writes with `--apply` | 0 2 3 4 | 2 | object: the refactor noun; moves a file or directory and rewrites the text pins that name it |
| `refactor rename` | frob | frob (bin) | no, writes with `--apply` | 0 2 3 4 | 2 | object: the refactor noun; renames a symbol in place and rewrites the pins that name it |
| `schema` | frob | gob-cli | yes, read-only | 0 2 4 | 1 | object: the verb's published JSON schema |
| `ticket plan --from-design [--apply] [--findings]` | frob | frob (bin) | yes, an idempotency key makes a repeat return the first tickets | 0 2 3 4 | 2 | effect: creates the tickets planned from design clauses (dry run without `--apply`); `--findings` lists the anchors that cannot be mapped to a ticket |
| `clean` | frob | gob-cache | yes | 0 2 4 | 2 | effect: removes cache directories |
| `self update` | frob | frob (bin) | yes, a repeat when already current changes nothing | 0 2 4 | 1 | effect: replaces the running frob executable with the downloaded release |
| `migrate tickets\|directives\|config\|exceptions` | frob | frob-ledger | yes, skips what is imported | 0 2 3 4 | 2 | effect: imports v1 data into the v2 ledger |
| `exceptions list` | frob | frob-obligations | yes, read-only | 0 2 4 | 2 | object: the exceptions noun |
| `exceptions audit\|convert\|prune\|budget` | frob | frob-obligations | yes | 0 2 3 4 | 2 | effect: rewrites the exceptions store |
| `narrative move` | frob | frob-obligations | yes | 0 2 3 4 | 2 | effect: moves narrative text into a ticket |
| `rule test` (also `grimble rule test`) | frob, grimble | gob-rules | yes, read-only | 0 1 2 4 | 2 | object: the rule noun |
| `rule fix <RULE> <FILE> [--dry-run]` (also `grimble rule fix`) | frob, grimble | gob-product | yes, a second run finds nothing to change | 0 1 2 4 | 2 | effect: applies the rule's machine fixes to FILE in bounded rounds |
| `rule why` (also `grimble rule why`) | frob, grimble | gob-rules | yes, read-only | 0 2 | 2 | object: the rule noun |
| `batch` | frob | frob-ledger | yes, all or nothing | 0 2 3 4 | 2 | effect: applies many ledger writes atomically |
| `ticket new` | frob | frob-ledger | only with `--idempotency-key` or an identical request | 0 2 3 4 | 1 | effect: creates a ticket |
| `ticket show [--events] [--format md]`, `ticket list [--tree] [--category C] [--full] [--doable]` (`--full` adds every row's aliases and events in one pass; `--doable` is the lease-aware dispatch order, the one place that order is computed) | frob | frob-ledger | yes, read-only | 0 2 4 | 1 | object: the ticket noun, read views |
| `ticket update\|link\|unlink\|comment` | frob | frob-ledger | yes, same request | 0 2 3 4 | 1 | effect: writes one ticket field or link |
| `ticket body\|accept` | frob | frob-ledger | yes, same request | 0 2 3 4 | 2 | effect: writes the ticket body or a criterion acceptance |
| `ticket attach\|component` | frob | frob-ledger | yes | 0 2 3 4 | 2 | effect: writes ticket attachments and components |
| `ticket triage accept\|decline\|snooze\|duplicate` | frob | frob-ledger | yes; a repeat of the same decision is `already`, one ledger commit per call (frob/tickets.md section 8.1) | 0 2 3 4 | 1 | effect: records a triage decision |
| `ticket triage` list view is `ticket list --category triage` | frob | frob-ledger | yes, read-only | 0 2 4 | 1 | object: the triage category of the ticket noun |
| `ticket evidence` | frob | frob-evidence | yes | 0 2 3 4 | 1 | effect: writes evidence and the done report |
| `ticket done-report` | frob | frob-evidence | yes | 0 2 3 4 | 2 | effect: writes the done report |
| `ticket usage add` | frob | frob (bin) | no, each call appends an audit event | 0 2 3 4 | 1 | effect: appends a token-usage event to the ticket ledger for `status --view stats` cost per token |
| `ticket evidence fetch` (the action `fetch` is a positional of `ticket evidence`) | frob | frob-evidence | yes | 0 2 3 4 | 2 | effect: fetches evidence into the ledger |
| `work [--here]`, `ticket requeue` (top-level: lease and worktree lifecycle) | frob | frob-lease | `work --here` only for the same holder; others get 3 | 0 2 3 4 | 1 | effect: takes a lease and creates a worktree |
| `ticket close\|drop\|reopen` | frob | frob-ledger | yes | 0 2 3 4 | 1 | effect: closes, drops or reopens a ticket |
| `ticket closeout --reason TEXT` | frob | frob-ledger | yes; closes done after the fact under the same evidence, changelog and merge guards, takes no lease, and the close reason is prefixed `retroactive closeout: ` so the ticket counts in no cycle's delivery | 0 2 3 4 | 1 | effect: closes, drops or reopens a ticket |
| `ticket review` | frob | frob-ledger | yes | 0 2 3 4 | 2 | effect: records a ticket review |
| `ticket doctor` | frob | frob-ledger | yes | 0 2 3 4 | 1 | effect: repairs the ledger |
| `ticket reconcile` | frob | frob-ledger | yes | 0 2 3 4 | 2 | effect: repairs the ledger |
| `ledger merge` (hidden, git invokes it) | frob | frob-ledger | yes, pure union and re-fold | git contract: 0 merged, 1 conflict | 1 | effect: merges ledger files for git |
| `cycle new\|assign\|plan\|close`; the one forecast is a line printed by `ticket show` and `release status`, not a verb | frob | frob-pm | yes | 0 2 3 4 | 2 | object: the cycle noun, with the one forecast |
| `board show [--brief] [--live]` | frob | frob-pm | yes, read-only | 0 2 4 | 1 | policy: WIP limits shared with PM013 |
| `lease list [--contention]` | frob | frob-lease | yes, read-only | 0 2 4 | 1 | object: the lease noun |
| `work <ticket>\|--next` | frob | frob-worktree | only for the same holder; others get 3 | 0 2 3 4 | 1 | effect: takes a lease and creates a worktree |
| `worktree sweep\|remove` | frob | frob-worktree | yes | 0 2 3 4 | 2 | effect: removes worktrees **Planned, not built: there is no `worktree` verb; `work` and `requeue` own the worktree lifecycle.** |
| `land <ticket> [--train] [--wait <secs>] [--dry-run]` | frob | frob-land | yes, a landed ticket returns `already` | 0 2 3 4 | 1 | effect: merges and closes a ticket |
| `train status` | frob | frob-land | yes, read only | 0 3 | 1 | object: the land train noun |
| `train run [--wait <secs>]` | frob | frob-land | yes, one round of the land train | 0 3 | 1 | effect: lands one train round |
| `train drain [--wait <secs>]` | frob | frob-land | yes, rounds until the queue is empty | 0 3 | 1 | effect: lands the whole train queue |
| `train drop <ticket> --reason <text>` | frob | frob-land | no, a second drop refuses `E-TRAIN-NOT-QUEUED` | 0 2 3 4 | 1 | effect: removes a ticket from the train queue |
| `check [--ticket] [--fix] [--fail-on]` | frob | frob-check | yes | 0 1 2 3 4 | 1 | policy: the gate set and its exit semantics |
| `baseline adopt <RULE> --reason TEXT --ticket T` | frob | frob (bin) | yes, a repeat records the same keys | 0 2 3 4 | 2 | effect: records the standing Error findings of a rule as baselined debt |
| `baseline list [RULE]` | frob | frob (bin) | yes, read-only | 0 2 4 | 1 | object: every baselined key with the finding text recorded at adopt or prune |
| `baseline prune` | frob | frob (bin) | yes | 0 2 3 4 | 2 | effect: removes baseline keys whose finding no longer occurs |
| `stale [--class CLASS]` | frob | frob-ack | yes, read-only; exits 1 when something is stale | 0 1 2 4 | 2 | object: the stale-link and unacknowledged-tutorial list; lists every stale link and unacked tutorial topic with the `frob ack` command to copy |
| `tutorial [TOPIC]` | frob | frob (bin) | yes, read-only | 0 2 4 | 2 | object: the offline guided walkthrough, topics embedded in the binary |
| `rule dismiss <RULE> <FINGERPRINT> --reason TEXT` | frob | frob (bin) | yes, a repeat of the same dismissal is a no-op | 0 2 3 4 | 2 | effect: records a finding dismissal in the precision history |
| `approve <SUBJECT> [--override-self REASON]` | frob | frob (bin) | yes, a repeat records the same approval | 0 1 2 4 | 2 | effect: writes the independent `[[approval]]` row of a subject (such as `accept:PATH:RULE`) in frob.lock and commits it; refused for an agent session or for the subject's own author (`E-APPROVE-SELF`, `E-ATTEST-NOT-HUMAN`) |
| `symbol list WORDS...` | frob | frob (bin) | yes, read-only | 0 1 2 4 | 2 | object: the index of public fns, searched by name, signature and doc line with the matching `owners.toml` rows first, to see whether something already does a job |
| `fix` | frob | frob-check | yes | 0 2 3 4 | 2 | effect: rewrites files to fix findings **Planned, not built: there is no top-level `frob fix`; `check --fix` and `ticket doctor --fix` fix.** |
| `ack` | frob | frob-ack | yes | 0 2 3 4 | 1 | effect: records a doc-drift acknowledgement |
| `test [--base]` | frob | frob-tests | yes | 0 1 2 4 | 1 | policy: touched-set test selection |
| `coverage` | frob | frob-tests | yes | 0 2 4 | 2 | object: the coverage noun. **Planned, not built: there is no `frob coverage` verb; the coverage guide covers coverage evidence and rules.** |
| `graph why\|list` | frob | frob-ack | yes, read-only | 0 2 4 | 1 | object: the graph noun |
| `graph query\|outline\|map\|xref` (one graph noun; `explore` folds into it) | frob | frob-explore | yes, read-only | 0 2 4 | 2 | object: the graph noun **Planned, not built: `graph` ships only `why` and `affects`.** |
| `release new\|stamp\|sync\|publish\|status\|changelog` (status prints the `forecast` line) | frob | frob-release | yes | 0 2 3 4 | 2 | object: the release noun |
| `serve [--http]`\|--http]` (no `tui` verb: `board --live` and `stats --live` exec the planned sibling `frob-live` binary, D105) | frob | frob-serve | not applicable | 0 2 4 | 2 | effect: opens a server socket or stdio session **Built as `frob serve`, MCP over stdio only; there is no `--http` switch and no `frob-serve` crate.** |
| `hook <event>` | frob | frob-hook | yes | 0 3 4 | 2 | effect: runs the agent hook event **Built as `frob agent hook <event>` (no `frob hook`, no `frob-hook` crate).** |
| `fleet status\|route` | frob | frob-fleet | yes, read-only | 0 2 4 | 2 | object: the fleet noun **Planned, not built: there is no `fleet` verb or `frob-fleet` crate.** |
| `git -- ...` | frob | gob-exec | explicit passthrough | 0 2 4 | 2 | effect: passes through to git |
| `frob2 compare --against frob` | frob | frob (bin) | yes, transitional (migration.md) | 0 2 4 | 2 | object: the migration comparison **Retired: the side-by-side rollout is done (migration.md).** |
| `grimble check\|status\|graph\|shrink\|init` (`packs` is planned: packs-and-plugins.md) | grimble | grimble-check | yes | 0 1 2 3 4 | 2 | object: the model-drift noun of grimble |
| `grimble doctor [--languages]` | grimble | grimble-check | yes, read-only | 0 2 4 | 2 | object: the doctor noun of grimble |
| `grimble next [--all]` | grimble | gob-product (`next_verb!`) over gob-check adoption detectors | yes, read-only; lists only the adoption gaps whose command is a grimble command | 0 2 4 | 2 | object: the adoption gaps of the repository that grimble closes |
| `grimble status --view matrix` | grimble | grimble-capabilities over grimble-check | yes, read-only; prints the capability matrix (node by atom) and how many cells of each kind it holds, listing every non-`denied` cell | 0 2 4 | 2 | object: the capability matrix noun of grimble |
| `grimble why NODE:LINE` | grimble | grimble-check | yes, read-only; explains why a node holds a capability or a finding | 0 1 2 | 2 | object: the explanation noun of grimble |
| `grimble fmt` | grimble | grimble-model (the alpha-normal printer) | yes | 0 2 4 | 2 | effect: rewrites model files |
| `grimble compile [PATH...]` | grimble | gob-plan (the GRL checker) | yes, read-only; types `config.*` relations and row columns from the embedded docs/schemas/config.json (GRL001 on a misspelt key or column), unchecked with a warning if that schema is malformed or empty | 0 1 2 4 | 2 | object: the GRL checker |
| `grimble config --for FILE` | grimble | gob-packs (path-scoped activation) over gob-rules | yes, read-only | 0 2 3 4 | 2 | object: the path-scoped configuration |
| `grimble config diff --base REF [--head REF]` | grimble | gob-trust (policy snapshot) with gob-check (GATE001 weakening classifier) | yes, read-only; lists every changed policy setting and the weakenings GATE001 would report; `--head` defaults to the working copy | 0 2 4 | 2 | object: the policy snapshot diff |
| `grimble exceptions list` | grimble | grimble-check over gob-rules | yes, read-only | 0 2 4 | 2 | object: the exceptions noun |
| `grimble baseline adopt <RULE> --reason TEXT --ticket T` | grimble | grimble (bin) | yes, a repeat records the same keys | 0 2 3 4 | 2 | effect: records the standing Error findings of a rule as baselined debt |
| `grimble baseline list [RULE]` | grimble | grimble (bin) | yes, read-only | 0 2 4 | 1 | object: every baselined key with the finding text recorded at adopt or prune |
| `grimble baseline prune` | grimble | grimble (bin) | yes | 0 2 3 4 | 2 | effect: removes baseline keys whose finding no longer occurs |
| `grimble tutorial [TOPIC]` | grimble | grimble (bin) | yes, read-only | 0 2 4 | 2 | object: the offline guided walkthrough of grimble, topics embedded in the binary |
| `grimble ack` | grimble | grimble-bind on gob-lock | yes | 0 2 3 4 | 2 | effect: records a binding acknowledgement; `--grants` records a person's approval of new or widened `may` grants in `grimble.grants.toml` (CAP005), refused for an agent (`E-ATTEST-NOT-HUMAN`) or a non-attester (`E-ATTEST-NOT-ATTESTER`) |
| `grimble vet [--hook]` | grimble | grimble-vet | yes; implemented (shared/charter.md 4.2.3.1); `--hook` library only (shared/charter.md 4.2.3.1) | 0 1 2 4 | 2 | policy: the vet gate semantics |
| `grimble vet-refresh [SOURCE] [--db DIR] [--check] [--max-age-days N]` | grimble | grimble-vet | yes; implemented (shared/charter.md 4.2.3.1) | 0 1 2 | 2 | policy: refresh the advisory snapshot and stamp its date |
| `grimble explore outline\|map\|xref` | grimble | grimble-check over gob-symbols | yes, read-only | 0 2 4 | 2 | object: the explore noun of grimble **Planned, not built: only the MCP tool in `grimble::serve_tools` exists; there is no `grimble explore` verb.** |
| `grimble show` `grimble trace` (show --prose prints a scenario as numbered English steps, and trace prints its derived path from goals to steps with the paired verification status) | grimble | grimble (bin) over grimble-model | yes, read-only | 0 2 4 | 2 | object: the planning scenario noun of grimble |
| `grimble docs plan NAME` | grimble | grimble (bin) over grimble-model | yes, read-only; prints design/plan/NAME.grmb as a markdown slice table with each deliverable's derived state | 0 2 4 | 2 | object: the plan slice table noun |
| `grimble serve` | grimble | grimble (bin, `serve_tools`) | not applicable | 0 2 4 | 2 | effect: opens a server session |
| `agent status\|sync\|uninstall\|brief\|digest` (install, inspect and undo the agent integration; the brief verb prints a byte-capped session summary; the digest verb runs a command, stores its full output as an artifact and prints a bounded summary) | frob | frob (bin) | yes; `status` and `brief` are read-only | 0 1 2 3 4 | 1 | effect: writes or removes the agent hook and skill files; `digest` writes the command output under `.frob/artifacts/` |
| `agent install\|hook\|heavy\|profile` (install registers frob's hook handlers in each agent's settings; hook answers the agent's hook JSON; heavy runs one heavy command under a shared lock and records its cost; profile folds those cost rows into a per-command summary) | frob | frob (bin) | yes; hook and profile are read-only, install adds only frob-marked entries, heavy repeats its command | 0 1 2 3 4 | 1 | effect: install writes the agent settings and heavy records command cost rows; hook and profile are the object noun `agent` answering and summarising those rows |
| `claim hold\|resume\|touch\|evict\|restore` (a remote collaborator's claim on a ticket, distributed lease) | frob | frob-worktree | no for `hold` and `evict`, yes for `resume` and `touch` | 0 2 3 4 | 1 | object: the claim noun, the distributed form of the lease |
| `claim notices` | frob | frob-worktree | yes, read-only; `--ack` records only the caller's own acknowledgement and a repeat is a no-op | 0 2 3 4 | 1 | object: the idle-window notices of the claim noun |
| `cycle list\|show\|unassign` | frob | frob-pm | yes; `list` and `show` are read-only | 0 2 3 4 | 1 | object: the cycle noun |
| `explain <code>` (also `grimble explain`) | frob, grimble | frob (bin) | yes, read-only | 0 2 4 | 1 | object: the rule and error code catalog |
| `lease release\|widen\|rekind` | frob | frob-lease | yes, same request | 0 2 3 4 | 1 | effect: rewrites a lease file |
| `milestone new\|add\|list\|show` | frob | frob (bin) | yes; `list` and `show` are read-only | 0 2 3 4 | 1 | object: the milestone noun |
| `coord status` | frob | frob (bin) | yes, read-only | 0 2 3 4 | 1 | object: the live full `frob check` runs across worktrees, the coordination noun |
| `milestone criterion add\|remove`, `milestone evidence add\|list` | frob | frob (bin) | `criterion add` yes, the others no; `evidence list` is read-only | 0 2 3 4 | 1 | effect: writes milestone criteria and their evidence |
| `mirror show\|recreate` | frob | frob (bin) | `show` yes, read-only; `recreate` no | 0 2 3 4 | 1 | effect: `recreate` rewrites the tickets mirror |
| `mirror list` | frob | frob (bin) | yes, read-only (ledger-side report; no tracker calls) | 0 2 3 4 | 1 | object: the ledger-side mirror reconcile report |
| `mirror alias` | frob | frob (bin) | yes, a repeat reports `added: false` | 0 2 3 4 | 1 | effect: records a tracker key as an alias of a ticket in the ledger |
| `profile show\|set` | frob | frob (bin) | yes | 0 2 3 4 | 1 | effect: writes the measured verb timings |
| `remote refresh\|status` | frob | frob (bin) | yes | 0 2 3 4 | 1 | effect: `refresh` rebuilds the derived caches; `status` reads them |
| `release adopt\|bump\|cut\|notes` | frob | frob (bin) | `cut` no, the others yes | 0 2 3 4 | 1 | object: the release noun |
| `rule word list\|show` (frob and grimble) | frob, grimble | frob (bin) | yes, read-only | 0 1 2 3 4 | 1 | object: the rule noun, one authoring surface per product |
| `rule check\|fmt\|new` (frob and grimble) | frob, grimble | frob (bin) | `new` no, the others yes | 0 1 2 3 4 | 1 | object: the rule noun, one authoring surface per product |
| `fmt [--check]` | frob | frob (bin) | yes | 0 1 2 4 | 1 | effect: rewrites ledger-adjacent files to canonical form, or reports them with `--check` |
| `status [--view stats [--section velocity\|capacity\|cost\|activity\|flow]]` | frob | frob (bin) | yes, read-only | 0 2 4 | 1 | object: the one standing summary of a repo; `--view stats` is its metrics view (frob-metrics, computed once) |
| `grimble approve grants` | grimble | grimble (bin) | yes, a repeat records the same approval | 0 1 2 4 | 2 | effect: an independent reviewer approves new or widened `may` grants; refused for an author |
| `grimble scenario show\|trace` | grimble | grimble (bin) | yes, read-only | 0 2 4 | 2 | object: the scenario noun |
| `teach reset` | frob | frob (bin) | yes | 0 2 3 4 | 1 | effect: writes the agent teaching text |
| `ticket branch init` | frob | frob (bin) | yes | 0 2 3 4 | 1 | effect: creates the tickets branch |
| `ticket fragment` | frob | frob (bin) | no | 0 2 3 4 | 1 | effect: writes a changelog fragment |
| `ticket migrate\|reindex\|url` | frob | frob (bin) | yes | 0 1 2 3 4 | 1 | effect: rewrites ledger indexes and ticket locations |
| `ticket backfill [--apply]` | frob | frob-land | yes, a repeat finds the records already written | 0 1 2 3 4 | 2 | effect: records the `commit` evidence of open tickets a base commit names and closes those whose floors it meets (dry run without `--apply`) |
| `ticket proposals list\|accept\|decline` | frob | frob (bin) | `accept` no, the others yes | 0 2 3 4 | 1 | object: the proposals queue of the ticket noun |
| `tutorial tour [--all]` | frob | frob (bin) | yes | 0 2 3 4 | 1 | effect: shows the repository tour from the ticket branch, one stop at a time on a terminal |
| `pack trust` | frob | frob (bin) | no | 0 2 3 4 | 1 | effect: records trust in the repository |
| `gallery check\|enumerate\|render\|triage` | crunk | crunk | per crunk | 0 1 2 3 4 | 1 | object: the gallery noun |
| crunk verbs (notes/v1/crunk.md section 1) | crunk | crunk-* | per crunk | the shared table in section 1.2 | 2 | object: the crunk product's own nouns |

`frob check` merges sibling findings when they are installed or linked
(docs/design/shared/charter.md section 1, docs/design/shared/charter.md section 1). `status` exists in
two products with different meaning: `frob status` is work and
exceptions, `grimble status` is model drift. `migrate` in frob is only
the v1 importer; there are no v2-to-v2 migration verbs.

Removed from frob relative to v1: promote, renumber, sweep-async (no
detached background land exists, D25), `job` and `land --status` (land
is synchronous), plan, fail, board-as-separate, epic, flow, all
deprecated aliases, parse, refactor, mutate, perf, deploy, natives,
process, claude, sync-skills, exports, whereis, ci, the quality/design/
ops groups, `waive audit` and `pool` (replaced by `exceptions`). v1's
`sys`, `cycle`, `dup`, `arch`, `bind` live in grimble; `vet` too
(docs/design/shared/charter.md section 2.3).

#### 1.4.2 `serve`: read-only MCP from verb metadata (D134)

`frob serve` speaks MCP (newline-delimited JSON-RPC 2.0) on
stdin and stdout and lists one tool per live verb declared
`#[command(read_only)]`; there is no hand-written second API.

- Tool name: product and verb words joined by `_` (`frob_ticket_show`).
- Input schema: derived from the verb's own clap arguments (flags are
  booleans or integers for counts, repeatable options are arrays, enums
  list their values, positionals are named by their id), with
  `additionalProperties: false`. The verb's `data` schema is not in the
  listing (it is 100 KB across the tools); `frob <verb> --schema` prints it.
- Result: the same JSON envelope the CLI prints for the verb (the call
  runs the verb in-process with `--json`); `isError` is true for exit
  codes 2 and above, and a negative result (exit 1) is not an error.
- Absent by construction: any verb without `read_only` (default false),
  deprecated aliases, and the write flags `--fix` and `--dry-run` of
  read-only verbs; a call that names them is refused as invalid params.
- The ticket, lease and evidence reads are tools: `frob_ticket_show`,
  `frob_ticket_list`, `frob_ticket_doctor`,
  `frob_lease_list` and `frob_ticket_evidence_list`. The deprecated
  aliases `ticket brief`, `ticket triage list` and `ticket contention`
  are read-only too but unlisted; their replacements (`ticket show
  --format md`, `ticket list --category triage`, `lease list
  --contention`) are tools. `ticket doctor` is listed without `--fix`.
  Bound large reads with the verb's own filters (`limit` on `ticket
  list --doable`, `category` and `parent` on `ticket list`); a result over 4 MiB
  is cut and ends with `[output truncated]`.
- Read-only is a property of the tool surface, not only of the metadata:
  `agent hook` (it reads the hook payload from the process stdin, which
  the serve loop holds) is never a tool, and `check` is exposed through
  an allow-list of flags (`only`, `fail-on`, `explain`, `teach`,
  `timing`, `profile`) with `--skip-tools` always forced, so a call
  cannot take leases (`--ticket`, `--widen`), override the worktree lock
  (`--allow-concurrent`), choose the trusted ref (`--trust-from`) or run
  the `[[check.tool]]` stages.
- Hostile input does not end the session: a line that is not UTF-8 or is
  over 1 MiB gets a JSON-RPC error and the loop continues; a panic in a
  tool call becomes an internal error (-32603); a repeat count is capped
  at 16 and a repeated option at 256 values; `jsonrpc` must be `"2.0"`
  and `id` a string, number or null (else -32600); `initialize` echoes
  the requested protocol revision only when it is one of 2025-06-18,
  2025-03-26 or 2024-11-05. A running verb is not preempted, so there is
  no per-call timeout.
- Token (D29): stdio is a private pipe to the launching client, so no
  stdio `serve` asks for a token by default: not the generic `serve` of
  `frob` and `crunk`, and not `grimble serve` (every spelling, including
  `--cwd DIR serve`), which requires one in `params._meta.token` only when
  the harness set `GOB_SERVE_TOKEN`. A network transport has no tokenless
  form (`gob_serve::Server::new`), and D29's Origin and Host checks belong
  to the future HTTP transport.
- `initialize` returns `instructions`: `<p>_next` to start and
  `<p>_tutorial` to learn, named only when the server offers them
  (`grimble serve` names its `check` tool and the `grimble next` and
  `grimble tutorial` commands).
- Server-side work happens only inside a call. Between calls the process
  blocks on stdin, so idle CPU is zero; EOF on stdin exits 0.
- Tools run in the directory `serve` was started in; point the client
  at the repository by launching it there (or with `--cwd`).

### 1.5 Human ergonomics kept

Color and tables on a TTY, `-v` for the span tree, shell completions,
man pages, `frob <verb> --help` generated from the same metadata as
the generated CLI reference (notes/research/documentation.md section 3), and tickets
accepted by full ULID or by `~handle` (charter.md).

### 1.6 Declaring verb flags once

A verb declares its flags and positionals once, on a private struct that
derives `clap::Args`. `Command::configure` is `gob_cli::augment::<XxxArgs>(cmd)`
and `Command::from_matches` starts with `gob_cli::parse::<XxxArgs>(matches)?`;
cross-flag validation follows in `from_matches`. Help text lives in the field
doc comments, copied verbatim so the generated CLI reference does not change;
the verb's about text stays owned by its `CommandMeta` (`augment` restores it).
Shared argument groups are `#[command(flatten)]` structs. No verb reads a flag
by string name (`.get_one`, `.get_flag`, `Arg::new` ...); the lint test
`crates/gob-cli/tests/it/flags_declared_once.rs` enforces it for frob, grimble,
crunk and the `frob-*` crates.

## 2. Diagnostics that teach, and fixes that are safe to apply

Provenance: ACCEPTED with changes (D78, owner review 2026-10-04, ticket
~J8PJHKX). The changes: first-occurrence teaching is on by default and
a long explanation can always be repeated (section 5.1); `--fix` stays
within the current ticket's scope (section 3).
Applies to frob, grimble and crunk alike (gob-diagnostics, gob-rules,
gob-cli). Modelled on rustc and cargo: the compiler teaches the language
while you use it, every error has a code you can look up, and fixes are
labelled by how safe they are to apply.

### 2.1 Principles

1. Every message answers three questions: what is wrong (one sentence),
   where (a source snippet with the span underlined), and what to do
   (a concrete next step, not a lecture).
2. A message never makes the user search. Each finding names its rule
   id and slug and ends with `= help: run grimble explain SYS001` (or
   `frob explain`), which prints the full rule page offline, generated
   from the same source as the web reference (as `rustc --explain E0308`
   prints the error index entry).
3. The tool teaches the next step at every point a newcomer can get
   stuck: an empty repository, a missing config, a missing model root,
   a missing ledger branch, an unknown verb, a typo in a key. Each of
   those is a diagnostic with a remedy, never a bare failure.
4. Teaching is not noise: help lines appear in text mode; JSON carries
   the same content as fields (`remedy`, `explain`, `fixes`) for agents.
   `--quiet` drops help lines; nothing is ever printed only to "be nice".

### 2.2 Message shape

```text
error[SYS003]: unit claimed by two bindings that disagree
  --> crates/frob-check/src/lib.rs:42:1
   |
42 | pub fn run(root: &Path) -> Report {
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ bound to node `frob` by a grimble:binds directive
   |
  ::: design/model.grmb:12:3
   |
12 |   owns "crates/frob-check/**" ;
   |   ---------------------------- also owned by node `checks` through this selector
   |
   = note: a directive outranks a selector, so `frob` is the owner today
   = help: remove the directive, or narrow the selector to exclude this file
   = fix (needs review): narrow the selector to "crates/frob-check/src/*.rs" except lib.rs
   = explain: grimble explain SYS003
```

Security rules for all rendered text (security.md 2.10, D82): every
text field carries an `origin` (`host`, `std`, `pack:NAME`, `source`,
`tracker`, `ledger`) and non-host text is labelled; controls, bidi and
invisible characters are always escaped, and text from packs, the
tracker and the ledger also has other non-ASCII escaped as `\u{..}`
(`escape_for_origin`; source snippets are shown as is); `remedy`, `help` and fix
commands come only from host templates; first-occurrence teaching
applies to std rules only; plugin fixes are at most `maybe-incorrect`
unless the pack holds `fix.machine`, and never touch the control plane.

Host-only remedies (`gob_diagnostics::remedy`): `host_help` builds the
help line from a host template and appends any pack text as escaped
`pack(NAME) says: "..."` data; `plugin_url_line` prints a plugin URL as
plain text with the pack name first, never as a terminal hyperlink;
`explain_disclosure` gives a pack rule no inline explain (and records
nothing in `.frob/seen.toml`); `fenced_pack_explain` shows pack explain
text on request, fenced and labelled.

Structured remedies: a refusal whose remedy is a command carries it as
a `RemedyCommand` (`Refusal::with_command`), not only as a string. It
holds the `product`, the `verb` path words, `flags` (long names without
`--`, each with an optional value; `<placeholders>` allowed) and
positional `args`. `with_command` sets the text `remedy` to its
rendering, and the envelope `error` carries it as `next_command`
(section 1.2 says how errors without one are filled in). Tests and agents check the data instead of
parsing prose; `Cli::check_remedy` rejects an unknown verb path or a flag
the verb does not accept.

Rules for the renderer (gob-diagnostics): primary span with a label;
secondary spans in other files with `:::` headers; `note` for facts the
user did not ask for but needs; `help` for the next action; `fix` lines
only when a machine fix exists, with its applicability (section 2.3);
colour only on a terminal (`NO_COLOR` respected); every line ASCII.

Implementation: `render_text_annotated` takes `Annotations` (per-finding
`FindingNotes` keyed by fingerprint: primary label, secondary spans, notes,
help, explain) and renders annotated findings in the shape above;
`Annotations::quiet` drops only the help lines.

### 2.3 Fix applicability (rustc's model)

Each `Fix` on a finding carries one applicability. The existing
`FixKind` (Manual, Deterministic, VerifyCommit, FixIt) maps onto it.

| Applicability | Meaning | Auto-applied? | Example |
|---|---|---|---|
| `machine` | Provably preserves meaning; idempotent; touches only the finding's span or a generated file | yes, with `--fix` | expand an abbreviated ticket id to its full ULID; sort `owns` clauses (fmt); regenerate a stale generated doc; materialize a missing config knob with its default |
| `maybe-incorrect` | Usually right, may change meaning | never automatically; offered | narrow a selector; add a grant for an observed capability |
| `has-placeholders` | Needs input the tool cannot know | never; shown as a template | add an excuse template with `because = "<reason>"` |
| `manual` | No machine fix; the help line describes the steps | no | split a function that owns logic it dispatches |

`--fix` applies only `machine` fixes, re-runs the affected rules once,
and reports what it changed and what remains (as `cargo fix` and ruff
do). It stays within scope: inside a ticket worktree it edits only files
in the ticket's scope (plus generated files the scope owns) and lists
the out-of-scope fixes it skipped, with the command that would widen the
scope (`frob lease widen`). Outside a ticket it edits only the paths the
check was asked to cover. `--fix --unsafe` is not offered in version 1: a fix that may be
wrong is reviewed by a person, not by a flag.

### 2.4 Auto-apply and prompting: when, and when never

- **Never silently.** A plain `check` changes nothing. Ever. Writing
  files requires `--fix` (or the `fix` verb).
- **Machine fixes with `--fix`** are applied without asking, because they
  are proven safe and reversible with version control. The run prints a
  summary and the exact files changed.
- **Review without applying**: `frob check --json` lists every fix with
  its applicability and exact edits, so `maybe-incorrect` fixes can be
  read (or applied by an agent) before anything is written. An
  interactive `fix` verb is not shipped.
- **Never prompt unasked.** A check run on a terminal does not stop to
  ask questions: prompts inside non-interactive verbs break scripts,
  hooks, CI and agents, and are the first thing users disable. Instead
  the summary ends with one line: `3 fixes available (1 safe): run frob
  check --fix, or frob check --json to review the rest`.
- **Agents** read `fixes` from the JSON envelope (each with its
  applicability and the exact text edits) and apply them through their
  own tools, so the agent path never depends on a TTY.

So: auto-apply is good for the narrow, provable class; prompting is
good only inside an explicitly interactive verb; prompting during a
normal run is a bad idea.

### 2.5 Teaching moments (built in from day one)

| Situation | What the user sees |
|---|---|
| first run in a repository without `frob.toml` or `grimble.toml` | what the tool is in two sentences, the one command to initialize, and what it will write |
| ledger branch missing in a clone | `note: tickets live on the branch frob-tickets`; `help: git fetch origin frob-tickets` (one command), and a pointer to the branch README |
| unknown verb or flag | did-you-mean (strsim) plus the three most likely verbs |
| unknown config key | did-you-mean against the materialized table, and the doc link for the table |
| no model root declared (MDL021) | the default root path, and `grimble init` if the file is missing |
| a finding seen for the first time in this repository | the full `explain` text inline once (on by default, `[ui] teach = "first"`), then only the one-line help afterwards (state kept in `.frob/seen.toml`, local and disposable) |
| Unresolved finding | why the tool could not decide (the reason code in words) and the exact annotation or capability that would let it decide |

#### 2.5.1 Repeating a long explanation

Teaching once must never mean losing the text. Every path back to it is
one command, and the one-line help after the first occurrence names it:

| Want | Command |
|---|---|
| one rule's full explanation again | `frob explain SYS003` / `grimble explain SYS003` (any time, offline) |
| the full explanation for every finding in this run | `frob check --teach` (alias `--explain-all`) |
| the explanation for findings of one rule in this run | `frob check --teach SYS003` |
| start over as if new | `frob teach reset` (or `reset SYS003`), which edits `.frob/seen.toml` |
| never inline, help lines only | `[ui] teach = "never"`; `"always"` prints in full every time |

The one-line form after the first occurrence is
`= explain: grimble explain SYS003 (shown in full on first occurrence)`,
so a reader who scrolled past it knows it exists and how to get it.
State lives in `gob_diagnostics::SeenStore` (per-rule counts in
`.frob/seen.toml`); `[ui] teach` is `gob_config::UiTable` and parses to
`TeachMode`. `SeenStore::disclose` returns `Full`, `OneLine` or `Hidden`
and records the occurrence (`never` records nothing).
Long explanations go through the pager on a TTY (`$PAGER`, then `less
-R`), and print plainly otherwise.

### 2.6 Where explanations come from

Each rule's explanation is its doc comment (`#[derive(Rule)]`) or its
pack rule's `explain` text; gob-dev generates the web reference from the
same source (docs/reference/rules/<ID>.md) and the binaries embed it for
`explain`. One source, three outputs (terminal, web, JSON), so they can
never disagree. GEN001 keeps the generated copies current.

### 2.7 Owner decisions (2026-10-04)

1. First-occurrence inline teaching is on by default, with the repeat
   paths of section 2.5.1.
2. `--fix` stays within the current ticket's scope (section 2.3).

## 3. Stateless GUI

Provenance: written under T-0001 (a v1-format id that migrates with an alias). Owner direction: eventually a GUI (TUI or a
small local server with a TypeScript/React front end) that runs the
CLI under the hood and gives Jira's interactability without Jira's
state.

**Status: planned** (Milestone 2 or later, D36): this whole section (web GUI, SSE, TUI). Only `frob serve` (1.4.2) is built; there is no HTTP server, GUI or `frob-live` binary yet.

### 3.1 Principle

The GUI holds no state. Every screen is a projection of repo files
through the same handlers the CLI uses; every action is a CLI verb
with the same validation, the same events, the same commits. Closing
the tab loses nothing; two people (or an agent and a person) can use
the GUI and the CLI at once because the ledger is the only truth.

### 3.2 Architecture

- `frob serve --http` (**Status: planned**: crate `frob-serve` on `gob-serve`, axum, the
  same tokio leaf as MCP)
  serves a static React SPA from the binary (embedded with
  `rust-embed`) and a JSON API that is a 1:1 mapping of the CLI verbs:
  `POST /api/ticket/update` carries the same arguments as `frob ticket
  update --json`, validated by the same clap-derived types, dispatched to
  the same handler in-process. No shelling out, no second code path.
- Reads use the warm salsa db; a file watcher (notify) invalidates
  inputs, debounced so a busy editor cannot cancel a long `check`
  (docs/design/shared/architecture.md section 1.9), and pushes changes to the browser over
  Server-Sent Events, so a ticket moved by an agent appears on the board
  within a second.
- Auth: `frob serve` is read-write, so it is never open. A random token
  is generated per launch and is mandatory on every request (printed URL
  carrying the token, then an HttpOnly cookie or an `Authorization`
  header). Origin and Host must match the bound address or the request
  is refused, which closes cross-site form posts and DNS rebinding.
  Mutations require `Content-Type: application/json`, a non-simple type
  a cross-site form cannot send. The server binds to localhost; a LAN
  bind is an explicit flag and still requires the token. There is no
  user model beyond git identity; the GUI records `actor` from `git
  config user.name` like the CLI, which is a label, so the token is the
  only access control.
- TypeScript types for every request and response are generated from
  the same schemars output as `--json`, so the front end cannot drift
  from the CLI (`web/src/api.ts` is planned: no `gen ts` exists yet).

### 3.3 Screens (first cut)

| Screen | Backed by |
|---|---|
| board (columns by status category, swimlanes by epic or assignee, WIP limits, drag to transition with the same guards) | `ticket query`, the transition verbs (`start`, `requeue`, `review`, `close`) |
| backlog (rank by drag, bulk update, cycle planning) | `ticket query`, `ticket update --set rank=...`, `cycle assign` |
| ticket page (frontmatter, body, events timeline, comments, evidence verdicts, links graph, lease holder) | `ticket show --json`, `comment`, `link` |
| doable and contention (what agents will pick next, hot files) | `ticket list --doable`, `contention` |
| landing (a land in progress seen through the land lock and events, LAND-PROOF, failures with remedy) | `land` (synchronous), `ticket show --events` |
| cycles and forecasts (velocity, capacity, burndown, P50/P85 dates, commitment ratio) | `cycle velocity`, `forecast`, `status --view stats` (pm-and-releases.md) |
| triage inbox (accept, decline, snooze, duplicate) | `ticket triage ...` |
| design (grimble model graph with per-node drift, capability matrix) | `grimble status --json`, `grimble graph show --json` (grimble is a sibling binary; the GUI calls it like any other verb) |
| check (findings grouped by rule with remedies, accept or defer from the UI writes the exception directive) | `check --json`, `fix` |

### 3.4 TUI

**Status: planned** (no `frob-live` crate exists). A separate binary, `frob-live` (crate frob-live, ratatui), shipped in the
frob wheel beside `frob` and reached as `frob board --live` and `frob status --view stats
--live` (D104, D105): frob execs the sibling binary found next to itself, so
the `frob` binary links no TUI and there is no `tui` verb. It redraws the
same view types the text and JSON renderings use (frob-pm board, frob-metrics
stats), refreshing on ledger, worktree and file changes, like clocx's
`--live` mode.

### 3.5 What is deliberately not built

No notifications service, no accounts, no hosted mode, no database.
If a team needs sharing, they push the repo.

## Decision records

The decisions homed here, moved from the old design/README.md log. The index is [docs/decisions/README.md](../../decisions/README.md), generated from decisions.toml.

### D13

CLI contract: JSON envelope off-TTY, exit codes 0/1/2/3/4 per the cli-contract.md table (domain state is never a failure; `--fail-on` and `test run` opt into exit 1), idempotent verbs, batch updates; no jobs (D25)

### D25

Jobs (audit H3): `land` is synchronous; there are no job ids in milestone 1; `--wait <secs>` bounds lock acquisition only; if jobs ever exist they arrive with the daemon and a job store under `.git/frob/jobs/`

### D27

Exit codes (audit H5): one table in cli-contract.md with a row per refusal class; `retryable` means the same argv may succeed later without other action; `FROB_CI` is removed in favour of a materialized `[check] fail_on` knob and `--fail-on`; crunk adopts the shared contract; rules.md pipeline step 8 follows cli-contract.md

### D40

Envelope (T-0017): gob-cli adds `verb` and `already` around `gob_diagnostics::Envelope`; `--format json|text|auto` with `--json` and `--text` aliases; `--schema` prints the bare data schema; `--dry-run` is a per-verb opt-in; verb paths nest one clap subcommand per word and `--schema` waives required arguments (ticket 09E3K2T lifted the two-word and positional limitations; `ticket evidence add|list|fetch` are real verbs, envelope verb `ticket.evidence.add` etc.)

### D41

Exit codes (T-0008): `ExitCode` converts to `i32`; `RefusalClass` is DomainNegative 1, UsageError 2, GuardRetryByWaiting 3 retryable, GuardNeedsAction 3, Timeout 3 retryable, Internal 4, matching the cli-contract.md table

### D62

Unresolved and the gate (and rule metadata: every rule declares polarity and needs, and outcomes carry `subjects_examined`, docs/design/shared/rules.md section 2): Unresolved is a severity orthogonal to `--fail-on`; `[check] fail_on_unresolved = "required" | "never" | "all"` (default `"required"`) fails the gate with exit 1, never exit 3; required Unresolved are an absent or incompatible configured sibling, an `annotation-required` opaque on the public surface when `[compute]` requires it, and a `must_measure` rule that examined zero subjects; the landed gob-diagnostics skips Unresolved and a milestone-2 ticket changes it; NotApplicable is a query answer, never a finding; an accept cannot park an Unresolved finding

### D104

Owner request 2026-10-06 ("make sure we aren't just adding verbs willy-nilly"): verb admission rule (cli-contract.md 4.0): a verb only for its own effect, policy or object; presentations are flags, analyses live under their noun, one place per metric and per forecast; a test ties every registered verb to a justified cli-contract.md row; removed verbs keep a hidden alias for one minor. Trims: `ticket brief` into `show --format md`, `ticket triage list` into `list --category triage`, `ticket contention` into `lease list --contention`, `start` into `work --here`, `cycle velocity` into `stats`, `release forecast` into `forecast`; planned `status`, `ticket query`, `ticket log`, `ticket wave`, `tui` and a second graph browser dropped

### D134

`serve` is a thin MCP surface generated from verb metadata: a verb declared `#[command(read_only)]` becomes one tool (`<product>_<verb words>`) whose input schema is derived from the verb's clap arguments and whose result is the CLI's JSON envelope; mutating verbs and the write flags `--fix` and `--dry-run` are never exposed; stdio JSON-RPC only, blocking on stdin so idle CPU is zero (the `--http` transport is not built)

### D78

Accepted with changes (owner decision 2026-10-04, ~J8PJHKX): diagnostics teach (what, where, what to do, explain code) and fixes carry applicability; only machine-applicable fixes are applied, only with --fix, and only within the current ticket's scope; first-occurrence teaching is on by default and any long explanation can be repeated (`explain RULE`, `check --teach`, `teach reset`, `[ui] teach`); interactive review only in an explicitly interactive verb on a TTY; a normal check never prompts

### D12

GUI is stateless: web SPA and TUI call the CLI handlers in-process over generated types

### D29

Server security (audit H8): `frob serve` is read-write; a per-launch random token is mandatory; Origin and Host are checked against the bound address; mutations require a JSON content type
