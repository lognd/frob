+++
id = "01MA2TPWZ5E56T41SRHCF7Q9A1"
title = "verb cohesion V1 and V6: one flag vocabulary (--reason, --out, --all, --only, --dry-run) and the shared-verbs comparison test"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-17T20:22:15Z"
updated = "2026-12-18T07:22:58Z"

[[acceptance]]
text = "One table-driven test in crates/frob/tests/it/shared_verbs.rs compares shared verbs and flags across frob, grimble and crunk"
bound = true

[[acceptance]]
text = "The three products spell each shared idea one way: the retired spellings (--note, --store, --all-stale, --print, --rule, --mcp, --no-cache) are absent, enforced by retired_flag_spellings_do_not_return; flag sets that still differ per verb are frozen by the FROZEN table of shared_verbs.rs (amended: shipped commits 726e0be91c and c542533a2f record that freeze as the design decision)"
bound = true
+++

Records the verb cohesion V1 flag-vocabulary refactor and the V6 shared-verbs test (docs/design/shared/verb-cohesion.md), whose code cited ids that were never filed.
