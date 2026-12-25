+++
id = "01M3AXSD8HXYDTWRT25J4YX5HQ"
title = "Read Terraform/HCL as Keys"
type = "task"
category = "todo"
priority = "low"
points = 5
parent = "01M3AXSD8TNZP3PQVKB7EKCR7M"
reporter = "agent"
created = "2026-09-25T00:00:00Z"
updated = "2026-12-25T14:46:26Z"
aliases = ["T-6417"]
labels = ["v1-cluster:B1", "area:grimble", "triage:accepted", "milestone:0.538.0", "no-story"]
scope = ["src/frob/lang/_config_terraform.py (new)", "tests/fixtures/sysdesign/config-terraform/**"]

[[links]]
kind = "blocked-by"
target = "01M3AXSD7WN9GJ27A1ZEMT1JYG"

[[acceptance]]
text = "A pack rule fires on an open security group"
bound = false
+++

HCL files yield `Key`s such as `/resource/aws_lb/web`; unreadable expressions are Unresolved.

Why this text is new: Terraform comes as `Key`s, never as kinds of its own. Decided in D52 (docs/design/shared/open-points-2026-12/03-language.md#d52). The old text stands in the history of this ticket.
