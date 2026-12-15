+++
id = "01M9PV5XBWX60SMSS0M2781YRZ"
title = "grimble reports a scenario and its steps as verified when their tests have never run, so frob plan --from-design skips them and says every design entity is planned"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-13T04:39:32Z"
updated = "2026-12-15T15:32:50Z"
labels = ["no-criteria"]
+++

Pilot repro (Python url shortener, design/model.grmb + design/plan.grmb in C:/t/pilot5/shortener). Give each goal leaf, scenario and impl a verified_by naming an existing test function (e.g. verified_by "tests/test_api.py::test_make_code";). No test is ever run and frob has no records. Then: grimble trace shorten --text prints 'shortener.shorten [verified]'; grimble graph --json shows status:"verified" on 18 entities; frob plan --from-design --text prints 'every design entity is planned' although there are zero tickets (frob ticket list: 0 tickets). Per docs/design/grimble/planning-semantics.md 12.8 the grimble ladder is declared < bound < covered, 'grimble never runs tests; only frob overlay says verified'. Expected: status covered (verification bound) and plan proposes the epic/story/tasks; message should not claim planned when nothing is planned. Cause: crates/grimble-bind/src/plan.rs St::Verified word and crates/frob/src/plan_cmd.rs unplanned() filter status != Verified. Removing verified_by from an impl made plan propose it, confirming the filter.
