+++
id = "01MBBDTKC2KX8A3Y7R5Q44M54E"
title = "grimble comptime CT8b: count, ++ and in range in where and fn; record the budget remainder"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MBACM33QG0VES6135RPP9RAB"
reporter = "lognd"
created = "2027-01-02T14:45:56Z"
updated = "2027-01-02T14:45:56Z"
labels = ["no-story"]

[[acceptance]]
text = "Given a where or fn condition with count(V: I where E), when it is checked and evaluated, then it is an int equal to the number of implementers meeting E, and an undecided candidate makes it undecided"
bound = false

[[acceptance]]
text = "Given a condition using ++ on strings or in LO..=HI on numbers, when it is checked, then a non-string or non-number operand is DECL006 with here/wants/got/fix/see, and a valid one evaluates exactly"
bound = false

[[acceptance]]
text = "Given the CT8 deferred list, when the page is read, then 11.9 records what remains"
bound = false
+++
