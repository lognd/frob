+++
id = "01M9X0E64BW0DWRK1GJG7DR0SA"
title = "frob: [tests] env key so runs use the project toolchain and target dir"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAGAR3ZBT5YTTR9D02X288FF"
reporter = "lognd"
created = "2026-12-15T14:06:54Z"
updated = "2026-12-25T14:46:06Z"
+++

Let `[tests] env` (a change of it needs a yes: looser is `any`) set env (e.g. RUSTUP_TOOLCHAIN, CARGO_TARGET_DIR) so evidence runs use the project toolchain. Related: ~914BFDZ.

Why this text is new: The table is [tests], not [test]. FL31 says every setting says which way is looser, and this one decides what a run does. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
