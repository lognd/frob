+++
id = "01M9NBVESDTTEZ5CGBDRPXGRP0"
title = "Crunk TOML top-level string setter shared by new, stamp and status"
type = "chore"
category = "todo"
priority = "medium"
points = 2
parent = "01M963JGH7Y2B8R40XTJFW5WA9"
reporter = "lognd"
created = "2026-12-12T14:52:28Z"
updated = "2026-12-23T02:17:52Z"
persona = "frob maintainer"
capability = "edit a crunk TOML key through one helper"
outcome_text = "set_top_string lives once in crunk edit.rs beside match_line_endings."

[[acceptance]]
text = "Given a design file with CRLF endings When status, stamp or new rewrites a key Then line endings and decor are preserved via the one helper"
bound = false
+++

Copies: crates/crunk/src/new.rs:361 rename_source, stamp.rs:146 set_content_hash, status.rs:123 set_status. Each parses DocumentMut, copies decor, assigns, then match_line_endings (edit.rs:370). Proposed: set_top_string(text,key,val) in crunk edit.rs.
