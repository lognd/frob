+++
id = "01M1T07NZD1S8QR2C01SSFY6KD"
title = "Hint: a form field that is wrong does not say so (`aria-invalid`)"
type = "security"
category = "todo"
priority = "low"
points = 2
parent = "01M1T07NZ7QPBX3WD3ZVWSJX8H"
reporter = "agent"
created = "2026-09-06T00:00:00Z"
updated = "2026-12-25T14:49:07Z"
aliases = ["T-4077"]
labels = ["v1-cluster:B2", "area:crunk", "triage:accepted", "milestone:0.538.0"]
scope = ["src/frob/graph/dsl.py"]

[[links]]
kind = "blocked-by"
target = "01MAPTAAR9D9JT9JT1WFQA655T"

[[acceptance]]
text = "An input registered with react-hook-form without `aria-invalid` is a line in `next`, never an Error"
bound = false

[[acceptance]]
text = 'An input whose message is tied with `aria-describedby` and `role="alert"` is silent'
bound = false
+++

`aria-invalid` with a message is one way to meet WCAG 3.3.1, not the only one, so it is a hint of the web pack. Needs L06 (~FQA655T).

Why this text is new: Small point 2 of page 04; CK9: one technique of several is never an Error. Decided in small point 2 of docs/design/shared/open-points-2026-12/04-frob.md#small. The old text stands in the history of this ticket.
