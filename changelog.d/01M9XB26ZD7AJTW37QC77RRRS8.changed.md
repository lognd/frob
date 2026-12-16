PROC002 resolves a print macro through the import system, so `use std::println as say; say!(..)` is flagged; a name it cannot place keeps its written spelling and is never dropped
