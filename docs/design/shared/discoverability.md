# Discoverability: every feature reachable from `--help` by breadcrumbs

> **Status:** draft | **Owner:** gob | **Decisions:** none yet; section 7 lists the defaults | **Audience:** contributor

One purpose: someone tells an agent "adopt frob" or "use feature X". The agent knows nothing, runs `frob --help`, and follows breadcrumbs. This page audits, for every user-facing feature of frob, grimble and crunk, whether that trail exists and works, proposes one breadcrumb contract, and lists ticket-sized slices DS1 to DS17 that extend [adoption.md](adoption.md) AD1 to AD8. Partner pages: [adoption.md](adoption.md) (gaps, `frob next`, the ladder), [tutorial.md](tutorial.md), [verb-cohesion.md](verb-cohesion.md), [cli-contract.md](cli-contract.md).

Written 2026-12-18. Docs only; nothing was compiled. Every yes/no below was **run**, not read, against the prebuilt binaries in `C:/t/b131/debug`: `frob 0.533.8-dev+c223ae9e5` (3 commits behind `origin/dev-next` ce7913b136, none touching the CLI surface), `grimble 0.533.8+026b8761d`, `crunk 0.533.7+d8de2fee3` (older: it predates `crunk next`, which exists in source as `crates/crunk/tests/it/next.rs`). Scratch repositories under `C:/t/demo-audit`: `bare` (empty `git init`), `rust` (one-file crate with a test and `Cargo.lock`), `node` (`package.json`, `index.js`, `test.js`), `agent` (`AGENTS.md`, `.claude/settings.json`), plus copies used for the verb walk and the journeys.

## 1. Built versus specced in adoption.md

| adoption.md item | State in the binaries | Evidence |
|---|---|---|
| `class: gap`, `next[]` in the check document, ADOPT001/003/004/007 (AD1) | built | `frob check --json` in `rust` carries `data.next[0].rule = "ADOPT003"` |
| ADOPT000 (opt-in offer), 002, 005, 006, 008, 009, 010, `ADOPT-CLAIM` (AD8) | not built | `frob explain ADOPT000` exits 2; the `agent` repo (`.claude/`, `AGENTS.md`) gets no step |
| ADOPT001 threshold | built with `MIN_CODE_FILES = 5` (`crates/gob-check/src/adoption.rs`) | the one-file crate and the node project get no grimble step |
| `frob next` text, `--json`, `--all`, `--ci`, `--for` (AD2) | built; `regressions`, `waived`, `dismissed` always empty | `next` returns `regressions: []` while `check` fails on LADDER001 |
| `grimble next` | built | same steps, filtered |
| `crunk next` | in source, absent from this crunk binary | `crunk next` exits 2 and suggests `crunk export` |
| agent switch `GOB_AGENT` | not honoured; the switch is `FROB_AGENT` or a harness variable (`CLAUDECODE`, `CLAUDE_CODE_ENTRYPOINT`, `CODEX_*`, `GEMINI_CLI`, `CURSOR_AGENT`, `OPENCODE`; `crates/gob-cli/src/audience.rs`) | `GOB_AGENT=1 frob next --text` prints the human view |
| `tutorial --for agent` | not built | `frob tutorial first --for agent` exits 2 |
| footer, `topic` on refusals, `--help` epilogs, CI step summary (AD4) | not built | 0 of 225 `--help` pages carry a `Next:` or `See also:` line; `check --text` has no adoption footer |
| `[adoption] level`, LADDER001 for levels 0 to 2 (AD5 partial) | built | `level = 2` without a CI step fails LADDER001 |
| `init --level N` | not built | `frob init --level 1` exits 2 |
| waivers, `ack adopt:`, `.frob/seen.json` (AD6) | built (ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8): `frob ack --help`, `frob approve --help`, LADDER001 message, `frob next` | `status` and `stale` rows not yet |
| `init --with grimble\|crunk` | built (runs the sibling's `init`) | `frob init --with grimble --with crunk` in `node` writes `design/` and `crunk.toml` |
| `init --with auto`, draft model from layout, agent block in `AGENTS.md`/`CLAUDE.md` (AD7) | not built | `frob init --agent` writes only `.claude/settings.json` |
| SessionStart hook answers with `next --json` | not built | the hook prints the lease brief; no `next` step |
| fixture bank (AD3) | partly (`crates/frob/tests/it/adoption_fixtures.rs`) | not run here |

Tutorial manifest (`docs/tutorial/MANIFEST.toml`): frob `first`, `menu`, `tickets`; grimble `first`, `capabilities`, `flows`, `claims`, `usecases`, `debt`, `loop`, `vmodel`, `connect` (built) and `guarantees` (planned); crunk `first`, `menu`. The topics adoption.md names as `learn:` targets, `frob tutorial ci`, `agents`, `ratchet`, `drift`, `release` and `grimble tutorial vet`, did not exist when this was written (DS12 built all but `drift`); the built gaps therefore point at `grimble tutorial first` or `frob tutorial first` instead.

## 2. Method and the five questions

A script walked every verb path printed by the three `--help` trees (225 paths: frob 143, grimble 34, crunk 48), recorded the `--help` text, and ran each path bare with `--json` and `--text`, once with every agent variable removed and once with `FROB_AGENT=1 GOB_AGENT=1`, in two copies of the `rust` repo: one without `frob.toml` (a guard deleted any config a verb created; only `frob config sync` did) and one after `frob init`. `serve`, `update`, `init`, `tour`, `trust` and `ledger merge-driver` were run by hand instead. The five questions per feature:

1. **help**: listed in top-level `--help` with a one-liner that says *when* to use it.
2. **next**: on a bare or fresh repo, `frob next` (or the product's `next`) names it with an exact command.
3. **tutorial / explain**: `<product> tutorial <topic>` teaches it; `explain` has a page for it (rules only: there are no verb or error-code pages).
4. **crumb**: its output, success and error, names the next command.
5. **agent**: reachable with no prose and no interactive step under agent mode.

Walk totals (verified):

| Measure | frob | grimble | crunk |
|---|---|---|---|
| verb paths | 143 | 34 | 48 |
| group verbs whose one-liner is the placeholder "`X` commands" | 22 | 4 | 6 |
| one-liners with a when-cue ("when", "before", "after", "to see whether"), all products | 11 of 225 | | |
| `--help` pages with a `Next:` or `See also:` line | 0 | 0 | 0 |
| leaf verbs that succeed bare (initialised repo) | 37 | 16 | 3 |
| ... of which the output names a next command | 6 | 4 | 2 |
| leaf verbs that refuse bare with `E-USAGE` (usage line only, no example) | 72 (6 with no remedy at all) | 10 (1 no remedy) | 11 |
| verbs that refuse with `E-NO-CONFIG` and remedy `frob init` / `crunk init` when the config is missing | 45 | 0 (grimble runs with no model) | 26 |
| verbs whose text output differs between human and agent mode | `next` only | `next` only | none |

Distinct non-usage error codes met, and whether the JSON envelope carries a structured `error.command`: `E-NO-CONFIG` (frob) yes; `E-CYCLE-NONE` yes; `E-NO-CONFIG` (crunk) no, prose only; `E-NEGATIVE` (failing `check`) no remedy at all; `E-AGENT-NO-MANIFEST` prose only; `E-DOC-REMAP-NO-MAP` prose only; `E-LAND-NOT-LEASED` circular (`frob land <ticket>`, the verb just run); `E-TRUST-NEEDS-HUMAN` yes plus `requires_human`.

## 3. Feature table

`yes` and `no` are what was observed; the note says why. "next" is judged on the four scratch repos; "agent" means non-interactive and the output carries a machine-usable next step (agents' Bash tools are not terminals, so they get the JSON envelope by default).

| Feature | help | next | tutorial | explain | error crumb | agent | Note |
|---|---|---|---|---|---|---|---|
| `frob` with no args | no | no | no | no | no | no | `E-USAGE: a subcommand is required` plus a 47-name list; no start-here pointer |
| `check` | no | no | yes (`first`) | yes (rule pages) | no | yes | listed, but says what not when; E-NO-CONFIG has a structured `frob init`; a failing check (`E-NEGATIVE`) has no remedy, only the generic "likely next commands: frob ticket list --doable, frob work ~ID, frob check"; `--summary` (used in adoption.md's agent block) does not exist |
| `init` | no | no | yes (`first`) | no | no | yes | success output ends without a next line; `--level`, `--with auto` absent |
| `next` | yes | n/a | no | yes (ADOPT pages) | no | no | prints `nothing to do` (human) or nothing (agent) in repos with no `frob.toml`; `GOB_AGENT` ignored |
| `tutorial` | no | no | yes | n/a | yes | no | topic pages end with `next:` lines; `--for agent` absent |
| `explain` | no | no | yes (mentioned in `first`) | n/a | yes | yes | closest-id suggestions work; `frob explain E-NO-CONFIG` and `frob explain land` exit 2 |
| `doctor` | no | no | no | no | yes | yes | lists 46 CFG001 lines each naming `frob init`; also the E-NO-CONFIG text points here |
| `config` (`show`, `sync`) | no | no | no | yes (CFG) | no | yes | placeholder one-liner; `config sync` silently creates `frob.toml` without the merge driver: a second, quieter `init` |
| tickets (`ticket new/list/doable/show/...`) | no | no | yes (`tickets`) | no | no | yes | `doable` prints `next: frob work ~ID`; empty `list`/`doable` print `0 tickets` with no `ticket new` hint; ADOPT005 not built |
| `work` / `lease` / `claim` | no | no | no | no | yes | yes | `work` success prints `next: frob check --ticket ~ID`; bare `work` has no remedy |
| `land` | no | no | no | no | no | yes | errors name commands, but `E-EVIDENCE-MISSING` sends you to `frob test run --base <ref>`, which in the scratch repo selected nothing (`ran: false`) and recorded nothing: a loop (section 4.4); success has no next line |
| `release` | no | no | no | yes (REL) | yes | yes | `release status` names `frob milestone new`; ADOPT010 not built |
| `baseline` / `dismiss` / `ack` / `approve` | no | no | no | yes (BASE) | no | yes | E-USAGE only; `ack` bare says `E-ACK-EMPTY` with no remedy; `approve` names `accept:PATH:RULE` only after a wrong subject; ADOPT008 and `frob tutorial ratchet` not built |
| `agent` (`install`, `sync`, `brief`, `hook`) | no | no | no | no | no | no | placeholder one-liner; ADOPT006 not built; see section 4.3 |
| `refresh`, `status` (with `--view stats`), `board` | no | no | no | no | no | yes | succeed with no next line |
| `plan`, `cycle`, `milestone` | no | no | no | yes (PM) | yes | yes | `cycle show` has a structured `frob cycle new`; `plan` bare names only `--from-design` |
| `stale` / `doc` | no | no | no | no | no | yes | ADOPT009 not built; `doc remap` remedy is prose |
| MCP `serve` | no | no | no | no | no | no | frob: 29 tools incl. `frob_next`, empty `instructions`; grimble: every request refused (`unauthorized: bad or missing token`, the token is printed on stderr at launch, which an MCP client cannot pass); crunk: 8 tools, empty `instructions`; `init --agent` registers only frob |
| adoption ladder | no | no | no | yes (LADDER001) | no | yes | LADDER001 says ``frob next --ci` prints the step to add``, but `next --ci` prints nothing when no workflow exists; `next` shows no regression |
| `grimble init` | no | no | yes (`first`) | no | no | yes | offered only via ADOPT001 (5+ code files) or `frob init --with grimble`; success has no next line |
| `grimble check` | no | no | yes (`first`, `loop`) | yes | no | yes | the one-liner says what it prints and when it exits 1, not when to run it; with no model it prints `check: ok` and a stderr WARN `root file is not among the supplied files`; never says `grimble init` |
| grimble model, claims, flows, grants | no | no | yes (`capabilities`, `claims`, `flows`, `connect`) | yes (rule pages) | no | yes | no verb carries these names; grants surface as `approve`, `status`, `shrink`, `matrix` |
| grimble vmodel | no | no | yes (`vmodel`) | yes | no | yes | only reachable as `grimble status --view vmodel`, found by reading `status --help`; ADOPT002 not built |
| grimble debt | no | no | yes (`debt`) | yes | no | yes | `exceptions list`; placeholder one-liner for `exceptions` |
| `grimble vet` | no | yes | no | no | no | no | ADOPT003 offers it, but with no advisory snapshot it records nothing, so ADOPT003 stays: a loop; only a stderr WARN, no `vet refresh` command; `grimble explain ADOPT003` exits 2 |
| `crunk init` / `check` | no | no | yes (`first`) | yes (rules) | no | yes | ADOPT007 needs 3+ `.css`/`.tsx`; crunk E-NO-CONFIG remedy is prose, not a structured command |
| crunk gallery | no | no | no | no | yes | no | not built into this binary; remedy `cargo install crunk --features gallery`; `gallery triage` needs a person |
| crunk static | no | no | no | no | no | no | no verb by that name; static fallback appears only as a `crunk doctor` row |

Summary: of 28 feature rows, **help** yes 1 (`next`), **next** yes 1 (and that one loops), **tutorial** yes 11, **explain** yes 12 (all rule pages), **error crumb** yes 7, **agent** yes 20 (non-interactive) but agent mode changes no output except `next`.

## 4. The journeys

All runs used the four scratch repos. `$` lines are the commands an agent would type, following only what the previous output said. Long output is cut.

### 4.1 `bare` (empty `git init`, no commit, no identity)

```
$ frob                    -> exit 2  E-USAGE "a subcommand is required"; remedy is a list of 47 verbs
$ frob --help             -> `next  Say what to do next: ... never fails.` is the only start-ish line
$ frob next               -> exit 0  {"steps":[], ...}        (text: "nothing to do"; agent text: empty)
```

**Lost here, step 3.** The entry verb says there is nothing to do in a repository with no `frob.toml`. An agent that guesses `frob check` instead gets `E-NO-CONFIG` with a structured `frob init`; `frob init` succeeds even with no commit and no identity, then `frob next` again says nothing, and `frob tutorial first` says init "needs a commit and a git identity" (the binary did not require either). The journey ends with only `frob.toml` written and no further trail.

### 4.2 `rust` (one-file crate, `Cargo.lock`, one test)

```
$ frob next               -> ADOPT003, grimble vet, grimble tutorial first      (no frob init step)
$ grimble vet             -> exit 0, stderr WARN "no advisory snapshot; advisories not checked"
$ frob next               -> ADOPT003, grimble vet, grimble tutorial first      (unchanged)
```

**Lost here, step 3: a loop.** `grimble vet` writes no marker without a snapshot, so ADOPT003 repeats forever; its topic teaches models, not vetting. ADOPT001 is silent (1 code file, threshold 5), so grimble is never offered. Hand-driven from there: `frob check` -> E-NO-CONFIG -> `frob init` -> `frob check` exits 1 with DOC001 and the generic newcomer help; `grimble init` writes `grimble = "2"; module model;` and `grimble check` is clean, with no hint to add nodes (`grimble tutorial connect` is never named). After a `[adoption] level = 2` edit, LADDER001 points at `frob next --ci`, which printed nothing until a workflow file existed.

### 4.3 `agent` (`AGENTS.md`, `.claude/settings.json`)

```
$ frob next               -> (empty)        ADOPT006 not built
$ frob init --agent       -> writes .claude/settings.json: mcpServers.frob = "frob serve" (frob was not
                             on PATH; init itself warned so), allowlist without next/tutorial/explain;
                             leaves .claude/settings.json.frob-bak untracked; AGENTS.md untouched
$ echo '{...}' | frob agent hook session-start
                          -> "Active ticket: none ... start one with `frob work`" and the default
                             standing rule "Log with tracing, never print; ASCII only." (frob's own
                             house rule, shipped as the `[agent]` default in crates/frob/src/config.rs)
```

Without `frob.toml` the same hook exits 3 with the E-NO-CONFIG paragraph, so a harness that ran it on a fresh repository shows an error at every session start. **Lost at step 1**: nothing in the repository tells a future agent session that frob exists or to run `frob next`.

### 4.4 Ticket flow (in `rust`, after `frob init`)

Breadcrumbs mostly work: `ticket list --doable` -> `next: frob work ~44G94PS` -> `work` -> `next: frob check --ticket ~44G94PS` -> REL003 names `frob ticket fragment`. Then:

```
$ frob land ~44G94PS      -> E-EVIDENCE-MISSING; remedy: frob test run --base <ref>
$ frob test run --base main   -> test: ok ... selected: (none) ... ran: false      (no evidence, no reason)
$ frob land ~44G94PS      -> E-EVIDENCE-MISSING again
```

**Lost here: a loop.** The way out (`frob ticket evidence add ~ID --provider command --ref "cargo test" --accepts-all`) is only in the second bullet of the error. After it, `E-LAND-DIRTY` told the agent to `git add -A`, which would have committed `target/`; `SCOPE001` then named `frob lease widen --from-diff`, and the land succeeded with no next line.

### 4.5 `node` (`package.json`, no lockfile)

`frob next` is empty before and after `frob init`; `frob check` is clean; `crunk next` exits 2 with the remedy `crunk export`. **Lost at step 1.**

## 5. The breadcrumb contract

Five rules, each enforced by a test, so a new verb cannot ship without a trail.

1. **Every verb's one-liner says when.** The registry rejects the placeholder "`X` commands" and any one-liner without a use-condition clause ("Use when ...", "Run after ...", "Before landing, ..."). Group verbs get a real one-liner naming their most common child.
2. **Every `--help` ends with a `Next:` line and a `Learn:` line**, generated from two registry fields per verb: `next` (the command usually run after this one, or `none: <reason>` for terminal verbs such as `land` that then point back to `frob next`) and `topic` (a tutorial id that exists). This is adoption.md section 8's `See also` epilogue, made mandatory.
3. **Every outcome carries `next_command`.** Errors: every code except usage errors carries a structured `RemedyCommand` as `error.next_command` (today's `error.command` renamed so it is greppable), proved runnable by `Cli::check_remedy`; usage errors carry the verb's registry `example` as `next_command`. Successes: the envelope gains `next_command` (optional), rendered in text as one `next:` line; empty states ("0 tickets", "nothing to do") must set it (`frob ticket new ...`, `frob check`). Steps that need a person keep `requires_human`.
4. **No dead ends at the front door.** `frob`, `grimble`, `crunk` with no args print `start here: <product> next` and `learn: <product> tutorial` (exit 2 stays, `next_command` = `<product> next`); `--help` has the same two lines after the verb list. `next` is never empty: with no `frob.toml` it says `frob init` (ADOPT000); with no commit or identity it says the git command first; when nothing is left it says `nothing to do; gate: frob check` and in agent mode prints that as one `none, frob check, frob tutorial first` line instead of nothing.
5. **Agent mode is one switch and it is honoured everywhere.** `GOB_AGENT` joins the marker list (and `AI_AGENT`, set by some harnesses), documented in `--help`; in agent mode every error renders as `code, next_command, topic` (no paragraph) and `tutorial --for agent` prints only the command blocks.

### The walk test (DS8)

`crates/gob-cli/tests/it/breadcrumbs.rs` (shared by the three products through the registry):

- For every registered verb path: the one-liner passes rule 1; the `--help` text ends with `Next:` and `Learn:`; `next` passes `check_remedy` (or is `none: <reason>`); `topic` is a built tutorial id.
- For every declared error code of every verb (the `exits(...)` and error enums the registry already lists): a constructed instance carries `next_command` that passes `check_remedy`; usage errors carry the `example`.
- In the four fixture repos of section 4 (bare, one-file Rust, node, agent harness), each leaf verb run bare with `--json` either succeeds with `next_command` set, refuses with `next_command` set, or is on an explicit allowlist with a reason; the test fails naming the verb that breaks the contract.
- **Built (DS8):** `Cli::crumb_walk` in `crates/gob-cli/src/walk.rs`, run by each product's `the_breadcrumb_walk_matches_the_shrinking_allowlist` test (`crates/{frob,grimble,crunk}/src/groups.rs`). From the bare product and from every live verb and verb-group page it reads the `Next:` line of `--help` and the `next_command` of the usage error an unknown flag gets (parsed only; no verb runs), and names each page that is a `dead-end` (no `Next:` naming a live page; a bare product not pointing at `next`), a `loop` (a `Next:` cycle that never passes `next`, the terminal that says `nothing to do` when done) or a `usage` gap (the usage `next_command` fails `check_remedy` or is not the page's `example`). Known gaps are listed with a reason in `crates/gob-cli/walk-allowlist.txt`; the test fails on an unlisted gap and on a listed one that is gone. Not yet walked: non-usage error codes per verb and the fixture-repo runs above. First run: 0 dead ends, 0 usage gaps, 27 loops after `check`'s `Next:` moved from `explain <rule>` to `next` (the check/explain loop every trail fell into).
- The journey property (DS17): starting from `frob next --json` in each fixture and following only `next_command`, the chain reaches a fixed point ("nothing to do") within N steps without repeating a step whose repository fingerprint did not change. A loop like section 4.2 fails the test.

## 6. Slices

Points use the adoption.md scale. Dependencies name AD slices where they overlap; each DS is one ticket.

| Slice | Content | Points | Needs |
|---|---|---|---|
| DS1 | No-arg front door: `frob`/`grimble`/`crunk` print `start here: <p> next`, `learn: <p> tutorial`, `next_command`; same two lines in top-level `--help` | 1 | none |
| DS2 | `next` never empty: ADOPT000 (`frob init` when no `frob.toml`), git commit and identity steps first, `nothing to do; gate: frob check`, agent-mode one-liner for the empty case | 3 | AD2 |
| DS3 | Gap fixes: ADOPT001 speaks on a manifest (`Cargo.toml`, `package.json`, `go.mod`) regardless of file count and offers `frob init --with grimble`; ADOPT003 offers `grimble vet refresh` when no snapshot exists and `grimble vet` records a marker once it ran; ADOPT004's command is `frob next --ci`; `next --ci` prints the snippet even with no workflow; `next.regressions` lists LADDER001 predicates | 3 | DS2 |
| DS4 | Agent switch: add `GOB_AGENT` and `AI_AGENT` to `AGENT_MARKERS`; agent-mode error rendering `code, next_command, topic`; `tutorial --for agent` | 2 | none |
| DS5 | Registry fields `next`, `topic`, `example` on every verb; generated `Next:`/`Learn:` epilogue; replace the 32 placeholder one-liners with when-lines | 5 | DS1 |
| DS6 | Envelope: `error.next_command` (rename of `command`) on every non-usage error, `example` on usage errors, success `next_command` rendered as `next:`; fix the fuzzy remedy that maps `crunk next` to `crunk export` | 3 | DS5 |
| DS7 | Empty-state and success crumbs: `init`, `ticket new`, empty `ticket list`/`doable`/`board`, `land`, `grimble init` (`grimble tutorial connect`), `crunk init`, `status`, `stats`, `refresh` | 3 | DS6 |
| DS8 | The walk test of section 5 over the three registries, with an allowlist file that must shrink | 3 | DS5, DS6 |
| DS9 | `explain` for error codes and verbs: `frob explain E-NO-CONFIG`, `frob explain land` (when, next, topic, example) generated from the registry; `grimble explain` and `crunk explain` resolve shared `ADOPT` and `LADDER` ids. **Built:** `ErrorDoc` registry (`crates/gob-cli/src/error_doc.rs`, checked by `Cli::crumb_problems`), `Cli::explain` (`explain_entry.rs`), shared pages in `gob_product::SHARED_PAGES`; every answer ends in `next:`, an unknown id gets the closest rule, code or verb as `next_command` | 3 | DS5 |
| DS10 | Agent onboarding: `init --agent` writes the `AGENTS.md`/`CLAUDE.md` block (AD7's block, now first), adds `next`, `tutorial`, `explain` to the allowlist, writes an absolute MCP command when the product is not on PATH, offers `frob agent install` for hooks, cleans its `.frob-bak`; SessionStart hook answers with the top `next` step and exits 0 with the `frob init` pointer when there is no config; drop the frob house rule from the `[agent] rules` default. **Built:** the block (`crates/frob/src/agent/block.rs`, every command checked by `check_remedy`; appended after the owner's text, replaced in place on a rerun; no digest or `frob stale` row yet), `crates/frob/src/init/agent_setup.rs` (MCP program, `next_command` = `frob agent install` until the Claude Code hooks are registered), `.frob-bak` removal in `agent/project.rs`, `session_start` in `agent_hook_cmd.rs` (`agent hook` needs no `frob.toml`); this repository keeps the house rule in its own `frob.toml` | 3 | DS2, AD7 |
| DS11 | MCP: `instructions` in `initialize` ("start with `<p>_next`; learn with `<p>_tutorial`"); grimble `serve` accepts a harness-launched stdio session (token from `GOB_SERVE_TOKEN` or no token on stdio) so a standard client can list tools; `init --agent` registers grimble and crunk servers when their configs exist. **Built:** `gob_serve::initialize_result` and `Server::with_instructions`; gob-cli names `<p>_next`/`<p>_tutorial` only when offered (`mcp_instructions`); grimble has no such tools, so its text names `check` and the `grimble next`/`grimble tutorial` commands; `Server::over_stdio` (tokenless only on stdio; `Server::new`, the network form, always needs a token), `GOB_SERVE_TOKEN` read in `grimble/src/serve_mcp.rs`; `McpServer` and `configure_servers` in `agent/project.rs`; `init/agent_setup.rs` registers a sibling when `frob_check::sibling_configured` says the repository uses it (grimble: a declared model file exists, since `frob init` writes a default `[grimble]` table and `grimble.toml` beside `frob.toml` is `E-CONFIG-OLD-FILE`; crunk: `crunk.toml`), at the copy `gob_exec::find_sibling` finds, bare when `PATH` finds that copy, else its absolute path, none when there is no binary | 3 | DS10 |
| DS12 | Tutorials the gaps name: frob `ci`, `agents`, `ratchet` (baseline, dismiss, ack, approve), `land` (work, check, evidence, land), `release`; grimble `vet`; repoint ADOPT topics to them. **Built:** `frob tutorial` topics `land`, `ratchet`, `ci`, `agents`, `release` and `grimble tutorial vet` (`docs/tutorial/`), every example run by the product's tutorial test (the grimble sh fences run in a project with a one-package `Cargo.lock`); ADOPT003 teaches `grimble tutorial vet` and ADOPT004 `frob tutorial ci`; `land`, `work`, `ack`, `dismiss`, `approve`, `grimble vet` and the `baseline`, `release` and `agent` groups name them as their `Learn:` topic. `frob tutorial drift` built later (ticket 01MAH6NS15MCTS7AX4S055RNCZ); `frob stale` does not name it as its `Learn:` topic yet | 5 | DS3 |
| DS13 | Land loop: `frob test run` that selects nothing says why and prints the `ticket evidence add --provider command` line; E-EVIDENCE-MISSING leads with whichever command applies; E-LAND-NOT-LEASED remedy `frob work <ticket>`; E-LAND-DIRTY suggests ignoring build directories instead of `git add -A` when untracked build output is the cause. **Built:** `frob test run` with an empty selection warns why (no change against the base, or the touched files that reach no test) and sets `next_command` to `frob_evidence::guard::command_evidence`; the guard leads with `missing_next_command` (`frob work` for a todo ticket, else `frob test run --base <ref>`), which `frob land` carries as `next_command`; lease and dirty refusals live in `crates/frob-land/src/remedies.rs`; `E-EVIDENCE-MISSING` and `E-LAND-NOT-LEASED` are `ErrorDoc` entries (`E-LAND-DIRTY` is not: its next step is a git command) | 2 | DS6 |
| DS14 | grimble without a model: `check`, `status`, `graph`, `matrix`, `exceptions list` say `no model: grimble init` (in the envelope, not a stderr WARN) **Built:** `crates/grimble/src/no_model.rs` (`mark`) adds the warning `no model: grimble init` and `next_command` = `grimble init` when the walk holds no `.grmb` file; a verb that names its own next command keeps it | 2 | DS6 |
| DS15 | Failing `check`: `E-NEGATIVE` carries `next_command` = `frob explain <first rule>`; the text view lists per finding its fix command or `explain`, replacing the generic newcomer line; the adoption footer from `next[]`. **Built:** `FindingsFailure::next_command` (rendered as `error.next_command` and a `next:` line); `crates/frob-check/src/hints.rs` picks the first failing finding's `frob check --fix --only RULE` (an edit fix is attached) or `frob explain RULE`, and the text footer lists one such command per distinct rule (first eight) then one line per `next[]` gap; a failure with its own `next_command` no longer gets the generic `help: likely next commands` line. `check`'s `Next:` already points at `next` (DS8), so the walk allowlist had no `check` line to drop | 3 | DS6, AD4 |
| DS16 | Ship a crunk binary with `next` and structured crunk remedies (`crunk init` on E-NO-CONFIG); `config sync` on a repo with no `frob.toml` refuses and names `frob init` **Built:** `crunk next` (`crates/crunk/src/next_cmd.rs`) and the `E-NO-CONFIG` `ErrorDoc` with `next = init` already shipped under DS7 and DS9; `config sync` is no longer a no-config verb (`crates/frob/src/first_run.rs`), so without `frob.toml` it refuses with `E-NO-CONFIG` and the structured `frob init` | 1 | DS6 |
| DS17 | Journey test: the four fixtures plus `docs-only`, following only `next_command` from `frob next --json` to a fixed point; fails on a loop or a dead end before level 1 **Built:** `crates/frob/tests/it/journey.rs` walks bare, one-file Rust, node and docs-only trees and all six adoption fixtures (`tests/fixtures/adoption`) by following only `next_command` with a step budget, running git, frob, grimble and crunk steps; a step offered twice with an unchanged fingerprint fails as a loop. `frob next --ci` (ADOPT004) prints a step for a person to paste and changes nothing frob can see, so the walk stops at it as a documented human terminal (`HUMAN_TERMINALS`). Not built: an agent-harness journey (ADOPT006, AD8) and a `requires_human` field on `next` steps | 3 | DS2, DS3, DS8, DS13 |

Total 49. Order: DS1, DS4 (no dependencies, 3 points) remove the two front-door dead ends; DS2 + DS3 (6) make `next` truthful in every scratch repo; DS5, DS6, DS8 (11) are the contract and its test; the rest fill in behind the test's shrinking allowlist. **Cheapest cut: DS1 + DS2 + DS3 + DS4 (9 points)**: after it, each journey in section 4 except 4.4 has a next step at every point.

## 7. Open decisions (with defaults)

| # | Decision | Default |
|---|---|---|
| DS-1 | `frob` with no args keeps exit 2 (usage) and adds the pointer, rather than becoming an alias of `next` with exit 0 | keep exit 2 |
| DS-2 | `next_command` replaces `error.command` (pre-v1 free rename) rather than living beside it | replace |
| DS-3 | Terminal verbs declare `next = none: <reason>` and render `Next: frob next` rather than having no line | render `frob next` |
| DS-4 | ADOPT001 speaks on a manifest regardless of size (a guess, so still a gap, never a failure) | yes |
| DS-5 | grimble `serve` on stdio needs no token (the harness launched it; the token guards shared transports) | yes, stdio only |
| DS-6 | The `[agent] rules` default is empty; a repository writes its own house rules | yes |

Not verified: the AD3 fixture tests and the `adoption_gaps` tests were not run (no compile); crunk behaviour is from a 0.533.7 binary; `frob self update` and the three `serve` loops beyond `tools/list` were not exercised; the GitHub-backed paths (`refresh` against a remote, branch protection, base CI) were seen only in their no-remote form.
