+++
id = "01M9P03PGCYY099GZ1Y6M0R44J"
title = "grimble: TypeScript remote import, Deno and Bun runtimes, and common third-party spawn/db clients give no finding"
type = "bug"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T20:46:30Z"
updated = "2026-12-23T07:19:34Z"
labels = ["grimble", "redteam"]

[[acceptance]]
text = "import 'https://..' and import('https://..') report net.connect or code.eval; Deno.run, Deno.readTextFile, Bun.spawn map to process.spawn and fs.read"
bound = false

[[acceptance]]
text = "execa, shelljs, open, ky, pg, better-sqlite3 and worker_threads Worker have vocabulary entries or an unknown-callee unresolved"
bound = false
+++

Also (0,eval)(s) and setTimeout(string) are silent. Measured 12h: t13, t24, t25, t27, u11-13, u36, u41, u42, u44, u50-52.
