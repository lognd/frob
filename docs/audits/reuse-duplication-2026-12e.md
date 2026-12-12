# Reuse and duplication audit, December 2026 (e)

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** contributor

Goal: everything as compact as possible, and an improvement to a shared gob-* library reaches frob, grimble, crunk and every crate without per-tool work. Findings were confirmed by reading both bodies, not by lexical match. `frob dup` is absent from the prebuilt binary, so the scan used Grep and Read. Items already ticketed by `refactoring-2026-12.md` (line_of, read_optional, capped readers in crunk crates, backslash replaces, test git helper, build scripts) are referenced, not repeated.

## gob-* usage

Dependents are Cargo.toml counts (dev-deps included).

| Crate | Dependents | Verdict |
|---|---|---|
| gob-path | 48 | Healthy. |
| gob-fs | 36 | Healthy; a few bypasses (capped readers, gob-trust key write). |
| gob-rules | 35 | Healthy. |
| gob-text | 32 | Healthy; wildcard and digest helpers belong here or in gob-fs. |
| gob-symbols | 25 | Healthy. |
| gob-config | 24 | Healthy; owns the only shared tagged blake3 helper, which others do not use. |
| gob-walk, gob-time | 23 each | Healthy. |
| gob-exec, gob-git | 22 each | gob-exec is the sole spawner (PROC001). gob-git is bypassed by nine private git() wrappers. |
| gob-diagnostics | 18 | Healthy. |
| gob-cache | 14 | Healthy. |
| gob-lock | 10 | Adequate. |
| gob-log | 7 | Sole tracing home; fine. |
| gob-product | 3 | Owns locate_root; grimble wraps it and crunk calls it. |
| gob-serve | 2 | Small, used by gob-cli and grimble. |
| gob-pattern | 2 | Used by gob-plan and grimble-bind only. |
| gob-fix | 1 in src (crunk) | Underused: frob and grimble do not apply fixes through it; tests elsewhere. Verify before any move. |
| gob-frameworks | 1 (crunk-check route_a11y) | Underused but single-purpose. |
| gob-term | 2 (frob-present, gob-cli) | Small, used. |
| gob-testsupport | tests only | Lacks a git helper (older ticket). |
| gob-dev | 1 | Internal dev tool. |

Not counted: gob-ir, gob-languages, gob-caps, gob-directives, gob-plan, gob-packs, gob-mdtest, gob-macros, gob-trust.

## Duplication

| Finding | Copies | Proposed owner | Ticket | Pts | Risk |
|---|---|---|---|---|---|
| blake3 hex / tagged digest helpers | about 17 across frob-ledger, mirror, evidence, frob, frob-check, release, gob-check, gob-packs, crunk-gallery, crunk-check, frob-ack | gob-text or gob-fs digest module; gob-config re-exports | 01M9NBRDEYXVA87G9GE74XJ7BZ | 3 | low |
| private git() wrappers | 9 (frob-land, frob-worktree x4, frob init, gob-dev x2, crunk-check) plus raw rev-parse/ls-files/diff calls | gob-git `Repo::git` with timeout, env, lock-retry | 01M9NBRZHGB4SMA1XS42T3QTGX | 5 | medium |
| crunk-rules design-file loaders | 6 files, no file-count cap | crunk-rules `load_dir<T>` | 01M9NBSCRNYC02A23MNS9QMR7K | 3 | low |
| crunk TOML top-level string setter | 3 (new, stamp, status) | crunk edit.rs `set_top_string` | 01M9NBVESDTTEZ5CGBDRPXGRP0 | 2 | low |
| glob-set builders and matchers | about 10 builders, 5 matchers, divergent bad-glob and separator rules | gob-walk or gob-path GlobSet | 01M9NBVKR45YGZ8C5Z3N0F3AHZ | 5 | medium-high |
| capped byte readers | 3 (grimble, frob-evidence, crunk query) | gob-fs read_regular_capped_bytes | 01M9NBVN0RCRTJ023458R0Q72V | 2 | low |
| gob-trust key write | 1 hand-rolled atomic private write plus no-clobber link | gob-fs write_atomic_private, link_no_clobber | 01M9NBVP9C433H87SNJQRWWB6D | 1 | low |
| crunk-spec parse_*_file wrappers | about 12 identical map_err wrappers | crunk-spec generic parse | none (low value) | 2 | low |

## Top 10 by payoff

1. git() wrappers into gob-git: only frob-land retries index.lock, so the other eight fail under contention.
2. Glob-set helper: one policy ends silent skip versus error drift.
3. Digest helpers: removes about 17 copies, one tag format.
4. crunk-rules load_dir: closes a missing file-count cap.
5. Capped readers (existing ticket 01M9KWY4ATNJ00GRCENFFVXEHR plus the new one).
6. line_of copies (01M9KWXWJCSHH6K2NTV2NXJTZD, about 24).
7. Test git helper (01M9KWY81SK2R8KR9HCGNZ9G03, about 99 files).
8. TOML top-level setter in crunk.
9. gob-trust key write.
10. read_optional adoption (01M9KWXX9QVYK08M7R14NMG0RW).

## Propagation

Propagates automatically today: process spawning (gob-exec), tracing (gob-log), SARIF (gob-check only), root location (gob-product), path handling (gob-path), most atomic writes (gob-fs).

Does not propagate until the tickets land: git invocation (a lock-retry fix in gob-git reaches no wrapper), digest format, glob semantics, capped reads in grimble and crunk, crunk design-file loading, gob-trust key writes.

Verified non-findings: frob-check and frob-land baseline_prune are not duplicates.
