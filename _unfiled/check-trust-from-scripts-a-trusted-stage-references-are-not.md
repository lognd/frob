+++
id = "01M8MZAS0YCG7TGREN2EFZRD12"
title = "check --trust-from: scripts a trusted stage references are not covered by the base-ref comparison"
type = "security"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR8JEG92DY51CMKSAEPVH"
reporter = "lognd"
created = "2026-11-30T00:57:57Z"
updated = "2026-12-23T02:50:55Z"
labels = ["no-story"]
+++

A stage that runs a script from the checked tree is trusted by its declared form at the base ref, but the script content comes from the checked commit. Closing this needs hashing referenced files against the base ref, a design change. No story: internal security backlog.
