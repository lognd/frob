# Quickstart: from `frob init` to a landed ticket

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user

Tutorial (Diataxis: learning). You will take one change through the whole frob
loop in a throwaway repository: init, plan, lease, change, test, bind evidence,
check, land, and look at the board and the release status. It takes about ten
minutes and needs `git`, `frob` ([install](../../README.md#install)) and
`cargo` with `cargo-nextest` (the example is a tiny Rust crate; frob also runs
pytest, vitest and jest, and `frob doctor --text` lists the Rust, Python and node toolchains it found; it does not yet probe vitest or jest).

Prefer the terminal? `frob tutorial` prints the same ideas as short topics, offline, each ending in the next command to run.

Every command block below marked `sh` is run against a real repository by the
test `crates/frob/tests/it/doc_commands.rs`, so it stays true. They assume a
POSIX shell; on Windows see [On Windows (PowerShell)](#on-windows-powershell). Handles such as
`~Q5FEE2P` are generated per ticket; in your repository, use the one
`frob ticket new` prints.

## Words you need

Ticket, handle, category, scope, lease, criterion, evidence and ledger are defined
in [the glossary](../glossary.md#short-definitions). In short: a **ticket** is a unit of work
whose **scope** (file globs) a **lease** protects; its **criteria** must each be bound to
**evidence** before it closes; the **ledger** is the event files frob commits itself.

## 1. Make a repository

```sh
mkdir demo && cd demo
git init -b main
mkdir src
printf '[package]\nname = "calc"\nversion = "0.1.0"\nedition = "2021"\n' > Cargo.toml
printf '/// Add two numbers.\npub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n\n#[cfg(test)]\nmod add_tests {\n    #[test]\n    fn add_adds() {\n        assert_eq!(super::add(2, 3), 5);\n    }\n}\n' > src/lib.rs
printf 'target/\n.frob/\n' > .gitignore
cargo generate-lockfile
git add -A && git commit -m "init"
```

The example is written to pass frob's default rules: every public function has a doc
comment (DOC001) and is reached by a test (COV001). Keep that in mind when you try frob on
your own code: a new public function without either fails `frob check` at the default
severity.

## 2. Initialise frob

```sh
frob init
git add -A && git commit -m "chore: frob init"
```

`init` is safe to repeat. It writes `frob.toml` with every knob at its default,
a `.gitattributes` line for the ledger merge driver, and an ignore for the
`.frob/` cache. Commit all of it. `frob doctor` reports toolchain, git, config
and ledger health at any time.

The base branch (`main` here) is detected; `frob check` compares against it.

### Optional: coding-agent onboarding

```sh
frob init --agent
```

writes `.claude/settings.json`: the frob MCP server (`frob serve`, under
`mcpServers.frob`; the absolute path of the running frob when `PATH` does not
find it) and a `permissions.allow` list for the read-only verbs
(`ticket show|list [--doable]`, `lease list`, `board show`, `check`, `status --view stats`, `doctor`,
`explain`, `config show`, `agent status`, `next`, `tutorial`). It only merges: unrelated keys, other
servers and your own `mcpServers.frob` entry are kept, entries are never
duplicated, and a second run changes nothing. A file that is not valid JSON (or
has the wrong shape) is refused and left untouched. `--dry-run` writes nothing.
It also keeps a short frob block between `<!-- frob:agent-begin -->` and
`<!-- frob:agent-end -->` in `AGENTS.md` and `CLAUDE.md` (created when absent),
so a later agent session starts with `frob next --json`; a rerun replaces only
that block, never your own text. Its next step is `frob agent install`, which
registers the session hooks, until they are registered.
See [hooks.md](hooks.md#claude-code-hooks) for the hook scripts.


## 3. Plan: a cycle and a ticket

A cycle is a time box with a capacity in story points. Create one that contains
today, then a ticket with a scope, points and one acceptance criterion. Replace
`<today>` with today's date and `<today+7>` with the date a week later, both as
`YYYY-MM-DD` (for example `date +%F` prints today in bash, and `date -d '+7 days' +%F` a week
later with GNU date; BSD and macOS use `date -v+7d +%F`). The commands assume
a bash-like shell:

```sh
frob cycle new --start <today> --end <today+7> --goal "first cycle" --capacity 8
frob ticket new --title "Add multiply" --scope 'src/**' --points 2 --label no-story \
    --standalone --reason "a one-person demo has no epic" \
    --body "A one-person demo has no story hierarchy." \
    --acceptance "Given two numbers, when mul runs, then it returns their product"
```

`ticket new` refuses a ticket with no acceptance criterion, and one with neither `--parent` nor
`--standalone --reason TEXT` (epics, and chore and docs tickets for the criterion, are exempt).
The `no-story` label and the body say why the ticket has no parent story; without them rule
PM007 reports a user-visible task that is not under a story. Note the handle in the output (here `~Q5FEE2P`); substitute your own handle by hand in
the commands below. Put the ticket in the cycle:

```sh
frob cycle assign ~Q5FEE2P
frob ticket list
```

Do not put `changelog.d/**` in a scope; fragments are always allowed.

To file a ticket meant for newcomers, add `--good-first`: it labels the ticket `good-first` and
appends a `## Start here` scaffold (files to read first, the test command, who to ask) to the
body. Fill the scaffold in before handing the ticket off; `frob ticket new --help` is the
authoritative description of the flag.

```text
frob ticket new --title "Fix a typo in the quickstart" --type docs --good-first \
    --standalone --reason "one-off fix"
```

## 4. Lease the ticket and make the change

```sh
frob work ~Q5FEE2P
```

`work` creates a branch `ticket/Q5FEE2P` and a worktree, by default in a
sibling directory `../<repo>-wt/Q5FEE2P` (set `[worktree] dir` in `frob.toml`
to move it; a sandboxed editor that may only write inside the project cannot
use the default). A `dir` inside the repository (for example `dir = ".wt"`;
relative paths resolve against the primary checkout and `{repo}` is
substituted) works too: `work` adds an anchored line for it to the repository's
`.git/info/exclude` unless `.gitignore` already names it, so git never offers the
worktrees as untracked files. A `dir` outside the repository adds no line. The JSON output names the path. Move there; the ticket is now
in-progress and its scope is leased:

```sh
cd ../demo-wt/Q5FEE2P
printf '\n/// Multiply two numbers.\npub fn mul(a: i32, b: i32) -> i32 {\n    a * b\n}\n\n#[cfg(test)]\nmod mul_tests {\n    #[test]\n    fn mul_multiplies() {\n        assert_eq!(super::mul(2, 3), 6);\n    }\n}\n' >> src/lib.rs
git add -A && git commit -m "feat(calc): add mul"
```

Editing a file outside the leased globs makes `frob check --ticket` fail with
SCOPE001; widen the lease with `frob lease widen ~Q5FEE2P --glob PATH` (or
`frob ticket update ~Q5FEE2P --add-scope GLOB` to change the ticket scope).

## 5. Run only the tests the change reaches

```sh
frob test run --base main
```

`test` maps the files changed since the base to the tests that reach them, runs
exactly those, and records the run as evidence on the ticket. It does not
choose which criterion the run proves; you bind that next. Tests run from the
repository root, so a Rust crate in a subdirectory needs a `Cargo.toml`
workspace at the root. A python project works the same way with pytest.
After a `--base` run the changed files get a fresh mtime, so a later cargo build
in the same (possibly shared-target) worktree recompiles them instead of
trusting fingerprints from the run.

## 6. Bind evidence to the criterion

```sh
frob ticket evidence add ~Q5FEE2P --provider nextest --ref "mul_multiplies" --accepts 1
frob ticket show ~Q5FEE2P --format md
```

`--accepts 1` binds the measurement to criterion 1. The `md` view lists
the criteria as `[bound]` or `[unbound]`. Other providers are `nextest`,
`pytest`, `vitest`, `jest`, `dotnet`, `file` and `attestation` (see `frob ticket evidence add --help`). `command` runs a tool
named in `[evidence] allowed_tools` (by default `cargo`, `git`, `pytest`, `vitest`, `jest`, `dotnet` and `python`; `python3` is not). The allowlist matches the program name, and refuses the flags that run arbitrary code or inject config (`git -c`, `--config-env`, `--exec-path`, `--upload-pack`, `--receive-pack`; `cargo --config`; `python -c`, and `-m` other than `pytest` or `unittest`) with `E-EVIDENCE-FLAG`; other arguments pass through and a script the command names still runs, so list only tools you trust ticket authors to run.

## 7. Add the changelog fragment and check

The default definition of done (`[pm] done_requires`) wants a changelog
fragment per ticket (rule REL003), except epics and docs tickets
(`[pm] changelog_exempt_types`):

```sh
frob ticket fragment ~Q5FEE2P
git add -A && git commit -m "docs: changelog fragment"
frob check --ticket ~Q5FEE2P
```

To waive the fragment for test-only chores, opt in with
`[pm] changelog_tests_only_types = ["chore"]` (default `[]`). A listed ticket
closes without a fragment only when its branch diff against the base touches
nothing but test files; any other file in the diff keeps the fragment required.

`check --ticket` limits the report to what this ticket's diff introduced. On this
example it prints only advisory or "unresolved" lines (frob's own files have no
language adapter, so `AFFECT001` and `COV004` say they were not examined). They do
not fail the gate: exit 0 passes, 1 means findings at or above `fail_on`, 2 is
a usage error, 3 is a refusal, 4 is an internal error.

A plain `frob check` (the whole repository, not one ticket) is stricter on a brand-new
ledger: `PM032` reports fewer than three ready `good-first` tickets, and `PM033` reports a
short ready queue once a cycle has closed. Neither blocks `frob land`, which judges
only what the ticket changed; to silence `PM032` in a small repository set
`[tickets] good_first_min = 0` in `frob.toml`.

## 8. Land

Back in the primary checkout:

```sh
cd ../../demo
frob land ~Q5FEE2P
```

`land` re-checks the ticket against the base, merges the branch, closes the
ticket as done, removes the worktree and commits the ledger. It refuses, with
a remedy command, when a criterion is unbound, the check is red, the worktree
is dirty or the fragment is missing. `--dry-run` shows the plan.

## 9. Look around

```sh
frob board show
frob cycle show
frob status --view stats --section velocity
frob release status
```

`board show` shows the columns with WIP limits (default two in progress) and card
ages. `cycle close` carries unfinished work to the next cycle and records the
ratio; after three closed cycles `velocity` gives the capacity `cycle assign`
uses. `release status` reports readiness of a milestone: create one with
`frob milestone new <VERSION> --goal <text> --criterion <text>`, add an epic
with `frob milestone add <EPIC> <VERSION>` and cut with `frob release cut`.
`release cut` bumps Cargo versions only, so it fits Rust workspaces; for
frob's own release see [release.md](../contributing/release.md).

## When something is refused

Errors carry a code, the cause and a remedy command, for example
`E-DONE-CRITERIA-UNBOUND` prints the exact `frob ticket evidence add ...` to
run. `frob explain RULE` prints a rule's full page offline (through `$PAGER`,
then `less -R`, on a terminal; plainly otherwise), and an unknown id suggests the
closest ones. The pages are in [../reference/rules/](../reference/rules/). Rules of the sibling
tools are explained by those tools: `grimble explain LOG001`, `crunk explain RULE`;
`frob explain LOG001` answers with that pointer instead.

## On Windows (PowerShell)

The `sh` blocks assume bash or zsh (or Git Bash, or WSL). In Windows PowerShell 5.1
there is no `&&`, `printf` or `date +%F`; the `frob`, `git` and `cargo` commands
are identical. Replace the shell-specific lines like this and keep every other
block as written (join `a && b` as `a; b`).

```powershell
# step 1
mkdir demo; cd demo
git init -b main
mkdir src
Set-Content Cargo.toml -Encoding ascii @'
[package]
name = "calc"
version = "0.1.0"
edition = "2021"
'@
Set-Content src/lib.rs -Encoding ascii @'
/// Add two numbers.
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod add_tests {
    #[test]
    fn add_adds() {
        assert_eq!(super::add(2, 3), 5);
    }
}
'@
Set-Content .gitignore -Encoding ascii "target/`n.frob/"
cargo generate-lockfile
git add -A; git commit -m "init"

# step 3: the dates, then the same frob commands (a backtick continues a line)
$today = Get-Date -Format yyyy-MM-dd
$end = (Get-Date).AddDays(7).ToString('yyyy-MM-dd')
frob cycle new --start $today --end $end --goal "first cycle" --capacity 8

# step 4: append the mul function
Add-Content src/lib.rs -Encoding ascii @'

/// Multiply two numbers.
pub fn mul(a: i32, b: i32) -> i32 {
    a * b
}

#[cfg(test)]
mod mul_tests {
    #[test]
    fn mul_multiplies() {
        assert_eq!(super::mul(2, 3), 6);
    }
}
'@
```

## Where next

- [../reference/cli/frob.md](../reference/cli/frob.md): every verb and flag.
- [../reference/config/frob.md](../reference/config/frob.md): every `frob.toml` key.
- [ticket-branch.md](ticket-branch.md): keep the ledger on its own branch.
- [hooks.md](hooks.md): Claude Code hooks, the agent manifest and freshness hooks.
- [../contributing/agents.md](../contributing/agents.md): the ground rules for agents working in a leased worktree.
- [coverage.md](coverage.md): collect and gate coverage.
- [../contributing/release.md](../contributing/release.md): cut a release.
- [../glossary.md](../glossary.md): ack, cycle, obligation, ticket lease and the short definitions.
- [less-common-verbs.md](less-common-verbs.md): baseline, train, claim, mirror, rule new and the rest.
- [upgrade-from-v1.md](../migration/upgrade-from-v1.md): command map from v1 and ticket import.

Why this exists: [why/frob.md](../why/frob.md) has a card for each verb family above, with a real incident or repository commit behind it.
