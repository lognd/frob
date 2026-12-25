+++
id = "01M9X0E43GFTSXVJCT61ZP1XYR"
title = "ci: the Windows job relinks the test binaries on every run"
type = "chore"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAQZFNWGHSB59THDR503PW"
reporter = "lognd"
created = "2026-12-15T14:06:52Z"
updated = "2026-12-25T14:41:56Z"
+++

Windows CI job redundancy; see .github/workflows/ci.yml.

Why this text is new: The clippy duplicate is gone (d3c04889f15: clippy runs on Linux only). FL5 rule 1 keeps rustdoc and generated files on Windows. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
