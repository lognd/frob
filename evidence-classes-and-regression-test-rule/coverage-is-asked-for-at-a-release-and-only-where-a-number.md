+++
id = "01MAPT9VS49FW8N8427AMTS5B7"
title = "Coverage is asked for at a release, and only where a number stands"
type = "story"
category = "todo"
priority = "medium"
points = 3
parent = "01MAMTB76B4XGMP317ZCTG18WY"
reporter = "lognd"
created = "2026-12-25T14:39:56Z"
updated = "2026-12-25T14:39:56Z"
idempotency_key = "open-2026-12-F47"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/frob-evidence/**", "crates/frob-tests/**", ".github/workflows/**", "docs/guides/coverage.md", "crates/frob-check/src/cov_scope.rs", "crates/frob-obligations/**"]

[[links]]
kind = "blocked-by"
target = "01MANH36FEW42SNTQT7R82EFWD"

[[links]]
kind = "blocked-by"
target = "01MAPT9662FNWWQSKVB2GE981V"

[[acceptance]]
text = "COV004 speaks only at a release and only about folders with a row `[[rules.COV004.threshold]]`; below the number is an Error"
bound = false

[[acceptance]]
text = "A report that is missing is owed. Without a row nobody measures, and nothing is owed"
bound = false

[[acceptance]]
text = "The slow lane runs `frob test run --all --coverage` and uploads one joined report, `.frob/coverage/all.info`; for C and C++ the job starts the tests first, and the same call reads their files"
bound = false

[[acceptance]]
text = "In between `frob next` names what fell below its number"
bound = false

[[acceptance]]
text = "The table `[coverage]` is gone"
bound = false

[[acceptance]]
text = "The quickstart names neither COV004 nor AFFECT001"
bound = false
+++

Today no run uploads a report, and COV004 is either silent or in the way. Then the slow lane measures the newest tested commit, and the run on `release/X.Y` its own commit; only that one decides.

Words: --coverage.

Rules: COV004.

Takes away: `[coverage] report, require_reports`.

Decided in FL30, D65 (docs/design/shared/open-points-2026-12/04-frob.md#fl30; docs/design/shared/open-points-2026-12/03-language.md#d65). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key F47.

no-story: the story behind it is the decision page; this ticket builds one part of it.
