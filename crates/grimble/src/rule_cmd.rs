//! `rule test`, `rule check`, `rule word list`, `rule word show`, `rule fmt` and `rule new`: thin verbs over `gob_plan::verbs`.
//!
//! `rule check` types the `config.*` relations from the config schema the binary ships (the job
//! the retired `compile` verb did).

// frob:ticket 01M6EXZE3ARQ1855G1KSNCFGZ5
// frob:ticket 01MA2PVHT3TA0S6SRYQ1Q38789

use std::sync::OnceLock;

use gob_plan::catalog::ConfigSchema;

/// The config schema document the binary ships, embedded so `rule check` needs no file on disk.
const SHIPPED_CONFIG_SCHEMA: &str = include_str!("../embedded/docs/schemas/config.json");

// frob:ticket 01M4M5CRRV5A6P5WHHVHXP981B
/// Type the `config.*` relations from a schema document; `None` (checking off) when it is malformed or types nothing.
pub fn schema_from_text(text: &str) -> Option<ConfigSchema> {
    let doc = match serde_json::from_str(text) {
        Ok(doc) => doc,
        Err(e) => {
            tracing::warn!(error = %e, "config schema is not valid JSON; config paths are unchecked");
            return None;
        }
    };
    let schema = ConfigSchema::from_json(&doc);
    if schema.is_empty() {
        tracing::warn!("config schema types nothing; config paths are unchecked");
        return None;
    }
    Some(schema)
}

// frob:ticket 01MA2PVHT3TA0S6SRYQ1Q38789
/// The shipped config schema, parsed once.
fn shipped_schema() -> Option<&'static ConfigSchema> {
    static SCHEMA: OnceLock<Option<ConfigSchema>> = OnceLock::new();
    SCHEMA
        .get_or_init(|| schema_from_text(SHIPPED_CONFIG_SCHEMA))
        .as_ref()
}

/// Attach plain pre-rendered rows to a payload.
fn render<T>(payload: gob_cli::Payload<T>, rows: Vec<String>) -> gob_cli::Payload<T> {
    payload.with_rendered(rows)
}

gob_product::rule_verbs!("grimble", render, shipped_schema());
