+++
id = "01M9R5PJ9Y40SNB0SEHK8D5ETZ"
title = "SQL101/SQL103 match call source text by regex: variable-bound queries, executemany, F/rf prefixes are missed"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-13T17:02:40Z"
updated = "2026-12-15T15:35:09Z"
labels = ["no-criteria"]
+++

SQL101 and SQL103 (packs/grimble-websec/rules/SQL101.grl, sql/SQL103.grl) match with a regex on the call source text (c.code ~ /execute\(\s*f.../), not on the parsed argument, so they miss equivalent injectable shapes. Probe (python, grimble-websec enabled, grimble check):
a: cur.execute(f'SELECT .. {x}') -> SQL101 fires.
b: q = f'SELECT .. {x}'; cur.execute(q) -> NOT flagged.
c: cur.executemany(f'SELECT .. {x}', []) -> NOT flagged (callee name must equal execute).
d: cur.execute(F'SELECT .. {x}') -> NOT flagged (uppercase prefix).
e: cur.execute(rf'SELECT .. {x}') -> NOT flagged (rf prefix).
f: cur.execute('SELECT .. ' + x) -> SQL103 fires.
Only the literal-in-call-argument spelling is caught; the common two-step form with a variable-bound query is silently clean. It should be judged on the parsed argument expression (f-string node, binary op, .format call, following a single local assignment), not on call text. About 23 websec/sysdesign .grl rules use c.code or c.text regexes (SQL101-104, ROUTE101-107, SEC101-104, PII101-103, COMPLY101, WEBPERF202-204, STORE103-105) and likely share the gap class; the pack doc should state the limitation.
