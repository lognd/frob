+++
id = "01M9NNEP3TQDMDEP9CD68CKM5V"
title = "SCOPE001 and E-LAND-CHECK-RED guide poorly when the lease scope is empty: scope shown as (), remedy is circular"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR1Q8HHMK4RHBMC5F8954"
reporter = "lognd"
created = "2026-12-12T17:40:15Z"
updated = "2026-12-23T03:38:20Z"
+++

work warns 'empty scope; SCOPE001 will flag every changed file' but a ticket created without --scope lands red: 'src/main.rs is outside the scope lease of ticket <full ULID> ()' with remedy 'frob check --ticket ~ID' (the command that just failed). Name frob lease widen ~ID --from-diff and frob ticket update --add-scope in the finding or remedy; use the handle not the ULID; render an empty scope as 'empty'. Pilot 2026-12g finding 5.
