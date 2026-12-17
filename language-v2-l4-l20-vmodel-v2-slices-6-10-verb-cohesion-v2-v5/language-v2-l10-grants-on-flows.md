+++
id = "01MA2PV7HWX4G684M83DCYPHRS"
title = "language-v2 L10: Grants on flows"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T19:14:43Z"
updated = "2026-12-17T19:15:13Z"
idempotency_key = "e0-slice-L10"

[[links]]
kind = "blocked-by"
target = "01MA2PV2Y2V9H62AHATBXQZN6Z"

[[links]]
kind = "blocked-by"
target = "01MA2PV6R9PV9M98M2T090RBRY"

[[acceptance]]
text = "CO 10 table rows 2, 6, 9"
bound = false

[[acceptance]]
text = 'An unresolved slot is Unresolved, never "no node named"'
bound = false
+++

Slice L10 of docs/design/grimble/language-v2.md (section 10 slice table). Needs: L5, L9; SP slice 0 (store atoms).

`may` in a flow, slot `only`, `key`, X2, X3, FLOW011 `op-against-verb`
