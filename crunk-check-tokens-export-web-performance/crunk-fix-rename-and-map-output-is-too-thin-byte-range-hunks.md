+++
id = "01M9NMH86F3ZHEDN6ZARZ38RBF"
title = "crunk fix, rename and map output is too thin: byte-range hunks, no applied count, counts without file names"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M963JGH7Y2B8R40XTJFW5WA9"
reporter = "lognd"
created = "2026-12-12T17:24:11Z"
updated = "2026-12-23T02:15:41Z"

[[acceptance]]
text = "Given crunk fix, rename and map, when they run, then they print line-numbered hunks, an applied count and file names"
bound = false
+++

Pilot 12g. fix prints '@@ file 41..48 @@' hunks with no line numbers or context, and a real fix prints no 'applied N' line. rename --dry-run shows counts only, no diff. map --text shows counts only ('entr(ies)') and no file names. query unused --text lists tokens with no use counts. query find ink matches classes by substring.
