//! One integration-test binary per crate (audit M17): fewer links, one process pool.
// frob:ticket 01M5AH5JFD9MVN1H1B6YHPX7GN
mod archive;
mod blob_cap;
mod branch;
mod claim_cover;
mod gen_by_id;
mod gen_code_readme;
mod gen_epic;
mod gen_glossary;
mod gen_guide;
mod gen_tour;
mod host;
mod incremental;
mod integrate;
mod layout;
mod ledger;
mod no_private_commit;
mod persisted_paths;
mod privacy;
mod redact;
mod scale;
mod scrub;
mod standing_crosscheck;
