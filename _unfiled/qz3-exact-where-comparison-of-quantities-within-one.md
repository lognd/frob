+++
id = "01MBAHJBT9E1GMDQBPF38TYPB6"
title = "QZ3: exact where comparison of quantities within one dimension and kind (types-quartzite Q9)"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MBAEB9VSEAHMJ90SD19J3AR0"
reporter = "lognd"
created = "2027-01-02T06:32:07Z"
updated = "2027-01-02T06:32:07Z"

[[acceptance]]
text = "Given a where claim with = over attr values 1000 ms and 1 s, when the claim is lowered, then the pair is a member"
bound = false

[[acceptance]]
text = "Given the orders < and <= over quantities in mixed units, when lowered, then they compare exactly and never give where-not-number"
bound = false

[[acceptance]]
text = "Given attr values of different dimension (5 MiB against 1 s) or of different kind, when lowered, then the member is kept and undecided with a message in here/wants/got/fix/see form, never dropped and never false"
bound = false

[[acceptance]]
text = "Given 99.9% and 99.90%, when compared, then they are equal and each prints as written"
bound = false
+++

Where claims compared printed text for = and != and f64 for < and <=, so 1000 ms = 1 s was false. Compare quantities exactly after scaling; an unequal dimension or kind leaves the member undecided with a here/wants/got/fix/see message; the written precision is kept and never rounded.
