+++
id = "01M9NNFC68H7WPFMFCDWKX2T3H"
title = "Every error appends a generic 'likely next commands' help line and a guide path that does not exist in the user's repository"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-12T17:40:38Z"
updated = "2026-12-15T15:39:12Z"
labels = ["no-criteria"]
+++

Each failure, including usage errors, prints 'help: likely next commands: frob ticket doable, frob work ~ID, frob check' and 'help: guide: docs/guides/quickstart.md' regardless of the error. In a scratch project docs/guides/quickstart.md does not exist (path is relative to the frob source repo). Make the hint relate to the error, and point at a URL or 'frob tour' or drop it. Pilot 2026-12g finding 13.
