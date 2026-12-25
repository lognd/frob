+++
id = "01MAPT9HAG6WZ0V0Q0ECTBW2QM"
title = "`[generated.NAME]`: which command writes which files"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT5ATN4V1E5KH7P98QESV"
reporter = "lognd"
created = "2026-12-25T14:39:46Z"
updated = "2026-12-25T14:39:46Z"
idempotency_key = "open-2026-12-F16"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-ack/src/rules/gen001.rs", "crates/gob-config/**", "crates/frob-land/**", "frob.toml"]

[[links]]
kind = "blocked-by"
target = "01MANH35Q8T3JRXR62RM3C4TJB"

[[links]]
kind = "blocked-by"
target = "01MAPT9FBZMJEFT3B9TG9GAAN5"

[[acceptance]]
text = "GEN001 has the three cases of FL20 and stores no sums; a pattern in `writes` that fits no file is the third one"
bound = false

[[acceptance]]
text = "The run commits only what lies inside `writes`, as the base has it, or as the ticket has it once `config:generated.NAME` has its yes"
bound = false

[[acceptance]]
text = "A new command, another one, or a wider `writes` needs that yes; it names its program, and `npm run` is refused"
bound = false

[[acceptance]]
text = "No file belongs to two of them"
bound = false

[[acceptance]]
text = "A file with `tracked = false` is looked for only in a release"
bound = false

[[acceptance]]
text = "The generated files of this repository are declared, and `cargo dev gen` is the command of each: a project's own generator is the second exception of FL20, without network and without rights"
bound = false

[[acceptance]]
text = "A tool whose `inputs` fit the `writes` of a command with `tracked = false` runs after that command, both in the job without rights; `[check] setup` goes"
bound = false

[[acceptance]]
text = "A block printed between marks on a page, and a file of `[crunk.export]`, are generated too: the run writes only between the marks, and GEN001 compares only that part"
bound = false
+++

`command`, `inputs`, `writes`, `tracked`, `because`. The run before landing makes them, the full run makes them all again and compares. 6FV77F5, SD0M99M and MPGA3CB become this.

Words: generated, inputs, writes, tracked.

Rules: GEN001.

Takes away: `[drift.generated_pin] error_after, severity, tier, warn_after`.

Decided in FL20, FL11 (docs/design/shared/open-points-2026-12/04-frob.md#fl20; docs/design/shared/throughput-2026-12/01-design.md#fl11). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F16.

no-story: the story behind it is the decision page; this ticket builds one part of it.
