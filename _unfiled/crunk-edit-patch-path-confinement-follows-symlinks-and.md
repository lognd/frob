+++
id = "01M8MRHC5RTGCZA1ES95X4ANSE"
title = "crunk_edit patch path confinement follows symlinks and echoes parser text of out-of-root files"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-11-29T22:59:13Z"
updated = "2026-11-30T06:35:00Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a symlinked or junction directory inside the root pointing outside, when an edit targets it, then it is refused without echoing file text."
bound = true
+++

edit.rs confines by lexical path; it must canonicalize the parent, reject non-real dirs and not echo out-of-root text. No story: audit-driven bug fix of existing crunk behaviour.
