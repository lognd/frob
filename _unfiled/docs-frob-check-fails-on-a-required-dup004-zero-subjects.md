+++
id = "01M9NZPWYJHSZQGZVGK28TKCKE"
title = "docs: frob check fails on a required DUP004 zero-subjects once grimble.toml exists in a repo with no parsed functions; README and DUP004 page say it passes"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-12T20:39:29Z"
updated = "2026-12-17T18:58:35Z"
labels = ["docs-audit", "no-criteria"]
scope = ["docs/reference/rules/DUP004.md", "README.md", "docs/guides/grimble.md"]

[[acceptance]]
text = "README or the grimble guide says that adding grimble.toml to a repo with no functions in a parsed language makes frob check exit 1 on DUP004 zero-subjects (required unresolved), and names the remedy"
bound = false

[[acceptance]]
text = "docs/reference/rules/DUP004.md no longer claims the rule is never Unresolved without saying when zero subjects is required-unresolved, or the rule stops failing the gate on an empty repo"
bound = false
+++

Reproduce: repo with only .css and a function-less .py, run frob init, grimble init, frob check --text. Exit 1, E-NEGATIVE, 6 unresolved (1 required): DUP004 examined zero subjects; it is flagged must_measure. Removing grimble.toml passes. README says a fresh check passes and unresolved does not fail the gate.
