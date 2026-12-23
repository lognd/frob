+++
id = "01MAG7REJP7XZTYY7C0CQB4PRH"
title = "Enforce the floor so profiles cannot relax it"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAG7PFHP65E2X5GP4C6BX3FY"
reporter = "lognd"
created = "2026-12-23T01:20:25Z"
updated = "2026-12-23T01:20:25Z"

[[acceptance]]
text = "Given a rule with relaxable=false, when a profile or waiver tries to relax it, then the check errors (META002 core)."
bound = false
+++

M1. Depends on W1. See docs/design/crunk/research/synthesis.md sections 4 and 6; section 6 wins where it disagrees with a catalogue row.
