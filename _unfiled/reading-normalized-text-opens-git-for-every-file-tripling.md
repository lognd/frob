+++
id = "01M8MGJDVM9VQATEZJY5GX5WZB"
title = "Reading normalized text opens git for every file, tripling frob check time"
type = "bug"
category = "done"
outcome = "wont-fix"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-11-29T20:39:59Z"
updated = "2026-12-16T15:06:09Z"
labels = ["no-story"]
scope = ["crates/gob-walk/**"]

[[acceptance]]
text = "Given a file with no carriage return when it is read as normalized text then no git repository is opened for it"
bound = false

[[acceptance]]
text = "Given a CRLF checkout under core.autocrlf when a finding is located then the line and column still match the LF checkout"
bound = false
+++

read_text_normalized and ContentSource::read_or_raw opened git per file in the obligation rules and sibling and tools paths (CI profile: frob check 88 s vs 22 s). Read raw bytes first and consult git only when a CR is present.
