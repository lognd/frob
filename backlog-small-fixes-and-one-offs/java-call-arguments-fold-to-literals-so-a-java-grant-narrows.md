+++
id = "01M9NB5B6P5BG0D9BKK2ZTEZE3"
title = "Java call arguments fold to literals so a Java grant narrows to the path, host or command it names"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAGAR8JEG92DY51CMKSAEPVH"
reporter = "lognd"
created = "2026-12-12T14:40:24Z"
updated = "2026-12-23T03:00:00Z"
persona = "a Java developer writing grants"
capability = "have a literal argument of a Java effect call narrow the grant"
outcome_text = 'may fs.read("conf.json") style grants match Java calls the way they do for Python'

[[acceptance]]
text = 'Given Files.readAllBytes(Paths.get("conf.json")), When grimble check runs, Then the use carries the literal path conf.json'
bound = false
+++
