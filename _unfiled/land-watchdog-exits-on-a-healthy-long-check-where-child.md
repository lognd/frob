+++
id = "01M8NH6J09XHQDGBS122VDAKX1"
title = "land watchdog exits on a healthy long check where child presence is unknown"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-30T06:10:13Z"
updated = "2026-11-30T10:05:37Z"

[[acceptance]]
text = "The land watchdog treats a holder whose child presence is unknown as busy"
bound = true
+++

On Windows/macOS probe_children returns Unknown and the holder watchdog treated it as no children, so a check stage longer than stall_after made the holder exit 75 under its own children. Treat Unknown as busy.
