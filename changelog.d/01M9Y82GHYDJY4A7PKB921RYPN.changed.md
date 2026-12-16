TESTQ resolves a Rust assertion macro through the import system, so `use std::assert_eq as same; same!(..)` counts as an assertion; a macro it cannot place keeps its written name and is never dropped
