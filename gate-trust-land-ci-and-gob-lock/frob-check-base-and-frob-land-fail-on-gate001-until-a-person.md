+++
id = "01M9NEPXV860M7R48ZG7YRJCN8"
title = "frob check --base and frob land fail on GATE001 until a person acknowledges the loosening"
type = "task"
category = "todo"
priority = "high"
points = 5
parent = "01M9NEN4NMB1D1AH928HNZNW45"
reporter = "lognd"
created = "2026-12-12T15:42:25Z"
updated = "2026-12-23T04:08:48Z"
persona = "the repository owner"
capability = "be the only one who can let a ticket loosen the gate"
outcome_text = "an implementing agent cannot pass by editing the configuration it is judged with"
idempotency_key = "rules-gate-w1-t5"
labels = ["no-story"]
scope = ["crates/frob-check/src/gate/**", "crates/frob/src/gate_cmd.rs", "crates/frob/src/lib.rs"]

[[acceptance]]
text = "Given a ticket branch that loosens a gate knob When frob check --ticket --base or frob land runs Then a GATE001 Error names the file, the key and the old and new value"
bound = false

[[acceptance]]
text = "Given a gate-ack event for that ticket and key written by frob gate ack from a terminal with no agent marker by a listed attester When the check runs Then the finding is listed as excepted and does not fail"
bound = false

[[acceptance]]
text = "Given frob gate ack run with an agent marker set or without a terminal When it runs Then it refuses and writes nothing"
bound = false

[[acceptance]]
text = "Given a ticket branch that only tightens gate knobs When the check runs Then there is no GATE001 finding"
bound = false

[[acceptance]]
text = "Given a gate file that cannot be read or parsed at the base or the head When the check runs Then GATE001 is a required Unresolved and never clean"
bound = false
+++

Decision doc: docs/audits/rules-gate-decision-2026-12.md (M02; pass 1 C2 and I02). Verified: land's verify_check loads the check configuration from the ticket worktree, so a head-side loosening removes findings from the head run and the ratchet sees nothing new. The decision is to detect the loosening, not to substitute base configuration (the head binary and the base configuration can disagree on knobs; frob.toml denies unknown fields). Read each gate file at the base with read_blob_at_capped as base_ci.rs does for [land], classify with gob_check::gate001::weakenings, and clear only by a gate-ack ledger event. frob gate ack is the human key: gob_cli::Presence with no reasons plus is_listed_attester. New code goes under crates/frob-check/src/gate/ and crates/frob/src/gate_cmd.rs so it does not collide with the exception-growth ticket.
