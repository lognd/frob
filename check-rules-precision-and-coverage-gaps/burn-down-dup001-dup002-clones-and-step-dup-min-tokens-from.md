+++
id = "01M8P2T8HV3H1VCY57ENWTZF5F"
title = "Burn down DUP001/DUP002 clones and step dup_min_tokens from 200 toward 50"
type = "chore"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR7A1NF1GRHTX78MNW08H"
reporter = "lognd"
created = "2026-11-30T11:18:04Z"
updated = "2026-12-23T04:16:20Z"

[[acceptance]]
text = "dup_min_tokens in grimble.toml is at most 100 and frob check passes"
bound = false
+++

The first whole-repo run of the clone walk (8M token budget) found 159 DUP001 and 2003 DUP002 clones of 50+ tokens; those of 100+ are pack boilerplate (crunk-check/packs.rs, gob-packs/sysdesign.rs, grimble-check/websec_pack.rs), crunk-rules slop0xx rule files, frob-mirror lock/mapfile/outbox/progress, frob-pm pm001/002/034, grimble-check product.rs tests, and generated packs. Fold them, then lower the threshold.
