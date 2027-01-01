+++
id = "01MB97MFT6E1XYDH2TDV4JNB26"
title = "grimble explain when/namespace: removed-word page shows a before/after example"
type = "task"
category = "todo"
priority = "medium"
points = 1
reporter = "lognd"
created = "2027-01-01T18:19:16Z"
updated = "2027-01-01T18:19:16Z"
labels = ["no-story", "standalone"]

[[acceptance]]
text = "Given the removed words namespace and when, When a user runs grimble explain namespace or grimble explain when, Then the page says what to write instead and shows a before and after example"
bound = false
+++

## Start here
crates/grimble/src/vocab_page.rs (section) builds the explain page of a removed word; the MDL000 text of namespace and when points at it.

Standalone: one-off fix of a dead discoverability pointer; no story covers MDL000 removed-word pages
