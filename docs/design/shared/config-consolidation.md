# Config consolidation: one authored file, one lock, one baseline

> **Status:** draft | **Owner:** gob | **Decisions:** sections 7 and 9 (owner answers of 2026-12-16 folded in) | **Audience:** contributor | **Implementation:** partial (slices 1, 3 and 4 built; slice 2 detector built, `E-CONFIG-OLD-FILE` raised for `grimble.toml`, `owners.toml` and every `*-baseline.toml` the detector lists, the other names join as their slices land; slice 4 stricter readings: a rule under two tools, a top-level key that is not a tool, a table for a rule its tool does not have and any version other than 2 are errors, fatal in the frob check rather than skipped; the subject is the finding message cut to 120 characters, optional on read and never matched; `grimble baseline adopt|prune` and `crunk baseline adopt|prune` check only the format of `--ticket` (a `~` and at least four letters or digits) because neither has a ledger, and BASE002 judges whether it is live; the standalone baseline is `<host>-baseline.toml`; `merge=union` in `.gitattributes` is slice 5; the conversion of this repository's `frob-baseline.toml` is by script with bare keys, the subject text is filled by the next `frob baseline prune` and the owner lands it by hand; slice 3 stricter readings: any top-level table no product reads is `unknown_table`, a malformed `[[owner]]` row fails `frob` config loading, grimble counts as a configured sibling when a root model named by `[grimble] models` exists (`frob init` writes the table by default), the table-uniqueness test skips crunk until slice 7, `[[owner]]` is parsed by frob rather than registered as a table, and a `[check.<product>]` of the reading product is applied while a mistyped `exclude_also` in any product's override is an error for all)

One purpose (explanation): say which files frob, grimble and crunk read and write at a repository root, why there are too many, and what the smallest safe set is. The owner asked for this ("we're getting a ton of .toml's ... think about what would be most ergonomic") and answered the four open questions on 2026-12-16; those answers are section 9.1 and are not recommendations. The remaining small choices are settled here with a reason each (section 9.2). Nothing here is built.

**There are no users yet.** So there is no compatibility machinery of any kind: no `migrate` verb, no reader for an old format or version, no alias for an old name, no grace period. Old files are deleted, this repository is converted once, and every tool reads only the layout below. An old file that is still present is a plain error that names it (section 5).

## 1. Verdict

A repository has **three product files**, named for its host product, plus the crunk design spec where crunk is used:

| File | Kind | Who changes it | Holds |
|---|---|---|---|
| `frob.toml` | authored | people; `frob init` and `frob config sync` add knobs | every knob of frob, grimble and crunk, each shared table once; the authored **requests** that need an approval (vetted dependencies, the principal list) |
| `frob.lock` | generated | the ack, approve and packs verbs only | what was acknowledged, approved or pinned: symbol and flow digests, `[approvals]`, pack pins |
| `frob-baseline.toml` | generated; a key may be deleted by hand, never added | `baseline adopt` and `baseline prune` only | known debt that only shrinks, one table per tool and rule |
| `crunk.design.toml` | authored content, not config | designers | the design spec (palette, scales, typography, screens, platforms); only when crunk is used |

The host is the first of `frob`, `grimble`, `crunk` whose config file exists; another product's config file beside the host's is an error. A repository that uses grimble or crunk alone has the same three files under that product's name (`grimble.toml`, `grimble.lock`, `grimble-baseline.toml`). Everything else is untracked state under one directory (4.5).

One pattern carries every trust claim: **the request is authored in the config, the approval is a row in the lock.** A person writes what they want (this dependency at this version, this list of principals); only an ack verb run by a human attester writes the row that makes it count; a request with no matching row is pending and fails its rule.

This replaces up to twelve root files a repository can carry today: `frob.toml`, `grimble.toml`, `frob.lock`, `grimble.lock`, `crunk.lock`, `grimble.packs.lock`, `frob.packs.lock`, `frob-baseline.toml`, `grimble.grants.toml`, `grimble-vet.toml`, `owners.toml`, and the proposed `vmodel-baseline.toml`. It also takes the tool tables out of a thirteenth, `crunk.toml`, which is renamed for what is left in it.

## 2. Survey: what exists today

Read from the tree at `origin/dev-next` on 2026-12-16. "Churn" is the number of commits that touched the file in the 30 days before that date, which is the merge-conflict exposure.

### 2.1 Tracked product files

| File | Tool | Kind | Edited by | Why it exists | Churn | Can merge into |
|---|---|---|---|---|---|---|
| `frob.toml` (259 lines) | frob; grimble reads `[evidence] attesters` and `[tickets] dir` from it | authored | people, `frob init`, `config sync` | every frob knob (architecture.md 1.6) | 7 | host config (stays) |
| `grimble.toml` (395 lines) | grimble | authored | people | grimble knobs; nested copies load for directories listed in `[workspace] members` | 12 | host config |
| `crunk.toml` | crunk | authored | designers | the design spec: about thirty tables of tokens, screens and platforms, plus `[rules]`, `[packs]`, `[review]` | not at this root | tool tables to the host config; the rest is `crunk.design.toml` (4.6) |
| `frob.lock` (6248 lines) | frob (`frob ack`), gob-lock | generated | verbs only | acked symbol digests with who, when, why; eleven lines per `[[symbol]]` | 37 | host lock (stays, new format) |
| `grimble.lock` | grimble (`grimble ack`), gob-lock | generated | verbs only | acked symbols and flows for SYS006 to SYS008; the grant ratchet of `grimble status` | not at this root | host lock |
| `crunk.lock` | crunk (`crunk ack`, `crunk status`) | generated | verbs only | `[[review]]` and `[[ready]]` rows against content hashes (crunk.md 4.1) | not at this root | host lock |
| `grimble.packs.lock` (239 lines) | grimble (`grimble packs lock`, `update`) | generated | verbs only | pins each pack's tree and item digests (packs-and-plugins.md 12.4); the path is the knob `[packs] lock` | 10 | host lock |
| `frob.packs.lock` | frob (`frob trust`, `check --trust-from`) | generated | verbs only | the same pins under a second name (`frob-check/src/options.rs`, `frob/src/trust_cmd.rs`) | not at this root | host lock |
| `frob-baseline.toml` (73 lines) | frob, grimble and crunk all read it | generated | `frob baseline adopt`, `prune`, land | muted known findings per rule; shrink only (rules.md 6.1.2) | 2 | baseline (stays, new tables) |
| `grimble.grants.toml` | grimble (`grimble ack --grants`) | generated | verb only | human approvals of `may` grants and CAP001/CAP002 exceptions (CAP005) | not at this root | host lock, as `[[approval]]` rows (already planned, independent-approval.md 10) |
| `grimble-vet.toml` (19 lines) | grimble (VET001) | authored | people | allowlist of vetted `name@version` dependencies | 0 | requests in the host config, approvals in the host lock (4.7) |
| `owners.toml` (76 lines) | frob (`frob symbol list`, `ticket show`), gob-dev tests | authored | people | which crate owns each capability; lists that only shrink | 8 | host config |
| `vmodel-baseline.toml` | grimble (proposed, vmodel-v2.md 3.3) | generated | proposed verb | the vmodel ratchet | not built | baseline |
| `changelog.d/<ticket>.<kind>.md` | frob release | authored | the ticket's author | one fragment per ticket | 3422 file changes, no conflicts by construction | stays |
| `design/**/*.grmb`, `pack.toml`, `*.screen.toml` | grimble, packs, crunk | authored | people | model, pack and design content, not config | n/a | stays |

### 2.2 Tracked files of this repository's own tooling

`ecosystem.toml` (the `cargo dev ecosystem` corpus), `docs/decisions/decisions.toml` (source of the generated decision log), `goway.toml` (owned by goway), and the third-party files (`Cargo.toml`, `Cargo.lock`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `typos.toml`, `dist-workspace.toml`, `rust-toolchain.toml`). No user of the products has these. Only `ecosystem.toml` is ours to move, and it stays where it is (section 9.2).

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
3. **architecture.md 1.3 lists files that no code reads** (`exceptions.toml`, `frob-quarantine.json`) and one that was superseded (`frob-ratchet.lock.json`); a comment in `frob.toml` says the baseline store "does not exist yet", and it does. Fixed by slice 1.
4. **A hand-edited file carries a trust claim.** `grimble-vet.toml` says "I vetted this dependency" and anyone can add a line. `crunk.toml` `[review] reviewers` says who may approve, is read from the work tree, and when empty lets anyone ack.
5. **The hot file is the least merge-friendly.** `frob.lock` changes more than once a day and spends eleven lines per entry, so two acks near each other conflict on a block.

## 3. Principles

1. **Three kinds of file, never mixed.** Authored (a person's intent, reviewed like code), generated (written only by verbs, never by hand) and untracked state (holds no authority; deleting it costs time only).
2. **A generated row is a pointer, not the authority.** Authority is a digest recomputed from the tree, a signature, or a verdict document on the ledger (independent-approval.md 6). So adding a row by hand grants nothing, and deleting every row removes no finding (its invariant 13). The layout must keep this true: no authored file holds an approval, an ack or a pin. An authored file may hold a **request**; a request alone grants nothing.
3. **Trust anchors in the authored file are read at the base ref and are themselves approved.** The principal list is judged from `[check] base`, never the work tree, so a change cannot add its own approver (independent-approval.md 6.2), and a change to the list lands only with an approval row from a human the base ref already lists (4.8). `grant_ack.rs` reads the work tree today; that gap is closed by that page's slices, not this one.
4. **Unknown fails closed.** An unknown table, key, rule id, tier, milestone or file version is an error that names the fix. An old-layout file that is present is an error, never a fallback and never ignored.
5. **One writer per section.** Each top-level section of a generated file has one writing verb, which rewrites its section and keeps every other byte.
6. **One sorted entry per line** in generated files, so a diff is one line per decision and git can merge two branches line by line.
7. **A fact has one spelling.** A table is written the same way whichever file holds it, so a standalone `grimble.toml` or `crunk.toml` is a `frob.toml` with fewer tables.

## 4. Target layout

### 4.1 The config file

One file per repository root: `frob.toml`, or `<product>.toml` where frob is not used. With `frob.toml` present, a `grimble.toml` or `crunk.toml` beside it is an error (section 5). A standalone crunk repository may have no config file at all: the spec file makes crunk the host and every knob takes its default.

| Group | Tables | Rule |
|---|---|---|
| shared, written once | `[check]`, `[compute]`, `[directives]`, `[packs]`, `[rules.<ID>]`, `[evidence]`, `[[approval.principal]]`, `[workspace]` | every product reads the same table |
| frob | `[tickets]`, `[git]`, `[lease]`, `[pm]`, `[release]`, `[coverage]`, `[agent]`, `[tour]`, `[gc]`, `[[owner]]` (from `owners.toml`) | read by frob only |
| grimble | `[grimble]`, `[vmodel]` and its sub-tables, `[log]`, `[coh]`, `[neat]`, `[ci]`, `[vet]` | read by grimble only |
| crunk | `[crunk]`, `[review]` | read by crunk only |

- **crunk's tables fold in as follows** (owner, 2026-12-16; reasons in 4.6). `[rules.<ID>]` settings become the shared `[rules.<ID>]`; the severity overrides of `[lint]` become `[rules.<ID>] severity`, the one spelling every product uses; the two switches of crunk's `[packs]` become ids in the shared `[packs] enabled` (`crunk-web`, `design-cycle`); the two fix tolerances of `[lint]` go to `[crunk]`; `[review]` keeps `require_signed` only, and its reviewer list becomes principals (4.8).
- **Table names are unique across the three registries.** A test over `gob_config::products` fails when two products register one name with different fields. The generated reference stays one page per product and gains a first column naming the file.
- **Per-product differences in `[check]`** go in `[check.<product>]`. A key set there replaces the shared value for that product; `exclude_also` appends to the shared `exclude`. The one-time conversion of this repository writes the common entries to `[check] exclude` and each remainder to `exclude_also`, so no product starts scanning more or fewer files; where the two files disagree on another shared key (2.4, item 1) the stricter value is kept. `config show --effective --product grimble` prints the result.
- **`frob config sync` keeps one section order** (shared, frob, grimble, crunk) with a comment line before each group, and preserves comments.
- **Nested config** is unchanged in mechanism: a nested host-named file loads only for a directory listed in `[workspace] members`.
- **The sibling cache key** becomes the digest of the tables the sibling reads, not the file's bytes, so a `[pm]` edit does not invalidate the grimble sibling run.

`[vmodel.release]` lives here (section 7, item b).

### 4.2 The lock

One file, `frob.lock` (or `<product>.lock`), format version 3. It merges the three product locks, both pack locks and the grants ledger, and holds every approval. `version` and `digest_scheme` are checked for equality: any other value is an error, and no other value is read.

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
  { subject = "principals", class = "policy", fingerprint = "..", verdict = "approved", approved_by = "human:a", at = ".." },
  { subject = "vet:darling@0.24.1", class = "vet", fingerprint = "..", verdict = "approved", approved_by = "human:a", at = ".." },
]

[pack."core-effects"]
version = "1.6.0"
tree = "blake3:.."
[pack."core-effects".items]
"atom:clock" = "blake3:.."
```

- A section is `[<product>.<kind>]` for product-owned rows and unprefixed for shared ones (`[approvals]`, `[pack.*]`, `[ack_log]`). Each entry is one line; TOML inline tables cannot span lines, so the format enforces it. This repository's lock drops from 6248 lines to about 570.
- Writers: `frob ack` writes `[frob.*]`; `grimble ack` writes `[grimble.*]`; `crunk ack` and `crunk status` write `[crunk.*]`; the ack verbs that record a human approval (`grimble ack --grants`, `grimble ack --vet`, `crunk ack --verdict`, `frob ack --principals`) and, when independent-approval.md lands it, `frob approve` write `[approvals]` through the one gob-lock writer; `grimble packs lock` and `update` write `[pack.*]`. The `[packs] lock` path knob is removed. `check --trust-from REF` reads `[pack.*]` of the lock at `REF`.
- The approval row is the one of independent-approval.md 6.1, unchanged. Crunk `[[review]]` rows and grants rows are approvals of that shape from the start. Where that page's section 10 keeps an alias, reads an old file or accepts an old code "for one minor", this page wins: there are no users, so none of that is built.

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

### 4.6 crunk: tool tables move, the design spec stays as content

crunk folds into the host files (owner, 2026-12-16). Its lock was already folded (4.2); its config tables move to the host config (4.1). What is left in today's `crunk.toml` is kept as a file only because it is not config.

The test for each table: it is **config** when it changes what is checked, how severe a finding is, how far a fix may move a value or who may approve, and no generated design artifact depends on it; it is **design content** when a token export, a theme file or a render is a function of it.

| Tables of today's `crunk.toml` | Verdict | Goes to |
|---|---|---|
| `[rules]`, `[lint]`, `[packs]`, `[review]` | config | host config (4.1); the reviewer list to the principal list (4.8) |
| `[project]`, `[palette]`, `[scales]`, `[typography]`, `[layers]`, `[breakpoints]`, `[org]`, `[tokens]`, `[tailwind]`, `[jsx]`, `[figma]`, `[decisions]`, `[game]`, `[[platform]]`, `[[screen]]`, `[[session]]`, `[[mock_set]]` | design content: the exports and renders are functions of them | `crunk.design.toml` |

- **The spec file is renamed `crunk.design.toml`.** Reason: `crunk.toml` must mean one thing, and by principle 7 it is the host config of a standalone crunk repository. One name for two kinds of file would put authored config and design content back in one file in exactly the standalone case. The new name follows `*.screen.toml`: the suffix says the kind. Renames are free before v1.
- It stays one file and is not merged into the host config. It is edited by designers, as `design/model.grmb` is edited by modellers, and thirty tables of tokens in `frob.toml` would make that file worse for everyone else.
- A config table found in `crunk.design.toml`, or a design table found in the host config, is an unknown table and an error (principle 4). There is no second place either kind is read from.
- Cost, stated plainly: the crunk fixtures and the parity corpus under `tests/crunk-parity/` hold several hundred `crunk.toml` files. They are converted by a throwaway script in the same change (rename all; move `[lint]` out of the 71 that have one). Parity with the Python crunk is then judged on findings and exports, not on the config file's bytes.

What does not move at all: `changelog.d/` (one file per ticket cannot conflict, and it is the pattern the generated files copy at line level); ticket data on the ledger branch; model, pack and screen files, which are content; third-party tool files, which are not ours to rename.

### 4.7 Vetted dependencies: request in the config, approval in the lock

Owner decision, 2026-12-16. `grimble-vet.toml` is deleted.

```toml
# frob.toml
[vet]
request = [
  { name = "darling", version = "0.24.1", reason = "derive input parsing for the config-table macro" },
  { name = "globset", version = "0.4.21", reason = "path globs of [check] exclude" },
]
```

- **The request** is authored: `name`, `version` and a non-empty `reason`, one sorted line per dependency. It is a list of inline tables, not a table keyed by name, because two versions of one crate can both be direct dependencies and each needs its own line.
- **The approval** is a row of `[approvals]` in the lock, class `vet`, subject `vet:<name>@<version>`. It is written only by `grimble ack --vet [NAME@VERSION... | --all-pending]`, the same verb shape as `grimble ack --grants`. The verb refuses unless the caller is a human attester: an identity listed as a `human` principal at the base ref, present at a terminal (until slice 7 lands that list, an identity in `[evidence] attesters` at the base ref). An agent session gets `E-ATTEST-NOT-HUMAN`. Class `vet` is tier `human` by name, so a reviewer agent cannot satisfy it (independent-approval.md decision 3 allows a rule to say so).
- **VET001** fails, as an Error, in three cases: a direct dependency in the lockfile with no request (`not requested`); a request with no live approval for that exact name and version (`pending`); a request whose name and version are no longer in the lockfile (`stale request`, remedy: delete the line). The third keeps the list only as long as the dependency set; a list that only grows is the allowlist problem again.
- **A bump changes the key.** `darling@0.24.2` is a new subject: the old row does not match, the request is pending, and VET001 fails until a human acks the new version. Nothing carries over from the old version.
- **The fingerprint** is the digest of name, version and the lockfile's checksum for that package. Reason: the same name and version from another source (a git dependency, another registry) is a different artifact and must be pending. Editing only the `reason` does not change the fingerprint: a reworded reason is not a different dependency.
- A hand-added row is not live (its `approved_by` must be a human listed at the base ref, and under `require_signed` the introducing commit must be signed), and a row for a dependency that is gone is dropped by the next `ack --vet`.
- The registry facts under the state directory (`vet-meta.toml`, `advisory-db`) are unchanged: they are state, not authority.

### 4.8 The principal list: one authored list, anchored by an approval

There is one list of who may approve, for every product:

```toml
# frob.toml
[[approval.principal]]
id = "a"
class = "human"
email = "a@example.org"
keys = ["ssh-ed25519 AAAA.."]
```

- **It replaces `[evidence] attesters` and crunk's `[review] reviewers`.** Both are removed with no alias. Two lists that answer "who may approve" are one fact with two spellings (principle 7), and crunk's list had the weakest rule of the two: read from the work tree, and empty meant anyone. An empty or missing principal list means nobody may approve. The table name and fields are those of independent-approval.md 4, so that design adds its `reviewer` and `ci` classes to this table without a second rename.
- **It is a trust anchor, not a hand-trusted list**, by two mechanisms. It is read at the base ref (principle 3), so an edit has no effect on the change that carries it. And the edit lands only with an approval: a row of `[approvals]` with class `policy`, subject `principals`, and a fingerprint that is the digest of the sorted list, written only by `frob ack --principals` (standalone: the product's own `ack --principals`) run by a human whom the **base ref's** list already names. A list whose digest has no live `policy` row is an Error (id allocated by the ticket), so a list edited by hand, by an agent or by a merge cannot land.
- **Why the list is not stored in the lock.** A lock row is a pointer and never the authority (principle 2); a list of names in the lock would be the one generated row that grants something. People must also be able to read, in an ordinary diff, who is being given the power to approve, and that is what an authored file is for. Request in the config and approval in the lock is the same split as 4.7, so there is one pattern to learn and one writer to test.
- **Why it is not an `[[owner]]` table.** Owner tables say which crate owns a capability. Putting approvers there would make every ownership edit a policy edit, and every policy edit look like housekeeping.
- **First list.** In a repository whose base ref has no list, `frob init` writes the one human who runs it and that person's `ack --principals` row. That is the single-member override of independent-approval.md decision 2: named, marked in the row and counted in `status`. Once a second principal is listed, a list change needs a principal other than the one being added.
- `[review] require_signed` stays a crunk knob in the host config and reads its keys from this list.

## 5. No migration: one conversion, and an error for old files

There are no users, so nothing is migrated at run time.

- **No `migrate` verb**, in any product.
- **No reader for an old format.** The lock is version 3 and the baseline is version 2; a reader accepts exactly that number and nothing else. There is no code path from an older version to a newer one.
- **No alias and no fallback.** A removed key (`[packs] lock`, `[evidence] attesters`, `[review] reviewers`, `[lint]`) is an unknown key, which is already an error. No tool looks for a file under an old name.
- **No grace period.** The error below is on from the release that carries each slice.

### 5.1 The detector

`gob_config::layout::old_files(root)` is a pure function over a fixed table of names. It checks existence only and parses nothing: the root, each directory in `[workspace] members`, and the two old state directories. Config loading calls it first, so every verb that loads config fails with one error, `E-CONFIG-OLD-FILE`, exit 2, before any check runs. `--help` and `--version` load no config and still work.

The message lists every old file found, one per line, with what replaced it, and ends "delete it; its content now lives in the file named". It names no command, because there is none. A sibling that fails this way emits no parsable result, and that fails the gate (owner, 2026-12-16).

| Old file or directory | Replaced by |
|---|---|
| `grimble.toml` or `crunk.toml` beside the host config (also nested, under a member) | tables of the host config; the design tables in `crunk.design.toml` |
| `grimble.lock`, `crunk.lock` beside a `frob.lock` | `[grimble.*]`, `[crunk.*]` and `[approvals]` of the host lock |
| `grimble.packs.lock`, `frob.packs.lock` | `[pack.*]` of the host lock |
| `grimble.grants.toml` | `[approvals]` rows, class `grant` |
| `grimble-vet.toml` | `[vet] request` and `[approvals]` rows, class `vet` (4.7) |
| `owners.toml` | `[[owner]]` in the host config |
| `vmodel-baseline.toml` | `[grimble.VMOD0xx]` tables of the baseline; it never shipped |
| `.grimble/`, `.crunk/` in a repository whose host is another product | `.frob/grimble/`, `.frob/crunk/`; a silent miss would turn the VET rules off |

Old content under a name that is still valid needs no detector. A `frob.lock` or baseline with another `version`, a removed key, and a standalone `crunk.toml` that still holds design tables are each refused by the ordinary fail-closed readers (principle 4), with the usual message naming the version, key or table.

The table grows slice by slice: a name is added in the same commit that deletes the file from this repository, so the tree never fails its own detector.

### 5.2 Converting this repository

Each file is converted exactly once, in the slice that changes its reader, in one commit that holds the converted files and the deletions.

| File here | Conversion |
|---|---|
| `grimble.toml`, `owners.toml` | edited into `frob.toml` by hand; `config show --effective --product grimble` before and after must print the same values except for the shared keys deliberately made stricter |
| `frob.lock` (6248 lines) | re-encoded by a throwaway script that is not committed; who, when and reason are kept, so nothing is re-acked; `frob check` must report no symbol as changed since ack afterwards |
| `grimble.packs.lock` | deleted, then `grimble packs lock` writes `[pack.*]`; the digests are recomputed from the tree, so nothing is copied |
| `frob-baseline.toml` | tables moved to `[frob.<RULE>]` by the same kind of script; one full check adds the subject text; the key set per rule must be identical |
| `grimble-vet.toml` | the sixteen pins become sixteen requests, each with a reason written by a person; then the owner runs `grimble ack --vet --all-pending` once. That commit cannot land without the owner at a terminal, which is the point of the design |
| crunk fixtures and parity corpus | renamed and split by a throwaway script (4.6) |

Two consequences are accepted, not engineered away:

- **The lock and baseline conversion commits are landed by the owner by hand.** Land compares the baseline with the base tip, and at that one commit the base tip holds the old format, which the new reader refuses. A reader for the old format would exist only to serve that one land, so none is written.
- **A branch cut before a conversion fails with the error above until it merges the converted base.** If it changed an old file, git reports a modify/delete conflict; the remedy is to take the base's files and redo the ack or adopt.

## 6. Rule and document changes

| Rule or code | Change |
|---|---|
| CFG001 | names the host file; a table in the wrong file is an unknown table |
| new, id allocated by the ticket | the principal list's digest has no live `policy` approval (4.8) |
| BASE001, BASE002 | table path is `[<product>.<RULE>]`; they compare key sets per rule |
| CAP005 | the ledger is `[approvals]`; "ledger removed" becomes "a lock that history shows and is gone" (independent-approval.md 6.4) |
| PACK001 | anchors at the host lock; `[packs] lock` removed |
| SYS006 to SYS008, HUMAN001, HUMAN002 | read `[grimble.*]`, `[crunk.*]` and `[approvals]` of the host lock |
| VMOD001, VMOD004, VMOD013, VMOD014, VMOD018 | baselined through the one store (section 7, item a) |
| MDL012 | fires on an authored `status implemented` (section 7, item d) |
| VET001 | three cases: not requested, pending, stale request (4.7); the allowlist file is gone |
| HUMAN001, `require_signed` | the reviewer is a `human` principal of the one list; an empty list means nobody, not anybody |
| `frob-check/src/scope.rs` `BOOKKEEPING_LOCKS`, `grimble-bind/src/frob_owned.rs`, the sibling invalidation list in `frob-check/src/sibling/mod.rs` | name the new files; key the sibling cache by table digest |

Documents: architecture.md 1.3 and 1.6 (the storage and config tables, and the three stale rows of 2.4); rules.md 6 and 6.1.2; packs-and-plugins.md 12.4; security.md 2.2 and 2.3; code-model.md (the lock); independent-approval.md 6.1 and 10 (its aliases and old-file readers are dropped); crunk.md 4.1 (the review lock, the reviewer list, the spec file's name and tables); charter.md 4.2.3.1 (vet inputs and VET001); vmodel-v2.md 3.3, 3.4 and 12; reach-rules.md 8; frob/migration.md (one line: this layout change has no migration); the quickstart, grimble and less-common-verbs guides; the generated config reference. Each slice edits the pages it makes untrue.

## 7. Decisions on the open vmodel v2 and reach-rules items

Settled here so they have one home. Items b and c were decided by the owner; a, d and e are coordinator decisions the owner may overturn.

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

Ten slices, down from thirteen that each carried a piece of a migrate verb. A slice ships alone, converts this repository's files for the readers it changes, adds the names it retires to the detector, and edits the documents it makes untrue. Order is by risk, lowest first. No slice has a migration test, because there is no migration; each keeps the tests of the behaviour that remains.

| # | Slice | Tests |
|---|---|---|
| 1 | **Docs truth.** Remove the three stale rows of architecture.md 1.3 and the stale `frob.toml` comment | none (docs only); built (~RTVTDFS) |
| 2 | **Layout detector.** A pure `gob_config::layout::old_files(root)` and the host rule; config loading calls it and fails with `E-CONFIG-OLD-FILE`. It ships with the names no code reads today; later slices add theirs | `layout_host_is_frob_when_frob_toml_exists`, `layout_standalone_grimble_is_host`, `layout_lists_every_old_file`, `layout_clean_tree_is_empty`, `old_file_is_an_error_naming_it`, `help_and_version_ignore_old_files` |
| 3 | **One config file.** grimble reads the host config; shared tables once; `[check.<product>]`; `owners.toml` becomes `[[owner]]` | `grimble_reads_its_tables_from_frob_toml`, `second_config_file_is_an_error`, `check_product_table_overrides_and_appends`, `table_names_are_unique_across_products`, `sibling_cache_key_ignores_unrelated_tables`, `unknown_table_is_an_error`, `find_reads_owner_tables_from_config` |
| 4 | **Baseline version 2 (built).** Product tables, subject text, `baseline` verbs in grimble and crunk | `baseline_other_version_is_an_error`, `writer_keeps_other_products_bytes`, `subject_text_is_ignored_when_matching`, `table_of_unknown_rule_is_an_error`, `base001_growth_still_fails` |
| 5 | **One lock, version 3.** One line per entry; `[frob.*]`, `[grimble.*]`, `[crunk.*]`, `[pack.*]` and grant rows in `[approvals]`; `[packs] lock` removed; `merge=union`; `doctor --fix` repair | `lock_v3_save_is_byte_stable`, `lock_other_version_is_an_error`, `union_of_two_ack_branches_parses`, `duplicate_key_is_a_hard_error`, `repair_keeps_the_entry_matching_the_tree`, `conflict_markers_are_never_empty`, `grimble_ack_rewrites_only_its_sections`, `sys007_reads_host_lock`, `packs_update_rewrites_only_pack_sections`, `trust_from_reads_pack_sections_at_ref`, `cap005_pending_when_no_rows`, `hand_added_row_is_not_live`, `standalone_grimble_lock_keeps_its_name` |
| 6 | **Vet requests and approvals** (4.7). `[vet] request`; `grimble ack --vet`; VET001's three cases | `vet001_unrequested_dependency_fails`, `vet001_request_without_approval_is_pending`, `bumped_version_is_pending`, `changed_checksum_is_pending`, `stale_request_fails`, `ack_vet_refuses_an_agent_session`, `ack_vet_refuses_a_non_principal`, `hand_added_vet_row_is_not_live` |
| 7 | **crunk folds in** (4.6, 4.8). Tool tables to the host config; spec renamed `crunk.design.toml`; `[[approval.principal]]` replaces `[evidence] attesters` and `[review] reviewers`; the `policy` anchor row | `crunk_reads_rules_packs_review_from_host_config`, `config_table_in_design_spec_is_an_error`, `standalone_crunk_needs_no_config_file`, `human001_reads_host_lock`, `empty_principal_list_means_nobody`, `principals_read_from_base_ref`, `principal_edit_without_policy_row_fails`, `policy_row_by_newly_added_principal_is_not_live` |
| 8 | **vmodel on the store.** VMOD fingerprint subjects; `[vmodel.release]` | `vmod004_key_is_rule_node_selector`, `new_stale_sorry_on_listed_node_is_new`, `unknown_tier_is_an_error`, `unknown_milestone_is_an_error`, `node_without_tier_is_in_every_scope`, `status_implemented_reads_accepted_with_mdl012` |
| 9 | **Run records.** Import of JSON-lines and JUnit; `verified`; `--results` at release | `import_stamps_commit_and_digest_itself`, `input_commit_field_is_ignored`, `local_record_never_satisfies_release`, `record_for_other_digest_is_ignored`, `dirty_tree_records_nothing`, `junit_and_jsonl_give_equal_records` |
| 10 | **One state directory.** | `state_lives_under_dot_frob`, `old_state_dir_is_an_error`, `tracked_state_guard_names_one_directory` |

What changed from the first plan. Slice 2 stays, and now carries the error itself, not a `doctor` report with the refusal deferred. The four lock slices (frob rows, the two product locks, the pack locks, the grants ledger) are one: with no re-encoder and no "two differing files stop the migration" logic, what is left is one writer with sections. The "small folds" slice is gone: `owners.toml` is in slice 3 and `ecosystem.toml` does not move. Slice 6 no longer waits on an open question. Slice 7 is new (the owner's answer 3).

Dropped with the migrate verb: every `migrate_*` test, the `*_refuses_with_migrate_hint` and `*_stops_migration` tests, `lock_v2_to_v3_keeps_every_row`, `lock_v2_refuses_outside_migrate`, `grants_rows_migrate_as_human_claimed`, `cap005_removed_is_silent_after_migration`, `base001_sees_no_growth_across_migration` and `allowlist_file_refuses_after_migration`. The conversions of 5.2 are checked once, by the comparison named beside each, not by a test that would outlive them.

## 9. Decisions

### 9.1 Answered by the owner, 2026-12-16

1. **One config file for frob and grimble: yes.** `frob.toml` here grows from 259 to about 650 lines (about 700 with the owner tables), and a frob repository no longer hands grimble a file of its own.
2. **The vet allowlist: request in `frob.toml`, approval in `frob.lock` `[approvals]`,** written only by the ack verb with a human attester. A request with no approval for that exact name and version is pending and fails VET001; a bump changes the key. Design in 4.7.
3. **crunk folds into `frob.toml` and `frob.lock`:** its `[rules]`, `[packs]` and `[review]`, and its lock. The design spec is kept as a file only because it is not config (4.6); the reviewer list is an anchored principal list, not a hand-trusted one (4.8).
4. **No users, so no compatibility machinery.** No `migrate` verb, no grace period, no reader for an old version, no old-name fallback. Old files are removed, this repository is converted once, and an old file that is present is a plain error naming it (section 5).

### 9.2 Small items settled here

Each is settled by this page with its reason; none is left open.

| Item | Settled as | Reason |
|---|---|---|
| name of the crunk design spec | `crunk.design.toml` | `crunk.toml` must mean only "host config of a standalone crunk repository" (4.6) |
| crunk `[lint]` | config: severities to `[rules.<ID>] severity`, tolerances to `[crunk]` | the owner named `[rules]`, `[packs]`, `[review]`; `[lint]` holds severities, which already have one spelling, so leaving it would keep a second |
| crunk `[packs]` switches | ids in the shared `[packs] enabled` | a boolean per pack is a second way to enable one |
| where the reviewer list lives | `[[approval.principal]]` in the host config, anchored by a `policy` row in the lock | 4.8: a lock row must stay a pointer; the list must be readable in a diff; same split as vet |
| `[evidence] attesters` | removed; attesters are `human` principals | one list of who may approve; no alias because there are no users |
| shape of `[vet] request` | sorted list of inline tables | two versions of one crate need two lines; one line per entry merges cleanly |
| what the vet fingerprint covers | name, version, lockfile checksum; not the reason | another source is another artifact; a reworded reason is not |
| a request for a dependency that is gone | VET001 Error, remedy "delete the line" | unknown fails closed, and the list must not outgrow the dependency set |
| who may write a `vet` row | a `human` principal at a terminal; never a reviewer agent | the owner's answer says a human attester; the class names the tier |
| the verb that writes vet rows | `grimble ack --vet` | grimble owns the VET rules; same shape as `grimble ack --grants` |
| the error for an old file | one code, `E-CONFIG-OLD-FILE`, exit 2, from config loading | one cheap check in one place; a second config file and an old file are the same mistake to the reader |
| what the detector inspects | names only, never content | old content under a valid name is already refused by version and unknown-key checks; a second parser would be compatibility code |
| how the detector is turned on | a name is added in the commit that deletes the file here | the tree never fails its own detector, and no flag or staged switch is needed |
| how this repository is converted | by hand or by a throwaway script that is not committed | a committed converter is a migrate verb under another name |
| the land of the lock and baseline conversion commits | by the owner, by hand | the only alternative is an old-format reader that serves one commit |
| conflicting shared keys in the two config files here | the stricter value | a conversion must not loosen a gate; five `[compute]` knobs become `required` |
| `ecosystem.toml` | stays at the root | it is this repository's own tooling, no user has it, and moving it is churn with no reader who benefits |
| host when several products are present | first of frob, grimble, crunk | one deterministic rule; any other product's config file beside the host's is an error |
| standalone crunk with no knobs set | no config file needed | the spec file identifies the host; an empty file to satisfy a rule is noise |
| `version` fields in the lock and baseline | kept, checked for equality | the cheapest fail-closed check when a format changes again; not a reader for the old one |

## 10. Trade-offs considered

- **One generated file (lock and baseline together).** Two files in all. Rejected: the lock is regenerated and never hand-edited, while a baseline line may be deleted by a person; BASE001 is simplest as a comparison of one file with the base tip; and a reviewer should see "the debt list changed" apart from five hundred digest lines.
- **A directory of small files** (one per rule or per symbol, as `changelog.d` does). No conflicts at all, but thousands of files, and the owner's complaint is the file count.
- **Keep one lock per product.** Less to convert, but approvals are one row kind for three products and would stay spread over three files, and the pack lock would remain a fourth.
- **Readable baseline keys instead of fingerprints.** Would need a second key scheme beside `Finding::fingerprint`; the subject text after the key gives the review value without it.
- **A custom git merge driver.** Exact, but it needs per-clone git config that a fresh clone does not have. `merge=union` is built in, and every wrong result it can produce is a loud failure (4.4).
- **A `migrate layout` verb, staged refusal and old-format readers** (the first draft of this page). Rejected by the owner: there are no users to migrate. It would have been a verb, an error code with exemptions, three format converters and about fifteen tests, all dead after one run on one repository.
- **Reading old layouts for one release.** Rejected for the same reason, and because two readers double the test surface and the quiet fallback is where a gate weakens without anyone seeing.
- **The vet allowlist entirely in the lock.** No authored request at all: `ack --vet` would both name the dependency and approve it. Rejected by the owner's answer: the reason a dependency is wanted is intent, written and reviewed like code, and it must exist before anyone is asked to approve.
- **The principal list as rows in the lock.** Rejected in 4.8: it would be the one lock row that is itself the authority.
- **Leaving the crunk spec named `crunk.toml`.** No fixture renames. Rejected: the same name would be a design spec in a frob repository and a host config in a standalone one.
