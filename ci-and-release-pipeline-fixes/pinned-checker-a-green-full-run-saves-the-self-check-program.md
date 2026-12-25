+++
id = "01MANH33E5DDQ4264A0PW11PWV"
title = "Pinned checker: a green full run saves the self-check program and its cache"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR54YDQTVZHSXT30KA66Z"
reporter = "lognd"
created = "2026-12-25T02:39:43Z"
updated = "2026-12-25T14:47:15Z"
idempotency_key = "throughput-2026-12-FN05"
labels = ["no-story"]
scope = [".github/workflows/**", "crates/gob-dev/**", "docs/design/shared/security.md"]

[[links]]
kind = "blocked-by"
target = "01MANH32P6G0R2B7233HK93WQN"

[[acceptance]]
text = "A green full run on `dev-next` saves it; a red one and a run on another branch do not"
bound = false

[[acceptance]]
text = "Given the artifact on another machine, when the self-check runs with it, then it reports hits; with another key it reports none"
bound = false

[[acceptance]]
text = "The self-check of an unchanged tree, run with the artifact on a GitHub machine, takes under 60 seconds"
bound = false

[[acceptance]]
text = "The job that builds it does not use the shared build cache; a test reads the workflow file for that"
bound = false

[[acceptance]]
text = "security.md 2.2 names this way beside the one with a secret"
bound = false

[[acceptance]]
text = "No artifact found: the job builds one and says so"
bound = false
+++

Optimised frob, grimble and crunk, the analysis cache they filled and the key that signed it, saved as one artifact `pinned` (a tar, because an artifact loses file rights and the key must be readable by its owner only). Whoever needs it takes it from the last green full run on `dev-next` (`--event push`). No secret. The first one comes from a run started by hand, because no green run exists yet. Solves Y2BMZGN and BGJZZQT. Decision text with a snippet: docs/design/shared/throughput-2026-12/01-design.md (FL3).

Plan: docs/design/shared/throughput-2026-12/01-design.md (FL3) and 02-tickets.md, key FN05.

Why this text is new: Criterion 3 measures 'in the job `text`'. That job belongs to quick.yml, which M3C4TJB builds and which needs this ticket first. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
