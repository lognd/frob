+++
id = "01M9GN207VCM7TVPCDCXYWMHB5"
title = "crunk check with no crunk.toml says an empty file is valid, but an empty file fails with missing required section [project] then [palette]; point the remedy at crunk init"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MAG7PPV3HTM9WEDP98TTVV88"
reporter = "lognd"
created = "2026-12-10T18:57:08Z"
updated = "2026-12-23T08:48:45Z"
+++

Pilot ts-monorepo: crunk check without crunk.toml says an empty file is a valid config; an empty file then fails with missing required section [project], and after adding it [palette]. Design: change the remedy to run crunk init (which scaffolds a full valid crunk.toml), or make every section optional with defaults.
