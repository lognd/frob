+++
id = "01M9NBAPCBB54KZHFCVCP330EE"
title = "grimble Python: sqlite3.connect is reported as an Unresolved net.connect and never as fs; code.interact is missed"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:43:19Z"
updated = "2026-12-23T06:58:12Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble classifies sqlite3 file databases as fs and code.interact as code.eval"
outcome_text = "sqlite3.connect('a.db') is an fs.write use and code.interact a code.eval use"

[[acceptance]]
text = "Given sqlite3.connect('a.db') When grimble check runs with no grants Then CAP001 fs.write is reported"
bound = false
+++

Repro: import sqlite3; sqlite3.connect('a.db') gives only 'unresolved net.connect', no fs.read/fs.write; import code; code.interact(local={}) gives nothing. Source: docs/audits/grimble-redteam-2026-12d.md
