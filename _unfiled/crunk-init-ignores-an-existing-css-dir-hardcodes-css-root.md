+++
id = "01M9NMGP6FAJ97JR5TANCP81XC"
title = "crunk init ignores an existing css dir: hardcodes css_root=styles and scaffolds styles/"
type = "bug"
category = "done"
outcome = "fixed"
priority = "high"
points = 3
reporter = "lognd"
created = "2026-12-12T17:23:53Z"
updated = "2026-12-15T15:35:28Z"
labels = ["no-criteria"]

[[acceptance]]
text = "Given a project that already has a css directory, when crunk init runs, then it adopts that directory as css_root and scaffolds nothing over it"
bound = false
+++

Pilot 12g. Adopting on a site with css/ gives a styles/ scaffold (reset.css, tokens.css, buckets) beside the real sheets. The user must hand-edit css_root, delete the scaffold, and meanwhile sees ORG005 on the leftovers plus EXPORT001/TOKENS001 'tokens file missing'. No --css-root flag. Detect existing css dirs, add --css-root, and do not scaffold over a project that has CSS.
