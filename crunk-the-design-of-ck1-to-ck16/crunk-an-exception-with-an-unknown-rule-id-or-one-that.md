+++
id = "01M9NMHGYF58T5TQHNV1PX4EAY"
title = "crunk: an exception with an unknown rule id, or one that matches nothing, is reported"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MAG7PPV3HTM9WEDP98TTVV88"
reporter = "lognd"
created = "2026-12-12T17:24:20Z"
updated = "2026-12-25T14:41:08Z"
+++

Pilot 12g. crunk:waive NOPE999 reason=... does nothing and says nothing. A waiver that no longer matches any finding is never flagged. Missing reason gives WAIVE001 correctly. Add a WAIVE rule for unknown ids and unused waivers.
