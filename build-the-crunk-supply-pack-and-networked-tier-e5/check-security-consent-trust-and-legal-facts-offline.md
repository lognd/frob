+++
id = "01MAG7SZT6J23BDX1D49WT0FJ7"
title = "Check security, consent, trust and legal facts offline"
type = "story"
category = "todo"
priority = "medium"
points = 5
parent = "01MAG7PT6HR1KSFBDX9PP5A0CS"
reporter = "lognd"
created = "2026-12-23T01:21:15Z"
updated = "2026-12-23T04:08:30Z"
persona = "release owner of a crunk site"
capability = "offline checks for CSP, secrets, SRI, consent order, trust claims and legal links"
outcome_text = "the design cannot ship with unsafe or legally risky facts"

[[acceptance]]
text = "Given a script before consent, when check runs with --pack supply, then the consent rule errors and cannot be waived."
bound = false
+++

M5. Depends on W39. Section 6: SEC/DEP are advisory until verified; r2 SEC ids are offset by one; script-before-consent is a network-tier test in r2, so scope offline checks accordingly. Covers SEC, DEP001, CONSENT, TRUST, LEGAL001. See docs/design/crunk/research/synthesis.md sections 4 and 6; section 6 wins where it disagrees with a catalogue row.
