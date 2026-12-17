+++
id = "01M9P137XPNEYC3BP0NYGKMRXH"
title = "COLOR001 flags transparent as off-palette with a nonsense nearest token"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 1
reporter = "lognd"
created = "2026-12-12T21:03:43Z"
updated = "2026-12-17T18:57:29Z"
labels = ["no-criteria"]
+++

background: transparent and border: 0 solid transparent fire COLOR001 'nearest is --color-ink ... fix preserves alpha'. Fully transparent paints nothing. Fixed: alpha 0 literals are skipped.
