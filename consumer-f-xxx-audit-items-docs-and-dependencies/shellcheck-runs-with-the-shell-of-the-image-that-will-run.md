+++
id = "01M1WJMD4F17WBERSCHDHZ6KRV"
title = "shellcheck runs with the shell of the image that will run the script"
type = "task"
category = "todo"
priority = "low"
points = 2
parent = "01M1WJMD174K541FJR85BEHX2T"
reporter = "agent"
created = "2026-09-07T00:00:00Z"
updated = "2026-12-25T14:49:02Z"
aliases = ["T-4239"]
labels = ["v1-cluster:B4", "triage:accepted", "no-story"]
scope = ["src/frob/strata"]

[[links]]
kind = "blocked-by"
target = "01MAPT9FBZMJEFT3B9TG9GAAN5"

[[links]]
kind = "blocked-by"
target = "01MAPTAN53F95PXW56VCGZAPZP"

[[acceptance]]
text = "A script that runs in an image with busybox is checked with that dialect, one in Debian with its own"
bound = false

[[acceptance]]
text = "A script that no deployment file runs is checked with the shell its first line names"
bound = false
+++

When a deployment file runs a script in an image whose shell is busybox or dash, the bound shellcheck gets that dialect (`-s`). The image comes from the `Key`s of the deployment file. Needs L09 (~CGZAPZP) and F07 (~G9GAAN5).

Why this text is new: D28, FL20: the image stands in the deployment files, the linter is a check tool. Decided in D28,D47,FL20 (docs/design/grimble/review-2026-12/01-decisions.md#d28, #d47; docs/design/shared/open-points-2026-12/04-frob.md#fl20). The old text stands in the history of this ticket.
