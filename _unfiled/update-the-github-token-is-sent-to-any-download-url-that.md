+++
id = "01M9NHZMQGATQN45GACSSGPN1S"
title = "update: the GitHub token is sent to any download URL that merely starts with the API root"
type = "bug"
category = "done"
outcome = "fixed"
priority = "medium"
points = 2
reporter = "lognd"
created = "2026-12-12T16:39:35Z"
updated = "2026-12-15T15:36:03Z"
labels = ["no-criteria"]
+++

GithubSource::get (crates/frob/src/update/source.rs) uses url.starts_with(&self.root) to decide whether to add the Authorization header. https://api.github.com.evil.example/x matches the prefix, so GH_TOKEN/GITHUB_TOKEN is sent to that host. Reproduced with a loopback test: root http://127.0.0.1:5361, download URL http://127.0.0.1:53613/a.zip received the Authorization: Bearer header. Asset URLs come from release JSON and the on-disk cache. Fix direction: compare scheme, host and port, or never attach the token in download().
