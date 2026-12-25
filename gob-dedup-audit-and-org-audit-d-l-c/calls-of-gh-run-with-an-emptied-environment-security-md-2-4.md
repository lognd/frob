+++
id = "01M4DVX2H75D8GRGVSR93GY5TG"
title = "Calls of gh run with an emptied environment (security.md 2.4)"
type = "task"
category = "todo"
priority = "low"
points = 3
parent = "01MA2PTBG4GWBS2AMWM0FKXJZT"
reporter = "lognd"
created = "2026-10-08T13:40:34Z"
updated = "2026-12-25T14:44:37Z"
labels = ["area:crunk", "no-story"]
scope = ["crates/gob-check/src/tools.rs,crates/frob-gh/**"]
+++

Found while working ~S0S9G93: gob-exec now has EnvPolicy::Scrub and Runner::run_with_env, and only crunk-tailwind uses it. The calls of gh still inherit the whole environment; give them a list of allowed names (GH_TOKEN as an explicit Spec::env addition for gh).

no-story: internal engineering task in gob-check; it has no direct user-visible outcome of its own, which is carried by its parent/epic or by the release notes.

Why this text is new: The tool stages are done by the ticket on tools (F07 (~G9GAAN5)). Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
