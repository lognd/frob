+++
id = "01M9NNESN0RQQP6637FQ9AET8E"
title = "One missing runner (pytest) aborts the whole frob test; no per-framework skip, and --dry-run does not preflight runners"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR8JEG92DY51CMKSAEPVH"
reporter = "lognd"
created = "2026-12-12T17:40:19Z"
updated = "2026-12-23T03:01:28Z"
+++

Mixed Rust, TypeScript and Python scratch project with pytest not installed: frob test --base HEAD~1 --dry-run prints ok and selects pytest and vitest tests, but the real run fails E-EVIDENCE-RUNNER-MISSING 'program not found: pytest' and runs nothing, including the Rust and TS tests. No flag restricts the run to one framework (test has only --base, --all, --dry-run, --record-failures). Preflight runners in --dry-run and offer skipping an unavailable framework as Unresolved. Pilot 2026-12g finding 6.
