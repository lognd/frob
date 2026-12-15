+++
id = "01M9NMGZQRCJK8PKP7480SXV72"
title = "crunk extract-token leaves tokens.css unlinked and skips named colors"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-12T17:24:02Z"
updated = "2026-12-15T15:33:37Z"
labels = ["no-criteria"]
+++

Pilot 12g. After extract-token rewrites to var(--color-brand), nothing warns that tokens.css is not linked or imported by the HTML or CSS, so the vars are undefined at runtime. Extracting #fff did not rewrite color:white.
