+++
id = "01M9R5JN9S39DFBHPX9P9DKTGQ"
title = "ERR001 misses Rust empty Err handlers written as Result::Err(_), if let Err(_e), or with a comment-only body"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-13T17:00:32Z"
updated = "2026-12-15T15:35:37Z"
labels = ["no-criteria"]
+++

Evidence (grimble check, rust file):
pub fn a(r: Result<u8,String>) { if let Err(_) = r { } }            // fires (ok)
pub fn b(r: Result<u8,String>) { if let Err(_e) = r {} }            // MISSED
pub fn d(r: Result<u8,String>) { match r { Ok(_) => {}, Result::Err(_) => {} } }  // MISSED
pub fn f(r: Result<u8,String>) { match r { Ok(_) => {}, Err(_) => { /* nothing */ } } } // MISSED
pub fn g(... Err(_) => {} ...)                                      // fires (ok)
Same shapes in other languages do fire: a TypeScript catch (e) { /* ignore */ } and C# catch (Exception e) { } are reported, so Rust is inconsistent with the docs' 'a handler whose body does nothing'. Code: crates/grimble-lints/src/err.rs is_err_pattern requires the tuple_struct_pattern type text to equal exactly "Err" (so any scoped path like Result::Err or std::result::Result::Err is skipped) and rust_empty_err. Also an or-pattern Err(_) | Err(_) => {} comes back unresolved/unjudged. Expected: match on the last path segment, treat comment-only bodies as empty like the other languages, and judge or-patterns. Also note the doc page (crates/grimble-lints/src/rules/err001.md) lists only Err(_) examples so the gaps are undocumented.
