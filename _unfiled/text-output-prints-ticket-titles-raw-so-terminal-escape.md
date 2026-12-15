+++
id = "01M9NHZRAFWTE6E93KQWTCV0TK"
title = "text output prints ticket titles raw, so terminal escape sequences from a ledger reach the terminal"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-12T16:39:40Z"
updated = "2026-12-15T15:36:23Z"
labels = ["no-criteria"]
+++

frob ticket list --format text and ticket show --format text print the title verbatim. A ticket created with title containing ESC [2J and an OSC 0 title-set sequence printed the raw escapes (cat -v shows ^[[2J ^[]0;pwn^G). The JSON form escapes them, text does not. Tickets arrive from other contributors via the ledger, so a hostile ticket can clear the screen, retitle the terminal, or forge output lines. Fix direction: strip C0/C1 control characters (except newline and tab) from every ledger-sourced string in the text and md renderers.
