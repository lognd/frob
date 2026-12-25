+++
id = "01M1T07NVR9MKW4P9JFRFX8DJX"
title = "Hint: substring test where a path, route or identity needs an exact match"
type = "security"
category = "todo"
priority = "low"
points = 3
parent = "01M1QDTYTRW714S858S0TP6YWM"
reporter = "agent"
created = "2026-09-06T00:00:00Z"
updated = "2026-12-25T14:47:27Z"
aliases = ["T-3960"]
labels = ["v1-cluster:B4", "triage:accepted"]
scope = ["src/frob/gates/_cve_fingerprint_scan.py"]

[[acceptance]]
text = "`in` on a variable named path or route gives a hint"
bound = false

[[acceptance]]
text = "A substring search in free text gives nothing"
bound = false
+++

A GRL rule in the websec pack; it rests on names, so it is a hint (as SEC131 for hosts).

Why this text is new: Name-based guesses in packs must be hints; v1 gate file is dead. Decided in D54, D52, D49 (docs/design/shared/open-points-2026-12/03-language.md#d54, #d52, #d49). The old text stands in the history of this ticket.
