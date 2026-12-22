# Landing one ticket or a batch: `frob land` and `frob train`

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user

Facts here come from reading the land and train code (`crates/frob-land/src/train*.rs`, `candidate.rs`, `lock.rs`). Anything not read from the code is listed under "Not verified".

## Two ways to land

- `frob land` lands one ticket. It takes the land lock first, then merges the base into the ticket branch and runs the check stages, so the lock is held for the whole check (scoped run, head run, base findings). Another land waits for it.
- `frob land --train` (and `--enqueue-only`) puts the ticket on the merge train queue. Whoever holds the land lock drives the train: it takes the oldest queued tickets up to the adaptive batch size, builds one candidate by merging them sequentially, checks the candidate, and closes the landable subset in one round. A lone ticket is a batch of one.

## When the train batches and when it lands serially

The train batches only when `[land] train` is on (the default). `[land] train = false`, or `--dry-run`, makes `frob land --train` fall back to the plain single-ticket land.

Inside a round the driver:

- takes at most the current batch size, which starts from the last round and is clamped to `[1, train_max]` (`train_max` defaults to 8); it grows after a green round and halves after a red one;
- skips a queued ticket whose lease scope overlaps a ticket already chosen for the round (the same scope-overlap test the lease store uses), so overlapping tickets land in later rounds, one after another;
- skips a member whose branch does not merge cleanly into the candidate (it is evicted with git's output);
- finds the landable subset by bisection when the candidate is red; the culprit keeps its lease and worktree and is told to fix and enqueue again.

So tickets with disjoint scopes that are queued together land in one round; overlapping or conflicting tickets are serialised or evicted.

## Seeing what a land is doing

`frob train status` (and the lock summary it prints) names the holder, its stage, how long it has held the lock and how long ago the stage last changed, and the tool process it is running right now (for example `grimble graph show (pid 4242, started 95s ago)`). "Last stage change" is not "idle": a long `grimble graph show` or `cargo test` runs inside one stage. The holder records its tools in the lock sidecar within about five seconds of their start.

A land or train caller blocked on the lock prints a progress line to stderr (never into `--json` output) every 30 seconds: how long it has waited, who holds the lock, the stage and the running tool. The same description is used in `E-LAND-LOCKED`.

When `grimble graph show --json` is killed at its bound during a land, the land's warnings carry a line naming the tool, the bound in seconds and the key that raises it (`[check] sibling_timeout_secs`), and say that PM037 and PM038 were skipped. The merge train does not report this line yet.

The gc jail no longer warns when it declines a path outside its roots (another drive, the land checkout); the decision still shows in the gc report.

## Duplicate lands

A second `frob land` for a ticket whose land is already waiting for the lock or running refuses with `E-LAND-ALREADY-WAITING`. The message names the holder's pid and start time. Wait for that process; do not retry. A registration whose process is gone is treated as stale and replaced.

## Refusals do not wait on the lock

`frob land` (and `frob land --train`'s enqueue) checks the ticket-local preconditions before it takes the land lock: the lease and worktree (`E-LAND-NOT-LEASED`, `E-LAND-WRONG-WORKTREE`), cleanliness (`E-LAND-DIRTY`), the evidence and done guards, dangling `frob:ticket` citations and the base-CI gate. `E-LAND-ALREADY-WAITING` is raised when the land registers, still before the lock. The merge, the check stages and so every `E-LAND-CHECK-RED` verdict run under the lock, because they judge the tree merged with the base tip; they are not run early, so none of them is skipped or repeated.

A land that fails for a reason other than a busy lock used to queue on the lock once to see whether a racing land had closed the ticket meanwhile, so a plain refusal could arrive only after a long wait behind an unrelated land. It now queues only when the holder is a land naming the same ticket, the train driver, or has no readable holder record; behind any other holder it reports the refusal at once.

## Composition with `--override-base-ci`

The override is recorded per queue entry at enqueue (`--override-base-ci --reason`), and the driver lands that member with the options it was enqueued with, not its own. When the member is closed, the reason is recorded once as a decision comment on the ticket. The override applies to that ticket only; it does not relax the gate for the other members of the batch.

## Composition with ticket leases

Enqueueing runs the ordinary land preconditions, including that the ticket is leased by the caller. A queued ticket's lease is flagged queued, which takes it out of the WIP count. The driver renews each member's lease for the round; if a lease is gone and cannot be renewed the member is evicted with "run `frob work` and enqueue again". Landed members have their lease released; red or evicted members keep it.

## Base findings reuse

The base findings of the ratchet are cached per base commit, engine version and check-config digest for 15 minutes (`<git common dir>/frob/land-findings`), on top of the older per-code-tree cache. A land on an unchanged base skips the base checkout and the base check. Any mismatch, damaged file or age past 15 minutes recomputes. The head result of the previous land is not reused as the new base: the head run skips the tool stages and the merged base carries ledger changes the head never saw, so the inputs are not provably the same.

## Not verified

- Wall-clock gain of the base findings cache on a real repository; it was tested only on the cache-hit and miss rules.
- Behaviour of `E-LAND-ALREADY-WAITING` across machines sharing a repository over a network file system; the registration is a file under the git common directory and the check is a local process-liveness probe.
