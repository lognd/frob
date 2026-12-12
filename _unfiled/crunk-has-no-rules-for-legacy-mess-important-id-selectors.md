+++
id = "01M9NMH1FMJTVS9R4QAGN58D6Y"
title = "crunk has no rules for legacy mess: !important, ID selectors, duplicate selectors, IE hacks; query dupes finds nothing"
type = "story"
category = "todo"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-12T17:24:04Z"
updated = "2026-12-12T17:24:04Z"
+++

Pilot 12g. A legacy site with .btn defined three times across files, #ids, !important and a *display hack gets none of these flagged. query dupes (0.6) found nothing on clearly overlapping sheets. outline:none is documented as not analysed.
