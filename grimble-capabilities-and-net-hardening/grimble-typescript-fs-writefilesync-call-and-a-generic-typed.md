+++
id = "01M9NBAD41674JHT3F65VBRZ3E"
title = "grimble TypeScript: fs.writeFileSync.call(...) and a generic-typed module parameter are silently missed"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:43:09Z"
updated = "2026-12-23T07:00:20Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble resolves calls through Function.prototype.call and typed parameters"
outcome_text = "these calls are denied uses or Unresolved"

[[acceptance]]
text = "Given fs.writeFileSync.call(fs,'a','b') When grimble check runs with no grants Then CAP001 fs.write is reported"
bound = false
+++

Repro: fs.writeFileSync.call(fs,'a','b'); function f<T extends typeof fs>(m:T){ m.writeFileSync('a','b'); }; Deno.writeTextFileSync('a','b'). Reflect.apply and (0,fs.writeFileSync)() are caught, these are not. Source: docs/audits/grimble-redteam-2026-12d.md
