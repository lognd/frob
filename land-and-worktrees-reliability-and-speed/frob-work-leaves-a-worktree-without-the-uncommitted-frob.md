+++
id = "01M9NNE7Q8GP4DPE2T52PPRCDJ"
title = "`frob work` refuses while `frob.toml` is not committed, and prints the line to commit it"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-12T17:39:59Z"
updated = "2026-12-25T14:41:08Z"
+++

Fresh scratch project: frob init writes frob.toml, .gitignore, .gitattributes but commits nothing (output never says to commit). frob work ~ID succeeds and prints 'next: frob check --ticket'; the new worktree has no frob.toml, so frob check --ticket there fails E-NO-CONFIG with remedy 'frob init', which would write a second, divergent config. work should refuse or warn when frob.toml is untracked/uncommitted, and init text should end with a commit line. Evidence: pilot docs/audits/frob-pilots-2026-12g.md finding 1.
