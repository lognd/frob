+++
id = "01M9NMH68HJ20HSN3V8MXPQ67X"
title = "crunk JSON findings carry fix:null and remedy:null; the nearest token is only in message prose"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-12T17:24:09Z"
updated = "2026-12-12T18:58:08Z"

[[acceptance]]
text = "Given a crunk JSON finding with a nearest token, when it is emitted, then the suggestion, distance and reason it is suggestion-only are structured fields"
bound = false
+++

Pilot 12g. For an agent the suggestion (nearest token, distance, why it is suggestion-only versus beyond tolerance) should be structured. #0066cc at 6.11 is 'suggestion only' with no reason, while the quickstart implies near misses are fixed. Related to 01M9MHQ3T6BDADDZSM8PPFYW02 (reason still missing).
