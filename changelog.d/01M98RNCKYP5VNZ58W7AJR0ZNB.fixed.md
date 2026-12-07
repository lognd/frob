COH004 no longer judges test files or `#[test]` and `#[cfg(test)]` units: a test splits into fixture scaffolding and the subject under test by design, the same reason COH003 already skips test files.
