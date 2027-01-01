# Verbs the guides do not walk through

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user

Reference (Diataxis: lookup). One line per verb that has no tutorial: when you
reach for it, and where its flags are. Every verb takes `--help`; the exhaustive
tables are [frob](../reference/cli/frob.md), [grimble](../reference/cli/grimble.md)
and [crunk](../reference/cli/crunk.md) (generated). New to frob? Start with
[quickstart.md](quickstart.md).

## frob: adopting a repository that already has findings

| Verb | Use it when |
|---|---|
| `frob baseline adopt RULE --reason TEXT --ticket T` | A rule is red on existing code and `fail_on = "error"` blocks everything. Records the standing findings of `RULE` as debt owned by ticket `T`; new findings still fail. |
| `frob baseline list [RULE]` | You want to see what is baselined. Prints every baselined key with the finding text recorded at adopt or prune, optionally of one rule. Read-only. |
| `frob baseline prune` | Some baselined findings are fixed. Removes the keys whose finding no longer occurs (judged by one full unscoped check). |
| `frob rule dismiss RULE FINGERPRINT --reason TEXT` | One finding is a false positive: record it in the precision history instead of excepting it in code. |
| `frob approve accept:PATH:RULE` | A `frob:accept` needs the second-identity approval its policy asks for. |

## frob: landing, claims and parallel work

| Verb | Use it when |
|---|---|
| `frob train status\|run\|drain\|drop` | Several tickets are ready to land. The land train batches them (`[land] train`, `train_max`): `status` shows the queue, `run` lands one round, `drain` runs rounds until empty, `drop` removes an entry with a reason. |
| `frob claim touch\|hold\|resume\|notices\|evict\|restore` | A claim is the holder's right to a ticket, with an idle clock (`[claims]`). `touch` is the heartbeat an agent hook sends, `hold` pauses the clock while you are away, `evict` parks an idle holder's work and frees the ticket, `restore` brings it back as `ticket/<handle>`. A claim is not a [lease](../glossary.md#ticket-lease), which is the file globs. |
| `frob ticket requeue TICKET --reason TEXT` | You leased a ticket and will not finish it now. Releases the lease and moves the ticket back to `todo` so someone else can take it. |
| `frob config show\|sync` | `show` prints every config table merged (defaults, then `frob.toml`) with provenance; `sync` adds the knobs a materialized table is missing to `frob.toml` and keeps your comments (rule CFG001 flags the absent ones). |
| `frob migrate --reason TEXT --ticket T` | Once, when upgrading from v1: converts `frob-ratchet.lock.json` into `frob-baseline.toml` and deletes the lock. See [../migration/upgrade-from-v1.md](../migration/upgrade-from-v1.md). |
| `frob coord status` | List the live full `frob check` runs of every worktree of the repository. |

## frob: ticket upkeep

| Verb | Use it when |
|---|---|
| `frob ticket comment ID --body TEXT` | Add a note, decision, question or answer to a ticket's thread. |
| `frob ticket link ID TARGET --kind K` / `unlink` | Add or remove a typed link (blocks, relates, duplicates) between two tickets; both are idempotent. |
| `frob ticket drop ID --reason TEXT` | The work will not be done: close it as wont-fix. |
| `frob ticket reopen ID --reason TEXT` | A done ticket was not: put it back in `todo`. |
| `frob ticket closeout ID --reason TEXT` | The work landed without the ticket (a hotfix): close it after the fact with bound evidence and a reason; takes no lease and counts toward no cycle. |
| `frob ticket usage add ID --input N --output N` | Record token usage as an audit event; `frob status --view stats` sums it into cost per token. |
| `frob lease release` / `lease rekind` | Release the lease on a finished-but-unlanded ticket (`land` re-takes it), or re-claim it as a human or a labelled agent to switch its idle window. |
| `frob cycle list\|plan\|unassign\|close` | List cycles, propose (`--apply` assigns) a fill from ready work in rank order, take a ticket out, or close the cycle and carry unfinished work. |
| `frob milestone list\|show` | List milestones, or show one with its epics and exit criteria. |
| `frob ticket list --doable [--newcomer] [--crate C] [--product P]` | You want a ticket to start: lists `todo` tickets with no open blocker and an unleased scope; `--newcomer` keeps the good-first ones, smallest first. |
| `frob ticket triage accept\|decline\|snooze\|duplicate` | Clearing the inbox of `triage` tickets: accept them into `todo`, close them as wont-fix with a reason, hide them until a date, or close one as a duplicate of another. |
| `frob ticket proposals list\|accept\|decline` | A tracker asked for a field change on a ticket: `list` shows the pending proposals, `accept` (at a terminal) shows the diff then applies it, `decline` records a reason and leaves the ticket alone. |
| `frob ack [SYMREF\|PATH]...` | A code symbol and a doc are bound and one changed on purpose (see [ack](../glossary.md)): records the digests in `frob.lock` and commits it; `--all` re-acks every acked symbol and `frob:doc` binding. Learn: `frob tutorial drift`. |
| `frob remote refresh`, `frob remote status` | Probe the remote for freshness (bounded, never prompts), or print the cached one-line freshness; see [hooks.md](hooks.md). |
| `frob doc remap` | A document moved: rewrites markdown links, `frob:doc` targets, `.grmb` refs and prose citations to the anchors named in `docs/MOVED.toml`. |
| `frob agent status\|digest` | `status` reports drift between the repository's agent manifest and each agent's home (exit 1 on drift); `digest CMD...` runs a command, stores its full output and prints the head, tail and error lines, for long logs an agent should not paste whole. |
| `frob graph list\|why` | The transitive dependents of a symbol grouped by file; or the bindings and acks that make a finding fire for it. |

## frob: trackers, rules and onboarding

| Verb | Use it when |
|---|---|
| `frob mirror list\|render\|alias\|recreate` | Mirroring tickets to an issue tracker. `list` lists what would be mirrored without calling the tracker, `render` prints one ticket's tracker-independent projection, `alias` records a tracker key (PROJ-123) so `ticket show` finds it, `recreate` replaces an issue the tracker deleted. Design: [../design/mirror/model.md](../design/mirror/model.md). |
| `frob rule new ID --from FILE:LINE` | Start a rule: scaffolds `rules/ID.grl` from the code at that spot (`--dry-run` shows it only). Then `frob rule test`, `check`, `fmt` and `why` build and debug it. |
| `frob ticket plan` | Propose (or create) tickets for design entities that no live ticket implements. |
| `frob tutorial tour`, `frob teach`, `frob profile show` | The repository tour, forgetting taught rules so the next check explains in full, and the `newcomer`/`experienced` reader profile. |
| `frob pack trust` | Review untrusted packs; needs a terminal and a person. |
| `frob self update` | Check GitHub releases and install a newer frob, then offer grimble and crunk. `--check` only reports; `--nightly` takes the dev build. See [update](../design/frob/update.md). |

## grimble

| Verb | Use it when |
|---|---|
| `grimble vet` | Vet the locked dependencies: advisories, unvetted additions, duplicate versions and registry metadata. `vet refresh` updates the advisory snapshot. |
| `grimble shrink [--apply]` | The model grants more than the code uses: propose (and with `--apply` perform) removing unobserved grants and `owns` for unowned directories. |
| `grimble explain ID` | When a finding, error code or verb is unclear: print its page offline (a rule page, or an error code's or verb's when, next step, topic and example); an unknown id exits 2 with the closest ids. |
| `grimble exceptions list` | List the `accept`, `defer` and `hotfix` exceptions of the model with their suppress counts, to see which waivers are still in use. |
| `grimble scenario trace` | Show a scenario's derived path from goals to steps with its verification status. |
| `grimble why TARGET` | A finding or a pass is a surprise: explains why the call site `file:line` or the symbol `file::symbol` is allowed or denied. |
| `grimble graph show`, `grimble scenario show --prose SCENARIO` | `graph` exports the model graph with design status and obligations; `scenario show --prose` renders a planning scenario as numbered English steps for PMs and designers. |
| `grimble config show --for FILE`, `grimble config diff` | Which packs and rules apply to a file and the `grimble.toml` line that switched each pack on; `diff` compares the policy at `--base` with `--head`. |
| `grimble rule test\|check\|fmt\|new\|why\|words` | Build and debug your own `.grl` rules; `rule check` compiles them (default: every one under the workspace) and exits 1 on an error. |
| `grimble schema` | Print the JSON schema of the output envelope and of every config table; `--schema` on any verb prints that verb's data schema. |
| `grimble status`, `grimble status --view matrix` | Grant count and breadth per node with the delta since the lock; the capability matrix. |

The first-run tutorials are [grimble.md](grimble.md), [grimble-scenarios-and-rules.md](grimble-scenarios-and-rules.md), [ticket-triage.md](ticket-triage.md) and
[crunk-quickstart.md](crunk-quickstart.md).

## Verbs the design pages mention that do not exist

These are planned, not built, and the CLI answers them with a usage error: `frob fleet`, `frob fix`,
`frob coverage`, `frob worktree`, `frob forecast` (the forecast is a line in `ticket show` and
`release status`), `frob mirror status|init`, `frob hook` (use `frob agent hook`), and the grimble
`packs`, `pack build`, `explore` and `select` verbs. `frob serve` and `grimble serve` speak MCP over
stdio only.

Why this exists: see the baseline card in [why/frob.md](../why/frob.md#evidence-and-tests) and the other cards in [why/](../why/README.md).
