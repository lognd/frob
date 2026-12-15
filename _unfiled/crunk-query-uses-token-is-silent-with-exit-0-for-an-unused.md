+++
id = "01M9PTHP9G0BQR7WA1SR8PCSXC"
title = "crunk query uses TOKEN is silent with exit 0 for an unused or nonexistent token (explain errors)"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-13T04:28:31Z"
updated = "2026-12-15T15:35:52Z"
labels = ["no-criteria"]
+++

Repro: crunk query uses nonexistent --text -> no output, exit 0. crunk query uses --color-danger (defined, unused) -> no output either. crunk explain color-nope exits 2 with 'did you mean'. Expected: unknown token is a usage error with suggestions; unused prints '0 uses'.
