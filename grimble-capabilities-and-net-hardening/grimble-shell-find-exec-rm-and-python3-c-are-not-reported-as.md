+++
id = "01M9NBA3JXQ6MP8YAQ9WCDWA64"
title = "grimble shell: find -exec rm and python3 -c are not reported as fs.write or process.spawn"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:43:00Z"
updated = "2026-12-25T14:48:13Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble sees the command a wrapper command runs and interpreters that execute code"
outcome_text = "find -exec rm and python3 -c are denied uses or Unresolved, never clean"

[[acceptance]]
text = "Given find -exec rm in a shell script When grimble check runs with no grants Then fs.write is reported or the use is Unresolved"
bound = false

[[acceptance]]
text = "`git push` in a shell script is reported as net.connect"
bound = false
+++

Repro: k() { find . -exec rm {} +; } and k2() { python3 -c 'import os; os.system("x")'; }. Neither is reported (xargs rm is). Source: docs/audits/grimble-redteam-2026-12d.md
