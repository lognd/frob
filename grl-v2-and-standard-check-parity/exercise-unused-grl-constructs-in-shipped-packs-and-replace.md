+++
id = "01MADYTN683DVDMAKBH65VJBP7"
title = "Exercise unused GRL constructs in shipped packs and replace regex-on-code crutches"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-22T04:05:51Z"
updated = "2026-12-22T22:19:56Z"
labels = ["standalone"]

[[acceptance]]
text = "At least one shipped rule per unused construct, and decorator, keyword-argument and call-argument relations replace code regex in ROUTE105/107"
bound = false
+++

Standalone: Shipped GRL packs use only a small subset (no polarity, knob, count, reaches, def, fix, snippets) so those constructs are untested in the field; websec rules lean on regex over call source
