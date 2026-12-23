+++
id = "01M6PDNA60QYB32XAPEDNPJWV6"
title = "Unify gob-trust effect broker and gob-directives EffectAtom with the gob-ir registry"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTBG4GWBS2AMWM0FKXJZT"
reporter = "lognd"
created = "2026-11-05T17:56:13Z"
updated = "2026-12-23T07:36:40Z"
labels = ["no-story"]
scope = ["crates/gob-trust/src/effects/**", "crates/gob-directives/src/**"]

[[acceptance]]
text = "one atom vocabulary across gob-trust, gob-directives and gob-ir"
bound = false
+++

Found while working P8A3N49 (no-story: internal engineering follow-up with no user-visible outcome of its own). gob-trust pack broker effects and gob-directives EffectAtom remain separate atom vocabularies outside the P8A3N49 scope.
