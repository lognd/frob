+++
id = "01M9NHZQ91B173NMADGEC3G3HT"
title = "agent sync: an instruction, agent or skill item name containing a backslash writes outside the agent home on Windows"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-12T16:39:39Z"
updated = "2026-12-15T15:34:32Z"
labels = ["no-criteria"]
+++

Manifest::parse (crates/frob/src/agent/mod.rs) rejects names containing / space or colon but not backslash or a leading dot-dot. claude.rs target() formats the name into a path, so on Windows item name instruction:..\x = evil.md makes frob agent sync --home H/inner write H/x.md (reported as written ../x.md). Reproduced with the built binary. Only .md or SKILL.md files, but the content is repo-controlled and the location is anywhere reachable, for example a user-level CLAUDE.md. Fix direction: validate the name against a plain-word set, and check the joined target stays under home.
