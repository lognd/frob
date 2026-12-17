+++
id = "01M8MR4ZGCA72ZCRM2PF5J1PJJ"
title = "symlink/junction escapes: dir evidence store, frob doc remap, config reads; crunk lacks big-stack main"
type = "bug"
category = "done"
outcome = "done"
priority = "low"
points = 3
reporter = "lognd"
created = "2026-11-29T22:52:27Z"
updated = "2026-12-17T23:49:09Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a symlink at evidence/, when evidence is stored, then it is refused."
bound = false
+++

Canonicalise and contain store paths; refuse symlinks and write atomically in doc remap; cap config reads with a regular-file check; wrap crunk main in on_big_stack. No story: security hardening found by the 2026-11 re-audit.
