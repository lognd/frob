# Security audit, December 2026 (part c)

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user

Third December security pass over frob, grimble and crunk, covering process spawning, path handling, untrusted-input parsing, secret handling and CI hygiene.
It was asked to write `security-2026-12b.md`, but that name was already taken by part b, so the findings are here instead.
Code was read; hostile inputs were also run against binaries built from this tree (`crunk`, `grimble`).
No new vulnerability was confirmed, so no tickets were filed and no code changed.

## Findings

### 1. Triage server is single-threaded and slow-drip sensitive (Info)

`crates/crunk-gallery/src/triage/server.rs` `serve` accepts one connection at a time with a 5 second timeout per read, not per request. A local process that opens a connection and sends one byte every 4 seconds (up to the 64 KiB cap) blocks the reviewer's browser until the drip ends.
The listener binds `127.0.0.1` only, the Host check blocks DNS rebinding, a cross-origin POST is refused, and the image and verdict routes need a constant-time-compared token. The effect is a local, same-user nuisance, so no ticket.

### 2. The MCP token is printed on stderr (Info)

`grimble serve` announces its per-run token on stderr. An MCP client that logs the server's stderr stores it. The token is random per run and only valid for that process, so this is noted rather than ticketed.

### 3. Tailwind and command renderers execute project code (Info, by design)

`crates/crunk-tailwind/src/runtime/exec.rs` runs the project's Tailwind config through node with a scrubbed environment, a timeout and an output cap. This is the same class as the crunk command renderer recorded in part b: running crunk on an untrusted checkout runs that checkout's code.

## Reviewed and found sound

- All workflows in `.github/workflows`: every `uses:` is pinned by full SHA, permissions are read-only at the top with per-job grants, PR workflows use `pull_request`, only repository-owned values are interpolated into `run:`, downloaded tools are checksum verified, and `cargo install` uses `--locked --version`.
- `gob-exec` program lookup (relative PATH entries ignored), git hardening flags, environment scrubbing and output caps.
- `gob-serve` MCP server: random 32 byte token, constant-time compare, token required before method lookup, bounded line and output sizes, call timeout, read-only tools. grimble's override of `serve` keeps the token check for every spelling.
- `frob-mirror` GitHub client (no redirects, token only in a header, redacted Debug, timeouts), privacy rules, ledger redaction and evidence transcript scrubbing.
- Ledger events: `RelPath` fields validated on deserialize, unknown fields denied, blob reads capped.
- `frob-worktree` gc jail: absolute, no dot components, not a symlink, canonical path strictly inside the canonical roots.
- `doc remap`, the agent digest store and the hook stdin cap.
- Triage server: loopback bind, Host and Origin checks, token on every state-changing or image route, render names must be plain components.
- Hostile input run against the built binaries: CSS nested 100000 deep (blocks, parentheses, `:is(`, `@media`) is folded into one hole with a warning in under 200 ms; TSX/JSX nested 100000 deep in `+`, ternary, template, call and element forms is refused by the 256 level cap (comments scanned as text) with no crash, the slowest case taking 1.4 s; a Rust file with 200000 nested parentheses and braces makes `grimble check` finish in 2.3 s without a panic.

## Not covered

- `gob-lock` save and the non-atomic `gob-packs` lock write (carried over from part a).
- Fuzzing of the `crunk_toml`, `directives`, `grl`, `grmb` and `ledger` targets beyond the nesting probes above.
- `frob land` write paths beyond what earlier audits read.
- Unbounded reads of local worktree claim and activity files (same-user input only).
