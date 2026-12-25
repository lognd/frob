+++
id = "01M2Y1SS0NVJMAC21FPVPYYSEE"
title = "WEBSEC injection and output encoding rules over Entry, Effect and feeds"
type = "task"
flavour = "user_story"
category = "todo"
priority = "low"
parent = "01M2Y1SS0MVHB8M891RN134SE7"
reporter = "human"
created = "2026-09-20T00:00:00Z"
updated = "2026-12-25T14:48:06Z"
aliases = ["T-5141"]
labels = ["component:gates", "v1-cluster:B2", "area:grimble", "triage:accepted", "milestone:0.538.0"]

[[acceptance]]
text = "Each rule has a firing, a clean and, where it applies, an unresolved example"
bound = false
+++

Write the sinks as GRL rules in the shipped websec pack, using `Effect` rows, `Entry` and `feeds`; do not extend a SEC005 taint engine. Guesses are hints.

Why this text is new: A rule sees flow only through `feeds` inside one function; through other calls is 'cannot tell'; no taint engine is planned. Decided in D52, D45, D54 (docs/design/shared/open-points-2026-12/03-language.md#d52, #d54; docs/design/grimble/review-2026-12/01-decisions.md#d45). The old text stands in the history of this ticket.
