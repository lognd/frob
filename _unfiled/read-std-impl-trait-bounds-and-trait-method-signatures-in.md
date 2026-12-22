+++
id = "01MADCYBYJGABF88PJFFRECCFM"
title = "Read std impl-Trait bounds and trait method signatures in signature facts"
type = "task"
category = "todo"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-21T22:53:18Z"
updated = "2026-12-22T00:47:05Z"
labels = ["standalone"]

[[acceptance]]
text = "signature facts read std impl-Trait bounds and trait method signatures; FLOW011 frob_hosts_crunk no longer type-unresolved for those callees"
bound = false
+++

Standalone: ci required stays red on 18 required-unresolved findings; FLOW011 frob calls crunk is blocked by signatures the index cannot read (impl Trait of std traits, trait methods)
