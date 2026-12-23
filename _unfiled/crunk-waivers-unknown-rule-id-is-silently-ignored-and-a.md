+++
id = "01M9NMHGYF58T5TQHNV1PX4EAY"
title = "crunk waivers: unknown rule id is silently ignored and a stale waiver is never reported"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MAG7PPV3HTM9WEDP98TTVV88"
reporter = "lognd"
created = "2026-12-12T17:24:20Z"
updated = "2026-12-23T08:50:54Z"
+++

Pilot 12g. crunk:waive NOPE999 reason=... does nothing and says nothing. A waiver that no longer matches any finding is never flagged. Missing reason gives WAIVE001 correctly. Add a WAIVE rule for unknown ids and unused waivers.
