+++
id = "01M9NGW950P9ZHBR3ZJASYRCYJ"
title = "docs: README, grimble guide and languages reference list different grimble languages"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAGAR0M8AB7HZV8EJHJJ1EHH"
reporter = "lognd"
created = "2026-12-12T16:20:18Z"
updated = "2026-12-23T09:01:16Z"
+++

README line 82: Rust, Python, TypeScript, C#, CSS, HTML. grimble guide line 12: Python, TypeScript, Go, C#, CSS, HTML. docs/reference/languages.md lists more (Go, C, C++, shell...). Reproduced: adding a .go file raised unresolved rule/language pairs from 4 to 16, so Go is read, contrary to the README.
