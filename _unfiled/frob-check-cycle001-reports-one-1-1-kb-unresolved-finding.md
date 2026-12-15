+++
id = "01M9PYC8VAYV24XZ358BVMPZGJ"
title = "frob check CYCLE001 reports one 1.1 KB unresolved finding naming ~55 crates as a cycle, anchored at crunk-check/src/coverage.rs:1:1"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-13T05:35:28Z"
updated = "2026-12-15T15:38:04Z"
labels = ["no-criteria"]
+++

Repro: 'frob check --json --fail-on none' at the repo root (about 14 minutes here) yields 3 CYCLE001 rows in the finding set; the line is 'crates/crunk-check/src/coverage.rs:1:1: unresolved CYCLE001 possible import cycle between crates/crunk-ingest, crates/crunk-rules, ... crates/grimble-vet (needs a May import edge)', listing about 55 crates including leaf-like ones (gob-ir, frob-lease, frob-metrics). Cargo forbids crate dependency cycles, so the strongly-connected set built over May (possible) edges is a coarse over-approximation reported as a finding instead of narrowed to the one May edge that would close a cycle.
Problems: (1) the anchor is an arbitrary file at 1:1, not the edge; (2) the message is not actionable (no edge named, which is the thing that needs resolving); (3) 'frob explain CYCLE001' answers 'no rule CYCLE001' even though 'frob check' emits it, so the reader cannot reach its page from the frob product.
Also in the same run: 'crates/crunk-check/src/coverage.rs:1:1: unresolved ERR003 ERR003 has no rust detector, so ... cannot be judged' for a Rust file, which reads as a defect rather than a coverage statement.
Expected: report the minimal May edge(s) with file:line, or suppress when the cargo graph proves acyclic.
