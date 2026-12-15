+++
id = "01M9PTHMMR312WJ9QRJ3YQ0JKP"
title = 'crunk check ignores inline style="" attributes and <style> blocks in HTML, silently (TSX style props are checked)'
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-13T04:28:30Z"
updated = "2026-12-15T15:33:06Z"
labels = ["no-criteria"]
+++

Repro: crunk init; add [packs] crunk_web=true. inline.html: <style>.x{color:#123456;margin:7px}@font-face{font-family:Y;src:url(y.woff2)}</style> and <p style="margin:7px;color:#654321">. crunk check reports nothing for COLOR001, SPACE001 or WEBPERF108 on inline.html (the same literals in src/Page.tsx style={{}} and in .css files are flagged). No 'not analyzed' warning either. Expected: check them, or warn that HTML styles are not read.
