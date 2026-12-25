+++
id = "01M4H0WVC6FWGRT62ZP3NMT0GQ"
title = "Sibling document packs[] entries carry their source (packs/NAME or shipped)"
type = "task"
category = "todo"
priority = "low"
points = 3
parent = "01MAGAR8JEG92DY51CMKSAEPVH"
reporter = "lognd"
created = "2026-10-09T19:05:33Z"
updated = "2026-12-25T14:42:18Z"
labels = ["no-story"]
scope = ["crates/gob-check/src/sibling_doc.rs", "crates/gob-check/src/sibling.rs"]

[[acceptance]]
text = "A repository pack loaded from `packs/NAME/` shows its source in `packs[]` of `check --json`"
bound = false
+++

A pack is a folder (D57). The document that the programs exchange says for each pack where it comes from: `packs/NAME`, or shipped with the program.

Why this text is new: The single-file pack form goes; a pack is a folder. Decided in D57 (docs/design/shared/open-points-2026-12/03-language.md#d57). The old text stands in the history of this ticket.
