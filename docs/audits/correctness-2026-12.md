# Correctness audit, December 2026: crunk, grimble and frob

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** contributor

A pilot-driven audit of rule correctness: tiny Rust, TypeScript, Python and CSS projects were built, `frob check`, `grimble check` and `crunk check` were run on them, and every surprise was traced to the code that produced it. Parsers decide every result; nothing here relies on a lexical scan of source text. Ticket 01M9M05MK2VCNETS18HZHT860W tracks the audit.

## Verified correct

- TODO001 ignores `TODO` inside string, raw-string, template-literal, regex and Python triple-quoted text, and finds it in nested Rust block comments, CRLF files and after a byte-order mark.
- Columns are 1-based UTF-8 byte columns on every verb that reports one (`gob-text` `LineIndex`); a non-ASCII character widens the column by its byte length, consistently across rules.
- Line numbers are right for CRLF files and for values that span lines (SPACE001 on a multi-line `margin`).
- DEAD001 resolves trait impls, macro arguments, closures, function-pointer uses and decorated Python functions; mutually recursive dead TypeScript functions are reported dead.
- LOG001 ignores output names inside strings, comments and shadowed bindings, and `my::println!` is not `std::println!`.

## Fixed

| Ticket | Finding | Fix |
| --- | --- | --- |
| 01M9M05AK33KGPJ0N1PBKQAKA1 | LOG001 reported `obj.print(..)` and a bare `o.print` reference in Python as the builtin `print`, because the visitor resolved the attribute name as an identifier. | An attribute visits only its object (`member_children` in `lang_python.rs`). |
| 01M9M05EK60ZNEGPC43JAMQ4WK | ERR003 reported `self._logger.exception(e)` as a silent handler (the token `_logger` does not start with `log`) and accepted `login()` as logging. | The token's leading underscores are ignored and `login`, `logout`, `logon`, `logic`, `logo` are not logging (`err.rs`). |

## Filed

| Ticket | Points | Finding |
| --- | --- | --- |
| 01M9M05HGKXW3APBHAAQ1PNVB7 | 2 | crunk ORG006 reports a syntax error for `margin: 4px;;`, which is valid CSS (an empty declaration). The tree-sitter CSS grammar yields an error node and `crunk-ingest` turns every hole into a syntax error. |

## Observations, not filed

- `catch_all` in ERR001 and ERR003 judges only catch-all handlers by design; `except ValueError: pass` is clean and documented as such.
- A Promise `.catch(() => {})` is not an ERR001 site; only `catch` clauses and Rust `Err` arms are.
- ERR002 does not judge a bare `f();` statement or `drop(f())`, leaving them to the compiler's `must_use`.
- `#[allow(dead_code)]` and a leading underscore do not exempt a Rust function from DEAD001.
- A `frob:tests` symref written with backslashes or a `./` prefix is rejected by TEST001 (the message says to fix the symref); a path that differs only in case is rejected too, which keeps results identical across platforms.
- LOG001 reports `eval("1")` as unresolved even when its argument is a constant string.
