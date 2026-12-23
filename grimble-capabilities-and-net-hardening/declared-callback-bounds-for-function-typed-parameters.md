+++
id = "01MA47BVQD5JWEAD49N429W1R8"
title = "Declared callback bounds for function-typed parameters (CAP001 opaque-value)"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-18T09:22:39Z"
updated = "2026-12-23T17:42:08Z"
labels = ["standalone"]

[[acceptance]]
text = "A callback PARAM may ATOMS|none at SEL row parses and binds; a call through a bounded parameter contributes exactly the declared atoms to the invoker; every visible closure or fn-item creation site is verified against the bound and an exceeding creator is a CAP001 callback-bound finding; unseen sites give an unverified-bound note; an unbounded parameter keeps its opaque-value finding; docs/design/grimble/callback-bounds.md exists; negative tests pass"
bound = false
+++

Standalone: CAP001 opaque-value leaves 764 sites in 7 findings after argument-flow work; charging closures to their creator was rejected (loses blame and path-scoped grants), so a callback parameter needs a declared effect bound
