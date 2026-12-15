+++
id = "01M9R5HB8BWCAVWPSTM1JPCB3Z"
title = "frob test warning for Java points to docs/guides/coverage.md for a 'command' provider recipe that the page does not contain; mvn/gradle are not in default allowed_tools"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 1
reporter = "lognd"
created = "2026-12-13T16:59:49Z"
updated = "2026-12-15T15:32:46Z"
labels = ["no-story", "no-criteria"]
+++

Pilot21. 'frob test --base main' on a Java-only change prints 'run that language's own test command through a command evidence provider (see docs/guides/coverage.md)'. coverage.md only says 'Go, Java, C and C++ have no test selection or coverage provider'; no example of --provider command --ref "mvn test". Following it blind: 'frob ticket evidence add ~ID --provider command --ref "mvn test"' fails E-EVIDENCE-TOOL 'mvn is not in [evidence] allowed_tools' (remedy is good), and a duplicate raw 'WARN frob_evidence::provider: command evidence refused' line prints above the error. Expected: coverage.md gets a Java/Go recipe (allowed_tools entry plus the command), and the warning links the right anchor.
