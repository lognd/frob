+++
id = "01MAPT9YZ9GMZFTR0RFCBSR4E7"
title = "Publishing copies the tested files; `main` moves last"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01M4065Y4N6DQG30TRSP2QNP8T"
reporter = "lognd"
created = "2026-12-25T14:40:00Z"
updated = "2026-12-25T14:40:00Z"
idempotency_key = "open-2026-12-F02"
labels = ["no-story", "design:open-points-2026-12"]
scope = [".github/workflows/release.yml", "crates/frob-release/**", "crates/gob-version/**", "docs/design/frob/**", "packaging/**", ".github/workflows/macos.yml"]

[[links]]
kind = "blocked-by"
target = "01MANM5551P26BHYV5JRR97YFM"

[[links]]
kind = "blocked-by"
target = "01MAPT9SZ35TS2NWW05GJKTPRV"

[[links]]
kind = "blocked-by"
target = "01MAPT9YAJ5C3XXFDZJ94S94DM"

[[acceptance]]
text = "No green run on this commit, by a push to `release/X.Y` or started by hand where there is no such branch, is `E-RELEASE-NO-RUN`; another sum is `E-RELEASE-BYTES`; nothing is compiled"
bound = false

[[acceptance]]
text = "The next call of `release cut` moves `main` forward after the job `public` was green, marks the milestone as released and sends the changelog section and the next number to `dev-next` as a batch"
bound = false

[[acceptance]]
text = "`Cargo.toml` on `dev-next` says `X.Y.0-dev`; REL004 compares the README with the newest section of the changelog; all three programs print number and commit; `build.rs` asks for no tag"
bound = false

[[acceptance]]
text = "No page and no workflow counts files by hand"
bound = false

[[acceptance]]
text = "The environments `crates-io` and `pypi` accept runs from `dev-next` only"
bound = false

[[acceptance]]
text = "`pip install frob` brings all three programs, and the job `public` tries it; macOS files are published when they are there, and the release page says what is missing"
bound = false

[[acceptance]]
text = "No name of a product stands in the code of a release (`fragment.rs`, `changelog.rs`, `rel004.rs`): the names come from the files of the repository, and a fixture with another name is released"
bound = false

[[acceptance]]
text = "What is public already is compared and left out when the workflow is started again"
bound = false
+++

`release.yml` builds nothing any more. It takes the files of the green run, compares the sums, publishes, and the job `public` downloads everything again as a user would. Then `main` moves to the tag.

Words: -dev.

Rules: REL004.

Takes away: `frob release changelog`.

Decided in FL14 (docs/design/shared/open-points-2026-12/04-frob.md#fl14). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F02.

no-story: the story behind it is the decision page; this ticket builds one part of it.
