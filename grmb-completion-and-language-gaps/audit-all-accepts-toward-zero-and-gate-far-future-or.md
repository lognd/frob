+++
id = "01MAF60DWFK002AVR9411QE91E"
title = "Audit all accepts toward zero and gate far-future or ticketless accepts"
type = "task"
category = "done"
outcome = "fixed"
priority = "medium"
points = 8
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-12-22T15:30:35Z"
updated = "2026-12-23T04:27:49Z"

[[acceptance]]
text = "Every accept in design/model.grmb, design/caps/*.grmb and frob:accept in .rs is fixed and removed, or kept with a real ticket, a real because and an until within the accept_max_days limit; a gate rejects far-future until and ticketless accepts; frob check summary reports accept count beside baseline count"
bound = false
+++
