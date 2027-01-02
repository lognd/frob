+++
id = "01MBB9RKR7KR81HMRX2DM4895V"
title = "flows-v2 F4 rest: proven shortcut on E1 and explain flow crossing, unused operands, approval, reading claims"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2027-01-02T13:34:57Z"
updated = "2027-01-02T13:34:57Z"

[[acceptance]]
text = "Given a dependency claim that holds on the declared graph with premise E1, when grimble binds, then the claim is in Binding.proven_claims and explain flow says it owes no evidence; a claim with a possible edge is not"
bound = false

[[acceptance]]
text = "Given a flow, when grimble explain flow NAME runs, then it prints the crossing count, first sites and width, each allowed operand marked used or unused, the approval state and the claims that read the flow"
bound = false
+++
