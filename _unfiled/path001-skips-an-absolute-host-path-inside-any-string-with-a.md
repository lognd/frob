+++
id = "01M9R5KMCEGQGMEPGRFH3XWGST"
title = "PATH001 skips an absolute host path inside any string with a format placeholder (format!, println!, f-string, str.format)"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-13T17:01:04Z"
updated = "2026-12-15T15:34:50Z"
labels = ["no-criteria"]
+++

Evidence (grimble check, default config):
Rust: format!("/tmp/work-{}", id) -> no finding; println!("~other/{id}") -> none; but "/tmp/plain" and PathBuf::from("~other/x") fire.
Python: f"/tmp/work-{i}" -> none; "/tmp/work-{}".format(i) -> none (this is a plain string literal, not even a f-string); "/tmp/work-%d" % i fires; "/tmp/plain" fires.
The PATH001 page promises it fires 'for a string literal in Rust, Python, TypeScript or C#' that is a /home/<name>/, /Users/<name>/, /root/, /tmp/... or drive path, with no exemption for placeholders. A path with a hard-coded /tmp/ or /home/<name>/ prefix and an interpolated tail is the most common real-world form of the bug (it is how such paths are normally built). Look in the PATH001 scan under crates/grimble-lints/src/path*.rs for the placeholder skip. Expected: judge the literal prefix (or document the exemption).
