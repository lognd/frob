+++
id = "01M9X0DV6F571SXG81GNY6546T"
title = "One sum for time: every `within` the user waits for"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAGAR0M8AB7HZV8EJHJJ1EHH"
reporter = "lognd"
created = "2026-12-15T14:06:43Z"
updated = "2026-12-25T14:47:03Z"

[[links]]
kind = "blocks"
target = "01M7EXWGM03FKWDJ0C297XDMHW"

[[links]]
kind = "blocks"
target = "01MAN77AK3YWHZGSHKXQAB910Z"

[[acceptance]]
text = "The example of distributed-stacks.md:162-175 fails its 2 s limit with 2.1 s"
bound = false

[[acceptance]]
text = "A step without a number is Unresolved and named"
bound = false

[[acceptance]]
text = "The message prints the sum line by line"
bound = false

[[acceptance]]
text = "`bound latency` on a step (`claim c { bound latency web_app.system.confirms_order <= 200 ms; }`) is no longer reported as an unknown name (MDL006): the message prints the line to write, `within 200 ms` in the step"
bound = false
+++

See docs/design/grimble/step-properties.md (when committed).
