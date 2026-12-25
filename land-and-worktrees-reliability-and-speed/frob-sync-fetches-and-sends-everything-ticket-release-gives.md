+++
id = "01MAPT9GNT5H0525EZ2VXG6BM5"
title = "`frob sync` fetches and sends everything; `ticket release` gives a ticket back"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-25T14:39:45Z"
updated = "2026-12-25T14:40:53Z"
idempotency_key = "open-2026-12-F10"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-worktree/**", "crates/frob-ledger/**", "crates/frob-land/**", "crates/frob/src/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8YYSBKG4C82DPSVKN680"

[[links]]
kind = "blocked-by"
target = "01MAPT8ZJ3HYWNXBJJGC27RA6M"

[[links]]
kind = "blocked-by"
target = "01MAPT905878VPJXAJ6A4ARQGS"

[[links]]
kind = "blocked-by"
target = "01MAPT9662FNWWQSKVB2GE981V"

[[links]]
kind = "blocked-by"
target = "01MAPT9G15AHEPK3ZAX1PJ77XK"

[[acceptance]]
text = "It pushes a try only when the newest claim there is this worktree's, the local branch has a commit of its own and the ticket has not landed; it first puts the new commits on top of what the run has put there (a commit of the run that the rebase makes empty is dropped), and pushes with a lease on the tip it has just read"
bound = false

[[acceptance]]
text = "Nobody types `git push --force`: the printed recipe of FL2 uses `frob work` and `frob sync`"
bound = false

[[acceptance]]
text = "`ticket release K` puts `Frob-Claim: none` on top and then writes `todo`; if the second step is missing, any `sync` writes it. The next one builds on what is there, and the output says what is left of worktree and branch (JK7VMHS). After the landing there is nothing to give back; with a green try the answer is `waits to land: frob land K`, and `--reason` gives it back all the same"
bound = false

[[acceptance]]
text = "A claim without a push for longer than `[claims] idle_days` (3; `agent_idle_hours`, 4, for an agent) is a line in `frob next`; the clock stands still while a green try waits, at most 14 days"
bound = false

[[acceptance]]
text = "A ticket may start on the green try of another one; if that changes, the `git rebase --onto` line is printed"
bound = false

[[acceptance]]
text = "The lander leaves out a try that holds commits of a ticket which is neither landed nor earlier in the batch; in `[land] shared_files` both blocks stay, in batch order"
bound = false

[[acceptance]]
text = "A revert on `dev-next` opens the ticket again in the next `sync`, with the reverting commit as reason"
bound = false

[[acceptance]]
text = "`frob sync --fetch-only` sends nothing. The hooks after a checkout and a merge call `frob sync --fetch-only --background`: it returns at once with 0, writes only the ledger and the cache, and does nothing in CI, during a rebase or while the last fetch is fresh. What went wrong stands in `doctor` and in the next `status`. The hook after a commit looks for `try/*`. `pull` and `push` stand in `guesses`"
bound = false

[[acceptance]]
text = "After each fetch `sync` runs `ticket doctor` and prints one line"
bound = false

[[acceptance]]
text = "The block of frob in an existing hook is written anew between its marks, and hooks of others stay"
bound = false

[[acceptance]]
text = "`try/<HANDLE>.2` is sent like any other try"
bound = false

[[acceptance]]
text = "A computer that slept while somebody took the ticket is told who has it since when, with two lines: give up, or `--without-claim`"
bound = false
+++

Tickets, claims, results and the own try go through one command. It pushes a try with a lease on the tip it has just read. Commands `remote`, `coord` and `claim` go; `lease list` goes with F28 (~G6NPQ56).

Words: sync, ticket release, idle.

Takes away: `frob claim notices`, `frob coord status`, `frob remote refresh`, `frob remote status`, `frob ticket requeue`, `[sync] publish_claims, push_wip`, `[sync] stale_error_secs`.

Decided in FL16, FL23 (docs/design/shared/open-points-2026-12/04-frob.md#fl16, #fl23). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F10.

no-story: the story behind it is the decision page; this ticket builds one part of it.
