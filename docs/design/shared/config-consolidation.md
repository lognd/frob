# Config consolidation: one authored file, one lock, one baseline

> **Status:** draft | **Owner:** gob | **Decisions:** sections 7 and 9 | **Audience:** contributor | **Implementation:** planned

One purpose (explanation): say which files frob, grimble and crunk read and write at a repository root, why there are too many, and what the smallest safe set is. The owner asked for this ("we're getting a ton of .toml's ... think about what would be most ergonomic") and holds no strong view on the details, so every choice below is a recommendation the owner may overturn. Nothing here is built. Pre-v1 renames and removals are free, so no old spelling is kept; an old layout is refused loudly (section 5), never read quietly.

## 1. Verdict

A repository has **three product files**, named for its host product, plus the crunk design spec where crunk is used:

| File | Kind | Who changes it | Holds |
|---|---|---|---|
| `frob.toml` | authored | people; `frob init` and `frob config sync` add knobs | every knob of every product, each shared table once |
| `frob.lock` | generated | the ack, approve and packs verbs only | what was acknowledged, approved or pinned: symbol and flow digests, approvals, pack pins |
| `frob-baseline.toml` | generated; a key may be deleted by hand, never added | `baseline adopt` and `baseline prune` only | known debt that only shrinks, one table per tool and rule |
| `crunk.toml` | authored | designers | the design spec (palette, scales, screens); only when crunk is used |

The host is `frob` when `frob.toml` exists. A repository that uses grimble or crunk alone has the same three files under that product's name (`grimble.toml`, `grimble.lock`, `grimble-baseline.toml`). Everything else is untracked state under one directory (4.5).

This replaces up to twelve root files a repository can carry today: `frob.toml`, `grimble.toml`, `frob.lock`, `grimble.lock`, `crunk.lock`, `grimble.packs.lock`, `frob.packs.lock`, `frob-baseline.toml`, `grimble.grants.toml`, `grimble-vet.toml`, `owners.toml`, and the proposed `vmodel-baseline.toml`.

## 2. Survey: what exists today

Read from the tree at `origin/dev-next` on 2026-12-16. "Churn" is the number of commits that touched the file in the 30 days before that date, which is the merge-conflict exposure.

### 2.1 Tracked product files

| File | Tool | Kind | Edited by | Why it exists | Churn | Can merge into |
|---|---|---|---|---|---|---|
| `frob.toml` (259 lines) | frob; grimble reads `[evidence] attesters` and `[tickets] dir` from it | authored | people, `frob init`, `config sync` | every frob knob (architecture.md 1.6) | 7 | host config (stays) |
| `grimble.toml` (395 lines) | grimble | authored | people | grimble knobs; nested copies load for directories listed in `[workspace] members` | 12 | host config |
| `crunk.toml` | crunk | authored | designers | the design spec: about thirty tables of tokens, screens and platforms, plus `[rules]`, `[packs]`, `[review]` | not at this root | stays (4.6) |
| `frob.lock` (6248 lines) | frob (`frob ack`), gob-lock | generated | verbs only | acked symbol digests with who, when, why; eleven lines per `[[symbol]]` | 37 | host lock (stays, new format) |
| `grimble.lock` | grimble (`grimble ack`), gob-lock | generated | verbs only | acked symbols and flows for SYS006 to SYS008; the grant ratchet of `grimble status` | not at this root | host lock |
| `crunk.lock` | crunk (`crunk ack`, `crunk status`) | generated | verbs only | `[[review]]` and `[[ready]]` rows against content hashes (crunk.md 4.1) | not at this root | host lock |
| `grimble.packs.lock` (239 lines) | grimble (`grimble packs lock`, `update`) | generated | verbs only | pins each pack's tree and item digests (packs-and-plugins.md 12.4); the path is the knob `[packs] lock` | 10 | host lock |
| `frob.packs.lock` | frob (`frob trust`, `check --trust-from`) | generated | verbs only | the same pins under a second name (`frob-check/src/options.rs`, `frob/src/trust_cmd.rs`) | not at this root | host lock |
| `frob-baseline.toml` (73 lines) | frob, grimble and crunk all read it | generated | `frob baseline adopt`, `prune`, land | muted known findings per rule; shrink only (rules.md 6.1.2) | 2 | baseline (stays, new tables) |
| `grimble.grants.toml` | grimble (`grimble ack --grants`) | generated | verb only | human approvals of `may` grants and CAP001/CAP002 exceptions (CAP005) | not at this root | host lock, as `[[approval]]` rows (already planned, independent-approval.md 10) |
| `grimble-vet.toml` (19 lines) | grimble (VET001) | authored | people | allowlist of vetted `name@version` dependencies | 0 | host lock, as approvals (slice 11, section 9 question 2) |
| `owners.toml` (76 lines) | frob (`frob find`, `ticket show`), gob-dev tests | authored | people | which crate owns each capability; lists that only shrink | 8 | host config |
| `vmodel-baseline.toml` | grimble (proposed, vmodel-v2.md 3.3) | generated | proposed verb | the vmodel ratchet | not built | baseline |
| `changelog.d/<ticket>.<kind>.md` | frob release | authored | the ticket's author | one fragment per ticket | 3422 file changes, no conflicts by construction | stays |
| `design/**/*.grmb`, `pack.toml`, `*.screen.toml` | grimble, packs, crunk | authored | people | model, pack and design content, not config | n/a | stays |

### 2.2 Tracked files of this repository's own tooling

`ecosystem.toml` (the `cargo dev ecosystem` corpus), `docs/decisions/decisions.toml` (source of the generated decision log), `goway.toml` (owned by goway), and the third-party files (`Cargo.toml`, `Cargo.lock`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `typos.toml`, `dist-workspace.toml`, `rust-toolchain.toml`). No user of the products has these. Only `ecosystem.toml` is ours to move (slice 10).

### 2.3 Untracked state

| Location | Holds | Authority |
|---|---|---|
| `.frob/` per worktree | `tickets.sqlite`, `check.lock`, `check-overrides.log`, `seen.toml`, `telemetry.jsonl`, `precision-history.json`, `coverage/` | none; delete-safe |
| `.grimble/` | cache, `vet-meta.toml` and `advisory-db` (exported registry facts the VET rules read) | none, but its absence makes VET rules not applicable |
| `.crunk/` | render output, cache | none |
| `<git common dir>/frob/` | leases, `land-base/<oid>.json`, artifacts, `gc.json`, `privacy.toml`, train state | leases only |
| per-user config and cache | `gob/trust.toml` (MAC'd), `frob/privacy.toml`, `cache.sqlite` | the trust store, per machine |

### 2.4 What the survey found wrong

1. **Shared tables are written twice and have drifted.** `frob.toml` and `grimble.toml` at this root both declare `[check]`, `[compute]`, `[directives]`, `[packs]` and `[grimble]`. Five of the six `[compute]` knobs are `required` in one file and `warn-unresolved` in the other, and the two `[check] exclude` lists differ. architecture.md 1.6 says `[compute]` has one home and a second copy is a finding; the repository does not follow it.
2. **One concept, two file names.** The pack lock is `grimble.packs.lock` in the docs and the repository and `frob.packs.lock` in two frob constants.
3. **architecture.md 1.3 lists files that no code reads** (`exceptions.toml`, `frob-quarantine.json`) and one that was superseded (`frob-ratchet.lock.json`); a comment in `frob.toml` says the baseline store "does not exist yet", and it does.
4. **A hand-edited file carries a trust claim.** `grimble-vet.toml` says "I vetted this dependency" and anyone can add a line.
5. **The hot file is the least merge-friendly.** `frob.lock` changes more than once a day and spends eleven lines per entry, so two acks near each other conflict on a block.

## 3. Principles

1. **Three kinds of file, never mixed.** Authored (a person's intent, reviewed like code), generated (written only by verbs, never by hand) and untracked state (holds no authority; deleting it costs time only).
2. **A generated row is a pointer, not the authority.** Authority is a digest recomputed from the tree, a signature, or a verdict document on the ledger (independent-approval.md 6). So adding a row by hand grants nothing, and deleting every row removes no finding (its invariant 13). The layout must keep this true: no authored file holds an approval, an ack or a pin.
3. **Trust anchors in the authored file are read at the base ref.** `[evidence] attesters` and the approval principals are judged from `[check] base`, never the work tree, so a change cannot add its own approver (independent-approval.md 6.2). `grant_ack.rs` reads the work tree today; that gap is closed by that page's slices, not this one.
4. **Unknown fails closed.** An unknown table, key, rule id, tier, milestone or file version is an error that names the fix. A missing new-layout file is never read as empty while an old-layout file is present.
5. **One writer per section.** Each top-level section of a generated file has one writing verb, which rewrites its section and keeps every other byte.
6. **One sorted entry per line** in generated files, so a diff is one line per decision and git can merge two branches line by line.
7. **A fact has one spelling.** A table is written the same way whichever file holds it, so a standalone `grimble.toml` is a `frob.toml` with fewer tables.

## 4. Target layout

### 4.1 The config file

One file per repository root: `frob.toml`, or `<product>.toml` where frob is not used. With `frob.toml` present, a `grimble.toml` beside it is an error (section 5).

| Group | Tables | Rule |
|---|---|---|
| shared, written once | `[check]`, `[compute]`, `[directives]`, `[packs]`, `[rules.<ID>]`, `[evidence]`, `[workspace]` | every product reads the same table |
| frob | `[tickets]`, `[git]`, `[lease]`, `[pm]`, `[release]`, `[coverage]`, `[agent]`, `[tour]`, `[gc]`, `[[owner]]` (from `owners.toml`) | read by frob only |
| grimble | `[grimble]`, `[vmodel]` and its sub-tables, `[log]`, `[coh]`, `[neat]`, `[ci]` | read by grimble only |

- **Table names are unique across the three registries.** A test over `gob_config::products` fails when two products register one name with different fields. The generated reference stays one page per product and gains a first column naming the file.
- **Per-product differences in `[check]`** go in `[check.<product>]`. A key set there replaces the shared value for that product; `exclude_also` appends to the shared `exclude`. The migration writes the common entries to `[check] exclude` and each remainder to `exclude_also`, so no product starts scanning more or fewer files. `config show --effective --product grimble` prints the result.
- **`frob config sync` keeps one section order** (shared, frob, grimble) with a comment line before each group, and preserves comments.
- **Nested config** is unchanged in mechanism: a nested host-named file loads only for a directory listed in `[workspace] members`.
- **The sibling cache key** becomes the digest of the tables the sibling reads, not the file's bytes, so a `[pm]` edit does not invalidate the grimble sibling run.

`[vmodel.release]` lives here (section 7, item b).

### 4.2 The lock

One file, `frob.lock` (or `<product>.lock`), format version 3. It merges the three product locks, both pack locks and the grants ledger.

```toml
# frob.lock -- generated by the ack, approve and packs verbs; do not edit.
version = 3
digest_scheme = 2

[frob.symbol]
"crates/frob/src/x.rs::f" = { sig = "..", body = "..", doc = "..", attr = "..", contract = "..", by = "..", at = "..", reason = ".." }

[grimble.symbol]
[grimble.flow]
[crunk.ready]

[approvals]
rows = [
  { subject = "grant:n::process.spawn()", class = "grant", fingerprint = "..", verdict = "approved", approved_by = "human:a", at = ".." },
]

[pack."core-effects"]
version = "1.6.0"
tree = "blake3:.."
[pack."core-effects".items]
"atom:clock" = "blake3:.."
```

- A section is `[<product>.<kind>]` for product-owned rows and unprefixed for shared ones (`[approvals]`, `[pack.*]`, `[ack_log]`). Each entry is one line; TOML inline tables cannot span lines, so the format enforces it. This repository's lock drops from 6248 lines to about 570.
- Writers: `frob ack` writes `[frob.*]`; `grimble ack` writes `[grimble.*]`; `crunk ack` and `crunk status` write `[crunk.*]`; `frob approve` (or the product's own) writes `[approvals]`; `grimble packs lock` and `update` write `[pack.*]`. The `[packs] lock` path knob is removed. `check --trust-from REF` reads `[pack.*]` of the lock at `REF`.
- The approval row is the one of independent-approval.md 6.1, unchanged. Crunk `[[review]]` rows and grants rows become approvals as that page's section 10 already plans.

### 4.3 The baseline

One file, `frob-baseline.toml` (or `<product>-baseline.toml`), format version 2. One top-level table per tool, one table per rule under it:

```toml
# frob-baseline.toml -- written by `baseline adopt` and `baseline prune`. A line may be deleted by hand, never added.
version = 2

[frob.DUP005]
reason = "structural clones that existed when the nightly scan was introduced"
ticket = "~9B2HFXM"
findings = [
  "0e22defaf42b..478d  crates/a/src/x.rs::f",
]

[grimble.VMOD004]
reason = "adopting vmodel v2"
ticket = "<burn-down ticket>"
findings = [
  "5c3190d48da1..5e9e  r_gate_exit crates/frob/tests/check_verb.rs::error_finding_exits_1",
]
```

- The first token of a line is the existing 64-hex fingerprint and is the only thing matched. The text after it is the finding's subject, written for the reviewer and rewritten by every `prune`; it is never read, so editing it changes nothing. Today a reviewer sees sixty-six hex strings and cannot tell what was baselined.
- Each tool reads and writes only its own top-level table and keeps the others' bytes.
- Every rule of rules.md 6.1.2 holds as written: `adopt` is the only writer that adds and creates a whole table; `reason` and a live `ticket` are required (BASE002); growth against the base tip is BASE001; land applies the base tip's tables plus the tables the ticket branch adopted; a ticket swap is allowed when the old ticket is closed (owner, 2026-12-16).
- grimble and crunk gain `baseline adopt` and `baseline prune` over the same `gob-rules` store, so a standalone repository can adopt.

### 4.4 Merging generated files

Both generated files get `merge=union` in `.gitattributes`, written by `frob init`. Union keeps both sides' lines. That is safe because of principle 2 and BASE001: a resurrected ack with old digests reads as changed since ack; a resurrected approval has a stale fingerprint and is not live; a resurrected baseline key is growth over the base tip and fails. Two sides that change one key give a duplicate key, which is a parse error. A lock or baseline that does not parse, or holds conflict markers, is a hard error (never read as empty) whose remedy is `frob doctor --fix`: it keeps, per key, the entry whose digests match the tree, drops the rest (they become pending), sorts, and for the baseline runs `prune`.

### 4.5 Untracked state and run records

One state directory per worktree: `.frob/`, with `.frob/grimble/` and `.frob/crunk/` replacing `.grimble/` and `.crunk/` in a frob repository (a standalone product keeps `.<product>/`). One directory is one `.gitignore` line and one subject for the tracked-state guard of security.md 2.2.

A **run record** (section 7, item c) is never in the tree. It is one JSON object per line, `{selector, digest, commit, platform, status, tool}`, in `runs/<commit>/<platform>.jsonl`:

| Copy | Where | Counts for |
|---|---|---|
| local | `.frob/runs/` (standalone: `.grimble/runs/`) | display only: `status --vmodel` shows `verified (local)`; no gate reads it |
| CI | a CI artifact of the run for the exact commit, read by the release gate from the same job (`--results PATH`) or through the CI provider by commit, the path `[release] require_ci` already uses | the release gate; unreadable or absent is not green |

### 4.6 What does not move

- `crunk.toml` stays whole. It is design content edited by other people, as `design/model.grmb` is for grimble, and merging thirty tables of tokens into the host config would make that file worse. Its three tool tables (`[rules]`, `[packs]`, `[review]`) are section 9 question 3.
- `changelog.d/` stays: one file per ticket cannot conflict, and it is the pattern the generated files now copy at line level.
- Ticket data stays on the ledger branch. Model, pack and screen files stay content.
- Third-party tool files are not ours to rename.

## 5. Migration

One verb, `frob migrate layout` (standalone: `grimble migrate layout`, `crunk migrate layout`): it prints the plan, and with `--apply` rewrites every file below in one working-tree change for one commit. It is idempotent, and on a migrated tree it reports nothing to do.

**First read of an old layout.** Every verb except `migrate`, `doctor`, `--help` and `--version` refuses with `E-LAYOUT-OLD`, exit 2, before any check runs. The message lists each old file found and ends with the one command. No tool reads an old file as a fallback, and none treats a missing new file as empty while its old file exists: a config read as defaults or a baseline read as empty would change what the gate enforces without saying so. A sibling that refuses emits no parsable result, and that fails the gate (owner, 2026-12-16). A branch cut before the migration refuses until it merges the migrated base; if it changed an old file, git reports a modify/delete conflict and the remedy is to take the base's file and redo the ack or adopt.

| Old file | Becomes | What `migrate layout` does | Refusal when found unmigrated |
|---|---|---|---|
| `grimble.toml` beside `frob.toml` | tables in `frob.toml` | moves grimble tables; writes each shared table once; splits `exclude` per 4.1. Where the two files disagree on a shared key it **stops** and names the keys; `--take stricter` is the only automatic choice | `E-CONFIG-TWO-FILES` |
| nested `grimble.toml` under a member | nested `frob.toml` | renames | `E-LAYOUT-OLD` |
| `frob.lock` version 2 | `[frob.symbol]`, `[ack_log]` of version 3 | re-encodes every row; who, when and reason are kept, nothing is re-acked | `E-LAYOUT-OLD` naming the version |
| `grimble.lock`, `crunk.lock` | `[grimble.*]`, `[crunk.*]`, `[approvals]` | re-encodes; `[[review]]` rows become approvals | `E-LAYOUT-OLD` |
| `grimble.packs.lock`, `frob.packs.lock` | `[pack.*]` | copies the pins; when both exist and differ it stops | `E-LAYOUT-OLD`; a `[packs] lock` key is a config error naming its removal |
| `grimble.grants.toml` | `[approvals]` rows, class `grant` | writes each row as a `human`, `claimed` approval (`Approval::to_approval_entry` exists) | `E-LAYOUT-OLD`; with no rows anywhere every grant is pending (CAP005), which is the safe side |
| `frob-baseline.toml` version 1 | version 2 | moves `[rules.X]` to `[<product>.X]` by the rule registry and adds subjects from one full check; a table whose rule no product registers stops the migration | `E-LAYOUT-OLD` naming the version |
| `vmodel-baseline.toml` | nothing: it never shipped | none | `E-LAYOUT-OLD` naming `baseline adopt` |
| `owners.toml` | `[[owner]]` in `frob.toml` | moves the tables | `E-LAYOUT-OLD` |
| `grimble-vet.toml` | approvals of class `vet` (slice 11) | until that slice it is read as today | none until slice 11 |
| `.grimble/`, `.crunk/` in a frob repository | `.frob/grimble/`, `.frob/crunk/` | moves the directories | `E-LAYOUT-OLD`: a silent miss would turn the VET rules off |

`frob migrate layout` is added to [frob/migration.md](../frob/migration.md) and to the upgrade guide. The release that ships each slice names the command in its notes.

## 6. Rule and document changes

| Rule or code | Change |
|---|---|
| CFG001 | names the host file; a new finding for a table found in a non-host file (id allocated by the ticket) |
| BASE001, BASE002 | table path is `[<product>.<RULE>]`; they compare key sets per rule, so the migration commit is not growth |
| CAP005 | the ledger is `[approvals]`; "ledger removed" becomes "a lock that history shows and is gone" (independent-approval.md 6.4) |
| PACK001 | anchors at the host lock; `[packs] lock` removed |
| SYS006 to SYS008, HUMAN001, HUMAN002 | read `[grimble.*]`, `[crunk.*]` and `[approvals]` of the host lock |
| VMOD001, VMOD004, VMOD013, VMOD014, VMOD018 | baselined through the one store (section 7, item a) |
| MDL012 | fires on an authored `status implemented` (section 7, item d) |
| VET001 | allowlist source changes in slice 11 |
| `frob-check/src/scope.rs` `BOOKKEEPING_LOCKS`, `grimble-bind/src/frob_owned.rs`, the sibling invalidation list in `frob-check/src/sibling/mod.rs` | name the new files; key the sibling cache by table digest |

Documents: architecture.md 1.3 and 1.6 (the storage and config tables, and the three stale rows of 2.4); rules.md 6 and 6.1.2; packs-and-plugins.md 12.4; security.md 2.2 and 2.3; code-model.md (the lock); independent-approval.md 6.1 and 10; crunk.md 4.1; vmodel-v2.md 3.3, 3.4 and 12; reach-rules.md 8; the quickstart, grimble and less-common-verbs guides; the generated config reference. Each slice edits the pages it makes untrue.

## 7. Decisions on the open vmodel v2 and reach-rules items

Settled here so they have one home. Items b and c were decided by the owner; a, d and e are recommendations the owner may overturn.

**(a) Where the vmodel baseline lives: in the one baseline file, as `[grimble.VMOD0xx]` tables. No `vmodel-baseline.toml`, no `grimble vmodel baseline write`.** The owner leaned to an own file only as the default before this page existed. Reasons: the ratchet of vmodel-v2.md 3.3 (a committed set of keys, land fails on a key not listed, nothing appended by a land) is rule for rule the store of rules.md 6.1.2, which already has adopt, prune, BASE001, BASE002, the land behaviour and tests; a second file would need a second copy of each. The key shape carries over: a vmodel finding's fingerprint subject is `node` for node-level rules and `node selector` for evidence-level rules, so a newly stale sorry on a listed node is still a new key. The store also gives vmodel what 3.3 lacked: a required reason and a live burn-down ticket per rule. One consequence: "land with no baseline yet reports a Warn" is dropped. A new rule is an Error from its first run, and its author adopts the standing findings with `baseline adopt` in the same change (rules.md 6.1.3), which is the same single explicit commit.

**(b) Release scope: tier and milestone in one list, in `[vmodel.release]` of the host config** (owner decided). One sorted line per milestone:

```toml
[vmodel.release.milestones]
v0 = { tiers = ["v0"], roots = ["need_x"] }
v1 = { tiers = ["v0", "v1"], roots = [] }
```

A node with no tier is in every scope. Added for fail-closed: a `tier` on a node that no milestone lists, and a `--milestone` name that is not defined, are Errors, because a misspelt tier would otherwise drop a node from every scope without a word. The release report lists what the scope excluded.

**(c) Recorded passing result: the run record of 4.5** (owner decided). It is generated, keyed by `(selector, evidence digest, commit, platform)`, never in `frob.lock`, never in the tree. The CI copy for the exact commit is the authority at release; the copy under `.frob/` is display only. Input may be the generic JSON-lines file (`selector`, `status`) or JUnit. Two rules keep it honest: the importer stamps `commit`, `digest` and `platform` itself from a clean checkout and ignores any such field in the input, so a result file cannot claim to be about another commit; and a record whose digest is not the current evidence digest is ignored, which is how an edit makes `verified` fall back to `bound`. Until a source exists, release requires `bound` and says so.

**(d) Authored `status implemented`: rejected; confirmed** (coordinator decision). Status is derived: `built` comes from a bound code unit and `verified` from a run record. An authored claim cannot be falsified by the checker and would go stale exactly as hand-kept markers do, so it is a bypass of the two states that matter most. No row carries one today, so nothing is lost. If a model has one it is read as `accepted` and MDL012 fires. Reading it as `accepted` is the safe direction: that is the status under which every rule runs, so the stray word can only add checking.

**(e) reach-rules.md open items.**

- **Item 3, acceptance may call bound units in setup: keep.** Seeding state through the real handlers is what an honest acceptance test does; forbidding it pushes authors to write rows straight into the store, which tests less. The bypass is already closed elsewhere: the assertion must derive from the driver call that carries the affordance literal (cheat 5), and the test body and its helpers may make no frontier call to a bound unit (cheat 7). One clarification: "setup" means only the fixtures and hooks of reach-rules 2.1, and a value returned by a bound-unit call in setup that reaches the assertion makes the assertion not derived. `explain reach` prints each such setup call so it is visible.
- **Item 5, `explain reach` as an operand of `explain`: confirmed.** `explain` is the verb that answers "why"; a per-test trace is not a status row and has a different JSON shape. `frob explain reach` forwards as every `explain` does. Rule ids are upper case with digits, so the lower-case operand word cannot collide with one.
- **Item 6, `unit` stays a shape requirement; four reach levels: confirmed.** Levels are owner levels and each maps to an artifact kind; `unit` has no owner kind and is depth 0 of `component`. A fifth level in `status --vmodel` would add a column that no obligation is owed at and invite citing it. Where an obligation needs depth 0 the item reads `component (direct call required)` and a miss has the reason `not-direct`.

## 8. Slice plan

Each slice ships alone, carries its part of `migrate layout`, and edits the documents it makes untrue. Order is by risk, lowest first.

| # | Slice | Tests |
|---|---|---|
| 1 | **Docs truth.** Remove the three stale rows of architecture.md 1.3 and the stale `frob.toml` comment | none (docs only) |
| 2 | **Layout detector.** A pure `gob_config::layout::detect(root)` giving the host and every old file; `frob doctor` reports it; no refusal yet | `layout_host_is_frob_when_frob_toml_exists`, `layout_standalone_grimble_is_host`, `layout_lists_every_old_file`, `layout_clean_tree_is_empty` |
| 3 | **One config file.** grimble reads the host config; shared tables once; `[check.<product>]`; two files refuse | `grimble_reads_its_tables_from_frob_toml`, `two_config_files_refuse`, `migrate_config_keeps_effective_values_per_product`, `migrate_config_stops_on_shared_key_conflict`, `table_names_are_unique_across_products`, `sibling_cache_key_ignores_unrelated_tables`, `unknown_table_is_an_error` |
| 4 | **Baseline version 2.** Product tables, subject text, `baseline` verbs in grimble and crunk | `baseline_v1_refuses_with_migrate_hint`, `migrate_baseline_keeps_key_sets`, `base001_sees_no_growth_across_migration`, `writer_keeps_other_products_bytes`, `subject_text_is_ignored_when_matching`, `table_of_unknown_rule_stops_migration` |
| 5 | **Lock version 3, frob rows only.** One line per entry; `merge=union`; `doctor --fix` repair | `lock_v2_to_v3_keeps_every_row`, `lock_v3_save_is_byte_stable`, `lock_v2_refuses_outside_migrate`, `union_of_two_ack_branches_parses`, `duplicate_key_is_a_hard_error`, `repair_keeps_the_entry_matching_the_tree`, `conflict_markers_are_never_empty` |
| 6 | **Fold `grimble.lock` and `crunk.lock`.** | `grimble_ack_rewrites_only_its_sections`, `sys007_reads_host_lock`, `human001_reads_host_lock`, `standalone_grimble_lock_is_unchanged_in_name` |
| 7 | **Fold the pack locks.** Remove `[packs] lock` | `packs_update_rewrites_only_pack_sections`, `trust_from_reads_pack_sections_at_ref`, `packs_lock_key_is_a_config_error`, `two_differing_pack_locks_stop_migration` |
| 8 | **Fold the grants ledger** into `[approvals]` | `grants_rows_migrate_as_human_claimed`, `cap005_pending_when_no_rows`, `cap005_removed_is_silent_after_migration`, `hand_added_row_is_not_live` |
| 9 | **vmodel on the store.** VMOD fingerprint subjects; `[vmodel.release]` | `vmod004_key_is_rule_node_selector`, `new_stale_sorry_on_listed_node_is_new`, `unknown_tier_is_an_error`, `unknown_milestone_is_an_error`, `node_without_tier_is_in_every_scope`, `status_implemented_reads_accepted_with_mdl012` |
| 10 | **Small folds.** `owners.toml` into `[[owner]]`; `ecosystem.toml` to `.config/` | `find_reads_owner_tables_from_config`, `layering_test_reads_owner_tables` |
| 11 | **Vet allowlist as approvals** (after section 9 question 2) | `vet001_needs_a_live_approval_for_name_version`, `bumped_version_is_pending`, `allowlist_file_refuses_after_migration` |
| 12 | **Run records.** Import of JSON-lines and JUnit; `verified`; `--results` at release | `import_stamps_commit_and_digest_itself`, `input_commit_field_is_ignored`, `local_record_never_satisfies_release`, `record_for_other_digest_is_ignored`, `dirty_tree_records_nothing`, `junit_and_jsonl_give_equal_records` |
| 13 | **One state directory.** | `state_moves_under_dot_frob`, `old_state_dir_refuses`, `tracked_state_guard_names_one_directory` |

Slices 3 to 8 each turn on `E-LAYOUT-OLD` for the files they move, so a tree is refused only for a move its binary can perform.

## 9. Open questions for the owner

1. **One config file for frob and grimble.** Recommended and assumed above. The cost: `frob.toml` here grows from 259 to about 650 lines (about 700 with the owner tables), and a frob repository can no longer hand grimble a file of its own. If the owner prefers two config files, slices 4 to 13 stand unchanged and slice 3 shrinks to "shared tables live only in `frob.toml`; a copy in `grimble.toml` is an error", which still ends the drift of 2.4.
2. **The vet allowlist.** By the rule that nothing hand-edited carries a trust claim it should become approvals of a new class `vet`. That makes every dependency bump need an independent approval. The tier for that class (an agent reviewer, or a person) is a policy the owner or the approval design must set before slice 11.
3. **crunk's tool tables.** `[rules]`, `[packs]` and `[review]` (which lists reviewers, a trust anchor) sit in `crunk.toml`. Moving them to the host config is consistent with 4.1 and is not proposed here, because crunk is in preview and its file is the Python crunk's format. Decide at crunk parity.

## 10. Trade-offs considered

- **One generated file (lock and baseline together).** Two files in all. Rejected: the lock is regenerated and never hand-edited, while a baseline line may be deleted by a person; BASE001 is simplest as a comparison of one file with the base tip; and a reviewer should see "the debt list changed" apart from five hundred digest lines.
- **A directory of small files** (one per rule or per symbol, as `changelog.d` does). No conflicts at all, but thousands of files, and the owner's complaint is the file count.
- **Keep one lock per product.** No migration of `grimble.lock` and `crunk.lock`, but approvals are one row kind for three products and would stay spread over three files, and the pack lock would remain a fourth.
- **Readable baseline keys instead of fingerprints.** Would need a second key scheme beside `Finding::fingerprint`; the subject text after the key gives the review value without it.
- **A custom git merge driver.** Exact, but it needs per-clone git config that a fresh clone does not have. `merge=union` is built in, and every wrong result it can produce is a loud failure (4.4).
- **Reading old layouts for one release.** Friendlier, and against the brief: two readers double the test surface, and the quiet fallback is where a gate weakens without anyone seeing.
