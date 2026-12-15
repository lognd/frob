# Why grimble: what each part catches

> **Status:** current | **Owner:** grimble | **Decisions:** none | **Audience:** user

Grimble is the rule language and checker for how a codebase is put together: what each part of it may do, who owns it, how it connects to other parts, and whether the design written down still matches the code. Each card below is closed by default. Open one to see what a rule family catches, why that matters in plain words, a real story (a public incident with a source, or a commit from this repository), and the rule ids and commands that catch it.

Every rule id links to its generated page under [docs/reference](../reference/rules/). Every story is either linked to its source or quotes a commit hash that you can check with `git show <hash>`. Where no public story could be verified, the card says so instead of inventing one. Stories describe what a source reports and make no claim that grimble would have prevented the incident.

Companion pages: [why crunk](crunk.md), and the CLI list in the [grimble reference](../reference/cli/grimble.md) (`grimble --help`).

## Capabilities: who may touch the network, the disk and other processes

<details>
<summary><strong>Undeclared capabilities</strong>: code uses the network, files, processes or secrets that its owner never granted (CAP001, CAP002, CAP004 to CAP007, CAP009)</summary>

**What it catches.** A part of the code calls something that reaches outside itself (`net.connect`, `fs.write`, `process.spawn`, `env.read`) and the model never said that part may.

**Why it matters.** Most damage from a bad dependency or a rushed change is an ordinary-looking call: read an environment variable, open a socket, run a command. Deny by default turns each of those into a visible, reviewed line (`may fs.write("<path>") at "<file>::<symbol>";`) with an owner and an expiry, instead of something nobody notices.

**Real story (public).** A user reported on the event-stream issue tracker that the package had gained a dependency, `flatmap-stream`, carrying an encrypted payload. The thread records that the original author had handed the module to a new maintainer who asked for it, and commenters concluded the payload aimed at wallet-related libraries and sent wallet data to remote hosts. These are the commenters' analyses, not confirmed findings. Source: [dominictarr/event-stream issue 116](https://github.com/dominictarr/event-stream/issues/116) (fetched). The lesson for design: a new dependency is a new set of effects, and the question "what may this part of the code do?" needs an explicit answer. Grimble does not stop a maintainer handover; it makes the resulting new network or file use show up as a CAP001 finding against the node that owns the caller.

**Real story (this repository).** The checker itself had to learn what is not a capability. Three commits show it:

- `17ebdd722a` "fix(gob-ir): a clap builder re-exported through gob_cli is not a process spawn": CLI definitions written as `gob_cli::clap::Command::new` had been counted as `process.spawn`.
- `25e22a0506` "fix(gob-ir): a super/self/crate head from a glob import no longer hides a non-process crate root": a test module's `use super::*;` made the same path read as a process spawn again, because the glob added a `super::` head before the check looked at the crate root. The changelog entry says CAP001 now skips that head.
- `4cebbc8034` "fix(caps): imports rooted in clap re-exports and dev-dependencies no longer fan CAP001 uses into src nodes": a method call with an unproven receiver listed a crate's `[dev-dependencies]` as name-only candidates, so test-only helper crates fanned capability uses into nodes that cannot call them.

An earlier commit, `cf1ebaa95f` "name-only call edges no longer hide capability uses", is the opposite failure: a method guessed by name alone was treated as a resolved edge, so a same-named method on an unrelated class could hide a real use. The fix tags edges with how they were found and judges name-only edges like unresolved calls. Both directions matter: too eager reports teach people to ignore the rule, too lenient ones hide real use.

**Caught by.** [CAP001](../reference/rules/CAP001.md) (use without grant), [CAP002](../reference/rules/CAP002.md) (grant never used), [CAP004](../reference/rules/CAP004.md) (an excuse hides a use), [CAP005](../reference/rules/CAP005.md) (grant without acknowledgement), [CAP006](../reference/rules/CAP006.md) (grant above the ceiling), [CAP007](../reference/rules/CAP007.md) (expired grant), [CAP009](../reference/rules/CAP009.md) (exception that silences nothing). Commands: `grimble check`, `grimble why <file:line|file::symbol>`, `grimble matrix`, `grimble shrink`, `grimble status`.

</details>

<details>
<summary><strong>Dependency vetting</strong>: unreviewed additions, advisories, lookalike names, yanked releases (VET001 to VET008)</summary>

**What it catches.** A lockfile change that adds a direct or transitive dependency nobody vetted, a known advisory, a second version of the same crate, a licence problem, a yanked release, an unmaintained package, or a name that looks like a popular one.

**Why it matters.** Installing a package runs someone else's code with your environment. Review has to happen when the dependency arrives, not after the build is already trusted.

**Real story (public).** On 1 August 2017 a user reported that the npm package `crossenv`, a lookalike of the popular `cross-env`, was sending environment variables from its installation context out to a remote host. npm removed it and about 40 related packages and advised anyone who installed them to revoke and replace any credentials in their shell environment. npm estimated at most 50 real installations of `crossenv`. Source: [npm blog, crossenv malware on the npm registry](https://blog.npmjs.org/post/163723642530/crossenv-malware-on-the-npm-registry) (fetched).

**Real story (this repository).** `c403b0bd49` "fix(grimble-vet): exempt allowlisted crates from VET004 and allowlist workspace duplicates" (2026-11-02) exempts allowlisted crates from the duplicate-version rule VET004: two checks, one reviewed list, and they had to agree. `84778f0597` "diff the lockfile against --base so VET001/VET003 run" made the other checks work from the lockfile change.

**Caught by.** [VET001](../reference/rules/VET001.md), [VET002](../reference/rules/VET002.md), [VET003](../reference/rules/VET003.md), [VET004](../reference/rules/VET004.md), [VET005](../reference/rules/VET005.md), [VET006](../reference/rules/VET006.md), [VET007](../reference/rules/VET007.md), [VET008](../reference/rules/VET008.md). Commands: `grimble vet`, `grimble vet-refresh`.

</details>

## CI and containers: the build pipeline as an attack surface

<details>
<summary><strong>Unpinned and unreviewed pipeline code</strong>: actions and tools that can change under you (CI001, CI015, CI017, DK002, DK003)</summary>

**What it catches.** A workflow step that refers to a moving ref instead of a fixed commit, an action that has drifted from the version a comment claims, and container base images with no tag, the `latest` tag, or no digest.

**Why it matters.** A pin is the only thing that makes "what ran last week" equal "what runs today". Without it, a change in someone else's repository changes your build with no diff in yours.

**Real story (public).** CISA's alert on CVE-2025-30066 describes a supply-chain compromise of the third-party GitHub Action `tj-actions/changed-files`: the compromise "allows for information disclosure of secrets including, but not limited to, valid access keys", and CISA names GitHub personal access tokens, npm tokens and private RSA keys. It lists all versions between 2025-03-12 00:00 UTC and 2025-03-15 12:00 UTC as affected and tells users to rotate identified secrets. Source: [CISA alert, 18 March 2025](https://www.cisa.gov/news-events/alerts/2025/03/18/supply-chain-compromise-third-party-github-action-cve-2025-30066) (fetched). The alert's own text does not discuss pinning; the point for this card is only that workflows pulling an action by a moving ref were exposed during that window.

**Real story (this repository).** `0ba7cd7c75` "close the audit-18 CI016, CI006, CI008 and DUP001 gaps; unreadable and unparsable inputs are Unresolved" (2026-11-30) closed gaps found by a review of the pipeline rules themselves, and moved the unreadable-file case to an honest Unresolved verdict instead of silence.

**Caught by.** [CI001](../reference/rules/CI001.md), [CI015](../reference/rules/CI015.md), [CI017](../reference/rules/CI017.md), [DK002](../reference/rules/DK002.md), [DK003](../reference/rules/DK003.md). Command: `grimble check`.

</details>

<details>
<summary><strong>Untrusted input in workflows</strong>: pull-request code with secrets, shell injection through event fields (CI006, CI007, CI010, CI011, CI016)</summary>

**What it catches.** A `pull_request_target` workflow that checks out the pull request head, `${{ github.event.* }}` pasted into a `run` script, checkouts that leave credentials on disk, and trust decisions read from a ref the author controls.

**Why it matters.** These workflows run with the repository's secrets and a write token. Anyone who can open a pull request or an issue can then try to run their text or their code there.

**Real story (public).** GitHub Security Lab's guidance on "pwn requests" says that combining `pull_request_target` with an explicit checkout of the pull request head is "a dangerous practice that may lead to repository compromise", because such workflows have access to the target repository's secrets and write permission, and the untrusted code runs during `npm install` or `npm build`. A companion article explains that `${{ }}` expressions in `run` steps are substituted before the shell runs, so a branch name like `zzz";echo${IFS}"hello";#` is valid git syntax and becomes shell text. Sources: [Preventing pwn requests](https://securitylab.github.com/resources/github-actions-preventing-pwn-requests/) and [Untrusted input](https://securitylab.github.com/resources/github-actions-untrusted-input/) (both fetched).

**Real story (this repository).** `a1976e9448` "add CI001, CI006, CI007 and CI010 native fallbacks" and `cbac71704a` "docs(rules): state CI007, CI010, PM010, PM012, PM033 and SYS008 as Errors" (a documentation commit that settled the stated severity of CI007).

**Caught by.** [CI006](../reference/rules/CI006.md), [CI007](../reference/rules/CI007.md), [CI010](../reference/rules/CI010.md), [CI011](../reference/rules/CI011.md), [CI016](../reference/rules/CI016.md), [CI013](../reference/rules/CI013.md) (secrets inherit). Command: `grimble check`.

</details>

<details>
<summary><strong>Token permissions, concurrency and publishing</strong>: over-wide tokens, jobs that never end, releases from untagged builds (CI002 to CI005, CI008, CI009, CI012, CI014)</summary>

**What it catches.** Workflows with no `permissions` block or `write-all`, no concurrency group, no timeout, publish steps that run on untagged refs or hold a long-lived token, inconsistent settings between workflows, and files that do not parse as workflows at all.

**Why it matters.** A default token is more powerful than a job needs. A missing timeout or concurrency group costs money and lets stale runs overwrite newer ones.

**Real story.** No public story verified for this card; omitted rather than guessed. For this repository, `0ba7cd7c75` (above) closed audit gaps in CI008.

**Caught by.** [CI002](../reference/rules/CI002.md), [CI003](../reference/rules/CI003.md), [CI004](../reference/rules/CI004.md), [CI005](../reference/rules/CI005.md), [CI008](../reference/rules/CI008.md), [CI009](../reference/rules/CI009.md), [CI012](../reference/rules/CI012.md), [CI014](../reference/rules/CI014.md).

</details>

<details>
<summary><strong>Container images</strong>: root user, piping a download into a shell (DK001, DK004)</summary>

**What it catches.** A final image stage that runs as root, and `curl ... | sh` style installs.

**Why it matters.** A script piped straight into a shell is code you never saw, running with the build's permissions. A final stage running as root means a flaw in the app is a flaw in the host's trust boundary.

**Real story (public).** Codecov's security update says its Bash Uploader script, which customers ran in their CI, was altered without authorization from 31 January 2021. The one change was a `curl` command sending git remote information and the output of `env` to a third-party server, so credentials, tokens or keys available to the CI runner were exposed. A customer noticed a checksum mismatch on 1 April 2021 and Codecov remediated that day. Source: [Codecov security update](https://about.codecov.io/security-update/) (fetched).

**Real story (this repository).** `3da90d7c5d` (2026-12-03) is titled "...and the DK004 pipe-host allow-list reads the real host after any userinfo". Its changelog entry says the allow-list now reads the real host after any `user:password@` prefix. For example, in `https://trusted.example@evil.example/install.sh` the host is `evil.example`, not `trusted.example` (this URL is an illustration, not taken from the commit). The same commit made `include!`, type-alias and re-export fan-out end as unproven instead of growing without bound.

**Caught by.** [DK001](../reference/rules/DK001.md), [DK004](../reference/rules/DK004.md).

</details>

## Secrets and information flow

<details>
<summary><strong>Secrets reaching sinks, and claims about flows</strong>: secret env vars into logs or HTTP, flows above a node's clearance (CLAIM001, CLAIM003 to CLAIM005, FLOW001 to FLOW003)</summary>

**What it catches.** A secret-class environment variable that reaches a print, log or HTTP sink with no declassify step, a data flow whose label exceeds the destination's clearance, a flow into a more trusted node with no endorsement, a flow from a foreign node with no rate, and written claims such as "node X never uses atom Y" that the code refutes.

**Why it matters.** Leaks rarely look like attacks; they look like a debug line or a helpful upload. A claim in the model is a promise the checker re-tests on every run.

**Real story (public).** The Codecov incident above is exactly this shape: the altered script sent the full `env` output of CI runners to an external server. Source: [Codecov security update](https://about.codecov.io/security-update/) (fetched).

**Real story (this repository).** In CAP001, an ungranted `env.read` of a secret-class name (a name containing TOKEN, SECRET, KEY and similar) in a node below `trusted` is always an Error and cannot be demoted by severity settings, as the generated [CAP001](../reference/rules/CAP001.md) page states.

**Caught by.** [CLAIM001](../reference/rules/CLAIM001.md), [CLAIM003](../reference/rules/CLAIM003.md), [CLAIM004](../reference/rules/CLAIM004.md), [CLAIM005](../reference/rules/CLAIM005.md), [FLOW001](../reference/rules/FLOW001.md), [FLOW002](../reference/rules/FLOW002.md), [FLOW003](../reference/rules/FLOW003.md).

</details>

## Errors, time and resources

<details>
<summary><strong>Swallowed and unwrapped errors</strong>: empty handlers, dropped results, catch-all handlers (ERR001 to ERR003, AMB007)</summary>

**What it catches.** An error handler with an empty body, a fallible call whose result is bound to `_`, a catch-all that neither rethrows nor logs, and a mapped domain error turned into a panic.

**Why it matters.** Two opposite habits break systems: hiding errors until nothing explains a failure, and turning an unexpected input into a crash with no policy about what should happen.

**Real story (public).** Cloudflare's post-incident write-up for 18 November 2025 reports the proxy log line "thread fl2_worker_thread panicked: called Result::unwrap() on an Err value". A bad feature file exceeded a preallocated limit of 200 Bot Management features, the proxy crashed and HTTP 5xx errors followed. The post says network failures began at 11:20 UTC and that by 17:06 all systems were functioning normally. Source: [Cloudflare, 18 November 2025 outage](https://blog.cloudflare.com/18-november-2025-outage/) (fetched). The relevant point is that an input-dependent error was handled by an unconditional panic rather than a stated policy.

**Real story (this repository).** `f729a605ad` "clear ERR001, COH001, PATH001 and CAP001 findings" and `68235d809b` "replace wall-clock waits and add assertions in tests" are two of the burn-downs in which this repository's own code was brought under these rules.

**Caught by.** [ERR001](../reference/rules/ERR001.md), [ERR002](../reference/rules/ERR002.md), [ERR003](../reference/rules/ERR003.md), [AMB007](../reference/rules/AMB007.md).

</details>

<details>
<summary><strong>Ambient failure policy</strong>: retries that multiply, unbounded restarts, no stated policy (AMB001, AMB003 to AMB005, AMB008, AMB009)</summary>

**What it catches.** A system with no declared policy for failures, a `retry` or `restart` with no `max` or no `else` tail, a step retried both by the arm and by the `on_fault` policy so attempts multiply, an ambient catch-all used as an error source, an `on_fault` policy with no test that verifies it, and a `restart` policy over an impl with state and no flow to a store.

**Why it matters.** Retrying is a decision with a cost. Written down once, it can be checked everywhere; scattered, it multiplies.

**Real story.** No public postmortem was verified for this card; omitted. For this repository, `2530b4aa5a` (2026-12-03) is titled "include and retry-else chains are depth-bounded", a bound added to the checker's own walk of such chains.

**Caught by.** [AMB001](../reference/rules/AMB001.md), [AMB003](../reference/rules/AMB003.md), [AMB004](../reference/rules/AMB004.md), [AMB005](../reference/rules/AMB005.md), [AMB008](../reference/rules/AMB008.md), [AMB009](../reference/rules/AMB009.md).

</details>

<details>
<summary><strong>Clock and time handling</strong>: local or naive clock reads, mixed naive and aware datetimes (TIME001, TIME002)</summary>

**What it catches.** A current-time read in the local zone or without a zone whose value is stored or sent, and a naive and a timezone-aware datetime compared or subtracted.

**Why it matters.** A clock is an input that can go backwards, skip, or differ between machines. Code that stores or subtracts raw readings inherits all of that.

**Real story (public).** Cloudflare's write-up of the leap second at the end of 2016 says its DNS resolver code measured response time as the difference of two `time.Now()` readings and assumed time only moves forward. During the leap second the clock moved backward, some values went negative, and a weighted selection call (`rand.Int63n()`) panicked. Impact ran from 00:00 to 06:45 UTC on 1 January 2017, with about 0.2% of DNS queries affected at peak. Source: [How and why the leap second affected Cloudflare DNS](https://blog.cloudflare.com/how-and-why-the-leap-second-affected-cloudflare-dns/) (fetched).

**Real story (this repository).** `21ab73638d` (2026-12-06) is titled "resolve TypeScript fetch/URL hosts and detect Date.now clock reads", extending clock detection to another language.

**Caught by.** [TIME001](../reference/rules/TIME001.md), [TIME002](../reference/rules/TIME002.md).

</details>

<details>
<summary><strong>Resources and unvalidated boundaries</strong>: acquire without release, unchecked casts (PAIR001, RES001, TYPING004)</summary>

**What it catches.** A timer, listener, subscription or resource acquired with no release on the teardown path, and network or file data cast to a declared type without validation.

**Why it matters.** Leaks are slow failures that tests rarely catch; unvalidated casts move a data error away from the place that can explain it.

**Real story.** No public incident and no clearly matching commit were verified for this card; omitted.

**Caught by.** [PAIR001](../reference/rules/PAIR001.md), [RES001](../reference/rules/RES001.md), [TYPING004](../reference/rules/TYPING004.md).

</details>

## Architecture: layering, size and duplication

<details>
<summary><strong>Dead code</strong>: private units nothing references (DEAD001)</summary>

**What it catches.** A private function or method that nothing references.

**Why it matters.** Code that is never called is still read, compiled, ported and, as the story shows, sometimes revived by accident.

**Real story (public).** The SEC's announcement of its settlement with Knight Capital says a 2005 code change in an automated equity router left a function in place even though "this function was not meant to be used". In late July 2012 new code was incorrectly deployed to the router, which triggered the defective function. In the first 45 minutes after the open on 1 August 2012 the router sent more than 4 million orders while trying to fill 212 customer orders, Knight lost more than $460 million, and it agreed to pay a $12 million penalty. Source: [SEC press release 2013-222](https://www.sec.gov/newsroom/press-releases/2013-222) (fetched). DEAD001 reports the unreferenced code; it would not by itself have caught the reuse of an old flag, but it keeps the dead part from piling up.

**Real story (this repository).** Several fixes are about the opposite problem, calling live code dead: `7aaddf20b5` "call EvidenceView::line by path so DEAD001 sees a certain edge" and `6b055ae275` "count a sole function-value reference as reaching DEAD001 units" (both 2026-11-16), and `7d0205c02b` (2026-11-13), whose body says a May name-only edge from a call site with a single candidate now counts as reached.

**Caught by.** [DEAD001](../reference/rules/DEAD001.md), and [VIS001](../reference/rules/VIS001.md) for `pub` functions no other package uses.

</details>

<details>
<summary><strong>Import cycles and layering</strong>: crates or files that import each other (CYCLE001, VIS001)</summary>

**What it catches.** Crates, or files outside any crate, that import each other, and public items nothing outside uses.

**Why it matters.** A cycle means two parts cannot be built, tested, replaced or reasoned about alone.

**Real story (public).** None verified for this card; omitted.

**Real story (this repository).** `375c2c0bf8` "ignore the root node in May-only CYCLE001 cycles" (2026-11-13). Its body: the unnamed root node joined about 70 crates through May edges into one repository-wide component that could not be waived, so May edges touching it are now skipped, with Must-edge cycles unchanged. `0a1d07ee94` (2026-12-02) made CYCLE001 ignore dev-dependency edges from test code.

**Caught by.** [CYCLE001](../reference/rules/CYCLE001.md), [VIS001](../reference/rules/VIS001.md).

</details>

<details>
<summary><strong>Duplicated code</strong>: exact and renamed copies (DUP001 to DUP005)</summary>

**What it catches.** A block copied three or more times, exactly or with renamed identifiers, plus the clone index and structural scan that back those findings.

**Why it matters.** A bug fixed in one copy lives on in the others. Copies also drift apart until nobody knows which one is right.

**Real story (this repository).** A stopgap that did not survive its own guard:

- `76d152a6a2` "DUP001 runs on this repo; dup_min_tokens 300, with a guard test on the work budget" (2026-12-07). It added the test `the_shipped_dup_min_tokens_leaves_dup001_under_its_work_budget`, which fails when the setting would cost over 80% of the work limit, because past the limit the pass reports itself unresolved and examines nothing.
- `aef05bf99f` "chore(grimble): dup_min_tokens 700 until the 31 clones are folded". Raising the block size looked like a way to hide the 31 clones found at 300.
- `ec3d8d168c` "dup_min_tokens back to 300; a larger size costs more work and 700 exceeds the limit". The setting's own comment in `grimble.toml` gives the numbers: at 2500 the repository cost 2.1e9 steps and DUP001 never ran, at 300 it costs 7.2e8, and 700 would cost 1.35e9, over the 1e9 limit. The clones are folded, not hidden.

The lesson is that a quiet setting and a passing rule are different things: the guard test makes "the rule did not run" a failure instead of a clean result.

**Real story (public).** None verified for this card; omitted.

**Caught by.** [DUP001](../reference/rules/DUP001.md), [DUP002](../reference/rules/DUP002.md), [DUP003](../reference/rules/DUP003.md), [DUP004](../reference/rules/DUP004.md), [DUP005](../reference/rules/DUP005.md).

</details>

<details>
<summary><strong>Cohesion and size</strong>: units that do several jobs, mixed abstraction levels, oversized units (COH001 to COH004, LARGE001)</summary>

**What it catches.** A unit that does two or more independent jobs, branches on data and performs effects inside the branches, calls across abstraction layers that are too far apart, mixes disjoint vocabularies, or is simply longer than the configured limit.

**Why it matters.** A unit with several jobs cannot be tested, replaced or reviewed one job at a time, so changes to one job break another.

**Real story (public).** None verified for this card; omitted.

**Real story (this repository).** `7d0205c02b` "cut COH002/COH004/DEAD001 noise without disabling rules" (2026-11-13): reviewed non-effect callees are listed as trivial in `[coh]` and the vocabulary check gained a minimum cluster size and a stop list, instead of switching the rules off. `3aef209628` lists "COH001 splits" among the fixes for findings that CI found only on Linux.

**Caught by.** [COH001](../reference/rules/COH001.md), [COH002](../reference/rules/COH002.md), [COH003](../reference/rules/COH003.md), [COH004](../reference/rules/COH004.md), [LARGE001](../reference/rules/LARGE001.md).

</details>

## The design model: requirements, plans and the code that realizes them

<details>
<summary><strong>Requirements and plans without realization</strong>: goals nobody builds, designs nobody asked for, unverified steps (VMOD001, VMOD002, PLAN001 to PLAN044)</summary>

**What it catches.** A requirement no design artifact satisfies, a design artifact that satisfies no requirement, a goal leaf realized by no scenario, a step with no implementation, a scenario with no evidence, unreachable pages and unmapped errors.

**Why it matters.** Planning documents rot when nothing ties them to what was built. These checks make "we planned it" and "we built it" the same statement.

**Real story (public).** The US Government Accountability Office reviewed the Healthcare.gov build in report GAO-14-694. Its highlights say the agency undertook the work "without effective planning or oversight practices", issued task orders when "key technical requirements were unknown", and "launched Healthcare.gov without verification that it met performance requirements". Obligations for the federally facilitated marketplace work rose from $56 million to more than $209 million between September 2011 and February 2014. Source: [GAO-14-694](https://www.gao.gov/products/gao-14-694) (fetched).

**Real story (this repository).** `654d74c351` "fix planning example and note spec drifts" and `2530b4aa5a` (which fixed SYS006 docs to "match the severity the code has") are small instances of the same failure the model checks for: a design text and the code saying different things.

**Caught by.** [VMOD001](../reference/rules/VMOD001.md), [VMOD002](../reference/rules/VMOD002.md), [PLAN001](../reference/rules/PLAN001.md), [PLAN002](../reference/rules/PLAN002.md), [PLAN003](../reference/rules/PLAN003.md), [PLAN004](../reference/rules/PLAN004.md), [PLAN005](../reference/rules/PLAN005.md), [PLAN006](../reference/rules/PLAN006.md), [PLAN007](../reference/rules/PLAN007.md), [PLAN008](../reference/rules/PLAN008.md), [PLAN014](../reference/rules/PLAN014.md), [PLAN041](../reference/rules/PLAN041.md). Commands: `grimble show`, `grimble trace`, `grimble graph`.

</details>

<details>
<summary><strong>Ownership and contract skew</strong>: unowned code, two owners, flows whose two ends disagree, changes since acknowledgement (SYS001 to SYS016)</summary>

**What it catches.** Files nobody owns, two nodes owning one identity, bindings that contradict each other, flows with no code on one end, the two ends of an acknowledged flow disagreeing on their contract, and a flow or symbol that changed after a human acknowledged it.

**Why it matters.** Interfaces fail at the seams between teams or modules, and each side thinks the other changed.

**Real story (public).** NASA's page on Mars Climate Orbiter attributes the loss to "a navigation error caused by a failure to translate English units to metric": ground software used imperial units while the onboard software used metric. Last contact was 23 September 1999. Source: [NASA, Mars Climate Orbiter](https://science.nasa.gov/mission/mars-climate-orbiter/) (fetched). That is a contract mismatch across a boundary, the case SYS006 reports when the two ends of a flow disagree on the Contract facet.

**Real story (this repository).** `9d9bd40b9c` "read source as git stores it so a CRLF checkout caches LF symbol spans, which keeps a frob:accept on one function from suppressing the wrong findings" (2026-11-27). Its body: on a CRLF worktree the cached spans were one byte per line too far, so an accept bound to a function covered the wrong range and findings near the start of that function escaped it while the reported line stayed correct. A relative of the same family is `b61ae5cec4` (2026-11-29): on a CRLF checkout a finding on line 51 reported line 41.

**Caught by.** [SYS001](../reference/rules/SYS001.md), [SYS002](../reference/rules/SYS002.md), [SYS003](../reference/rules/SYS003.md), [SYS004](../reference/rules/SYS004.md), [SYS005](../reference/rules/SYS005.md), [SYS006](../reference/rules/SYS006.md), [SYS007](../reference/rules/SYS007.md), [SYS008](../reference/rules/SYS008.md), [SYS009](../reference/rules/SYS009.md), [SYS010](../reference/rules/SYS010.md), [SYS011](../reference/rules/SYS011.md), [SYS012](../reference/rules/SYS012.md), [SYS013](../reference/rules/SYS013.md), [SYS015](../reference/rules/SYS015.md), [SYS016](../reference/rules/SYS016.md). Commands: `grimble ack`, `grimble why`, `grimble graph`.

</details>

<details>
<summary><strong>The model language itself</strong>: syntax, includes, shadowing, unreachable arms, expiring exceptions (MDL000 to MDL034, `grimble fmt`, `grimble compile`)</summary>

**What it catches.** Syntax errors, duplicate or unresolved entities, include cycles, unknown packs and atoms, non-exhaustive or unreachable match arms, retries without bounds, exceptions without owner and expiry, and files that are not part of any model.

**Why it matters.** A model that is quietly wrong is worse than none. These checks keep the language strict enough to trust.

**Real story (this repository).** `8b59aca129` "keep CRLF in fmt, byte-identical cold and warm check, real GRL and parse error positions, BOM, quieter Windows output" (2026-12-06). Its body: `grimble fmt --check` failed on line endings alone, and the findings cache kept no unresolved reason or required mark, so a warm check printed SYS013 as fidelity where a cold one printed `unresolved-edge`. A cache that changes the verdict is a drift between a derived file and its source.

**Real story (public).** None verified for this card; omitted.

**Caught by.** The [MDL](../reference/rules/MDL000.md) rules ([MDL001](../reference/rules/MDL001.md), [MDL013](../reference/rules/MDL013.md), [MDL022](../reference/rules/MDL022.md), [MDL025](../reference/rules/MDL025.md), [MDL027](../reference/rules/MDL027.md) are typical). Commands: `grimble fmt --check`, `grimble compile`, `grimble doctor`.

</details>

<details>
<summary><strong>Packs and their lock</strong>: rule packs that drift from the reviewed version (PACK001 to PACK008)</summary>

**What it catches.** An enabled pack that differs from its lock entry, a pack naming an atom or inference rule that does not exist, a detector that is unavailable, duplicate or malformed pack files.

**Why it matters.** Packs define what counts as an effect. If a pack is edited without review, every verdict that depends on it changes without a diff in the code being checked.

**Real story (this repository).** `4f7f2a30b4` "lock the core-effects pack version in grimble.packs.lock" (2026-10-30), body: "Editing the pack without a version bump is a lock drift finding." `08ad409b9a` (2026-11-09) then found that "the PACK pass compared nothing with the lock", so drift was proven only inside one library function; it now reads the lock during `grimble check`. A guard that exists but is not wired to the gate guards nothing.

**Real story (public).** None verified for this card; omitted.

**Caught by.** [PACK001](../reference/rules/PACK001.md) to [PACK008](../reference/rules/PACK008.md). Command: `grimble config`.

</details>

## Paths, output and tests

<details>
<summary><strong>Host paths and direct output</strong>: absolute paths, string separators, print outside the logging layer (PATH001 to PATH003, LOG001, LOG002)</summary>

**What it catches.** Absolute host paths in code, paths joined by hand with a separator, paths placed in command lines, direct prints outside the logging layer, and programs that emit output with no logging crate.

**Why it matters.** Code that builds paths from strings works on one machine and fails on another, and ad hoc prints bypass redaction and levels.

**Real story (this repository).** `90ec95905f` "PATH001 skips path-as-data strings, add Options::with_allowed" and `e576cd1210` "wire [path] allowed into PATH001 options" (2026-11-15) are one rule being taught the difference between a host path and a string that merely looks like one. `f6a81ae014` (2026-11-21) fixed a test binding comment so that PATH001 accepts stayed attached.

**Real story (public).** None verified for this card; omitted.

**Caught by.** [PATH001](../reference/rules/PATH001.md), [PATH002](../reference/rules/PATH002.md), [PATH003](../reference/rules/PATH003.md), [LOG001](../reference/rules/LOG001.md), [LOG002](../reference/rules/LOG002.md).

</details>

<details>
<summary><strong>Test quality</strong>: tests that assert nothing, depend on the clock, or branch (TESTQ001 to TESTQ003)</summary>

**What it catches.** A test with no assertion, a test body containing a sleep, a wall-clock read or an unseeded random source, and (opt in) control flow inside a test.

**Why it matters.** A test that cannot fail is not a test, and a test that depends on the clock fails at random and gets ignored.

**Real story (this repository).** `68235d809b` "replace wall-clock waits and add assertions in tests" (2026-11-12). Its body: give assertion-less tests real assertions (TESTQ001) and remove sleeps and `Instant` timing checks (TESTQ002) by injecting clocks or pauses, polling for markers, or dropping the timing claim. `241ffea54a` "waive TESTQ002 on the lock-busy retry sleep" (2026-11-13) is the honest remainder: one sleep that is the thing being tested, waived by name instead of hidden.

**Real story (public).** None verified for this card; omitted.

**Caught by.** [TESTQ001](../reference/rules/TESTQ001.md), [TESTQ002](../reference/rules/TESTQ002.md), [TESTQ003](../reference/rules/TESTQ003.md).

</details>

<details>
<summary><strong>Unity projects</strong>: per-frame lookups, physics outside the fixed step (UNITY201, UNITY202, UNITY301, UNITY302)</summary>

**What it catches.** Component lookups or allocations in code that runs every frame, the legacy Input class under the Input System, and Rigidbody forces applied from `Update` instead of `FixedUpdate`.

**Why it matters.** These are bugs that look fine in the editor and show up as stutter or inconsistent physics on a slower machine.

**Real story (this repository).** `7539980099` (2026-12-03) includes "judge each physics receiver once" in its subject, a change to how UNITY302 treats a receiver.

**Real story (public).** None verified for this card; omitted.

**Caught by.** [UNITY201](../reference/rules/UNITY201.md), [UNITY202](../reference/rules/UNITY202.md), [UNITY301](../reference/rules/UNITY301.md), [UNITY302](../reference/rules/UNITY302.md).

</details>

## What these cards leave out

Stories are only included when a source was fetched and read, or a commit was checked with `git show`. Cards marked "None verified" have no public story in this page. Rule families listed in the generated catalogue but not grouped above (for example the `frob`-owned PM, TICK and PLAN families) belong to the frob product, not grimble.
