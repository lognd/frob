+++
id = "01M9PTHQDPK00YN60EJFMD56N7"
title = "crunk check: failing-run text summary omits suppressed count; extract-token prints the same warning twice (raw tracing WARN line with timestamp + 'warning:')"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-13T04:28:32Z"
updated = "2026-12-23T08:41:25Z"
+++

Repro 1: with waivers honoured plus any failing finding, crunk check --text prints only 'error[E-NEGATIVE]: N error(s)...' and no suppressed count (quickstart says 'reports suppressed: 1' only for the passing case); the verdict code name E-NEGATIVE reads like an internal error. Repro 2: crunk extract-token '#ff0000' --name brand-red --dry-run -> stderr '2026-..Z WARN crunk::extract: extract-token: the tokens sheet is not linked from any source' followed by 'warning: styles/tokens.css is not linked ...'; the same fact twice, one as a raw log line.
