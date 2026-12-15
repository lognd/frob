+++
id = "01M9NB94X3WXSGDAAFDAEWDCSE"
title = "grimble TypeScript: a function-local binding named like an import silently blinds every use of that import in the file"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-12T14:42:26Z"
updated = "2026-12-15T15:37:57Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble flags an effect through an imported module in every function of the file"
outcome_text = "a local shadow in one function never hides the same import's use in another function"
labels = ["no-criteria"]

[[acceptance]]
text = "Given a TS file that imports fs and one function declares a local const fs When grimble check runs with no grants Then the other functions' fs.writeFileSync uses are still reported CAP001 fs.write"
bound = false
+++

Repro: ts/m4.ts has import * as fs from 'fs'; function e01(){fs.writeFileSync('a','b')}; function e02(){const fs={writeFileSync(a,b){}}; fs.writeFileSync('a','b')}; function e03(){fs.writeFileSync('a','b')}. With a model granting nothing, grimble check reports no CAP001 for e01 or e03; delete e02 and both are reported. A decoy shadow is an evasion. Source: docs/audits/grimble-redteam-2026-12d.md
