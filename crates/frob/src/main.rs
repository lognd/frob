//! The `frob` binary: the generic product entry, then exit.

/// Runs the product with each discovered repository shared for the whole command.
fn run_scoped() -> i32 {
    // frob:ticket 01M9N1GDHZEJJE83AZY2VQ4D4F
    frob_cli::update::sweep_previous();
    gob_git::install_content_backend();
    // One process is one command: share each discovered repository for its whole run.
    let _scope = gob_git::DiscoverScope::begin();
    gob_product::main::<frob_cli::FrobProduct>()
}

fn main() {
    // frob:ticket 01M8M9DVHTDQD0HC9G0BRDQX4J
    let code = gob_product::on_big_stack(run_scoped);
    // The only process-exit call in the workspace outside gob-exec and gob-git.
    std::process::exit(code);
}
