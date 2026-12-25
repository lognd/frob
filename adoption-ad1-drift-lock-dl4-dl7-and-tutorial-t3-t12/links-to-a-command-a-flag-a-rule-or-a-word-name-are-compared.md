+++
id = "01MA2Z3CVKBW5K2EPK4N4FDCEP"
title = "Links to a command, a flag, a rule or a word (`name:`) are compared with the base"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT7PQM98J6R0K2MVTJABQ"
reporter = "lognd"
created = "2026-12-17T21:38:59Z"
updated = "2026-12-25T14:49:05Z"

[[links]]
kind = "blocked-by"
target = "01MAPT9HZX2CSKW2P6XJ05P4X4"

[[acceptance]]
text = "A flag that goes, or gets another default, asks for a look at each page that links to it with `name:`"
bound = false

[[acceptance]]
text = "`defs:`, TUT060 and `tutorial_defs.rs` are gone, and nothing is stored"
bound = false

[[acceptance]]
text = "A tutorial page has such links without anybody typing them: names of commands, flags, settings, rules and words in its code blocks are found by the list of names (FL21)"
bound = false
+++

`name:` links ask for a look when the named thing has another shape than on the base (a flag gone, another default, another message). No digest is stored; `defs:`, TUT060 and `tutorial_defs.rs` go in the same change. Needs F17 (~J05P4X4).

Why this text is new: FL21: links are compared with the base, nothing is stored. Decided in FL21 (docs/design/shared/open-points-2026-12/04-frob.md#fl21). The old text stands in the history of this ticket.
