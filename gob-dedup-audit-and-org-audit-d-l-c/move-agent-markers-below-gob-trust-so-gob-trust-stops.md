+++
id = "01M6VS2WG7D9FE1WP124SGK80K"
title = "Move AGENT_MARKERS below gob-trust so gob-trust stops depending on gob-cli"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTBG4GWBS2AMWM0FKXJZT"
reporter = "lognd"
created = "2026-11-07T19:52:04Z"
updated = "2026-12-25T14:42:34Z"
scope = ["crates/gob-trust/**", "crates/gob-cli/**"]
+++

found while working ~GYNK2NK: gob-trust (layer 3) imports gob_cli::AGENT_MARKERS (layer 7). Move the constant to a lower crate and drop the ALLOWED row in crates/gob-dev/tests/it/layering.rs.

Why this text is new: The work is still open (crates/gob-trust/src/prompt.rs imports gob_cli::AGENT_MARKERS), but the layering test has moved. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
