Standard `fs` writers and `Command::new` now have known return types, so `.unwrap()`/`.expect(..)` chained on them no longer fan out to every same-named repository method.
