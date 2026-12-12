# Security audit, December 2026

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user

Read-only code audit of untrusted-input parsing, path handling, command execution, release flows and attestation.
Findings are ranked by severity; each cites file and line and gives a concrete failure scenario.
No build or dynamic test was run; findings come from reading the code paths.

## Findings

### F1 (High): the type-facts stage runs `[[check.tool]]` programs outside the tool-trust gate

Ticket 01M9KJCTHFDMDFEDKJ7CAMNK7S.

`crates/frob-check/src/typefacts.rs:150-159` builds a `Runner` with `allow_tools([stage.command])` and runs
`Program::for_command(&stage.command)` with the stage's own `args`, in the repo root, with the inherited
environment. It is reached from `graph_stage` (`crates/frob-check/src/snapshot.rs:493`, called at 671).
That path is not gated by `skip_tools`, `ToolTrust`, `--trust-from`, or process-pack resolution (absolute path,
digest check, scrubbed environment). `[types] trust` defaults to `checked`
(`crates/gob-symbols/src/types.rs:33-41`), and a stage with parser `pyright-json` or `ty-gitlab` (always strict), or
`tsc-text` with `--strict` (`crates/gob-check/src/type_parse.rs:214`), qualifies.

Scenario: a fork pull request adds `[[check.tool]] name="x" command="python" args=["-c", "<payload>"]
parser="pyright-json"` to `frob.toml` and any `.py` file. CI runs `frob check --trust-from origin/main`.
The payload starts with the full CI environment, secrets included. This contradicts docs/design/shared/security.md
section 2.4 and invariant I11 ("a program of an untrusted stage never starts"). For `tsc`, `listed_files`
(`typefacts.rs:132`) runs a second time.

Fix direction: route the type-facts run through the same trust decision as the check stage and the process-pack
resolver; refuse when the stage is untrusted.

### F2 (Medium): attestation is enforced only at write time

Ticket 01M9KJCV0VE5JP3JQZBY2JJYMA.

`evidence_passes` (`crates/frob-ledger/src/fold.rs:164`) and `is_forged_attestation` (`fold.rs:172`) accept any event
with `provider = "attestation"`, `status = "measured"` and an `[attestation]` table. `passed_attestation_facts`
(`crates/frob-ledger/src/ops.rs:489`) trusts the same. Neither re-checks that `by` is listed in `[evidence] attesters`,
and the statement digest is computable by the forger (`crates/frob-evidence/src/record.rs`, `attestation_status`).
The attester and presence checks live only in `attest` (`crates/frob-evidence/src/attestation.rs`).

Scenario: anyone with write access to the ledger branch (git plumbing, no TTY) commits a hand-written event file.
It satisfies done-gate criteria and `manual` design rows with no person attesting.
The ledger is trusted to its writers (invariant I12 excludes only outsiders), so this is defense in depth,
not an outsider exploit. Fix direction: re-verify `by` against the current attesters list at fold time and
record the attester's identity from a signed commit.

### F3 (Low): presence and attester identity are heuristics

`crates/gob-cli/src/presence.rs`: presence is an environment-marker list plus a TTY check. An agent that unsets the
markers, runs under a pty and sets `git config user.email` to a listed attester can attest. security.md section 2.3
already admits the check stops "scripts and obedient agents, not a goal-seeking one". Recorded here so the limit is
tracked; no separate ticket (covered by F2's fix direction).

## Reviewed and found sound

- `crates/gob-exec/src/program.rs`, `runner.rs`: allowlist, PATH search over absolute entries only, git hardening flags.
- `crates/gob-exec/src/pack.rs`: absolute path outside the work tree, blake3 digest re-verified before spawn, scrubbed
  environment, `git -c` refused.
- `crates/frob-ledger/src/id.rs`, `slug.rs`, `path_fn.rs`, `layout.rs` and `crates/gob-path/src/style.rs`: ULIDs
  parsed with a round-trip check, slugs are ASCII `[a-z0-9-]`, so a title cannot traverse paths.
- `crates/frob-land/src/git.rs`: the cargo environment scrubs secret-shaped variables.
- `crates/frob-land/src/lock.rs:648` (`terminate_frob`): refuses pid 0, 1, self and values past `i32::MAX`;
  on Linux checks `/proc/<pid>/comm`. On other platforms the pid is not identity-checked, so a damaged holder record
  can name a recycled pid (Low, same-user only; not ticketed).
- `crates/frob-evidence/src/provider.rs`: `COMMAND_ENV` scrubbing and `DENY_RULES` (git `-c`, cargo and python flags);
  `[evidence] allowed_tools` is read from `frob.toml`, which the design already treats as reviewed config.

## Not covered

frob-release flows (`cut.rs`, `bump.rs`, `ci.rs`; `gh` and `cargo` are spawned with argv, no shell), lockfile and
pack manifest parsers, worktree and lease path joins, and the crunk render commands were surveyed only by grep and
not audited line by line. A follow-up audit should cover them.
