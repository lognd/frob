+++
id = "01MAPT98SBTT3KWSEWXBG2FRTQ"
title = "GRL: one form for a rule, read by a new reader beside the old one"
type = "story"
category = "todo"
priority = "high"
points = 8
parent = "01MAFWTG0Z0TQGK3SN8VW9HXGT"
reporter = "lognd"
created = "2026-12-25T14:39:37Z"
updated = "2026-12-25T14:40:50Z"
idempotency_key = "open-2026-12-L02"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/gob-plan/**", "crates/gob-ir/**", "crates/gob-pattern/**"]

[[links]]
kind = "blocked-by"
target = "01MAPT8PBAGJBZ1NB17R2Z5V4R"

[[acceptance]]
text = "Every ```grl block of the pages 00, 03 and 07 is read with exactly one meaning, and the grammar is tested against the same texts the pages print. Each one loads, and each wrong one gives its message, once the ticket that brings its words has landed (L03 (~BEFMYXZ), L04 (~B9QNN5K), L07 (~YBCD8HT) to L09 (~CGZAPZP), L17 (~YWJN5RY))"
bound = false

[[acceptance]]
text = "`==`, `find`, `def`, `has`, `is`, `scope`, `severity`, `certainly`, `possibly`, `within` on a path, `REACHES`, `VIA`, `AVOIDING`, `unresolved when` and the examples `notapplicable`, `unresolved`, `diff` and `lease` are GRL019, and the message prints the line to write"
bound = false

[[acceptance]]
text = "Two checks in one rule, a report on another thing, or nothing after `where` is GRL020; a condition that says nothing about the new name, and a new name that hangs on nothing, is GRL021; `via calls` without `+` or `*` is GRL035; a `*` after `=`, `!=` or `in` is GRL107"
bound = false

[[acceptance]]
text = "A `$x` that has a value already must be the same code in a later pattern; blanks do not count"
bound = false

[[acceptance]]
text = 'Names, texts, blocks, globs, regular expressions, patterns, numbers with minus sign and unit are read as the section "Characters" of page 07 says'
bound = false

[[acceptance]]
text = "`a reaches b via depends+` works on nodes; a long search ends with the budget of the rule. `via moves+` on the states of an entity comes with 01M7EXWG7K34V5QK0JCWWEHDM8"
bound = false

[[acceptance]]
text = "A misspelt name in `for` or `where` never leads to a rule that looks at nothing without saying so"
bound = false

[[acceptance]]
text = "Any word may be the name of a column; a column of the type `module` holds a full name with everything in it"
bound = false

[[acceptance]]
text = "`{count(c)}` in a message prints how many the `count` of the condition found, `5 to 7` when some cannot be read; a condition that is one comparison of a number hands the number on its left on as `value`"
bound = false

[[acceptance]]
text = "An example without `file` is `example.py` (`.ts`, ...) at the top of an empty repository; its mark counts on every line from the first decorator to the name, and for a whole file on the first line; `example fixed` belongs to the `fire` in front of it"
bound = false

[[acceptance]]
text = "`(?i)` and other marks inside a pattern are GRL019: the `i` stands behind the slash"
bound = false
+++

The new reader takes the grammar of `07-rule-language.md` and nothing else: 46 words. It stands beside the old one, and no program uses it before L22 (~WD6A4FA) has converted the shipped files. What stays of 30DCPAM and CEQCNSF is part of this: no second spelling, `cannot_tell when`, and paths over the edges of the model. WGDSH79 (conditions on two things inside `exists`, `no` and `count`) comes with the grammar.

Words: for, forbid, require, report, reaches, via, avoiding, unresolved when.

Rules: GRL003 GRL004 GRL009 GRL011 GRL013 GRL015 GRL016 GRL019 GRL020 GRL021 GRL029 GRL035 GRL107.

Decided in D49, D15, D17 (docs/design/shared/open-points-2026-12/03-language.md#d49; docs/design/grimble/review-2026-12/01-decisions.md#d15, #d17). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key L02.

no-story: the story behind it is the decision page; this ticket builds one part of it.
