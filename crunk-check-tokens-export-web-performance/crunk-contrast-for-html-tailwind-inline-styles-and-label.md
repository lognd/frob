+++
id = "01M963NN6KS2NW4RWHNR4QF44G"
title = "crunk: contrast for HTML/Tailwind/inline styles and label/touch-target rules (design sketch)"
type = "task"
category = "todo"
priority = "medium"
points = 8
parent = "01M963JGH7Y2B8R40XTJFW5WA9"
reporter = "lognd"
created = "2026-12-06T16:40:53Z"
updated = "2026-12-06T18:25:30Z"
+++

Design sketch (no code written; deferred over the 300-line bar).

1. Ingest: group CSS declarations into per-rule blocks (selector + declarations + span) in crunk-rules sheets, so color and background-color pair within one rule.
2. CSS same-rule contrast: for each block with both a text and a background colour, resolve via the palette (var(), alpha, opacity, as CONTRAST001/002 already do) and report below the 4.5/3 floors. Skip blocks with only one side (cascade unknown) and say so as not analyzed.
3. HTML and Tailwind: reuse the scene model: walk elements, resolve utility classes (needs node for Tailwind; else coverage note), compose inline style over class colours.
4. Label and target-size rules: A11Y label association and LAYOUT005 on the same element model, with the WCAG 2.5.8 exceptions already in crunk-layout.
5. Tests: planted violation per surface. Estimate 8 points, 600+ lines.
