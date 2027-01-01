+++
id = "01MB95NAMP35YSKWEDN63324RF"
title = "Draft v3 example files stop failing the TICK006/TODO001 parse refusal"
type = "chore"
category = "todo"
priority = "medium"
points = 1
reporter = "lognd"
created = "2027-01-01T17:44:46Z"
updated = "2027-01-01T17:44:46Z"
labels = ["no-story", "standalone"]
+++

## Start here
docs/design/grimble/examples/*-v3.grmb.draft and the two tests that read them (crates/grimble-model/tests/it/lang_v3.rs, lang_v3_fmt.rs).

Given the v3 draft examples carry grimble = "3-draft"
When frob check loads every .grmb file
Then they failed to parse (unsupported-version) and raised TICK006 and TODO001 twice each.
Renaming them to .grmb.draft keeps them out of the check while the tests still read them.

Standalone: one-off cleanup of design draft files; no story owns them
