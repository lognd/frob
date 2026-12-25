+++
id = "01MAPT9BAHMXPTZGHV4B70KN13"
title = "crunk: a part is one HTML file with one element per form"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MA2PT9FREMZ9KWERVWS4T09B"
reporter = "lognd"
created = "2026-12-25T14:39:40Z"
updated = "2026-12-25T14:39:40Z"
idempotency_key = "open-2026-12-C06"
labels = ["no-story", "design:open-points-2026-12"]
scope = ["crates/crunk-spec/src/component_file.rs", "crates/crunk-scene/**", "crates/crunk-rules/src/component_files.rs", "crates/crunk-rules/src/rules/comp00*"]

[[links]]
kind = "blocked-by"
target = "01MAPT8VRJ39X8BVMVRYEFSNYC"

[[acceptance]]
text = "`<DatePicker>` finds `date-picker.html`; slots, named slots and parts inside parts work; a part that uses itself is refused"
bound = false

[[acceptance]]
text = "A form that does not exist, an unknown attribute and a place outside every `data-width` range are COMP002; the message lists what exists"
bound = false

[[acceptance]]
text = "A part that works between two widths is drawn at both"
bound = false

[[acceptance]]
text = "COMP001, COMP003 and COMP006 to COMP009 go, with their pages; `data-planned`, `data-code` and `data-digest` are refused with the line to write"
bound = false

[[acceptance]]
text = "The file of a part holds only forms that are not built yet; a built form in it is VIEW002 as for a view, and `data-new-look-of` keeps one that gets a new look"
bound = false
+++

`design/components/NAME.html` replaces the component file with its lists of properties, anatomy and bindings. A tag with a capital letter in a drawing takes the element whose `data-when` has exactly its pairs.

Words: data-when, data-width, data-planned.

Rules: COMP002.

Decided in CK4 (docs/design/shared/open-points-2026-12/01-crunk.md#ck4). Order and neighbours: docs/design/shared/open-points-2026-12/05-tickets.md, key C06.

no-story: the story behind it is the decision page; this ticket builds one part of it.
