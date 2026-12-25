+++
id = "01MAG7RMFM7E7XW2GVYN5ERSPK"
title = "Fail undersized targets and missing language in crunk"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAG7PPV3HTM9WEDP98TTVV88"
reporter = "lognd"
created = "2026-12-23T01:20:31Z"
updated = "2026-12-23T01:20:31Z"
persona = "frontend agent building a mobile screen"
capability = "crunk fails undersized targets and a missing document language"
outcome_text = "users with motor or screen-reader needs can operate the result"

[[acceptance]]
text = "Given a scene with a 20px button and no lang, when crunk check runs at T1, then LAYOUT005-style target size and the lang rule (A11Y007) are errors anchored at the nodes and cannot be waived."
bound = false
+++

M1. Depends on W1, W3. Target size already exists as LAYOUT005 (24px with spacing exemption): extend or reuse it, do not add a duplicate A11Y003. Canonical ids per section 6.1. See docs/design/crunk/research/synthesis.md sections 4 and 6; section 6 wins where it disagrees with a catalogue row.
