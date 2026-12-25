+++
id = "01MA2Z3E50NFKXH6Y9Q6P66K5V"
title = "drift lock DL6: batch ack with --reviewed-set, --ticket and DRIFT007, --revoke"
type = "task"
category = "todo"
priority = "high"
points = 3
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "lognd"
created = "2026-12-17T21:39:00Z"
updated = "2026-12-25T02:39:03Z"

[[acceptance]]
text = "DRIFT007 fires for a missing or closed ticket on a review-class row and --revoke appends a revoked row"
bound = false

[[acceptance]]
text = "Given 12 reviewed symbols of a ticket, when the ack runs once, then there is one commit and it names the reviewed list"
bound = false
+++

drift-lock-v2 slice DL6; needs DL4.
