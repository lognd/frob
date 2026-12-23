+++
id = "01M9PV60KDTKRXX48V4ZFPG874"
title = "Python detector does not see sqlite3 as fs use, so CAP002 errors on a correct fs grant and grimble shrink proposes deleting it"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR0M8AB7HZV8EJHJJ1EHH"
reporter = "lognd"
created = "2026-12-13T04:39:37Z"
updated = "2026-12-23T09:12:29Z"
+++

Repro: store.py uses sqlite3.connect(path) and conn.execute; node store has may fs.read("links.db") and may fs.write("links.db"). grimble check: error CAP002 'node/store grants fs.read but no use of it is observed' and the same for fs.write; grimble matrix lists declared-unused; grimble shrink proposes removing both grants. Adding a plain open("links.db","w") in the same file makes the grants count. grimble doctor says python fs.read/fs.write are lexical. Expected: sqlite3.connect (file path) counted as fs.read+fs.write, or the CAP002 message says the adapter cannot see database libraries and there is no error-level path to keep the grant. Also urllib.request.urlopen("https://"+url) is only Unresolved net.connect (fine).
