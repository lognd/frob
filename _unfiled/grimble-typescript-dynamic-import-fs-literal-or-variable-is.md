+++
id = "01M9NBA8GS6Q0TETE3AEWYEFHB"
title = "grimble TypeScript: dynamic import('fs') (literal or variable) is silently not an fs use"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:43:05Z"
updated = "2026-12-23T07:00:08Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble resolves effects through dynamic import"
outcome_text = "await import('fs') then writeFileSync is a denied use or Unresolved"

[[acceptance]]
text = "Given await import('fs') followed by m.writeFileSync When grimble check runs with no grants Then CAP001 fs.write is reported, and import(variable) is Unresolved"
bound = false
+++

Repro: async function c(){ const m = await import('fs'); m.writeFileSync('a','b'); } and with const n='fs'; await import(n). Neither yields CAP001 nor Unresolved. Source: docs/audits/grimble-redteam-2026-12d.md
