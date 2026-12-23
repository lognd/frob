+++
id = "01M9NQG979GZFSHET6B8DW10TW"
title = "grimble check recomputes the whole repo after a one-line edit (no incremental analysis)"
type = "bug"
category = "todo"
priority = "medium"
points = 8
parent = "01MAGAR0M8AB7HZV8EJHJJ1EHH"
reporter = "lognd"
created = "2026-12-12T18:16:02Z"
updated = "2026-12-23T09:02:46Z"
+++

Measured on a synthetic Rust repo (600 files, 18k fns, 4.4 MB), release build. Warm check 2.2-2.5 s. After appending one comment line to one file the next check took 48 s (about 21x), the run after was 2.5 s again. -vv shows every file re-parsed (7814 gob_languages::parse events) and the symbol graph, DUP index and coh passes rebuilt; per-rule --only runs are cheap (DUP 1 s, COH004 4.7 s debug), so the cost is whole-repo invalidation, not one rule. Fixture generator and details in docs/audits/performance-2026-12g.md.
