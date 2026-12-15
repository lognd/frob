+++
id = "01M9PV5Y8FWR8WG61S3AQX4W3M"
title = "frob plan --from-design --apply: task parented to the epic not its scenario story, scope seeded empty, story acceptance not per arm (differs from pm-and-releases 10.5)"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-13T04:39:35Z"
updated = "2026-12-15T15:33:58Z"
labels = ["no-criteria"]
+++

Pilot repro (C:/t/pilot5/shortener): scenario shorten has arms duplicate and ok, impl system.persists for shorten has handler="src/shortener/store.py::put" and verified_by. Remove its verified_by so it is unplanned, run frob plan --from-design --apply. Result: task ~EKX3G8P parent is the goal epic (epic children list the story and task side by side), expected parent = scenario story per docs/design/frob/pm-and-releases.md 10.5. Every ticket has scope [] although docs say scope is seeded from the realization and verified_by files. Story acceptance is one generic line 'Given the scenario shorten is set up, when it runs, then it reaches its terminal' instead of one Given/When/Then per arm (duplicate, ok). The dry-run text line 'propose epic goal/... ' also prints a trailing space and no title.
