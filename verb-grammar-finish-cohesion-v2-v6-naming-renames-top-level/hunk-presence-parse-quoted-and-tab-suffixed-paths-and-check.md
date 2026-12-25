+++
id = "01M7EX7YGAJDAC9AM7H3C8BAJB"
title = "hunk_presence: parse quoted and tab-suffixed paths and check the git show exit status"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAFZ4E1R8GHF1WN3K9WVJV9T"
reporter = "lognd"
created = "2026-11-15T06:10:19Z"
updated = "2026-12-25T14:42:12Z"
labels = ["no-story"]

[[acceptance]]
text = "A diff with a path containing a space or non-ASCII char is parsed to the correct path (unit test)"
bound = false

[[acceptance]]
text = "A failing git show yields an error, not an empty dropped-hunk set (unit test)"
bound = false
+++

Source: frob-audit-core.md M1 (and frob-audit-meta.md M1). The code does both already (commits 311a4ad0c72 and 00dc9c9ea81). Left to do: the unit test of criterion 1. Files: crates/frob-land/src/hunk_presence.rs.

Why this text is new: The behaviour is in hunk_presence.rs: parse_added trims the tab, commit_diff sets core.quotePath=false, read_lines errors on a failed git show (311a4ad0c72, 00dc9c9ea81). Criterion 2 has its test; no test in that file feeds a path with a space or non-ASCII letter (criterion 1). Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
