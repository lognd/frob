+++
id = "01M9KWXWJCSHH6K2NTV2NXJTZD"
title = "Replace hand-rolled line_of copies with gob_text::line_of"
type = "chore"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-12T01:12:24Z"
updated = "2026-12-17T19:03:52Z"
+++

About 24 local line_of helpers re-implement gob_text::line_of (boundary-safe, clamping). gob-symbols dotnet.rs is migrated here; gob-packs activation.rs needs gob-text moved from dev-dependency to dependency; frob-ack cmd.rs, crunk query.rs, crunk-ingest parse.rs, crunk-scene doc.rs remain.
