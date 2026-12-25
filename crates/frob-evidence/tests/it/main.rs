//! One integration-test binary per crate (audit M17): fewer links, one process pool.
// frob:ticket 01M5AH5JNAB2APDDP317HGFM86
mod attestation;
mod bind;
mod capture_home;
mod commit_provider;
mod coverage;
mod coverage_cpp;
mod coverage_csharp;
mod coverage_js;
mod coverage_python;
mod coverage_rust;
mod design;
mod dotnet;
mod evidence;
mod evidence_class;
mod file_committed;
mod import_crunk;
mod import_v1;
mod js_path;
mod providers;
mod regression;
mod reuse;
mod review_attest;
mod small_api;
mod summary;
mod tie;
mod unity;
