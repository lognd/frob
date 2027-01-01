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
updated = "2027-01-01T02:30:51Z"
labels = ["no-story", "good-first"]
scope = ["crates/frob-land/src/hunk_presence.rs"]

[[acceptance]]
text = "A diff with a path containing a space or non-ASCII char is parsed to the correct path (unit test)"
bound = false

[[acceptance]]
text = "A failing git show yields an error, not an empty dropped-hunk set (unit test)"
bound = false

[[acceptance]]
text = "Given a git diff whose header path contains a space (tab-suffixed) or a non-ASCII letter, When parse_added reads it, Then the added lines are filed under the exact path (unit test)"
bound = false
+++

Source: frob-audit-core.md M1 (and frob-audit-meta.md M1). The code does both already (commits 311a4ad0c72 and 00dc9c9ea81). Left to do: the unit test of criterion 1. Files: crates/frob-land/src/hunk_presence.rs.

## Start here

Open crates/frob-land/src/hunk_presence.rs and look at the `tests` module at the bottom (`a_quoted_header_does_not_leak_lines_into_the_previous_file` is the model). First step: add a test that feeds `parse_added` a diff with `+++ b/my file.txt` followed by a tab, and one with `+++ b/café.txt`, and asserts the map key is the exact path. `parse_added` is a private fn in the same file, so no setup is needed. Criterion 2 already has its test (`a_git_failure_is_an_error_and_not_an_empty_file`).
