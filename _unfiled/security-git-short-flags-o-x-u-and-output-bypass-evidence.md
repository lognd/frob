+++
id = "01M8M95BCV3XBEZPT3VBH3Q33S"
title = "Security: git short flags (-O -x -u) and --output bypass evidence flag denial"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
points = 5
reporter = "lognd"
created = "2026-11-29T18:30:30Z"
updated = "2026-11-30T06:28:06Z"
labels = ["no-story"]

[[acceptance]]
text = "Given git -O, -x, -u, --output or a write subcommand in evidence command args when the provider runs then it is refused before it runs"
bound = true
+++

crates/frob-evidence/src/provider.rs check_denied_flags; deny short forms and --output, or allowlist read-only git subcommands. Also dirty-tree evidence and newest-record-wins close guard. (no parent story: found by the 2026-11 release audit; see audit reports.)
