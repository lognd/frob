+++
id = "01MB9NAWB6DXXJKYH8XH7A39AR"
title = "gob-symbols: per-unit field read/write and method-receiver access facts resolved to an owning module (Rust first)"
type = "task"
category = "todo"
priority = "medium"
points = 5
reporter = "lognd"
created = "2027-01-01T22:18:41Z"
updated = "2027-01-01T22:18:41Z"
labels = ["no-story", "standalone"]

[[acceptance]]
text = "Given a Rust fixture method that reads another type's fields more than its own, when symbols are extracted, then the per-unit access facts record each field read/write and receiver access with the owning module."
bound = false
+++

COH005 (01MB9EGCWG5BJZZ8EYPWNPR9BV) needs LAA = own-module accesses / all accesses per unit (smell-litmus-research.md 3.7). gob-symbols has CallSite/Receiver but no field-access facts; field_writes.rs is a lexical C# scan for UNITY004 only. Add per-unit field reads/writes and receiver accesses resolved to an owning module, with tests. Rust first.

Standalone: planned by smell-litmus-research.md section 3.7 blocker for COH005
