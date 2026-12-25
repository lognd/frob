+++
id = "01M9NNF4N1D0ZR4ADQP96VE0PY"
title = "Log noise: land prints each warning twice"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T17:40:30Z"
updated = "2026-12-25T14:41:08Z"
+++

On Windows every work/land prints WARN 'automatic gc is report-only on this platform; nothing is deleted'; doctor prints WARN version probe failed for python3, python and pytest (status 9009) above a report that already shows the tools missing. land prints each warning twice (Warnings section and warning: lines), and labels PM003 'story ~ID is not a structured user story' as 'pre-existing finding on the base, not blocking' though it is about the ticket just landed. Pilot 2026-12g finding 10.
