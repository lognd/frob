+++
id = "01MB96J9FHX1171H98636V9TEN"
title = "Drop the reserved word when; it is refused with MDL000 and free as a name"
type = "task"
category = "todo"
priority = "medium"
points = 1
reporter = "lognd"
created = "2027-01-01T18:00:35Z"
updated = "2027-01-01T18:00:35Z"
labels = ["no-story", "standalone"]
scope = ["crates/grimble-model/**", "docs/design/grimble/**"]

[[acceptance]]
text = 'Given a boundary header that ends in when "text", When it is parsed, Then MDL000 says when was removed and names the /// line'
bound = false

[[acceptance]]
text = "Given a node named when, When the model loads, Then there is no finding"
bound = false
+++

## Start here

crates/grimble-model/src/keywords.rs (removed_form_text, KEYWORDS) and parse.rs header_of Boundary arm. Model on N07 namespace (5caca1103ac). Docs: LANGUAGE.md 3.1 and the language-v2.md section 8 note.

Standalone: a slice of the language design (N07 remainder), no story
