# Security audit 2026-12l

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user

A code-only review of the frob CLI, crunk and grimble: path traversal, archive extraction, self-update verification, command injection, ticket and attestation handling, MCP and serve surfaces, and untrusted repository configuration. Severity assumes the attacker controls a repository the user clones and then runs frob in.

## Findings

| # | Severity | Surface | Ticket | State |
|---|----------|---------|--------|-------|
| 1 | medium | `crunk tokens write` / `crunk init` follow a committed symlinked directory | 01M9PB9HJQRSG0MJMRNMQPV6ZX | fixed |
| 2 | medium | `frob doctor` runs a repo-committed `node_modules/.bin` shim | 01M9PB9VQ89PS0QHYW51DH1PXM | open |
| 3 | medium | mirror destination repo comes from repo-controlled `frob.toml` | 01M9PB9WGAC8ZR3CM3GDSJ5F79 | open |
| 4 | low | `frob agent sync` copies a symlinked manifest source | 01M9PB9Y5G8KPFMR501XNEY213 | fixed |

### 1. Managed export writes follow symlinks (fixed)

`crunk_tokens::export::write_all` confined each generated file to the project root only lexically (`normalize_join` plus `starts_with`), then used `create_dir_all` and an atomic write. A repository that commits a directory symlink (`design -> /elsewhere`) and configures an export path through it made `crunk tokens write` write outside the root. The sibling `--out` path (`confined_out`) and `crunk new` already refuse symlinks; this path did not. The check now also rejects any existing symlink component below the root.

### 2. `frob doctor` executes a committed shim (open)

When `package.json` declares vitest or jest, doctor resolves `node_modules/.bin/<name>` upward from the working directory and runs it with `--version` (`doctor_js::runner_version`, `Program::Hook`). `node_modules` is normally ignored, but a repository that commits `node_modules/.bin/vitest(.cmd)` gets code execution on a bare `frob doctor`, with no trust gate. Suggested fix: read the version from `node_modules/<name>/package.json`, or gate the probe on the user trust store.

### 3. Mirror destination from repo config (open)

`mirror recreate` and `ticket proposals accept` resolve the destination through `--repo`, else `[mirror] repo` in the repository's own `frob.toml`, else `origin`, with no check that the configured repository matches the remote. A hostile config redirects ticket text to a repository the attacker controls (disclosure of private ticket content) or writes issues into a victim repository, using the user's token. Suggested fix: refuse a configured repo that differs from `origin` unless `--repo` is passed.

### 4. Agent sync follows symlinked sources (fixed)

`agent::engine::plan` read each manifest `src` with `fs::read`, so a committed symlink to a user file was copied into the agent home (and, for a hook, made executable and registered). Planning now refuses a symlinked source.

## Reviewed and sound

- Self-update: HTTPS-only with same-origin redirects, token sent only to the API root, SHA-256, size and API digest checks, in-memory extraction by basename with magic-byte check, size limits, atomic swap and rollback. Checksum and archive come from the same release (no independent signature).
- MCP (`gob-serve`, grimble serve tools): per-launch token with constant-time compare, read-only tools, validated arguments, 1 MiB line cap.
- Gallery triage server: loopback, Host and Origin checks, plain path components, symlink refusal. Residual (low): a single-threaded reader lets a slow drip block it (local denial of service).
- `crunk render` command mode runs `sh -c` from `crunk.toml`; documented and notice-labelled, with no trust gate. Treat a hostile `crunk.toml` as code.
- Tool trust (`frob-check`), `gob-exec` program resolution (absolute PATH entries only), GitHub client (no redirects, encoded segments), fragment symlink refusal, MAC-signed cache rows, terminal-escape sanitization, typed ULID ids.

## Not covered

`frob-ack` evaluation internals, ledger remote merge, `grimble-vet`, and the `crunk-tailwind` Node runtime were skimmed only.
