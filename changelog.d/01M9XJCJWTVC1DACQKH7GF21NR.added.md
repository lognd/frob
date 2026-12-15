`owners.toml` is now the single table of capability owners: the crates only an owner may depend on and the fn names only an owner may define. The layering test reads it, and a new architecture test fails when a fn such as `normalize_path` or `is_*test_attr*` is defined outside its owner crate (today's definitions are grandfathered and can only shrink).

`frob ticket show` now prints an "Owners" section (and an `owners` field in JSON) listing the `owners.toml` rows whose capability words appear in the ticket title, so the owner crate is visible before you write a helper.
