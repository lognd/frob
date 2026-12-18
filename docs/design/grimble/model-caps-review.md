# Review packet: required-unresolved model findings (CI run 50187176611)

> **Status:** draft | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

Drafted by a builder; nothing here is approved. A separate reviewer records each approval.
Grants live in `design/caps/*.grmb` (the finding is reported at the node in `design/model.grmb`).

## CAP001, node/gob, fs.read (2 uses)

- Fix: code, no grant. `crates/gob-cli/src/tutorial_known.rs::planned_words` now reads through
  `gob_fs::read_regular_capped` (1 MiB cap); `crates/gob-product/src/baseline_cmd.rs::read_text` uses
  `gob_fs::entry_metadata` (a `symlink_metadata` wrapper) for the symlink test. Both reach the
  already-granted `crates/gob-fs/src/**` fs.read.
- Risk: low. planned-words now refuses a non-regular or oversized file; a missing file still errors.
- Approval: none beyond code review.

## CAP001, node/grimble, process.spawn (agent_review.rs:178)

- Fix: grant `may process.spawn at "crates/grimble/src/agent_review.rs::git_out"` in
  `design/caps/grimble.grmb`. A real use: `grimble approve grants --reviewer-agent` runs git through the
  gob-exec runner to read authors. A code fix is not cheap (the git call is the feature).
- Risk: low; a symbol-level pin, git only, 30 second timeout, runner allowlist.
- Approval: `grimble approve grants` for the new grimble grant.

## CAP001, node/gob_tools, process.spawn (51 uses, 17 symbols)

- Fix: grant `may process.spawn at "crates/gob-dev/src/**"` in `design/caps/gob_tools.grmb`. The node is
  the developer runner whose job is running tools; 17 symbol grants would repeat one reason and rot.
- Risk: medium-low. File-wide in one crate that already holds fs.read/fs.write/env.read at `src/**`.
  A reviewer who prefers symbol pins can use the 17 symbols the finding lists.
- Approval: `grimble approve grants` for the new gob_tools grant.

## CAP001, node/gob_tests, ffi (7 uses)

- Fix: grant `may ffi at "crates/gob-product/tests/**"` in `design/caps/gob_tools.grmb` (`extend node
  gob_tests`). The tests call no libc; the reach is `adopt`/`prune`/`crunk_check::run` into
  `gob-fs` `libc::O_NONBLOCK`, the same reason already accepted for crunk, frob and grimble tests.
- Risk: low; test code only.
- Approval: `grimble approve grants` for the new gob_tests grant.

## SYS014, frob -> gob, 2 edges (trust.rs:57, :68)

- Cause: name collision. The frob tests call `frob_cli::trust_cmd::gate`; the symbol graph resolved it to
  the bench helper `crates/gob-plan/benches/b1/mod.rs::gate`.
- Fix: code. Renamed the bench helper to `gate_ratio` (3 bench files). No widening of the flow.
- Risk: none for behavior. If the resolver still picks another `gate`, the fallback is widening
  `flow frob_on_gob` (needs review); not done.
- Approval: none.

## DRIFT001 and EXC005 (acks, not run)

These need a human or an approved reviewer agent to re-read and ack; no hash or lock was edited.
Each `frob ack` is for the listed symbol; the reviewer must read the code and the bound doc section.

EXC005 (the attested test or item changed; re-read, then ack):
- `frob ack crates/frob/src/init.rs::tests.the_driver_command_is_built_by_command_line_and_keeps_git_placeholders`
- `frob ack crates/gob-symbols/tests/it/measured.rs::PROBES`

DRIFT001 (code and bound doc diverged since the ack; the reviewer confirms the doc still matches):
- `frob ack crates/gob-rules/src/baseline.rs::Baseline` (docs/design/shared/rules.md#6-ratchet-baseline-quarantine; attr, body, doc, sig facets)
- `frob ack crates/grimble-bind/src/ack.rs::plan_ack` (binding-identity.md#53-what-an-ack-means-for-b; body)
- `frob ack crates/grimble-bind/src/drift.rs::evaluate` (binding-rules.md#6-the-drift-and-binding-rules-over-b; body, doc)
- `frob ack crates/grimble-bind/src/lib.rs::bind` (binding.md#12-the-relation-b; body, target: the doc section itself changed)

Note: acks should run after the last edit to those symbols and docs, or they drift again.

## CAP001, node/crunk, node/frob, node/grimble, ffi (CI run 50212291397)

- Fix: three file-level grants, one per node, in `design/caps/{crunk,frob,grimble}.grmb`:
  `may ffi at "crates/<node>/tests/it/tutorial.rs"`. The tutorial tests call `gob_cli::tutorial_known`,
  which reads through `gob_fs::read_regular_capped`; its capped open sets `O_NONBLOCK`
  (`crates/gob-fs/src/ensure.rs:161`). The tests call no libc. A code fix is not cheap: the read is the feature.
- Risk: low; one test file per node, the same reason already accepted for the neighbouring test grants.
- Approval: `grimble approve grants` for the three new grants.

## DUP002 (generated rule indexes)

- Fix: code, no grant. `crates/grimble-arch/src/dup.rs::table_regions` now treats runs of `pub mod x;` and
  `rule_set! { .. }` bodies as tables (like same-shape enums), since each rule crate's generated index
  lists its own rules by construction and `rule_crate!` already holds the shared logic.
- Risk: low; only non-exact clones lying wholly inside such a list are dropped.
- Approval: none beyond code review.
