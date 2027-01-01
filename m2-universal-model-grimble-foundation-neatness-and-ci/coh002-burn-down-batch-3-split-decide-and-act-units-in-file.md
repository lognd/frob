+++
id = "01MB83A9MGEVBB3PX8F7X5PFKF"
title = "COH002 burn-down batch 3: split decide-and-act units in file writes, cleanups and evictions"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01M4CXSN7VTEYX5AVSZVDX2WPZ"
reporter = "lognd"
created = "2027-01-01T07:44:33Z"
updated = "2027-01-01T08:38:22Z"
labels = ["no-story"]
scope = ["crates/crunk/src/**", "crates/frob-ledger/src/**", "crates/gob-trust/src/**", "crates/gob-dev/src/**", "crates/frob-release/src/**", "crates/gob-check/src/**", "crates/grimble-arch/src/**", "crates/frob-lease/src/**"]

[[acceptance]]
text = "Given the COH002 decide-and-act sites in crunk new, ledger privacy and reindex memo, trust key create, rule proof guard, release bump, check fix, DUP index prune, lease prune and trust state discard, When each is split into a decision unit and an effect unit, Then behaviour is unchanged and the touched crates' tests and clippy pass"
bound = false
+++

## Start here

Batch 3 of the COH002 burn-down; same style as the land and worktree splits: decision separated from effect through small helper units, behaviour preserved.
