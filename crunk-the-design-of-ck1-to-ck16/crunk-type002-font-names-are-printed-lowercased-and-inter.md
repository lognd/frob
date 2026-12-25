+++
id = "01M9P13GX9NAEMRB4C0Y84J9PT"
title = "crunk TYPE002: font names are printed lowercased and 'Inter, sans-serif' fails"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01M963JGH7Y2B8R40XTJFW5WA9"
reporter = "lognd"
created = "2026-12-12T21:03:53Z"
updated = "2026-12-25T14:48:37Z"

[[acceptance]]
text = "The message prints names as written, and a stack that keeps the order of a declared one and ends in its generic family passes (test)"
bound = false
+++

With a declared stack `Inter, system-ui, sans-serif`, TYPE002 prints the used stack as `[inter, sans-serif]`, so the match is hard to see. A plain `Inter, sans-serif` also fails, because the value must be a prefix of a declared stack.

Files: crates/crunk-rules/src/rules/type002.rs and type002.md.

Why this text is new: SLOP010 becomes part of a question and init writes no font, while TYPE002 stays (CK6, CK9). Decided in docs/design/shared/open-points-2026-12/01-crunk.md. The old text stands in the history of this ticket.
