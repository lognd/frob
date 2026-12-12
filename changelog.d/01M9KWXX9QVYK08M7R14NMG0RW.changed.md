The `frob baseline` and `frob migrate` commands read their baseline and lock files through the shared `gob_fs::read_optional`. Behaviour is unchanged.
