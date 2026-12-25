+++
id = "01M9NPRJ3Y00TK1NKGQGWVT437"
title = "Write rule pages for the audit-planned rule ids COV010, DEAD002, DOC008, DOC010, ERR004, INV003, LARGE002, TESTQ004, TESTQ005, TESTQ006"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR3ZBT5YTTR9D02X288FF"
reporter = "lognd"
created = "2026-12-12T18:03:08Z"
updated = "2026-12-25T14:46:15Z"
idempotency_key = "rules-gate-audit-planned-ids"

[[acceptance]]
text = "COV010, DEAD002, ERR004, INV003, TESTQ004, TESTQ005 and TESTQ006 are each a rule or gone from the pages; LARGE002 is `A3PQ5F4`"
bound = false
+++

These ids are named in docs/audits/rules-gate-pass1-2026-12.md, rules-gate-pass2-2026-12.md and rules-gate-decision-2026-12.md as proposed rules with no detector yet. They are listed as planned in crates/frob/tests/siblings/docs_rule_ids.allow; implement each rule (or retire the id) and delete its allow entry.
