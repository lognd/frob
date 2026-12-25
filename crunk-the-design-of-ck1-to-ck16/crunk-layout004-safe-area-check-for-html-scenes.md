+++
id = "01M8N1KQ11WXW6GBX3EDXEWCF8"
title = "crunk: LAYOUT004 safe-area check for HTML scenes"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01MAG7PV8Y9ANBWJRYDW7YHYY3"
reporter = "lognd"
created = "2026-11-30T01:37:47Z"
updated = "2026-12-23T08:37:38Z"
labels = ["no-story"]
+++

LAYOUT004 still reads only legacy scene.json; HTML scenes declare no safe_area so there is nothing to compare against. no-story: internal rule coverage gap, no user-visible story.
