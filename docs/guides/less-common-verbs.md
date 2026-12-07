# Verbs the guides do not walk through

Status: current
Owner: frob
Decisions: none
Audience: user

Reference (Diataxis: lookup). One line per verb that has no tutorial: when you
reach for it, and where its flags are. Every verb takes `--help`; the exhaustive
tables are [frob](../reference/cli/frob.md), [grimble](../reference/cli/grimble.md)
and [crunk](../reference/cli/crunk.md) (generated). New to frob? Start with
[quickstart.md](quickstart.md).

## frob: adopting a repository that already has findings

| Verb | Use it when |
|---|---|
| `frob baseline adopt RULE --reason TEXT --ticket T` | A rule is red on existing code and `fail_on = "error"` blocks everything. Records the standing findings of `RULE` as debt owned by ticket `T`; new findings still fail. |
| `frob baseline prune` | Some baselined findings are fixed. Removes the keys whose finding no longer occurs (judged by one full unscoped check). |
| `frob dismiss RULE FINGERPRINT --reason TEXT` | One finding is a false positive: record it in the precision history instead of excepting it in code. |
| `frob accept-review RULE PATH` | A `frob:accept` needs the second-identity review its policy asks for. |

## frob: landing, claims and parallel work

| Verb | Use it when |
|---|---|
| `frob train status\|run\|drain\|drop` | Several tickets are ready to land. The land train batches them (`[land] train`, `train_max`): `status` shows the queue, `run` lands one round, `drain` runs rounds until empty, `drop` removes an entry with a reason. |
| `frob claim touch\|hold\|resume\|notices\|evict\|restore` | A claim is the holder's right to a ticket, with an idle clock (`[claims]`). `touch` is the heartbeat an agent hook sends, `hold` pauses the clock while you are away, `evict` parks an idle holder's work and frees the ticket, `restore` brings it back as `ticket/<handle>`. A claim is not a [lease](../glossary.md#ticket-lease), which is the file globs. |
| `frob coord status` | List the live full `frob check` runs of every worktree of the repository. |

## frob: trackers, rules and onboarding

| Verb | Use it when |
|---|---|
| `frob mirror run\|render\|alias\|recreate` | Mirroring tickets to an issue tracker. `run` lists what would be mirrored without calling the tracker, `render` prints one ticket's tracker-independent projection, `alias` records a tracker key (PROJ-123) so `ticket show` finds it, `recreate` replaces an issue the tracker deleted. Design: [../design/mirror/model.md](../design/mirror/model.md). |
| `frob rule new ID --from FILE:LINE` | Start a rule: scaffolds `rules/ID.grl` from the code at that spot (`--print` shows it only). Then `frob rule test`, `check`, `fmt` and `why` build and debug it. |
| `frob plan` | Propose (or create) tickets for design entities that no live ticket implements. |
| `frob tour`, `frob teach`, `frob profile` | The repository tour, forgetting taught rules so the next check explains in full, and the `newcomer`/`experienced` reader profile. |
| `frob trust` | Review untrusted packs; needs a terminal and a person. |

## grimble

| Verb | Use it when |
|---|---|
| `grimble vet` | Vet the locked dependencies: advisories, unvetted additions, duplicate versions and registry metadata. `vet-refresh` updates the advisory snapshot. |
| `grimble shrink [--apply]` | The model grants more than the code uses: propose (and with `--apply` perform) removing unobserved grants and `owns` for unowned directories. |
| `grimble trace` | Show a scenario's derived path from goals to steps with its verification status. |
| `grimble status`, `grimble matrix` | Grant count and breadth per node with the delta since the lock; the capability matrix. |

The first-run tutorials are [grimble.md](grimble.md) and
[crunk-quickstart.md](crunk-quickstart.md).

## Verbs the design pages mention that do not exist

These are planned, not built, and the CLI answers them with a usage error: `frob fleet`, `frob fix`,
`frob coverage`, `frob worktree`, `frob forecast` (the forecast is a line in `ticket show` and
`release status`), `frob mirror status|init`, `frob hook` (use `frob agent hook`), and the grimble
`packs`, `pack build`, `explore` and `select` verbs. `frob serve` and `grimble serve` speak MCP over
stdio only.

Why this exists: see the baseline card in [why/frob.md](../why/frob.md#evidence-and-tests) and the other cards in [why/](../why/README.md).
