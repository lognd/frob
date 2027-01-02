+++
id = "01MBAZN5Z3QJ7WXS9GKMZGNBV8"
title = "grimble: CT5 one-variable and fixed-end families: never A: I uses ATOM [where], never A: I depends on REF, members C[X], accept on C[X] (comptime.md 2.5, 11)"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MBACM33QG0VES6135RPP9RAB"
reporter = "lognd"
created = "2027-01-02T10:38:19Z"
updated = "2027-01-02T10:38:32Z"
labels = ["comptime", "no-story"]
scope = ["crates/grimble-model/**", "crates/grimble-bind/**"]

[[acceptance]]
text = "Given never A: I uses ATOM where EXPR with one variable, when it loads and binds, then each member C[X] is judged exactly as the hand-written never X uses ATOM twin (same finding text and verdict), and the members are the implementers of I for which EXPR holds"
bound = false

[[acceptance]]
text = "Given never A: I depends on REF, when it loads, then one member C[X] per implementer of I is judged as the hand-written never X depends on REF twin, and a REF that names no node is MDL006"
bound = false

[[acceptance]]
text = "Given accept RULE on C[X] with a one-node member and a node that is not a member, when the model is checked, then the member is accepted and the non-member is MDL006 listing the members, and an accept on C alone is MDL009 accept-names-member"
bound = false

[[acceptance]]
text = "Given a family claim, when grimble fmt runs and the model is folded, then the text round-trips and the fold groups the C[X] members under the claim"
bound = false

[[acceptance]]
text = "Given a family claim whose bound interface is unknown, whose where is not a bool, or whose variable is not a capital letter or names a second variable, when it loads, then the error prints here, wants, got, fix and see"
bound = false
+++

Internal slice of comptime.md (CT5): a language-surface change of the grimble model; the parent epic carries the user-facing acceptance.
