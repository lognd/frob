+++
id = "01M1T07NZG91YSMDSZ4HYKK80T"
title = "L-2: import.meta.env pattern for browser-side env.read"
type = "bug"
category = "todo"
priority = "low"
points = 2
parent = "01M1T07NZ7QPBX3WD3ZVWSJX8H"
reporter = "agent"
created = "2026-09-06T00:00:00Z"
updated = "2026-12-25T14:46:24Z"
aliases = ["T-4080"]
labels = ["v1-cluster:B4", "triage:accepted"]
scope = ["src/frob/vet/_capability_registry/_dangerous_ops_other.py"]

[[acceptance]]
text = "A TypeScript unit that reads `import.meta.env.X` needs `env.read`, and one that assigns to it needs `env.write`"
bound = false
+++

L-2 (F-273). VERIFIED: crates/gob-symbols/src/capvocab.rs lists "process.env" (Node-side env read) for typescript, but has no entry for "import.meta.env" (Vite/browser-side build-time env access) -- confirmed missing, distinct gap from process.env's coverage. The scanner literally cannot express "the browser node read a build-time env var" because no pattern recognizes the syntax browser code actually uses for it.

FINDING THIS WOULD HAVE CAUGHT: this is the same FROBLEMS entry as L-1 in the consumer's own numbering (their scanner-gap report groups it with L-1) but a DIFFERENT underlying pattern gap -- import.meta.env reads (the mechanism H-2's Turnstile key defect and any other frontend build-time secret/config handling goes through) are invisible to the capability scanner entirely, so the browser node's env.read capability can never be declared or checked against anything it actually does.

Proposed: add "import.meta.env" to the typescript env entries in capvocab.rs. No new effect is needed: env.read and env.write exist.

Why this text is new: `src/frob/vet/_capability_registry/_dangerous_ops_other.py` is gone with the Python version. The gap is still there: `crates/gob-symbols/src/capvocab.rs` lists `process.env` for typescript and nothing for `import.meta.env`. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
