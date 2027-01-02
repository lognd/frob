+++
id = "01MBA4S6AFX96MCK0HAEXGXK3P"
title = "grimble.toml [history] section: window, max_files_per_commit, max_units, fix_scopes_ignored"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-02T02:48:39Z"
updated = "2027-01-02T02:48:39Z"
labels = ["standalone"]

[[acceptance]]
text = "Given a grimble.toml with [history] window = 500, when grimble check reads the history window, then at most 500 transactions are read; given no [history] section, then behaviour is unchanged; given window = 0, then the check fails with a config error"
bound = false
+++

Standalone: T1 leftover of docs/design/shared/smell-litmus-research.md; no open parent ticket
