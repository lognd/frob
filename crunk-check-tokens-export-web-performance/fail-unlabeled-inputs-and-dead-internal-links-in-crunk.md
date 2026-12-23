+++
id = "01MAG7RPRV4A9199BQM79PZZ9K"
title = "Fail unlabeled inputs and dead internal links in crunk"
type = "story"
category = "todo"
priority = "medium"
points = 3
parent = "01MAG7PPV3HTM9WEDP98TTVV88"
reporter = "lognd"
created = "2026-12-23T01:20:33Z"
updated = "2026-12-23T01:20:33Z"
persona = "agent generating a signup flow"
capability = "unlabeled inputs and dead internal links fail the check"
outcome_text = "forms work with assistive tech and nobody lands on a 404"

[[acceptance]]
text = "Given a placeholder-only input and a link to a missing screen, when crunk check runs, then FORM001 and LINK001 both fail with fix guidance."
bound = false
+++

M1. Depends on W1, W3. Overlaps A11Y001/STATE003 for labels. See docs/design/crunk/research/synthesis.md sections 4 and 6; section 6 wins where it disagrees with a catalogue row.
