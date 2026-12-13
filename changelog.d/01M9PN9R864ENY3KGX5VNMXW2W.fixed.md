A cold `grimble check` on a very large Rust file now folds each distinct text once instead of once per lint, cutting a 12,000-function file from about 21 s to about 12 s.
