+++
id = "01MBAEB9VSEAHMJ90SD19J3AR0"
title = "grimble: quantities as primitive types aligned to quartzite (types-quartzite.md QZ1 to QZ10)"
type = "task"
category = "todo"
priority = "medium"
reporter = "lognd"
created = "2027-01-02T05:35:49Z"
updated = "2027-01-02T05:35:59Z"
labels = ["grimble", "units", "standalone"]

[[links]]
kind = "relates"
target = "01MA301RE6MYFGGYAH7Q7Z90ZA"

[[links]]
kind = "relates"
target = "01MBACM33QG0VES6135RPP9RAB"

[[acceptance]]
text = "Given a model with 'age 30 s;' and 'rate 5 req/s;', when grimble check runs, then each is UNIT013 or UNIT005 with the golden text of types-quartzite.md E7/E8, and grimble fmt --fix rewrites them to '30s' and '5[req/s]' changing no other byte (QZ1)"
bound = false

[[acceptance]]
text = "Given the regolith-schema table, when a fragment row has pi = 1, then the load fails naming the row; and given '1kB' and '1KiB', then they compare equal to 1000B and 1024B exactly (QZ2)"
bound = false

[[acceptance]]
text = "Given two nodes with attr delay 1000ms and 1s, when a where claim compares them with ==, then the pair is a member; and given 5MiB against a [s] key, then UNIT002 is raised at the value instead of a dropped member (QZ3)"
bound = false

[[acceptance]]
text = "Given 'declare attr layer: int in 0..8;', when values 7 and 8 load, then 7 passes and 8 is DECL004; and given '[s] in 0ms..500ms', then UNIT014; and given '1ms..=5Ms', then UNIT012 with golden E4 (QZ4)"
bound = false

[[acceptance]]
text = "Given 'declare attr delay: [s]<u32>;' or 'declare attr delay: s;', when the model loads, then UNIT016 or MDL000 names '[s]'; and the [[attr]] rows of data/units.toml are replaced by std-pack declarations with golden E1 passing (QZ5)"
bound = false

[[acceptance]]
text = "Given 'bound rate f <= 200[msg/s];' on a flow of rate [req/s], when checked, then UNIT010 with golden E2, while 5MiB against [s] stays UNIT002 (QZ6)"
bound = false

[[acceptance]]
text = "Given 'attr ends of A + attr starts of A' over dates, when evaluated, then UNIT006 with golden E5; and given 115200Hz for a [baud] attr, then UNIT011 with golden E3 (QZ7, QZ8)"
bound = false

[[acceptance]]
text = "Given 2s.value_in(ms), when evaluated, then 2000; and given 2s.value_in(B), then UNIT002; and given a GRL twin of a quantity where claim, when run on random models with mixed units, then both agree (QZ9, QZ10)"
bound = false
+++

Standalone: owner request 2027-01-02: type system to look like quartzite, units as primitives; design amendment docs/design/grimble/types-quartzite.md
