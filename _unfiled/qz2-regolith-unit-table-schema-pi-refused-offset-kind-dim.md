+++
id = "01MBAMHKNS34XDWD3WJMPPR6E8"
title = "QZ2: regolith unit-table schema (pi refused, offset, kind dim, kind_op add/sub/mul/div, bit base with B = 8 bit, y z a f p T P prefixes, ppm) (types-quartzite Q7)"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MBAEB9VSEAHMJ90SD19J3AR0"
reporter = "lognd"
created = "2027-01-02T07:24:08Z"
updated = "2027-01-02T07:24:08Z"

[[acceptance]]
text = "Given a unit table, when a row has pi = 1 then load is refused with its line, when kB and KiB are read then 1kB == 1000B and 1KiB == 1024B, and a linear regolith fragment loads unchanged"
bound = false
+++

Given a unit table in regolith's schema, when it loads, then pi must be 0 (a pi = 1 row is refused with its line in here/wants/got/fix/see form), offset and kind dim are read, kind_op ops spelled add sub mul div load (+ - still accepted), bit is the size base with B = 8 bit and si,binary prefixes so 1kB == 1000B and 1KiB == 1024B, the prefixes y z a f p T P exist, and ppm is 1e-6; m is never a minute, prefixes are case-sensitive, a whole symbol shadows its prefix split, and c d da h are not prefixes.
