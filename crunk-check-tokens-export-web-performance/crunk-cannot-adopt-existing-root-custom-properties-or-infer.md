+++
id = "01M9NMGSV6FQRHF74X2WE66NKK"
title = "crunk cannot adopt existing :root custom properties or infer a palette from existing CSS"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-12T17:23:56Z"
updated = "2026-12-23T08:40:54Z"

[[acceptance]]
text = "Given existing :root custom properties, when crunk imports them, then explain and query find see those tokens"
bound = false
+++

Pilot 12g. crunk import handles only DTCG. A project's own --ink/--accent/--brand are invisible to explain (token name not found, close match color-ink) and query find, though query uses --accent works. extract-token is one literal at a time. Offer import from :root and a palette/scale suggestion from the literals in use.
