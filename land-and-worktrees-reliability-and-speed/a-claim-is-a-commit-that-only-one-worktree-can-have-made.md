+++
id = "01MAPT905878VPJXAJ6A4ARQGS"
title = "A claim is a commit that only one worktree can have made"
type = "story"
category = "todo"
priority = "high"
points = 8
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-25T14:39:28Z"
updated = "2026-12-25T14:39:28Z"
idempotency_key = "open-2026-12-F09"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-worktree/**", "crates/frob-lease/**", "crates/frob-ledger/src/claim_*.rs", "crates/frob/src/lease_cmd.rs", "crates/frob/src/ticket/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8QMJP4GTRJD6FC7ER33C"

[[acceptance]]
text = "Of 20 clones that claim at once exactly one has the ticket and 19 get `E-CLAIM-LOST` with the holder and the last push"
bound = false

[[acceptance]]
text = "Mine means: the newest `Frob-Claim` on GitHub is the digest of the number that `frob work` wrote into this worktree's own git folder; the number itself is pushed nowhere, `ticket show` prints it only in the worktree that holds the ticket, and names and computers are never compared"
bound = false

[[acceptance]]
text = "`--steal --reason TEXT` takes the branch over with everything on it, and the old holder's next push is refused; while the claim is younger than its idle time it is `E-CLAIM-NOT-IDLE`, no message offers it, and only the number of the claim gets past"
bound = false

[[acceptance]]
text = "`--here` puts the claim on top of commits that are there; `--from release/X.Y` starts from that branch"
bound = false

[[acceptance]]
text = 'Without a connection `frob work` goes on, says "not claimed yet", and claims with the first push'
bound = false

[[acceptance]]
text = "No file is locked: a ticket with files in common is at the end of `--next` and is never refused by name"
bound = false

[[acceptance]]
text = "`ticket/`, `claim/` and `parked/` branches, file leases, `work --wait`, `work --reclaim` and the lease events are gone; two tickets in one checkout are `E-WORKTREE-TAKEN`"
bound = false

[[acceptance]]
text = "The push of a claim has a time limit of its own, not the 2.5 seconds of the question whether GitHub is there; one that takes 10 seconds still counts"
bound = false

[[acceptance]]
text = "`frob work K --without-claim --reason TEXT` starts beside somebody else's claim, also without a connection. The first commit says `Frob-Without-Claim: <digest of that claim>`, the try is `try/<HANDLE>.2`, `ticket show` tells the holder, and the landing prints whose claim it was. No setting switches it on, `--next` never does it, and only the message to a computer that slept while somebody took the ticket offers it"
bound = false

[[acceptance]]
text = "How long a claim has been idle is measured from the moment this clone first saw its tip, never from a date that another computer wrote"
bound = false

[[acceptance]]
text = "It changes what the ledger stores: the number of FL17 goes up in this change, and the conversion comes with it"
bound = false

[[acceptance]]
text = "The commit of a claim says `[skip ci]`, and `frob next` names a workflow that runs on every pushed branch, with the line that leaves out `try/**`"
bound = false

[[acceptance]]
text = "Where nobody is meant to push (no remote, an address for pushes that is switched off, or an empty `[sync] remote` in the clone's `local.toml`) the claim is a local branch that all worktrees of the clone see, exactly one of 20 at once gets it, and no command warns about it; `doctor` says it once"
bound = false

[[acceptance]]
text = "`frob work K --here` on commits of somebody from outside that change `.github/**` stops before the first push, names the files and says that they would run with the rights of this repository"
bound = false
+++

Today two clones that claim in the same second both get "ok", because the second push finds the same commit. `frob work K` puts one empty commit with a fresh `Frob-Claim:` on `try/<HANDLE>` and pushes it only if that branch does not exist.

Words: Frob-Claim, --steal, --here, --from.

Takes away: `frob claim evict`, `frob claim hold`, `frob claim restore`, `frob claim resume`, `frob claim touch`, `frob lease rekind`, `frob lease release`, `frob work` `--anyway-days` `--anyway-scope` `--offline` `--reclaim` `--unplanned` `--wait`, `[claims] count, evict_agent, evict_human, evict_rate, flap_repeat_days, max_hold_days, paused_max_days, soft_max_windows, warn_at`, `[claims.class] expedite, intangible`, `[lease] lock_timeout_ms, ttl_secs, waiter_ttl_secs`.

Decided in FL16 (docs/design/shared/open-points-2026-12/04-frob.md#fl16). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F09.

no-story: the story behind it is the decision page; this ticket builds one part of it.
