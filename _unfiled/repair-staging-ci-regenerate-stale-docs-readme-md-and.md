+++
id = "01MB894EJTZ6NGEVKQ9MJF8ABV"
title = "Repair staging CI: regenerate stale docs/README.md and tutorial MANIFEST, split two COH001 ledger tests"
type = "chore"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2027-01-01T09:26:13Z"
updated = "2027-01-01T12:12:26Z"
labels = ["no-story", "standalone"]
scope = ["crates/frob-ledger/src/id.rs", "crates/frob-ledger/src/privacy.rs", "docs/README.md", "docs/tutorial/MANIFEST.toml"]

[[acceptance]]
text = "Given the staging gen step, When cargo dev gen all --check runs, Then 0 generated files are stale"
bound = true

[[acceptance]]
text = "Given frob check, When it scans frob-ledger id.rs and privacy.rs tests, Then no COH001 finding is raised"
bound = true
+++

## Start here
Run cargo dev gen all and commit the regenerated docs; split minted_ids_are_distinct_canonical_and_increasing (id.rs) and placeholders_and_embedded_similar_names_are_not_home_paths (privacy.rs) into two single-job tests each.

Standalone: standalone CI repair of generated files and two COH001 test fns
