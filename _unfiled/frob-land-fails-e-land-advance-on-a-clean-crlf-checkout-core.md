+++
id = "01M9GMH1NEJ3Z422JSAZCZ7T0Q"
title = 'frob land fails E-LAND-ADVANCE on a clean CRLF checkout (core.autocrlf=true) and prints a tab as \u{9}'
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-10T18:47:52Z"
updated = "2026-12-15T15:39:24Z"
labels = ["no-criteria"]
+++

Pilot python (Windows, autocrlf true default). land of a ticket whose diff touches frob.toml failed 'Your local changes to frob.toml would be overwritten by merge' while git status was clean and a manual git merge --ff-only succeeded; likely frob's hardened git ignores the user's autocrlf so a CRLF working file looks modified. The error text also shows the tab as literal \u{9} (Debug-escaped stderr line). Needs repro in a CRLF checkout.
