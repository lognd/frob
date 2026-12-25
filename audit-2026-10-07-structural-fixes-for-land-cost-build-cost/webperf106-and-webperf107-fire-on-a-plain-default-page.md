+++
id = "01M9P13HE32P6GTJW36279BWA9"
title = "WEBPERF106 and WEBPERF107 fire on a plain default page"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01M4D6NB00MBEV0PRHN15CXZP8"
reporter = "lognd"
created = "2026-12-12T21:03:53Z"
updated = "2026-12-25T14:41:58Z"

[[acceptance]]
text = "A page with one stylesheet and one png logo has no Error from either rule"
bound = false
+++

No warn level exists. Make each rule report only a certain fault (not png icons or screenshots, not the only stylesheet) or make it a hint.

Why this text is new: Page 02: WEBPERF106 is a hint, WEBPERF107 goes. Decided in D17, D54, CK9 (docs/design/grimble/review-2026-12/01-decisions.md#d17; docs/design/shared/open-points-2026-12/03-language.md#d54; docs/design/shared/open-points-2026-12/01-crunk.md#ck9). The old text stands in the history of this ticket.
