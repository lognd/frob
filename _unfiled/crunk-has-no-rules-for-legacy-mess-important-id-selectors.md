+++
id = "01M9NMH1FMJTVS9R4QAGN58D6Y"
title = "crunk has no rules for legacy mess: !important, ID selectors, duplicate selectors, IE hacks; query dupes finds nothing"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAG7PPV3HTM9WEDP98TTVV88"
reporter = "lognd"
created = "2026-12-12T17:24:04Z"
updated = "2026-12-23T08:49:51Z"

[[acceptance]]
text = "Given a legacy stylesheet, when crunk check runs, then duplicate selectors, ID selectors, !important and IE hacks are flagged and query dupes reports overlapping sheets"
bound = false
+++

Pilot 12g. A legacy site with .btn defined three times across files, #ids, !important and a *display hack gets none of these flagged. query dupes (0.6) found nothing on clearly overlapping sheets. outline:none is documented as not analysed.
