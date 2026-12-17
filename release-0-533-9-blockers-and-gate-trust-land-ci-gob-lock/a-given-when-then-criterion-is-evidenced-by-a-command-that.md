+++
id = "01M9NENX43ECY70CDR03RAQ271"
title = "A Given/When/Then criterion is evidenced by a command that ran no test, or by a file"
type = "bug"
category = "done"
outcome = "fixed"
priority = "high"
points = 3
parent = "01M9NEN4NMB1D1AH928HNZNW45"
reporter = "lognd"
created = "2026-12-12T15:41:51Z"
updated = "2026-12-15T15:33:03Z"
persona = "coordinator landing agent tickets"
capability = "trust that an evidenced behavioural criterion was exercised by a test"
outcome_text = "cargo --version or a committed file can no longer close a behavioural criterion"
idempotency_key = "rules-gate-w1-t2"
labels = ["no-criteria"]
scope = ["crates/frob-evidence/**"]

[[acceptance]]
text = "Given a criterion in Given/When/Then form on a story, bug or security ticket whose only evidence is a command record with no executed-test count When the close guard runs Then criteria_evidenced refuses and names the criterion"
bound = false

[[acceptance]]
text = "Given the same criterion whose only evidence is a file record When the close guard runs Then criteria_evidenced refuses"
bound = false

[[acceptance]]
text = "Given the same criterion with a passing test-provider record of at least one executed test, or an attestation When the close guard runs Then it passes"
bound = false

[[acceptance]]
text = "Given a free-form criterion bound to file evidence When the close guard runs Then it passes as it does today"
bound = false

[[acceptance]]
text = "Given the refusal When it is rendered Then the remedy names frob test and the [evidence] report_fields entry that gives a command an executed-test count"
bound = false
+++

Decision doc: docs/audits/rules-gate-decision-2026-12.md (M19; pass 1 C3). Verified: capture_command in crates/frob-evidence/src/provider.rs records test_count None when the tool declares no report field, so exit 0 alone is the evidence, and Provider::File hashes any committed file. The fix is in the done guard (done.rs, guard.rs), not in capture: records stay as they are, the guard decides what a behavioural criterion needs. goway and cargo-nextest-through-command stay valid once report_fields names their count. Relevance of the executed tests to the diff is a later ticket (M20).
