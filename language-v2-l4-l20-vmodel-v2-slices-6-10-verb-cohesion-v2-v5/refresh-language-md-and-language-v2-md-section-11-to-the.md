+++
id = "01MAJ03DGQKXD7P366HR2B1VQR"
title = "Refresh LANGUAGE.md and language-v2.md section 11 to the code: L9, L10, double, defer, clearance are built"
type = "docs"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MA2PT6WWD7NS2KGW2ARP70E1"
reporter = "lognd"
created = "2026-12-23T17:45:05Z"
updated = "2026-12-25T10:05:15Z"

[[acceptance]]
text = "language-v2.md section 11 L9 and L10 rows state what flow_approval.rs, flow_grants.rs and MDL013 build and what remains (key, may via still refused L10)"
bound = true

[[acceptance]]
text = "LANGUAGE.md rows for double, defer (row 430), clearance required and L9 and L10 productions read built or removed, matching the code"
bound = true
+++

Audit 2026-12-23 on 59453b90a96. Section 11 says L9 PARTIAL no evidence and L10 UNBUILT, but crates/grimble-bind/src/flow_approval.rs (class flow approval, ticket 01MA5VEXCR9BQPCNGZMXKKZE1B), flow_grants.rs (FLOW011 op-against-verb, FLOW019, FLOW020) and MDL013 dated-grant exist. LANGUAGE.md row 430 still says defer planned though row 136 says removed; double is built (L18); clearance required is in mdl008.md.
