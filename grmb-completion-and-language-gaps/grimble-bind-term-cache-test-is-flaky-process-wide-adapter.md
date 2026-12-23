+++
id = "01M8MZASEPEK67JTZB8E5CPFTW"
title = "grimble-bind term_cache test is flaky: process-wide adapter_folds counter is read without serialising other tests"
type = "bug"
category = "todo"
priority = "low"
points = 2
parent = "01MAFWTH0FNE3NX3XFQWAMZ1SC"
reporter = "lognd"
created = "2026-11-30T00:57:57Z"
updated = "2026-12-23T08:12:50Z"
labels = ["no-story"]
+++

warm_build_reads_terms_from_cache_without_parsing asserts a zero delta of a process-wide counter, but only its own module takes SERIAL, so a parallel test that folds can fail it. Passes alone. No story: test hygiene.
