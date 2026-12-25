+++
id = "01M1WJMD3WSE2YVHTWHAHHJZJ7"
title = "`pure` joins the words of promise that ask for a line in the model"
type = "task"
category = "todo"
priority = "low"
points = 1
parent = "01M1WJMD1X14Z9P76XPX0QQ0NM"
reporter = "agent"
created = "2026-09-07T00:00:00Z"
updated = "2026-12-25T14:41:08Z"
aliases = ["T-4220"]
labels = ["v1-cluster:B4", "triage:accepted", "no-story"]
scope = ["src/frob/gates/_inv.py"]
+++

Consumer F-357/H4-8 (T-4157): a controller documented 'Pure: reads world, never mutates it' is wired to a caller that applies its outputs to the same buffers it read, mutating real state despite the documented contract. A general purity/ownership rule is beyond current gates; the practical version is a frob:invariant on the caller's state at a defined checkpoint, bound to a test. Fixture-testable: mechanism is generic and partially testable with a synthetic pure-function fixture in frob's own tree; the consumer's specific attract-mode domain does not exist here.

no-story: internal engineering task in src/frob; it has no direct user-visible outcome of its own, which is carried by its parent/epic or by the release notes.
