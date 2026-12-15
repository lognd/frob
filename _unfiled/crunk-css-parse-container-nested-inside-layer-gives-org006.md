+++
id = "01M9NMGJPVA6P3JXZVMFNB6J9H"
title = "crunk CSS parse: @container nested inside @layer gives ORG006, then COLOR002 blames other files"
type = "bug"
category = "done"
outcome = "fixed"
priority = "high"
points = 5
reporter = "lognd"
created = "2026-12-12T17:23:49Z"
updated = "2026-12-15T15:38:22Z"
labels = ["no-criteria"]
+++

Pilot 12g. Repro: @layer components { .d { color: red; } @container (min-width: 400px) { .d { padding: 14px; } } } .d2 { transition: all .3s; }. ORG006 'css syntax error at line 1' (the block start, not the real line). @layer alone, @container alone and @media inside @layer all parse. Side effect: COLOR002 becomes unresolved with 'definition set is incomplete (N file(s) failed to ingest)' and blames var(--space-9) uses in other files. Fix the parse, report the true line, and do not cascade one failed file onto unrelated files.
