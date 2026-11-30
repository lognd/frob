//! The `crunk` binary: the generic product entry, then exit.

/// Run the product and return its exit code.
fn run() -> i32 {
    // frob:ticket 01M4RN89XGXSXMSF2HV2FPSG41
    // Git-normalized digests need the content backend installed before any walk (as in frob).
    gob_git::install_content_backend();
    gob_product::main::<crunk::CrunkProduct>()
}

fn main() {
    // frob:ticket 01M8MR4ZGCA72ZCRM2PF5J1PJJ
    // A hostile, deeply nested file recurses past the default stack, so run on the big stack as
    // `frob` and `grimble` do.
    let code = gob_product::on_big_stack(run);
    // The process-exit call of this binary, as in `frob` and `grimble`.
    std::process::exit(code);
}
