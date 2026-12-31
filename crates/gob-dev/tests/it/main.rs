//! One integration-test binary per crate (audit M17): fewer links, one process pool.
// frob:ticket 01M5AH5JNAB2APDDP317HGFM86
mod ci_parity;
mod ci_plan;
mod cli_flags;
mod config_products;
mod cov_small;
mod dup_scan_workflow;
mod embedded;
mod fuzz_nightly;
mod inline;
mod layering;
mod owner_fns;
mod owners;
mod pinned_checker_workflow;
mod readme_status;
mod rule_pages;
mod small_api;
mod vocab_drift;
