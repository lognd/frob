+++
id = "01MA5A6GTQ8MVW4ZAF24K3ZWR1"
title = "CAP001: follow forwarded fn parameters through the caller chain"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-18T19:31:24Z"
updated = "2026-12-19T00:57:43Z"
labels = ["standalone"]

[[acceptance]]
text = "A parameter forwarded one or more hops from a parameter that is itself decided by every caller is decided; cycles, pub-in-published, blocked names stay opaque-value; tests in gob-symbols and grimble-bind"
bound = true
+++

Standalone: CAP001 opaque-value: a function value forwarded from another parameter is never decided, though every caller of the forwarding function passes a closure or fn item
