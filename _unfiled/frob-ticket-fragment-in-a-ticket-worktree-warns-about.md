+++
id = "01M9G9W13K5Q56SPNPNAS555BH"
title = "frob ticket fragment in a ticket worktree warns about reading refs/heads/main with no statement of where the fragment file was written"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-10T15:41:37Z"
updated = "2026-12-15T15:37:59Z"
labels = ["no-criteria"]
+++

ticket fragment now emits a note naming the directory the fragment went to and that it is not the ledger, beside the trunk-ledger warning. Files: crates/frob/src/ticket/fragment_cmd.rs.
