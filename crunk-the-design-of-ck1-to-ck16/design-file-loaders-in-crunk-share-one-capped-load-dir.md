+++
id = "01M9NBSCRNYC02A23MNS9QMR7K"
title = "Design-file loaders in crunk share one capped load_dir"
type = "chore"
category = "todo"
priority = "medium"
points = 2
parent = "01M963JGH7Y2B8R40XTJFW5WA9"
reporter = "lognd"
created = "2026-12-12T14:51:21Z"
updated = "2026-12-25T14:47:37Z"
persona = "frob maintainer"
capability = "load crunk design files through one capped directory loader"
outcome_text = "Six crunk-rules loaders share one load_dir skeleton, so a cap or error-shape fix lands once."

[[acceptance]]
text = "Given more than 1000 files in a design folder, every loader caps and reports the files left out"
bound = false
+++

Each loader in crunk-rules repeats read_dir, suffix filter, sort, read, parse and problem push, and skips the file-count cap of crunk-spec (MAX_DIR_FILES). The loaders for design/pages, drawings, components, tokens and game files use one generic load_dir with that cap and the left-out message. Do not port loaders for screen, flow or content files; they go (CK1, CK7).

Why this text is new: Screen, flow and content files go and new design files come (CK1, CK2, CK7). Decided in docs/design/shared/open-points-2026-12/01-crunk.md. The old text stands in the history of this ticket.
