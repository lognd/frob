+++
id = "01M8MRHBRBN718TS73CWDWDRSK"
title = "crunk has no scene text-on-background contrast rule"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 5
reporter = "lognd"
created = "2026-11-29T22:59:13Z"
updated = "2026-12-17T23:49:15Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a scene text node whose resolved colour and background fall under the WCAG floor, when checked, then a contrast finding is reported."
bound = false
+++

Resolve foreground and background tokens per text node and enforce the configured WCAG floor in scenes. No story: audit-driven bug fix of existing crunk behaviour.
