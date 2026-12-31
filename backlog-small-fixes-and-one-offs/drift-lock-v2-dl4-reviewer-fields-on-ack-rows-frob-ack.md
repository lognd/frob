+++
id = "01MA5DE7VZ6XPRTG5Q2SYJ016Y"
title = "drift-lock-v2 DL4: reviewer fields on ack rows, frob ack reviewer path and base-ref tier protection"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MAGAR8JEG92DY51CMKSAEPVH"
reporter = "lognd"
created = "2026-12-18T20:28:03Z"
updated = "2026-12-31T21:55:03Z"
labels = ["standalone"]

[[acceptance]]
text = "frob ack takes --reviewer-agent and --reviewed-digest; lock rows record reviewer and reviewed digest; the tier of a class is read from max(working tree, base ref frob.toml); self ack refused at review tier; reviewer must be listed at the base ref, not an author, and quote the packet digest; downgrade flagged; tests and doc Decisions written"
bound = true
+++

Standalone: drift-lock-v2 DL4: class tiers must be enforced on frob ack, with reviewer fields on lock rows, so a self-attestation cannot satisfy a review tier and an in-branch frob.toml tier downgrade is not honoured
