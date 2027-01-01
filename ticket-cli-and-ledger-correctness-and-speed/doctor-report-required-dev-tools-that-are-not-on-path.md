+++
id = "01MA2NMH5VJVNZD6QAG16QRTD6"
title = "doctor: report required dev tools that are not on PATH (declared providers, check tools, allowed_tools) with an install hint"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "lognd"
created = "2026-12-17T18:53:35Z"
updated = "2027-01-01T15:24:38Z"

[[acceptance]]
text = "frob doctor reports a declared check tool, an allowed tool or cargo-nextest of a Rust root that is not on PATH, with an install hint (crates/frob/src/doctor_tools.rs unit tests)"
bound = true
+++

Design. Today doctor probes rustc, cargo, python, pytest, the marker-file tools (go, java, mvn, dotnet, node) and declared vitest/jest, plus git identity. It does not read the declared evidence providers (pytest, vitest, jest, dotnet), the check tools a project configures, or [evidence] allowed_tools, so a missing cargo-nextest, sccache or similar executable surfaces only as a late E-INTERNAL or refusal. Wanted: doctor (read-only) reads those declarations and lists each required executable that is not on PATH with an install hint; repair stays under init --fix and the adoption next ladder. A missing tool fails closed only where a declared evidence or check needs it. Source: lithos friction mails 20261212T215855Z, 20261215T093613Z, 20261217T023449Z (to_frob). Related: 01M9M2RG17WVCX54SN890AHWHM, 01M9GMGY3AKD20QGM9S3NAYZA9.
