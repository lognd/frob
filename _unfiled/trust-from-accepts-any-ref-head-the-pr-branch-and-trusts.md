+++
id = "01M8MR4XGWV1K6RDH1MMPGWX6H"
title = "trust-from accepts any ref (HEAD, the PR branch) and trusts stage text not the scripts it runs"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-11-29T22:52:25Z"
updated = "2026-11-30T09:52:38Z"
labels = ["no-story"]

[[acceptance]]
text = "Given --trust-from HEAD, when check runs, then it is rejected."
bound = true
+++

Refuse a --trust-from REF that is the checked commit or its descendant; hide trust_from from MCP; document that referenced scripts are not covered. No story: security hardening found by the 2026-11 re-audit.
