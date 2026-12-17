# Keep the ledger on its own branch

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user

How-to (Diataxis: task). With `ref_mode = "trunk"` frob commits ledger events to your code
branch, so every ticket write is a commit there. With the ticket branch the
ledger lives on a separate orphan branch, `frob-tickets`: ledger writes never
touch any checkout's index or work tree, and code branches stay code-only (no
ledger-only commits, no ticket-tree merge conflicts on pull requests). The
design is in [../design/frob/tickets.md](../design/frob/tickets.md) section 2.1.

See also [hooks.md](hooks.md#freshness-hooks) and [quickstart.md](quickstart.md).

Every `sh` block below is run against a real repository by
`crates/frob/tests/it/doc_commands.rs`. They assume a POSIX shell; on Windows see
[On Windows (PowerShell)](#on-windows-powershell).

## Set it up

Start from a repository where `frob init` has run and the config is committed:

```sh
mkdir demo && cd demo
git init -b main
mkdir src
printf '[package]\nname = "calc"\nversion = "0.1.0"\nedition = "2021"\n' > Cargo.toml
printf 'pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n' > src/lib.rs
printf 'target/\n.frob/\n' > .gitignore
git add -A && git commit -m "init"
frob init
git add -A && git commit -m "chore: frob init"
```

`ref_mode = "orphan"`, the default, means "write the ledger to the branch named
by `[tickets] branch` (default `frob-tickets`)"; `[tickets] ref` stays your code
base branch, the one `frob work` branches from and `frob land` advances. `frob
init` writes `ref_mode` explicitly and creates the branch, so there is nothing
more to switch on. `frob ticket branch init` is safe to run again; it creates
the branch only when it is missing and otherwise reports `already`:

```sh
frob ticket branch init
git status --short
```

To keep the ledger on your code branch instead (the layout before the default
changed), set `ref_mode = "trunk"` in `frob.toml` and commit it:

```toml
[tickets]
ref_mode = "trunk"
```

A repository on trunk moves to the ticket branch by setting `ref_mode =
"orphan"` (or deleting the line), running `frob ticket branch init`, and
committing the config change.

A repository created before the default changed and never given a `ref_mode`
now reads as orphan; `frob doctor` warns when `tickets/` is still on the code
branch, and `ref_mode = "trunk"` under `[tickets]` keeps the old layout.

`ticket branch init` creates the root commit of `frob-tickets` through
plumbing, so your checkout is untouched. It also commits the branch's
`.gitattributes`, which routes ticket files to the frob merge driver. Run
`frob init` in every clone so the driver itself is configured.

In a fresh or shallow clone, and in a CI checkout, the local `frob-tickets`
branch does not exist yet. `frob work` and the other worktree verbs create it
from `origin/frob-tickets` (fetching it when needed) before opening the ledger,
so no manual step is required. CI runs `.github/scripts/ensure-ledger-refs.sh`,
which makes the code base ref and, in orphan mode, the ticket branch local.

goway refuses a `with_refs` entry that does not exist locally, so
`goway.toml` lists `refs/heads/frob-tickets` and
`refs/remotes/origin/frob-tickets` only once the repository has flipped to
orphan mode; a test in `crates/frob/tests/it/ticket_branch_refs.rs` fails when
the flip lands without them.

## Use it

Everything works as before; only the storage moved:

```sh
frob ticket new --title "Add multiply" --scope 'src/**' --points 2 \
    --standalone --reason "a one-person demo has no epic" \
    --acceptance "Given two numbers, when mul runs, then it returns their product"
frob work ~Q5FEE2P
git -C ../demo-wt/Q5FEE2P ls-tree --name-only HEAD
git ls-tree -r --name-only frob-tickets
frob ticket doctor
```

The worktree is built from the code base branch, so it holds code and
`frob.toml`; the ticket file is at `_unfiled/<slug>.md` (or under its epic's
directory) on `frob-tickets`, its events under `.events/<ULID>/`.

To get a link you can paste, run `frob ticket url ~Q5FEE2P`. It prints the
blob URL of the ticket file at its current path on `frob-tickets` (built
from the `origin` remote) and, when the ticket is mirrored, the URL of its
issue. The path changes when a ticket moves to another epic, so print the
URL again instead of keeping an old one.

`frob ticket reindex` also writes the permanent lookup `indexes/by-id/<xx>.md`
(`<xx>` is the two ULID characters after the time part). Each ticket is on
exactly one page, with its ULID, handle, title and current path, so an id
can always be found even after its file moves.

It also writes `GLOSSARY.md`, the fields, states, links and handle rules of this
repository, rendered from its effective configuration (for example
`[tickets] handle_min_len`) and the ticket schema, never from the defaults.
<!-- frob:ticket 01M3ZX86CE8WDE9PJHNS90ZNMR -->

`frob ticket reindex --code-readme` rewrites only the region of the code
repository's `README.md` between the `GENERATED by frob: BEGIN tickets` and `END tickets`
markers: the branch link, the three commands and, when an `origin` remote
exists, the tracker link. With `--check` a hand edit inside the region is
reported as stale (the message is tagged GEN001; it comes from `reindex`, not from `frob check`, so
`frob explain GEN001` has no page) and nothing is written.
<!-- frob:ticket 01M3ZX87403VR4YVK4QMJ7KPBV -->

## On Windows (PowerShell)

The `sh` blocks assume bash or zsh (or Git Bash, or WSL). The `frob` and `git` commands are
identical in PowerShell; only the setup lines differ:

```powershell
mkdir demo; cd demo
git init -b main
mkdir src
@'
[package]
name = "calc"
version = "0.1.0"
edition = "2021"
'@ | Set-Content Cargo.toml -Encoding ascii
@'
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
'@ | Set-Content src/lib.rs -Encoding ascii
@'
target/
.frob/
'@ | Set-Content .gitignore -Encoding ascii
git add -A; git commit -m "init"
frob init
git add -A; git commit -m "chore: frob init"

# orphan is the default; this only confirms the branch exists
frob ticket branch init

# to keep the ledger on the code branch instead
(Get-Content frob.toml) -replace 'ref_mode = "orphan"', 'ref_mode = "trunk"' | Set-Content frob.toml -Encoding ascii
```

## Commit volume

Each ledger verb makes exactly one ledger commit, however many events it
writes (an `update` plus its comment is one commit, and a batch close is one
commit for all its tickets). With `ref_mode = "orphan"` those commits go to
`frob-tickets`, so a code branch on which you work any number of tickets
carries no ledger commits at all: its history is code only, and a pull request
from it never conflicts on ticket files. With `ref_mode = "trunk"` (the old default)
the same commits land on the trunk branch instead.

## Push, clone and CI

Push the ledger with the code: `git push origin main frob-tickets`. A fresh
clone gets the branch with the rest of the heads, but frob reads
`refs/heads/frob-tickets`, a local branch. After cloning (and in CI, whose
checkout creates no local branches) run `frob init`, or `frob ticket doctor
--fix`, or `frob ticket branch init`: each creates the local branch from
`origin`'s `frob-tickets` instead of forking a fresh orphan. A shallow or
single-branch clone is handled too: frob fetches just that branch (depth 1
when the clone is shallow). When `origin` has no such branch a fresh orphan is
created; when `origin` cannot be reached the verb refuses with
`E-TICKET-BRANCH-REMOTE-UNREACHABLE` rather than risk forking the ledger.
Without `--fix`, `frob ticket doctor` reports a missing local branch as
`E-DOCTOR-TICKET-BRANCH-MISSING`.

In GitHub Actions put `frob init` right after `actions/checkout`, before
`frob check`, or the TICK rules cannot read the ledger. Protect
`frob-tickets` against force pushes on the hosting side.

## Moving an existing ledger

A repository that still has a legacy `tickets/` directory on the code branch moves them with
`frob ticket migrate --to-branch` (see
[../design/frob/tickets.md](../design/frob/tickets.md) section 2.3). The migration
is a one-shot, verified copy that keeps every ULID and event id. It only copies: it does
not change `frob.toml` or remove `tickets/`. After it succeeds, set
`[tickets] ref_mode = "orphan"` in `frob.toml`, remove the legacy `tickets/` directory,
commit both, then run `frob ticket doctor`. Until `ref_mode` is switched frob keeps reading
the old directory, and the command says so in its warnings.

## Readiness audit for the orphan flip

Under `ref_mode = "orphan"` nothing reads a `tickets/` directory from the work
tree. The audit found only path classifiers (diff-path prefixes such as
`INTERNAL_PREFIXES` in `frob-pm`, `is_frob_owned` in `frob-check`, `Roles` in
`gob-walk`, `plan-jobs.py` in CI); they match nothing in orphan mode and are
harmless. Every ledger reader goes through the ledger API (branch or dir), and
`frob check`, `ticket reindex` and `frob land` already branch on the mode.
`crates/frob/tests/it/orphan_readiness.rs` pins this on an orphan fixture.

## Background check after each commit

`frob work` installs a `post-commit` hook in the repository's shared hooks directory. After a commit on a `ticket/<handle>` branch of a linked worktree it starts `frob check --ticket ~<handle>` detached, so the memoised tool-stage results (`<git common dir>/frob/check-results`) are warm when you run `check` or `land`. The background run is marked speculative (`FROB_SPECULATIVE_CHECK=1`): an explicit `frob check` started while it is still running waits for it to finish (up to 15 minutes) instead of failing with `E-CHECK-CONCURRENT`, and a speculative run never waits for anyone. The hook ignores the main checkout and other branches, set `FROB_NO_SPECULATIVE_CHECK=1` to disable it, and an existing hook that frob did not write is left untouched.

Why this exists: see the ledger card in [why/frob.md](../why/frob.md#the-ticket-ledger).
