cargo dev publish now runs cargo publish with --no-verify, a scrubbed environment and the registry token as its only explicit secret, so dependency build scripts never run with the token in reach.
