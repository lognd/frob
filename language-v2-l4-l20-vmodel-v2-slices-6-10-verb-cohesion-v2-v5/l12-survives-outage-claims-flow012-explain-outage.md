+++
id = "01MA5Q7EBJYZKEX23T5HQDM8HT"
title = "L12 survives: outage claims, FLOW012, explain outage"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-18T23:19:06Z"
updated = "2026-12-25T01:28:17Z"
labels = ["standalone"]

[[links]]
kind = "blocks"
target = "01MA7EE2T7SXFP40FYB4CKTWQG"

[[links]]
kind = "blocks"
target = "01MACVB571YM1F9SA4MYJS39PD"

[[acceptance]]
text = "survives / survives all but parse, fold, format and check; CLAIM001/CLAIM003 outage forms, FLOW008 outage, FLOW012, explain outage; fixtures pass"
bound = false

[[acceptance]]
text = "From the older slice ticket ~VE9XNWA: DG bank rows 1 to 3 (snapshot)"
bound = false

[[acceptance]]
text = "From the older slice ticket ~VE9XNWA: An undecided variant with an `ok` arm is CLAIM003, never Holds"
bound = false

[[acceptance]]
text = "From the older slice ticket ~VE9XNWA: The FLOW012 fix line parses"
bound = false
+++

Standalone: Slice L12 of l9-l12.md: survives claims decided against the crossing
