# Tutorial: one `tutorial` verb per product, a choose-your-own-adventure that cannot rot

> **Status:** draft | **Owner:** gob | **Decisions:** none; drift locks c and d are redesigned as ack-based links in [drift-lock-v2.md](drift-lock-v2.md) | **Audience:** contributor

See also: [adoption.md](adoption.md) (how the tools find users who never open the tutorial: gap findings, `frob next`, the adoption ladder) and [verb-cohesion.md](verb-cohesion.md) (one verb grammar for all three products).

One purpose: give an AI agent (or a human) the exact knowledge needed to write good grimble, make tickets and use every capability, in minutes, from `<product> tutorial` alone and offline. The page that carries the text must be impossible to let drift from the code. Written 2026-12-17 against `origin/dev-next` (language v2 slices L1 and L2 landed). T1 and T2 are built (2026-12-17, branch feat/tutorial-t1, ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9): the shared engine in gob-cli, the page checker (codes TUT001..TUT051), derived status, the digest manifest and the schema snapshot, with a placeholder `first` topic per product; locks a, b, c, e and f are tested with a negative test each, lock d (touch-a-word) is T12, built as TUT060. Stricter readings taken: a declared status must equal the computed one (not merely stay at or below it); a name in planned-words.txt that is now built fails (TUT051); `tokens` and `uses` are computed, not written in frontmatter. Deviations: the fence grammar (`lang key=val`) is implemented in gob-cli, not gob-mdtest, because gob-mdtest is publish=false and gob-cli is published; the embedded mirror is `crates/<product>/embedded/docs/tutorial/<product>/` (the mirror rule keeps the repo-relative path); the menu is appended to every `next:` list automatically; `partly` prints as `partly built (planned: ...; slice X)`; `--for` and human-section stripping are T8. Everything else in this page is still design.

Short names: LV2 = [grimble/language-v2.md](../grimble/language-v2.md), CO = [grimble/cohesion.md](../grimble/cohesion.md), LANG = [grimble/LANGUAGE.md](../grimble/LANGUAGE.md), CLI = [cli-contract.md](cli-contract.md).

## 1. What exists today (so we reuse it)

- `crates/gob-cli` is the shared root of all three products. Its `explain.rs` already embeds generated pages with `include_str!` through a `rule_pages!` macro over `embedded/docs/...` (copies written by `cargo dev gen embedded`, drift is GEN001). The tutorial engine is the same shape.
- `crates/frob/tests/it/doc_commands.rs` already runs every `sh` fence of the guides in a fresh repository (unix only). `docs/guides/grimble.md` and `grimble-scenarios-and-rules.md` are existing, tested tutorials; they are long, linear and human-paced. The tutorial verb is the short, branching, machine-readable front door to them, not a rewrite.
- `crates/frob/tests/siblings/docs_rule_ids.rs` fails when a document names a rule id with no page. `crates/gob-mdtest` runs fenced blocks as rule tests (`expect=fire|clean`). `crates/frob-docgen` and `cargo dev gen cli` generate `docs/reference/cli/*.md` from the command registry, which is the list of real verbs and flags.

## 2. Interaction model (no prompts, ever)

An agent cannot answer a prompt. The adventure is therefore a graph of small pages, each printing the exact command for every choice.

```
grimble tutorial                  # the menu: numbered paths, one command each
grimble tutorial capabilities     # one topic page (<= 40 lines), ends with  next:
grimble tutorial --json           # same graph, stable schema (below)
grimble tutorial cheat            # the 20 most-needed lines
grimble tutorial first            # first 5 minutes, ends with a passing check
```

- A **topic id** is a lowercase slug. An unknown id exits 2 and lists the closest ids, as `explain` does. `tutorial` is read-only, idempotent, no network, exit 0. It appears in `--help` with the one-line summary "Guided, offline walkthrough: pick a path, get the commands".
- **Page shape** (text mode): title, one-paragraph why, a status line `built` / `planned` / `partly built (X built, Y planned)`, 1 to 3 runnable examples, a `fails closed:` beat, then `next:` lines, each `  <id>  <title>  ->  <product> tutorial <id>`. The last `next:` line is always the menu.
- **JSON** (`gob.tutorial/1`, one schema for all products, listed by `--schema`): `{id, title, status, tokens, body, examples:[{lang, source, expect}], next:[{id, title, command}]}`. The menu is `{topics:[{id, title, status, command}]}`. The `command` string is copy-pasteable verbatim; a test runs `--help` on it.
- **`--for agent`** is the default when `GOB_AGENT` or a known harness variable is set (the same switch `frob agent` uses); it drops prose to the examples, the beat and `next:`. `--for human` adds the why paragraphs and a dollar-sign prompt style. The two views are the same file with `<!-- human -->` sections stripped, never two texts.
- **Token budget**: every page declares `tokens:` in frontmatter (measured by the build, not guessed: bytes / 4, rounded up). Rule: topic <= 600 tokens agent view, cheat sheet <= 700, whole menu <= 250. A test fails a page over budget.

## 3. Topic map

Status column is honest: `built` means a test in this repository runs the example today; `planned` means the page may describe the decision but the example is a ` ```text ` block (never a runnable fence) and the page opens with `status: planned (slice Ln)`. Spellings come from LV2 section 3 and LANG; L1 and L2 are landed, everything LV2 calls `not-built` (L3 and later parse-and-refuse, MDL000) is `planned`.

### 3.1 grimble: the four top-level choices

The menu leads with the four things an owner asked to show. They are one model, not four tools: a **node** is the shared noun. Capabilities say what a node may do; flows say which nodes talk and what crosses; use cases say why, as goals that need nodes to do steps; the V-model says how each promise is proved. The menu text prints this one-line connection (CO section 1: who, verb, whom, where, proved how, excused how).

| # | Topic id | Teaches | Status | Fails closed here |
|---|---|---|---|---|
| 1 | `capabilities` | `node ... { owns; may fs.read; }`, `never uses`, atoms and slots, `accept RULE on REF because= owner= until= ticket=` | built (grants, `never`, accept); `at` / `via` scopes partly planned | code no node owns that uses a capability is `CAP001`; no grant means denied |
| 2 | `usecases` | `system`, `actor`, `goal`, `step`, `scenario NAME satisfies GOAL` (L1 spells `satisfies`; check LANG at build), `verified_by ... for step.variant`, `critical;`, `grimble show`, `grimble trace` | built (planning layer adopted); derived obligations planned | a goal or scenario with no `verified_by` is `PLAN005`; an uncovered variant arm is `PLAN003` |
| 3 | `flows` | `flow NAME : A calls\|reads\|writes B { sends L; returns L; }`, `never A depends on B`, `A depends on B only via C`, `noflow`, labels and `clearance`, boundaries | built: verb heads, `sends`/`returns`, SYS013, SYS015; `only`, `surface`, `depends on` claims planned (L5, L6) | a reversed flow is an Error (directional SYS013/SYS015); Unresolved gates at every trust level, never "clean" |
| 4 | `vmodel` | artifact levels, `verified_by` for evidence, states, reach levels, `critical;`, run records, `grimble status --vmodel` | partly built; the state names `owed/cited/passing` are planned (L8, V4 rename), today `planned/bound/verified` | an undecided or unrun proof is not "verified"; `sorry` is a debt, not a pass |
| 5 | `connect` | one worked model that uses all four: a node with a grant, a flow, a goal and a test that proves the goal | built subset only; planned rows are called out | the check exits 1 until each of the four is satisfied |
| 6 | `first` | first 5 minutes: `grimble init`, one node, `grimble check` passing | built | an empty model is an MDL error, not a pass |
| 7 | `debt` | `accept`, `exempt`, `assumed`, `sorry`, owners and expiry; `grimble exceptions list`, `shrink` | built (planned: `exempt ATOM at`, price list LV2 section 5) | an expired accept is a finding again; an unreviewed accept is not approval |
| 8 | `loop` | `check`, `explain RULE`, `ack`, baselines, reading a finding (rule, path, fix line, `Unresolved`) | built | unknown means fail by default (the repository's fail-closed rule); vet it with `accept` |
| 9 | `guarantees` | `survives`, `erases`, `ships with` | planned (L12 to L16): text only | not built, so MDL000 `not-built` refuses it |
| 10 | `cheat` | the 20 lines (see section 5) | built | - |

Each of topics 1 to 4 has this fixed skeleton so the agent learns the pattern once: *the sentence*, *a runnable example that passes*, *the same example broken, with the finding it prints*, *how it fails closed*, *where it connects* (one `next:` line to each other of the four), *built vs planned*.

Connections shown by `connect`: a `may fs.write` grant on node `store` is the same fact a `writes` flow into `store` needs (CO R2, planned: until built the page says "write both, a later check will tie them"); a goal's `impl ... in node store` ties the use case to the node; its `verified_by "src/lib.rs::pays"` is the evidence the V-model counts; a `critical;` goal needs two kinds of evidence.

### 3.2 frob

| Topic id | Teaches | Status |
|---|---|---|
| `tickets` | `frob ticket new --title --type task\|chore --acceptance "..." --scope GLOB --points N`; types are `task`/`chore`, never `story`; `ticket show`, `list`, `doable`, `link`, `update` | built |
| `work` | `frob work <ticket>` (lease, worktree, branch), `frob land`, `ticket close`, `--dry-run` | built |
| `evidence` | `ticket evidence add --provider nextest\|command\|attestation --accepts-all`, evidence bound to acceptance criteria | built |
| `gates` | `frob check`, `frob baseline adopt`, `ack`, `explain RULE`, `fail_on` | built |
| `release` | `release status`, `bump`, `changelog`, `cut`, fragments (`ticket fragment`) | built |
| `config` | `frob.toml` (`config show`, `config sync`), `frob.lock`, the fail-closed knobs | built |
| `first` | init, one ticket, work, land: ends with `frob check` exit 0 | built |
| `cheat` | 20 lines | built |

### 3.3 crunk

Crunk has the same shape (`check`, `fix`, `explain`, `ack`, `init`, `doctor`, `edit`, `export ...`, `diff`, `cache`). Topics: `first` (init, check, fix, ends with exit 0), `rules` (explain, suppress, ack), `tokens` (extract-token, export css\|tailwind\|dtcg), `edit` (id-addressed patch), `cheat`. Content is per product and short; the engine treats it exactly like the others. Decision 4 below lets crunk ship in a later slice.

## 4. Single source of truth: the text is test data

The rule: **a topic file is the only place the text and the examples live, and a test executes it.** The command embeds the file; it does not carry a copy.

- **Location.** `docs/tutorial/<product>/<topic>.md`, one file per topic, plus `docs/tutorial/<product>/menu.md` (title, order, one-line summary per topic). Frontmatter: `id`, `title`, `status` (`built|planned|partly`, checked against the computed value, section 4a), `slice:` when not built, `tokens:` and `uses:` (generated), `next:` list of `{id, title}`. Body: prose, then fenced blocks.
- **Fence kinds** (the info string drives the test; this reuses the `gob-mdtest` grammar, `lang rule=ID expect=fire|clean`):
  - ` ```grmb expect=clean ` : parsed and checked with the real `grimble check` pipeline in a temp model; must produce no Error. Written as a full file, or as a fragment with `wrap=node` (the harness supplies the surrounding model).
  - ` ```grmb rule=SYS013 expect=fire ` : must produce exactly that finding. This is how the "broken twin" and the fails-closed beat stay true.
  - ` ```sh ` : run in a temp repository by the existing `doc_commands` machinery (extended to `docs/tutorial/`), `--dry-run` for verbs that opt in (land, release cut). ` ```sh no-run ` is allowed only with a reason comment and is counted; a ceiling test keeps the count from growing.
  - ` ```text ` : never executed; only legal when `status` is `planned` or in a `planned:` section. A runnable fence in a `planned` page, or a `text` fence in a `built` page that contains a grimble keyword, is a test error.
- **Existence checks** (one test per product, in the product's tests): every `` `grimble X` `` / `` `frob X` `` command string in a topic resolves in the command registry (`all_commands`, the same list `cargo dev gen cli` renders), every `--flag` is in that command's flag list, every rule id passes `docs_rule_ids` (the page also needs a rule page), and every grimble keyword in a code span is in `crates/grimble-model/src/keywords.rs` (or the LANG keyword table once generated). Unknown anything fails the test. `next:` ids must exist, every topic must be reachable from the menu, and the graph has no dead end (every page has at least the menu as `next:`).
- **Embedding.** Topic files are copied to `crates/<product>/embedded/tutorial/` by `cargo dev gen embedded` (GEN001 flags drift) so the packaged crate carries them, exactly as rule pages are. The engine's macro `tutorial_topics!("menu", "first", ...)` is the `rule_pages!` twin; a test lists the directory and fails if a file is not in the macro.
- **No rot by construction.** Adding a keyword or verb needs no tutorial change; renaming one fails the existence test and names the page. A topic's status is computed (lock e), so it flips to `built` the moment the last planned word it uses is built; the landing slice for L-n lists the topic file in its acceptance (add this line to LV2 section 8 when this page is accepted).
- **Engine owner: `gob-cli`**, new module `tutorial.rs` next to `explain.rs`: types (`Topic`, `Menu`, `Next`), the macro, the `TutorialArgs` verb args, text and JSON rendering through the existing renderer, the `--schema` entry, and the page checker (frontmatter, fence rules, token budget) as a library function. `gob-mdtest` is reused for fence grammar; it gains one entry point that takes a runner closure per fence language. Per-product crates contribute only content files and a ten-line registration (`cli.register::<Tutorial>()` with their embedded table) plus the product's existence-check test (it needs the product's registry and keyword list). Do not put it in `gob-dev` (it may not depend on a product crate, SYS013) or `gob-docs`-like new crates.

## 4a. The drift lock (hard requirement, six locks, all in the cheapest cut)

A tutorial that can be wrong is worse than none for an agent. Six independent locks; any one failing fails CI. They are one design with the checker of section 4, and **all six are in the cheapest cut and none is deferred**: locks a, b, c, e, f ship with T1 to T4 and lock d with T12, before any further topic merges.

| Lock | What fails | Mechanism |
|---|---|---|
| a. Examples are checked files | any example that does not parse or check as its fence says | Each fence is run by the real tool (`grimble check`, `frob` in a temp repo, `crunk check`) in a test; `expect=clean` must be clean, `expect=fire` must fire exactly that id. No example exists outside a topic file. |
| b. Names exist | a prose or code-span name that is not real | One test per product extracts every command, `--flag`, rule id, keyword and node kind named in a topic (code spans and fences) and looks each up: commands and flags in the registry (`all_commands`), rule ids in the rule indexes plus `docs_rule_ids`, keywords and kinds in `grimble-model/src/keywords.rs`. A name no registry knows fails and names the page and line. |
| c. Pinned digest | any topic edit not reviewed | `cargo dev gen embedded` writes `docs/tutorial/MANIFEST.toml` (generated, GEN001-checked): per topic its sha256, token count and status, plus one digest of the whole set. A test recomputes it from the embedded copies. Editing a topic without regenerating fails GEN001; regenerating shows the digest change in the diff, which is the review point. The set digest is also printed by `tutorial --json` as `digest`, so a user can tell which text an agent read. **Built differently (drift-lock-v2 DL3):** the manifest no longer carries any digest; each topic file is pinned by a `frob.lock` row that only `frob ack` writes, so an edit is DRIFT001 (stale) until acked and a topic with no row is DRIFT005. The set digest stays derived in `tutorial --json`. |
| d. Touch a word, update the topic | a language or CLI change that skips the tutorial | New rule `DOC0xx` (id chosen by the builder from the next free DOC number; family DOC lives in `frob-check`). Every topic lists `uses:` in frontmatter, generated by lock b (the commands, flags, rule ids and keywords it names). A change that edits a keyword or verb in a `uses:` set (the keyword table, a command's definition, a rule declaration) while the topic file is unchanged in the same change is a finding, discharged by editing the topic or `frob ack` with a reason. It rides the existing doc-drift mechanism: `// frob:doc docs/tutorial/<product>/<topic>.md` anchors on the keyword table entries and command declarations bind them (documentation.md section 5, same as DEC004), and the `uses:` index generates the anchors' reverse view. **Built (T12, ticket 01MA2PVZP3VY5YXE45S4QGXNXK) as a page check, not a DOC rule:** a topic's `defs:` frontmatter is the digest of the definitions of the commands, flags and rule pages it names (clap help and defaults, the rule page text); the page checker computes it from the registries and fails the page with TUT060 when it differs, naming the used names and the new value. Discharge is editing the topic (which also stales its `frob.lock` row, so it is re-acked). Keywords have no definition beyond their name, so a renamed or removed word is lock b's TUT040. |
| e. Status is derived | a topic that claims more than the code has | `status` is not hand-written. The page checker computes it: a topic is `built` only if every keyword it uses is not marked `not-built` in the keyword table and every rule id it names has a rule page. A topic that uses any `not-built` word or an unpaged rule is forced `planned` or `partly`, and a topic whose frontmatter says `built` while the computed status is lower fails. The `partly` label prints which words are planned. This needs one small code fact, a `built: bool` per grammar production (L3 already makes `check.rs` refuse each unbuilt production with MDL000 `not-built`; the refusal table is the source). Until L3 lands, the checker reads a short hand list `docs/tutorial/planned-words.txt`, which a test requires to shrink only, as `docs_rule_ids.allow` does. |
| f. Schema snapshot | any change of the output shape | `tutorial --json` and `--schema` are snapshot-tested (`gob.tutorial/1`: id, title, status, tokens, digest, body, examples, next); a change needs a deliberate snapshot update, and a version bump if a field is removed or renamed. |

Extra guards: unknown `next:` ids, unreachable topics and over-budget pages fail (section 4); `sh no-run` is counted against a ceiling; a `planned` page may not contain a runnable fence.

## 5. Agent ergonomics

- **Cheat sheet topic** (`<product> tutorial cheat`): 20 lines, each one `command  # what it is for`, generated nowhere: hand-written in `cheat.md`, every line executed or existence-checked by the same tests. grimble draft: init; check; check --json; explain RULE; fmt --check; ack; status; show; trace; exceptions list; shrink; the one-line node, may, never, flow, goal, verified_by, critical, accept forms; the three exit codes (0 ok, 1 findings, 2 usage, 3 refused). frob draft: ticket new / show / doable / link / evidence add; work; land --dry-run; check; baseline adopt; release status.
- **First 5 minutes** (`first`): numbered steps, each a runnable fence, last step is `grimble check` (frob: `frob check`) with the expected `exit 0` asserted by the test. The harness runs the topic top to bottom in one temp repository as a single scenario, so the path is proven end to end, not only per block.
- **Always print exact commands**, never "run the check command". `--json` carries them as `next[].command`.
- **Agent hook**: `frob agent brief` (and the installed harness hooks) may include one line "run `<product> tutorial`" when the repository has no model yet; optional follow-up, not a slice here.
- **Blind poll** (not required, cheap): give a fresh Haiku the `--for agent` pages only for topics 1 to 4 and ask it to write one model that checks clean. Record the result in the topic file's comment, as LV2 section 7 does. Not run for this page.

## 6. Build plan

Slices are ticket-sized (<= 5 points). `S`=1 to 2, `M`=3, `L`=5.

| # | Slice | Files likely touched | Tests | Pts | Needs |
|---|---|---|---|---|---|
| T1 | **Engine, manifest and schema lock.** `tutorial` verb, `Topic`/`Menu` types, macro, text and JSON render, unknown-topic suggestion, embedding via `gen embedded`, `MANIFEST.toml` (derived fields only) and the `frob.lock` topic rows (lock c, now an ack row), schema snapshot (lock f) | `crates/gob-cli/src/tutorial.rs`, `lib.rs`; `crates/gob-dev` embedded generator; one product's `main.rs` register | render and schema snapshot; `--help` lists `tutorial`; GEN001 and digest drift tests | 5 | - |
| T2 | **Page checker and derived status.** Frontmatter, fence kinds, token budget, reachability and no-dead-end graph, `planned` vs runnable rule, computed status from the keyword table and rule pages (lock e), `uses:` extraction (lock b engine) | `gob-cli/src/tutorial.rs` (checker fn), `gob-mdtest` entry point, `docs/tutorial/planned-words.txt` | checker fixtures: good page, each violation fires; status downgrade case | 3 | T1 (can start from the types alone) |
| T3 | **grimble: `first` + `capabilities`.** Menu, `docs/tutorial/grimble/{menu,first,capabilities}.md`, the `grmb` fence runner and existence test in grimble's tests | `docs/tutorial/grimble/`, `crates/grimble/tests/it/tutorial.rs`, `crates/grimble/embedded/tutorial/` | every fence runs; `first` ends exit 0; commands, flags and rule ids exist | 3 | T1, T2 |
| T4 | **frob: `first` + `tickets`.** Extend `doc_commands` to `docs/tutorial/frob/`, run in a temp repo | `docs/tutorial/frob/`, `crates/frob/tests/it/doc_commands.rs` (or a sibling file), embedded table | sh fences run; `ticket new --type story` appears only as a labelled refusal | 3 | T1, T2 |
| T5 | **grimble: `flows` + `usecases`.** Built parts only; `planned:` section as `text` fences | `docs/tutorial/grimble/{flows,usecases}.md` | broken-twin fences fire SYS013/SYS015 and PLAN005 | 3 | T3 |
| T6 | **grimble: `vmodel` + `connect` + `debt` + `loop`.** The connection story | four pages | same; `connect` runs as one scenario | 3 | T5 |
| T7 | **frob: `work`, `evidence`, `gates`, `release`, `config`, `cheat`.** Land and release as `--dry-run` | six pages | sh fences; each flag exists | 3 | T4 |
| T8 | **`cheat` pages and `--for agent` default.** Env switch, human-section stripping, token budget enforced | `tutorial.rs`, `cheat.md` x3 | budget test; agent view contains no human text | 2 | T3, T4 |
| T9 | **crunk content.** `first`, `rules`, `tokens`, `edit`, `cheat` | `docs/tutorial/crunk/`, crunk tests | as above | 3 | T1, T2 |
| T12 | **Touch-a-word rule (lock d).** New DOC rule over `uses:`, `frob:doc` anchors on keyword-table entries and command declarations, rule page, fix line, ack path | `crates/frob-check` (rule), `grimble-model/src/keywords.rs` anchors, rule page | fire and clean fixtures for the rule (mdtest); a keyword edit without topic edit fires | 3 | T3 (needs a real `uses:` set); can run in parallel with T5 to T7 |
| T10 | **Docs wiring.** `docs/README` start-here row, DOC checks accept `docs/tutorial/`, guides link "try `tutorial`", the LV2 acceptance line ("a slice that builds a production flips its topic") | `docs/README.md` (generated index), guides, LV2 section 8 | docs index regenerated by `cargo dev gen docs-index`; DOC003 | 2 | T3 |
| T11 | **Planned flips.** Per later grimble slice (L5, L6, L8, L12 ...) change a topic's `planned` to `built`; not a slice of its own, an acceptance line on those | tutorial files | the page-status rule | - | each L-n |

**Parallel:** after T1 and T2 land, T3, T4 and T9 run in parallel (different directories, different test files). T5 and T6 follow T3 in order (same product, same files: lane order). T7 follows T4. T8 touches the engine, so it waits for T3 and T4 only to have pages to measure. **Cheapest useful cut: T1 + T2 + T3 + T4 + T12** (shared engine, grimble `first` + `capabilities`, frob `first` + `tickets`, and all six drift locks), 17 points. Locks a, b, c, e and f are in T1, T2 and the product tests of T3 and T4; lock d is T12, which runs right after T3 (it needs a real `uses:` set) in parallel with T4. No topic beyond the cut merges before T12. Add T5 and T6 for the owner's four top-level grimble paths.

## 7. Owner decisions (max 5), with the defaults taken

1. **One shared engine in `gob-cli`, content per product in `docs/tutorial/<product>/`.** Default taken: yes. Alternative: each product builds its own; rejected (three copies of the checker).
2. **Tutorial text lives under `docs/tutorial/`, not extended `docs/guides/`.** Default taken: separate. The guides stay the long, tested reference path; tutorial pages are <= 40 lines, branching, machine-read. Pages link both ways.
3. **Unbuilt syntax appears only in `text` fences on `planned` pages**, never in a runnable fence, and `planned` pages print `status: planned (slice Ln)`. Default taken: yes. The alternative (hide planned topics) loses the owner's "show all capabilities", so planned topics stay listed.
4. **Crunk ships last (T9), not blocking the cut.** Default taken: yes; it has a CLI of the same shape so nothing special is needed.
5. **Agent view is the default when a harness is detected; `--for human` opts in to prose.** Default taken: yes (no flag needed for agents). The one text file serves both.

## 8. Not verified

- No code was built or run; the claim that `gob-cli` can host the verb with the existing renderer, and that `gob-mdtest` can run a `grmb` fence through the full `grimble check` pipeline (it runs rule corpora today), is read from the sources, not tried. T1 and T2 confirm it.
- The exact built-today spelling of each example (for instance `realizes` against `satisfies` in scenarios after L1, and which `PLAN`/`CAP` ids fire for each broken twin) must be taken from the parser at T3 to T6; the table above names the rules the guides and LANG state, and the tests are what make them true.
- `docs/tutorial/` is a new top-level docs directory; the DOC checks and `docs-index` generator may need an allow entry (T10). `doc_commands` is unix-only, so on Windows the tutorial run test is skipped there.
- `cargo dev gen docs-index` and `cargo dev gen embedded` must be re-run by the builder of T1 and T10; they were not run for this page, so the generated docs index does not list it yet.
