+++
id = "01M9NBB349YCJY3N30Q7E1W1RF"
title = "grimble C#: CSharpCodeProvider (runtime compile) is silently not a code.eval use"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:43:32Z"
updated = "2026-12-23T06:53:29Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble reports code.eval for runtime compilation in C#"
outcome_text = "CSharpCodeProvider.CompileAssemblyFromSource is a denied use or Unresolved"

[[acceptance]]
text = "Given a call to CSharpCodeProvider.CompileAssemblyFromSource When grimble check runs with no grants Then CAP001 code.eval is reported or Unresolved"
bound = false
+++

Repro: Microsoft.CSharp.CSharpCodeProvider x = null; x.CompileAssemblyFromSource(...). Nothing is reported; Assembly.Load is reported Unresolved. Source: docs/audits/grimble-redteam-2026-12d.md
