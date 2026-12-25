+++
id = "01M9PTHQYWATHWCTJEVTRNE065"
title = "crunk: say what is not analyzed with crunk_web on, and that --fix skips JSX"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MAG7PV8Y9ANBWJRYDW7YHYY3"
reporter = "lognd"
created = "2026-12-13T04:28:33Z"
updated = "2026-12-25T14:47:55Z"

[[acceptance]]
text = "With the pack on, the report names what stays unchecked in HTML, and a TSX finding says that --fix does not change it"
bound = false
+++

With `[packs] crunk_web = true` the 'not analyzed' notice for HTML disappears, although contrast of HTML outside drawings is still unchecked. A clean run then hides the gap. Repro: index.html with an inline colour; no notice is printed. Also, COLOR001 on a literal in `style={{}}` in a .tsx file is reported, but `crunk check --fix` only repairs the .css file and the finding does not say so.

Files: crates/crunk-check/src/coverage.rs, the COLOR001 fix text in crates/crunk-rules.

Why this text is new: crunk fix is now crunk check --fix and drawings replace design/scenes (CK2, CK15). Decided in docs/design/shared/open-points-2026-12/01-crunk.md. The old text stands in the history of this ticket.
