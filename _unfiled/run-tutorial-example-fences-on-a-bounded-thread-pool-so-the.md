+++
id = "01MB87S00QYQADEKCSEGSAZ969"
title = "Run tutorial example fences on a bounded thread pool so the test needs no 300 s override"
type = "task"
category = "todo"
priority = "medium"
points = 3
reporter = "lognd"
created = "2027-01-01T09:02:29Z"
updated = "2027-01-01T12:03:39Z"
labels = ["standalone", "no-story"]
scope = ["crates/frob/tests/it/tutorial.rs", ".config/nextest.toml"]

[[acceptance]]
text = "Given the tutorial fence test for frob, when it runs every topic fence, then fences run in parallel on at most 4 threads in isolated temp repos, failures name the page and line, and the nextest override is gone"
bound = false
+++

## Start here
crates/frob/tests/it/tutorial.rs every_example_fence_runs_under_the_real_tool

Standalone: test-speed fix found by CI run 53109834493
