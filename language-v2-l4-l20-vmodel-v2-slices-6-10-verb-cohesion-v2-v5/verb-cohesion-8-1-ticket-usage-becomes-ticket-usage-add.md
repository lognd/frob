+++
id = "01MB8SXVKNGK5VAP9081VF5S9W"
title = "verb cohesion 8.1: ticket usage becomes ticket usage add (second word is an act)"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2027-01-01T14:19:43Z"
updated = "2027-01-01T14:19:43Z"
labels = ["no-story"]
scope = ["crates/frob/src/ticket/usage_cmd.rs", "crates/frob/src/groups.rs", "docs/design/shared/cli-contract.md", "crates/gob-dev/profile.toml"]

[[acceptance]]
text = "Given a recorded ticket, When I run frob ticket usage add TICKET --input 1 --output 1, Then a usage event is appended and the ticket shows it"
bound = false

[[acceptance]]
text = "Given the old spelling, When I run frob ticket usage TICKET --input 1 --output 1, Then it is refused with a remedy naming ticket usage add"
bound = false
+++

## Start here

verb-cohesion.md section 8.1 row 'ticket usage' -> 'ticket usage add' (D2: no alias). Edit crates/frob/src/ticket/usage_cmd.rs (verb path), add a GroupDoc for 'ticket usage' in crates/frob/src/groups.rs for the breadcrumb, update cli-contract.md row, profile.toml scenario, less-common-verbs.md, then cargo dev gen all.
