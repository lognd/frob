+++
id = "01M9NEQQPG1Q5EFZV5TH4C0KCZ"
title = "An agent can mute a whole rule with baseline adopt or a hand-added table, and land with --no-evidence"
type = "bug"
category = "todo"
priority = "high"
points = 5
parent = "01M9NEN4NMB1D1AH928HNZNW45"
reporter = "lognd"
created = "2026-12-12T15:42:51Z"
updated = "2026-12-12T15:42:51Z"
persona = "repository owner"
capability = "be asked before a rule's standing findings are muted or a ticket lands without evidence"
outcome_text = "the two cheapest ways around the check and the done guard need a person"
idempotency_key = "rules-gate-w1-t7"
scope = ["crates/gob-rules/src/baseline.rs", "crates/frob/src/baseline_cmd.rs", "crates/frob-check/src/baseline*", "crates/frob-land/src/verb.rs"]

[[acceptance]]
text = "Given frob baseline adopt run with an agent marker set or without a terminal When it runs Then it refuses and writes nothing"
bound = false

[[acceptance]]
text = "Given a head frob-baseline.toml with a rule table absent at the base and no adopt event by a listed attester When BASE001 runs Then it reports the table as growth"
bound = false

[[acceptance]]
text = "Given a rule table created by frob baseline adopt from a terminal by a listed attester When BASE001 runs Then it is clean"
bound = false

[[acceptance]]
text = "Given frob land --no-evidence run with an agent marker set or without a terminal When it runs Then it refuses and the remedy names attestation evidence"
bound = false

[[acceptance]]
text = "Given frob land --no-evidence run by a listed attester at a terminal When it runs Then it proceeds and the bypass is recorded as today"
bound = false
+++

Decision doc: docs/audits/rules-gate-decision-2026-12.md (M04, M06; pass 1 C5, C16, I07). Verified: crates/frob/src/baseline_cmd.rs has no presence check, and rules.md 6.1.2a states a brand-new table is the adopt event and is not growth, so a table typed by hand passes BASE001. The adopt verb records a ledger event; BaselineHost gains a lookup for it. Use gob_cli::Presence and is_listed_attester, the same pair attestation uses. --no-changelog, --override-base-ci and lease widening are deliberately left alone: they do not decide code quality and the coordinator uses them. In frob-land touch verb.rs only (the land-tests ticket owns land.rs).
