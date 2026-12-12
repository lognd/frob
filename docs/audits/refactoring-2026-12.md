# Refactoring audit, December 2026

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** contributor

An audit of the `crates/*` workspace for duplicated logic, oversized code, underused public
facilities and re-implementations of what a shared crate already offers. Each finding was checked
by reading the code; sizes come from a function-length scan of formatted sources and were not
re-measured by `grimble` (the default `large_lines` of 400 flags none of them).

## Findings

| # | Finding | Ticket | Points |
|---|---------|--------|--------|
| 1 | About 24 local `line_of` helpers re-implement `gob_text::line_of`. | 01M9KWXWJCSHH6K2NTV2NXJTZD | 2 |
| 2 | `gob_fs::read_optional` has no production caller; about 10 sites hand-roll the NotFound-to-None read. | 01M9KWXX9QVYK08M7R14NMG0RW | 3 |
| 3 | Capped file readers in the crunk crates re-implement `gob_fs::read_regular_capped`. | 01M9KWY4ATNJ00GRCENFFVXEHR | 3 |
| 4 | Ad-hoc backslash-to-slash replaces beside `gob_path::slash_text`. | 01M9KWY5KC3SJ2V3KCQDNZ5NF0 | 2 |
| 5 | A local `git` test helper is copied into about 99 files; `gob-testsupport` has none. | 01M9KWY81SK2R8KR9HCGNZ9G03 | 5 |
| 6 | `frob` and `gob-check` build scripts duplicate their `git` and `watch_head` helpers. | 01M9KWY999QE8QE6Q630V1YTEE | 2 |
| 7 | Oversized production files and functions. | 01M9KWYBDBT9NBV3Y2X4G8M1BZ | 8 |
| 8 | Low priority: per-crate io error constructors, 24 copies of `rules_index_is_fresh`, test-only seams. | 01M9KWYCXSKDW4ZB6AHZRH7BVK | 3 |

### 1. line_of

Copies sit in `gob-symbols` (`dotnet.rs`), `gob-packs` (`activation.rs`), `frob-ack` (`cmd.rs`),
`crunk` (`query.rs`), `crunk-ingest` (`parse.rs`) and `crunk-scene` (`doc.rs`). `grimble-bind` and
`grimble-check` already wrap the shared function. `crunk-rules` and `grimble-check`
(`callee_effects.rs`) use a `partition_point` variant with different semantics and are left alone.
`gob-packs` needs `gob-text` moved from a dev-dependency to a dependency, so it was not migrated here.

### 2. NotFound-to-None reads

Sites: `frob` (`trust_cmd.rs`, `init.rs`, `init/freshness_hooks.rs`, `agent/engine.rs`),
`frob-release`, `frob-tests`, `gob-config`, `grimble-model` (`args.rs`), `crunk` (`rewrite.rs`,
`snapshot.rs`) and `gob-dev` (`files.rs`). Only a `frob-check` test calls the shared function.

### 3. Capped readers

`crunk-check` `review.rs::read_capped`, `crunk-tailwind` `runtime/cache.rs::read_bounded` and
`crunk` `render_browser.rs::read_screenshot` (which checks metadata and then reads, leaving a race).
`crunk-tokens` `export/drift.rs` and `parity.rs` carry identical private `read_optional` wrappers.
`crunk-gallery` is the model usage.

### 4. Path slashes

Sites: `crunk` `rewrite.rs`, `frob-evidence` `scrub.rs`, `gob-check` `tools.rs`, `gob-symbols`
(`actions.rs`, `dotnet.rs` twice, `test_path.rs`). All already depend on `gob-path`.

### 5. Test git helper

Two variants exist: `std::process::Command` and a `gob_exec` runner. Production spawning is well
centralised in `gob-exec` (PROC001); only the two build scripts spawn directly.

### 6. Build scripts

Build scripts cannot share crate code; a path include or a small helper crate would.

### 7. Oversized code

Files, by production lines: `grimble-bind` `caps.rs` (about 4560), `gob-symbols` `rust.rs` (about
4830), `frob-evidence` `provider.rs` (about 2910), `frob-land` `land.rs` (about 2230).

Functions over 150 lines: `grimble-model` `check.rs::clause` (315, carries an `allow` for flat
dispatch), `gob-macros` `rule_attr.rs` (247), `gob-check` `pipeline.rs::pass` (241),
`grimble-model` `fold/plan.rs` (238) and `fold.rs::clause` (236), `grimble-check`
`product.rs::reports` (208) and `log/pass.rs::analyze` (205), `gob-plan` `codec.rs::put_op` (204)
and `validate.rs::references` (200), `gob-mdtest` `parse_document` (184), `grimble-bind`
`caps.rs::cap001` (178), `frob-worktree` `claim_evict.rs::evict_claim_confirming` (169). Several
are flat dispatch tables or const matches where a split buys little.

### 8. Low priority

About 16 per-crate `io` constructor helpers among 195 `pub enum *Error` types; the
`rules_index_is_fresh` test copied into 24 `rules/mod.rs` files (a `gob-rules` macro would do);
`gob_fs::write_atomic_with`, `gob_path::home_dir_with` and `validate_component` are used only by
their own tests (injectable seams, so likely intentional).

## Consolidations done

- `gob-symbols` `dotnet.rs`: the local `line_of` is gone; `parse_xml` calls `gob_text::line_of`
  (ticket 01M9KWXWJCSHH6K2NTV2NXJTZD). A new test pins the reported fault line.
- `frob` `baseline_cmd.rs::read_baseline` and `migrate_cmd.rs::read_lock` and `read_baseline` use
  `gob_fs::read_optional` (ticket 01M9KWXX9QVYK08M7R14NMG0RW). A new test shows an unreadable lock
  is an error, not a missing one.

## Method

`cargo metadata` for the dependency edges, the built `frob` and `grimble` binaries for ticketing,
and read-through of each site for the claims above.
