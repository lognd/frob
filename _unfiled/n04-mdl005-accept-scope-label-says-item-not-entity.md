+++
id = "01MB9DFBCE2AJCNX2V4XZSTKWY"
title = "N04: MDL005 accept scope label says item/ not entity/"
type = "chore"
category = "todo"
priority = "medium"
points = 1
reporter = "lognd"
created = "2027-01-01T20:01:19Z"
updated = "2027-01-01T20:01:19Z"
labels = ["no-story", "standalone"]
+++

## Start here
grimble-model check.rs mdl005_scope builds the grouping label entity/<full>; owner term is item.

## Acceptance
Given a node carrying an MDL005 exception
When the MDL005 accept scope is computed
Then the label is item/<full>, and no user-visible output prints entity.

Rust identifiers (Entity, EntityRec, ~1100 occurrences in grimble crates) are a separate follow-up.

Standalone: owner-directed N04 rename entity to item, leftover user-visible label
