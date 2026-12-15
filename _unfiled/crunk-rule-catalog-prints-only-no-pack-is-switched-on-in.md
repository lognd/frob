+++
id = "01M9R5HDFZVR3Y36PGRJT5J6NH"
title = "crunk rule catalog prints only 'no pack is switched on in [packs]' on a freshly init'd project that is actively enforcing COLOR/SPACE/TYPE/ORG rules"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 1
reporter = "lognd"
created = "2026-12-13T16:59:51Z"
updated = "2026-12-15T15:35:02Z"
labels = ["no-story", "no-criteria"]
+++

Pilot21. After crunk init, crunk check enforces many core rules, yet crunk rule catalog --text prints a single line 'no pack is switched on in [packs]' and no rule list. A new user trying to discover rule ids reads this as 'no rules'. Expected: catalog lists the core rules (or the message says 'core rules: see crunk explain RULE / docs/reference/rules').
