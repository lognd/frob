The Rust LOG001 scanner indexes the uses of each block once, so a block with many let bindings is no longer rescanned for every binding.
