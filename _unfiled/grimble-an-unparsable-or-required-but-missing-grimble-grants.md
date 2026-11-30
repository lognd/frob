+++
id = "01M8MRTD3NZ9QTVDC2GESFQA1G"
title = "grimble: an unparsable or required-but-missing grimble.grants.toml silently disables CAP005"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-11-29T23:04:09Z"
updated = "2026-11-30T09:57:13Z"
labels = ["no-story"]

[[acceptance]]
text = "Given an unparsable grimble.grants.toml, or an absent one with [grimble] require_ledger = true, when grimble check runs, then CAP005 fires an Error."
bound = true
+++

An unreadable ledger returned no ledger so CAP005 had no subject; the deleted-ledger tripwire only saw HEAD. No story: grimble re-audit finding fix.
