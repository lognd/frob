+++
id = "01M7BP335WKHRJH9HFB4F0H755"
title = "frob.toml release attesters lists logan@logand.app but commits use another email"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-11-14T00:07:36Z"
updated = "2026-12-23T03:21:44Z"
idempotency_key = "skstfyn-attester"
scope = ["frob.toml"]
+++

Follow-up of ~SKSTFYN: attesters at frob.toml:136 does not match the committer email seen in history; fix so attestation can bind.
