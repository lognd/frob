# Every command and what becomes of it

> **Status:** draft | **Owner:** frob | **Decisions:** FL23, FL30, FL31, FL32, CK15, D56 | **Audience:** contributor | **Implementation:** planned

The list behind [FL23](04-frob.md#fl23). It names each of the 196 commands that exist today; a script compared it with the command pages and with the code, and none is
missing. Six were built on 24 and 25 December and are not on the generated page yet. Two more stand in every program:
`schema` stays as it is, and `serve` stays, now made from the list of commands. Five old names that still run without being listed go as well, with F20:
`cycle velocity`, `start`, `ticket brief`, `ticket contention`, `ticket triage list`.

| | Today | stay as they are | stay, changed | join another or get a new name | go |
|---|---|---|---|---|---|
| frob | 129 | 25 | 40 | 45 | 19 |
| grimble | 29 | 2 | 18 | 9 | 0 |
| crunk | 38 | 9 | 12 | 7 | 10 |
| **all** | **196** | 36 | 70 | 61 | 29 |

An old name goes in the ticket that brings its replacement, together with its help, tutorial, hooks and pages. The column *goes with* names that ticket:
a key of [05-tickets.md](05-tickets.md), or the handle of a ticket that exists. From then on the old name does not run;
it is answered with the right line (the list `guesses` of each command).

## New

| In | Command | What it does | Decision | Goes with |
|---|---|---|---|---|
| all three | `reject SUBJECT --reason` | a no, by anybody; in crunk only where frob is not used | FL21 | F45, C21 |
| all three | `trust` | what this repository brings along may start on this computer; follows the default branch | FL20 | F38 |
| frob, crunk | `exceptions list` | all that is owed, by end | FL22 | F19 |
| frob, grimble | `rule list` | the rules in force | FL23 | F21 |
| frob, crunk | `config diff --base REF` | what gets looser or stricter. New in crunk: `config show` too | FL19 | F15 |
| all three | `config sync` | adds the settings of a new version, each with its value. New in grimble and crunk | FL31 | F46 |
| grimble | `stale` | looks, yes and no that are open, with the sum that `approve --reviewed-set` takes | FL21 | F08 |
| frob, grimble | `symbol show NAME` | where, called by, tested by, written about. New in grimble: `symbol list` too | FL23 | F21 |
| frob | `sync` | fetch and send tickets, claims and results; `--fetch-only` sends nothing | FL15, FL17 | F10 |
| frob | `owner` | open questions for the owner | D48 | `01MANDE06G845K2P44V9EDE64N` |
| frob | `ticket release K` | give the claim back | FL16 | F10 |
| frob | `ticket split K --criterion N --reason` | move a criterion into a child ticket | FL15 | F06 |
| frob | `ticket import FILE` | many changes at once, all or none; refuses home folders, addresses and secrets; `--from shop` for another project's reports | FL24 | F24 |
| frob | `ticket repair` | mend the ledger, also to a new form; `--close-list FILE` once, for the old landed tickets (FL29) | FL17 | F12 |
| frob | `milestone move EPIC VERSION`, `milestone update`, `milestone drop` | an epic slips, a sentence changes, a version falls away; each with a reason | FL27 | F44 |
| frob | `changelog new K`, `changelog show [VERSION]` | one line for users, or why it is not for them; what a release says or will say | FL32 | F53 |
| frob | `mirror run` | prints what it would write; it writes only inside the workflow, `--resync` compares every ticket | FL18 | `D08W4A6` |
| frob | `agent run -- COMMAND` | run something long: lock, whole output kept, short answer | FL23 | F20 |
| grimble | `pack update NAME DIR` | new version of a pack, with what starts and what stops | D57 | L15 |
| crunk | `show [PAGE, PAGE.VIEW, PART]` | pictures and the table of facts | CK2, CK15 | C16 |
| crunk | `diff [REF] [--before DIR]` | what this change does to the pictures | CK2, CK15 | C11 |
| crunk | `export json` | one entry for each value of an axis, for every other reader | CK5 | C02 |
| crunk | `import css FILE` | take over colours and sizes from a style sheet | CK5 | C03 |
| crunk | `rule new`, `rule test` | rules about what a measured page shows | D56 | L12 |

## frob

**Stay as they are:** `agent brief`, `agent hook`, `agent uninstall`, `config show`, `config sync`, `cycle close`, `cycle list`, `cycle show`, `cycle unassign`, `fmt`,
`milestone add`, `milestone list`, `mirror list`, `mirror show`, `refactor list`, `release adopt`, `self update`, `test run`, `ticket comment`, `ticket evidence list`,
`ticket link`, `ticket triage snooze`, `ticket unlink`, `tutorial`, `tutorial tour`.

| Stays | What changes | Goes with |
|---|---|---|
| `ack` | one's own look only; writes a line in `frob.acks`; no reviewer flags, no `--all` | F17 |
| `agent install` | also writes the files that `agent sync` wrote | F20 |
| `approve` | always somebody else's yes: `--review`, or `--reviewer N --verdict FILE`; `--reason TEXT` after a no (F45); any number of subjects, of all three programs; `--override-self REASON` while only one person is listed | F08 |
| `baseline adopt` | needs a yes; writes `PLACE = N` | F18 |
| `check` | new `--release` and `--format sarif` (F24); `--only`, `--ticket`, `--fix`, `--skip-tools`, `--base`; says in one line which version judges (F57); reads no `CI` | F20 |
| `cycle assign` | refuses a ticket that cannot start; more than fits needs a reason | F27 |
| `cycle new` | needs `--goal` | F27 |
| `cycle plan` | writes only with `--apply-plan ID` | F23 |
| `doctor` | also shows tools, agents' files and caches | F20 |
| `explain` | takes a word, rule, code, command, place, node or fingerprint; without one it lists them | F21 |
| `init` | level 0; `--with ci|tickets|release|grimble|crunk`, `--fix`; overwrites nothing | F25 |
| `land` | each call takes the next step and returns, `--wait 9m` keeps it open (FL30); all green tries land as one batch; no `--no-evidence` (FL29) | `TTT7E5Z` |
| `milestone new` | version and one sentence | F27 |
| `milestone show` | its epics, counted: done, dropped, open | F27 |
| `next` | also planning lines, hints, idle claims | F28 |
| `refactor move` | `--apply-plan ID`; also rewrites links in pages | F23 |
| `refactor rename` | `--apply-plan ID` | F23 |
| `release bump` | writes the next number with `-dev` | F02 |
| `release cut` | no state, one step per call, tag last (FL14); `--from PLACE` brings a repair out of a private copy (FL35, F59) | F01 |
| `release status` | epics, repairs, debts of the model, and what only a release asks for (FL14); no criteria | F01 |
| `stale` | lists looks, yes and no, and prints the sum of the list | F08 |
| `status` | never runs a check, says how old; views `work`, `landing`, `stats`, `quality` (F30), `law` (L23) | F22 |
| `symbol list` | `--path GLOB`; also searches the reasons in the tables `forbidden_import` and `home` | F21 |
| `test fetch` | gets the lists of a run by itself, all parts, and the shots of its pages (CK10, FL28) | F54 |
| `test prove` | `--batch` asks for all bugs landed since the last run, `--audit` tries old proofs again (FL10, FL28) | `YM52KS9` |
| `test record` | `--result FILE --state-to FILE` writes how a run ended (FL30); `--junit FILE` also for a runner frob does not know | F48 |
| `test show` | lists that are complete, and what is missing | F29 |
| `ticket close` | also after the fact; refused while the ticket owns old debt; `--duplicate-of K2`, no `--no-evidence` | F39 |
| `ticket doctor` | only reads | F12 |
| `ticket drop` | a child made by `split` needs a yes | F06 |
| `ticket evidence add` | `--test NAME --accepts N`; needs no run; names criteria by their words; evidence by a command goes | F39 |
| `ticket evidence waive` | for one thing: `--accepts N`, `--scope regression` or `--test NAME`; always with a yes (FL29) | F29 |
| `ticket list` | `--path`, `--milestone`, `--missing`, `--waits-for`; one order | F28 |
| `ticket new` | `--touches GLOB`, `--new-label`; `todo` when it has a criterion and a parent; a bug asks for `--caused-by K` or `unknown` (F29) | F28 |
| `ticket plan` | needs no flag; `--apply-plan ID` | F26 |
| `ticket reopen` | notes the commit; older proof no longer counts | F05 |
| `ticket show` | shows landed, reverted, what it waits for, its address | F04 |
| `ticket triage accept` | also a change from GitHub, `--revision R` or `--ticket` when several things are open; asks the same as `new` | F14 |
| `ticket update` | `--add-alias`, `--new-label`; no `--from` | F24 |
| `work` | claims with a commit, an epic too; `--steal --reason`, `--without-claim --reason`, `--next`, `--here`, `--from release/X.Y` | F09 |

| Today | Now | Goes with |
|---|---|---|
| `agent digest` | `agent run`: runs a command, keeps the whole output, prints head, tail and errors | F20 |
| `agent heavy` | `agent run`: takes the build lock when the command is known to be heavy, or with `--heavy` | F20 |
| `agent profile` | `agent run`: keeps its own list of heavy commands | F20 |
| `agent status` | `doctor` | F20 |
| `agent sync` | `agent install` | F20 |
| `baseline prune` | `check --fix` | F18 |
| `board show` | `status --view work` | F28 |
| `claim evict` | `work K --steal --reason TEXT` | F09 |
| `claim notices` | `next` | F10 |
| `coord status` | `status` | F10 |
| `doc remap` | `refactor move` | F23 |
| `graph list` | `symbol show` | F21 |
| `graph why` | `explain PLACE` | F21 |
| `lease list` | `status --view work` | F28 |
| `mirror alias` | `ticket update K --add-alias KEY` | F24 |
| `pack trust` | `trust`: once in a clone, for this computer (FL20). The team's yes is `approve pack:NAME` | F38 |
| `release changelog` | `release cut`: `changelog show` prints the section before | F02 |
| `release notes` | `changelog show VERSION` | F53 |
| `remote refresh` | `sync` | F10 |
| `remote status` | `status` | F10 |
| `rule check` | `grimble rule test` | L12 |
| `rule fix` | `check --fix --only ID` | F20 |
| `rule fmt` | `grimble fmt` | L12 |
| `rule new` | `grimble rule new` | L12 |
| `rule test` | `grimble rule test` | L12 |
| `rule why` | `explain PLACE --rule ID` | F21 |
| `rule words` | `explain`: without a word it lists them | F21 |
| `ticket branch init` | `init --with tickets` | F25 |
| `ticket closeout` | `ticket close` | F39 |
| `ticket evidence fetch` | `ticket evidence show`: a command that reads ends in `show` | F20 |
| `ticket fragment` | `changelog new K` | F53 |
| `ticket migrate` | `ticket repair` | F12 |
| `ticket proposals accept` | `ticket triage accept` | F14 |
| `ticket proposals decline` | `ticket drop` | F14 |
| `ticket proposals list` | `ticket list --category triage` | F14 |
| `ticket reindex` | `ticket repair` | F12 |
| `ticket requeue` | `ticket release K` | F10 |
| `ticket triage decline` | `ticket drop` | F20 |
| `ticket triage duplicate` | `ticket close K --duplicate-of K2` | F20 |
| `ticket url` | `ticket show` | F04 |
| `ticket usage` | `ticket usage add` | F20 |
| `train drain` | `land` | `TTT7E5Z` |
| `train drop` | `reject ticket:K`: or the link `blocks`, when it only waits for another ticket | F45 |
| `train run` | `land` | `TTT7E5Z` |
| `train status` | `status --view landing` | `Y418002` |

| Goes | Why | Goes with |
|---|---|---|
| `claim hold` | nothing is lost when somebody takes over (FL16) | F09 |
| `claim restore` | nothing is parked any more | F09 |
| `claim resume` | see `claim hold` | F09 |
| `claim touch` | a push is the sign of life | F09 |
| `lease rekind` | names are never compared | F09 |
| `lease release` | files are never held | F09 |
| `lease widen` | a change may touch files the ticket does not name (small point 17) | F37 |
| `ledger merge` | nothing to merge (FL17) | F11 |
| `migrate` | no `migrate` anywhere | F20 |
| `milestone criterion add` | no exit criteria (FL27) | F27 |
| `milestone criterion remove` | no exit criteria | F27 |
| `milestone evidence add` | no exit criteria | F27 |
| `milestone evidence list` | no exit criteria | F27 |
| `mirror recreate` | an input of the workflow | F14 |
| `profile set` | one text for everybody | F20 |
| `profile show` | see `profile set` | F20 |
| `rule dismiss` | a rule is judged on 40 random places | L21 |
| `teach reset` | `explain` prints the whole page each time | F20 |
| `ticket backfill` | the first complete full run closes what its tests show, one list closes the rest (FL29) | `79RCDVV` |

## grimble

**Stay as they are:** `doctor`, `tutorial`.

| Stays | What changes | Goes with |
|---|---|---|
| `ack` | as in frob | F17 |
| `approve` | as in frob, for its own subjects | F08 |
| `baseline adopt` | as in frob | F18 |
| `check` | also runs the project's own rules; `--release`, `--only`, `--ticket`, `--fix`, `--base` | F41 |
| `config diff` | also in frob and crunk | F15 |
| `config show` | shows packs with their pin | L14 |
| `exceptions list` | all that is owed: accept, exempt, sorry, planned, assumed, rules off, baseline | F19 |
| `explain` | as in frob; a node or place shows permission, uses and policy | F21 |
| `fmt` | also `.grl` files | L22 |
| `graph show` | takes one item; `--format mermaid` for `--mermaid` | F41 |
| `init` | level 0; writes `policy small` from the code | L16 |
| `next` | also hints | L06 |
| `rule new` | takes family and slug, picks the number | L05 |
| `rule test` | also says whether the file loads and whether it is judged per file | L12 |
| `scenario show` | `--trace` prints the path; `--format md` and `--format mermaid` for `--prose` and `--mermaid`; `--json` for a reviewer's packet | F41 |
| `shrink` | `--apply-plan ID` | F23 |
| `status` | views `vmodel`, `plan`, `docs`, `law` (L23); says how old | F22 |
| `vet` | a missing or old list is `not_run=1(vet)`; also reads the actions of workflows (D62) | F41 |

| Today | Now | Goes with |
|---|---|---|
| `baseline prune` | `check --fix` | F18 |
| `rule check` | `rule test` | F41 |
| `rule fix` | `check --fix --only ID` | F41 |
| `rule fmt` | `fmt` | L22 |
| `rule why` | `explain PLACE --rule ID` | F21 |
| `rule words` | `explain`: without a word it lists them | F21 |
| `scenario trace` | `scenario show --trace` | F41 |
| `vet refresh` | `vet update` | F41 |
| `why` | `explain PLACE` | F21 |

| Goes | Why | Goes with |
|---|---|---|

## crunk

**Stay as they are:** `doctor`, `export css`, `export dtcg`, `export figma`, `export tailwind`, `export uss`, `import dtcg`, `tokens rename`, `tutorial`.

| Stays | What changes | Goes with |
|---|---|---|
| `approve` | only where frob is not used; with frob it prints the line `frob approve page:NAME.VIEW`; `--shots DIR`, `--add FILE` | C21 |
| `baseline adopt` | as in frob | F18 |
| `check` | says what it did not run and why; `--release`, `--only`, `--ticket`, `--fix`, `--base`; no `--tier` | C15 |
| `explain` | as in frob | F21 |
| `export csharp` | to its path in `[crunk.export]` or to `--out`; `check --fix` writes all of them | C02 |
| `fmt` | the TOML files | C25 |
| `init` | writes `design/brief.toml` with its questions, an empty `[crunk]` and the helper for the tests (C09); the devices come into the test program with `check --fix` | C04 |
| `next` | also hints and questions | C14 |
| `render` | one file in, layout out, for programs | C25 |
| `rule list` | in all three programs | C25 |
| `status` | counts what is drawn, built and still `sorry`; view `law` (L23) | C14 |
| `tokens` | only prints; no `--target` | C02 |

| Today | Now | Goes with |
|---|---|---|
| `baseline prune` | `check --fix` | F18 |
| `cache ls` | `doctor` | C25 |
| `design show` | `show [PAGE.VIEW]` | C16 |
| `gallery render` | `show` | C16 |
| `gallery triage` | `diff` | C11 |
| `snapshot` | `diff` | C11 |
| `tokens diff` | `diff REF`: tokens that changed come first | C11 |

| Goes | Why | Goes with |
|---|---|---|
| `agent brief` | there is no second set of guidelines; the brief is `design/brief.toml` | C25 |
| `cache prune` | cleaned by itself (small point 8) | C25 |
| `design edit` | the design is a text file | C25 |
| `design list` | the design is a text file | C25 |
| `design new` | the design is a text file | C25 |
| `gallery check` | pictures are not stored | C25 |
| `gallery enumerate` | see `show` | C25 |
| `handoff ready` | no hand-off: the drawing counts until the page is built (CK2) | C14 |
| `handoff stamp` | see `handoff ready` | C14 |
| `tokens extract` | `check --fix` offers the token | C25 |

<a id="flags"></a>

## Flags

Today the three programs have 435 flags of single commands. 127 of them belong to commands that join another or go; 109 more go from commands that stay.
Whatever is not named here stays as it is. A flag goes in the ticket that changes its command (the tables above), and the old one is answered with the new line.

| Every command | |
|---|---|
| `--text` | goes. Text is what every command prints, also into a pipe or a log; JSON comes when somebody asks with `--json` |
| `--format` | `text`, `json`, `md`, `mermaid`; a command lists the forms it has. `auto` goes |
| `-q` | prints the lines `result:` and `next:` and nothing else |
| `--out FILE` of `crunk export NAME` | another place than `[crunk.export]` says; `-` prints it |
| `--dry-run` | every command that writes takes it, except the five that propose (FL24) |

| frob | Goes | New or changed |
|---|---|---|
| `ack` | `--all`, `--base-ref`, `--class`, `--revoke`, `--ticket`, `--until` | `--review`, `--reviewer`, `--reviewed-set` and `--verdict` stand at `approve` |
| `agent install` | `--check` | also `--allow-stale`, from `agent sync` |
| `approve` | `--ticket` | `--reason TEXT` answers a no; new: `--review`, `--reviewer N --verdict FILE`, `--reviewed-set D` |
| `baseline adopt` | - | `--ticket K`; without a ledger `--name WORD --owner WHO --until DAY` |
| `check` | `--allow-concurrent`, `--fail-on`, `--profile`, `--quick`, `--trust-from`, `--widen` | new: `--release`, `--format sarif`. `--ticket` reads the files from git; `--fix` also lowers the baseline and takes `--dry-run`; `--base` is what everything is compared with |
| `config sync` | `--adoption-level` | - |
| `cycle new` | - | `--goal` has to be there |
| `cycle plan` | `--apply` | new: `--apply-plan ID` |
| `doctor` | `--sorries` | - |
| `init` | `--adoption-level`, `--driver-command`, `--fix-driver` | `--ledger-ref` becomes `--branch`: the branch work lands on. `--with` takes `ci`, `tickets`, `release`, `grimble`, `crunk` |
| `land` | `--enqueue-only`, `--no-changelog`, `--no-evidence`, `--offline`, `--outcome`, `--override-base-ci`, `--profile`, `--push`, `--reason`, `--relaunch` | `--wait 9m` keeps the call open until there is something to do, at most that long |
| `milestone new` | `--criterion` | - |
| `next` | `--ci` | - |
| `refactor move` | `--apply`, `--plan-digest` | new: `--apply-plan ID` |
| `refactor rename` | `--apply`, `--plan-digest`, `--source-done` | new: `--apply-plan ID` |
| `release cut` | `--push` | `--override K`: cut although ticket K is open; needs a yes. New: `--wait 9m`, `--from PLACE` |
| `stale` | `--class` | `--diff` compares with the base |
| `status` | - | `--view work`, `landing`, `stats`, `quality`, `law`; `--width` from `board show` |
| `test fetch` | - | new: `--wait 9m`; without `--from` it downloads by itself |
| `ticket close` | `--no-changelog`, `--no-evidence`, `--no-land`, `--outcome` | new: `--duplicate-of K2`; `ticket drop` gives up |
| `ticket doctor` | `--evidence`, `--fix`, `--plan`, `--ratchet`, `--update-baseline` | how tickets closed says `status --view quality` |
| `ticket evidence add` | `--commit`, `--coverage`, `--defer`, `--fact`, `--fresh`, `--provider`, `--statement` | `--ref` becomes `--test NAME`; new: `--file PATH`, `--note TEXT` |
| `ticket evidence waive` | - | `--accepts N`, `--scope regression` or `--test NAME` |
| `ticket list` | `--product` | `--crate` becomes `--path GLOB`; `--doable` means the one "can start" (FL27) |
| `ticket new` | `--assignee`, `--capability`, `--class`, `--flavour`, `--new-scope`, `--persona`, `--so-that` | `--scope` becomes `--touches GLOB`, a guess that limits nothing; new: `--new-label`, `--caused-by` |
| `ticket plan` | `--apply`, `--findings`, `--from-design` | new: `--apply-plan ID` |
| `ticket triage accept` | - | new: `--revision R`, `--ticket` |
| `ticket update` | `--add-new-scope`, `--class`, `--from`, `--wait` | `--add-scope`, `--remove-scope` become `--add-touches`, `--remove-touches`; `--remove-acceptance`, `--clear-acceptance` need `--reason` and a yes; new: `--add-alias`, `--new-label` |
| `work` | `--anyway-days`, `--anyway-scope`, `--offline`, `--reclaim`, `--unplanned`, `--wait` | `--anyway` becomes `--without-claim`; new: `--from release/X.Y` |

| grimble | Goes | New or changed |
|---|---|---|
| `ack` | `--all`, `--rename` | - |
| `approve` | - | `--reason TEXT` answers a no |
| `baseline adopt` | - | as in frob |
| `check` | `--fail-on`, `--summary` | `--ticket-scope` becomes `--ticket K`; new: `--release`, `--fix`, `--dry-run`, `--skip-tools` |
| `graph show` | `--mermaid` | `--format mermaid` |
| `next` | `--ci` | - |
| `scenario show` | `--prose` | `--format md`; new: `--trace` |
| `shrink` | `--apply` | new: `--apply-plan ID` |
| `status` | - | `--view vmodel`, `plan`, `law`, `docs`; without one: what each node may do, and what of it is new |

| crunk | Goes | New or changed |
|---|---|---|
| `approve` | `--all`, `--non-interactive`, `--reject` | `--reason TEXT` answers a no; new: `--shots DIR`, `--add FILE` |
| `baseline adopt` | - | as in frob |
| `check` | `--changed`, `--contrast`, `--fail-on`, `--gate`, `--report`, `--static`, `--tier`, `--trust-node-tailwind` | `--ticket-scope` becomes `--ticket K`; new: `--release`; `--fix` also writes all exports |
| `export dtcg` | `--from` | - |
| `import dtcg` | `--out` | - |
| `init` | `--css-root`, `--force`, `--preset` | - |
| `next` | `--ci` | - |
| `render` | `--engine`, `--jobs`, `--out`, `--platform`, `--scenes`, `--screen`, `--state` | new: `--device NAME` or `--size 390x844`, `--axis theme=dark` |
| `status` | `--dry-run` | - |

<a id="settings"></a>

## Settings

`frob.toml` has 225 settings today: 74 stay, 42 move, 109 go. Those of crunk stand in [CK6](01-crunk.md#ck6).
"Looser" names the change that needs somebody else's yes ([FL31](04-frob.md#fl31)): `more`, `less`, `added`, `removed`, or `any`; words stand from strict to loose;
`free` asks nobody. All 42 moves come in one commit, with F46.

| Moves | Settings | To | Looser |
|---|---|---|---|
| `[tickets]` | `ref` | `[land] branch`, a plain name | any |
| `[check]` | `base` | `[land] branch` | any |
| `[land]` | `train_max` | `[land] batch_max` | free |
| `[evidence]` | `attesters`, `reviewer_agents` | `[reviewers.NAME]`: `emails`, `model` | any |
| `[review]` | `reviewer`, `runner`, `timeout_secs` | `[reviewers.NAME]`: `model`, `command`, `timeout_secs` | any; the time is free |
| `[lease]` | `generated_files` | `[generated.NAME] writes` | any |
| `[check]` | `setup` | `[generated.NAME] command`, with `tracked = false` | any |
| `[lease]` | `shared_files` | `[land] shared_files`: at a merge both added blocks stay | added |
| `[check]` | `size_cap` | `[check] max_file_bytes` | less |
| `[check]` | `process_spawners` | `[rules.PROC001] allow` | added |
| `[check]` | `output_presenters` | `[rules.PROC002] allow` | added |
| `[coh]` | `trivial`, `min_slice_statements` | `[rules.COH001] trivial`, `min_statements` | added, more |
| `[coh]` | `effect_calls` | `[rules.COH002] effect_calls` | removed |
| `[coh]` | `max_level_spread` | `[rules.COH003] max_spread` | more |
| `[coh]` | `vocab_min_cluster_words`, `vocab_stop_words` | `[rules.COH004] min_words`, `stop_words` | free: a hint |
| `[coverage]` | `threshold` | `[[rules.COV004.threshold]]` | less, removed |
| `[testing]` | `threshold` | `[[rules.COV005.threshold]]` | less, removed |
| `[invariants]` | `forbid_imports` | `[[tables.forbidden_import]]`: `package`, `files`, `except`, `because` (INV002); a row is compared as a whole | removed |
| `[invariants]` | `external_citations` | `[rules.DOC006] external` | added |
| `[log]` | `modules` | `[rules.LOG001] modules` | added |
| `[log]` | `extra_crates` | `[rules.LOG002] crates` | added |
| `[log]` | `exempt` | `exclude` of `[rules.LOG001]` and `[rules.LOG002]` | added |
| `[path]` | `allowed` | `[rules.PATH001] allow` | added |
| `[perf]` | `budget_ms`, `enforce` | `[rules.PERF001] budget_ms`, `enabled` | more, off |
| `[grimble]` | `accept_max_days` | `[rules.EXC011] max_days` | more |
| `[grimble]` | `dup_min_tokens`, `dup_min_occurrences` | `[rules.DUP001] min_tokens`, `min_copies` | more |
| `[grimble]` | `dup_scan` | `[rules.DUP005] enabled` | free: a hint |
| `[grimble]` | `dup_owners`, `dup_min_fn_tokens` | `[rules.DUP006] owners`, `min_tokens` | free: a hint |
| `[grimble]` | `large_lines` | `[rules.LARGE001] max_lines` | more |
| `[grimble]` | `modeled` | `[rules.SYS005] modeled` | removed |
| `[evidence]` | `nextest_profile`, `timeout_secs` | `[tests] nextest_profile`, `timeout_secs` | any; the time is free |
| `[evidence.dotnet]` | `path` | `[tests] dotnet` | any |
| `[evidence.unity]` | `editor` | `[tests] unity_editor` | any |

| Goes | Settings | What instead | Goes with |
|---|---|---|---|
| `[adoption]` | `hints` | hints stand in `frob next` and nowhere else | F25 |
| `[adoption]` | `skip` | a CI file with another name stands in `[ci]`; whoever cannot hold a level stays on a lower one | F25 |
| `[[adoption.skip]]` | `capability`, `reason`, `ticket` | see `skip` | F25 |
| `[check]` | `fail_on` | a new error stops, everywhere; what stands on the base as well stops nobody (FL22) | F20 |
| `[check]` | `fail_on_unresolved` | each rule says it itself ([D65](03-language.md#d65)) | L25 |
| `[check]` | `require_siblings` | a program that is not there is a check that did not run ([D65](03-language.md#d65)); on a PC it stops nobody | F31 |
| `[check]` | `sibling_retry_cap_secs`, `sibling_retry_factor` | a second try is fixed; `sibling_timeout_secs` stays | F31 |
| `[check]` | `telemetry` | `--timing` prints the times of a run; no file collects them | F20 |
| `[check]` | `fix_requires_scope` | `--fix --dry-run` shows first what would change | F20 |
| `[check]` | `not_useful_ceiling` | 40 places by lot say how good a rule is (D54) | L21 |
| `[claims]` | `count`, `evict_agent`, `evict_human`, `evict_rate`, `flap_repeat_days`, `max_hold_days`, `paused_max_days`, `soft_max_windows`, `warn_at` | nobody is evicted (FL16) | F09 |
| `[claims.class]` | `expedite`, `intangible` | there are no classes (FL27) | F09 |
| `[coh]` | `callee_trivial` | one row says it for a whole library, the methods of `Vec`; the rest is counted (D65) | L25 |
| `[compute]` | `dynamic_calls`, `effects`, `expansion_steps`, `normalization`, `notebook_order`, `public_signatures` | each rule says what it does when it cannot tell (D65) | L25 |
| `[coverage]` | `report`, `require_reports` | always `.frob/coverage/all.info`; a release asks for it where a threshold stands (FL30) | F47 |
| `[directives]` | `namespaces` | `frob:`, `grimble:`, `crunk:`, always | F19 |
| `[drift.doc_code]` | `error_after`, `severity`, `tier`, `warn_after` | one rule, DRIFT001, and it is an error (FL21) | F17 |
| `[drift.doc_doc]` | `error_after`, `severity`, `tier`, `warn_after` | there are no ties between pages (FL21) | F17 |
| `[drift.generated_pin]` | `error_after`, `severity`, `tier`, `warn_after` | GEN001 alone (FL20) | F16 |
| `[drift.tutorial]` | `error_after`, `severity`, `tier`, `warn_after` | a tutorial page asks for somebody else's yes; nothing to set (FL21) | F17 |
| `[evidence]` | `allowed_tools`, `report_fields`, `inline_max_bytes` | no evidence by a command (FL29) | F39 |
| `[gc]` | `land_target_budget_gb` | nothing is built at a landing (FL1) | F20 |
| `[grimble]` | `composition` | a scenario that owes its own evidence at every end is marked `critical` | L13 |
| `[grimble]` | `reach`, `require_ledger`, `rename_min_tokens`, `strict`, `unknowns` | one behaviour for everybody | L13 |
| `[grl]` | `disable`, `enabled`, `only`, `paths` | `[rules.ID]`, `--only`, the folder `rules/` | L13 |
| `[land]` | `block_branches`, `require_base_green`, `block_on_unknown_ci` | landing goes on when the last run was red, up to `untested_max` (FL7) | `TTT7E5Z` |
| `[land]` | `ci_ignore`, `ci_required` | the last job of the workflows in `[ci]` says it (FL30) | `TTT7E5Z` |
| `[land]` | `train` | several green tries always land as one batch; one at a time is `batch_max = 1` | `TTT7E5Z` |
| `[lease]` | `lock_timeout_ms`, `ttl_secs`, `waiter_ttl_secs` | files are never held (FL16); the ledger's own lock waits a minute | F09 |
| `[mirror]` | `kid`, `repo` | the workflow knows both (FL18) | F14 |
| `[packs]` | `severity` | an effect without a permission is an error; what is normal here stands in one `policy` (D58) | L16 |
| `[packs]` | `enabled`, `external`, `lock` | `[packs.NAME]`; the pin stands in `frob.lock` (D57) | L14 |
| `[pm]` | `done_requires` | fixed for everybody: what shows it stands in FL29, the line for users in FL32 | F39 |
| `[pm]` | `changelog_exempt_types`, `changelog_tests_only_types` | a line is asked for where users notice something (FL32) | F53 |
| `[pm]` | `max_story_points`, `pull`, `ready_min`, `sprint_gate`, `strict` | no plan can fail a check (FL27) | F27 |
| `[pm.classes]` | `expedite_max`, `intangible_share` | there are no classes (FL27) | F27 |
| `[pm.evidence]` | `summary_sources` | only full runs count (FL6) | F29 |
| `[pm.max_age_days]` | `in_progress`, `ready` | `next` shows what lies still (FL27) | F27 |
| `[pm.wip]` | `in_progress_per_identity`, `ready` | `next` shows it (FL27) | F27 |
| `[release]` | `registry_setup` | the publishing workflow says it (FL14) | F46 |
| `[release]` | `require_ci` | a release is made from a green run, always (FL14) | F01 |
| `[review]` | `max_output_bytes`, `require_verdict` | a yes is always the file with its answers (FL21); its largest size is fixed | F08 |
| `[sync]` | `publish_claims`, `push_wip` | a claim is a push. A repository that nobody pushes says so in `[sync] remote` of the clone's own file; a grave hole is repaired in a private copy (FL35) | F10 |
| `[sync]` | `stale_error_secs` | old data are named; they stop nothing | F10 |
| `[tests]` | `non_passing_counts` | a skipped test never counts (FL28) | F29 |
| `[tickets]` | `dir`, `index_writer`, `ref_mode` | one place, the branch of the ledger (FL17) | F12 |
| `[tickets]` | `good_first_max_points`, `good_first_min` | the label `good-first` is enough | F27 |
| `[ui]` | `teach` | `explain` tells why each time (FL23) | F20 |
| `[vmodel]` | `task_id_pattern` | a ticket has one form of name; what a goal still owes says `verified_by sorry because="..."` | `01MANDE06G845K2P44V9EDE64N` |

| Stays | Looser |
|---|---|
| `[pm.evidence]` `landed_max_points`, `max_tests_per_criterion` | more |
| `[adoption]` `level`; `[check]` `ticket_hops`; `[claims]` `agent_idle_hours`, `idle_days` | less |
| `[check]` `exclude`; `[mirror]` `bot_ids`; `[tests]` `rust_exclude` | added |
| `[grimble]` `models`; `[pm]` `ready_requires`; `[pm.evidence]` `regression_types`; `[release]` `version_docs` | removed |
| `[agent]` `hooks`, `items`; `[check]` `tool`; `[grimble]` `profile`; `[release]` `products`, `tag`; `[sync]` `remote`; `[tests]` `python`; `[tickets]` `branch` | any |
| `[pm.evidence]` `regression` | `fails-before`, then `added`, then `off` |
| `[pm.evidence]` `regression_fallback` | `none`, then `added` |
| `[types]` `trust` | `checked`, then `annotated`, then `none` |
| `[vmodel]` `default_status` | `accepted`, then `draft`, then `retired` |
| `[vmodel]` `narrow_via_children` | `true`, then `false` |
| `[agent]` `brief_max_bytes`, `brief_rules`, `heavy_disk_bytes`, `heavy_wall_ms`, `hook_bash_max_lines`, `hook_heavy_commands`, `hook_read_max_bytes`; `[cache]` `busy_timeout_ms`; `[check]` `output_cap_bytes`, `sibling_timeout_secs`; `[evidence]` `store`; `[gc]` `artifact_retention_days`, `cache_budget_mb`, `enabled`, `guard_min_free_gb`, `incremental_max_age_secs`, `interval_secs`, `keep_binaries`, `keep_recent_secs`, `target_budget_gb`, `time_limit_secs`, `worktrees`; `[git]` `cas_retries`; `[pm]` `capacity_k`, `cycle_days`, `min_history`, `point_scale`; `[pm.wip]` `in_progress`; `[release]` `fragment_prefix`, `preview`; `[sync]` `backoff_max_secs`, `fetch_timeout_ms`, `foreground_budget_ms`, `probe_timeout_ms`, `ttl_secs`, `warn_after_secs`; `[tickets]` `actor`, `handle_min_len`; `[tour]` `closed`, `code_map`, `epic`, `gates`, `good_first`; `[worktree]` `dir`, `shared_target`, `target_slot_stale_days`, `target_slots` | free |

| New | It says | Looser | Decided in |
|---|---|---|---|
| `[land] branch`, `tested_branch` | where work lands; a second branch that follows what is tested | any | FL31, FL30 |
| `[land] untested_max` | how many tickets may land before one of them is tested | more | FL7 |
| `frob_version` | the one version that judges; `grimble_version` and `crunk_version` in their own files | any | FL33 |
| `[ci] quick`, `full`, `slow`, `build`, `publish` | workflow files | any | FL25, FL14 |
| `[[budget]]` | `command`, `budget_ms` or `budget_bytes`: what the slow lane measures | more | FL27 |
| `[ci] needs_review` | files of this project that could blind its tests | removed | FL19 |
| `[reviewers.NAME]` | who may say yes | any | FL31 |
| `[generated.NAME]` | `command`, `inputs`, `writes`, `tracked` | any | FL20 |
| `[changelog] required_when_changed` | files whose change users can notice; `public-surface` stands for the four things of FL27 | removed | FL32 |
| `[rules.ID]` | `enabled`, `exclude`, `because`, `budget`, `quiet_below`, and the rule's own values | each says it | D56 |
| `[[tables.NAME]]` | rows of a table that a rule declares, one of this project or a shipped one; a row is compared as a whole | any; `forbidden_import`: removed | D56 |
| `[packs.NAME]` | `from`, `paths` | any | D57 |
| `[market]` | where one sells, and four facts | what takes duties away | D60 |
| `[vmodel.release.milestones]` | what a release has to have | any | FL14 |
| `[crunk.export]` | one path for each format that the code reads | any | CK15 |
| `[crunk]` and its other tables | see [CK6](01-crunk.md#ck6) | each says it | CK6 |

**Read by the code today, and not on the generated page:**

| Setting | Then | Looser | Goes with |
|---|---|---|---|
| `[check.NAME] exclude_also` | stays: files that this one check leaves out as well | `added` | - |
| `[pm.evidence] waiver_review` | goes: every waiver needs a yes (FL29) | - | F39 |
| `[[packs.enable]] name, paths, required` | `[packs.NAME] from`, `paths` (D57) | `any` | L14 |
| `[approval] distinct, assurance`, `[[approval.principal]]` | `[reviewers.NAME]`; which permission needs two answers is fixed (FL21) | `any` | F08 |
| `[workspace] members` | goes: one settings file at the top (FL34) | - | F58 |
| `[[owner]]` | stays: which package owns which files; a row is compared as a whole | `any` | - |
| `[neat]`, `[vet]` and grimble's `[ci]` | allowed as names, read by nothing; refused from then on | - | F46 |

**A row of `[[check.tool]]` has 17 keys today.** Then it has four, `def`, `dir`, `args` and `timeout_secs`, and is compared as a whole:

| Today | Then | Goes with |
|---|---|---|
| `name` | `def`, with `dir` when the same tool runs twice | F46 |
| `command`, `parser`, `labels`, `id_map`, `version_args`, `inputs`, `unscoped_packages` | the description of the tool, `tools/NAME.toml`, shipped or your own (FL20) | F07 |
| `def`, `args`, `timeout_secs` | stay in the row; `dir` is new | - |
| `min_version`, `max_version` | the lock file of the tool's own ecosystem pins one version (FL20) | F07 |
| `fail_on_nonzero`, `optional`, `tier` | a tool that does not run is `not_run=NAME`, and an error is an error (D65) | F07 |
| `requires` | `[generated.NAME]` whose `writes` fit the tool's `inputs` (FL20) | F16 |

Where a missing value means "everything", the direction is `any`. A value that is empty is written as empty, so that nothing is invisible.
A test names for every `free` setting what it changes and that it stops nothing.

## What people type first

These words go into the lists of guesses. All come from the poll of 16 blind writers, or are names of today.

| Typed | Answer |
|---|---|
| `take`, `claim`, `assign`, `start` | `frob work K` (`--steal --reason TEXT` when somebody has it) |
| `unclaim`, `requeue`, `give-back` | `frob ticket release K` |
| `deny`, `decline`, `veto` | `reject SUBJECT --reason TEXT` |
| `callers`, `impact`, `graph`, `references`, `find` | `symbol show NAME` |
| `why`, `rule show`, `trace` | `explain PLACE`, `explain ID` |
| `waive`, `ignore`, `suppress`, `accept` | `explain FINGERPRINT`: it prints the line to write |
| `ticket create -f`, `batch`, `apply` | `frob ticket import FILE` |
| `docs confirm`, `mark-current` | `ack` |
| `request-review`, `review` | `approve SUBJECT --review` |
| `check --all`, `--stage`, `--profile`, `--gate release` | `check --release` |
| `pull`, `push`, `refresh`, `fetch` | `frob sync` |
| `view`, `compare`, `screenshot`, `snapshot` (crunk) | `crunk show`, `crunk diff` |
| `migrate`, `upgrade` | nothing to do; `frob ticket repair` for an old ledger |

## How the rest of the verbs are held to this

- One list of commands in the code feeds help, pages, completion, `serve` and `guesses`. The existing test refuses a one-word command that is not in the first table of
  FL23, and a reading command that does not end in show, list, status, explain, diff or next.
- A command that writes says so in the list. Only those take `--dry-run` or `--apply-plan`.
- A new command needs a line in this list's successor, the generated page of each program. This page is then deleted.
