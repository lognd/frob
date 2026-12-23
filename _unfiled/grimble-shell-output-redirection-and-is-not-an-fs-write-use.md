+++
id = "01M9NB9ZE95QY284EE6H0PC8D0"
title = "grimble shell: output redirection (> and >>) is not an fs.write use"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:42:55Z"
updated = "2026-12-23T06:59:24Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble reports fs.write for shell file redirections"
outcome_text = "echo hi > out.txt is a denied fs.write or an Unresolved, never clean"

[[acceptance]]
text = "Given a shell function that redirects output to a file When grimble check runs with no grants Then CAP001 fs.write is reported or the node gets an Unresolved"
bound = false
+++

Repro: k() { echo hi > out.txt; printf x >> log; }. grimble check reports nothing for either redirection (only commands such as rm and tee count). Source: docs/audits/grimble-redteam-2026-12d.md
