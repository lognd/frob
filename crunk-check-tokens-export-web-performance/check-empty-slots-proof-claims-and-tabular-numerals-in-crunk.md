+++
id = "01MAG7RR9QNXTGH4EFP2JSD5RA"
title = "Check empty slots, proof claims and tabular numerals in crunk"
type = "story"
category = "todo"
priority = "medium"
points = 3
parent = "01MAG7PPV3HTM9WEDP98TTVV88"
reporter = "lognd"
created = "2026-12-23T01:20:35Z"
updated = "2026-12-23T01:20:35Z"
persona = "agent filling a dashboard"
capability = "designed empty/loading/error slots, honest proof and aligned figures are checked"
outcome_text = "the screen looks considered rather than templated"

[[acceptance]]
text = "Given a list with no empty slot, an unsourced '10,000 customers' and a numeric column in proportional digits, when crunk check runs, then STATE009, CONTENT011 and TYPE006 each report with a remedy; STATE009 and CONTENT011 are advisory."
bound = false
+++

M1. Depends on W1, W5. Section 6.2: STATE009 grade C and CONTENT011 grade O/M, so advisory until a corpus exists; CONTENT011 overlaps CRAFT009. See docs/design/crunk/research/synthesis.md sections 4 and 6; section 6 wins where it disagrees with a catalogue row.
