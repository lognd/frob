+++
id = "01M9R5MTQ6YJ77TM2M6YANGDNG"
title = "SPACE001 page says calc() is exempt but a pure-length calc() is evaluated and flagged"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 1
reporter = "lognd"
created = "2026-12-13T17:01:43Z"
updated = "2026-12-15T15:36:43Z"
labels = ["no-criteria"]
+++

Docs vs behaviour. crates/crunk-rules/src/rules/space001.md (and generated docs/reference/rules/SPACE001.md) and crates/crunk-rules/src/scales/mod.rs:5 state: 'Zero, percentages, auto, calc() and other units carry no comparable px value and are exempt'. Evidence: with the default preset, '.m { padding: calc(13px + 1px); }' yields 'error SPACE001 padding: calc(13px + 1px) is off the scale; between var(--space-12) and var(--space-16)' - crates/crunk-ingest/src/facts.rs value_facts/calc_px folds a calc of px/rem terms to one length. Only calc() that mixes in percentages or var() (the one example, calc(100% - 13px)) is actually exempt. Either the doc is wrong (say 'a calc() that folds to a single px/rem length is judged by that value') or the behaviour is. Same shared fact feeds every scale rule, so check TYPE001/RADIUS001/SIZE001 pages for the same claim. Related gap: scroll-margin/scroll-padding (spacing properties) are never judged by SPACE001 and the page does not say so.
