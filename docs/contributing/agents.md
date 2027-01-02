# Agent ground rules

> **Status:** current | **Owner:** frob | **Decisions:** D36 | **Audience:** agents

How-to (Diataxis: task). The rules an implementer agent follows in this repository. The state
log and dispatch tables of the milestone-1 build are gone; the history is in the ledger and in
`git log`.

## Workflow

- Tickets are driven by the `frob` binary (`frob ticket ...`, `frob work`, `frob land`); never
  hand-edit the ledger (the `frob-tickets` branch). Ticket handles are `~` plus the unique suffix of the ULID.
- One worktree per ticket: `frob work <handle>` takes the lease and creates `../frob-wt/<id>` on
  branch `ticket/<id>`. Work only inside it and only inside the lease scope; widen with
  `frob lease widen <handle> --glob <path>` when SCOPE001 fires. The `frob work` output lists, under
  Briefing, units that usually change with your scope (co-change, a hint and never a gate); if one
  belongs in the ticket, widen the lease or file a follow-up (`frob refactor list --cochange` lists all pairs).
- Verify with `frob test run --base staging` and `frob check --ticket <handle>`, bind evidence
  with `frob ticket evidence add`, and let the coordinator run `frob land`. Do not pre-merge
  staging by hand except as the ticket asks.
- A done-report cites the design section it implements and records any deviation as a
  decision-log proposal in [../design/README.md](../design/README.md).

See also [quickstart.md](../guides/quickstart.md) for the loop end to end and
[hooks.md](../guides/hooks.md#claude-code-hooks) for the agent hooks.

## Rust rules

- Deny `missing_docs` and the clippy doc lints; one-line docstring on every public symbol.
- Fallible operations return `Result` with typed error sets; `tracing`, not `println!`, outside
  renderers (clippy denies `print_stdout`, `print_stderr`, `dbg_macro`); no `std::process` outside `gob-git` and `gob-exec`.
- Test with `cargo nextest`; `insta` snapshots; markdown corpora through `gob-mdtest`.

## Commits and files

- Conventional commit format, imperative summary of at most 72 characters, no `Co-Authored-By`
  line, ASCII only in every file.
- Docs in `docs/` are normative; notes under `notes/` are frozen evidence and are never edited
  after their decision lands (see [../../notes/README.md](../../notes/README.md)).
- Every doc under `docs/` opens, right under the `# Title`, with one header line that renders as a compact block: `> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** contributor` (DOC003 checks the status word). The older plain form, one `Key: value` line per key, is still accepted but new docs use the blockquote.
- Moved or removed docs: fix the inbound links in the same change (DOC002 names every broken one). `frob doc remap` rewrites references from a `docs/MOVED.toml` map for adopters that keep one; this repository does not.

## Build hygiene

- Build one crate at a time with two jobs (`CARGO_BUILD_JOBS=2 cargo <verb> -j2 -p <crate>`),
  never the whole workspace, and prefer the release binary for `frob` itself.
- `frob check` and `frob land` export one `CARGO_TARGET_DIR` per toolchain to their cargo stages:
  `<git common dir>/frob/cargo-target/<toolchain>`, shared by every worktree and the land
  checkout, so a second worktree reuses the first one's cargo fingerprints (source mtimes are
  normalized when a worktree is created). The toolchain comes from `RUSTUP_TOOLCHAIN`, else
  `rust-toolchain.toml`, else `default`; cargo keeps `debug/` and `release/` apart inside it.
  An explicit `CARGO_TARGET_DIR` is never overridden, and `[worktree] shared_target = false`
  keeps each checkout's own `target/`. For a warm build per builder, set `[worktree] target_slots = N`:
  each checkout then reuses one of N persistent targets (`frob/target-slots/<toolchain>/slot-K`)
  across tickets, a full pool falls back to the shared target, and abandoned slots are swept
  after `target_slot_stale_days`.
