+++
id = "01M9PTHQDPK00YN60EJFMD56N7"
title = "crunk check: failing-run text summary omits the suppressed count"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-13T04:28:32Z"
updated = "2026-12-25T14:45:58Z"

[[acceptance]]
text = "A failing run prints the suppressed count, as a passing run does"
bound = false
+++

With accepted findings plus a failing finding, `crunk check --text` prints only `error[E-NEGATIVE]: N error(s)` and no suppressed count. The code name E-NEGATIVE also reads like an internal error. File: crates/crunk (check output).

Why this text is new: `extract-token` goes (CK15), so only the suppressed-count half remains. Decided in docs/design/shared/open-points-2026-12/01-crunk.md. The old text stands in the history of this ticket.
