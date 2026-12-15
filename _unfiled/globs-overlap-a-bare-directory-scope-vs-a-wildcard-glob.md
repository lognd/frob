+++
id = "01M9PY513YYE7T55SR2ZD1RGYS"
title = "globs_overlap: a bare directory scope vs a wildcard glob reaching into it reports disjoint (crates/frob vs crates/*/Cargo.toml)"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-13T05:31:30Z"
updated = "2026-12-15T15:36:55Z"
labels = ["no-criteria"]
+++

Repro (throwaway probe crate calling frob_lease::overlap::globs_overlap): ('crates/frob','crates/*/Cargo.toml') -> false; ('src','*/x.rs') -> false; control ('crates/frob','crates/frob/**') -> true. A wildcard-free entry is defined (ScopeMatcher, overlap.rs ~line 100) to cover the exact path AND everything below it, and (false,false) uses dir_contains for that, but literal_vs_wild (overlap.rs ~295) only tests m.is_match(literal) or literal_prefix(wild).starts_with('literal/'). The prefix of 'crates/*/Cargo.toml' is 'crates/', which is shorter than 'crates/frob/', so the dir-covers-subtree case is missed.
Impact: the lease store backs the text test with a Resolver file walk so it is mostly masked there, but frob-land crates/frob-land/src/candidate.rs scopes_overlap (used by train.rs:504 and train_check.rs:133) uses globs_overlap alone, so two tickets scoped 'crates/frob' and 'crates/*/Cargo.toml' are batched into one train candidate as if disjoint.
Related duplication: land's scopes_overlap re-implements the pairwise loop of frob_lease effective_overlap but skips the shared-file and changelog-fragment exemptions, so the two overlap notions can disagree.
Fix: in literal_vs_wild also test the wild glob with ScopeMatcher semantics (a literal dir matches wild if wild matches some path under it, e.g. segment-wise via segs_overlap against literal + '/**'); make land call the lease overlap entry point.
