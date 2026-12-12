+++
id = "01M9KWY4ATNJ00GRCENFFVXEHR"
title = "Consolidate capped file readers in crunk crates onto gob_fs"
type = "chore"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-12T01:12:33Z"
updated = "2026-12-12T01:12:33Z"
+++

crunk-check review.rs read_capped, crunk-tailwind runtime/cache.rs read_bounded and crunk render_browser.rs read_screenshot (metadata then fs::read, TOCTOU gap) re-implement gob_fs::read_regular_capped(_bytes). crunk-tokens export drift.rs and parity.rs carry identical private read_optional wrappers; share one.
