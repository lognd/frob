+++
id = "01M9NGW3K83F2RNYE29K1HB2RC"
title = "docs: grimble guide claims an unresolved SYS013 edge remains after step 5; none does"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T16:20:12Z"
updated = "2026-12-23T06:53:02Z"
+++

docs/guides/grimble.md step 5: 'What remains is an unresolved SYS013 edge'. Reproduced: SYS013 examined 2 subjects, 0 findings, 0 unresolved. The only unresolved line is '4 rule/language pair(s) have no detector for rust'. Step 5 also prints two warnings the guide omits: 'may grants have no approval ledger, so CAP005 is off' and 'policy is weakened outside the model by config: [rules.SYS004] severity = off'.
