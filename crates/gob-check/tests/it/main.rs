//! One integration-test binary per crate (audit M17): fewer links, one process pool.
// frob:ticket 01M5AH5JNAB2APDDP317HGFM86
mod boundary;
mod config_docs;
mod cov_small;
mod oracle_gate;
mod oracle_live;
mod pipeline;
mod small_api;
mod unique_rule_ids;
