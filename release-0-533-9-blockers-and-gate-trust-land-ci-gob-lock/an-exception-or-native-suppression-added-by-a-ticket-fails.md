+++
id = "01M9NEQAMZD198KTHS80VJVA3Z"
title = "An exception or native suppression added by a ticket fails the check until a second party reviews it (EXC018)"
type = "task"
category = "todo"
priority = "high"
points = 8
parent = "01M9NEN4NMB1D1AH928HNZNW45"
reporter = "lognd"
created = "2026-12-12T15:42:38Z"
updated = "2026-12-23T04:08:34Z"
persona = "the repository owner"
capability = "know that no finding was silenced by the agent that caused it"
outcome_text = "fixing the code is cheaper for an agent than suppressing the finding"
idempotency_key = "rules-gate-w1-t6"
labels = ["no-story"]
scope = ["crates/frob-obligations/**", "crates/frob-check/src/exception_growth.rs"]

[[acceptance]]
text = "Given a ticket diff that adds a frob:accept, grimble:accept or crunk:waive directive, an allow or expect attribute, or an ignore attribute on a test When frob check --ticket --base runs Then EXC018 fires at each added site and names the rule or lint it silences"
bound = false

[[acceptance]]
text = "Given a review event on the ticket that names the site and was written outside the leased worktree When the silenced rule is of exact nature Then EXC018 is cleared at that site"
bound = false

[[acceptance]]
text = "Given the silenced rule is of heuristic nature When the review event was not written by a listed attester at a terminal with no agent marker Then EXC018 stays"
bound = false

[[acceptance]]
text = "Given a suppression present at the base whose lines only moved When the check runs Then there is no EXC018 finding"
bound = false

[[acceptance]]
text = "Given a ticket diff that only removes exceptions When the check runs Then there is no EXC018 finding"
bound = false
+++

Decision doc: docs/audits/rules-gate-decision-2026-12.md (M07; pass 1 I03, C14, C15). Verified counts in crates/: 285 allow or expect attribute lines outside tests directories, 244 accept or waive directives; frob:accept needs only a 15 character reason and frob ack. The subject is the set difference of exception sites between base and head, keyed by file, enclosing symbol and silenced id, so a moved line is not growth; use the parsed directive scan and the native-suppression reader in frob-obligations (native.rs), not a text pattern. Clearance reuses the review event of frob accept-review. Exact rules take the separation key (any party that is not the lease holder), heuristic rules take the human key, as rules.md 6.1.4 already states for waivers. Related open tickets that widen what the native reader sees and are not duplicated here: 01M... handles ~6F9TWTE, ~EV82Z3G, ~8XNV0XV. EXC008 and EXC012 as designed in rules.md 10.6 are wave 2.
