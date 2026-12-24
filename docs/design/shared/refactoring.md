# Refactoring: are we locked in, and which verbs get us out

> **Status:** draft | **Owner:** frob | **Audience:** contributor | **Written:** 2026-12-19 against `origin/dev-next`, docs only; nothing was built or run for it. "Not traced" marks claims not read to the bottom.

Question: can refactoring be really easy with frob? Short answer: today a rename or move is a hand-run hunt over a dozen pin kinds, reported by different rules, mostly with no fix. This page ranks the lock-in (section 1), derives the verb set that earns its place (section 2), details the pin inventory (section 3), blast radius (section 4), the design (sections 5 to 8), then root causes of low fluidity (section 10), slices (section 11), questions and risks. Vocabulary: IA = [grimble/independent-approval.md](../grimble/independent-approval.md), DL = [drift-lock-v2.md](drift-lock-v2.md), DS = [discoverability.md](discoverability.md).

## 1. The lock-in map

Cost = how many distinct places must change, which checks complain, and whether a mechanical fix exists. Counts are `git grep -l` file counts on `origin/dev-next` (tests, docs, changelogs and notes included, so they are an upper bound on "places a person must look", not on required edits).

| Rank | Thing | Evidence of cost | Checks that complain | Mechanical fix today |
|---|---|---|---|---|
| 1 | **Crate name or boundary** (`gob-lock`, `frob-ack`, `grimble-bind`) | `gob-lock` named in 53 files, `frob-ack` 54, `grimble-bind` 205 (Cargo.toml and Cargo.lock, `use` paths, `design/*.grmb` `owns` and usecase nodes, `frob.toml`, `frob.lock` symref keys, `crates/*/embedded` doc mirrors, `docs/reference`, decisions, audits, changelog, `frob.reviews`, `notes/`). Splitting or merging a crate also moves every symref under it (frob.lock keys) and every `owns` glob | SYS001, CAP001 accepts that name `crates/x/...::fn`, DRIFT001/003, COV001, GEN001, DOC002, lease guard | none; only cargo and the editor, which do not know the pins |
| 2 | **Symbol name** (any `pub` fn, type, method) | symref `PATH::Qual.name` is the key of frob.lock rows, `frob:tests`, `frob:doc`, `accept CAP001 ... at "path::sym"` (design/model.grmb carries dozens), baseline fingerprints (anchor is the symref), approval subjects | COV001, DRIFT001/003, CAP001, BASE001/002 | none; `frob ack SYM --reason` re-records blind |
| 3 | **File path** | same keys, plus ticket scope globs and `owns` globs, doc links, MOVED.toml | SYS001, DRIFT002, DOC002, lease guard, COV001 | docs only: `frob doc remap` from a hand-written `docs/MOVED.toml` |
| 4 | **Rule id** (`COV001`, `SYS001`) | `COV001` in 125 files, `SYS001` 84, `DRIFT003` 12: rule source, authored `.md` page, generated `docs/reference/rules`, per-crate `embedded/` mirror copy, mdtests, baseline sections `[grimble.DUP005]`, `frob:defer` comments, config `[drift.*]`, ticket text | GEN001, mdtest, BASE, DOC | partial: `cargo dev gen` regenerates pages; the ids are not rewritten |
| 5 | **Node ownership in `design/*.grmb`** (`owns "crates/frob-*/**"`) | globs per node; model nodes referenced from usecase flows (12 lines in `design/usecases/frob.grmb` name `frob-ack`) and `grimble.lock` rows (not traced) | SYS001 (unowned or double owned), SYS006 to SYS008 flows | none; `renamed_from` exists in the language for entities but the lock's use of it is not traced |
| 6 | **Ticket scope globs** | frozen at ticket creation; a move out of scope hits the lease guard; zero-match globs only warn (`frob-lease/src/unmatched.rs`) | lease guard, overlap | `lease widen`; `--from-diff` is tier `release` (IA 5) |
| 7 | **Generated and embedded mirrors** | 125 of 2297 file touches in the last 300 dev-next commits are `crates/*/embedded`, 121 `docs/reference`, 14 `docs/schemas`: about 11 percent of all file edits are regenerated copies | GEN001 | yes: `cargo dev gen all`; correct, but a separate CI stage from `frob check` |
| 8 | **Doc locations** | links, `frob:doc path#slug`, tutorial `MANIFEST.toml` digests | DOC002/006/007, DRIFT002 | `frob doc remap` |
| 9 | **`.grmb` keywords** | renames are free pre-v1 (keywords.rs refuses the old word with a fix line, `docs/design/grimble/keyword-renames.md`) | MDL000 | the refusal names the new word; no auto-rewrite of user files (not traced) |
| 10 | **Module layout inside a crate** | symref paths include the module file; moving a fn between files rekeys the lock and every pin that names it | as rank 2 | none |

Reading the map: ranks 1 to 3 share one root cause. **A symbol's address is `file path + qualified name`, that address is the primary key of every frob pin, and the only tool that rewrites pins (`frob doc remap`, and `crunk rename` for tokens) covers docs and tokens, not code.** Everything an editor or `git mv` does silently invalidates a key. Rank 7 is already mechanical but costs review noise; rank 4 is the only one where no tool even tells you the blast radius.

## 2. Which refactoring verbs earn their place

A verb earns its place if (a) it is a common move, (b) pins cross at least three kinds, (c) the update is determinable (the verb can prove a pure rename). Ranked by frequency times pain.

| Verb | What it moves | Must update | Earns place? |
|---|---|---|---|
| `frob refactor move FROM TO` | a file or directory (FROM a path), or a symbol between files or crates (FROM a symref, told apart by `::`; TO is then the destination file) | git mv; `frob:tests`/`frob:doc` targets; frob.lock keys; baselines; `owns`/`accept ... at` text; held ticket scope; doc links plus MOVED.toml; embedded mirrors via gen; review verdicts (fresh, not carried) | yes, first (paths); symref form third, below |
| `frob refactor rename SYMREF NEW` | a symbol in place | `frob:tests`/`frob:doc`; frob.lock; `accept at`; baselines; approvals; the editor renames source (`--source-done`) | yes, second |
| `frob refactor move SYMREF TO_FILE` (symref form, implemented R5 slice) | a symbol between files or crates | as rename, plus `owns` re-evaluation when the crate changes, capability/reach re-read (a `reapprove`), Cargo dependency edge as `manual` | yes, third: same plan engine with a changed owner |
| `frob refactor split|merge` (crate form, deferred) | a crate | Cargo.toml and Cargo.lock names, `frob.toml`, ecosystem/dist config, `owns`, `docs`, embedded mirror path, every symref under it | defer: build crate rename as `refactor move` of a directory plus a printed `manual` Cargo list; promote only if used |
| `frob rule rename OLD NEW` | a rule id | rule source, authored page, baseline section keys, `frob:defer` and docs mentions, config; regen | defer: rare, pre-v1 allowed to be hand-done with `refactor list` output as the checklist |
| `frob refactor list TARGET` | nothing (read-only) | none; prints the plan | yes, shipped first; it is every verb's dry run |
| `.grmb` keyword rename | language | `grimble fmt --migrate-words` | defer: language is pre-v1 and the refusal names the new word |

Two common refactors are not verbs: **extract/inline** (changes content, so every digest changes and the correct answer is a fresh ack) and **delete** (a removal, tier `review`; `refactor list` is the checklist).

**Settled names (2026-12-21, naming audit in [verb-cohesion.md](verb-cohesion.md) section 8).** The family is `frob refactor <verb>`, one noun and one act, no hyphens, no top-level aliases:

| Verb | Meaning |
|---|---|
| `frob refactor move FROM TO` | FROM is a path (file or directory) or a symref; the two are told apart by `::` (`crates/a/src/x.rs` is a path, `crates/a/src/x.rs::run` is a symref). A path moves to a path; a symref moves to a destination file and keeps its name. |
| `frob refactor rename SYMREF NEW` | A symbol in place: only the last segment changes. |
| `frob refactor list TARGET` | Lists the pins that reference TARGET (a path or a symref). This is the renamed `impact`; `list` is a G5 read verb, `impact` is not. `--cochange` (no TARGET) lists crate pairs that change together. |

Re-check against G1 to G5: G1 holds (noun `refactor`, one-word act each, no hyphens; `mv`, `move-symbol` and `impact` are gone, and there is no `frob mv` or `frob rename` at the top level, which would be one-word product verbs whose noun is not the product's primary object). G5: `list` is the read. **One amendment, G4:** `move` and `rename` are proposal verbs (the plan is the default, `--apply` writes), so the G4 class of `--apply` verbs grows from three to five (`plan`, `cycle plan`, `shrink`, `refactor move`, `refactor rename`). The reason is the same as for the first three: the apply rewrites shared pins in many files and the plan can go stale (`E-REFACTOR-PLAN-STALE`), so a default write would be the wrong default; `refactor list` stays the read-only form and takes no `--apply`. Shipped today as `refactor impact` (schema `frob.refactor.impact/1`); the rename is a ticket, and until it lands the code, `--help`, embedded mirrors and tests keep the old name.

## 3. Pin inventory (what breaks on a rename or move)

"Fix" says whether a tool repairs it. Paths are relative to the repo root.

| # | Pin | Keyed by | Read in | Effect of a move/rename | Reported by | Fix today |
|---|---|---|---|---|---|---|
| 1 | `// frob:ticket ULID` | ticket id | `gob-directives`, `frob-obligations/src/tick_protect.rs` | travels with the text; lost only on delete | PM/TICK rules | none needed |
| 2 | `frob:tests <symref>` | symbol as written (`gob-directives/src/comments.rs`) | `frob-obligations/src/cov.rs`, `frob-tests` | target no longer resolves; the renamed symbol is uncovered | COV001 | none |
| 3 | `frob:doc path#slug` | symref of the annotated symbol and doc path+slug | `frob-ack/src/eval.rs` | moved doc: DRIFT002 plus a MOVED.toml hint (`eval.rs:327`) | DRIFT001/002/003 | `frob doc remap` for docs |
| 4 | `frob.lock` `[[symbol]]` | `identity`/`symref` plus five facet digests (sig, body, doc, attr, contract) | `gob-lock/src/file.rs`, `diff.rs` | new key; old row orphaned; new symbol has no row | DRIFT001/003, `frob stale` | `frob ack SYM --reason` (blind fresh row) |
| 5 | `grimble.lock` rows | flow/entity identity | `grimble-check/src/bind_cache.rs`, `grimble-ci` | new identity; `renamed_from` lock behaviour not traced | SYS006 to SYS008 | by hand |
| 6 | `.grmb` `owns "glob"` | glob | `grimble-bind/src/eval.rs` | file outside every glob (or inside two) | SYS001 | none |
| 7 | `.grmb` `accept RULE for CAP at "path::sym"`, grants; `[approvals]` rows | symref string; approval subject `accept:PATH:RULE` plus fingerprint (`gob-lock/src/approval.rs`) | `grimble-capabilities`, `gob-lock` | site vanishes: CAP001 re-fires, accept unused; approval was for the old fingerprint | CAP001, CAP005 | none |
| 8 | ticket scope globs | repo globs (`frob-ledger/src/model.rs:482`, `ops.rs:1526`) | `frob-lease/src/guard.rs`, `overlap.rs` | edit outside scope refused; no-match glob warns | lease guard | `lease widen` |
| 9 | baselines (`frob-baseline.toml`, `ticket-doctor-baseline.toml`) | `Fingerprint = hash(rule, anchor, normalized message)`; anchor is symref or path (`gob-ir/src/vocab/finding.rs:27`) | `gob-rules/src/baseline.rs` | moved anchor: baselined finding re-fires as new, old entry stale | the rule; BASE001/002 | prune (`frob-land/src/baseline_prune.rs`); re-adopt hides |
| 10 | evidence records | ticket and criterion; `file` provider hashes a file by path (`frob-evidence/src/record.rs:32`) | `frob-evidence/src/store.rs`, `done.rs` | file-provider records name the old path; others survive (not traced per provider) | evidence gate at land | re-record |
| 11 | `frob.reviews/<packet>.json` | packet digest; cites contain `file` and `line` | `gob-review`, `frob-ack/src/review.rs` | packet covers subject digests: a moved file makes the verdict match nothing (stale, never wrong) | `frob stale`, ack at land | a new review |
| 12 | doc links, `docs/MOVED.toml` | prose text | `frob-doc/src/moved.rs`, `doc.rs`, `doc_citation.rs` | DOC002 | DOC rules | `frob doc remap` |
| 13 | generated and embedded files | whole-file bytes | `cargo dev gen` (`gob-dev`) | GEN001 | GEN001 | `cargo dev gen all` |
| 14 | `changelog.d` fragments, `[[owner]]` rows | ULID file name; owner paths not traced | REL003 | prose only; nothing breaks | none | none needed |
| 15 | leases and worktrees | worktree path, branch `ticket/<handle>`, scope | `frob-lease`, `frob-worktree` | a rename is plain git; `frob land` diffs with `--no-renames` (`frob-land/src/cited_tickets.rs:130`) so moves read as delete plus add | overlap, land | `lease widen` |
| 16 | crunk tokens | token name | `crates/crunk/src/rename.rs` | already solved: in-memory rewrite, `commit_atomic`, `--dry-run`, `E-RENAME-DERIVED` | n/a | the template to copy |
| 17 | prose mentions: markdown and text pages, `///` and `//!` doc comments, `.grmb` comments and strings | the old path or symbol name as text | `crates/frob/src/refactor_prose.rs` | the text goes stale; nothing fails | none | edit by hand; listed as `manual` steps |

Findings: **R1** one move produces up to eight unrelated findings with eight remedies and none says "this was a rename". **R2** the three path-bearing keys are the symref (locks, accepts, `frob:tests`), the glob (owns, scope) and the finding anchor (baselines); content digests (facets, packet digests) are the only part that can survive a pure rename. **R3** `renamed_from` (grimble), `docs/MOVED.toml` (docs) and "rename candidates (same body digest, same qualname) carried over" (code-model.md section 9) are three half-built forms of one idea: record the old name once and let checkers follow it.

## 4. Blast radius: what exists

| Question | Existing query | Gap |
|---|---|---|
| Who calls S | `frob graph list|query` (`crates/frob/src/groups.rs`), `frob-tests/src/reach.rs`, `explore xref` | call edges only, blind inside macros (name scan backs it); not pin-aware |
| Which tests reach S | `frob-tests` `select.rs`, `touched.rs`; COV001 reach | tests only |
| Which acks and docs bind S | `frob stale`, `frob-ack` pins | only symbols with a row or `frob:doc`; no reverse index |
| Who owns path P | grimble owner eval; `frob symbol list` prints `[[owner]]` rows | not "which declarations name it" |
| Which tickets cover P | ledger scope index `frob-ledger/src/index.rs:392` | no per-path CLI (not traced) |
| What text cites P | DOC002 knows broken links | no "who cites this" |

There is no blast-radius query. Each pin kind has a loader; `frob refactor list` joins them. It needs one reader per row of section 3 returning `{pin_kind, file, line_or_key, effect, fix, fix_command}`, with `effect` one of `follows` (pin travels or is content-keyed), `rewrite` (text edit), `rekey` (row carried with digests recomputed), `reapprove` (needs fresh review), `manual`, `none`.

## 5. The design: one plan, three verbs

```
frob refactor list <path|symref> [--json]         # read-only plan
frob refactor move <from> <to> [--apply] [--json]              # file or directory
frob refactor rename <symref> <NewName> [--apply] [--json]   # symbol in place
frob refactor move <symref> <to-file> [--apply]     # symbol form, same engine, later
frob refactor undo                                  # replay the printed reverse list
```

Dry run is the default (pins are shared state; agent mode shows the plan first; open question Q3). A **plan** is a typed list of steps, each with `kind`, files, before and after text, `class`, `fix`:

| Class | Meaning | Steps |
|---|---|---|
| `git` | the move itself | `git mv` |
| `rewrite` | text edit of a pin | `frob:tests`, `frob:doc` path, `.grmb` `owns` and `accept at` strings, held ticket's scope, doc links, MOVED.toml row |
| `rekey` | a row moves to a new key, digests unchanged | frob.lock, grimble.lock, `[approvals]`, baseline fingerprints |
| `reapprove` | the content changed beyond the name | any row whose recomputed digest differs |
| `manual` | frob will not guess | a glob straddling an owner boundary, dynamic references, Cargo edges, unresolved call edges |
| `regen` | derived artefact | the `cargo dev gen` equivalent (GEN001) |

The header carries a `plan_digest` over every `before` text. `--apply` re-reads inputs and refuses `E-REFACTOR-PLAN-STALE` if any moved (the same fail-closed stance as `frob ack --reviewed-digest`).

**Principle (the split that keeps scope bounded): the editor renames code, frob renames what frob pinned.** Imports and `mod` lines are language code; `move` prints `next: cargo check` and does not edit them (risk K1). `rename` offers `--source-done`; only resolved call edges (`gob-symbols` `CallEdge`/`Status`) may ever be rewritten by `--source`, ambiguous or unresolved edges are `manual`.

**Steps of `move`:** resolve `from` (directories expand to files); refuse `E-MOVE-EXISTS` if `to` exists; compute impact; emit `git mv`, rewrites, rekeys; re-evaluate owners at `to` (still matched by exactly one glob: nothing to do; else a `manual` step naming the `.grmb` and glob, never an auto-edit that changes who owns code, since that is a widen); append a MOVED.toml row for `.md` pages only.

## 6. Approval model: a pure rename must not widen

All approvals are tier `review`, and only removing or widening needs one. The plan classifies each step narrowing, neutral or widening:

| Step | Effect | Needs |
|---|---|---|
| `git mv` plus rewrite of pins to the new name | neutral | the lease covering both paths (`lease widen`, printed in the plan) |
| accept re-pointed to the moved site, same rule and `until` | neutral if the old site is gone and the new site's fingerprint equals the old | the existing approval row is rekeyed, not reapproved (section 7) |
| `owns` glob widened for the new path | widening | `review` (`frob approve`/reviewer agent); the plan emits it as `manual`, never writes it |
| grant widen | widening, IA tier `dual` | never auto; a move needing it stops `manual` |
| baseline rekey, same rule and normalized message, anchor only | neutral | none, audited |
| any digest changed beyond the name | not a pure rename | fresh `frob ack` or review |

A `move` with no `reapprove` or widening step has tier `none`. Otherwise `--apply` writes the mechanical steps and leaves the rest as visible stale rows; it never auto-acks, so the gate still asks for the reviewer. This preserves IA invariant 13: deleting every approval removes no finding.

## 7. Carrying locks and approvals honestly

Rule: **a record carries to a new key only if every digest it attests is recomputed at the new target and equals the old, under a stated name normalization.** Never copy an unrecomputed digest; never write `acked_by`, `approver`, `reviewer`, `reviewed` or `verdict` anew.

| Record | Mechanical carry when | How |
|---|---|---|
| `[[symbol]]` row, pure file move | the five facets of every symbol, recomputed from the new text, equal the row (git sees a 100 percent rename, but the digest test is the real gate) | rewrite `identity`/`symref`; keep digests, `acked_by`, `acked_at`, `reason`; add `moved_from` and `moved_in = commit` |
| `[[symbol]]` row, symbol rename | only if the facet hashes exclude the symbol's own name (Q1: not read to the bottom); otherwise `sig` changes by construction and it is `reapprove` | recompute; carry the facets that equal |
| baseline fingerprints | rule re-run on the new tree fires at the new anchor with the same normalized message | replace the entry; if it does not fire, drop the entry |
| `[approvals]` rows (accept, link) | fingerprint and claim digest recomputed at the new subject equal the stored ones | new row copying approver, reviewed, verdict, plus `moved_from`; the old row is left to expire; IA checks (approver is not an author; live iff fingerprint equals current) re-run on the new subject |
| `grimble.lock` | as symbol rows; follow `renamed_from` | rekeyed by R4 (digests probed like `frob.lock`) |
| evidence | keyed by ticket and criterion: nothing. File-provider records: the bytes are unchanged but the path is recorded | re-measure, never edit |
| `frob.reviews` verdicts | never carried: the packet covers what the reviewer was shown, naming the old path | a fresh packet; a pure rename's packet claims "rename only, identical content", verifiable in one read |

Needs a fresh review: any recomputed digest differing from stored; a symbol rename whose old word is in the `doc`/`contract` facet text; any widening (section 6); a move across a crate or product boundary (owners, capability and reach edges change, so affected rows are `reapprove`).

Non-spoofing: (1) `--apply` copies attestation fields verbatim and adds only `moved_from`/`moved_in`; a row with `moved_from` is live only if its digests equal the current ones (the DRIFT001 comparison), so a mistaken carry fails closed. (2) The moving agent is recorded in a ledger event `refactor.applied` with the plan digest, never as an approver. (3) The base-ref tier floor (DL4) judges the carried row against the base ref's row set: `moved_from` must exist there, so ancestry cannot be invented. (4) Deleting every `moved_from` leaves the row live under the same digest test: the mark is an audit field, not a trust input.

## 8. Discoverability, agent mode, atomicity, land and worktrees

- **Breadcrumbs (DS section 5).** One-liners say when ("Use when you move a file and want every frob pin rewritten"); `next` of `move` is `check`, of `list` is the printed dry-run command; `topic = "refactor"` (new tutorial topic); every error has `next_command` (`E-MOVE-EXISTS`, `E-REFACTOR-PLAN-STALE`, `E-REFACTOR-NOT-LEASED` -> `frob work <ticket>`). Findings point to the verb: DRIFT002/003, SYS001, COV001 and BASE stale texts and rule pages gain "if the file or symbol moved, run `frob refactor list <old>`". The rename-candidate heuristic (same body digest, new path) upgrades that to an exact `frob refactor move A B`. `frob next` offers `refactor list` when git reports a rename with stale pins.
- **Agent mode.** `GOB_AGENT` renders one line per refusal: code, `next_command`, topic. `--json` is the contract: schema ids `frob.refactor.list/1` and `frob.refactor.plan/1`; `--apply --json` returns each step's `status` (`done`, `skipped`, `manual`, `reapprove`) and files written.
- **Atomicity.** All new contents computed in memory, written all-or-nothing, as `crunk` does (`crates/crunk/src/rewrite.rs`, `commit_atomic`); extract that into a shared crate in R2 (two products prove it). Applied in the worktree as uncommitted changes, never committed by the verb; refuse outside a lease.
- **`frob land` and worktrees.** Land diffs with `--no-renames`, so a moved file reads as delete plus add in land's hunk checks; a carried row with `moved_from` must be recognised there (test needed; not traced how `cited-tickets` treats a moved file's `frob:ticket` lines: an added line satisfies "cited", which is correct but untested). Two worktrees: a move by ticket A while B edits the file is a git conflict, not a frob one; `refactor list` prints B's overlapping lease so A learns first. The merge train re-applies base-tip pins and judges a carried row against the base tip, so a landed concurrent edit shows DRIFT001 honestly.

## 9. How the project describes itself (first impression, as data)

From the README and the crate layout alone: "frob is a ticket tracker with gates; grimble checks code against a design file; crunk lints CSS; gob-* is a shared library layer." The README banner says "the enforcement layer for agentic development", the opening sentence says three tools that "check your work instead of trusting it", and the first table calls frob "the ticket goblin". These do not match: the single sentence a newcomer needs (what is frob for) has three answers. The README says "72 crates, 68 published"; `crates/` holds 75 directories. Naming is a second tax: `gob-*` is the library layer, but `gob` is not a product, and three products plus a substrate means a contributor must learn `frob-*`, `grimble-*`, `crunk-*` and `gob-*` ownership rules before the first edit. Not a lock-in, but a reason rank 1 (crate boundaries) is hard to touch: nobody can say what a crate "should" own, so every boundary change is a judgement call that no tool checks (SYS001 only checks that a file is owned, not that the boundary is right).

## 10. Why development lacks fluidity: root causes tied to lock-in

Evidence from `git log origin/dev-next` (last 300 commits, 2026-12-16 to 2026-12-19, 470 commits in four days): median 4 files per commit, p90 18, max 120; 2297 file touches of which 1659 are under `crates/`, 384 `docs/`, 130 `changelog.d/`, 125 `crates/*/embedded`, 121 `docs/reference`, 44 `design/`, 31 `frob.lock`, 12 `frob.reviews`. In the last 400 commit subjects: 118 feat, 106 fix, 85 docs, 32 `ack:`, 17 refactor. Of the last 300, 41 subjects match fmt/clippy/regenerate/unblock, 31 mention regeneration and 13 are `model(...)` commits. The ledger has 2985 `_unfiled` friction tickets (clone `C:/t/tk`); a sample of titles is scope-glob bugs (a bare directory entry matches nothing; a space in a scope entry), land and base-CI gate wording, leases and worktrees.

| # | Root cause | Evidence | Lock-in? | Structural fix | Payoff / cost |
|---|---|---|---|---|---|
| C1 | **A symbol's address (path plus name) is the primary key of every pin, with no move/rename primitive** | section 1 ranks 1 to 3; 31 `ack:` and 13 `model(...)` commits in 300 are largely re-keying; `model(caps): propose accepts...`, `fix(model): drop nine CAP001 accepts that silence nothing` | yes, the lock-in itself | `refactor list` then `refactor move`/`refactor rename` with `rekey` carry (sections 5 to 7); longer term pin by content id plus `moved_from` chain | high / medium; R1 is cheap |
| C2 | **Checks that need regeneration or a second stage fire late and by hand**: 11 percent of file touches are generated copies, 31 of 300 commits are regeneration, 41 are fmt/clippy/unblock follow-ups (about 14 percent of commits are not the feature) | counts above; GEN001 runs as its own stage (DL F7) | partly (rank 7) | fold GEN001 into `frob check` and let `frob fix` run the generator; keep one stage; formatter and clippy in a pre-push hook that `frob land` also runs | high / low to medium |
| C3 | **Ordinary code changes churn the trust model**: edits to a public fn change facet digests and need an ack or a design accept | 32 `ack:` commits in 400; 125 files mention COV001 and 84 SYS001; model.grmb carries dozens of path-pinned CAP001 accepts | yes: accepts pinned by symref (rank 2, 7) | key accepts to a content-stable id or a selector (`at crate::module::*`) instead of one path per site; make carried rows (section 7) the default for pure moves | high / medium |
| C4 | **Docs and mirrors duplicate the same fact in up to five places**: rule source, authored `.md`, `docs/reference/rules`, per-crate `embedded/` copy, plus the tutorial manifest digest | `DRIFT003` text in 12 files; embedded mirrors 125 touches | yes, ranks 4 and 7 | keep one authored page per rule and have the binary embed it directly (`include_str!` of the repo file) so there is no committed mirror; delete the mirror kind rather than automate it | medium / medium |
| C5 | **Fragmented ownership of rules and crates**: 75 crates, four prefixes, no declared "this crate owns these rules" check | README 72 vs 75; SYS001 checks only file ownership | yes, rank 1 | add one `owns_rule` link or a crate-to-rule map checked by a rule; merge crates that always change together (measurable from `git log`: crate pairs co-changing in more than 60 percent of commits are merge candidates) | medium / high; do after C1 gives a cheap move |

Rules or processes to **remove or merge**: (a) the committed `crates/*/embedded` mirror (C4) and the separate GEN001 stage (C2) collapse into the build and `frob check`; (b) `frob:defer DOC007` is a second unreviewed escape beside `accept`/baselines (DL row 10): fold into one; (c) `frob doc remap` plus MOVED.toml, `renamed_from` and `crunk rename` become one `refactor` family so there is one way to say "this moved"; (d) DRIFT003 (stale ack, no `frob:doc`) overlaps DRIFT001 and `frob stale`: merge once `impact` reports both.

Recommended first structural fix: **C1 slice R1, `frob refactor list`**: no writes, no new approvals, it exercises every pin reader (the hard part), it fixes the "how bad is this move" uncertainty immediately, and its output is the checklist C4 and C5 changes need anyway.

## 11. Slice plan

| Slice | Delivers | Acceptance tests |
|---|---|---|
| **R1 `list`** (read-only) | readers for pin rows 2, 3, 4, 6, 7, 8, 9, 12; text and `--json`; a `fix_command` per row | fixture repo with one of each pin: `refactor list path` lists exactly the expected rows; JSON validates the schema; a pin-free path prints "no pins; plain `git mv` is enough" with `next:`; an unresolved-edge reference is `manual`; breadcrumb walk passes; a test digests one file at two paths (answers Q1) |
| **R2 `move` text pins** | `git mv` plus `rewrite` steps; shared `commit_atomic`; dry run default | after `--apply` on the fixture `frob check` reports the same findings as before; a changed input gives `E-REFACTOR-PLAN-STALE`; no `--apply` leaves the tree hash equal; directory moves rewrite each symref; case-only rename works on Windows |
| **R3 `rekey` locks and baselines** | carry frob.lock rows of a pure move; baseline fingerprint rekey by rule re-run | pure move: zero DRIFT001/003 and zero BASE stale; one edited line: not carried, `reapprove` names it; a forged `moved_from` with different digests is not live; deleting `moved_from` leaves the row live |
| **R4 approvals and grimble** | rekey `[approvals]` and `grimble.lock` (with `renamed_from`); accept re-pointing; widen classifier | rekeyed accept keeps the original approver; a move into another `owns` glob is `manual` and never edits `.grmb`; IA 13: removing all approvals removes no finding |
| **R5 `rename`, `move` (symref form)** | symbol pins; `--source-done`; later `--source` for resolved edges | ambiguous edge is `manual`; a `doc`/`contract` facet containing the old name is `reapprove` |
| **R6 breadcrumbs** (partly done: rule `REFAC001` and the `frob next` command) | rule pages and remedies point at `refactor list`; rename-candidate detection emits `frob refactor move A B`; tutorial topic `refactor` | breadcrumb walk; a raw `git mv` with stale pins: `frob next` offers the exact `frob refactor move` |
| **R7 co-change report** (for C5; implemented, ticket 01MAJWJCSHH36QXRXWTBYC4X41: `--threshold` default 60, `--commits` default 300, crates seen in under 3 commits skipped, `E-REFACTOR-HISTORY` outside git) | `frob refactor list --cochange` lists crate pairs co-changing above a threshold from git history | fixture history with a known pair |

## 12. Open questions (recommended answers)

- **Q1. Do facet digests hash the symbol's own name or path?** Not read to the bottom (`gob-symbols`, `gob-lock/src/file.rs`). Recommend name-free facets for the symbol's own name and path (structure plus referenced names) so a pure move changes none; if not, a rename is always `reapprove` of `sig` and the verb says so. R1 settled it by test (`facet_digests_ignore_the_path_and_the_contract_ignores_the_name`, crates/frob/tests/it/refactor_impact.rs). **Answer:** no facet hashes the file path, so a pure move keeps `sig`, `body`, `doc`, `attr` and `contract`; the symbol's own name is inside `sig` (a rename changes `sig` only; `body`, `doc` and `attr` hold, and `contract` is name-erased), so a symbol rename is `reapprove` of `sig` by construction and `refactor list` reports lock rows of a renamed symbol as `reapprove`. A file move is `rekey`.

**R1 status (implemented, shipped under the name `refactor impact`, renamed to `refactor list` by the naming tickets):** `frob refactor list` reads rows 2, 3, 4, 6, 7 (accepts, grants, approvals), 8, 9 and 12. Not reached, listed in the verb's `not_reached` field: row 5 (grimble.lock), row 10 (evidence records), row 11 (review verdicts), row 13 (mirrors) and dynamic references. Baseline keys with no recorded subject text cannot be matched and are reported as a caveat.
**R2 status (implemented):** `frob refactor move FROM TO [--apply] [--plan-digest D]` moves a file or directory (`git mv`, two steps for a case-only rename) and rewrites the `frob:tests`, `frob:doc`, `.grmb` accept and markdown-link pins that name it, all-or-nothing through `gob_fs::commit_atomic` (extracted from crunk). The plan is the default output and carries `plan_digest`; `--plan-digest` makes `--apply` refuse `E-REFACTOR-PLAN-STALE` when an input changed. `E-MOVE-EXISTS` and `E-MOVE-MISSING` refuse before any write. Lock, approval and baseline rows, grants and `owns` globs and ticket scopes are listed as `deferred` or `manual` steps with their command (R3, R4). Not done: the MOVED.toml row for `.md` pages (links are rewritten directly).

**R3 status (implemented):** `frob refactor move --apply` also rekeys path-keyed state in a second `gob_fs::commit_atomic` after the text edits. (K2) `frob.lock` rows under the moved path (a file, or every row under a directory) are renamed with `LockFile::rename` plus an ack-log `Rename` entry, so recorded digests and `acked_by`/`acked_at` are untouched; doc-target refs (`path#slug`) are retargeted too. Only rows that resolved before the move are rekeyed; unresolved rows stay `manual`. The tool probes every row's facet digests before the move and after the text edits and refuses `E-REKEY-DIGEST` if any differ, restoring the tree: a lock hash is never rewritten. (K3) A baseline key is replaced only when a full check of the moved tree yields a finding of the same rule whose message equals the old subject with the path replaced; otherwise the key is left and the step is `manual` (`frob baseline prune`). Caveat: BASE001 growth compares keys with the base tip, so a rekeyed key reads as growth until the base carries it. Not done: `grimble.lock` and approval rows (R4).

**R4 status (implemented):** the same `--apply` also rekeys `grimble.lock` rows (same `LockFile::rename`, same probe-before/after, `E-REKEY-DIGEST` undo) and unsigned `accept:PATH:RULE` approval rows in `frob.lock`, whose subject is renamed and whose approver, tier, decision and sig-free fields stay; the approval fingerprint is the file hash, probed before and after like a row digest. Signed approvals are never rewritten (the signature covers the subject) and stay manual. `E-REFACTOR-*`, `E-MOVE-*` and `E-REKEY-*` have `frob explain` pages. Not done: `renamed_from` chains in `grimble.lock` beyond what `LockFile::rename` records, and an integration test that drives a real `grimble.lock`.

**Lease check (implemented, ticket 01MAKA8ZH3PHQ28AT7H05E6Z64):** `--apply` of `move` and `rename` refuses `E-REFACTOR-NOT-LEASED` unless a live lease held in the cwd worktree has a scope covering every path written (FROM and TO for `move`, the symbol's file for `rename`); none held names `frob work <ticket> --here`, a path outside the scope names `frob lease widen`. Plans need no lease. The topic `frob tutorial refactor` (ticket 01MAKA901XDE92A9YNTK6BGH9A) is linked from the three verbs' help and every refactor error doc.

**R5 status (rename implemented, ticket 01MAJWJGXCN5EK8F00SPNPKR4S; the symref form of `move` implemented, ticket 01MAJWJH9NY23V3F13HVAKG1VN, see below):** `frob refactor rename SYMREF NEW [--apply] [--plan-digest D] [--source-done]` renames a symbol in place. SYMREF is `path::name` or `path::Type.name` and NEW a bare identifier; generic and impl-qualified symrefs are refused (`E-REFACTOR-TARGET`), a symbol that does not resolve exactly is `E-RENAME-MISSING`, several candidates `E-RENAME-AMBIGUOUS`, an existing new name `E-RENAME-EXISTS`, a bad name `E-RENAME-NAME`. The plan is the default and carries `plan_digest` (schema `frob.refactor.rename/1`); `--apply` rewrites the `frob:tests` and `.grmb` accept-at text that names the symbol or one of its members all-or-nothing, and a changed input is `E-REFACTOR-PLAN-STALE`. Lock rows (the symbol's name is inside `sig`) are `reapprove` steps with the `frob ack NEW` command and are never rewritten; approvals, grants and `owns` stay `deferred` or `manual` as in `move`. The editor renames the code: after it has, `--source-done` (new symbol resolves, old does not, else `E-RENAME-SOURCE`) judges the pins by their new spelling and also replaces baseline keys by the fingerprint of the same finding found by a full check, else leaves them `manual` (`frob baseline prune`). Not done (`--source` is done, see below; approval rekey is done, see the accept approval rekey status): generic and impl-qualified symrefs.

**Accept approval rekey status (implemented, ticket 01MAKA8YF4ZV0PB5DGKTT49G9Z):** `rename` and the symbol form of `move` also carry the unsigned `[[approval]]` rows whose subject is `accept:SYMREF:RULE` with SYMREF the renamed or moved symbol or one of its members (module `refactor_accept_rekey`). Only the subject changes; approver, fingerprint, claim and time stay, a signed row is never rewritten and no `[[symbol]]` lock row is touched (those stay `reapprove`). With `--source` (rename) or `--source-done` (either verb) `--apply` writes the text edits, then re-reads the tree and carries a row only when the facet digests of the new symref equal those the old symref had (read from the tree before the edits, else from its lock row): a rename leaves out `sig`, which holds the symbol's own name, and compares `body`, `doc`, `attr` and `contract`; a move compares all five. A row that fails the comparison stays where it is and its step becomes `reapprove` with `frob approve NEW-SUBJECT` (fail closed, never a widening). The `frob.lock` write follows the text edits and precedes the baseline rekey; a later failure puts every earlier write back (`E-REKEY-FAILED`), the lease must cover `frob.lock`, and the approval subjects are part of `plan_digest`. Without `--source` or `--source-done` the new symbol does not exist yet, so the step is `deferred`. Approvals of a whole file keyed `accept:FILE:RULE` record the file's content hash, so a plan that edits that file lists each as a `reapprove` step (it cannot be carried). Not done: `grimble.lock` and `frob.toml` rows keyed by a symbol, and `frob approve` cannot yet record a symbol-keyed subject (it reads the subject as a file), so such rows exist only when written by another tool.

**R5 `--source` (implemented, ticket 01MAKA8XFT1P2AZ8DTBFRZVS3D):** `frob refactor rename SYMREF NEW --source [--apply] [--plan-digest D]` also edits Rust source, for a function or method (never a trait, trait method or trait-impl member, never a non-`.rs` file: `E-RENAME-SOURCE-UNSUPPORTED`; it conflicts with `--source-done`). It renames the one `fn NAME` in the definition's signature and, per call site, only when every edge the index holds for that line is a `Must`, symbolic edge to this symbol, the line holds nothing but code (no comment, string or definition before the name) and the number of `NAME(` calls on the line equals the number of edges. Any other site (a `May` or name-only edge, another candidate of the same name, an unresolved call, a non-call reference, a turbofish or multi-line callee) is a `manual` step, and every `use` whose last segment is NAME is a `manual` import step; frob never guesses. The source edits and the pin rewrites are one `commit_atomic` write, the digest covers every before and after text, and `--apply` needs a lease covering every edited file. After it, run `cargo check`, fix the manual steps, then `--apply --source-done` to rekey baseline keys. Not done: rustdoc intra-doc links, macro-generated callers, other languages.

**R5 symbol move (implemented, ticket 01MAJWJH9NY23V3F13HVAKG1VN):** `frob refactor move path::name TO_FILE [--apply] [--plan-digest D] [--source-done]` moves a symbol to another file and keeps its name; FROM is told from a path by `::`. The plan (schema `frob.refactor.plan/1`, `kind` `symbol`, `from` the old symref, `to` the new one `TO_FILE::name`) is the default; `--apply` needs the lease check on both the source and destination file, rewrites the `frob:tests` and `.grmb` accept-at text that names the symbol all-or-nothing, and a changed input is `E-REFACTOR-PLAN-STALE`. Lock rows are `reapprove` steps (`frob ack NEW`), never rewritten; approvals, grants and `owns` stay `deferred` or `manual` as in `rename`. Every plan adds a `manual` capability step (the symbol is read under its new file, so reach and `owns` are re-evaluated and may need a new accept) and, when the nearest `Cargo.toml` differs, a `manual` cargo step (dependency edge, `owns` of both crates). The editor moves the code; `--source-done` (new symbol resolves, old does not, else `E-MOVE-SYMBOL-SOURCE`) judges pins by the new spelling and rekeys baseline keys like `rename`. Refusals: `E-MOVE-SYMBOL-TARGET` (not a plain top-level `path::name`, or the destination is a directory, a symbol or the source file), `E-MOVE-SYMBOL-MISSING`, `E-MOVE-SYMBOL-EXISTS`, `E-MOVE-SYMBOL-AMBIGUOUS`. Not done: methods and members (move the type), generic and impl-qualified symbols, moving several symbols in one plan, rewriting the `use` and `mod` lines or creating the destination file (code), re-evaluating `owns` globs and capability grants (listed `manual`), and carrying lock rows (a moved symbol is a fresh attestation). Follow-ups: methods, generic symbols and several symbols per plan (ticket 01MAKF7SQZ942CJ6HB7281TSBF); `owns` and grant re-evaluation and lock-row carrying (ticket 01MAKF7T90GM2NM0EHC2NCBBZ7).

**Prose scan status (implemented, ticket 01MAKA8XZA1X8J3EDM8DATBMRE):** `refactor list`, `move` and `rename` also scan documentation and contract text (markdown and text pages, `///` and `//!` doc comments, `.grmb` comment and string lines) for the old path (file or directory) or symbol name and list each hit as a `manual` pin and plan step (row 17: file, line, excerpt); prose is never rewritten. Hits are part of `plan_digest`, so an edited page makes `--apply --plan-digest` refuse `E-REFACTOR-PLAN-STALE`. A path is matched as a whole token (`src/a.rs.bak` and `xsrc/a.rs` do not count); a rename matches the symbol's bare name and symref as whole identifiers, a symbol move only the old `path::name` spelling (its name does not change). A line another pin already covers or that the plan rewrites (a doc link) is not listed twice. The scan skips `target/`, `.git`, `.frob`, files over 1 MiB and the moved file itself, and stops at 200 hits with one more pin saying the list stopped. Not done: facet text inside `frob.lock` is not read, so a doc or contract facet digest that holds the old name is still a `reapprove` only through the `sig` row; tutorial pages under `docs/tutorial` are scanned as ordinary markdown.

**R6 status (partly implemented, ticket 01MADZ3SHRASDMFHKCJHR1CP8Y):** rule `REFAC001` (`hand-made-move`) finds a file or directory moved by hand since the `[check] base` ref (git rename detection with `-M`, plus a deleted file paired to an added or untracked one by content: byte-equal is a pure move, 60 percent shared lines is an edited move) and fires only when a `frob.lock` row, a doc target or a directive token in another file still names the old path. `frob next` offers the exact `frob refactor move FROM TO`. The verb names are settled: `move`, `rename`, `list` (verb-cohesion.md section 8). The rule is an error like every rule (the severity enum has no warning), bounded because it fires only when pins would be stranded. Not done: symbol renames and symbol moves (a dangling symref with a same-digest symbol elsewhere), and `frob refactor move` still refuses an already-moved FROM (`E-MOVE-MISSING`), so the message tells the author to move the path back first; accepting an already-moved pair is the follow-up.

- **Q2. Is `git diff -M100` the proof of a pure move?** No: the digest test is the gate, `-M` only a hint.
- **Q3. Default dry run or apply?** Dry run; align `crunk rename` (writes unless `--dry-run`) or document the asymmetry.
- **Q4. Who edits `.grmb`?** A text edit at a parsed span, then reparse and prove the model differs only in the renamed string; never the owner-clause semantics.
- **Q5. Does a pure rename need approval?** No: an event with the plan digest; review only for `reapprove` and widening steps.
- **Q6. Does frob refactor rename source references?** No, except resolved edges behind `--source` (implemented for Rust functions and methods).
- **Q7. MOVED.toml for code?** `.md` only; code moves keep `moved_from` in `frob.lock`.
- **Q8. Where does the rewrite engine live?** Extract `commit_atomic` and `Change` from crunk to `gob-fs` or a new `gob-rewrite` in R2.
- **Q9. Should the primary key change?** Eventually (C1): a content-derived id with a `moved_from` chain would make moves free. Not now; the plan engine is needed either way and proves the digest-equality logic first.

## 13. Risks

- **K1** scope creep into a language refactoring tool: the editor-versus-pins split, `--source` for resolved edges only.
- **K2** a carried row hiding a real change: carry only on digest equality; the row stays subject to DRIFT001 (worst case a stale finding, not a false pass); tested in R3.
- **K3** baseline rekey masking a new finding: replace only when the same finding with the same normalized message appears at the new anchor.
- **K4** `refactor list` readers drifting from the rules: each reuses the owning crate's loader (`gob-lock`, `grimble-bind`, ledger index, `gob-rules::baseline`), never a second parser; one test per reader renames a fixture and requires `frob check` equal to before.
- **K5** dynamic references (string-built paths, reflection, generated code): reported `manual` with a text-scan of the old name; frob never claims completeness.
- **K6** concurrent edits: `plan_digest` plus the lease serialise overlapping holders.
- **K7** Windows paths and case-only renames: normalise through `gob-path`; two-step `git mv`; test.
