+++
id = "01M9NEG9EJSPB3Z0DMXVREBB3Y"
title = "grimble: an extensionless shebang script owned by a node is silently not scanned"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T15:38:48Z"
updated = "2026-12-23T07:11:15Z"
persona = "a maintainer with scripts under bin/"
capability = "have a #!/usr/bin/env python3 script judged by CAP001"
outcome_text = "dropping the .py extension does not hide capability use"

[[acceptance]]
text = "Given a node owning src/tool with a python shebang that calls os.system and no grant, When grimble check runs, Then CAP001 fires or an unresolved no-detector is reported for it"
bound = false
+++
