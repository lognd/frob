+++
id = "01MAG7REJP7XZTYY7C0CQB4PRH"
title = "crunk: a WCAG A or AA rule cannot be switched off for a project"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAG7PFHP65E2X5GP4C6BX3FY"
reporter = "lognd"
created = "2026-12-23T01:20:25Z"
updated = "2026-12-25T14:45:20Z"

[[acceptance]]
text = "A project setting that switches off such a rule is an error, and a single exception with owner, reason and end is accepted and counted"
bound = false
+++

CK8.4: a rule that stands for a WCAG criterion of level A or AA cannot be switched off for a project. A single place can have an exception with owner, reason and end (D44). These exceptions are counted on their own line. Files: crates/crunk-rules (rule metadata), crates/crunk-check.

Why this text is new: Profiles go (CK8.5), but CK8.4 keeps the floor: WCAG A and AA rules cannot be switched off. Decided in docs/design/shared/open-points-2026-12/01-crunk.md. The old text stands in the history of this ticket.
