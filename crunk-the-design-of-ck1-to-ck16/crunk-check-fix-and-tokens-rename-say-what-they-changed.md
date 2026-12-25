+++
id = "01M9NMH86F3ZHEDN6ZARZ38RBF"
title = "crunk check --fix and tokens rename say what they changed"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M963JGH7Y2B8R40XTJFW5WA9"
reporter = "lognd"
created = "2026-12-12T17:24:11Z"
updated = "2026-12-25T14:47:35Z"

[[acceptance]]
text = "A test shows both commands naming every file and line, and `--fix` printing the applied count"
bound = false
+++

`check --fix` prints byte-range hunks with no line numbers or context and no 'applied N' line. `rename --dry-run` shows only counts, no diff and no file names. Print file, line and a diff for each change, and the number applied. Code: crates/crunk-fix, crates/crunk/src.

Why this text is new: `query` goes and `fix` is now `check --fix` (CK15). Decided in docs/design/shared/open-points-2026-12/01-crunk.md. The old text stands in the history of this ticket.
