+++
id = "01M9NBA1B22YWANDNCYQ81SYVN"
title = "grimble shell: variable expansion of an env var (echo $HOME) is not an env.read use"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:42:57Z"
updated = "2026-12-23T06:59:43Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble reports env.read for shell variable expansion of environment variables"
outcome_text = "echo $HOME is an env.read use or Unresolved, never clean"

[[acceptance]]
text = "Given a shell function echoing $HOME When grimble check runs with no grants Then env.read is reported or Unresolved"
bound = false
+++

Repro: k() { echo $HOME; }. grimble check reports env.read only for the env command, not for $HOME. Source: docs/audits/grimble-redteam-2026-12d.md
