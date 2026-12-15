+++
id = "01M9PTHN6M57STGKYZ7E8MVYKV"
title = "crunk: trailing crunk:waive comment in HTML does not waive, though quickstart says 'on the line before it (or trailing it)'"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-13T04:28:30Z"
updated = "2026-12-15T15:34:30Z"
labels = ["no-criteria"]
+++

Repro: pack on. <img src=y.webp width=1 height=1 loading=lazy> <!-- crunk:waive A11Y101 reason="trailing" --> on one line: A11Y101 still reported. The same comment on the preceding line waives. docs/guides/crunk-quickstart.md section 5 vs docs/guides/crunk.md (HTML: 'a comment on the line before the element'). Fix the quickstart wording or make trailing work.
