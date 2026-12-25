+++
id = "01MAEZ6G63B5GSXP1Q7DXEV3C6"
title = "Refactor leftovers: tutorial topic, lock row"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAFWTJ2NCAX650MRVG86D4QQ"
reporter = "lognd"
created = "2026-12-22T13:31:34Z"
updated = "2026-12-25T14:45:42Z"

[[acceptance]]
text = "The topic exists and `refactor list` covers the lock row, with the breadcrumb walk"
bound = false
+++

Drop the lease check and E-REFACTOR-NOT-LEASED. Keep the refactor tutorial topic and the lock rekey under the new lock form.

Why this text is new: FL16: no file is ever locked. Decided in FL16, FL21 (docs/design/shared/open-points-2026-12/04-frob.md#fl16, #fl21). The old text stands in the history of this ticket.
