+++
id = "01M9KWYCXSKDW4ZB6AHZRH7BVK"
title = "Low-priority duplication: io error constructors and rules_index_is_fresh test copies"
type = "chore"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR8JEG92DY51CMKSAEPVH"
reporter = "lognd"
created = "2026-12-12T01:12:42Z"
updated = "2026-12-23T03:00:19Z"
+++

About 16 per-crate io/io_err constructor helpers among 195 pub enum Error types; rules_index_is_fresh test copy-pasted in 24 crates rules/mod.rs (could be a gob-rules macro); underused seams gob_fs::write_atomic_with, gob_path::home_dir_with and validate_component used only by their own tests.
