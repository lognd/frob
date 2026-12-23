+++
id = "01M9NMGR5R6MNS1ERN94A2NCW7"
title = "crunk has no baseline or changed-only mode; --base and --ticket-scope are inert and undocumented as such"
type = "task"
category = "todo"
priority = "high"
points = 5
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-12T17:23:54Z"
updated = "2026-12-23T11:23:59Z"

[[acceptance]]
text = "Given a legacy site with existing errors, when crunk check runs with a baseline, then only findings not in the baseline are reported"
bound = false
+++

Pilot 12g. A messy legacy site gives 50-56 errors at once, so the gate cannot be adopted. check --base and --ticket-scope echo 'no rule diffs yet'; docs/guides/crunk.md says 'as for grimble check' with no hint. --base nosuchref and a non-git dir give no error. Needs a baseline file or ratchet, and honest docs/errors until then.
