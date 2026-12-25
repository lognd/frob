+++
id = "01M3AXSDB73R2KVGH468Z79R41"
title = "Read nginx and Caddy files as Keys"
type = "task"
category = "todo"
priority = "low"
points = 5
parent = "01M3AXSD8TNZP3PQVKB7EKCR7M"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:44:35Z"
aliases = ["T-6503"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/lang/_config_proxy.py (new)", "tests/fixtures/sysdesign/config-proxy/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD7WN9GJ27A1ZEMT1JYG"

[[acceptance]]
text = "A pack rule reads a directive from each, unknown syntax is Unresolved"
bound = false
+++

nginx.conf and Caddyfile yield `Key`s; Envoy YAML needs nothing.

Why this text is new: Proxy files come as `Key`s; Envoy YAML already is. Decided in D52 (docs/design/shared/open-points-2026-12/03-language.md#d52). The old text stands in the history of this ticket.
