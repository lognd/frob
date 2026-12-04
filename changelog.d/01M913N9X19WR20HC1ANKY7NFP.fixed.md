A Rust function with thousands of consecutive let statements no longer overflows the stack: the fold sizes its lowering stack from the let chain as well as the syntax depth.
