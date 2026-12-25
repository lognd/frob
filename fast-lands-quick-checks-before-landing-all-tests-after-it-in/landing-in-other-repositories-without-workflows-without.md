+++
id = "01MAPTA074NHKMPD2FEA88AEVY"
title = "Landing in other repositories: without workflows, without GitHub, or where nobody may push"
type = "story"
category = "todo"
priority = "medium"
points = 3
parent = "01M4GRTA9XBJCM2RY98HWZXYC7"
reporter = "lognd"
created = "2026-12-25T14:40:01Z"
updated = "2026-12-25T14:40:01Z"
idempotency_key = "open-2026-12-F50"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-land/**", "crates/frob-worktree/**"]

[[links]]
kind = "blocked-by"
target = "01MA66P7P10ZVZVHKD7TTT7E5Z"

[[links]]
kind = "blocked-by"
target = "01MAPT9ZKM34MHF39S5DD1WMSJ"

[[acceptance]]
text = "Without a workflow, or on another host, one call of `frob land K` does everything: it puts the batch together in a worktree of its own, runs `frob check` and `frob test run` there, pushes and says `checked on this computer`; the limit and the rules on repairs are off"
bound = false

[[acceptance]]
text = "Without a remote it moves the local branch. Plain `frob land` has nothing to do there and says so, and what has passed for this very tree is not run again"
bound = false

[[acceptance]]
text = "Where nobody may push to the branch it opens one pull request per batch, and the next call looks whether it was merged"
bound = false

[[acceptance]]
text = "With `quick` alone the lists that it uploads close the tickets"
bound = false

[[acceptance]]
text = "A test project lands one ticket in each of the four ways"
bound = false
+++

The steps stay the same; what differs is who checks and who moves the branch.

Decided in FL30, FL25 (docs/design/shared/open-points-2026-12/04-frob.md#fl30, #fl25). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F50.

no-story: the story behind it is the decision page; this ticket builds one part of it.
