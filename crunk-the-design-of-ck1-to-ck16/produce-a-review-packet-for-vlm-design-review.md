+++
id = "01MAG7SC2A0FSVXM3HPAPA6QSA"
title = "Produce a review packet for VLM design review"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAG7PS4YKM4A5F1EQ9MPPJFE"
reporter = "lognd"
created = "2026-12-23T01:20:55Z"
updated = "2026-12-23T01:20:55Z"
persona = "calling agent doing a VLM review"
capability = "one call returns the annotated PNG, layout, tokens, a11y tree, findings and rubric"
outcome_text = "it can judge distinctiveness without crunk calling a model"

[[acceptance]]
text = "Given a screen, when review_packet runs, then the packet contains the annotated PNG with rulers, layout JSON, tokens, a11y tree, findings and rubric, with findings labelled T4 advisory."
bound = false
+++

M3. Depends on W23, W26. See docs/design/crunk/research/synthesis.md sections 4 and 6; section 6 wins where it disagrees with a catalogue row.
