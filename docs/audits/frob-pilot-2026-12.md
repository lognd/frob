# frob pilot audit, December 2026

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** contributor

Method: three small projects built in a scratch directory outside the repository (not committed), each driven as a new user would from the guides: a Python package with a pytest test (`pyproject.toml`, `src/shapes`, `tests/`), a TypeScript package with a vitest test and `npm install`, and a Rust crate with an inline test. Each got `frob init`, `frob doctor`, a plain `frob check`, then a ticket through `cycle new`, `ticket new`, `work`, a code change in the worktree, `test --base main`, `ticket evidence add`, `ticket fragment`, `check --ticket` and `land`, with a debug build of v0.533.4 on Windows 11 (the Microsoft Store `python` alias first on `PATH` and the real Python 3.15 behind it; Node 26; no `uv`). Known tickets 01M9KM8GS3V6H7X9AE5W7RCVSM (fresh-check failures; the README now documents them), 01M9KM8F3XM2ZD2G2HCZRN3YFF and 01M9KM8JSCMBSXA4ESCMP8JCYS (worktree warnings) are not repeated here.

## What worked

- The Rust loop is clean end to end: `init`, `check` (0 errors, 2 unresolved), `work`, `test --base main` (2.3 s, one test selected and recorded as evidence), `evidence add --provider command --ref "cargo test"`, `check --ticket`, `land` all pass with no manual edits.
- The Python loop lands once `[tests] python` names the real interpreter. `test --base main` selected both the new test and the existing one that imports the package (1.6 s), and `land` passed even though a plain `check` fails on the missing `uvx` (land judges only the ticket's diff, as the quickstart says).
- `frob doctor` names the Microsoft Store Python alias problem and the missing `uvx` with a remedy, and `E-EVIDENCE-RUNNER-MISSING` for pytest points at `[tests] python`.
- Timings are fine: `init` 0.5 s, plain `check` 0.9 to 2 s, `work` 0.9 s, `land` about 4 s on the debug build.

## Pinch points

Fixed in this change:

1. Windows, TypeScript: `frob test` failed with `E-INTERNAL: failed to spawn child: %1 is not a valid Win32 application (os error 193)` and `frob doctor` said "vitest is declared in package.json but not installed" right after a successful `npm install`. `node_modules/.bin` holds an extensionless `vitest` (a shell script) next to `vitest.cmd`, and both lookups tried the extensionless file first. They now share `gob_fs::bin_shim`, which tries `.cmd` first on Windows (ticket 01M9M2R5Y548YEQ5QHN2XY0ZVQ).
2. TypeScript in a ticket worktree: a new worktree has no `node_modules` (it is ignored and not shared), so the first `frob test` refuses with `E-EVIDENCE-RUNNER-MISSING` and the remedy said `npm install --save-dev vitest`, which is wrong when package.json already lists it. The remedy now says to run `npm install` in the work tree (ticket 01M9M2RCZZ0Y74VVG3QMSJJXCZ).

Filed, not fixed:

3. `frob doctor` prints `pytest  -` with no remedy when pytest runs fine as `python -m pytest`, which is how `frob test` starts it; the probe only tries a `pytest` program and ignores `[tests] python` and `.venv` (ticket 01M9M2RG17WVCX54SN890AHWHM).
4. `frob test --base main` in a ticket worktree warns `TEST001 ... undecided for 1 changed file(s) with no adapter (first tickets/.../events/....toml)`: the base diff includes ledger events that `main` gained after the branch point, so the diff is not from the merge base (ticket 01M9M2RK17BXQRPT4QQ9FTV16X).
5. Every fresh `frob check` leads with `AFFECT001`/`COV001` "N opaque text file(s) (no adapter, first `.gitattributes`) were not examined by 22 rules" followed by the 22 rule ids on one line. The files are frob's own `.gitattributes` and `frob.toml`; the finding is noise for a new user and hides the real unresolved lines (ticket 01M9M2RP2P8YNMTH8Z4PVB66AW).

Observed, covered by existing tickets or by the guides:

- The Python and TypeScript fresh `check` failures (`E-NEGATIVE: 0 error(s) at or above error; 3 unresolved (1 required, ...)` for the required ruff stage, `COV004` error for TypeScript) reproduced as ticket 01M9KM8GS3V6H7X9AE5W7RCVSM describes; the README now says so. The `E-NEGATIVE` header still reads as a contradiction (0 errors yet an error exit) and is worth rewording under that ticket.
- `frob ticket fragment` and `evidence add` in a worktree print the ledger-on-trunk warnings (01M9KM8JSCMBSXA4ESCMP8JCYS).
- `frob init --text` lists about fifty added knob names; harmless, but the one line a new user needs (`commit these files`) is below them. On a machine without `user.email`, the single warning that nobody may attest is the only hint to rerun `init`.
- `ticket evidence add --provider nextest --ref <package>` fails with `E-EVIDENCE-NO-TESTS` because `--ref` is a test filter, not a package; the quickstart uses `--provider command --ref "cargo test"`, which works. The remedy names `cargo nextest list <filter>`, which is enough.
- On Windows, git prints an LF-to-CRLF warning for every file frob and the samples create; this is git's `core.autocrlf`, not frob.

## Coverage of this audit

Not exercised: a `.venv` interpreter, pnpm or yarn workspaces, jest, `frob release`, CI-gated landing (no `origin` remote, so land reports the base CI as unresolved), and a second concurrent lease.
