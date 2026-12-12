# frob pilot audit, December 2026 (round g)

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** contributor

Method: one scratch project outside the repository (deleted afterwards): a Rust binary crate with an inline test, a TypeScript package with vitest tests and a Python module with a pytest test, all in one git repository. It was driven as a new user and as a careless AI agent would drive it, with the prebuilt debug frob 0.533.4 on Windows 11 (no real Python or pytest, Node present, no `origin` remote). Covered: `init`, `init --agent`, `doctor`, `check`, `ticket new|update|close|doctor|evidence`, `work` (worktree and `--here`), two overlapping leases, `requeue`, `lease widen`, `test` (including `--dry-run`), `ticket fragment`, `land`, `agent sync|status`, `serve --mcp` over stdio, a corrupted and a misspelled `frob.toml`, `board` and `stats`. Findings already in `frob-pilot-2026-12.md` (opaque `.gitattributes` AFFECT001 noise, ledger-on-trunk worktree warning) are not repeated.

## What worked

- The happy path lands: `init` 0.6 s, `work` about 1 s, `test --base main` 5 s (one nextest test selected), `land` 4 s on a debug build with a clear stage timing table.
- A second ticket whose scope overlaps a live lease is refused with `E-LEASE-HELD` naming the holder and the overlapping globs.
- `E-DONE-NO-CRITERIA` and `E-DONE-CRITERIA-UNBOUND` name the exact `ticket update --add-acceptance` and `ticket evidence add ... --accepts N` commands; this is the model for the other remedies.
- A misspelled config key gets `did you mean ready_min`; a bad enum value names the allowed ones; every usage error lists valid values.
- MCP over stdio initializes, lists tools, returns the same envelope as the CLI, and rejects unknown arguments by name.

## Pinch points (each has a ticket; nothing was fixed)

| # | Ticket | Finding |
|---|--------|---------|
| 1 | ~2PPRCDJ | `init` leaves `frob.toml`, `.gitignore`, `.gitattributes` uncommitted and says nothing; `work` still succeeds, but the new worktree has no `frob.toml`, so the printed next step (`frob check --ticket`) fails `E-NO-CONFIG` with the remedy `frob init`, which would write a second config. |
| 2 | ~DTWN9WW | In a leased worktree `frob test` refuses without `--base` although the lease pins one. |
| 3 | ~WVK3767 | Evidence text output shows literal `\u{2500}` escapes for the nextest rule lines. |
| 4 | ~K8CTQ71 | `E-LAND-DIRTY` lists 40+ untracked `target/` files and recommends staging everything; `init` never ignores build output. |
| 5 | ~68CKM5V | An empty lease scope makes every file SCOPE001; the message shows `()` and the full ULID, and the land remedy is the check that just failed, not `lease widen --from-diff`. |
| 6 | ~Q9AET8E | One missing runner (no pytest) aborts the whole `frob test`; there is no per-framework skip, and `--dry-run` reports ok and selects the pytest tests without checking the runner. |
| 7 | ~1A0YE0J | After `init --agent`, `agent sync` and `agent status` fail `E-AGENT-NO-MANIFEST` with a remedy a new user cannot write; the generated `settings.json` pre-approves `agent status` and runs the MCP server as bare `frob` although `init` itself found none on PATH. |
| 8 | ~8534HRQ | `agent brief` default rules include frob's own convention "Log with tracing, never print; ASCII only." in every project. |
| 9 | ~EZY8WB3 | MCP unknown tool (`frob_work`) is a bare `unknown tool`; nothing says the server is read-only; `max-bytes` is declared a string. |
| 10 | ~96VE0PY | Log noise: gc "report-only on this platform" on every `work` and `land`; three WARN probe lines from `doctor`; `land` prints each warning twice and labels the PM003 finding about the landing ticket "pre-existing on the base". |
| 11 | ~G2BY1CZ | `frob work 7D8QJ32` (handle without `~`) is `no ticket matches`, remedy `ticket list`. |
| 12 | ~JK7VMHS | `requeue` does not say the worktree, branch and uncommitted files stay; `E-LEASE-HELD` says "wait" with a ULID, no `requeue` or `--wait`; `land` leaves a registered detached `land-checkout` worktree. |
| 13 | ~WKX2T3H | Every error, even a usage error, ends with the same "likely next commands" line and a guide path (`docs/guides/quickstart.md`) that does not exist in a user repository. |
| 14 | ~7X3NJY1 | `ticket close` on a never-leased bug: `E-CLOSE-OUTCOME` recommends `--outcome done` (the listed outcome is `fixed`), the retry fails `E-EVIDENCE-MISSING` with a remedy that cannot work without a lease. |

## Docs accuracy

- The quickstart says to commit after `init` (step 2) but nothing in the tool output or in `frob work` enforces it (finding 1).
- The quickstart section 5 shows `frob test --base main` only; the leased worktree could infer it (finding 2).
- `frob init --agent` is documented as writing the MCP server and permissions, which it does, but the guide does not mention that `agent sync` needs a manifest (finding 7).
- There is no `frob update`; an upgrade is `frob init` again, and `frob doctor` reports missing knobs. The guides do not say so outside the v1 migration page.

## Not exercised

Lease expiry (the TTL is two hours), `release`, `train`, CI-gated landing, and a project large enough to time `check`; the scratch repository was tiny (plain `check` about 1 s).
