---
id: waivers
title: Waive a rule with a reviewed reason
status: built
next: gates | Hold the line on findings
defs: 9bfc9eb776e2b5c8
---

A bug, incident or security ticket (`[pm.evidence] waiver_review`) closes under `--no-regression` or `--no-evidence` only after a reviewer agent judged that waiver: `frob ticket evidence waive TICKET --scope regression --kind KIND --reason TEXT --review` (`--scope evidence` for `--no-evidence`, with no `--kind`). The reviewer is listed in `[evidence] reviewer_agents` at the base ref and did not write the change; it answers whether the kind is right, whether what was done instead is cited and whether a cheaper honest fix exists. Use the same `--reason` at the close; a thin reason is `E-EVIDENCE-WAIVER-REASON`, and a waiver nobody reviewed is `E-DONE-WAIVER-UNREVIEWED`. You cannot approve your own waiver.

Next, hold the line on findings.
