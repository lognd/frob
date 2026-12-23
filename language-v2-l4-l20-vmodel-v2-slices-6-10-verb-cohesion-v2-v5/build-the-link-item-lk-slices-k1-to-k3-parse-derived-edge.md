+++
id = "01MAJ03C38V4WJJQPXNN8GG3Y7"
title = "Build the link item: LK slices K1 to K3 (parse, derived-edge fallback, approval and staleness)"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-23T17:45:03Z"
updated = "2026-12-23T17:45:03Z"

[[acceptance]]
text = "A link NAME : MECH { from; to; key; assumed } parses, formats and folds, and is no longer refused"
bound = false

[[acceptance]]
text = "A claim resting on a link reads met on assumptions and a critical one needs one accept per item"
bound = false

[[acceptance]]
text = "An unapproved link is VMOD023 unapproved and inert for evidence; editing the to decorator makes it stale (links.md section 11 K3)"
bound = false

[[acceptance]]
text = "A flow between nodes that own code is judged linked rather than wire (unresolved) (language-v2 L5 and L13 K1 half)"
bound = false
+++

Audit 2026-12-23 of origin/dev-next 59453b90a96: LANGUAGE.md marks link planned (row 41, 213, 262). grep of crates/grimble-model/src/keywords.rs and parse finds no link keyword; no rule VMOD023 exists. Spec: docs/design/grimble/links.md section 11 slices K1 to K3, owner decisions section 12. L5, L13, L17 name LK K1 as the missing half.
