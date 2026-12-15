+++
id = "01M9PYCZRVS1VCQ543FPW1TY6K"
title = "Crashed claim-eviction recovery (complete_crashed_eviction) and evict_batch are built and tested but never called, so a crash between delete and record strands the ticket in-progress"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-13T05:35:51Z"
updated = "2026-12-15T15:38:51Z"
labels = ["no-criteria"]
+++

docs/design/frob/distributed-tickets.md section 4.5 step 4 says a crash between steps 2 and 3 leaves 'in-progress, branch absent, parked ref present' and 'every sync recognises that state and completes step 3 (Workspace::complete_crashed_eviction, built on needs_completion and read_park_record)'.
Evidence: grep -rnw complete_crashed_eviction crates finds only the definition (crates/frob-worktree/src/claim_evict.rs:158) and tests/it/claim_evict.rs; no code in frob/src, frob refresh, work, doctor or next calls it. needs_completion is called only from that method. Likewise evict_batch (crates/frob-worktree/src/evict.rs:666) has no caller outside tests/it/evict.rs.
Other test-only public items from a name scan (no non-test reference): frob_lease with_agent, with_change_reader, with_clock (likely test builders); frob_evidence bypass_reason, capture_args, register_mut; frob_ledger brief_with, index_rebuilds, with_redaction. Worth checking each is either wired or marked test-only.
Fix: call complete_crashed_eviction from the sync/refresh path (and work --next / doctor) for each in-progress ticket, or delete the claim and update the design doc; wire or remove evict_batch.
