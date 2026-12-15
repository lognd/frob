+++
id = "01M9PTHNQM23CTDTGPB4EV85AA"
title = "crunk doctor says 'doctor: ok' (exit 0) when crunk.toml cannot be parsed"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-13T04:28:31Z"
updated = "2026-12-15T15:33:08Z"
labels = ["no-criteria"]
+++

Repro: mkdir d; printf 'x = [' > d/crunk.toml; cd d; crunk doctor --text -> 'doctor: ok', exit 0, with config status 'cannot parse ... unclosed array' buried in the body. crunk check on the same dir exits 3 E-CONFIG. A diagnostic verb should not headline ok (exit non-zero or 'doctor: problems').
