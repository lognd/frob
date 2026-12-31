//! The gob-cache `repo_rule` helper: findings per (inputs digest, rule id, rule version).

use gob_cache::Cache;
use gob_rules::{RuleDef, Severity};
use gob_text::{FileInterner, Span, TextRange, TextSize};
use serde::{Deserialize, Serialize};

use crate::eval::Raw;

/// One cached finding, free of interner ids.
#[derive(Serialize, Deserialize)]
struct Stored {
    severity: Severity,
    span: Option<(String, u32, u32)>,
    message: String,
    anchor: String,
}

/// The cache key digest: the inputs digest with the rule version folded in.
fn key(inputs_digest: &str, meta: &RuleDef) -> String {
    let mut h = blake3::Hasher::new();
    h.update(inputs_digest.as_bytes());
    h.update(&meta.version.to_le_bytes());
    h.finalize().to_hex().to_string()
}

/// Looks up the findings of `meta` for `inputs_digest`; a miss or bad payload is `None`.
pub(crate) fn load(
    cache: &Cache,
    inputs_digest: &str,
    meta: &'static RuleDef,
    files: &mut FileInterner,
) -> Option<Vec<Raw>> {
    let bytes = cache.get_repo_rule(&key(inputs_digest, meta), meta.id)?;
    let stored: Vec<Stored> = match serde_json::from_slice(&bytes) {
        Ok(s) => s,
        Err(err) => {
            tracing::warn!(rule = meta.id, %err, "cached findings undecodable");
            return None;
        }
    };
    tracing::debug!(rule = meta.id, count = stored.len(), "repo rule cache hit");
    Some(
        stored
            .into_iter()
            .map(|s| Raw {
                meta,
                severity: s.severity,
                span: s.span.map(|(path, a, b)| {
                    Span::new(
                        files.intern(&path),
                        TextRange::new(TextSize::new(a), TextSize::new(b)),
                    )
                }),
                message: s.message,
                anchor: s.anchor,
            })
            .collect(),
    )
}

// frob:ticket 01MB74P77QY3V2X2GYWAPFQMSR
/// Stores the findings of `meta` for `inputs_digest`, best-effort.
pub(crate) fn store(
    cache: &Cache,
    inputs_digest: &str,
    meta: &'static RuleDef,
    files: &FileInterner,
    raws: &[Raw],
) {
    let stored: Vec<Stored> = raws
        .iter()
        .map(|r| Stored {
            severity: r.severity,
            span: r.span.and_then(|s| {
                files.path(s.file).map(|p| {
                    (
                        p.to_owned(),
                        u32::from(s.range.start()),
                        u32::from(s.range.end()),
                    )
                })
            }),
            message: r.message.clone(),
            anchor: r.anchor.clone(),
        })
        .collect();
    put_findings(
        cache,
        &key(inputs_digest, meta),
        meta.id,
        serde_json::to_vec(&stored),
    );
}

// frob:ticket 01MB74P77QY3V2X2GYWAPFQMSR
/// Store serialized findings under `key`; a serialization failure is logged and nothing is stored.
fn put_findings(cache: &Cache, key: &str, rule: &str, bytes: Result<Vec<u8>, serde_json::Error>) {
    match bytes {
        Ok(bytes) => cache.put_repo_rule(key, rule, &bytes),
        Err(err) => tracing::warn!(rule, %err, "findings not serializable"),
    }
}
