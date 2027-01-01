# Cut a release

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** owner

How-to guide (Diataxis: task). Read this if you are the owner cutting a frob
release; `<version>` stands for the version you cut (for example 0.533.13). It lists the one-time setup, the
steps for every release, and what to do when a step fails.

Design background is in [pm-and-releases.md](../design/frob/pm-and-releases.md). The commands
below were checked against the v2 binary's `--help` and the files named in each
section. Anything that could not be checked is gathered
in the last section, "Not verified".

## What a release does

1. `frob release cut` bumps every crate to one version (the wheels take it from
   Cargo at build time), compiles
   `CHANGELOG.md` from `changelog.d/` fragments, makes one commit on the base
   branch (the `[check] base` in `frob.toml`) and creates one annotated tag per
   product: `frob-v<version>`, `grimble-v<version>` and `crunk-v<version>`.
2. Pushing the tags starts `.github/workflows/release.yml`. Only the tag
   `frob-v*` triggers it.
3. The workflow runs these jobs: `artifacts` (the shared build-smoke workflow: the tag
   version must equal the `frob-cli` crate version, three archives per product, three wheels
   per product (Linux x86_64 and aarch64, Windows x86_64), and a fresh-runner smoke of every
   artifact), then `release` (GitHub release with the archives), `crates` (crates.io) and
   `pypi` (PyPI). The macOS archives and wheels are a separate best-effort path, see
   the macOS lesson at the end of this page: `macos.yml` (a `workflow_run` of this
   workflow) builds them on its own, and nothing above waits for it.
4. `crates` waits for your approval in the `crates-io` environment and `pypi`
   waits for your approval in the `pypi` environment. Both start after `artifacts`
   and are independent: PyPI does not wait for the (possibly hours-long, rate
   limited) crates.io publish. The `release` job needs no approval.

## One-time setup

Do these once, before the first tag is pushed. `frob release status` lists
"registry setup" as an unresolved owner action until this is done, but only in a
repository that sets `[release] registry_setup = true`; other projects never see it.

## Projects without Cargo

`frob release bump` and `cut` in a repository with no `Cargo.toml` edit only the
static project `version` of `pyproject.toml`; no Cargo file is created or
rewritten, and REL002 is not applicable (it names a wheel by its project `name`
when a Cargo workspace is present).

### 1. GitHub environment `crates-io`

In the repository on GitHub: Settings, Environments, New environment, name
`crates-io`.

- Required reviewers: add yourself.
- Deployment branches and tags: select "Selected branches and tags", add a tag
  rule `frob-v*`.

### 2. GitHub environment `pypi`

Same as above with the name `pypi`: you as required reviewer, and a tag rule
`frob-v*`.

### 3. PyPI trusted publisher

Three PyPI projects are published, `frob`, `grimble` and `crunk` (the `frob`
wheel depends on `grimble` at the same version). `frob` holds v1 up to 0.531.0.
`crunk` held the Python crunk 0.1.x from the now-archived lognd/crunk, which the Rust crunk
(which lives in this monorepo) supersedes from 0.533.0 (D87 lifted, docs/design/README.md D135;
the 0.533.0 upload of the crunk wheel is the workflow's behaviour as written); the `crunk`
PyPI project must list this repository as a trusted publisher before that
release is cut, or the upload job fails. Each
project must list this repository's workflow as a trusted publisher. On PyPI: project, Manage, Publishing, add a
GitHub trusted publisher with:

| Field | Value |
|---|---|
| Owner | `lognd` |
| Repository | `frob` |
| Workflow | `release.yml` |
| Environment | `pypi` |

Never add a PyPI token as a repository or environment secret. The workflow
uses trusted publishing, and a test in
`crates/frob-release/tests/it/release_workflow.rs` fails if the workflow reads a
`secrets.` value other than the crates.io `CARGO_REGISTRY_TOKEN` in the `crates`
job.

### 4. crates.io: the first publish of each crate uses a token

crates.io cannot configure trusted publishing for a crate that does not exist
yet, so the first publish of the 70 publishable crates uses a one-time token. The
`crates` job reads the `crates-io` environment secret `CARGO_REGISTRY_TOKEN` when
one is set (it logs "publishing with the environment's CARGO_REGISTRY_TOKEN") and
otherwise exchanges a trusted-publishing token. A stored token always wins, so it
must be deleted afterwards (section 5).

1. On crates.io create an API token with the `publish-new` and `publish-update`
   scopes (one-time; revoked after the first release). Scope it to the crate
   names if the form allows.
2. In the `crates-io` environment (not the repository, so only the `crates` job
   can read it) add the environment secret `CARGO_REGISTRY_TOKEN` with that
   token.
3. Confirm you own the reserved crate names (the owner action named by
   `frob release status`).
4. Reserve the crate names before the first release (below).
5. Push the tag. A partial publish resumes by re-running; versions already on
   the index are skipped.

#### Reserving names (`cargo dev publish --reserve`)

crates.io limits new crate names far more tightly than new versions: a small
burst, then about one new name per ten minutes, answering 429 with the time to
retry. Publishing 27 new names inside the release job would run for hours, so
reserve the missing names once from your machine with your own token. Each
placeholder is a code-free 0.0.0 crate (name, a description pointing at the
repository, the license), so the release then publishes only new versions.

```sh
cargo dev publish --reserve           # dry run: lists the missing names and the pacing plan
CARGO_REGISTRY_TOKEN=... cargo dev publish --reserve --apply
```

The first five names go out at once, then one every ten minutes; a 429 is waited
out within `--max-wait` (minutes, default 30). When the budget is spent the
command prints the next crate and the earliest retry time and exits 75;
re-run it then. It is resumable: names already on crates.io are skipped.

`cargo dev publish` (the release job) handles 429 the same way: it waits within
`--max-wait` and otherwise stops with exit status 75, naming the next crate and
the retry time, so re-running the job resumes there.

### 5. crates.io trusted publisher, after the first release

Once every crate exists, on crates.io open each crate's settings and add a
trusted publisher with: repository `lognd/frob`, workflow `release.yml`,
environment `crates-io`. Then delete the one-time `CARGO_REGISTRY_TOKEN` secret from the
`crates-io` environment (while it exists the job keeps using it instead of OIDC)
and revoke the token on crates.io. Later releases use the short-lived token the job gets
from `rust-lang/crates-io-auth-action`.

## Every release

Run these in a checkout of the base branch (the configured `[check] base`), with a clean tree. If the primary checkout has the base branch checked out and dirty, cut in an isolated clone instead, see "Cut in an isolated clone" below.
Use the v2 binary; on a machine that still has v1 on `PATH`, call the v2 binary
by its path.

### 1. Check readiness

```sh
frob release status <version>
```

Read the report: exit criteria, open tickets, fragments, CI on the branch tip,
and the unresolved items. The command never fails; it only reports. Add `--text`
for a human view. Fix blockers first.

Check the `[release] preview` list in `frob.toml`. The cut only bumps versions and compiles the
changelog; it never edits `frob.toml`, so a product that graduates from preview in this release
(as grimble did in <version>) must be removed from `preview` in its own commit BEFORE the cut. Otherwise
its tag message and its changelog heading still say "(preview)". The cut needs a clean tree, so
that edit cannot be made after it starts.

Preview the changelog section without
writing anything:

```sh
frob release changelog --version <version> --dry-run
```

### 2. Cut the release locally

The milestone `<version>` must exist. The cut refuses a dirty tree, a checkout off
the base branch, an existing tag, and a status that is not READY.

```sh
frob release cut <version> --dry-run   # the plan: files, changelog section, tags, readiness; writes nothing
frob release cut <version>
```

The first command applies the same refusals except readiness, which it reports as `not_ready` instead
of refusing, and changes no file, commit, tag or ledger event. The second makes the commit `chore(release): cut <version>` and the three tags locally and
records the cut on the milestone. Nothing is pushed yet. Look at it:

```sh
git log -1 --stat
git tag --list '*-v<version>'
```

To cut despite a not-ready status, add `--override --reason "text"`; the reason
is recorded on the milestone. Use it rarely.

### Cut in an isolated clone

When the primary checkout has the base branch checked out with uncommitted work, do not
stash or clean it. Cut in a separate clone instead (the 0.533.13 cut did):

1. `git clone` the repository from GitHub into a scratch directory. The clone has its own
   base branch and its own `frob-tickets` ref, so the cut cannot touch your checkout or the
   real ledger.
2. Set `user.name` and `user.email` in that clone (`git config`). Without them the cut fails
   with `E-GIT-IDENTITY`.
3. Run the dry run and the cut there, then steps 3 and 4 (docs, push the commit and tags).
4. If `frob release cut <version> --dry-run` reports NOT READY only because a superseded run
   was cancelled on the same commit that has a green run, cut with
   `--override --reason "text"` and name the green run in the reason. Any other not-ready
   cause is a real blocker.
5. The cut wrote the milestone-override, cut and transition events to the clone's local
   `frob-tickets`, which origin does not have. Transplant them to the real ledger: in a ledger
   clone, cherry-pick those commits from the clone's `frob-tickets` onto the real
   `frob-tickets`. Where the cherry-pick conflicts on the milestone file, keep origin's
   `milestone.md` and its `state = "released"`. Then push fast-forward only:
   `git fetch -q origin frob-tickets; git merge-base --is-ancestor origin/frob-tickets frob-tickets && git push -q origin frob-tickets:frob-tickets`.
6. After the cut, merge the base branch back into `working` so the bump and changelog
   commits reach it.

### 3. Regenerate the generated docs (a follow-up commit)

Every generated page is stamped with the version of the generator
(`<!-- GENERATED by frob v0.532.0 ... -->`), so after the bump nearly every page is stale.
`frob release cut` does not regenerate them: the cut runs inside a `frob` binary built at the
old version, while the stamp comes from the `cargo dev gen` build at the new one. Regenerate in
a separate commit on top of the cut commit:

```sh
CARGO_BUILD_JOBS=2 cargo dev gen all
git status --short
git commit -am "docs: regenerate after the <version> bump"
```

Expect changes on every release (version headers only, in several hundred files).

Leave the three tags where the cut put them, at the cut commit. Do not delete and re-make them
onto the docs commit. Rule REL001 compares each release tag with the commit the cut recorded,
and a tag moved after the cut is an error ("tag ... was moved: the cut recorded commit ...").
The docs commit is therefore a follow-up after the tagged commit, and the tagged commit itself
carries the old version headers. That is accepted.

Do not use `frob release cut --push` for a release whose docs are stale: it pushes the
commit and tags in one run, before the follow-up regeneration commit exists.

### 4. Push the commit and the tags

```sh
git push origin <base>      # includes the docs regeneration commit
git push origin frob-v<version> grimble-v<version> crunk-v<version>
```

`frob release cut <version> --push` does both in step 2, which skips step 3; do not use it. The `frob-v<version>` tag
starts the release workflow. The `grimble-v` tag starts nothing.

### 5. Approve the environments

Open the run in the repository's Actions tab (workflow `release`).

1. Wait for `artifacts` (its plan, build, wheel and smoke steps) to pass. The `release` job
   then creates the GitHub release with the archives by itself.
2. When `crates` shows "Waiting for review", approve the `crates-io`
   environment. The job prints the publish order in a dry run, then publishes
   the crates in dependency order.

   Publish status: every workspace crate ships in lockstep except the dev-only
   crates that carry `publish = false` (gob-dev, gob-mdtest, gob-testsupport,
   frob-docgen). gob-plan, gob-frameworks and crunk-tailwind are published
   crates, because grimble and the crunk-* crates depend on them and a
   published crate cannot depend on an unpublished one. The order is derived
   from `cargo metadata` (crates/gob-dev/src/publish.rs), so both always
   publish ahead of their dependents; path-only dev-dependencies add no edge.
3. `pypi` also shows "Waiting for review" once `artifacts` has passed, without
   waiting for `crates`. Approve the `pypi` environment. It uploads the nine smoked wheels (three per product). The macOS wheels are not
   published to PyPI for now.

Timeouts are in the workflows: in `build-smoke.yml` `plan` 10 minutes, `build` and `wheel` 60,
`smoke` 30; in `release.yml` `release` 15, `crates` 60, `pypi` 30. A job whose runner never schedules fails at its timeout
and does not block later releases.

### 6. Verify

```sh
frob release notes --version <version> --text
gh release view frob-v<version>
uv tool install --force frob==<version>
frob --version
cargo search frob-cli
```

`frob release notes` prints the CHANGELOG section of that version, which is
what the `release` job uses as the GitHub release body (any lead `notice`
fragment comes first); compare it with what `gh release view` shows. GitHub caps a
release body at 125,000 characters and rejects a longer one, so the `release` job cuts
the notes to 120,000 bytes at a line boundary and ends them with a link to the full
section in `CHANGELOG.md` at the tag. A first release with a very large section
(a first release can be about 347 KB) therefore shows a truncated body by design. Check also
that PyPI shows <version> of `frob`, `grimble` and `crunk`, each with three files, and that crates.io shows the
version for every published crate. (`cargo search frob-cli` is an example name;
use any shipped crate.)

## Dry run (builds and smokes everything, publishes nothing)

Before the first real release, or after changing the build, run the workflow by
hand: `gh workflow run release.yml --ref <branch>` (or Actions, release, Run
workflow). The `workflow_dispatch` trigger builds the three Linux and Windows archive sets and wheel sets from that ref and smokes every artifact on fresh runners (`macos.yml` builds and smokes the two macOS sets of the same dispatch in its own run). No
tag is needed (the tag check is skipped) and the `release`, `crates` and `pypi`
jobs are skipped (and `macos.yml` appends and publishes nothing for a dispatch) by `if: github.event_name == 'push'`, so no
environment is requested and nothing is uploaded anywhere. The only exempt target is macOS
x86_64, which is cross-built on an arm64 runner that cannot execute it.

The wheel build and the wheel smoke are the same on every OS: `cargo dev wheel
--out DIR [--target TRIPLE]` and `cargo dev wheel-smoke DIR VERSION` (Rust, in
`crates/gob-dev`; uv builds the maturin environment). Run them locally to
reproduce a wheel failure; there is no shell script to port per platform.

## Resume after a failure

Find the failing point, then use the matching row. Re-running never needs a new
version number.

### The cut failed (steps 2 to 4 above)

Re-run the same command: `frob release cut <version>`. It picks up where it
stopped; the failure matrix is in `crates/frob-release/src/cut.rs`.

| Failure | State left | Re-run |
|---|---|---|
| before the commit (bump, compile, CAS exhausted) | working tree restored | starts fresh |
| after the commit, before any tag | commit on base, no tags | finds the commit by its subject, tags and records |
| between two tags | commit and some tags | creates the missing tags, records |
| after the tags, before the `cut` event | commit and all tags | records only |
| after the `cut` event, before the transition | event written, milestone open | transitions only |
| after the record, the push fails | everything local and recorded | the version counts as cut: run the `git push` commands from step 4 |

A tag of the same name that points at another commit is never moved; the cut
stops with `E-CUT-TAG-EXISTS`. A recorded cut stops with `E-CUT-ALREADY`: cut
the next version instead.

### A tag was made by hand (REL001 fires)

A release tagged with plain `git tag` and already pushed or published is reported by
REL001 as "no recorded release cut". Do not delete a published tag. Record it instead:

```text
frob release adopt 0.1.0 --reason "cut by hand before frob"
```

`adopt` resolves the tags that `[release] tag` and `products` name for the version
(`v{version}` for a one-product repository, so `v0.1.0`), checks that each exists and
points at a commit (annotated or lightweight), and writes the same `cut` event
`release cut` writes, plus an `adopt` event carrying the actor and the reason. The
milestone for the version moves to released; when there is none, one is created already
released to hold the record. Git and the remote are not touched. A repeat returns
`already` and writes nothing. For several versions, run it once per version. REL001 can
still fire afterwards if the workspace version committed at a tag differs from the tag's
version; that is a wrong tag, not a missing record.

### `artifacts` failed at the plan step

The tag version differs from the `frob-cli` crate version, or the tag is not
`frob-vMAJOR.MINOR.PATCH`. A tag made by `release cut` agrees by construction.
If you tagged by hand, delete the bad tag locally and on origin, and use
`release cut`; a tag that is already published and correct is recorded with
`frob release adopt VERSION` instead.

### `artifacts` failed at build, wheel or smoke

In the Actions run, choose "Re-run failed jobs". The publishing jobs have not
started, because they need `artifacts`. If the cause is in the repository (a code or
workflow fix), a re-run uses the workflow file of the tagged commit, so the fix
needs a new patch version (for example the next patch) and a new cut.

### `release` (GitHub release) failed

Choose "Re-run failed jobs". If a half-made release exists and the re-run says
the release already exists, delete it with `gh release delete frob-v<version>`
(keep the tag) and re-run the job.

### `crates` failed partway

Choose "Re-run failed jobs" and approve `crates-io` again. `cargo dev publish`
skips every crate version already on the index, so the re-run
continues at the first unpublished crate. To see what is published and what is not without
publishing (the dry run prints the publish order; the real run is what skips
versions already on the index):

```sh
cargo dev publish --dry-run
```

You can also run `cargo dev publish` from your machine with
`CARGO_REGISTRY_TOKEN` set; it resumes the same way. The error names the crate:
"re-run to resume here".

A run that stops on the crates.io rate limit prints "stopped (resumable)" with the
next crate and the retry time; re-run the job after that time.

If a crate publishes but the index does not show it in time, the run fails with
a message that the version did not appear on the index; re-run the job.

### `pypi` failed

Choose "Re-run failed jobs" and approve `pypi` again. The upload uses
skip-existing, so files already on PyPI are skipped. The job refuses to run
unless exactly three wheels of each product are present.

### Trusted publishing is rejected

For PyPI or crates.io, compare the publisher entry with the table in the
one-time setup: owner `lognd`, repository `frob`, workflow `release.yml`,
environment `pypi` or `crates-io`. A mismatch in any field is rejected.

## Pin or yank

- To keep users on v1: `uv tool install frob==0.531.0` (see
  [upgrade-from-v1.md](../migration/upgrade-from-v1.md)).
- To withdraw a bad release from resolution, yank it. On PyPI use the project's
  release page (Manage, Yank). On crates.io run `cargo yank --version <version>
  <crate>` for each crate. A yank does not delete files and can be undone; fix
  forward with a patch release.

## Lessons from v1 (already in the workflow, do not undo)

- Linux wheels are built in the pinned `manylinux_2_28` image, not `auto`.
  Older images lack a glibc function the vendored tree-sitter sources need.
- macOS is best effort. Apple runners can sit unscheduled for a long time and once stalled
  releases and CI, and a macOS job inside `ci.yml` or `release.yml` put a red or cancelled
  mark on the tested commit even though nothing waited for it (`continue-on-error` is not
  honoured on a job that calls a reusable workflow). So `ci.yml` and `release.yml` carry no
  macOS job: `macos.yml` is a `workflow_run` workflow that follows `ci` (completed on
  the base branch, after `dev-publish` moved the `dev` tag) and `release` (requested by a
  `frob-v*` tag or a dispatch), builds both targets with `build-smoke-macos.yml`, then
  appends the archives (`append-dev`, `append-release`),
  only when the macOS build and smoke passed, and only adding files. Its checks belong to the
  `macos` workflow and the default branch tip, never to the tested or tagged commit. GitHub
  fires `workflow_run` from the copy on the default branch (`main`), so it works once this
  file has reached `main`. The macOS wheels are built and smoked but not published to PyPI for now. Its artifacts are named `macos-archives-*` and `macos-wheel-*` so the main jobs never fetch
  them. Users on a Mac without a binary compile from source, see
  [install-from-source.md](install-from-source.md).
- The macOS x86_64 archive and wheel are cross-built on the arm64
  `macos-latest` runner. The Intel runner image was retired and a job waiting
  for it blocked every later release.
- Every job has a timeout, so a stuck queue fails the run. The workflow queues
  releases one at a time and never cancels one in progress.
- Every artifact is smoked on a fresh runner before anything is published. The
  cross-built macOS x86_64 artifacts cannot be executed anywhere and are the
  one listed exemption.
- No registry token is stored for PyPI. crates.io uses a one-time token only
  for the first publish of each crate.

## Not verified

- The token fallback was tested as workflow structure only; no real first
  publish has run.
- The GitHub and crates.io and PyPI settings screens (environment tag rules,
  trusted publisher forms, the yank buttons) were written from the owner's
  steps and general knowledge, not exercised here.
- `gh release delete` and `cargo yank` flags were not run.
- `frob release forecast` does not exist yet and is not used.
- That the `release` job body equals the `frob release notes` output was read
  from the workflow, not observed in a real run.
- `frob release status` does not print a link to this guide yet.
- The 120,000-byte cut of the release notes in `release.yml` was written and read, not run against a real release.
- 0.532.0 was the first cut with this workflow; the resume steps for the
  workflow jobs rely on the skip logic in `cargo dev publish` and the
  `skip-existing` setting, which are tested with fakes, not against the real
  registries.

Why this exists: see the release card in [why/frob.md](../why/frob.md#releases).
