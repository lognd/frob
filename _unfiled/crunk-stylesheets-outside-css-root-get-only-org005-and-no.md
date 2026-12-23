+++
id = "01M9R5HE353768944TX01TATRV"
title = "crunk: stylesheets outside css_root get only ORG005 and no COLOR/SPACE/TYPE checking; exempting with [org] ignore removes even that, and colocated component CSS has no multi-root option"
type = "bug"
category = "todo"
priority = "medium"
points = 5
parent = "01MAG7PPV3HTM9WEDP98TTVV88"
reporter = "lognd"
created = "2026-12-13T16:59:52Z"
updated = "2026-12-23T08:52:32Z"
labels = ["no-story"]
+++

Pilot21. web/src/app.css (next to App.tsx, the normal React layout) with --brand #0a84ff, color #777, padding 13px, font-size 11px: crunk check reports only 'ORG005 web/src/app.css is a CSS file outside styles'. Copying the same file under styles/components immediately yields COLOR001 x5, SPACE001, TYPE001, ORG003, ORG004. Adding the file to [org] ignore silences ORG005 and leaves the file entirely unlinted with no 'not analyzed' warning (unlike the Tailwind and HTML cases). ORG005's page documents this, but css_root is a single dir. Expected: a 'not analyzed' warning for ungoverned/ignored CSS, or support for several css roots.
