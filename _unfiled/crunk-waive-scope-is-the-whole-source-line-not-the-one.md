+++
id = "01M9P13HXSB6W5338QXCSV46FG"
title = "crunk:waive scope is the whole source line, not the one declaration the docs promise"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAG7PPV3HTM9WEDP98TTVV88"
reporter = "lognd"
created = "2026-12-12T21:03:54Z"
updated = "2026-12-23T08:52:56Z"
+++

In .w__b { /* crunk:waive SPACE001 reason="y" */ padding: 5px; margin: 5px } both declarations are suppressed. WAIVE001 docs say one rule at one declaration. Either narrow it or document line scope.
