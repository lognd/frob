ERR001 now flags an empty Rust `Err` handler spelled `Result::Err(_)`, `if let Err(_e)`, an or-pattern of `Err` arms, or with only a comment in its body.
