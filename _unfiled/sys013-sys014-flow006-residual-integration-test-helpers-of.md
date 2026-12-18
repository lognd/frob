+++
id = "01MA4T7T57BW9Z2EF2W737YJBP"
title = "SYS013/SYS014/FLOW006 residual: integration-test helpers of different crates no longer share one name scope; model flows declared truthfully"
type = "task"
category = "todo"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-18T14:52:30Z"
updated = "2026-12-18T14:52:30Z"
labels = ["standalone"]

[[acceptance]]
text = "A bare call in a crate's tests/benches/examples resolves only among that crate's own test-binary helpers, not every crate's; the SYS014 unresolved edges into other crates' tests vanish; remaining SYS013/FLOW006 unresolved findings are listed with their causes"
bound = false
+++

Standalone: residual required-unresolved SYS/FLOW findings after e981713d36
