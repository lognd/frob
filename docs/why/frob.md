# Why frob: what each part catches

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user

Explanation (Diataxis: why). One collapsible card per frob verb family. Each card
says what the verb does, why it matters, a real story (a public incident, or a
commit from this repository's own history), and where to read the details. Click a
card to open it. How to read a card is in the [index](README.md).

Honesty rules for this page: every public story below was fetched and read at the
URL given, and every repository story is a commit hash that exists in this
repository's git history, quoted as its subject and body say. Where no verified
story exists, the card says so instead of inventing one. Stories describe
processes and systems, not the people involved.

## The ticket ledger

<details>
<summary><strong>Tickets in git</strong>: <code>ticket new, update, close, doctor</code></summary>

**What it does.** Keeps every ticket as append-only event files in git, so a
ticket's history is reviewed and merged like code. `ticket doctor` re-folds the
ledger and reports drift, dangling links and event-order problems.

**Why it matters.** Work tracked in a side system drifts from the code it
describes. When two people (or two agents) update the same ticket at once, a
plain record can silently keep only one of the changes. An append-only ledger
turns that into a merge you can see.

**Story from this repository.** Commit `59ada319bc` (2026-12-02), "a concurrent
index rebuild can no longer regress the shared index under a planning writer,
which lost a label add". Its message explains the interaction: one writer read
the stored index key, then rebuilt the whole index from a tree it had read
earlier and replaced the shared index file unconditionally. A second writer had
advanced the index in between, so its change was overwritten under a
matching-looking key. A third handle then planned a change from that stale
ticket and committed it, dropping the other writer's label. The fix refuses the
rebuild when the stored key moved, and re-plans updates when the key no longer
matches the tip. Two writers, each correct alone, lost an edit together.

**Public story.** None verified for this card; omitted rather than guessed.

**Covers.** [`frob ticket`](../reference/cli/frob.md), rules
[TICK001](../reference/rules/TICK001.md) (frontmatter differs from the fold),
[TICK002](../reference/rules/TICK002.md) (ticket not on base),
[TICK003](../reference/rules/TICK003.md) (dangling link). Guides:
[quickstart](../guides/quickstart.md), [ticket-branch](../guides/ticket-branch.md);
design: [tickets](../design/frob/tickets.md).

</details>

## Working on a ticket

<details>
<summary><strong>Leases and scope</strong>: <code>work, requeue, lease, claim</code></summary>

**What it does.** `frob work` leases a ticket, creates its worktree and branch,
and moves it to in-progress. The lease carries the ticket's scope globs, so two
tickets cannot quietly claim the same files; `claim` verbs add heartbeats, idle
notices and eviction that parks the holder's work instead of deleting it.

**Why it matters.** Parallel work is only cheap when overlap is known before
the edits happen. Finding it at merge time means redoing work, or worse, merging
two halves that were never meant to meet.

**Story from this repository.** None verified for this card. The nearest
commits are about check and land locks, which are on the agents and land cards.

**Public story.** None verified for this card; omitted rather than guessed.

**Covers.** [`frob work`](../reference/cli/frob.md), `frob lease list --contention`,
`frob claim`; rule [SCOPE001](../reference/rules/SCOPE001.md) (path outside lease),
[CLAIM001](../reference/rules/CLAIM001.md). Guides:
[quickstart](../guides/quickstart.md); design:
[distributed tickets](../design/frob/distributed-tickets.md).

</details>

<details>
<summary><strong>Planning</strong>: <code>board, cycle, milestone, plan, stats</code></summary>

**What it does.** A scrumban board with WIP limits, cycles that carry unfinished
work, milestones with exit criteria, `plan` to propose tickets for design
entities nobody is implementing, and `stats` that reports a figure as
Unresolved when it has too little history.

**Why it matters.** Backlogs rot quietly: tickets age, ready work has no size,
cycles overflow. The rules turn each of those into a finding someone must
answer, so planning debt is visible before a release is blocked by it.

**Story from this repository.** Commit `d0c6518512` (2026-11-02), "raise
ready-ticket age limit to 60 days". Its message: seven low-priority tickets had
crossed the 30-day PM008 limit, and 23 sandbox/WASM tickets were dropped as
deferred past 0.533.0. The rule did its job (it surfaced stale work); the
commit shows the honest answers, a changed limit and explicit drops.

**Public story.** None verified for this card; omitted rather than guessed.

**Covers.** [`frob board show`](../reference/cli/frob.md), `cycle`, `milestone`,
`plan`, `stats`; rules [PM008](../reference/rules/PM008.md) (ticket aged),
[PM009](../reference/rules/PM009.md) (ready unsized),
[PM010](../reference/rules/PM010.md) (cycle over capacity),
[PM013](../reference/rules/PM013.md) (WIP limit exceeded),
[PM002](../reference/rules/PM002.md) (milestone epics incomplete).

</details>

## Checking and trust

<details>
<summary><strong>check, and what it is allowed to run</strong>: <code>check, trust, --trust-from</code></summary>

**What it does.** `frob check` runs the rules and exits non-zero at or above
`fail_on`. Tool stages declared in the repository run only when they are trusted.
`--trust-from REF` trusts only the pack lock at a protected ref (in CI, the
base branch): a pack absent from it is reported Unresolved as
`untrusted-in-change`. `frob pack trust` reviews untrusted packs, at a terminal, with
a person.

**Why it matters.** A change that edits the checker's own configuration can
make itself pass. Trust has to come from a place the change cannot write to.

**Story from this repository.** Commit `dbd330c9bd` (2026-12-06). Its message:
`frob check --trust-from origin/main` failed with `E-TRUST-FROM-SELF` on every
push to main, because the push had already moved `origin/main` onto the checked
commit. The check step now picks the trust base in shell: `origin/main` unless
HEAD is already contained in it, then the push's previous tip, else `HEAD^1`.
The guard was right to refuse (it is `456241caf3`, "reject --trust-from the
checked commit"); the wiring around it was the bug.

**Public story.** The npm package `event-stream` was handed to a new
maintainer who asked for it. A later release (3.3.6) pulled in a dependency,
`flatmap-stream`, that commenters on the report say carried an encrypted payload
aimed at one downstream package. They recommend pinning to `event-stream@3.3.4`,
and the page says npm yanked the malicious version. Source (the original issue, fetched):
<https://github.com/dominictarr/event-stream/issues/116>. The thread contains
unverified speculation about motive; only the hand-over, the dependency and the
version facts are used here. The lesson for `--trust-from`: reviewing a new
dependency or pack is a separate decision from trusting its predecessor.

**Covers.** [`frob check`](../reference/cli/frob.md), `frob pack trust`; rules
[PACK001](../reference/rules/PACK001.md) (pack lock mismatch),
[CI001](../reference/rules/CI001.md) (pinned ref),
[CI002](../reference/rules/CI002.md) (permissions missing). Guide:
[hooks](../guides/hooks.md).

</details>

<details>
<summary><strong>Pack locks and digests</strong>: <code>pack lock, tree digests</code></summary>

**What it does.** A pack (a set of rules or detectors) is pinned in a lock with
a digest of its tree, so what runs is exactly what was reviewed.
[PACK001](../reference/rules/PACK001.md) fires when the lock and the pack
disagree.

**Why it matters.** "It is the same thing I reviewed" has to be a checked fact.
Release artifacts and source can differ without anyone noticing, unless a
digest is compared.

**Story from this repository.** Commit `590b856f9b` (2026-12-06), "refresh the
core-effects pack lock for the clap atoms change". A pack's content changed (the
clap atoms), so its lock had to move with it. Only the subject is quoted.

**Public story.** xz-utils 5.6.0 and 5.6.1. The report by Andres Freund states
that the release tarballs contained an obfuscated script in
`m4/build-to-host.m4` that was, in his words, "solely in the distributed
tarballs", and that `build-to-host` is not used by xz in git. Source (fetched):
<https://www.openwall.com/lists/oss-security/2024/03/29/4>. A second case:
Codecov's Bash Uploader was altered from 2021-01-31 and found on 2021-04-01
when a customer compared the script's SHA sum with the one published on GitHub
and found a mismatch. Source (fetched):
<https://about.codecov.io/security-update/>. In both, a digest comparison is
the check that works.

**Covers.** [PACK001](../reference/rules/PACK001.md),
[PACK002](../reference/rules/PACK002.md),
[PACK005](../reference/rules/PACK005.md), `frob pack trust`.

</details>

## Evidence and tests

<details>
<summary><strong>Only the tests the change reaches, and the proof</strong>: <code>test, ticket evidence</code></summary>

**What it does.** `frob test run` runs only the tests that reach the files changed
against a base and records the evidence; `ticket evidence` binds that proof to
an acceptance criterion. A ticket cannot close until its criteria have bound
evidence.

**Why it matters.** "CI is green" says only that the tests that exist passed.
The question for a change is whether the tests that reach it ran, and whether
anything checks the property that broke.

**Story from this repository.** Ticket `~GZ4NM0Y` (closed in commit
`63e623e23d`, 2026-10-14): "TOOL001 pre-existing match is keyed on the raw
failure excerpt, so a tool stage already red on the base is NEW on every land
when its output varies (timings, ordering)". Evidence compared on text that
changes run to run misjudged old failures as new ones. The title is quoted;
the commit has no body.

**Public story.** Cloudflare, 2 July 2019. Cloudflare's post-mortem says the
test suite passed but that what it "didn't do was test for runaway CPU
utilization by the WAF", and that the procedure for a rule change "specifically
allows it to be pushed globally". Cloudflare then
committed to staged rollouts and performance profiling in the test suite.
Source (fetched):
<https://blog.cloudflare.com/details-of-the-cloudflare-outage-on-july-2-2019/>.

**Covers.** [`frob test run`](../reference/cli/frob.md), `frob ticket evidence`;
rules [COV001](../reference/rules/COV001.md),
[COV003](../reference/rules/COV003.md),
[COV004](../reference/rules/COV004.md),
[TEST001](../reference/rules/TEST001.md). Guide:
[coverage](../guides/coverage.md).

</details>

<details>
<summary><strong>Acknowledging symbols</strong>: <code>ack, graph why, graph affects</code></summary>

**What it does.** `frob ack` records the digests of acknowledged symbols in
`frob.lock` and commits it, so a reviewed function stays reviewed until it
changes. `graph why` and `graph affects` explain a finding and list the
transitive dependents of a symbol.

**Why it matters.** Signing off "this was fine" must expire when the code
changes, not live forever. Without a digest, an acknowledgement is just a
comment.

**Story.** None verified for this card; neither a public incident nor a
specific repository commit with a quotable body. Omitted rather than guessed.

**Covers.** [`frob ack`](../reference/cli/frob.md), `frob graph`,
[`frob:accept` directives](../reference/directives.md).

</details>

<details>
<summary><strong>Baselines, dismissals and reviews</strong>: <code>baseline adopt, dismiss, approve</code></summary>

**What it does.** `baseline adopt` records the standing findings of a rule as
debt under a reason and an owning ticket. `rule dismiss` records a finding as
dismissed with a reason in the precision history. `approve accept:PATH:RULE` records a
second-identity review of an inline `frob:accept`.

**Why it matters.** Teams adopting a checker on an old codebase face a choice:
turn it off, or drown. A baseline lets old debt stand while new debt fails
([BASE001](../reference/rules/BASE001.md) fires when it grows), and the owner
and reason keep it from becoming permanent by accident.

**Story from this repository.** The DUP001 (duplicate code) stopgap. Commit
`51810dac40` (2026-11-30), "gate DUP001/DUP002 at 200 tokens until the clones
are folded", added four lines to `grimble.toml`. Commit `2b01f71133` (the same
day) raised the DUP001 token budget to 8M "so the repository's own walk is
examined". Commit `76d152a6a2` (2026-12-07), "DUP001 runs on this repo;
dup_min_tokens 300, with a guard test on the work budget", and `ec3d8d168c`
("dup_min_tokens back to 300; a larger size costs more work and 700 exceeds the
limit") settled it. The gate was a stated, temporary compromise; the follow-up
commits are the work of paying it back.

**Public story.** None verified for this card; omitted rather than guessed.

**Covers.** `frob baseline`, `frob rule dismiss`, `frob approve`; rules
[BASE001](../reference/rules/BASE001.md),
[BASE002](../reference/rules/BASE002.md) (baseline ticket dead); the
[less-common verbs](../guides/less-common-verbs.md) guide.

</details>

## Landing

<details>
<summary><strong>Land and the land train</strong>: <code>land, train status, run, drain, drop</code></summary>

**What it does.** `frob land` lands one or more leased ticket branches onto the
base branch, closes the tickets and cleans up, under a land lock; it can wait
and retry when the base moves. `--train` enqueues the ticket and waits for the
batched train to land it.

**Why it matters.** Two changes that each pass alone can break the base
together, because neither was tested against the other. Landing one at a time,
against the real tip, closes that gap.

**Story from this repository.** Commit `6a38874f6d` (2026-12-05), "report no
live holder of a free lock, refuse a failed lockfile stage or reset, prune by
file, tie train liveness to the lock and keep a worktree when the lease
snapshot fails". Each clause is a way a land could go wrong half way: a
lockfile stage that failed but was not refused, a train that looked alive while
its lock was free, a worktree removed when its snapshot had failed. Only the
subject is quoted. A second case, commit `db136fffc4` (2026-12-07): the
changelog fragment says serde_json was bumped to 1.0.157 to fix RUSTSEC-2026-0649
and RUSTSEC-2026-0650, and that `cargo deny` had failed on both. A dependency
advisory is not something unit tests exercise; it surfaces only where a
`cargo deny` stage runs.

**Public story.** GitHub, 23 April 2026. GitHub's availability update says pull
requests merged through merge queue with the squash method "produced incorrect
merge commits", reverting earlier changes in affected cases; "658 repositories
and 2,092 pull requests were affected", merges outside the queue were not, and
some default branches were left in an incorrect state that GitHub could not
repair automatically. GitHub said the incident "exposed multiple process
failures" and that it is changing them. Source (fetched):
<https://github.blog/news-insights/company-news/an-update-on-github-availability/>.
The post does not give technical detail on the cause (it points to a separate
root-cause write-up that was not read for this page), so none is claimed.
GitHub said its first estimate was higher because it was "intentionally
conservative".

**Covers.** [`frob land`](../reference/cli/frob.md), `frob train`,
[`frob coord status`](../reference/cli/frob.md); rules
[TICK002](../reference/rules/TICK002.md). Guide:
[quickstart](../guides/quickstart.md) section 8.

</details>

## Releases

<details>
<summary><strong>Release cut, bump and lockstep versions</strong>: <code>release status, bump, cut, adopt</code></summary>

**What it does.** `release status` reports readiness (criteria, open tickets,
fragments) and never fails; `release bump` sets one lockstep version on every
crate and pin; `release cut` bumps, compiles the changelog, makes one commit,
tags and records the cut.

**Why it matters.** A release is the one step that cannot be taken back: the
package registry keeps what it is given. Half-updated versions and
unpackageable crates have to be found before the tag, not by the publish job.

**Story from this repository.** The 0.533.x series. Commit `e7ee93b511`
(2026-12-06): "cargo publish verifies the packaged tarball, which holds only the
crate directory, so gob-ir's include_str! of ../../../packs failed the 0.533.2
publish." The fix mirrors embedded files into each crate, adds the PKG001 guard
and a `crates-verify` job. Commit `806d830ace` (2026-12-06): `cargo package
--workspace` also validated the `publish = false` members, "and failed 0.533.3
before any build ran"; it now packages only publishable crates. Cuts for
0.533.1, 0.533.2, 0.533.3 and 0.533.4 are separate commits
(`a8baac9012`, `fd0633b4a8`, `0cda8dfedf`, `e59fcd7154`). Each failure was
something only the real publish path could see, which is why the verify job
now runs before the release job.

**Public story.** Knight Capital, 1 August 2012. The SEC's order (release
34-70694) says that during a staged deployment of new code to eight servers, one
technician did not copy the new code to one server; no second technician
reviewed the deployment, and "Knight had no written procedures that required
such a review". The old, defective code still on that server then ran when the
repurposed flag arrived, and Knight "lost more than $460 million" (paragraphs 15
and 26 of the order). Source (fetched, text extracted from the PDF):
<https://www.sec.gov/files/litigation/admin/2013/34-70694.pdf>. Also fetched,
the SEC press release summarising it:
<https://www.sec.gov/newsroom/press-releases/2013-222>. A release step that
verifies every target from one list is the check that deployment lacked.

**Covers.** [`frob release`](../reference/cli/frob.md); rules
[REL001](../reference/rules/REL001.md),
[REL002](../reference/rules/REL002.md) (lockstep version mismatch),
[CI008](../reference/rules/CI008.md) (publish untagged). Guide:
[release](../contributing/release.md).

</details>

<details>
<summary><strong>Changelog fragments</strong>: <code>ticket fragment, release changelog, release notes</code></summary>

**What it does.** Each change writes its own `changelog.d/<ULID>.<type>.md`;
`release changelog` compiles them into one section. [REL003](../reference/rules/REL003.md)
requires a fragment for a change that needs one.

**Why it matters.** A single shared changelog file is the file everyone edits at
once, so it conflicts every time. One file per change merges cleanly, and the
release can say exactly what shipped.

**Story from this repository.** Commit `b0a48e718d` (2026-12-06), "hash
changelog sections over LF so CRLF checkouts verify; refuse conflict markers in
fragments". The release records a hash of each compiled changelog section; on a
Windows checkout with CRLF line endings the same text hashed differently, so
verification failed for text that had not changed. Related commits in the same
history rename fragments to valid names (`8d91a75271`) and
use the right fragment type (`d34bf0a113`). The subject of `b0a48e718d` is
quoted; the explanation of the hash check is read from it, not from its
(empty) body.

**Public story.** None verified for this card; omitted rather than guessed.

**Covers.** `frob ticket fragment`, `frob release changelog`, `frob release
notes`; [REL003](../reference/rules/REL003.md). Guide:
[changelog fragments](../contributing/changelog-fragments.md).

</details>

## Health and agents

<details>
<summary><strong>doctor, refresh and the stale-build warning</strong>: <code>doctor, refresh</code></summary>

**What it does.** `frob doctor` reports toolchain, git, cache, config and ledger
health and never fails on findings. `frob remote refresh` probes the remote for
freshness, bounded and without prompting. frob and its sibling binaries compare
build ids and warn when they differ.

**Why it matters.** Many failures are not in the code but in the environment: an
old binary on the path, a stale cache, a backup nobody checks. If the report is
only read when something is already broken, it comes too late.

**Story from this repository.** Ticket `T-4001`, filed in commit `df6735d74b`
(2026-09-06): "Two different builds both report 0.530.0, so consumer bug
reports cannot be checked against main (F-216 was already fixed and
unverifiable)". The follow-up, commit `bc0100c54c` (2026-11-01), "end-to-end
build-mismatch test via a fake_sibling build mode", has a fragment saying "the
fake sibling used in tests can now report a chosen build id, and an end-to-end
test covers the stale-build warning". Commit `346d14a0ce` (2026-12-05) lets the
release smoke checks accept a tagged build that reports `<version>+<build id>`.
A version number that two different builds share is no version at all.

**Public story.** GitLab, 31 January 2017. GitLab's postmortem says the daily
`pg_dump` ran an older version than the database, so it failed; the failure
emails were rejected because DMARC was not configured for cron mail, so the
team did not learn in time; Azure disk snapshots were not enabled for the
database servers; and no one owned testing the backup procedures. When
about 300 GB of the primary was deleted by mistake, the team restored from a
snapshot about six hours old and records created in that window (roughly 5,000
projects, 5,000 comments and 700 user accounts) were lost. Source (fetched):
<https://about.gitlab.com/blog/postmortem-of-database-outage-of-january-31/>.
Checks that nobody reads, or that fail with no one watching, are the pattern
`doctor` exists to break.

**Covers.** [`frob doctor`](../reference/cli/frob.md), `frob remote refresh`,
`frob ticket doctor`; rule [READ001](../reference/rules/READ001.md) (unreadable
file).

</details>

<details>
<summary><strong>Agents and the shared machine</strong>: <code>agent, coord, work --here</code></summary>

**What it does.** `frob agent` verbs install the hook handlers for coding
agents, print a bounded brief of the leased ticket, store a command's full
output content-addressed and print head and tail, and run heavy commands under
a shared build lock. `frob coord status` lists the live full checks of every
worktree.

**Why it matters.** Several agents on one machine contend for memory, build
directories and locks. Without coordination the failures look random: a build
that ran out of memory, a check that read another worktree's output.

**Story from this repository.** Commit `3f03e7e3db` (2026-12-05), "reclaim
forged check locks, refuse a symlinked .frob, and report a failed lock restore"
(subject only quoted), and commit `ad774362be`, "probe process liveness on
Windows and non-Linux unix so stale locks reclaim". A lock whose owner is gone
must be told apart from a lock that is held.

**Public story.** None verified for this card; omitted rather than guessed.

**Covers.** [`frob agent`](../reference/cli/frob.md), `frob coord status`;
guides [hooks](../guides/hooks.md) and
[agent ground rules](../contributing/agents.md).

</details>

## The rest of the surface

<details>
<summary><strong>Mirror, doc remap, rule tooling, tour and the small verbs</strong></summary>

**What they do.** `mirror` renders a tracker-independent projection of a ticket
for an issue tracker; `doc remap` rewrites links and citations when
anchors move; `rule test`, `rule check`, `rule fmt`, `rule new` and `rule why`
author and debug rules; `tour`, `profile` and `teach` adapt explanations to the
reader; `schema` and `serve` expose the JSON schemas and MCP read-only tools.

**Story.** None; these are tools around the cards above and have no incident of
their own that was verified for this page.

**Covers.** [`frob` command reference](../reference/cli/frob.md),
[rules](../reference/rules/README.md),
[less-common verbs](../guides/less-common-verbs.md).

</details>

## What was left out, and why

- No public story was invented for tickets, leases, planning, acknowledgements,
  baselines, changelog fragments, agents and the small verbs. Searches for a
  documented incident matching each did not turn up a source that was fetched
  and read, so the cards say so.
- The merge-queue explainers found by search (green-green or diamond merges) were
  vendor material without a named incident, so they are not cited. The one
  incident used, GitHub's, comes from GitHub's own post.
- Percentages and counts appear only where the cited source states them.
