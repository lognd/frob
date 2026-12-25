+++
id = "01M7EX824YW7XZ0183N96J8B58"
title = "An attestation counts only from a listed reviewer of the base who did not write the change"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR8JEG92DY51CMKSAEPVH"
reporter = "lognd"
created = "2026-11-15T06:10:22Z"
updated = "2026-12-25T14:44:38Z"
labels = ["no-story"]

[[acceptance]]
text = "An attestation from an unlisted name, or from an author of the change, is rejected"
bound = false
+++

Who may attest is said once, in the list of reviewers on the base (FL21). A name that is not on it, or that stands as author on the change, attests nothing.

Why this text is new: Attesters are the listed reviewers of the base, never an author. Decided in FL21, FL19 (docs/design/shared/open-points-2026-12/04-frob.md#fl21, #fl19). The old text stands in the history of this ticket.
