+++
id = "01M9GZPNJ2BSX37PBMYKD42ZNN"
title = "frob-land test advance_moves_an_unchecked_out_base_by_cas_despite_the_primary_index_lock fails on 843c7e0790 (Windows, local)"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-10T22:03:11Z"
updated = "2026-12-15T15:35:13Z"
labels = ["no-criteria"]
+++

Fails in crates/frob-land/src/land.rs tests on a clean checkout of 843c7e0790 (baseline run with cargo test -p frob-land --lib). Also a_detached_worktree_vanishes_at_once_and_its_leftover_is_swept and land_opens_each_repository_once fail only under full parallel load and pass alone: load-sensitive. CI on Windows is the arbiter; investigate the CAS advance with a primary index lock held.
