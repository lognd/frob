+++
id = "01MA3SDVR2X7SAX1Z7WPJXA2E1"
title = "units slice 7b: pack-added unit aliases come through the table fragments"
type = "task"
category = "todo"
priority = "low"
points = 3
parent = "01MA301RE6MYFGGYAH7Q7Z90ZA"
reporter = "lognd"
created = "2026-12-18T05:19:05Z"
updated = "2026-12-18T06:13:26Z"

[[acceptance]]
text = "A pack adds unit aliases through the same table fragments as slice 1, resolved by the same alias rules (UNIT008 on collision)"
bound = false
+++

Split from units slice 7 (01MA302KSVSXQW35E2VKP4QY4Q): commit b975c955d5 shipped model-file aliases (unit NAME = [N] UNIT;) and UNIT008, but UnitTable::add_alias is only fed from the model file; no pack fragment path exists.
