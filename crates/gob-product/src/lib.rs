//! One product front end (docs/design/shared/charter.md section 2.6, D97).
//!
//! A goblin binary is a [`Product`] impl plus [`main`]: this crate provides the generic `check`
//! and `doctor` verbs ([`Check`], [`Doctor`]), workspace discovery ([`workspace`]), the
//! no-config guard and the CLI assembly ([`cli`]). A product adds its own verbs in
//! [`Product::register`] and lists its generic verbs for reference generation with
//! [`register_commands!`].

// frob:ticket 01M47QSGHYD2EQ4552V1B4EEQZ

pub mod baseline_cmd;
mod check;
pub mod claim_fold;
mod doctor;
pub mod next_cmd;
mod product;
pub mod rule_cmd;
mod shared_pages;
pub mod workspace;

// frob:ticket 01M4CXSM408E7A05DWKENDB7V4
pub use check::{Check, shared_flags, sibling_check};
pub use doctor::Doctor;
pub use gob_check;
pub use gob_cli;
/// Re-exported so the `rule_verbs!` macro resolves `gob_plan` without every caller depending on it.
pub use gob_plan;
pub use product::{CheckOptions, Product, ProductRun};
pub use shared_pages::SHARED_PAGES;
pub use tracing;

use gob_cli::Cli;

/// The fully registered command-line root of product `P`: generic verbs, guard, then its own verbs.
pub fn cli<P: Product>() -> Cli {
    let mut cli = Cli::new(P::NAME, gob_check::build_id::display_version(P::VERSION));
    if P::REQUIRES_CONFIG {
        cli = cli.with_guard(workspace::require_config::<P>);
    }
    tracing::debug!(product = P::NAME, "generic verbs registered");
    P::register(cli.register::<Check<P>>().register::<Doctor<P>>())
}

// frob:ticket 01M8M9DVHTDQD0HC9G0BRDQX4J
/// Stack of the main thread and of every rayon worker a product binary runs on.
pub const MAIN_STACK_BYTES: usize = 256 * 1024 * 1024;

// frob:ticket 01M8M9DVHTDQD0HC9G0BRDQX4J
/// Run `f` on a thread with [`MAIN_STACK_BYTES`] of stack and size the global rayon pool alike.
///
/// The process stack is a megabyte or two, which a recursive walk of a hostile, deeply nested
/// file overflows with no finding; this is address space only, committed as used. If the thread
/// cannot start, `f` runs in place.
///
/// # Panics
///
/// Re-raises a panic of `f`.
pub fn on_big_stack<R: Send>(f: impl FnOnce() -> R + Send) -> R {
    // Err only when a global pool already exists, in which case it is kept.
    rayon::ThreadPoolBuilder::new()
        .stack_size(MAIN_STACK_BYTES)
        .build_global()
        .ok();
    let mut slot = Some(f);
    let out = std::thread::scope(|scope| {
        let spawned = std::thread::Builder::new()
            .name("main-big-stack".to_owned())
            .stack_size(MAIN_STACK_BYTES)
            .spawn_scoped(scope, || slot.take().map(|f| f()));
        match spawned {
            Ok(handle) => match handle.join() {
                Ok(out) => out,
                Err(panic) => std::panic::resume_unwind(panic),
            },
            Err(_) => None,
        }
    });
    match (out, slot) {
        (Some(out), _) => out,
        (None, Some(f)) => f(),
        (None, None) => std::process::abort(),
    }
}

// frob:accept COV001 because="reads the real process arguments, so it can only run as a binary; the frob, crunk and grimble CLI integration suites drive it end to end through their main.rs"
/// Run product `P` over the process arguments and return its exit code.
///
/// The binary passes the code to its own process exit, as `frob` does.
pub fn main<P: Product>() -> i32 {
    let cli = cli::<P>();
    match gob_rules::Registry::global().verify_unique() {
        Ok(()) => cli.run(std::env::args_os().skip(1)),
        Err(e) => cli.fail_startup(e),
    }
}

/// Submit the generic verbs of `$product` to the command inventory (reference generation).
#[macro_export]
macro_rules! register_commands {
    ($product:ty) => {
        $crate::gob_cli::inventory::submit! {
            $crate::gob_cli::CommandEntry::new(
                &<$crate::Check<$product> as $crate::gob_cli::Described>::META,
            )
        }
        $crate::gob_cli::inventory::submit! {
            $crate::gob_cli::CommandEntry::new(
                &<$crate::Doctor<$product> as $crate::gob_cli::Described>::META,
            )
        }
    };
}

#[cfg(test)]
mod big_stack_tests {
    use super::on_big_stack;

    fn depth(n: u64) -> u64 {
        let pad = [u8::try_from(n % 251).unwrap_or(0); 256];
        if n == 0 {
            u64::from(pad[0])
        } else {
            // Zero, but the optimiser cannot see it, so the frame keeps its 256 bytes.
            depth(n - 1) + (u64::from(std::hint::black_box(pad)[255]) - u64::from(pad[255]))
        }
    }

    // frob:ticket 01M8M9DVHTDQD0HC9G0BRDQX4J
    // frob:tests crates/gob-product/src/lib.rs::on_big_stack
    #[test]
    fn a_recursion_far_deeper_than_a_default_stack_survives() {
        // Around 100 MB of frames: far past a 2 MiB test thread, inside the 256 MiB stack.
        assert_eq!(on_big_stack(|| depth(200_000)), 0);
    }
}
