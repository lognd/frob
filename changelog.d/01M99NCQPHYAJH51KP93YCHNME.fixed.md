CI009 reads `secrets.*`, `secrets[..]` and `toJSON(secrets)` structurally instead of matching token-like names, and CI006 and CI007 follow one level of `env.X` and `steps.*.outputs.*` indirection.
