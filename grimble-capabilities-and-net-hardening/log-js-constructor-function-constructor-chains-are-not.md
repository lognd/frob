+++
id = "01M65CP89D8SVGTT2407NZ7K9G"
title = "LOG: JS .constructor(...) Function-constructor chains are not reported"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-10-30T03:12:10Z"
updated = "2026-12-23T08:05:14Z"
scope = ["crates/grimble-check/**"]

[[acceptance]]
text = "JS X.constructor(<code>) member calls, including chained, are reported as unresolved dynamic code; a bare .constructor property read is not"
bound = true
+++

Found while working CS763EX. e.g. (()=>{}).constructor('...')() evades the dynamic-code check.
