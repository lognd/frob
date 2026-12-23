+++
id = "01M9NBAAY6WR5838N52DHCTPHQ"
title = "grimble TypeScript: createRequire(...)('fs'), re-exported fs bindings and setTimeout(string) are silently missed"
type = "bug"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:43:07Z"
updated = "2026-12-23T06:59:55Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble follows module aliases, re-exports and string eval sinks in TypeScript"
outcome_text = "each of these is a denied use or Unresolved"

[[acceptance]]
text = "Given a re-exported fs.writeFileSync called from another file When grimble check runs with no grants Then CAP001 fs.write is reported"
bound = false
+++

Repro: (1) const req=createRequire(import.meta.url); req('fs').writeFileSync('a','b'). (2) re.ts: export { writeFileSync as reexported } from 'fs'; m.ts: import {reexported} from './re'; reexported('a'). (3) setTimeout('alert(1)',1) is code.eval. None yields CAP001 or Unresolved. Source: docs/audits/grimble-redteam-2026-12d.md
