+++
id = "01M9NGW24KGH8R0WDTKTTGSYRC"
title = "docs: quickstart says frob doctor lists the node toolchain but it lists only rustc, cargo, python, pytest"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "lognd"
created = "2026-12-12T16:20:11Z"
updated = "2026-12-23T02:28:57Z"
+++

quickstart.md line 13 claims doctor lists Rust, Python and node toolchains. With node v26.13.1 installed, frob doctor --text and its JSON have no node or vitest entry.
