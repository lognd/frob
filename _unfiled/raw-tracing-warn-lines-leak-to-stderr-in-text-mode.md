+++
id = "01M9R5HBSKNX4YMF36V6G7WBED"
title = "Raw tracing WARN lines leak to stderr in text mode, inconsistent with the 'warning:' format and duplicated for the same condition"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-13T16:59:49Z"
updated = "2026-12-15T15:33:24Z"
labels = ["no-story", "no-criteria"]
+++

Pilot21. Examples: 'WARN grimble_bind: may grants have no approval ledger, so CAP005 is off ...' on every grimble check once any may grant exists (no way to silence short of acking); 'WARN frob_check::sibling: sibling version or build differs from frob product=grimble theirs=... ours=...' followed later by the human 'warning: grimble build eeab84812 ... differs from frob build db6729189' (same fact twice, in two formats, per sibling); 'WARN frob_evidence::provider: command evidence refused' above the E-EVIDENCE-TOOL error. Raw timestamps and key=value pairs read as crashes to a new user. Expected: one human 'warning:' line per condition, tracing output only under -v.
