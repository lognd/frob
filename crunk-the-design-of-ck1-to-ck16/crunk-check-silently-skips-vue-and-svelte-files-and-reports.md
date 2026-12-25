+++
id = "01M9P1374SXM0E6T21XCPXEET7"
title = "crunk check silently skips .vue and .svelte files and reports ok"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MAG7PPV3HTM9WEDP98TTVV88"
reporter = "lognd"
created = "2026-12-12T21:03:42Z"
updated = "2026-12-23T08:48:33Z"
+++

Pilot: a Card.vue and Foo.svelte with hex colours, off-scale margins and inline styles, crunk_web pack on: check prints 'check: ok', map lists nothing, no warning that single-file components were not read. design crunk.md line 349 names Vue for A11Y. Expected: a not-analyzed warning naming the file kinds skipped, or support.
