+++
id = "01MAF60DWFK002AVR9411QE91E"
title = "Every exception covers one place and ends"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-22T15:30:35Z"
updated = "2026-12-25T14:41:47Z"

[[acceptance]]
text = "Every accept in design/model.grmb, design/caps/*.grmb and frob:accept in .rs is fixed and removed, or kept with a real ticket, a real because and an until within the accept_max_days limit; a gate rejects far-future until and ticketless accepts; frob check summary reports accept count beside baseline count"
bound = false

[[acceptance]]
text = "A pattern after `at` is refused, and the message offers the names it covers today, or the baseline"
bound = false

[[acceptance]]
text = "The 13 accepts with a pattern under design/ are gone"
bound = false

[[acceptance]]
text = "`check` prints how many exceptions there are and how many nobody has reviewed"
bound = false

[[acceptance]]
text = "No `accept` in the model has a pattern after `at`; each has an end, at most 90 days ahead or a ticket (D44)"
bound = false
+++
