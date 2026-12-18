+++
id = "01MA302DSKXRE1B3664Y611T7C"
title = "units slice 1: dimension vector and pack-extensible unit table replace the Dim enum (behaviour identical)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
parent = "01MA301RE6MYFGGYAH7Q7Z90ZA"
reporter = "lognd"
created = "2026-12-17T21:55:56Z"
updated = "2026-12-18T01:52:15Z"

[[acceptance]]
text = "check.rs quantity()/dim_of() use the table; the Dim enum and token arrays are gone"
bound = false

[[acceptance]]
text = "Every spelling valid today stays valid with the same verdict; the whole design/*.grmb corpus gives identical findings before and after"
bound = false

[[acceptance]]
text = "KiB/req is newly valid; kB is refused as unknown; d is the day, never a prefix"
bound = false

[[acceptance]]
text = "A pack fragment can add a def row; a duplicate symbol is a build failure; a base row is refused"
bound = false
+++

Source: docs/design/grimble/units-from-lithos.md (branch design/units-from-lithos, commit 029efcd44c). Rank 1, staging step 1. Replace Dim {Time,Size,Count,Ratio,Rate} and the hard-coded arrays in crates/grimble-model/src/check.rs with a rational-exponent dimension vector and a data table crates/grimble-model/data/units.toml (bases s, B, req, msg, evt, op; prefix families si/binary; % dimensionless scale 1/100). Packs add def rows only, never base rows; duplicate symbols fail the build. MDL009 unchanged. Blocked-by: none (first slice).
