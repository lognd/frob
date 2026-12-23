+++
id = "01M9PTHQYWATHWCTJEVTRNE065"
title = "crunk: with [packs] crunk_web on, the 'not analyzed' HTML warning disappears although HTML contrast/labels/headings are still unchecked; crunk fix does not touch TSX literals check flags"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MAG7PV8Y9ANBWJRYDW7YHYY3"
reporter = "lognd"
created = "2026-12-13T04:28:33Z"
updated = "2026-12-23T08:39:06Z"
+++

Repro: index.html with <h3> after <h1>, <input> without label, <button></button>, inline colour: pack on, check prints no 'not analyzed' notice for HTML, so a clean-looking run hides those gaps (docs/guides/crunk.md 'What crunk does not analyse yet' lists them, but the CLI is silent). Also COLOR001 #b52318 in src/Card.tsx style={{}} is reported but crunk fix --dry-run only offers the .css file; the finding text does not say fix skips JSX.
