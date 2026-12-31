# The development loop

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** contributor

How-to guide (Diataxis: task). How to keep the edit-check-land loop of this repository fast: what to run
before a push, how to tell that the binary you run is stale, and how to work in several worktrees at once
without exhausting the machine. The ticket steps themselves are in [CONTRIBUTING.md](../../CONTRIBUTING.md).

## What each check costs

Measured on a 16 GB Windows machine with a prebuilt debug binary, on a fresh clone with a cold cache
on a shared, busy machine, so treat the numbers as rough:

| Run | Wall time | Notes |
| --- | --- | --- |
| `frob check --skip-tools`, cold cache | 9m31s | About 800-900 MB. `file-rules` 186 s, `repo:cov001` 135 s, `error-flow` 48 s, `repo:ledger` 38 s, `repo:pm037` plus `repo:pm038` 29 s (two `grimble graph show` runs). |
| `frob check --skip-tools`, warm cache | 2m57s | After the single `grimble graph show` run and the one-walk COV001. `error-flow` (48 s) and `repo:test001` (21 s) now dominate. |
| `frob check --ticket <handle> --skip-tools --base HEAD~1` | 3m51s | Measured before those two fixes. It still builds the whole graph (13 s), links error flow (55 s) and runs the repo-wide rules. |

The scoped check narrows the findings, not the whole-repo stages, so it saves less than you would expect.
The warm and scoped rows are not like for like (cache state and fixes differ).

Rule of thumb: run the scoped check while you work, the full check once before you hand work over, and
let CI run the tool stages.

## Pre-push: the scoped check

```text
frob check --ticket <handle> --skip-tools
```

`--ticket` limits the per-file rules to the ticket's lease files plus `[check] ticket_hops` hops of
dependents (callers, through the symbol graph; an edge it cannot resolve widens the set, never narrows
it). `--skip-tools` leaves out the `[[check.tool]]` stages (rustfmt, clippy, generated-file freshness),
which cargo runs better on their own: `cargo fmt --all`, `cargo dev gen all --check` and
`cargo clippy -p <crate>`. A ticket-less run, such as in a scratch branch, has no scoped form; use the
full check.

The cone is not taken on trust: the `cone-compare` CI job replays the newest lands with the scoped and
the full check and fails when the scoped check missed a finding the full check reports
([build-test-ci.md](../design/shared/build-test-ci.md), "Fast lands"). A green scoped check can still
miss findings that only a whole-repository rule sees (for example a rule that compares two crates that
neither the lease nor its dependents include), so the full check remains the last word before landing.

## The structural tests

Some tests read this repository and compare it with a list: every rule has a page, every verb is in
the command inventory, a call is allowed only where the table says so. They go red when a change
touches the list or the repository and not the code under test, so run them on their own before you
hand work over:

```text
cargo structure
```

The alias runs `cargo nextest run --profile structure` over the eleven crates that hold them (`-p`,
because a profile limits what runs, not what is compiled). The profile is in `.config/nextest.toml`
and the crate list in `.cargo/config.toml`. A new structural test goes into a module called
`structure`, which the profile picks up without a list. A structural test outside the group that turns
a full run red is moved into the group by the repair, in the same commit.

## Is my binary stale?

A binary that is older than the code it checks hides findings and lets CI catch what the local run
missed. `frob check` warns first, in the envelope's `warnings` (and on stderr in text mode), in two cases:

- the binary was built from a commit other than the checkout's HEAD (`this frob binary is STALE`);
- a cargo-built binary (one that lives under a `target/` directory) is older than a Rust source under
  `crates/*/src` of the frob source tree it runs in (`this frob binary is OLDER than the sources`).
  This catches uncommitted edits and a `target/debug/frob` of another checkout run in a worktree.
  Installed and released binaries are exempt, since their file time says nothing about the tree.

Rebuild with `cargo build -p frob-cli` (see the next section for the memory-safe form).

## Working in several worktrees at once

Each ticket gets its own worktree (`frob work <handle>`), and several can run at once. Builds are what
hurt: one full dependency build needs several GB, and a `frob check` about 800 MB.

- **Private target directory.** Give each worktree its own build output:
  `CARGO_TARGET_DIR=<worktree>/target-private CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 cargo build -j 2 -p <crate>`.
  If you use sccache, also set `SCCACHE_BASEDIRS=C:/t` (the common parent of your worktrees): it lets sccache hit across worktrees (measured: second-worktree misses fell from 107 to 28 on a 4-crate check) and takes effect only when the sccache server starts.
  A target shared by worktrees mixes artifacts of different trees and gives stale-artifact failures. Work on one crate (`-p`),
  never the whole workspace. Delete `target-private` before you hand the worktree over: `frob check`
  reports it (READ001). (`frob check` and `frob land` export their own shared `CARGO_TARGET_DIR` to the
  cargo stages they run, see [agents.md](agents.md); that one is theirs, not yours.)
- **Cargo slot lock.** Several cargo runs at once exhaust memory. Take one of N slots before every cargo
  run, with an atomic `mkdir` as the lock (it works the same in Git Bash, Linux and macOS):

  ```sh
  #!/usr/bin/env bash
  # cargo-slot.sh <cargo args...>: run cargo holding one of two global build slots.
  L=${TMPDIR:-/tmp}/cargo-slots; mkdir -p "$L"
  while :; do
    for i in 1 2; do
      if mkdir "$L/slot$i" 2>/dev/null; then
        trap 'rmdir "$L/slot'$i'"' EXIT
        cargo "$@"; exit $?
      fi
      # reclaim a slot older than 90 minutes (a crashed holder)
      [ -n "$(find "$L/slot$i" -maxdepth 0 -mmin +90 2>/dev/null)" ] && rmdir "$L/slot$i" 2>/dev/null
    done
    sleep 10
  done
  ```

  Pick N from RAM (two slots on 16 GB). Run the full `frob check` once at the end, not in a loop.
- **Landing order.** Land branches one at a time, smallest cone first, and re-verify after each:
  `frob land <handle>` merges onto the base, so a branch landed second sees the first one's changes. If
  two branches touch the same files, land the one the other depends on first and rebase the second
  onto the new base (`git rebase experimental`) before it lands; `frob land --dry-run` shows what
  would change. For a batch with no overlap, `frob land --train` batches and orders them for you
  ([build-test-ci.md](../design/shared/build-test-ci.md), "Fast lands (land train)"). Cherry-picking
  a branch by hand skips the lease and evidence re-check; do it only when `frob land` cannot.
- **Attribution grep.** Commits in this repository carry no `Co-Authored-By` trailer and no
  "generated with" line ([agents.md](agents.md)). Before you hand a branch over:

  ```sh
  git log -20 --format=%B | grep -ci "co-authored\|generated with"
  ```

  prints 0 when the branch is clean. Run it again after a rebase or a cherry-pick, which keep the
  original message.
