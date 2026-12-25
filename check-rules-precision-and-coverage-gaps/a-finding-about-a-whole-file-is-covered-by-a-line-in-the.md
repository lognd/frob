+++
id = "01M9X0E6ZMK6R9TPTKK09Y1FZ4"
title = "A finding about a whole file is covered by a line in the head of the file"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR7A1NF1GRHTX78MNW08H"
reporter = "lognd"
created = "2026-12-15T14:06:55Z"
updated = "2026-12-25T14:41:38Z"

[[acceptance]]
text = "Such a line covers a SYS013 on the file"
bound = false

[[acceptance]]
text = "It does not cover a SYS013 on a function of the file"
bound = false

[[acceptance]]
text = "The message of a finding on a file prints the line and where to put it"
bound = false
+++

An `accept` or `exempt` in the first comment of a file (on a page: above its first heading) covers findings that name the file, and none that name something inside it (FL22).

Why this text is new: FL22 decides where such a line stands. Decided in D44,FL22 (docs/design/grimble/review-2026-12/01-decisions.md#d44; docs/design/shared/open-points-2026-12/04-frob.md#fl22). The old text stands in the history of this ticket.
