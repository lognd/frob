+++
id = "01M9R5GRK44SJWG1ESJ4NRC78A"
title = "crunk Tailwind-unresolved message says 'or use static mode' but --static (and [tailwind] engine=static) leaves the same TW001/TW004 unresolved"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 1
reporter = "lognd"
created = "2026-12-13T16:59:30Z"
updated = "2026-12-15T15:33:13Z"
labels = ["no-story", "no-criteria"]
+++

Pilot21. Without node_modules/tailwindcss, crunk check emits 'unresolved TW001 utility text-[#ff0000] is unresolved-by-tailwind (... install it, or use static mode)'. Running crunk check --static --text --only TW gives the same 3 unresolved lines now saying 'static mode requested; Tailwind was not run'. So 'use static mode' is not a way out; static mode never resolves utilities. The reason is also repeated in full on every unresolved line (3 lines plus a trailing warning) for one root cause. Expected: say static mode does not check utilities, name the install command as the remedy, and collapse the repeated reason to one summary line.
