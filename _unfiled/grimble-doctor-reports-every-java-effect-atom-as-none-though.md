+++
id = "01M9NB59N9V28GDHEKZGHVQG3Y"
title = "grimble doctor reports every Java effect atom as none though Java effects resolve in check"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-12T14:40:21Z"
updated = "2026-12-15T15:38:29Z"
persona = "a maintainer of a Java repository"
capability = "see which effect atoms grimble resolves for Java in grimble doctor"
outcome_text = "the Java doctor row lists fs, net, process, env, ffi and code.eval as lexical, as it does for Go"
labels = ["no-criteria"]

[[acceptance]]
text = "Given a Java file that calls Files.readAllBytes, When grimble doctor runs, Then the java row shows fs.read as lexical"
bound = false
+++
