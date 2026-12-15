+++
id = "01M9Q0YVZVHXYD13W9H8T96GM1"
title = "crunk check and fix are quadratic on a minified single-line stylesheet: 20000 rules in 670 KB take 36 s to check, 40000 take 48 s to dry-run fix"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-13T06:20:35Z"
updated = "2026-12-15T15:37:47Z"
labels = ["no-criteria"]

[[acceptance]]
text = "crunk check on a 700 KB single-line stylesheet takes no more than 2x the time of the same rules one per line"
bound = false
+++

Repro (debug build): crunk init; write styles/components/min.css as one line of N repetitions of '.cI{color:#b52318;margin:13px}'. N=5000 (164 KB): check 5.3 s, fix --dry-run 1.1 s. N=20000 (669 KB): check 35.9 s (6.8x for 4x input), fix 8.6 s. N=40000: fix 47.8 s (5.6x for 2x input). The same rule count spread over one rule per line is linear (2500 rules 1.9 s, 10000 5.7 s, 20000 10.4 s), so the cost is a per-finding or per-rule scan of the containing line (column/snippet/waiver-line lookup, e.g. crunk-rules waiver.rs and finding column computation), not the parser. Minified CSS under build output or vendored files is the common real-world shape; neither check nor fix caps line length or reports a skip. Related: TJZVH4 (snippet windowing of long lines).
