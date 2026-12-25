+++
id = "01MAG7S0A6F9FE67E55H9PHX4R"
title = "Complete the floor accessibility rules in crunk"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAG7PPV3HTM9WEDP98TTVV88"
reporter = "lognd"
created = "2026-12-23T01:20:43Z"
updated = "2026-12-23T04:08:31Z"
persona = "accessibility reviewer of a crunk site"
capability = "the WCAG 2.2 AA floor is checked at the right tiers"
outcome_text = "conformance claims rest on checks that report not_run when unproven"

[[acceptance]]
text = "Given each seeded defect, when run at its tier, then it fails; and at a lower tier it reports not_run, never pass."
bound = false
+++

M2. Depends on W7. Use canonical A11Y ids from section 6.1 (focus-not-obscured is the unsourced A11Y016, verify at WCAG). Covers ARIA misuse, image alt, dragging alternative, auth, CVD001 (advisory, no threshold in any run), TABLE001 (grade B), LAYOUT006, STATE008. See docs/design/crunk/research/synthesis.md sections 4 and 6; section 6 wins where it disagrees with a catalogue row.
