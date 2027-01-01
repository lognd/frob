+++
id = "01MB98H4GBMTXKCEBP27JDQZMA"
title = "Fix doctor_schema snapshot description left stale by the entity->item rename"
type = "chore"
category = "todo"
priority = "medium"
points = 1
reporter = "lognd"
created = "2027-01-01T18:34:55Z"
updated = "2027-01-01T18:34:55Z"
labels = ["no-story", "standalone"]
+++

## Start here
crates/frob/tests/it/snapshots/it__cli__doctor_schema.snap

## Given/When/Then
Given the SorryItem doc comment now says item, When cargo test -p frob-cli runs schema_flag_prints_the_verb_schema, Then the snapshot matches.

Standalone: one-line snapshot fix from the item rename; no story owns it
