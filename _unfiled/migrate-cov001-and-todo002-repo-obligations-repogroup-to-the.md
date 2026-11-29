+++
id = "01M561ZF9TSJF59M2CAXW3KTP0"
title = "Migrate COV001 and TODO002 (repo:obligations RepoGroup) to the declared two-file shape"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-10-17T23:08:30Z"
updated = "2026-11-06T23:55:41Z"
labels = ["no-story"]
scope = ["crates/frob-check/**", "crates/frob-obligations/**", "changelog.d/01M561ZF9TSJF59M2CAXW3KTP0.*", "docs/reference/rules/**", "crates/frob-ack/**"]

[[acceptance]]
text = "COV001 and TODO002 are declared two-file rules; the repo:obligations RepoGroup is gone"
bound = false
+++

found while working P8VPKKP: the repo:obligations RepoGroup and Product::applicable COV001 branch are the last legacy machinery in frob-check/src/product.rs

no-story: internal engineering task in frob-check; it has no direct user-visible outcome of its own, which is carried by its parent/epic or by the release notes.
