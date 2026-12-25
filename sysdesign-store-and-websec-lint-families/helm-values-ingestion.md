+++
id = "01M3AXSD7VDBAJ8DNVFEWSM4J3"
title = "Helm values: overlay order for Keys"
type = "task"
category = "todo"
priority = "low"
points = 5
parent = "01M3AXSD8TNZP3PQVKB7EKCR7M"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:41:08Z"
aliases = ["T-6395"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/lang/_config_helm.py (new)", "tests/fixtures/sysdesign/config-helm/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD7WN9GJ27A1ZEMT1JYG"
+++

frob:waive DOC006 reason="future-facing paths: every file named here is created by this ticket or its story scaffold, none exists on dev yet"
title: Helm values ingestion
kind: feature
tier: leaf
parent: T-SYS-SB
milestone: 0.539.0
sprint: sysdesign
points: 3
<!-- frob:waive DOC006 reason="future-facing: created by this ticket or its story scaffold" -->
scope: src/frob/lang/_config_helm.py (new), docs/modules/lang.md,
       tests/fixtures/sysdesign/config-helm/**
blocked_by: [T-SYS-B-CONFIGDOC]

Body:

SYSDESIGN-INVENTORY.md sec 2: "Helm: NOT PARSED. The 'helm' git-grep hits (22 files) are false
positives -- every one traced back is either the English word 'help'-derived or... the JS
`helmet()` middleware call-site scan for WEBSEC-family security-header checks, unrelated to
Helm charts." Genuine zero-coverage gap.

<!-- frob:waive DOC006 reason="future-facing: created by this ticket or its scaffold" -->Acceptance criteria: `frob.lang._config_helm.parse(chart_dir) -> list[ConfigDoc]` reads
`values.yaml` plus any `values-<env>.yaml` overlays, resolving the merge order Helm itself uses
(base values overridden by environment-specific files, last-wins) so downstream rules see the
same effective config Helm would render. Positive-control fixture: tests/fixtures/sysdesign/
config-helm/base-plus-override/** proving override-merge order.

no-story: internal engineering task in src/frob; it has no direct user-visible outcome of its own, which is carried by its parent/epic or by the release notes.
