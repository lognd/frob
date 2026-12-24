<p align="center">
  <img src="https://raw.githubusercontent.com/lognd/frob/main/docs/assets/frob-banner.svg" alt="frob: a small green goblin in an aviator cap hunched over a crystal ball of glowing rune-code. The enforcement layer for agentic development." width="100%"/>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a>
  <a href="https://github.com/lognd/frob/actions/workflows/ci.yml"><img src="https://github.com/lognd/frob/actions/workflows/ci.yml/badge.svg" alt="CI status"></a>
</p>

# frob

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user

**Three small command-line tools that check your work instead of trusting it: frob tracks and gates the work, grimble checks the code against a design you wrote down, and crunk checks the look and accessibility of a web interface.**

They are written in Rust, share one substrate (the `gob-*` crates) and one set of
conventions (`check`, `doctor`, one JSON envelope, one table of exit codes), and
run together: `frob check` runs `grimble` and `crunk` when it finds them and
merges what they report.

| Product | What it does | Status |
|---|---|---|
| **frob** | The ticket goblin: a git-tracked ticket ledger, scope leases, per-ticket worktrees, cycles and milestones, evidence-gated close and land, `check` rules, release cuts. | Released. The main product. |
| **grimble** | The design goblin: checks code against a declared design model (`design/model.grmb`). | Released. |
| **crunk** | The design-system linter for CSS and design tokens (`crunk.toml`). | Preview. Its rules are listed in [docs/reference/rules/README.md](docs/reference/rules/README.md). |

"Preview" means the rule sets and verbs are still growing. All three are built, versioned and released together; the
current release is 0.533.11<!-- version: current -->. This repository is a workspace of 72 crates, 68 of
them published.

## frob: the ticket goblin

**The problem.** "Done" usually means someone said so. Changes drift outside the
work that was planned, tests that never ran get counted as proof, and two
branches that each pass alone break the base together. This matters more when
several people, or several agents, work in one repository at once.

**What frob does.** It keeps a ticket ledger in git (append-only event files, so
branches merge instead of conflict), leases a ticket's file globs to one
worktree, and refuses to close or land a ticket until every acceptance
criterion is bound to measured evidence and `frob check` is green.

```sh no-run
frob ticket new --title "Add multiply" --scope 'src/**' --points 2
frob board show
```

```text
ticket.new: ok
  id: 01M98WE7BX5VERCZJ6JE0VSKQ5
  handle: ~E0VSKQ5
  title: Add multiply
  ...

triage 0          | todo 1            | in-progress 0/2   | blocked 0         | done 0
----------------- | ----------------- | ----------------- | ----------------- | -----------------
(none)            | ~E0VSKQ5 2p <1m   | (none)            | (none)            | (none)
                  | Add multiply      |                   |                   |
```

Findings suggest the next command to run, so a person or an agent is not left
guessing. Also in the box: cycles with capacity, milestones with exit
criteria, scrumban WIP limits, a land train, and release cuts with lockstep
versions.

- Rules that stop an out-of-scope change: [SCOPE001](docs/reference/rules/SCOPE001.md).
- The whole loop in ten minutes: [quickstart](docs/guides/quickstart.md).
- Why each feature exists: [docs/why/frob.md](docs/why/frob.md).

## grimble: the design goblin

**The problem.** The design of a system (who owns which code, what may touch
the network or the disk, which data may flow where) usually lives in people's
heads, so a rushed change or a new dependency can quietly do something nobody
approved.

**What grimble does.** You write the design as a small model (`.grmb` files):
nodes, flows and the capabilities each node may use. `grimble check` compares
the code to it, with deny by default. grimble reads Rust, Python, TypeScript,
C#, CSS and HTML (and Go, Java, C, C++ and shell at lower fidelity; see [languages](docs/reference/languages.md)), and also checks CI workflows, container files and the
dependency lockfile.

```sh no-run
grimble check --text
```

```text
design/model.grmb:3:1: error CAP001 `node/app` uses `fs.read` with no grant (1 use(s)): src/lib.rs:3 std::fs::read_to_string; narrowest grant: may fs.read at "src/lib.rs::run" because="TODO: state why";
design/model.grmb:12:6: error FLOW001 flow `save` carries `Secret` into a node with clearance `Public` and no declassify boundary lowers it
```

That is the output for the model and the one-function crate in the
[grimble guide](docs/guides/grimble.md): the code reads a file the model never
allowed, and a secret flows into a node cleared only for public data. The
finding even prints the narrowest grant that would permit the call.

- Rule pages: [CAP001](docs/reference/rules/CAP001.md), [FLOW001](docs/reference/rules/FLOW001.md).
- Why each rule family exists: [docs/why/grimble.md](docs/why/grimble.md).

## crunk: the web, CSS and accessibility checker

**The problem.** A design system holds only while every value goes through it,
and a page is only usable if people can read and operate it. Neither survives
many hands without a check: a stray hex colour, a margin off the scale, text too
faint to read.

**What crunk does.** It reads `crunk.toml` (your palette, spacing, type and
radius scales) and checks CSS, Tailwind, design tokens and rendered scenes
against it: off-palette and off-scale values, contrast, accessible names, target
sizes, missing states, exported-token drift and more. `crunk check --fix` repairs what
it can, and a finding it cannot repair says why.

```sh no-run
crunk init --text
crunk check --text
```

```text
styles/components/card.css:2:10: error COLOR001 color #b52318 is not a palette color; nearest is --color-danger (distance 0.21)
styles/components/card.css:3:11: error SPACE001 margin: 13px is off the scale; between var(--space-12) and var(--space-16); nearest is var(--space-12) (suggestion only: `crunk check --fix` does not apply it, edit it by hand)
styles/components/card.css:6:10: error COLOR001 color #ff0000 is not a palette color; nearest is --color-danger (distance 14.84); beyond color_tolerance, so no automatic replacement
```

That is `crunk check` on the three deliberate mistakes in the
[crunk quickstart](docs/guides/crunk-quickstart.md). crunk is a **preview**,
and the Rust crunk replaces the old Python package of the same name on PyPI.

- Rule pages: [CONTRAST001](docs/reference/rules/CONTRAST001.md), [COLOR001](docs/reference/rules/COLOR001.md), [A11Y001](docs/reference/rules/A11Y001.md).
- Why each check exists: [docs/why/crunk.md](docs/why/crunk.md).

## Why it matters

<details>
<summary><strong>Six real stories behind the checks</strong> (each is a short teaser; the full cards are linked)</summary>

Every story below is taken from a card in [docs/why](docs/why/README.md), where
the source is linked. The stories describe what a source reports; they do not
claim that these tools would have prevented the incident.

- **"CI is green" is not "the change is safe".** Cloudflare, 2 July 2019: its
  post-mortem says the test suite passed but that what it "didn't do was test for
  runaway CPU utilization by the WAF". `frob test run` runs the tests that reach the
  change and binds the result to an acceptance criterion; a ticket cannot close
  without it.
  [Full card: evidence and tests](docs/why/frob.md#evidence-and-tests).
- **Two changes that each pass can break the base together.** GitHub, 23 April
  2026: its availability update says pull requests merged through merge queue
  with the squash method "produced incorrect merge commits", with "658
  repositories and 2,092 pull requests" affected. `frob land` lands one ticket
  at a time against the real tip, under a lock.
  [Full card: landing](docs/why/frob.md#landing).
- **Trust has to come from somewhere the change cannot write.** The npm package
  `event-stream` was handed to a new maintainer who asked for it, and a later
  release pulled in a dependency that commenters say carried an encrypted
  payload. `frob check --trust-from` trusts only the pack lock at a protected
  ref. [Full card: check and trust](docs/why/frob.md#checking-and-trust).
- **"It is the same thing I reviewed" has to be a checked fact.** For xz-utils
  5.6.0 and 5.6.1 the report says the malicious script was "solely in the
  distributed tarballs"; Codecov's Bash Uploader was altered and found when a
  customer compared the script's SHA sum with the published one. Pack locks and
  digests make that comparison part of `frob check`.
  [Full card: pack locks and digests](docs/why/frob.md#checking-and-trust).
- **A build pipeline is an attack surface.** CISA's alert on CVE-2025-30066
  describes the compromise of the GitHub Action `tj-actions/changed-files`,
  which allowed disclosure of secrets such as access keys and tokens.
  grimble flags workflow steps that use a moving ref instead of a fixed commit.
  [Full card: CI and containers](docs/why/grimble.md).
- **Low contrast is the most common accessibility failure.** WebAIM's 2026
  survey of the top one million home pages found low-contrast text on 83.9% of
  them. crunk computes contrast, including through translucent colours and
  opacity. [Full card: contrast](docs/why/crunk.md#readable-and-usable-by-everyone).

More cards, including stories from this repository's own git history, are in
[frob](docs/why/frob.md), [grimble](docs/why/grimble.md) and
[crunk](docs/why/crunk.md).

</details>

## Install

From PyPI the `frob` wheel carries the Rust executables and depends on
`grimble`, so both binaries arrive together:

```sh no-run
uv tool install frob
# or
pip install frob
```

Prebuilt archives of `frob`, `grimble` and `crunk` for Linux, macOS and Windows
are attached to each release on [GitHub](https://github.com/lognd/frob/releases). The
Linux and Windows files are published with the release; the macOS ones are best effort and
may arrive late or not at all. On a Mac, build from source (below, or
[install-from-source](docs/contributing/install-from-source.md)).
`crunk` is on PyPI too from 0.533.0 (`pip install crunk`). To build from a checkout,
use the toolchain pinned in `rust-toolchain.toml` and run
`cargo build --release -p frob-cli`; the binary is `target/release/frob`.

From source on macOS (or any platform), with a Rust toolchain installed:

```sh no-run
cargo install --locked frob-cli grimble crunk
```

Upgrading from v1? `pip install -U frob` moves you to v2, which has different
commands and a different ticket layout. Read
[docs/migration/upgrade-from-v1.md](docs/migration/upgrade-from-v1.md) first, or pin
`frob==0.531.0`. <!-- version: past -->

## A first look

In any git repository with at least one commit (these commands run unchanged in PowerShell):

```sh
frob --version
frob init
frob check
frob ticket new --title "Add multiply" --scope 'src/**' --points 2 \
    --standalone --reason "a one-person demo has no epic" \
    --acceptance "Given two numbers, when mul runs, then it returns their product"
frob ticket list
frob board show
```

`frob init` writes `frob.toml` and `.gitattributes` (the ledger merge driver)
and ignores `.frob/`; commit them. A fresh `frob check` on a Rust repository with
no tickets passes (a Python project needs `uv`/`uvx` for the ruff stage and a TypeScript project with
tests needs a coverage report, or the check fails with TOOL001 or COV004). A file with no language adapter is reported as "unresolved"
and does not fail the gate. One exception: once `grimble.toml` exists (after `grimble init`), a repository
with no function in a parsed language (for example only CSS and a function-less Python file) makes `frob check`
exit 1 with a required unresolved on DUP004 (zero subjects examined); add a source file with functions, or
remove `grimble.toml`, to clear it. A new ticket with no parent story then makes a plain
`frob check` report planning findings (PM007, and PM032 until three good-first tickets are
ready) until the ticket is placed in a story or labelled `no-story`; the
[quickstart](docs/guides/quickstart.md) shows how, and that `frob land` judges only what the ticket changed.

Next step: put the ticket in a cycle and work it; `frob check` prints the next command to run.
The full loop (cycle, work, test, evidence, land, release status) is in
[docs/guides/quickstart.md](docs/guides/quickstart.md).

grimble and crunk follow the same conventions (`--json`/`--text`, one JSON
envelope, a `check` verb, a `doctor` verb and a config file at the repository
root):

```sh no-run
grimble init
grimble check
crunk init
crunk check
```

`grimble init` writes `grimble.toml` and seeds `design/model.grmb`. `crunk init`
scaffolds `crunk.toml`, which `crunk check` needs. Until the seeded model owns your code, a
plain `grimble check` reports an `unresolved` line (rules with no detector for your language) and exits 0,
which is the gate saying "not yet modelled", not a fault. See
[docs/guides/grimble.md](docs/guides/grimble.md) and
[docs/guides/crunk-quickstart.md](docs/guides/crunk-quickstart.md).

## Documentation

- [docs/README.md](docs/README.md): the map and index of every document, with its status.
- [docs/why/README.md](docs/why/README.md): the cards that say what each feature catches and what happens when nothing does.
- [docs/guides/quickstart.md](docs/guides/quickstart.md): frob, init to land.
- [docs/guides/grimble.md](docs/guides/grimble.md), [docs/guides/crunk-quickstart.md](docs/guides/crunk-quickstart.md) and [docs/guides/crunk.md](docs/guides/crunk.md): the grimble guide, the crunk first run and the crunk verb reference.
- [docs/guides/ticket-branch.md](docs/guides/ticket-branch.md): keeping the ledger on its own branch.
- [docs/guides/less-common-verbs.md](docs/guides/less-common-verbs.md): baseline, train, claim, mirror, rule new and the other verbs without a tutorial.
- [docs/glossary.md](docs/glossary.md): ack, cycle, obligation, ticket lease and the short definitions.
- [docs/reference/cli/frob.md](docs/reference/cli/frob.md): every `frob` verb and flag (generated); the same tables exist for [grimble](docs/reference/cli/grimble.md) and [crunk](docs/reference/cli/crunk.md), and [any.md](docs/reference/cli/any.md) holds the verbs every product shares (`schema`, `serve`).
- [docs/reference/config/frob.md](docs/reference/config/frob.md): every `frob.toml` and `grimble.toml` key; [docs/reference/config/crunk.md](docs/reference/config/crunk.md): every `crunk.toml` key (generated).
- [docs/reference/rules/](docs/reference/rules/): one page per check rule (generated).
- [docs/contributing/release.md](docs/contributing/release.md): cutting a frob release.
- [docs/design/README.md](docs/design/README.md): the design set; [docs/decisions/README.md](docs/decisions/README.md): the decision log.
- [CHANGELOG.md](CHANGELOG.md): what shipped in v2. [CHANGELOG-v1.md](CHANGELOG-v1.md) is the archived v1 history.
- Every command answers with one JSON envelope; exit codes are one table ([docs/design/shared/cli-contract.md](docs/design/shared/cli-contract.md)).

## Project notes

crunk is developed in this repository, in the `crunk-*` crates. The separate
`lognd/crunk` repository is archived. The PyPI project `crunk` (0.1.x) was the
old Python package from that repository; the Rust crunk replaces it there from 0.533.0
([migration guide](docs/migration/crunk-from-python.md)). The Python v1 line of
frob ended at 0.531.0; see [docs/migration/upgrade-from-v1.md](docs/migration/upgrade-from-v1.md).

Self-hosting: this repository's tickets and gates are run by frob v2 built
from this tree (see [CONTRIBUTING.md](CONTRIBUTING.md)).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the ticket-queue workflow and the
evidence/close/land dance. Please also read the
[Code of Conduct](CODE_OF_CONDUCT.md). Found a security issue? See
[SECURITY.md](SECURITY.md) and do not file it as a public issue.
