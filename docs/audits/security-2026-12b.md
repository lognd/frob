# Security audit, December 2026 (part b)

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user

Read-only code audit of the areas the first December audit (`security-2026-12.md`) listed as not covered: `frob-release`, the lockfile and pack manifest parsers, worktree and lease path joins, crunk render commands, and two low items that had no ticket.
Findings are ranked by severity; each cites file and line and gives a concrete scenario.
Code was read, not fuzzed. One finding has an ignored failing test.

## Findings

### 1. JS and pnpm workspace patterns can leave the repository root (Low-Medium)

Ticket 01M9KM5XK11WFN4H1N5F4B6D27. Test: `a_workspace_pattern_cannot_leave_the_root` in `crates/frob-release/src/bump_js.rs` (ignored; fails today).

- `crates/frob-release/src/bump_js.rs:245-283` (`expand`, `members`) turns `workspaces` entries from `package.json` and `pnpm-workspace.yaml` into member directories. Only a leading `./` and a trailing `/` are trimmed. `..` segments and absolute paths are not refused.
- `bump_js.rs:349-358` then reads `root.join(dir)/package.json` and plans an edit; the bump writes it back through `root.join(path)`. An absolute pattern makes `join` return the absolute path.
- Scenario: a branch or PR adds `"workspaces": ["../outside"]` (or `../*`). A maintainer runs `frob release bump` or `cut`; the new version string is written into `package.json` files next to the repository. The write is constrained (a semver string in an existing `version` and in dependency pins), but it is outside the root.
- The Cargo path is guarded (`rel002.rs:114-150` refuses absolute, `..` and non-literal globs); the JS path should share that guard or use `gob_path::RelPath`.

### 2. Presence check is a blocklist plus a TTY test (Low)

Ticket 01M9KM66J5VX7G8A3SEFQBFRBX. `crates/gob-cli/src/presence.rs:35-47`, `crates/gob-cli/src/audience.rs:8-17`.

- An attestation or grant approval is accepted when stdin and stdout are terminals and none of eight named variables is set. An agent that clears those variables and runs under a pty (`script`, `expect`, a pty library) is indistinguishable from a person. An agent whose variable is not on the list (any new tool) is also treated as a person.
- Scenario: an agent in a pty with `env -u CLAUDECODE` records an attestation that the policy reserves for a listed attester. The attester-email check (`is_listed_attester`) uses git `user.email`, which the agent can also set.
- This is the known heuristic from `security.md` 2.3. The code is correct for what it claims; the ticket is for the documented limit and for a stronger signal (a signed or out-of-band confirmation).

### 3. `terminate_frob` verifies identity weakly or not at all (Low, latent)

Ticket 01M9KM67RG482V4Q7MXKBNZ5HD. `crates/frob-land/src/lock.rs:648-678`, with the gate in `judge_holder` at `:489-557`.

- On Linux the only identity check is that `/proc/<pid>/comm` contains the substring `frob`. Any process with that substring in its name (for example `frobnicate`) passes. Between the check and `kill -KILL` the pid can be reused (TOCTOU).
- Off Linux there is no identity check at all, and on Windows `Program::Tool{"kill"}` is a Git Bash utility whose pids need not match Windows pids.
- Mitigation today: `probe_children` returns `Unknown` off Linux (`:620`), so `judge_holder` counts the holder as busy and never reaches the terminator. The exposure is therefore Linux only, and requires a stale sidecar naming a pid that has since been reused by a process whose name contains `frob`. The pid guard (0, 1, self, above `i32::MAX`) is present.
- Fix direction: compare the process start time recorded in the sidecar with the one the OS reports, and require an exact executable match; keep the non-Linux path refusing.

### 4. Pack tree digest: unbounded reads, no hardlink check on Windows (Low)

Ticket 01M9KM68K3DPRJRJ4312B70F7A. `crates/gob-packs/src/digest/mod.rs` (`hash_file`, `check_links`).

- `hash_file` reads each file whole with `fs::read`; one very large file in a pack directory is a memory denial of service for any command that loads the pack. Directory recursion has no depth bound.
- `check_links` is a no-op off unix, so hardlinks are accepted on Windows (symlinks are still refused).
- Scenario: a pack fetched from a hostile source contains a multi-gigabyte file; loading it exhausts memory before the digest can fail. Impact is local denial of service only; the digest itself is sound.

### 5. Smaller items in `frob-release` (Low / Info)

Ticket 01M9KM69HSA8SRC9N0EQ6MHH0A.

- `crates/frob-release/src/rel002.rs:136-143`: `dir/*` member expansion uses `read_dir` plus `is_file()`, which follows symlinks. A committed symlinked member directory pointing outside the root would be edited by a bump.
- `crates/frob-release/src/ci.rs:508-511`: `list_runs` interpolates `branch` unencoded into `?branch={branch}&per_page=100` for `gh api`. A configured branch containing `&` or `#` changes the query. Read-only GET, value from the project's own config.

### 6. Crunk command renderer runs a shell string from the spec (Info)

`crates/crunk-gallery/src/render/command.rs:64-71`. The command is `sh -c <command from crunk.toml>`. This is by design and the report carries `TRUST_NOTICE` (`render/mod.rs:33`), but there is no gate: rendering an untrusted checkout executes its code. `cwd` is confined (`command_cwd`, tested). Recorded so it is a conscious decision; no ticket.

## Reviewed and found sound

- Version string injection (`frob-release`): every bumper validates the version with `semver::Version::parse` (`bump.rs:375,462`, `bump_js.rs:326`, `bump_more.rs:61`), so only `[0-9A-Za-z.+-]` reaches TOML, JSON, XML or text edits. Cargo edits go through `toml_edit`. Edits are written atomically and restored on failure.
- Command execution in `frob-release`: `cargo update`, `gh api` and git run with argv and no shell; `gh_api` uses an environment allowlist (`ci.rs:355-408`); owner and repo are validated (`ci.rs:103-148`). Tags are made in process through gix with `MustNotExist`, which validates ref names. The cut precheck order is sound.
- Pack manifest and lock parsing (`gob-packs`): `manifest.rs` is size bounded, ASCII only, `deny_unknown_fields`, with count limits; `validate.rs:64-78` rejects absolute paths, `\`, `:`, `.` and `..` segments. The digest walk uses `symlink_metadata` and refuses symlinks and special files; `loader/read.rs` caps text reads at 4 MiB and glob depth at 16. Lock reads are size and UTF-8 checked (`lock/io.rs`).
- `frob.lock` parsing (`gob-lock/src/file.rs`): `read_regular_capped`, version checks, duplicate-row detection.
- `frob-land/src/lockfile.rs`: resolve globs come from the committed base config through a capped blob read; git is invoked with `--`; only `Cargo.lock` is auto-resolved.
- Worktree and lease paths: lease files are keyed by a typed ticket id (`frob-lease/src/store.rs:253,534`), so no free text reaches a join. Worktree names come from the handle or an explicit user path (`frob-worktree/src/work.rs:716-760`); a configured `[worktree] dir` is operator config. `shared_target.rs` sanitizes the toolchain key and rejects an all-dot result; the build-directory link is created under the git common dir.
- Crunk: spec ids are limited to `[a-z0-9._-]` without `..` (`crunk-spec/src/validate.rs:882`) and re-checked per cell (`render/mod.rs:279`), so output and review paths cannot traverse.

## Not covered

- Dynamic or fuzz testing of any parser; the test in finding 1 is the only executed check.
- `crunk-tailwind` and `crunk-ingest` subprocess handling beyond the render command path.
- `frob-worktree` garbage collection (`gc/pass.rs`, `gc/removing.rs`) jail logic, read only by grep.
- `gob-lock` `save` and the non-atomic `gob-packs` lock write (`lock/io.rs`): a crash can leave a truncated lock file, which then fails closed on read.
