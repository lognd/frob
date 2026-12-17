# Verb cohesion: one grammar for frob, grimble and crunk

> **Status:** draft | **Owner:** gob | **Decisions:** owner adopted every section 7 default on 2026-12-17 ("adopt the recommendations from cohesion audit"); slices V1 to V6 are queued | **Audience:** contributor

One purpose: the three products grew their verbs one product at a time, so one job is spelled several ways and a user who learns `ack` in frob meets a different `ack` in crunk. This page inventories the verbs, lists the scatter, and proposes one grammar plus a rename and move table. Pre-v1: free renames, no compatibility aliases (owner ruling; [cli-contract.md](cli-contract.md) 1.4.1 keeps one hidden alias per minor release, which this page proposes to waive). Written 2026-12-17 against `origin/dev-next`, docs only: nothing was built or run. Sources: the generated registry pages [frob](../../reference/cli/frob.md), [grimble](../../reference/cli/grimble.md), [crunk](../../reference/cli/crunk.md) (generated from 0.533.7, so verbs added since, `tutorial` in all three and `grimble links`, are read from `crates/*/src`), [drift-lock-v2.md](drift-lock-v2.md), [independent-approval](../grimble/independent-approval.md) (IA), [config-consolidation.md](config-consolidation.md) (CC). The partner page is [adoption.md](adoption.md).

## 1. Inventory in one paragraph

frob registers 115 verbs, grimble 24, crunk 37 (leaf paths counted). 77 of frob's are the ticket, cycle, milestone, claim, lease, mirror, train and release families (product-specific, fine). The shared layer is eight global flags (`--cwd --format --json --text --color -q -v --schema`) and these verbs that exist in two or three products: `check`, `explain`, `ack`, `doctor`, `init`, `rule *` (frob and grimble), `status` (grimble and crunk, different jobs), `tutorial`, `serve`. Everything else is single-product. The usage data in cli-contract 1.1 says 14 verbs are 79 percent of agent calls, so the shared head of the table is what must be uniform; the tail may stay product-specific if it is named by one rule.

## 2. Scatter found

| # | Job | Spellings today | Problem |
|---|---|---|---|
| S1 | "I looked at this change; record it" | frob `ack SYMBOL --reason`; grimble `ack` (flows, symbols; `--grants`, `--rename`, `--all`); crunk `ack` (`--note`, `--verdict`, `--all-stale`, `--non-interactive`, needs a TTY) | one name, three flag sets; reason is `--reason` or `--note`; crunk needs a terminal, frob does not. drift-lock-v2 already says grimble and crunk ack become one code path; the flags are not yet |
| S2 | "An independent party signs off" | frob `approve`, frob `accept-review`, grimble `ack --grants --reviewer-agent --reviewed-digest`, crunk `ack --verdict` and `gallery triage` (`--reviewer`), `--override-self REASON` | five doors for the one `[[approval]]` row of IA; the grant approval is hidden in a flag of `ack`, so `ack` means both "I looked" and "a second person agrees" |
| S3 | "Keep this finding on purpose" | in-source `frob:accept`; model `accept`/`defer`/`hotfix`; `grimble exceptions list`; `frob baseline adopt`; `frob dismiss`; `[rules.ID] severity = "off"` | six waiver doors with six vocabularies; only grimble can list its exceptions; `dismiss` (a rule-quality signal) reads like a waiver |
| S4 | "What is the state of things" | grimble `status` (grants, `--vmodel`, `--sorry`); crunk `status` (a screen's handoff, and it also hands off with `ready`); frob has none but `coord status`, `agent status`, `release status`, `train status`, and flags `land --status`, `refresh --status` | `status` is read-only in one product and a write in another; frob has no top-level standing at all |
| S5 | "Explain a rule" | frob and grimble `explain`; crunk `explain` plus `rule show`; `frob check --explain RULE` and `--teach RULE` | two verbs and two flags for one page; `explain` in crunk also takes non-rule arguments |
| S6 | "List rules" | frob and grimble `rule catalog` = the GRL words (kinds, verbs, flags); crunk `rule catalog` = the std rules a pack switches on | one verb name, two unrelated answers |
| S7 | "Why" | grimble `why FILE:LINE`; frob `graph why`; `rule why ID FILE:LINE`; grimble `trace` | three whys with three targets |
| S8 | "Check my environment" | frob `doctor` (`--fix`, `--gc-plan`, `--languages`); grimble `doctor` (adapter fidelity per language); crunk `doctor` | `--languages` in frob duplicates grimble's body; no verb reports all three; `doctor --fix` is a write behind a read verb |
| S9 | "Apply machine fixes" | frob `check --fix`; crunk `fix` (own verb, `--dry-run`); frob `doctor --fix`; `rule new` | crunk spells as a verb what frob spells as a flag |
| S10 | "Preview before write" | `--dry-run` (most); `--apply` (default previews: grimble `shrink`, `cycle plan`); `--print` (`rule new`); `--target` (crunk `tokens`); `--update` (`snapshot`); `--check` (report drift, write nothing: `fmt`, `rule fmt`, `tokens`, `ticket reindex`, `vet-refresh`) | five preview spellings. `--check` is consistent and good; the others are not |
| S11 | "Format" | grimble `fmt` (`.grmb`); `rule fmt`, `compile`, `rule check` (compile ≈ check); frob and crunk have no `fmt` | `fmt` exists for one file kind; a repo with only crunk or frob files has no uniform "make canonical" |
| S12 | "Set up" | frob `init` (`--agent --driver-command --fix-driver --ledger-ref --remove-hooks --dry-run`); grimble `init` (seeds `design/model.grmb`); crunk `init` (`--css-root --force --preset`) | three inits that do not know each other; `--force` only in crunk, `--dry-run` only in frob; no one setup |
| S13 | "Learn" | `tutorial` (all three); `frob tour`; `frob teach`, `frob profile`; crunk `guidelines`; `frob agent brief`; `frob find`; crunk `outline` | seven verbs for "tell me what exists"; `guidelines` and `agent brief` are one job (text for an agent) |
| S14 | Hyphenated verbs | `accept-review`, `vet-refresh`, `extract-token`, `merge-driver` | every other multi-word verb is a space path (`rule fmt`, `ticket show`) |
| S15 | Parity flags that do nothing | `check --base` and `--ticket-scope` on grimble and crunk ("echoed; no rule yet"); crunk `query --no-cache` ("accepted for parity"); `serve --mcp` ("the default and only transport") | flags in `--help` that promise behaviour that is not there |
| S16 | Same idea, different flag | reason: `--reason` / `--note` / `--override-self`; reviewer: `--reviewer` (crunk) / `--reviewer-agent` / `--owner`; destination: `--out` / `--store` / `--db`; scope: `--only` / `--rule` / `--tier` / `--quick` / `--gate`; ticket: `--ticket` / `--ticket-scope`; "everything": `--all` / `--all-stale` / `--all` (prune); format: `--prose` / `--mermaid` / `--format md` | |
| S17 | `show` | grimble `show` (a scenario as prose), `ticket show`, `config show`, `milestone show`, `cycle show`, `rule show` (crunk) | `show OBJECT` is right; grimble `show` has no object word |
| S18 | Config view | frob `config show`, `config sync`; grimble `config` (`--for`, `--base`, `--head` = show and diff in one verb); crunk none | one verb with a hidden subcommand mode |

## 3. The grammar

**G1. Two kinds of verb, told apart by name.** A **shared verb** is one word, lives in `gob-cli` as a macro like `tutorial_verb!`, and has the same flags, exit codes, JSON schema and text shape in every product that registers it. A **product verb** is either `noun verb` (two words: `ticket close`, `gallery render`, `export css`) or, when its noun is the product's own primary object, one word that names the act (`work`, `land` in frob; `render`, `snapshot`, `tokens` in crunk; `vet`, `shrink` in grimble). No hyphens: a multi-word act is a subcommand (`vet refresh`, `approve review`).

**G2. The shared head (same behaviour in all three).**

| Verb | Contract |
|---|---|
| `check` | run the product's rules; flags `--only --fail-on --base --fix --summary`; exit 1 per cli-contract; `--gate local\|ci\|release` is the one "how much" flag |
| `explain ID` | print the page of a rule, a finding fingerprint or a verb; unknown exits 2 with closest ids; the only rule-page verb |
| `status` | read-only standing of the product (counts, ratchet, adoption level, pending approvals); never writes; never fails |
| `next` | the next 1 to 3 steps with copyable commands ([adoption.md](adoption.md) 5); read-only |
| `doctor` | environment and setup health (toolchain, config parse, caches, fidelity); never fails on findings; sections per product |
| `init` | idempotent scaffold, flags `--dry-run --force --agent`; `frob init` can run the siblings' |
| `fmt` | rewrite the product's files to canonical form; `--check`; frob and crunk gain it for their own file kinds |
| `ack ANCHOR... --reason T` | "I looked at this drifted thing, current state is right"; tier `self`; one flag set, one `[[approval]]`-compatible lock row |
| `approve SUBJECT` | independent sign-off (IA): grants, accepts, doubles, links, crunk reviews; `--reviewer-agent --reviewed-digest`; the override stays `--override-self REASON` |
| `accept` / `exceptions list` | declare and list a decided finding kept on purpose, with reason, owner, until; one list verb for `frob:accept`, `.grmb` accepts, baselines |
| `baseline adopt\|prune\|list` | debt under a reason and a ticket; the ratchet |
| `stale` | what is stale and the exact fix command ([drift-lock-v2.md](drift-lock-v2.md) 4.1) |
| `why TARGET` | "why does this finding or call site fire or pass"; target is `FILE:LINE`, `FILE::symbol` or a fingerprint; `rule why` remains the rule-evaluation trace |
| `config show\|diff\|sync` | merged config with provenance |
| `rule list\|check\|fmt\|new\|test\|why` | the GRL authoring toolchain, identical wherever registered |
| `tutorial [topic]` | already shared |
| `migrate` | one-time conversion to the current formats; `--dry-run`; deletes the old file |
| `agent` | `brief`, `install`, `sync`, `status`, `uninstall`; crunk `guidelines` becomes `agent brief` |
| `serve` | MCP; no `--mcp` flag |

**G3. Flag vocabulary (one idea, one name).** `--reason TEXT` for any human justification (replaces `--note`, `--override-self` keeps its name because it is a hazard); `--reviewer NAME` for a person, `--reviewer-agent NAME` for an agent; `--out PATH` for any destination file or directory (replaces `--store`); `--only IDS` for any rule or family selection (replaces crunk `--rule`); `--ticket ID` for a ledger link (replaces `--ticket-scope`, whose meaning is the scope of that ticket and is read from it); `--all` means "every item of this verb's class", never `--all-stale`; `--check` means "write nothing, exit 1 on difference" everywhere it appears; `--format` selects views, so `--prose` and `--mermaid` become `--format prose` and `--format mermaid`.

**G4. Mutation rule.** A verb that writes takes `--dry-run`. `--apply` stays only on the three proposal verbs (`plan`, `cycle plan`, `shrink`) whose default is a proposal and whose apply widens or deletes; it is a verb-class marker, not a spelling variant. `--print` (`rule new`), `--target` (`tokens`) and `--update` (`snapshot`) become `--dry-run`, `--format`/`--out`, and `snapshot --update` stays because a baseline rewrite is the verb's point (decision D4).

**G5. Read verbs.** `show OBJECT` prints one object, `list` prints many, `status` the standing, `explain` the meaning, `why` the cause. No other read verb names.

**G6. One finding path.** A finding explains itself through `explain FINGERPRINT`; the `check --explain` and `check --teach` flags go, `teach reset` stays under `teach`.

**G7. No dead flags.** A flag that is not built is not registered (S15); the verb-admission test of cli-contract 1.4.1 gains a "every flag has behaviour" row (a test that runs each flag once).

## 4. Rename and move table

| Today | Becomes | Why |
|---|---|---|
| crunk `ack --note` | `ack --reason` | S1, G3 |
| crunk `ack --verdict approve\|reject` | `approve` / `approve --reject --reason` | S2; `ack` is "I looked", `approve` is a second party |
| grimble `ack --grants`, frob `accept-review`, crunk `gallery triage` verdict save | `approve` (subject class selects) ; triage stays as the UI that calls it | S2 |
| frob `dismiss` | `rule dismiss` | S3: a rule-quality signal, not a waiver |
| grimble `exceptions list` | `exceptions list` in frob too (reads `frob:accept` and baseline) | S3 |
| grimble `status --vmodel`, `--sorry` | `status --view vmodel\|sorry` | G5, one standing, views |
| crunk `status [ready]` | `status` (read) and `handoff ready SCREEN` (write) | S4, G5 |
| frob `land --status`, `refresh --status` | `train status`, `refresh status` | S4 |
| new | `frob status`, `grimble next`, `crunk next`, `frob next` | adoption.md |
| crunk `rule show` | `explain` | S5 |
| crunk `rule catalog` | `rule list`; GRL `rule catalog` becomes `rule words` | S6 |
| `frob graph why`, grimble `why` | `why` (shared) | S7 |
| grimble `compile` | `rule check` (delete `compile`) | S11: identical job |
| crunk `fix` | `check --fix` | S9 |
| `frob doctor --fix` | `frob init --fix` (repairs setup; `doctor` stays read-only) | S8: a read verb never writes |
| `frob doctor --languages` | `doctor` section `languages`, one body shared with grimble | S8 |
| `vet-refresh`, `accept-review`, `extract-token` | `vet refresh`, `approve review` (folded), `tokens extract` | S14 |
| `merge-driver` | `init` installs it; the verb becomes `ledger merge-driver` (git invokes it) | S14 |
| crunk `guidelines` | `agent brief` | S13 |
| grimble `show`, `trace` | `scenario show`, `scenario trace` | S17 |
| grimble `config --for`, `config --base/--head` | `config show --for`, `config diff` | S18 |
| `check --explain/--teach` | `explain`, `teach` | G6 |
| `check --base/--ticket-scope` on grimble and crunk, `query --no-cache`, `serve --mcp` | removed until built | S15 |
| `--prose`, `--mermaid` | `--format prose`, `--format mermaid` | G3 |
| `--print`, `--target`, `--store`, `--rule`, `--all-stale` | `--dry-run`, `--out`/`--format`, `--out`, `--only`, `--all` | G3, G4 |

## 5. Moves between products (verbs in the wrong place)

- `vet` and `vet-refresh` are grimble-owned and stay: dependency vetting is a capability fact (`vet` via `accept`, see the memory principle). `frob check` already reports VET findings; `frob next` points to `grimble vet` rather than duplicating it.
- `frob find` (search public fns for a job) is code reuse, not release logistics; it stays in frob but should be listed under `frob next` topics for newcomers.
- crunk `explain` accepting non-rule arguments (a token or screen) is `crunk outline --node` territory; `explain` becomes rule and fingerprint only.
- `frob rule *` and `grimble rule *` are one toolchain over one crate (`gob-rules`); they stay registered in both, generated by the shared macro, so any difference is a bug.
- `frob tour` stays (the repository's own tour) and is listed by `frob tutorial` as the topic "this repository".
- `grimble init` seeding `design/model.grmb` moves under `frob init --with grimble` as the single front door; `grimble init` remains and calls the same code.

## 6. Slices

| Slice | Content | Points | Needs |
|---|---|---|---|
| V1 | Flag vocabulary: `--note` to `--reason`, `--store`/`--rule`/`--all-stale`/`--print`/`--target` renames, remove dead flags (S15), "every flag has behaviour" test | 3 | none |
| V2 | Shared-verb macro in gob-cli for `explain`, `doctor`, `status`, `config`, `rule`; delete `compile`, `rule show`, crunk `fix`; `rule list`/`rule words` | 5 | none |
| V3 | `ack` one code path and one flag set in all three; `approve` shell over IA (`accept-review`, `ack --grants` removed) | 5 | IA reviewer path |
| V4 | `status` everywhere (`frob status`, `crunk handoff`), hyphen removals, `scenario` namespace, `check --explain/--teach` removal | 3 | V2 |
| V5 | `fmt` for crunk design JSON and frob `frob.toml`/ledger text; `init --fix`; `frob init --with` | 5 | V2 |
| V6 | Test: one table-driven test that registers every shared verb in each product and compares flag sets, exit codes and `--schema` shapes | 3 | V2 |
| V7 | Generated reference gets a "shared verbs" page (one table, three columns) so scatter is visible | 2 | V2 |

**Progress (2026-12-17).** V1 built except: `--prose`/`--mermaid`/`tokens --target` (they need the global `--format` to take view names, which today is json, text, md), `check --base/--ticket-scope` on grimble and crunk (the sibling contract has frob pass them, so they stay until a rule uses them), and frob `claim touch --note` (a status line, not a justification). `export dtcg --store` became `--from` because `--out` is its destination. V6 is `crates/frob/tests/it/shared_verbs.rs`: retired spellings, identical shared verbs, and a frozen table of the shared verbs that still diverge.

Total 26. **Cheapest cut: V1 + V6 (6 points)**: the flag renames are mechanical and the comparison test freezes the result, so the scatter cannot return. V2 is the next 5 and removes most of the visible duplication.

## 7. Owner decisions (with defaults)

| # | Decision | Default |
|---|---|---|
| D1 | One grammar G1 (shared head one word, product verbs `noun verb`, no hyphens) | yes |
| D2 | Waive the one-release hidden alias for removed verbs (pre-v1 free rename) | yes, no aliases |
| D3 | `ack` is "I looked" (self tier), `approve` is independent (IA); `ack --grants` and `accept-review` die | yes |
| D4 | `snapshot --update` and `shrink --apply` keep their names under G4 (class markers) | yes |
| D5 | crunk `status` stops writing; handoff moves to `crunk handoff` | yes |
| D6 | `doctor` becomes strictly read-only; repair moves to `init --fix` | yes |
| D7 | `dismiss` moves under `rule` | yes |
| D8 | `grimble show`/`trace` move under `scenario` | yes |
| D9 | `frob status` is added as the repo standing (tickets, check, ratchet, adoption level) | yes |

Not verified: no command was run; verb counts come from the generated registry pages (0.533.7) and may lag `dev-next`; the claim that `grimble links`, `baseline` modules in grimble and crunk sources are unregistered or in flight was not checked; flag behaviours (S15) are as the registry summaries state them.
