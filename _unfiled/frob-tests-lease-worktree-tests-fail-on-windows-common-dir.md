+++
id = "01M9H2QT2QCXTZ0593NWW74C3Z"
title = "frob-tests lease_worktree tests fail on Windows: common dir keeps a worktrees/wt/../.. path so no lease is found"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-10T22:56:14Z"
updated = "2026-12-15T15:36:26Z"
labels = ["no-criteria"]
+++

a_linked_worktree_finds_the_lease_it_holds and test_verb_runs_the_selection_and_appends_evidence_in_a_leased_worktree (crates/frob-tests/tests/it) fail on a clean 843c7e0790 (local Windows). Repo::common_dir is .git/worktrees/wt/../.. unnormalised, and lease_ticket (crates/frob-tests/src/lease.rs) finds no lease. Normalise the common dir (gob-path lexical normalize) or canonicalise before joining.
