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
| S13 | "Learn" | `tutorial` (all three); `frob tutorial tour`; `frob teach`, `frob profile`; crunk `guidelines`; `frob agent brief`; `frob find`; crunk `outline` | seven verbs for "tell me what exists"; `guidelines` and `agent brief` are one job (text for an agent) |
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

**G4. Mutation rule.** A verb that writes takes `--dry-run`. `--apply` stays only on the five proposal verbs (`ticket plan`, `cycle plan`, `shrink`, `refactor move`, `refactor rename`; amended 2026-12-21, section 8) whose default is a proposal and whose apply widens or deletes; it is a verb-class marker, not a spelling variant. `--print` (`rule new`), `--target` (`tokens`) and `--update` (`snapshot`) become `--dry-run`, `--format`/`--out`, and `snapshot --update` stays because a baseline rewrite is the verb's point (decision D4).

**G5. Read verbs.** `show OBJECT` prints one object, `list` prints many, `status` the standing, `explain` the meaning, `why` the cause, `diff` a comparison of two states (added 2026-12-21: `config diff` was already in G2). No other read verb names.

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
- `frob tutorial tour` stays (the repository's own tour) and is listed by `frob tutorial` as the topic "this repository".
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

**Progress (2027-01-01).** 8.1 rows built: `ticket usage add`, and `rule words` became `rule word list` and `rule word show WORD` (frob and grimble, one macro). `compile`, `rule show` and the standalone crunk `fix` verb are already gone (`crunk check --fix` remains).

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

## 8. Naming audit 2026-12-21

Owner directive: every name, planned and registered, fits the grammar. Sources: the generated registry pages (0.533.x, may lag `dev-next` by a few verbs) read against G1 to G7 and [cli-contract.md](cli-contract.md) 1.4.1. Docs only: no command was run. Pre-v1, so renames are free and there are no aliases (D2).

**Test the audit applies, in order.** (1) Hyphen anywhere in a verb path: violation. (2) One-word verb: allowed only if it is on the shared head (G2) or the product allowlist below; otherwise it moves under a noun. (3) `noun verb`: the second word must be an act (`new`, `run`, `compile`) or, for a read, one of `show list status explain why diff` (G5); a noun or adjective as second word is a violation. (4) A writing verb takes `--dry-run`, except the five `--apply` proposal verbs. (5) A presentation of an existing query is a flag, not a verb (1.4.1). (6) A read verb never writes (`doctor` precedent, D6).

### 8.1 Verbs that change

| Verb today | Rule violated | Decision |
|---|---|---|
| crunk `export figma-variables` | G1 hyphen | rename `export figma` (Figma is the one target; a later `--kind styles` is a flag) |
| frob `ledger merge-driver` | G1 hyphen | rename `ledger merge`; `init` and `init --fix` write the git config line that names it, so existing clones get `init --fix` |
| frob `board` | one word, not shared, not primary object | rename `board show` (noun `board`, like `cycle show`); keeps `--brief` |
| frob `dismiss` | one word; reads like a waiver (S3) | rename `rule dismiss` (D7, already decided) |
| frob `find` | one word; a search is not a G5 name | rename `symbol list WORDS` (lists public fns, `[[owner]]` rows first) |
| frob `profile` | one word | rename `profile show` and `profile set newcomer\|experienced` |
| frob `refresh`, `refresh status` | one word; `status` is a read of a different noun | rename `remote refresh` and `remote status` (frob `status` keeps its freshness line) |
| frob `requeue` | one word, an act on a ticket | rename `ticket requeue` (beside `close`, `drop`, `reopen`) |
| frob `stats` | one word; metrics are a view of the standing (1.4.1) | rename `status --view stats`, keeps `--section` |
| frob `tour` | one word; already a tutorial topic (section 5) | rename `tutorial tour` (`--all` kept); delete the verb |
| frob `trust` | one word, acts on packs | rename `pack trust` |
| frob `update` | one word, acts on the binary | rename `self update` (all flags kept) |
| frob `test` | one word, not primary object (hard call, 8.3) | rename `test run` |
| frob `plan` | one word; same class as `cycle plan` | rename `ticket plan`; `--apply` class (G4) |
| frob `graph affects` | G5: not a read name | rename `graph list SYMBOL` (transitive dependents) |
| frob `graph why` | S7 (decided in section 4) | becomes shared `why` |
| frob `ticket doable` | G5; presentation of a query (1.4.1) | rename `ticket list --doable` (the lease-aware order stays the sort of that flag) |
| frob `ticket url` | G5 | rename `ticket show --url` |
| frob `ticket evidence fetch` | G5 | rename `ticket evidence show` |
| frob `ticket closeout` | compound act hides a second verb; a variant of `close` | rename `ticket close --retro` (same required evidence and `--reason`) |
| frob `ticket fragment` | second word is a noun | rename `changelog new TICKET` |
| frob `ticket usage` | second word is a noun | rename `ticket usage add` (as `evidence add`) |
| frob `ticket doctor --fix` | D6: doctor never writes | split: `ticket doctor` reads; `ticket repair` writes |
| frob `release notes` | G5 | rename `changelog show VERSION` |
| frob `release changelog` | second word is a noun | rename `changelog compile` (`release cut` calls it) |
| frob `claim notices` | G5; also mixes a read with `--ack` | rename `claim list`; the acknowledge becomes `claim touch --ack` |
| frob `mirror render` | G5 | rename `mirror show` |
| frob `agent heavy` | second word is an adjective | rename `agent run` (the shared build lock is its policy) |
| frob and grimble `rule words` | G5 | rename `rule word list` and `rule word show WORD` |
| frob `refactor impact` (shipped) | G5 | rename `refactor list` (task 3 below); settled family in [refactoring.md](refactoring.md) |
| planned `frob mv`, `move-symbol`, `rename` | G1 (one-word, top level) | `refactor move`, `refactor move SYMREF FILE`, `refactor rename` |
| grimble `config` | one word with a hidden mode (S18; listed in section 4, still one verb in the registry) | `config show` and `config diff` |
| grimble `graph` | one word, not shared (a view of the model) | rename `graph show` (`--mermaid` kept; `--format mermaid` per G3 later) |
| grimble `matrix` | one word; a view of the standing | rename `status --view matrix` |
| grimble `scenario trace` | G5 | rename `scenario show --trace` |
| crunk `diff` | one word; G5 had no `diff` | rename `tokens diff OTHER`; G5 gains `diff` |
| crunk `map` | one word, a read | rename `design list stylesheets` |
| crunk `new` | one word | rename `design new` |
| crunk `edit` | one word | rename `design edit` |
| crunk `outline` | one word; G5 | rename `design show [--node ID]` |
| crunk `preview` | one word; presentation of `show` | rename `design show --sheet` |
| crunk `query` | one word; `query` is not a G5 name (hard call, 8.3) | rename `design list KIND` with KIND in `find components dupes unused uses colors violations stylesheets reviews` |
| crunk `review` | one word; G5 | rename `design list reviews` |
| crunk `stamp` | one word, a step of the handoff | rename `handoff stamp` |
| crunk `rename` | one word, acts on tokens | rename `tokens rename` |
| crunk `guidelines` | S13, section 4 | `agent brief` |
| crunk `cache ls` | abbreviation, G5 | rename `cache list` |

### 8.2 Verbs that stay

| Verb | Why it passes |
|---|---|
| shared head `check explain status next doctor init fmt ack approve stale why migrate tutorial serve config rule baseline exceptions` | G2 |
| frob `work`, `land` | G1 primary-object acts: a ticket leased into a worktree and landed is frob's own unit of work; both are named in G1 |
| crunk `render`, `snapshot`, `tokens` | named in G1; `tokens` doubles as a group (`tokens extract\|diff\|rename`) |
| grimble `vet`, `shrink` | named in G1; `vet` is a group (`vet refresh`), dependency vetting being a capability fact |
| frob `teach reset` | two words, the act is `reset`; `teach` is the noun for the taught-rules state and is never invoked alone |
| frob `agent hook` | "hook" is also a verb and the name is registered into third-party agent configs, so it is an entry point, on the allowlist |
| frob `agent brief digest profile install sync status uninstall` | second word is an act or a shared read |
| groups `lease claim cycle milestone mirror train coord doc release agent config ticket proposals triage evidence criterion gallery handoff import export cache scenario baseline exceptions` | nouns with acts under them; `import dtcg`, `export css` are noun verb with a format as an object (`export css` reads "export, as css") |

### 8.3 Hard calls

**`frob test`** (keep as one word vs `test run`). For keeping: every developer knows `test`, it is the verb of `cargo test`, and the repo's own docs say "run the touched tests". Against: G1 lets a one-word verb through only for the product's primary object, and frob's primary objects are the lock and the ledger, not the tests; `check` already is the product's run, and `rule test` and `train run` show where run-things live. Decision: `test run` (the cost is four keystrokes and one word of muscle memory; a one-word exception here invites `lint`, `build` and `bench` next).

**`crunk query`** (allowlist as a primary-object read vs `design list KIND`). For: it is the most used crunk read, agents learn it first, and `query` is already shared in spirit with grimble `why`. Against: G5 is the rule that stops read verbs being invented per product, a query with seven modes is precisely a `list` with a KIND (`find`, `dupes`, `unused` are all lists), and `--only` and `--path` already read like list filters. Decision: `design list KIND`, and `crunk query` goes.

**`frob stats`** (own verb vs a view). For: 1.4.1 grants own policy to verbs whose figures are computed once, and `stats` is that one place. Against: the figures are a standing (velocity, capacity, remaining), the one-computation rule holds equally under a view, and `status` already has `--view`. Decision: `status --view stats`.

**`frob work` and `land`** (keep vs `ticket work`, `ticket land`). For renaming: both act on a ticket. Against: they are the two most typed verbs, named as primary-object acts in G1 by the owner's adopted decision D1, and `land` acts on a branch and the base, not only a ticket. Decision: keep, on the allowlist.

### 8.4 Allowlist for the verb-admission test

One-word verbs permitted by product (everything else must be `noun verb`, and no path may contain a hyphen):

```
shared:  ack approve check doctor explain fmt init migrate next serve stale status tutorial why
frob:    land work
grimble: shrink vet
crunk:   render snapshot tokens
paths with a one-word second segment allowed although it reads as a noun: agent hook, teach reset
```

`config`, `rule`, `baseline`, `exceptions` and the other group heads are nouns whose own invocation is a subcommand dispatch, so the test checks a leaf path, not a group head; a group head that is also callable (`tokens`, `vet`, `config` today) must be on the list above. The test reads the registry (`crates/frob-docgen/tests/it/verb_admission.rs` already walks every registered verb) and fails on a hyphen, on a one-word leaf not on the list, and on a second word that is not on the G5 list when the verb is read-only and has no write effect.

### 8.5 Not verified

No command was run and no code read beyond the generated registry summaries. Unchecked: whether `ticket doctor --fix` and `claim notices --ack` split cleanly in code; whether `crunk` registers `why`, `ack` or `agent` yet; the registry pages may lag `dev-next` (`ledger`, `lease`, `claim` and others appear there but newer verbs may not); `crunk diff` and `crunk query` flag sets were read from summaries only; the exact git config text that names `merge-driver` was not located. The `--help` strings, embedded mirrors and tutorials that name the old verbs were not enumerated; the tickets carry that sweep.
