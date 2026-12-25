+++
id = "01M1WJMD48H4YJGA3YX3C3JG79"
title = "GUAR011 also reads files that a config file includes, and mounts"
type = "task"
category = "todo"
priority = "low"
points = 3
parent = "01M1WJMD174K541FJR85BEHX2T"
reporter = "agent"
created = "2026-09-07T00:00:00Z"
updated = "2026-12-25T14:48:54Z"
aliases = ["T-4232"]
labels = ["v1-cluster:B3d", "triage:accepted", "no-story"]
scope = ["src/frob/strata"]

[[links]]
kind = "blocked-by"
target = "01MAPTAN53F95PXW56VCGZAPZP"

[[acceptance]]
text = "An `include` that names a file which is neither in the image nor mounted is GUAR011, with both places"
bound = false

[[acceptance]]
text = "A file that a mount brings is clean, in compose and in Kubernetes"
bound = false
+++

A path that a config file names must be in the image or be mounted: `include` lines of nginx and Caddy, `volumes` of compose, `volumeMounts` of Kubernetes. Needs L09 (~CGZAPZP).

Why this text is new: D28: a pack compares files, the model gets no attribute. Decided in D28,D47 (docs/design/grimble/review-2026-12/01-decisions.md#d28, #d47). The old text stands in the history of this ticket.
