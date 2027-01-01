# Drift lock v2: one lock model for every doc, code and generated link

> **Status:** draft | **Owner:** gob | **Decisions:** DL4 choices recorded (section 8, D1 to D9) | **Audience:** contributor | **Implementation:** DL2 and DL3 built as the cheapest cut (`frob stale`, tutorial topic pins as `frob.lock` rows at tier `self`, DRIFT005); DL1 config half built (`[drift.<class>]` tables, validated, unread); DL4 built 2026-12-18 and DRIFT006 built 2026-12-18 (ticket 01MA5F9DRZ7WHKT0JGXXT3AYNF; judged only for classes with a `[drift.<class>]` table, `warn` and a row younger than `error_after` report as `unresolved`, an unresolvable base floors `tutorial` at `review`) (reviewer fields on lock rows, `frob ack --reviewer-agent --reviewed-digest --base-ref`, base-ref tier floor); DL6 built in part (ticket 01MA2Z3E50NFKXH6Y9Q6P66K5V): `frob ack --ticket ID`, DRIFT007 and `frob ack --revoke KEY` (a revoked-row field, not a link row); batch `ack --class C --reviewed-set D` built 2026-12-23 (one commit; every row records a `batch` id, the first 16 characters of D; ticket 01MAHCT7DW41TZ6TQED734A3N3); DL7 built in part 2026-12-23 (ticket 01MA2Z3F7WRWH2M1699JHKQCT0): DRIFT008 and GEN001 (embedded mirrors), see 3.5; DL1 lock `[link]` section and DL5 planned

One purpose: audit every way this repository stops a page, a generated file or a digest from drifting away from what it describes, and replace the many mechanisms with one lock model that rides `frob ack`, the `[approvals]` ledger and independent approval. Written 2026-12-17 against `origin/dev-next` (`d8de2fee3a`), docs only; nothing was built or run for it. Vocabulary: IA = [grimble/independent-approval.md](../grimble/independent-approval.md), EF = [grimble/evidence-foundations.md](../grimble/evidence-foundations.md), CC = [config-consolidation.md](config-consolidation.md) 4.2, TUT = [tutorial.md](tutorial.md) 4a, DOCS = [documentation.md](documentation.md) 8 and 10.

## 1. Inventory and findings

| # | Mechanism (where) | What it hashes | Who refreshes, how | Failure message | Weak points |
|---|---|---|---|---|---|
| 1 | `frob:doc path#slug` on a symbol plus `[[symbol]]` rows in `frob.lock` (`frob-ack`, `gob-lock`; DRIFT001 to 004) | five facets of the symbol (sig, body, doc, attr, contract) and the digest of the named markdown heading section | `frob ack SYMREF\|PATH [--all] --reason TEXT`; anyone, including the author; commits `frob.lock` | DRIFT001 names the facet; remedy text names `frob ack <symref> --reason` | already semantic (symbol and heading, not file). But: no reviewer, no independence, no reviewed digest, no diff shown, free-text reason, no age or severity, no revoke, no ticket link, 11 lines per row (CC 4.2 fixes the format only) |
| 2 | flow rows `[[flow]]` (grimble SYS006 to SYS008) | flow facets | `grimble ack` | rule finding | same as 1; a second verb for the same act |
| 3 | grants and approvals: `grimble.grants.toml`, `[approvals]` (CC 4.2) (`gob-lock/approval.rs`, `grimble ack --grants`) | fingerprint of the grant or accept | `--reviewer-agent NAME --reviewed-digest D` (shipped 2026-12-17) or a human | CAP005 | the only lock with reviewer identity, digest read and independence; symbol acks, `frob approve`/`accept` and crunk are not on that path yet (IA header) |
| 4 | generated docs: `cargo dev gen <kind>`, `gen --check`, GEN001 (`gob-dev/files.rs`, `genrun.rs`; kinds rules, cli, config, schemas, docs-index, decisions, crate map, ...) | whole-file byte compare against a regeneration | rerun the generator; nobody acks | `GEN001: path: problem`, then `N of M files stale; run cargo dev gen all` | correct for a pure function of sources (nothing to review). Whole-file granularity is fine here, since the generator rewrites whole files. No age, and `--check` is a separate CI stage from `frob check` |
| 5 | embedded mirrors: `cargo dev gen embedded`, per-crate `crates/<c>/embedded/...` (`gob-dev/embedded.rs`) | byte copy of the repo file | generator | GEN001 | same as 4; a mirror of an authored page is a derived copy, correctly unacked |
| 6 | rule pages (`docs/reference/rules`, `crates/*/embedded/docs/reference/rules`) | generated from rule declarations plus the authored `*.md` beside the rule | generator | GEN001 | the authored half (`src/rules/*.md`) is not tied to the rule's code: editing a rule's behaviour without its page fails nothing |
| 7 | tutorial `docs/tutorial/MANIFEST.toml` (`gob-cli/tutorial.rs`): per topic sha256, a set digest | authored topic prose | **the generator rewrites it** (`cargo dev gen embedded`); GEN001 only proves it was rerun | GEN001 | its own header calls the digest "the review point" yet no one reviews: the author who edits a topic regenerates the digest, so the lock confirms nothing. It is an authored-content pin dressed as a generated file |
| 8 | tutorial lock d, touch-a-word rule (TUT 4a, slice T12) | the definition of a keyword, command or rule named in a topic's `uses:` | `frob ack` per TUT | not built | the only tutorial lock that uses ack; designed as a special case with its own anchors |
| 9 | AFFECT (`frob graph list`, graph+diff) | none; per change: a dependent doc or symbol was not touched | edit the dependent, or ack | finding | stateless, so an ack of "I looked" is not recorded for the next change |
| 10 | DOC002/006/007, `docs/MOVED.toml`, `frob:defer DOC007 because= ticket=` | link and citation resolution; no digest | edit, or the defer comment | finding with nearest slug | `frob:defer` is a second, unreviewed escape with its own spelling (the reason is free text; whether the ticket is checked was not traced) |
| 11 | change-bound rules: REL003 (fragment), DEC004 (ADR), TICK006 (`ticket.md` cache) | none; presence in the change | add the file | finding | fine as stateless presence checks; not locks |
| 12 | baselines `frob-baseline.toml` (BASE001/002), pack pins `grimble.packs.lock` (PACK001), `lock version/digest_scheme` (DRIFT004) | finding fingerprints, pack tree and item digests, scheme number | verbs only | rule finding | CC folds the files; they are approvals of a different class and get no unified staleness view |

Cross-cutting findings:

- **F1. Two refresh doors for one idea.** Authored-to-authored and authored-to-code links refresh by `frob ack` (a judgement); generated files refresh by rerunning a generator (no judgement). That split is right for a pure function of sources and wrong for a digest of authored prose (row 7).
- **F2. Ack is weaker than approval.** `[[symbol]]` rows record `acked_by` (a git identity) and a free-text reason. Grants record reviewer principal, assurance and the reviewed digest. IA already lists class `symbol` (5.2, 6.2); the code does not use it yet.
- **F3. No single answer to "what is stale and what do I run".** The stale set is spread over `frob check` (DRIFT), `cargo dev gen --check` (GEN001), the tutorial test, and nothing prints the ack command with the right arguments or the diff to read.
- **F4. Staleness has no age and no severity ladder.** A page stale for a day and one stale for a quarter print the same Error.
- **F5. Anchors are inconsistent in grain.** Symbol and heading anchors are fine-grained; tutorial pins are per topic file; mirrors per file; the `uses:` plan (row 8) is the first name-level anchor and has no shared anchor grammar.
- **F6. No revoke, no ticket link, no batching for non-grant locks.** Revocation exists in IA 6.4 for approvals only; a ledger ticket cannot be attached to an ack; a hundred rows cost a hundred commands (`--all` is all-or-nothing).
- **F7. Local and CI differ.** GEN001 runs as a repo-local tool stage with its own timing; DRIFT rules run inside `frob check`. The same drift can pass one and fail the other.

## 2. Verdict: archaic or not

The core is not archaic: content digests with an explicit ack, in git, that fail closed are the right foundation, and DRIFT001's symbol-plus-heading anchor is already semantic. What is archaic is the edges: generated artefacts whose digests cover authored content have no ack (F1), ack has no reviewer (F2), and nothing lists staleness (F3). V2 does not replace the mechanism; it removes the second door and widens the one that exists.

## 3. The lock model

**One row kind: a link.** A link joins one or more **anchors** on a `from` side to anchors on a `to` side with a recorded state. Everything in section 1 rows 1 to 3, 7 to 9 and 12 becomes a link of some class; rows 4 to 6 stay derived (section 3.2); rows 10 and 11 stay stateless.

### 3.1 Anchors (one grammar)

| Anchor | Names | Digest is of |
|---|---|---|
| `sym:PATH::NAME` | a symbol (today's symref) | the facet set (sig, body, doc, attr, contract), per facet |
| `doc:PATH#SLUG` | a heading section | the section text, normalized |
| `name:cmd:frob ack`, `name:flag:frob ack --reason`, `name:rule:SYS013`, `name:kw:grimble:node` | a registry entry | the definition from the registry (command declaration, flag, rule declaration, keyword-table entry), not the file it sits in |
| `file:PATH` | a whole authored file | the bytes |
| `set:ID` | an enumerated set (all topics of a product) | digest of the sorted member digests |

Rule: the finest anchor that exists is the one used, so an unrelated edit in the same file or the same page does not stale the link. A page that cites a flag is bound to that flag's definition, not to the crate's source file.

### 3.2 Derived versus authored (the line that fixes F1)

- **Derived artefact**: a pure function of sources (generated reference, rule index, mirror copy, docs index). It carries no lock row. Its gate is regeneration equality (GEN001). Nothing to review, so nothing to ack.
- **Authored artefact**: prose or code a person wrote. Any digest of it that a reviewer should see is a lock row, written only by the ack verb. `MANIFEST.toml`'s per-topic and set sha256 are digests of authored prose, so they leave the generator: the manifest keeps only derived fields (`tokens`, computed `status`, `uses`), and the digests become link rows `doc:docs/tutorial/<product>/<topic>.md` in `frob.lock`. Editing a topic then makes a stale row that the author cannot clear alone (class tier, 3.4). `tutorial --json` still prints the set digest, computed from the embedded copy.
- A generated file may still depend on an authored file: then the authored file is the lock row and the generated copy is checked by GEN001 as before.

### 3.3 File format (in `frob.lock`, CC 4.2)

```toml
[link]
"drift:sym:crates/frob/src/x.rs::f|doc:docs/guide.md#greeting" = { class = "doc-code", sig = "..", body = "..", to = "..", by = "agent:rev-a", at = "2026-12-17T10:00:00Z", commit = "d8de2fee3a", ticket = "01M..", reason = "..", reviewed = "..", batch = ".." }
"drift:set:tutorial:frob" = { class = "tutorial", set = "..", members = 3, by = "human:lognd", at = "..", commit = "..", reason = ".." }
```

- The key is the sorted anchor list, so a link is created by the first ack and found again without a second index.
- Approvals stay in `[approvals]` with `class = "drift"` and `subject = "drift:<key>"` where the class tier is above `self` (3.4); the `[link]` row then holds only the digests and `at`/`commit`, and the approval row holds who. At tier `self` the row carries `by`, as `acked_by` does today. One reader answers "is it live" (IA 6.2): digests equal the current ones, approval meets the tier, author differs from approver when the tier needs it, no later revocation.
- `commit` is the git commit the digests were taken at. It is what makes "show the diff the ack must read" exact (4.2) and what dates staleness (3.5).
- No old-format reader (CC: version 3 is read, nothing else). The migration of today's `[[symbol]]` rows is the lock conversion CC already schedules; DL1 adds the `[link]` section to that same conversion.

### 3.4 Class, tier and severity (config)

`frob.toml` gets one table; classes are a closed set, unknown class is an error. Built (DL1 config half, `gob-config` `drift.rs`): the table keys are snake_case because config table names are (`[drift.doc_code]`, `[drift.doc_doc]`, `[drift.tutorial]`, `[drift.generated_pin]`); lock rows and `--class` keep the hyphenated class names. Validation fails closed: unknown class (with the nearest name), tier or key; ages are `<n>h|d|w`, positive, and `warn_after` must be shorter than `error_after`; tier `none` is refused on authored classes (lowest is `self`) and is the only tier of `generated_pin`, which takes no severity or ages. Defaults: `doc_code` and `doc_doc` at `self`, `tutorial` at `review`, severity `error`, no ages. `frob ack` reads the tiers (DL4, section 8 D1).

```toml
[drift.doc-code]  tier = "self"    severity = "error"
[drift.doc-doc]   tier = "self"    severity = "error"
[drift.tutorial]  tier = "review"  severity = "error"   # owner decision O1
[drift.generated-pin] tier = "none"                   # derived: GEN001 only
```

`tier` uses IA 4: `self` (any principal that is not forbidden, with a reason), `review` (an independent human or listed reviewer agent, not an author of the change), `dual`. The reviewer path of `grimble ack --grants` (`--reviewer-agent NAME --reviewed-digest D`, listed in `[evidence] reviewer_agents`) is reused unchanged for every class at tier `review` or above.

### 3.5 Severity and age

A stale link has an age: now minus the commit date of the oldest change to a side since `commit`. Config: `warn_after = "3d"`, `error_after = "14d"` per class (default none: Error from day one, today's behaviour). Age is only displayed and escalates severity; it never makes a stale link pass. Local and CI use the same table (F7).

**Built (DL7, DRIFT008, 2026-12-23).** DRIFT008 sits beside DRIFT001 and the age handling of DRIFT006, which are unchanged. Decisions: (1) it judges the stale rows `frob stale` lists (a `frob:doc` binding or tutorial topic whose row no longer matches) of a class that has a `[drift.<class>]` table, and nothing else; (2) age is now minus the row's `acked_at` (the commit date is still deferred), compared in seconds so `12h` works; (3) at or past `error_after` it is an Error, at or past only `warn_after` it is `unresolved` (the rule system has no warning level), and a class with `severity = "warn"` never exceeds `unresolved`; (4) the ladder is the shorter of the working tree's and the base ref's, as DRIFT006 reads it; (5) a row with an unreadable `acked_at`, or a missing row (no age), is not judged by DRIFT008. `frob stale` and `--json` print the rung DRIFT008 gives a row (`error` or `unresolved`; `age::standing` is the one function both read), and the rule's own severity (`error`) for a row below the first rung or of a class with no ladder. Deferred: the generators other than mirrors in `frob check`.

**Built (DL7, GEN001, 2026-12-23).** The design says "the cheap GEN001 comparisons" without naming them; the simplest reading is the one that needs no generator: GEN001 in `frob check` compares each file under `crates/<crate>/embedded/` byte for byte with the repository file its path names (a mirror is a pure copy), an Error naming `cargo dev gen embedded`; a mirror with no source is not judged, and the marker, link, orphan and regeneration comparisons stay in `cargo dev gen --check`, which remains the full gate. The rule sits in `frob-ack` beside DRIFT008 and its result is part of the repo-rule cache key.

## 4. Verbs

All verbs are product-prefixed as today (`frob`, `grimble`, `crunk`); `grimble ack` and `crunk ack` become the same code path.

### 4.1 `frob stale [--class C] [--json] [--since D]`

The one answer to F3. Reads the lock, the working tree and the generators; lists every stale link and every stale derived file, sorted by age:

```
STALE  doc-code   sym:crates/frob/src/x.rs::f -> doc:docs/guide.md#greeting   3d  (body changed in abc1234)
  fix: frob ack crates/frob/src/x.rs::f --reason "..."          diff: frob stale --diff <id>
STALE  tutorial   doc:docs/tutorial/frob/first.md                  1d  (class tier: review)
  fix: frob ack doc:docs/tutorial/frob/first.md --reviewer-agent NAME --reviewed-digest 9f3a..
DERIVED crates/frob/embedded/docs/reference/rules/DRIFT001.md      (regenerate)
  fix: cargo dev gen rules
```

JSON carries `{id, class, kind, stale_facets, side, age_days, severity, ack_command, regen_command, ticket}` (`frob.stale/1`, listed in `--schema`). `frob explain DRIFT001` stays the rule page. Exit 1 when any Error is stale. DRIFT findings and `frob stale` read the same function; there is no second implementation.

### 4.2 `frob stale --diff ID` and the review packet

Prints, for each side, the git diff of the anchor's text from the row's `commit` to the working tree (symbol facets show old and new values, IA 5.1), then the packet digest. That packet digest is what `--reviewed-digest` must equal, so a reviewer agent that did not read the diff cannot produce the digest (IA 5.3). `frob ack` of a stale row without `--diff`-visible reading is still allowed at tier `self` (a person pressing the button); at `review` the digest is required.

### 4.3 `frob ack ANCHOR... [--class C] [--reason T] [--ticket ID] [--batch] [--reviewed-set D]`

- Any anchor of 3.1 is accepted; a path still means "every symbol in the file" for compatibility with today's usage.
- `--reason` is required when the class says so (default: required at every tier); the stock reasons rejected by IA 3 are rejected here.
- `--ticket` stores the ledger ticket id; `frob check` verifies the ticket exists and, for a `review` class, is not closed (rule DRIFT007).
- **Batch** (built; `--batch` is implied by `--reviewed-set` and not a flag): `frob ack --class tutorial --reviewed-set D` acks every stale link of the class in one commit with one `batch` id; `D` is the digest of the sorted `(id, current digest)` list printed by `frob stale --json` as `data.set_digests.<class>` (blake3 over the sorted `(id, current facet digests)` lines of that class), so the set acked is the set read. `--all` is kept only at tier `self`.
- `--dry-run` and the commit-on-current-branch behaviour are unchanged.

### 4.4 `frob ack --revoke ID --reason T`

Appends a `revoked` row (IA 6.4). A revoked link is stale (DRIFT005 variant `revoked`), and can only be re-acked at one tier higher.

### 4.5 `frob check` and the CI gate

`frob check` runs DRIFT001 to DRIFT007 and the GEN001 comparison for every generated kind that can be checked offline in under the budget; the repo-local `cargo dev gen --check` stage stays as the full gate. `frob check` and CI use the same code (DOCS 8: "local and CI agree"); the only local-only convenience is that `frob stale` and the check hint print the fix command.

## 5. Rules and ids (proposed; ids are free in the DRIFT family today)

| Id | Fires when | Default |
|---|---|---|
| DRIFT001 | a link's digest no longer matches (facet and side named); widened from symbol-doc to every class | error |
| DRIFT002 | an anchor does not resolve (file, heading, symbol, registry name) | error |
| DRIFT003 | lock holds an older contract and no link binds it | error (unchanged) |
| DRIFT004 | lock version or digest scheme differs | error (unchanged) |
| DRIFT005 | a declared link has no row (new topic, new binding) or its row is revoked | error |
| DRIFT006 | a row's approval does not meet its class tier (self-approval where `review` is required, unknown reviewer, digest unread) | error |
| DRIFT007 | the ticket on a row does not exist, or is closed under a `review` class | warn then error |
| DRIFT008 | age past `warn_after` or `error_after` | per config |
| GEN001 | derived file differs from regeneration (unchanged; now also listed by `frob stale`) | error |

TUT lock c and lock d collapse into DRIFT005 and DRIFT001 on class `tutorial`; T12 stops being a special rule and becomes "register the `name:` anchors". The `docs/MOVED.toml` remap (`frob doc remap`) keeps working for `doc:` anchors.

## 6. Slices

| Slice | Content | Points | Needs |
|---|---|---|---|
| DL1 | Anchor grammar and `[link]` section in the lock reader and writer (`gob-lock`); symbol-doc rows re-keyed as links; conversion joins the CC lock conversion | 5 | CC lock slice |
| DL2 (built) | `frob stale` (text, `--json`, `--diff`, fix commands) over existing DRIFT and GEN001 results; no model change | 3 | none (can run first) |
| DL3 (built, cut form) | Tutorial pins: split `MANIFEST.toml` into derived fields and link rows `doc:` / `set:` for topics; `tutorial` class; DRIFT005 for a topic with no row; manifest test still recomputes `tokens`/`status` | 3 | DL1 |
| DL4 | Class tier and reviewer path for links: `[drift.<class>]`, `--reviewer-agent --reviewed-digest` on `frob ack`, DRIFT006; the packet digest | 5 | DL1, IA reviewer path |
| DL5 | `name:` anchors for commands, flags, rules, keywords (registry digests); T12 lands as bindings, not as a rule | 5 | DL1, T3 `uses:` |
| DL6 | Batch ack with `--reviewed-set`, `--ticket` and DRIFT007, `--revoke` | 3 | DL4 |
| DL7 (DRIFT008 built, GEN001 embed deferred) | Age and severity ladder (DRIFT008); `frob check` embeds the cheap GEN001 comparisons | 3 | DL2 |

Total 27. **DL1 config half built 2026-12-18** (ticket 01MA5ASDW5WPBAA7DB6J851AJM): `[drift.<class>]` parse and validation, schema and reference docs; `FrobConfig.drift` carries it. Skipped: the `[link]` lock section and symbol-row re-keying (they need the CC lock conversion, which is not built; the lock is still version 2), any `frob check` rule or reader of the tiers (DRIFT006 to DRIFT008, DL4/DL6/DL7), ack-row changes, and protecting `frob.toml` itself from an in-branch tier downgrade (the base-ref read other tables use is DL4's job). **Built 2026-12-17: DL2 + DL3 (6 points), cut form.** The cut form keeps the existing `[[symbol]]` row shape keyed on the topic file anchor (`docs/tutorial/<product>/<id>.md`) at tier `self`, not the new `[link]` section (DL1). `frob stale` lists stale symbol-doc rows and tutorial pins with the `frob ack` command and `--diff ID`; DRIFT005 fires for a topic with no row and DRIFT001 for an edited one. `MANIFEST.toml` now holds only derived fields (`tokens`, `status`), no digest. Deferred: the per-product set digest row (it stays derived in `tutorial --json`), `--since`, age from the commit rather than `acked_at`, GEN001-derived files in `frob stale`, and DRIFT006 to DRIFT008 (later built, see above). Flagging a row whose topic file was deleted is built as DRIFT009 (ticket 01MB7BF4K8B8HRBJDF602HRAK1; error, any markdown-keyed row whose file is gone, `unresolved` when the file cannot be examined). **Original cheapest cut: DL2 + DL3 (6 points).** DL2 is read-only and shows the stale set today. DL3 alone satisfies the owner requirement that the tutorial drift lock is the same mechanism as `frob ack`; for it the row can be the existing symbol-row shape keyed on the file anchor, with no reviewer logic (tier `self`). DL1 follows; DL4 turns on independence.

## 7. Drift-lock test bank (every implementer must pass)

Positive:

1. Ack then check: `frob ack doc:P#S` records a link; `frob check` is clean; `frob stale` prints nothing.
2. Unrelated edit: editing another heading of the same page, or another symbol in the same file, leaves the link live (granularity).
3. Each facet: change only sig, only body, only doc, only attr, only contract, only the page section: DRIFT001 names exactly that facet and the side.
4. `name:flag:frob ack --reason` bound to a topic: renaming the flag fires DRIFT001 on the topic; editing an unrelated flag does not.
5. Tutorial: edit one topic; `cargo dev gen embedded` rewrites the derived manifest fields but not the digest; `frob check` fires DRIFT001 class `tutorial`; `frob ack doc:docs/tutorial/frob/first.md --reason R` clears it; a new topic without a row fires DRIFT005.
6. Derived path: hand-edit `crates/frob/embedded/docs/reference/rules/DRIFT001.md`; GEN001 fires; `cargo dev gen rules` clears it; no ack is requested and no lock row is written.
7. `frob stale` lists a stale link, a stale derived file and a missing row with the exact fix command for each; running the printed command clears it.
8. `frob stale --diff ID` output is the diff from the row's `commit` to the tree; its digest equals the value `--reviewed-digest` demands.
9. Tier `review`: `--reviewer-agent NAME --reviewed-digest D` with NAME in `[evidence] reviewer_agents`, not an author of the change, correct D: the row is live and records `agent:NAME`, D, reason and ticket.
10. Batch: stale set of N rows, `--batch --reviewed-set D` acks all N in one commit with one `batch` id; each row independently stales later.
11. Revoke: after `--revoke`, the link is DRIFT005 (revoked); re-ack at the same tier is refused, at one tier higher it passes.
12. Age: `warn_after = 3d` makes a 4-day-old stale link a warn finding `age`; the finding disappears only by ack, never by waiting.

Negative (each must fail with a message naming the fix):

13. Self-approval at tier `review`: the commit's author acks it, by human git identity or a listed agent that authored the change: DRIFT006, no row written.
14. Wrong or absent `--reviewed-digest`, or one computed before the diff changed: refused; a digest from another row: refused.
15. (built as one digest check, not a per-row diff; tested by `reviewed_set_refuses_an_omitted_or_cleared_row_and_stamps_one_batch_id`, the refusal lists every row of the current set) `--reviewed-set` that omits a stale row: refused, naming the missing row; one that includes a non-stale row: refused.
16. An anchor that does not resolve: DRIFT002 with the nearest name by edit distance, and `frob ack` refuses it (no row for nothing).
17. Stock reason (`ok`, `lgtm`, `done`) at a reason-required class: refused.
18. `--all` at tier `review`: refused.
19. Lock edited by hand (row digest altered, reviewer name invented, `by` forged for a principal not in the base ref's list): the row is not live; DRIFT006 or DRIFT001; hand-edit never clears a finding (the rule IA 6.3 invariant 13: deleting every approval removes no finding).
20. Lock with another `version`, or a `[link]` key with an unknown class: refused by the reader (DRIFT004), nothing silently accepted.
21. Closed or missing ticket on a `review`-class row: DRIFT007.
22. Local-versus-CI: the same tree gives the same set of findings under `frob check` locally and in CI (snapshot of `frob stale --json`).
23. Idempotence: acking a live link is `already`, writes no commit; a failed ack leaves `frob.lock` byte-identical.

## 8. Owner decisions (recommended defaults)

1. **O1 tutorial tier.** `review` (independent reviewer or human) vs `self`. Default: `review`; the tutorial is what agents learn from, and independence is the reason of IA. DL3 can ship at `self` first.
2. **O2 doc-code tier.** Default `self` for ordinary `frob:doc` links (no friction change for today's use), `review` for `tutorial` and any class marked critical.
3. **O3 digest of authored prose leaves the generator.** Default yes (section 3.2); `MANIFEST.toml` keeps only derived fields.
4. **O4 age escalation.** Default off (Error from day one) until the owner asks; the field exists.
5. **O5 `name:` anchors read registries, not source files.** Default yes; they stay as strict as the registry and fail closed when a name cannot be resolved (DRIFT002).
6. **O6 `frob stale` as the single listing and `frob check` embeds only cheap derived checks.** Default yes.
7. **O7 ticket field.** Default optional, required for `review`-tier rows. **Decided 2026-12-23 (DL6):** DRIFT007 judges only a ticket a row records (missing from the ledger, not an id, closed under tier `review` or above); a row with no ticket is never flagged, because section 6 defines DRIFT007 as "the ticket on a row does not exist, or is closed" and old reviewed rows carry none. "Required" for `review` rows is not enforced by a rule; it is the `--ticket` habit `frob ack --help` names.

**DL4 decisions (built 2026-12-18, ticket 01MA5DE7VZ6XPRTG5Q2SYJ016Y).** The doc left these open; each takes the safest reading.

- **D1 effective tier is the stricter of the working tree and the base ref.** `frob ack` reads `[drift.<class>]` from the working `frob.toml` and from the base ref (`--base-ref`, else `[check] base`, default `main`; `origin/<base>` first, then `<base>`), and uses the higher tier. A working-tree tier below the base's is a downgrade: it is ignored, named in the ack output (`downgrades`) and in the refusal. Raising a tier in a branch is honoured.
- **D2 an unreadable base falls back to the built-in tiers.** No resolvable base ref, no `frob.toml` there, or an invalid one: the floor is the defaults (`tutorial` at `review`), never `none`. An explicit `--base-ref` that does not resolve is an error. An invalid working-tree `[drift.*]` refuses the ack, so a broken file cannot lower a tier.
- **D3 the reviewer list comes from the base ref only.** `[evidence] reviewer_agents` is read at the base, not at HEAD as `grimble approve grants` does, so a branch cannot list its own reviewer. A base that cannot be read lists nobody.
- **D4 a self-ack never meets `review`.** A row meets `review` only with `reviewer = "agent:NAME"` (listed) and a non-empty `reviewed` digest. `row_meets_tier` in `frob-ack` `tier.rs` is the pure judge DRIFT006 will call. A selected row whose recorded approval fails its tier is rewritten by a reviewed ack even when its digests match; a reviewed row is never downgraded by a later self-ack.
- **D5 `dual` and `human` are not satisfiable by `frob ack`.** A lock row records one approver and no human attestation, so the ack is refused (`E-ACK-TIER-UNSUPPORTED`) and points at the approvals ledger. Only `none`, `self` and `review` can be met. **Superseded for `dual` (2026-12-19, slice L9b, ticket 01MA5Z1HEFZZ63X51BFXXX2T72):** a row records a second reviewer verdict as `second_review`, so `dual` is met by two reviewers with different models of record (grimble l9-l12.md section 10); `human` stays refused.
- **D6 the reviewer checks are those of `grimble approve grants --reviewer-agent`.** `E-REVIEW-REASON`, `E-REVIEW-NOT-LISTED`, `E-REVIEW-DIGEST`, `E-REVIEW-AUTHOR-UNKNOWN` (uncommitted files, no git), `E-REVIEW-SELF` (the name matches an author, committer or trailer of the key's file or its bound doc files, or the git config user). Reviewer flags given for a `self` row are validated too, never silently ignored.
- **D7 the packet digest.** One `gob_lock::review::Packet` (class `symbol`) per row to write: claim is the reason, derived is the drift class and tier, diff lists the old and new digest of each facet and bound target, history is the prior ack line. The digest `--reviewed-digest` must equal is the packet's own for one row, else a blake3 over the sorted `(key, packet digest)` lines. `--dry-run --json` prints it as `review_digest` with the packet as `review_packet`. The packet carries no git diff (a first-parent walk is not deterministic).
- **D8 the commit records the review.** The `ack:` commit message gains `Reviewed-by: agent:NAME` and `Reviewed-digest: D`. Lock rows record `reviewer` and `reviewed` only when reviewed.
- **D9 DRIFT006 was deferred, then built.** `Inputs` now carries the `frob-ack` `tier::Policy` (`Inputs::drift_view`); the rule judges rows only for classes configured in the working tree or the base ref.

## 9. Not verified

- Nothing was built or run: no cargo, no `frob`, no tests. Row 3 and the IA header were read, not exercised.
- The exact text of DRIFT001 messages, whether they print the full ack command (the rule page says so), and the count of `[[symbol]]` rows were taken from the embedded rule pages and file layout, not from a run.
- Whether `frob-check` today reads `reviewer_agents` for symbol acks: IA says no; the code was not traced.
- The AFFECT rule (row 9) was read only from the family table in rules.md; its stored state, if any, was not inspected.
- DRIFT005 to DRIFT008 are unused in this tree by grep of docs and crates, but the next free ids may differ on other branches.
- CC and IA are drafts; where this page cites their sections they were read on this branch.
