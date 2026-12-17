+++
id = "01M9KWXX9QVYK08M7R14NMG0RW"
title = "Use gob_fs::read_optional for NotFound-to-None file reads"
type = "chore"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-12T01:12:26Z"
updated = "2026-12-17T19:05:05Z"
+++

gob_fs::read_optional has no production caller while about 10 sites hand-roll match read_to_string NotFound => None: frob baseline_cmd, migrate_cmd (lock, baseline), trust_cmd read_lock, init.rs read_or_empty, init/freshness_hooks.rs read, agent/engine.rs read_opt, frob-release lib.rs, frob-tests heavy.rs, gob-config workspace.rs, grimble-model args.rs, crunk rewrite.rs and snapshot.rs, gob-dev files.rs. baseline_cmd and migrate_cmd are migrated by this ticket's first consolidation.
