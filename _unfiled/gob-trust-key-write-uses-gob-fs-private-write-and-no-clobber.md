+++
id = "01M9NBVP9C433H87SNJQRWWB6D"
title = "gob-trust key write uses gob-fs private write and no-clobber link"
type = "chore"
category = "done"
outcome = "fixed"
priority = "medium"
points = 1
reporter = "lognd"
created = "2026-12-12T14:52:36Z"
updated = "2026-12-15T15:35:44Z"
persona = "frob maintainer"
capability = "write trust keys through gob-fs"
outcome_text = "gob-trust key.rs uses write_atomic_private and link_no_clobber."
labels = ["no-criteria"]

[[acceptance]]
text = "Given an existing key When a second key write races Then link_no_clobber refuses and the first key survives"
bound = false
+++

gob-trust key.rs:185-215 hand-rolls create_new 0600 temp plus fs::hard_link no-clobber; gob-fs already provides write_atomic_private and link_no_clobber and gob-trust depends on gob-fs.
