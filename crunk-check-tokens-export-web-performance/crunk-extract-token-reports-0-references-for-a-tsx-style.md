+++
id = "01M9P13GDJ17VTYE8XCJQRMBQX"
title = "crunk extract-token reports 0 references for a TSX style-prop colour yet adds it to the palette"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-12T21:03:52Z"
updated = "2026-12-23T08:42:39Z"
+++

extract-token '#ff0000' on a React app whose only use is style={{ color: "#ff0000" }}: writes palette cff0000 (name --color-cff0000), rewrites 0 references, leaves the literal in App.tsx, and COLOR001 then goes green because the palette now blesses it. Expected: rewrite JSX style strings to var(), or refuse and say why; name tokens better than cff0000.
