The Windows CI job installs only nextest with `install-action`; installing `cargo-insta` there failed on the runner image having no `unzip`, which was mistaken for a bash startup failure.
