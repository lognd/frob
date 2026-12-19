+++
id = "01MA4SS904F5QZ6DRCWEV5XSD7"
title = "grimble check: binding result never hits its cache (about 100 s of 105 s recomputed every run); cache hit on unchanged digest, then incremental/parallel binding, prune the 84 GB cache"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
reporter = "lognd"
created = "2026-12-18T14:44:33Z"
updated = "2026-12-19T00:53:15Z"
labels = ["standalone"]

[[acceptance]]
text = "An unchanged rerun of grimble check --json on this repo reuses the binding result and takes about 10 s; the log shows a binding cache hit; the shared grimble cache dir is bounded or pruned; a test covers the hit"
bound = true
+++

Standalone: lithos friction digest 2026-12-18: same cache key digest computed and stored each run but never served
