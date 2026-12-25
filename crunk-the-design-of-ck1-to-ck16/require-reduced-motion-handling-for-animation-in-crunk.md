+++
id = "01MAG7RNN8G11QAADS5F1K8G1Z"
title = "Require reduced-motion handling for animation in crunk"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAG7PPV3HTM9WEDP98TTVV88"
reporter = "lognd"
created = "2026-12-23T01:20:32Z"
updated = "2026-12-23T01:20:32Z"
persona = "designer agent adding animation"
capability = "animations are required to carry a reduced-motion branch"
outcome_text = "vestibular-sensitive users are not made ill"

[[acceptance]]
text = "Given a CSS animation without a prefers-reduced-motion branch, when crunk check runs, then MOTION001 fires as craft (not a never-relaxed gate) and the remedy names the media query."
bound = false
+++

M1. Depends on W1, W3. Section 6.2: the blanket reduced-motion gate is unsupported by r1 F1.8 and r2 F2.7 and WCAG 2.3.3 is AAA; ship as craft until verified. Overlaps CRAFT010, TOKEN010. See docs/design/crunk/research/synthesis.md sections 4 and 6; section 6 wins where it disagrees with a catalogue row.
