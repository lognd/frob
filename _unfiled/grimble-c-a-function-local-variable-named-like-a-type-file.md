+++
id = "01M9NB9K7VT8WJYVGQ5CNFJ9K7"
title = "grimble C#: a function-local variable named like a type (File) silently blinds every use of that type in the file"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 3
reporter = "lognd"
created = "2026-12-12T14:42:43Z"
updated = "2026-12-15T15:38:11Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble flags System.IO and other BCL effects in every method of the file"
outcome_text = "a local named File in one method never hides File.WriteAllText in another"
labels = ["no-criteria"]

[[acceptance]]
text = "Given a C# file where one method declares a local named File When grimble check runs with no grants Then File.WriteAllText in the other methods is still CAP001 fs.write"
bound = false
+++

Repro: cs/M.cs has using System.IO; static void a(){File.WriteAllText("a","b");} static void b(){var File=new{WriteAllText=(Action<string,string>)((x,y)=>{})}; File.WriteAllText("a","b");}. grimble check reports no CAP001 for a(); delete b() and a() is reported (also hid File.ReadAllText, File.Delete in lambdas and method-group refs). Source: docs/audits/grimble-redteam-2026-12d.md
