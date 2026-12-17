+++
id = "01M9NBVKR45YGZ8C5Z3N0F3AHZ"
title = "One glob-set compile helper replaces ad-hoc globset builders"
type = "chore"
category = "done"
outcome = "duplicate"
priority = "medium"
points = 5
reporter = "lognd"
created = "2026-12-12T14:52:33Z"
updated = "2026-12-17T19:12:24Z"
persona = "frob maintainer"
capability = "compile glob sets through one helper with one policy"
outcome_text = "Glob-set building has strict and skip modes and one separator policy in one crate."

[[links]]
kind = "duplicates"
target = "01M9XB1WPE2K5XVVNG32VKXSF4"

[[acceptance]]
text = "Given an invalid glob When any caller compiles it through the helper Then the mode (strict or skip) is explicit and the separator policy is the same"
bound = false
+++

Ad-hoc globset builders with divergent bad-glob handling: frob-lease overlap.rs:133/148 (literal_separator true, errors); frob-obligations doc_citation.rs:222 (skip+warn), coverage.rs:43, inv.rs:84; gob-check tools.rs:64 (None on bad) and :1118 (runs stage on bad); gob-packs activation.rs:153 (error), loader/read.rs:76; gob-plan examples/cells.rs; exec/core/eval.rs; predicate.rs. Hand-rolled matchers also exist: gob-walk selector/glob.rs:434, gob-text wildcard.rs:17, gob-symbols dotnet.rs:256, grimble-model args.rs:434; crunk-ingest glob.rs is intentionally Python-fnmatch. Proposed home: gob-walk or gob-path GlobSet helper. Risk medium-high (semantics differ).
