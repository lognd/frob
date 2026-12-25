+++
id = "01M9NEPK2BG6RV26P5F8V3EZNN"
title = "GATE001 classifies a loosened knob in every gate file of a repository"
type = "task"
category = "todo"
priority = "high"
points = 5
parent = "01M9NEN4NMB1D1AH928HNZNW45"
reporter = "lognd"
created = "2026-12-12T15:42:14Z"
updated = "2026-12-23T04:08:49Z"
persona = "the repository owner"
capability = "see every change that makes the gate judge less, with its old and new value"
outcome_text = "a threshold, exclude, allowlist or lint level cannot drift in the change it judges"
idempotency_key = "rules-gate-w1-t4"
labels = ["no-story"]
scope = ["crates/gob-trust/src/policy/**", "crates/gob-check/src/gate001.rs"]

[[acceptance]]
text = "Given base and head texts of frob.toml that differ in check.exclude, check.fail_on, check.fail_on_unresolved, pm.done_requires, pm.changelog_exempt_types, evidence.allowed_tools or evidence.attesters When the weakenings are computed Then each loosening is reported with old and new value and each tightening is silent"
bound = false

[[acceptance]]
text = "Given grimble.toml texts where coh.callee_trivial or log.exempt gains an entry, or grimble.dup_min_tokens rises When the weakenings are computed Then each is reported"
bound = false

[[acceptance]]
text = "Given Cargo.toml workspace.lints, clippy.toml, deny.toml or typos.toml texts where a lint level drops or an allow entry is added When the weakenings are computed Then each is reported"
bound = false

[[acceptance]]
text = "Given a changed key inside a gate table that has no declared direction When the weakenings are computed Then it is reported as a weakening"
bound = false

[[acceptance]]
text = "Given a change outside the gate tables, such as a dependency added to Cargo.toml When the weakenings are computed Then nothing is reported"
bound = false
+++

Decision doc: docs/audits/rules-gate-decision-2026-12.md (M02; pass 1 I02). Verified: gob_trust::policy::PolicySnapshot flattens only the top-level roots in POLICY_ROOTS, so frob.toml keys nested under [check], [pm], [evidence] and grimble.toml keys under [coh], [log], [grimble] are invisible, and gob_check::gate001::weakenings is called only by grimble config diff. This ticket is the pure classification: a per-file table of gate roots and a direction per key (set may only shrink, set may only grow, number may only fall, number may only rise, rank), with unknown keys inside a gate table conservative. No verb or pipeline change here (the next ticket wires it). A direction generated from the ConfigTable derive is a later ticket.
