+++
id = "01M9NB5AM1WQ7KAAWBXZQFJQ5Y"
title = "Java effect vocabulary misses ScriptEngine eval, Panama FFI, exit, stdio, clock, rng and the rest of java.nio.file and java.io"
type = "story"
category = "done"
outcome = "fixed"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-12T14:40:23Z"
updated = "2026-12-17T19:01:41Z"
persona = "a security reviewer of a Java service"
capability = "have CAP001 report script evaluation, Panama native calls, process exit, stdio, clock and rng in Java"
outcome_text = "a Java file using these APIs is reported with the narrowest grant, resolved through imports and fully qualified names"
labels = ["no-criteria"]

[[acceptance]]
text = "Given a Java file importing javax.script.ScriptEngineManager and calling engine.eval, When grimble check runs, Then CAP001 reports code.eval"
bound = false

[[acceptance]]
text = "Given a Java file that calls Files.newByteChannel or FileChannel.open, When grimble check runs, Then CAP001 reports fs.read"
bound = false
+++
