+++
id = "01MAPT9ZKM34MHF39S5DD1WMSJ"
title = "The workflows end with the one file that says how the run went"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M4GRTA9XBJCM2RY98HWZXYC7"
reporter = "lognd"
created = "2026-12-25T14:40:00Z"
updated = "2026-12-25T14:40:00Z"
idempotency_key = "open-2026-12-F56"
labels = ["no-story", "design:open-points-2026-12"]
scope = [".github/workflows/**", ".github/scripts/**", "frob.toml"]

[[links]]
kind = "blocked-by"
target = "01MAPT9662FNWWQSKVB2GE981V"

[[links]]
kind = "blocked-by"
target = "01MAPT9854EX9T5ZMZDRTR9H3Q"

[[acceptance]]
text = "Every job writes its `part-NAME.json` from the outcome of its steps and uploads it with its lists, also when it is red (`if: always()`)"
bound = false

[[acceptance]]
text = "The last job starts nothing of the tested commit, runs also after a red one, uploads `result-<attempt>.json` for 90 days and then sets the mark with the address of this file"
bound = false

[[acceptance]]
text = "A run on a try with one planted red test, one with a cancelled job and one with a job that fell over give the file that FL30 describes"
bound = false

[[acceptance]]
text = "`[ci] quick` and `full` name these workflows"
bound = false
+++

The half of F48 (~RTR9H3Q) that stands in `quick.yml` and `ci.yml`. It lands after a green full run that knows `frob test record`, because the pinned program writes the file. Each step has an id; each job writes how its steps ended into `part-NAME.json`; the last job reads only these.

Decided in FL30, FL28 (docs/design/shared/open-points-2026-12/04-frob.md#fl30, #fl28). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F56.

no-story: the story behind it is the decision page; this ticket builds one part of it.
