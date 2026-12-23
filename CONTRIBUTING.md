# Contributing to frob

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** contributor

frob is a Rust workspace, and since the self-host switch this repository
is checked, ticketed and landed by frob v2 built from its own tree. The
ticket workflow below uses frob verbs only; compiling the Rust code is
cargo's job. This page is the workflow; the design lives in `docs/design/`
and the generated reference in `docs/reference/` (generated pages are not
hand-edited). The contributor pages are in [docs/contributing/](docs/contributing/agents.md)
(agent ground rules, changelog fragments, moving docs, releasing, and the
[development loop](docs/contributing/dev-loop.md): scoped checks, stale binaries,
parallel worktrees); the map of every
document is [docs/README.md](docs/README.md).

## Quick start

- Install the pinned toolchain (`rust-toolchain.toml`), `clang` plus `mold`
  (Linux linker, see `.cargo/config.toml`) and `cargo-nextest`.
- Build the binary: `cargo build -p frob-cli`; it lands in `target/debug/frob`.
  Inside this checkout use that binary (or `cargo run -p frob-cli --`), not
  an older globally installed frob.
- `frob doctor` confirms toolchain, git, cache, config and ledger health.
- `frob check` is the gate: built-in rules plus the tool stages of
  `frob.toml` (rustfmt, clippy, generated-file freshness).
- `frob test run --base <base>` runs only the tests your diff reaches and
  records the evidence.

## Ticket workflow

Tickets are written only through frob verbs, never by hand. Every ticket
has a 26-character ULID id; humans use the shortest unique suffix as a
`~handle`, and any lookup also accepts a v1 alias such as `T-0003`. Only
the full ULID is ever written into a file or a directive. Where the ledger
is stored is set by `[tickets] ref_mode` in `frob.toml`; this repository
keeps it on the orphan `frob-tickets` branch
([docs/guides/ticket-branch.md](docs/guides/ticket-branch.md)).

1. Find work: `frob ticket list --doable` lists todo tickets with no open blocker
   and a scope nobody has leased. `frob ticket show <handle> --format md`
   prints the description, acceptance criteria, scope and links.
2. Claim it: `frob work <handle>` leases the ticket, creates a worktree and
   branch, and moves the ticket to in-progress. Work only inside that
   worktree and only inside the ticket's `scope`. If a file outside the
   scope must change, widen the lease with `frob lease widen <handle>
   --glob <path>`, one `--glob` per path (this also adds the glob to the
   ticket's scope), or file a new ticket. Never edit silently.
3. Build and test: compiling is cargo's job; frob has no build verb. Run
   `cargo dev ci` before reporting. It runs locally exactly the checks CI
   runs (rustfmt, clippy for the host and `x86_64-pc-windows-gnu`, rustdoc
   with `-D warnings`, nextest `--profile ci`, `cargo dev gen all --check`,
   the pinned zizmor and actionlint, `frob doctor`, `frob check`,
   `frob test run --dry-run`).
   On Windows use `cargo dev-isolated ci` (a running `gob-dev.exe` cannot be rebuilt).
   `--keep-going` runs every step, `--step <name>` one, `--list` names them.
   Before every push, run the pre-push gate `cargo dev ci --fast --since
   origin/dev-next`: rustfmt, typos, clippy and rustdoc on the packages the
   branch changed plus their reverse dependencies, and the gob-dev and
   frob-docgen suites, in minutes. It stops at the first failure with the
   command to rerun and lists what only CI runs (workspace tests, the
   self-check, ticket doctor), so a green `--fast` is not a green CI.
   On a busy laptop, `cargo dev ci --remote` runs the heavy steps on a
   goway host (`--remote <path>` names another goway binary; bare
   `--remote` means `goway`). `CARGO_DEV_CI_REMOTE=goway cargo dev ci`
   sets the same and the flag wins when both are given (see
   `docs/design/shared/build-test-ci.md` section 4); a `GOWAY` summary line means
   goway failed, not the step.
   The Windows clippy step needs `rustup target add
   x86_64-pc-windows-gnu` and the MinGW C compiler (`sudo apt-get install
   -y gcc-mingw-w64-x86-64`, required by libsqlite3-sys); it checks both
   first and fails naming the install command. Steps declare such
   prerequisites in `crates/gob-dev/src/ci.rs`, and the parity test
   requires `ci.yml` to install each one. Run
   `cargo dev gen all` after any change to a rule, knob, directive or
   verb (generated pages under `docs/reference/` and `docs/schemas/`).
4. Evidence: `frob test run --base <base>` runs the tests your diff reaches and
   records them as evidence. To bind a criterion yourself, use
   `frob ticket evidence add <handle> --provider nextest --ref <filter>
   --accepts <N>`, where `<N>` is the acceptance criterion number.
5. Gate: `frob check --ticket <handle>` scopes the run to your ticket.
   Green means exit 0 at `fail_on = "error"`; warnings are debt, not
   failures.
6. Land: commit in the worktree, then `frob land <handle>` (or `frob land`
   alone from that worktree). It re-verifies the evidence, merges onto the
   base branch, closes the ticket and removes the worktree. `frob land
   --dry-run` shows what it would change first.
   A change users can see needs a changelog fragment: `frob ticket
   fragment <handle> --sentence "<what changed for users>"`, committed
   with the code (`git add changelog.d`). Docs and epic tickets need no
   fragment by default. A change with no user-visible effect closes with
   `--no-changelog --reason "<why>"`.
   A ticket with no code (a decision, triage) closes with
   `frob ticket close <handle> --outcome done`. It also needs evidence
   unless you pass `--no-evidence --reason "<why>"`, which is audited.
7. Out-of-scope work you discover becomes a ticket, not a drive-by fix:
   `frob ticket new --title "..." --type bug --scope "..." --body "found
   while working <handle>"`, and mention its id in the commit body.

## Directive cheatsheet

Directives are comments (`//`, `#` or an HTML comment in markdown) that
bind code, tests and docs to the ledger. Ticket arguments are always full
ULIDs.

| Directive | Meaning |
|---|---|
| `frob:ticket <ulid>` | This site is accounted for by the ticket; put it on every hunk you change. |
| `frob:todo <ulid> note` | Deliberately deferred work owned by an open ticket; a bare TODO comment fails TODO001. |
| `frob:doc path#slug` | This symbol is described at that documentation anchor; the doc and code must change together. |
| `frob:tests path::Name` | This test covers that symbol (symref grammar `path::Qual.Name`). |
| `frob:invariant name` | This site upholds a named property, backed by a test. |
| `frob:accept RULE because=<reason>` | A permanent, reasoned exception to one rule at this site. |
| `frob:defer RULE because=<reason> ticket=<ulid>` | A finding parked until the named ticket pays it. |

`frob ack <symref>` records a symbol's digest in `frob.lock` and commits
it on the current branch, so later signature or doc drift is reported;
`frob ack --help` lists the forms.

## Naming and layout conventions

Rule ids, slugs and crate names are public API (users write
`frob:accept COV001` and `[rules.TIME001]`; crates publish under their
package name), so renames go through aliases and are kept rare. Items
marked "target" are the agreed direction; existing code that predates
them is migrated opportunistically, not in drive-by edits.

### Crate naming

- Crates are `<product>-<noun>` in kebab case. `<product>` is one of
  `gob` (shared substrate), `frob`, `grimble` or `crunk`. A product-neutral
  noun names a capability (`frob-ledger`, `grimble-bind`, `crunk-tokens`);
  `-utils`, `-common` and `-helpers` are banned.
- Role suffixes mean one thing each: `-cli` the shipped binary, `-check`
  a product's rule host and check pipeline, `-serve` MCP transport or
  tools, `-model` domain types, `-rules` a crate whose main content is
  rule families, and `-dev`, `-testsupport`, `-mdtest` are never
  published. A crate named after a CLI verb (`frob-land`, `frob-ack`) is
  fine when it is that verb's engine.
- Directory equals package name (`crates/gob-ir` is `gob-ir`). The one
  current exception is `crates/frob/`, whose package is `frob-cli` (bin
  `frob`); use `-p frob-cli` for cargo and `crates/frob/**` for lease
  globs until the directory is renamed (target: `crates/frob-cli/`).
  `grimble` and `crunk` keep their published binary-crate names.
- Edges go down a layer or stay within one; products do not depend on
  each other except through `-cli` crates behind `bundle`. See
  `docs/design/shared/charter.md`.

### Rule code scheme

- A rule id is `FAMILYNNN`: a 2-6 letter uppercase family prefix plus a
  three-digit number (`COV001`, `TICK011`, `COLOR002`). Each id may carry
  a lowercase slug as its human name; messages and pages show `ID slug`.
- The hundreds digit is a band within a family, never a product marker.
  By convention `0xx` is native and `1xx` is findings bound from an
  external tool (`A11Y101`); document any other band in the family's
  owning crate. A family belongs to exactly one product and one crate.
- Ids are never reused. A removed or renamed rule stays recorded as
  retired so its code cannot come back (`FMT001`, `CAP003`).
- A new family needs at least three planned rules; otherwise join an
  existing family.
- Compiler and engine diagnostics use `E-<AREA>-NNN`, not `FAMILYNNN`.
- Target: one family registry (`crates/gob-rules/families.toml`) with a
  test that every declared id falls in a band of its family, plus a
  `status` (`preview`, `stable`, `deprecated`, `removed`) and `since` per
  rule.

### Crate layout

A crate that owns rules follows this shape (not every crate has every
part):

```
crates/<crate>/
  Cargo.toml
  src/
    lib.rs             module declarations, re-exports, crate doc
    error.rs           the crate's error enum
    config.rs          config table types
    host.rs            the product host trait the rules need
    rules/             one <id>.rs + <id>.md per rule (plus generated mod.rs)
    <family>/          shared detector logic for a family, lowercase name
    cmd/<verb>.rs      CLI verbs (binary crates; target, many are still
                       src/<verb>_cmd.rs)
    <topic>.rs | <topic>/mod.rs   everything else
  tests/
    it/main.rs         integration tests as one binary (target)
    it/<feature>.rs    one module per feature
    it/support.rs      the one shared helper module
    fixtures/<area>/   test inputs
    snapshots/         insta snapshots
  benches/
```

- A rule's logic lives in `src/rules/<id>.rs` and its page and mdtest
  cases in `src/rules/<id>.md`; shared logic goes in a family module, not
  in a catch-all (`util.rs`, `legacy.rs`). Existing `legacy.rs` files are
  migration debt, not a pattern.
- Binary crates keep only argument parsing and rendering in `cmd/`; logic
  belongs in the engine crate for that verb.
- Run `cargo dev gen all` after adding or changing a rule so the
  generated indexes and pages stay fresh. A new rule needs only its id in
  the product's `rule_pages!` list and its authored `src/rules/<id>.md`: one
  `gen all` writes `docs/reference/rules/<ID>.md` and the embedded copy
  (it seeds a stand-in first so the generator itself compiles); do not
  remove the id, regenerate and copy the page by hand.

### File naming

- Rust modules are snake_case nouns. Prefer `foo/mod.rs` for nested
  modules (the current majority); do not mix `foo.rs` with a `foo/`
  directory in the same crate.
- Rule source files are `<id-lower>.rs` and `<id-lower>.md` under
  `src/rules/`; generated rule pages in `docs/reference/rules/` are
  `<ID>.md`; pack rules are `packs/<pack>/rules/<ID>.grl` beside
  `packs/<pack>/pack.toml`.
- Test modules are `tests/it/<feature>.rs`; per-rule extras go in
  `tests/it/rules/<id-lower>.rs`. Name shared helpers `support.rs`, not
  `common.rs` or `helpers.rs`.
- Docs and notes are lowercase kebab-case `.md`, with no version number
  in the name and no product prefix inside a product directory. Notes
  live in `notes/<kind>/` and are date-prefixed
  (`YYYY-MM-DD-<slug>.md`).
- Changelog fragments are `changelog.d/<ULID>.<type>.md`; create them with
  `frob ticket fragment`, not by hand.
- Scripts: kebab-case for executables, snake_case for helper modules (the
  Python helpers under `tests/` and `.github/scripts/` follow this).

## Rules every change follows

- ASCII only in every file; no emoji.
- Commit format: `<type>(<scope>): <imperative summary, 72 chars max>`,
  then an optional body wrapped at 72 that explains why. Types: feat, fix,
  chore, refactor, test, docs, perf, ci, build. No trailing period, one
  logical change per commit, never amend a pushed commit, never skip hooks.
- No `Co-Authored-By` trailer or any other attribution line, ever.
- Every public item has a one-line doc comment (`missing_docs` is denied);
  clippy pedantic and rustdoc lints are errors in CI.
- Fallible operations return typed `Result`s; panics are for programmer
  bugs. No `std::process` outside `gob-exec` and `gob-git` (PROC001).
  Log through `tracing`, never `println!`, outside renderers; the workspace
  clippy lints deny `print_stdout`, `print_stderr` and `dbg_macro` (tests are
  exempt via `clippy.toml`; build scripts, benches and fake CLI fixtures carry a
  crate-level `allow` with a reason).
- Update `docs/` in the same change as the code it describes.
- No new dependencies without discussion; open an issue first.
- Never read or write `.env` files or private keys.

## What CI runs

`.github/workflows/ci.yml` runs on every push and pull request: rustfmt,
clippy (`-D warnings`, host and Windows target), rustdoc (`-D warnings`),
nextest, `cargo dev gen all --check`, and on Linux the self-hosted gates
`frob doctor`, `frob check` and a dry run of
`frob test run --base origin/experimental`. Each check is `cargo dev ci --step
<name>` (`cargo dev-isolated` on Windows); the argv lives in `crates/gob-dev/src/ci.rs` and a parity test
fails when the workflow and `cargo dev ci` disagree. A change that does not pass
`frob check` is not merged.

## AI-assisted contributions

AI assistance is welcome under a strict policy: say in the PR which tool
you used and how, read and understand every line you submit, and expect to
explain it in review. Unreviewed generated diffs, boilerplate that ignores
this repository, sweeping changes without a prior ticket, and tests that
only restate current behavior are not accepted. Agents follow the workflow
above exactly: `frob ticket list --doable`, `frob work`, stay in scope, run
`frob check --ticket` and `frob test run --base` before claiming done, keep
every directive intact, report gate results honestly, and never merge
their own work. An agent-authored PR still needs a named human author.

## Reporting bugs and proposing features

Use the issue forms: [bug report](.github/ISSUE_TEMPLATE/bug_report.yml)
and [feature request](.github/ISSUE_TEMPLATE/feature_request.yml).
Paste the full `frob --version` line: a build between releases prints
`<release>-dev+<sha>`, and that sha is what lets a report be checked against
`main`. Only an exact tagged release build prints the bare release version.
Main between releases carries the dev marker deliberately (decision on
~821FN00), so an unbumped land can never reuse a released identity.

## License

By contributing to frob you agree that your contributions are licensed
under the project's MIT license (see [LICENSE](LICENSE)).
