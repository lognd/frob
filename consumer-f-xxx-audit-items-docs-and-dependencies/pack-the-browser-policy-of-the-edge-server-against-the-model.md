+++
id = "01M1WJMD4X9V1J73F33REPG8H8"
title = "Pack: the browser policy of the edge server against the model"
type = "task"
category = "todo"
priority = "low"
points = 3
parent = "01M1WJMD2PECRZNJSZ2ZEZ45SB"
reporter = "agent"
created = "2026-09-07T00:00:00Z"
updated = "2026-12-25T01:39:47Z"
aliases = ["T-4253"]
labels = ["v1-cluster:B3d", "triage:accepted", "no-story"]
scope = ["src/frob/strata"]

[[acceptance]]
text = "A Caddyfile and a `Content-Security-Policy` header in code are read"
bound = false

[[acceptance]]
text = "The outage of KQSJFAK item 7 is a fixture"
bound = false

[[acceptance]]
text = "Each new rule has its page, one fixture that fires and one that stays silent, and a message that says what to write"
bound = false
+++

Consumer F-386 item 2 (T-4182, shell round-5): a CSP is a string in an edge-server config snippet; frob check has no gate that reads it, and frob sys audit reasons about code capabilities (may fetch_url grants) not the edge policy that would permit or deny them at runtime -- nothing connects a browser node's declared media loads to the header that actually governs them. Not fixture-testable in frob's own tree: no CSP/edge-policy config exists here.

no-story: internal engineering task in src/frob; it has no direct user-visible outcome of its own, which is carried by its parent/epic or by the release notes.
