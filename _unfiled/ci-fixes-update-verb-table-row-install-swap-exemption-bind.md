+++
id = "01M9NDS2DZZEE6Y8WHKJ45XDVW"
title = "CI fixes: update verb table row, install swap exemption, bind drift ack, unsized tickets"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-12T15:26:07Z"
updated = "2026-12-15T15:34:57Z"
persona = "maintainer"
capability = "get a green CI run after frob update landed"
outcome_text = "the release pipeline passes"
labels = ["no-criteria"]

[[acceptance]]
text = "Given the update verb is registered, when the verb admission test runs, then it finds its row"
bound = false

[[acceptance]]
text = "Given the executable swap renames files, when the gob-fs inventory runs, then the exemption is narrow and documented"
bound = false

[[acceptance]]
text = "Given agent-filed ready tickets, when frob check runs, then PM009 is clean"
bound = false
+++
