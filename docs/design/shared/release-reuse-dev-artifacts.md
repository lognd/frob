# Release without a rebuild: reuse the commit's dev artifacts

> **Status:** draft | **Owner:** frob | **Audience:** contributor

Design note, not implemented (ticket `01MAMDVPHFA4WHM8ZT7WGX2RK8`, ~WGX2RK8). The CI and
CD speed work that precedes it is in docs/design/shared/build-test-ci.md ("CI and CD speed
(~ci-cd-speed)").

## Problem

A release tag rebuilds what the commit's own CI already built. Measured on release run
51522151125: `release.yml` rebuilds the archives (Windows 39 min, Linux 18) and then rebuilds the
wheels from source (Windows 37, manylinux 18-19), after `ci.yml` built the same archives for the
dev channel (`dev-artifacts`) from the same commit. Release wall time is the slower of those two
builds, then smoke (5-8 min), `crates-verify` (13 min) and the manual gates. sccache
(ticket `01MAMDVNBM4YR0RMFHMHWP86MJ`) cuts the compile cost of the rebuild but not the link, the
smoke, nor the duplication itself.

## Proposal

1. `release.yml` plans the tag's commit, then looks for the dev-channel artifacts of that exact
   sha: the `dev` prerelease holds `<product>-<target>-<short sha>` archives and their `.sha256`
   files (the names `dev-publish` already writes), and the CI run's workflow artifacts are the
   same bytes.
2. If every archive of the five targets that `build-smoke.yml` builds exists for the full sha,
   download them, check each against its `.sha256`, and verify its provenance attestation
   (`gh attestation verify`, or the run id of the `ci` run that produced it, read from the
   artifact's workflow run and required to be a successful `ci` run on `experimental` at that
   sha). Anything missing, mismatched or unattested falls back to today's rebuild; the release
   never publishes an artifact it could not trace to the tagged commit.
3. Wheels are assembled from the already-built, already-smoked binaries instead of recompiled:
   `maturin` needs only the binary for a `bin` project, so `cargo dev wheel` gains a
   `--prebuilt <archive-dir>` mode that unpacks the archive binary into each product's maturin
   project and packages it (a seconds-long step per target). The manylinux wheel needs a binary
   linked against the old glibc, which the dist archive (built on the runner image) is not, so
   Linux wheels keep their container build and only Windows (and macOS, in `macos.yml`) take the
   prebuilt path. That alone removes the 37 min Windows rebuild, the longest release job.
4. Smoke runs unchanged on the reused artifacts on fresh runners (it already does).

## Why it is safe, and what it must not weaken

- The tag must still be reachable from main or experimental (the existing plan check).
- A reused artifact is the tested artifact: the same bytes `ci` smoked at that sha. Rebuilding
  gives a second compile whose output could differ (non-determinism); reuse removes that.
- The dev build is throttled to one an hour, so a release commit may have no dev artifacts. The
  fallback is the rebuild, so release is never blocked, only slower. A release cut should
  therefore run after `dev-publish` of the cut commit, which `frob-release` can wait for.
- `dev-artifacts` builds with `profile.dist` and the pinned dist version, the same inputs as the
  release archives, so nothing about the shipped binary changes.

## Expected effect

Release wall time after green CI drops from about 42 + 40 + 40 + 8 minutes of serial builds to the
download, the verification, the Linux wheel container builds (cached) and smoke, in the order of
40 to 50 minutes including the manual gates, instead of over two hours.

## Open points for the implementer

- Attestation is not produced today; either add `actions/attest` to `dev-artifacts` (needs
  `id-token` and `attestations: write`, dual approval territory) or rely on run-id provenance
  checked through the API.
- The dev prerelease prunes older assets; a release of an older commit falls back to a rebuild.
- `crates-verify` (13 min) is independent of the artifacts and can start at the tag; it already
  does not need `artifacts`.
