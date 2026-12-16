+++
id = "01M8MMBF7JKARPK5WK1D7RPZS6"
title = "Authored design/tokens/*.toml tokens are undefined in scenes and TOKEN004 calls them unused"
type = "bug"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-11-29T21:46:04Z"
updated = "2026-12-16T15:06:11Z"
labels = ["no-story", "crunk"]

[[acceptance]]
text = "A token from design/tokens/*.toml resolves in a scene var()"
bound = true

[[acceptance]]
text = "TOKEN004 counts var() uses in scene documents"
bound = true

[[acceptance]]
text = "The undefined-token message names where tokens can be defined"
bound = false
+++

Pilot: a semantic token authored in design/tokens/shop.toml is reported 'undefined token --surface-card' by the scene solver, and TOKEN004 then says it is never read. Both scene token maps (crunk render and the scene-document facts) were built with TokenSet::from_spec (crunk.toml only) instead of from_spec_with_authored, and TOKEN004 counted only stylesheet var() uses. The spec (design guide: rename rewrites var() in scenes; tokens tier doc) says authored tokens are first-class. (reason no-story)
