+++
id = "01MB96Z8YENQTB4700CFBV0J9P"
title = "docs-gen marker test skips hand-written pages with a gen:plan block"
type = "chore"
category = "todo"
priority = "medium"
points = 1
reporter = "lognd"
created = "2027-01-01T18:07:41Z"
updated = "2027-01-01T18:07:41Z"
labels = ["no-story", "standalone"]
+++

## Start here

crates/frob-docgen/tests/it/generate.rs, test generated_pages_carry_the_versioned_marker_and_visible_line.

Given a design page such as docs/design/grimble/language-v2.md with a gen:plan block
When the marker test runs over all generated files
Then it skips the page like the spliced keyword page, using plan_blocks::has_block, and passes

Standalone: test-filter chore found by gen check, no parent story
