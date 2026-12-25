+++
id = "01MAPT9854EX9T5ZMZDRTR9H3Q"
title = "`frob test record`: one result file says how a run ended"
type = "task"
category = "todo"
priority = "high"
points = 5
parent = "01M4GRTA9XBJCM2RY98HWZXYC7"
reporter = "lognd"
created = "2026-12-25T14:39:36Z"
updated = "2026-12-25T14:40:50Z"
idempotency_key = "open-2026-12-F48"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-dev/**", "crates/frob-land/**", "crates/frob-evidence/src/commit/**"]

[[links]]
kind = "blocked-by"
target = "01MA66P0FFJ4QCNA6JH0P0JKSZ"

[[links]]
kind = "blocked-by"
target = "01MANH35Q8T3JRXR62RM3C4TJB"

[[links]]
kind = "blocked-by"
target = "01MANH36FEW42SNTQT7R82EFWD"

[[acceptance]]
text = "`frob test record --result FILE --state-to FILE` reads the small files and lists of all jobs and writes `form`, `by`, `commit`, `attempt`, `parts`, `failed` with the system in `on`, `new`, `flaky`, `hung` and `not_run`, as printed in FL30"
bound = false

[[acceptance]]
text = "The lander, the close, the release and `frob test fetch` read this file and nothing else; one function asks whether the run is one of ours, was started where FL15 says and names this commit"
bound = false

[[acceptance]]
text = "Tests are judged by their lists (FL28), other steps by how they ended; the newest attempt decides, and what failed in an older one is listed as flaky"
bound = false

[[acceptance]]
text = '`quick` answers for the landing, `full` for "tested"; without a `full` workflow `quick` answers for both'
bound = false

[[acceptance]]
text = "Queued, running, cancelled or deleted says nothing; over and unreadable counts as a run with all its parts missing"
bound = false

[[acceptance]]
text = "Whoever needed less than half of its time limit on the last tested commit and now runs into the limit twice has failed; one that was slow before did not run"
bound = false

[[acceptance]]
text = "A part that wrote no small file is `missing`, one that stopped halfway is `failed`"
bound = false

[[acceptance]]
text = "CI012, run by the pinned checker, is an Error for a workflow that uses an option which the pinned program does not know"
bound = false
+++

GitHub's own word is wrong both ways: a skipped job counts as passed, and a test that only ran into its time limit makes a job red. So a run ends with one file that the program writes from small files, one per job. This ticket is the half inside the program; the workflows are F56 (~DD1WMSJ) and come after a green full run that knows the command.

Decided in FL30, FL28 (docs/design/shared/open-points-2026-12/04-frob.md#fl30, #fl28). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F48.

no-story: the story behind it is the decision page; this ticket builds one part of it.
