+++
id = "01MB8GXFAT4CR1MKKWTZ2ABJC5"
title = "COH002 burn-down batch 6: split decide-and-act units in release changelog, doc remap, fmt, init tool stages, agent block/settings/backup and symbol-move baseline restore"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01M4CXSN7VTEYX5AVSZVDX2WPZ"
reporter = "lognd"
created = "2027-01-01T11:42:13Z"
updated = "2027-01-01T14:06:39Z"
labels = ["no-story"]
scope = ["crates/frob-release/src/lib.rs", "crates/frob/src/doc_cmd.rs", "crates/frob/src/fmt_cmd.rs", "crates/frob/src/init.rs", "crates/frob/src/refactor_move_symbol.rs", "crates/frob/src/agent/block.rs", "crates/frob/src/agent/claude.rs", "crates/frob/src/agent/project.rs"]

[[acceptance]]
text = "Given the listed functions, When each decision is moved into a small pure helper and the effect stays in its caller or an effect helper, Then behaviour is unchanged and the existing tests pass"
bound = true
+++

## Start here

Batch 6 of the COH002 (decision-with-effects) burn-down, pure decisions only (no database, network or process calls are moved). Sites: write_section (frob-release lib.rs), DocRemap::run, FmtCmd::run, append_tool_stages (init.rs), restore_baseline (refactor_move_symbol.rs), agent block write, write_settings (claude.rs), drop_backup (project.rs). Behaviour is unchanged.
