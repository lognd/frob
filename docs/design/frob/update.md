# Update: `frob self update`, self-update from GitHub releases

> **Status:** draft | **Owner:** frob | **Decisions:** none | **Audience:** contributor

Provenance: ticket 01M9N1GDHZEJJE83AZY2VQ4D4F. Code: `crates/frob/src/update/`.

`frob self update` replaces the running frob with a newer release, then offers the same for grimble
and crunk when they are installed. It decides what is newer without the network; the network
supplies only the release facts.

## 1. Identity and order

Every build embeds its identity at build time (`crates/frob/build.rs`): the base version
`X.Y.Z`, the commit sha, the commit time, and whether it is a release (an exact `frob-vX.Y.Z`
tag) or a dev build. A dev build is `X.Y.Z-dev+<sha>`.

| Compare | Order |
|---|---|
| stable vs stable | semver |
| dev built from `X.Y.Z` vs stable | after stable `X.Y.Z`, before stable `X.Y.(Z+1)` |
| dev vs dev | same commit is equal; otherwise commit time |

Decisions, table-driven in `update/identity.rs`:

| Installed | Channel | Result |
|---|---|---|
| stable older than latest stable | stable | upgrade |
| stable equal to latest | stable | up to date |
| stable newer than latest (unreleased) | stable | up to date, never a downgrade |
| dev newer than latest stable | stable | up to date (`dev-ahead-of-stable`), never a downgrade |
| dev older than a stable that overtook it | stable | upgrade |
| dev older than the dev release | nightly | upgrade |
| dev same commit or newer | nightly | up to date |
| stable | nightly | upgrade only when the dev release is newer, else up to date |
| anything | `--version X.Y.Z` | install exactly that stable, up or down |
| either commit time unavailable | nightly | unknown, no install: the conservative answer is "do not downgrade" |

## 2. Release source and the fast path

The source is the GitHub releases of `lognd/frob`, behind the `ReleaseSource` trait so tests
never use the network. One stable release (`frob-vX.Y.Z`) carries the archives of all three
products; the rolling `dev` prerelease carries `<tool>-<target>-<sha12>` archives.

Fast path: one `GET /releases` call, cached in `update-cache.json` under the per-user state
directory. A cache younger than 10 minutes is used with no request; an older one is
revalidated with `If-None-Match`, and a 304 costs no rate limit. `--refresh` skips the TTL.
Honest deviation from "one call": a nightly comparison, or a build with no embedded commit time,
may add one `GET /commits/<sha>` per unknown sha; results are cached permanently since a commit
time never changes (the dev release's own `published_at` is stale and is not used).

No token is sent by default. `GH_TOKEN` or `GITHUB_TOKEN` from the environment is used only to
lift rate limits, and only on requests to the API host. The User-Agent is `frob-update`.

## 3. Consent

frob itself updates when invoked (unless `--check` or `--dry-run`). grimble and crunk are
considered only when found next to frob or on `PATH`.

| Situation | Sibling behaviour |
|---|---|
| `--check` | report, install nothing |
| `--dry-run` | report "would update", install nothing |
| `--yes` | install |
| terminal, no `--no-prompt`, not `--json` | ask per tool |
| otherwise | report as available, never install silently |

## 4. Integrity

The release publishes a `.sha256` file per archive and the API gives `digest: sha256:...` and
`size`. Finding: no signed attestation is published, so the checksum file is the strongest
available. The download must match the size, and the digest or checksum file (both when both
exist). With neither, the install is refused (`E-UPDATE-NO-CHECKSUM`).

## 5. Replacing the executable

The new binary is staged beside the target and run once (`--version`) before it is kept.
Unix: atomic rename over the target. Windows: rename the running exe to `.old`, rename the new
one in, self-check, and roll back on failure; the `.old` is removed on the next start. A failed
swap leaves the previous build in place, never a partial install.

Installs owned by a package manager are refused by path, with the remedy: cargo
(`cargo install frob-cli --locked --force`), pip/maturin under `site-packages`
(`pip install --upgrade frob`), Homebrew (`brew upgrade frob`), and Nix.

## 6. Output and exit codes

| Exit | Meaning |
|---|---|
| 0 | nothing to update, or updated, or the user declined a sibling |
| 1 | an update exists and was not installed (`--check`, `--dry-run`, or no consent); `--json` keeps the data |
| 2 | usage |
| 3 | refused with a remedy: offline, rate limited (E-UPDATE-RATE-LIMIT), 404, no archive for this platform, integrity mismatch, package-managed, not writable, install failure |
| 4 | internal |

`--json` data: `channel`, `mode`, `available`, `updated`, and `tools[]` with `tool`, `path`,
`installed`, `offered`, `action` (`updated`, `would-update`, `available`, `declined`,
`current`, `unknown`, `managed`, `failed`), `reason`, `note`, `sha256`, `verified`.

## 7. Known limit

A dev release is identified by its commit, not by a base version, so a dev build that has not
embedded a commit time is ordered by looking the time up; if that fails the answer is unknown.
