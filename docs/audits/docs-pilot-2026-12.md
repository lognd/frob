# Docs pilot audit, 2026-12

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user

The quickstart, grimble and crunk guides and the README were followed literally in scratch
directories outside the repo, using the prebuilt binaries (frob, grimble and crunk 0.533.4, built
slightly before this audit's base commit 7ed4babc28). Nothing was built. Pilots covered a Rust
sample (the quickstart crate), a Python sample (pyproject, a calc module, pytest tests) and a
TypeScript sample (a vitest test), plus the crunk and grimble guides. Every documented
command and flag in `docs/guides` and the README was checked against `--help`.

Trivial wrong text in hand-written docs was fixed in this commit (see "Fixed here"). Generated docs
(`docs/reference/**`, `docs/README.md`, `crates/*/embedded`) were not edited.

## Findings, ranked

### F1 (Medium): a fresh `frob check` fails on Python and TypeScript samples; README says it passes

Ticket 01M9KM8GS3V6H7X9AE5W7RCVSM. README.md line 221 (before this fix) said a fresh `frob check`
with no tickets passes.

Repro (Python): `git init`, add `pyproject.toml`, `calc.py`, `tests/test_calc.py`, commit, `frob init`,
`frob check`. Exit 1 with `TOOL001 [required: tool-failed: ruff]` and a bare `error[E-NEGATIVE]`.
The cause is that `frob init` adds a required ruff stage run through `uvx`, and `uv` is not installed;
a WARN log says `tool binary missing stage=ruff problem=could not run: program not found: uvx`.
No guide lists `uv` as a prerequisite, and the error never names it. `frob doctor` does show a
uvx row with a good remedy, but nothing points the user there.

Repro (TypeScript): a project with a vitest test, `frob init`, `frob check`. Exit 1 with
`COV004 javascript has tests but no coverage report`. Nothing in the quickstart says a coverage
report is needed before the first check.

The README sentence was narrowed to Rust and now names both failures. The real fix (a clearer
error, an init-time prerequisite check, or a non-required default) is ticketed.

### F2 (Medium): worktree noise and TEST001 on ledger files

Ticket 01M9KM8JSCMBSXA4ESCMP8JCYS. In a `ticket/<handle>` worktree, every frob command prints
`warning: ticket ledger: reading and committing to refs/heads/main (ref_mode = trunk) while
`ticket/X` is checked out ...`, and `frob ticket fragment` prints a second warning. The quickstart
never mentions either. `frob test --base main` in the worktree reports unresolved TEST001 for the
ledger event files (`tickets/...toml`), which have no adapter. `frob check --ticket` printed a WARN
`reclaiming a stale check lock ... speculative: true` on its first run. `frob land` with no `origin`
remote warns `base CI unreadable ... no origin remote` and about an unoptimized debug build; a
quickstart reader without a remote (or `[release] require_ci = false`) gets output the guide does not
predict. This is one ticket for the noise; the land warning is documented here only.

### F3 (Low): PM007 remedy text names a verb that does not exist

Ticket 01M9KM8F3XM2ZD2G2HCZRN3YFF. The rule text says "Set a parent story with
`frob ticket edit --parent STORY`". `frob ticket edit` fails with E-USAGE (the subcommands are
new, update, link and others). The right verb is `frob ticket update --parent STORY`. The text lives in
`crates/frob-pm/src/legacy/story.rs` line 143 and flows into `crates/frob/embedded/docs/reference/rules/PM007.md`
line 27 and `frob explain PM007`; fix the source and regenerate.

### F4 (Low, unticketed): per-worktree installs and Python probe mismatch

- TypeScript: a fresh `ticket/<handle>` worktree has no `node_modules`, so `frob test` fails with
  `E-EVIDENCE-RUNNER-MISSING`. The message and remedy (`npm install --save-dev vitest`) are clear, but the
  quickstart does not say each worktree needs its own install.
- Python: `frob doctor` reported `python Python 3.15.0` and `pytest -` while `python -m pytest` failed
  (a Microsoft Store stub on the PATH). The doctor row looks healthy for an interpreter that cannot run
  the tests. The Python ticket loop itself was not run because pytest and uv were missing.
- `frob init` warns that no `git user.email` is set so `[evidence] attesters` stays empty. The
  quickstart never mentions setting a git identity.
- `frob explain RULE` and `frob check --explain` print a JSON envelope when piped; the quickstart says
  they print plainly otherwise (the auto-format rule: JSON when piped). Minor.

### F5 (Low, unticketed): crunk guide nits

All crunk-quickstart steps 1 to 6 matched the documented output exactly. Remaining nits:

- `crunk fix --text` (not dry-run) prints the same diff as the dry run and does not say it applied it.
- `docs/guides/crunk.md` says `crunk schema` prints the "JSON Schema of a verb's output"; `--help` says
  "output envelope and every config table".
- `crunk serve` is missing from the verb table in `crunk.md`.
- Flags present in `--help` but undocumented: `ack --all-stale/--verdict/--note`,
  `gallery check --router`, `check --gate/--tier/--summary`.

## Fixed here (hand-written docs, trivial)

- `docs/guides/quickstart.md` line 13: `frob doctor` now probes node; only vitest and jest are not probed.
- `docs/guides/grimble.md` step 2 (line 67): the four no-detector rules are now one folded `unresolved`
  line ("4 rule/language pair(s) have no detector for rust"), not four lines.
- `docs/guides/grimble.md` step 4 (line 111): the check returns three errors, including `SYS004`
  (`flow/save is a flow without code`), which step 5 explains.
- `README.md` lines 244 to 246: a plain `grimble check` after `init` exits 0 with an `unresolved`
  line; it no longer mentions `VET008` or a non-zero exit.
- `README.md` line 221: the "fresh check passes" claim is now scoped to Rust (see F1).

## Quickstart pilot results (Rust)

Steps 1 to 9 ran end to end: `init`, `cycle new`, `ticket new`, `assign`, `work`, `test --base`,
`evidence add`, `ticket fragment`, `check --ticket` (exit 0), `land`, then `board`, `cycle show`, `stats`,
`release status` and `explain`. The output matched the guide apart from the items above.

## Flag and verb existence

About 100 documented command and flag pairs from `quickstart.md`, `ticket-branch.md`, `hooks.md`,
`coverage.md`, `less-common-verbs.md` and the README were checked against `--help`. All exist, except
the commands that `less-common-verbs.md` itself lists as non-existent (`frob fleet`, `fix`, `coverage`,
`worktree`, `forecast`, `mirror status|init`, `hook`), which correctly fail with E-USAGE. Every crunk
verb and flag in `crunk.md` and every grimble verb the guides use (`status`, `ack --grants --reason`,
`rule new|check`, `doctor`, `fmt`, `vet`, `shrink`, `trace`, `matrix`) exists. Verbs present in
`frob --help` and not documented in the guides checked: `requeue`, `ack`, `graph`, `migrate`, `doc`.
`hooks.md`, `ticket-branch.md` and `coverage.md` were checked for command existence only, not
read end to end for wrong prose.

## Onboarding pinch points by language

- Rust: smooth. The only surprises are the worktree warnings (F2) and the no-remote land warning.
- Python: blocked on `uv`/`uvx` at the first `frob check` (F1), the doctor/pytest mismatch (F4), and the
  git identity warning.
- TypeScript: blocked on a missing coverage report at the first `frob check` (F1) and on per-worktree
  `npm install` (F4).
