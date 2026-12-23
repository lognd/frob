+++
id = "01M9P13JD605CJZB8D87RVHNY8"
title = "SPACE001/TYPE001 miss grid-gap, scroll-margin and em/ch units (font-size: 1.1em unchecked)"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR7A1NF1GRHTX78MNW08H"
reporter = "lognd"
created = "2026-12-12T21:03:54Z"
updated = "2026-12-23T06:48:32Z"
+++

p.css pilot: grid-gap: 9px, scroll-margin: 9px and font-size: 1.1em produced no findings while gap, column-gap and rem font sizes did. Silent false negatives; either cover or document.
