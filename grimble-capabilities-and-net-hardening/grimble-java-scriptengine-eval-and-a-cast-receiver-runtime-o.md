+++
id = "01M9NBAWZ5YW42WS3X43EEDGY6"
title = "grimble Java: ScriptEngine.eval and a cast receiver ((Runtime) o).exec are silently missed"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:43:26Z"
updated = "2026-12-23T06:56:03Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble reports code.eval and process.spawn in Java through casts and script engines"
outcome_text = "these calls are denied uses or Unresolved"

[[acceptance]]
text = "Given ((Runtime) o).exec(cmd) When grimble check runs with no grants Then CAP001 process.spawn is reported or Unresolved"
bound = false
+++

Repro: javax.script.ScriptEngine e=null; e.eval("1"); and Object o=Runtime.getRuntime(); ((Runtime) o).exec("ls"). Neither yields CAP001 (var r=Runtime.getRuntime(); r.exec is caught). Source: docs/audits/grimble-redteam-2026-12d.md
