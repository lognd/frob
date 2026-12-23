+++
id = "01M9NGW6HN3YXDJ2N5GGW7PKGJ"
title = "docs: quickstart init file list omits git hooks, merge driver config and tickets/** eol pin that init installs"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MAGAR2V3A5G3QWXKEM4AGEYB"
reporter = "lognd"
created = "2026-12-12T16:20:15Z"
updated = "2026-12-23T02:28:42Z"
+++

quickstart.md step 2 says init writes frob.toml, a .gitattributes line and an ignore. Reproduced: init also installs .git/hooks/post-checkout and post-merge, sets git config merge.frob-ledger.driver and pins tickets/** text eol=lf. Only hooks.md documents the hooks.
