+++
id = "01M6KN3351QXZFGKMZ23C21CRN"
title = "evidence: the frob-tests capture carries design digests, and design::stamp merges"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "lognd"
created = "2026-11-04T16:08:21Z"
updated = "2026-12-25T14:42:10Z"
idempotency_key = "followup-2v265h6-remainder"
labels = ["no-story"]
scope = ["crates/frob/src/milestone_evidence_cmd.rs", "crates/frob-tests/src/verb.rs", "crates/frob-evidence/src/design.rs"]

[[acceptance]]
text = "A frob-tests capture carries design digests and a later stamp does not overwrite an attestation stamp. No milestone captures"
bound = false
+++

Results of a run and later stamps are kept side by side, so that one does not overwrite the other. Milestones collect no evidence of their own any more (FL27).

Why this text is new: Milestone evidence goes with exit criteria. Decided in FL27, FL28 (docs/design/shared/open-points-2026-12/04-frob.md#fl27, #fl28). The old text stands in the history of this ticket.
