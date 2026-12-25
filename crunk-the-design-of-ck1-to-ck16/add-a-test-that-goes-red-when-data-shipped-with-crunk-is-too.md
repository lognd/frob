+++
id = "01MAG7T88DX0EFZNFG3TEARA6H"
title = "Add a test that goes red when data shipped with crunk is too old"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAG7PWHJ7D7FMRXZRA0VA48Z"
reporter = "lognd"
created = "2026-12-23T01:21:24Z"
updated = "2026-12-25T14:47:52Z"

[[acceptance]]
text = "With a data file past its limit the repository test fails, and `crunk check` on a user project still does not fail for that reason"
bound = false
+++

CK16.3: data that ages ships in the program with a date and never fails a user's check. When it is older than its limit, a test in frob's own repository fails. Nobody refreshes the data at run time.

Why this text is new: CK16.3 says old shipped data never fails a user's check and instead turns a test in frob's own repository red. Decided in docs/design/shared/open-points-2026-12/01-crunk.md. The old text stands in the history of this ticket.
