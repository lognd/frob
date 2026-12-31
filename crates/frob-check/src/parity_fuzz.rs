//! Mutation fuzz for the parity harness (GRL v2 slice S9, `docs/design/shared/grl-v2/06-parity.md`
//! tier T3): token and line mutations of a fixture, generated from a seed so a failure replays, and the
//! third voice, [`reference_observed`], which runs a rule through `gob_plan::reference` instead of the
//! production engine.
//!
//! The seed is `FROB_PARITY_SEED` (decimal) when set, else [`DEFAULT_SEED`]; CI uses the default and the
//! nightly lane sets a rotating one. A failing mutant is printed whole by the caller so it can be kept as
//! a regression fixture.

// frob:ticket 01MADZH2P3MK15B9MZYZT3NBSF

use gob_plan::grl::parse;
use gob_text::FileInterner;

use crate::parity::{Observed, observe_lines};

/// The seed CI runs with, so a required-lane failure reproduces.
pub const DEFAULT_SEED: u64 = 0x5EED_0009;

/// The seed for this run: `FROB_PARITY_SEED` when it parses, else [`DEFAULT_SEED`].
// frob:ticket 01MADZH2P3MK15B9MZYZT3NBSF
#[must_use]
pub fn seed_from_env() -> u64 {
    std::env::var("FROB_PARITY_SEED")
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(DEFAULT_SEED)
}

/// A splitmix64 stream: tiny, deterministic and good enough to pick mutations.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    /// A stream from `seed`.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// The next 64 bits.
    // frob:ticket 01MADZH2P3MK15B9MZYZT3NBSF
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A value below `n` (`n` > 0).
    // frob:ticket 01MADZH2P3MK15B9MZYZT3NBSF
    pub fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next_u64() % u64::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0)
    }
}

/// One mutation of `text`: delete, duplicate or swap with the next one a whitespace-separated token or a
/// line, chosen by `rng`. Text with nothing to mutate comes back unchanged.
// frob:ticket 01MADZH2P3MK15B9MZYZT3NBSF
#[must_use]
pub fn mutate(text: &str, rng: &mut Rng) -> String {
    if rng.below(2) == 0 {
        let lines: Vec<&str> = text.split_inclusive('\n').collect();
        edit(&lines, rng)
    } else {
        // Tokens keep their trailing whitespace so a deleted or swapped token leaves the layout alone.
        let mut toks: Vec<&str> = Vec::new();
        let mut start = 0;
        let bytes = text.as_bytes();
        for i in 1..=bytes.len() {
            let boundary = i == bytes.len()
                || (bytes[i - 1].is_ascii_whitespace() && !bytes[i].is_ascii_whitespace());
            if boundary && text.is_char_boundary(i) {
                toks.push(&text[start..i]);
                start = i;
            }
        }
        edit(&toks, rng)
    }
}

fn edit(parts: &[&str], rng: &mut Rng) -> String {
    if parts.is_empty() {
        return String::new();
    }
    let at = rng.below(parts.len());
    let mut out: Vec<&str> = parts.to_vec();
    match rng.below(3) {
        0 => {
            out.remove(at);
        }
        1 => out.insert(at, parts[at]),
        _ if at + 1 < out.len() => out.swap(at, at + 1),
        _ => {}
    }
    out.concat()
}

/// The findings of rule file `rule_text` over `files`, computed by the reference interpreter over the
/// files' comment facts.
///
/// # Errors
/// The rule does not parse, has no rule `rule`, uses a construct the reference does not implement, or a
/// file cannot be folded.
// frob:ticket 01MADZH2P3MK15B9MZYZT3NBSF
pub fn reference_observed(
    rule: &str,
    rule_text: &str,
    files: &[(&str, &str)],
) -> Result<Vec<Observed>, String> {
    let parsed = parse(FileInterner::new().intern("rule.grl"), rule_text);
    if !parsed.is_ok() {
        return Err(format!("rule text does not parse: {:?}", parsed.errors));
    }
    let r = parsed
        .file
        .rules
        .iter()
        .find(|r| r.id.text == rule)
        .ok_or_else(|| format!("no rule {rule}"))?;
    Ok(observe_lines(rule, &fire_over_files(r, files)?))
}

/// The `(path, line)` pairs where reference rule `r` fires over the comment facts of each file.
// frob:ticket 01MB6RH3F58HZZECPKMS30YMZY
fn fire_over_files<'a>(
    r: &gob_plan::grl::ast::Rule,
    files: &[(&'a str, &str)],
) -> Result<Vec<(&'a str, u32)>, String> {
    let mut found = Vec::new();
    for (path, text) in files {
        let facts = gob_plan::reference::facts_of(path, text)?;
        for line in gob_plan::reference::fire(r, &facts).map_err(|e| e.to_string())? {
            found.push((*path, line));
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob-check/src/parity_fuzz.rs::mutate
    #[test]
    fn mutation_is_deterministic_in_the_seed_and_changes_most_inputs() {
        let text = "// TODO a\nfn a() {}\n// FIXME b\n";
        let run = |seed| {
            let mut r = Rng::new(seed);
            (0..20).map(|_| mutate(text, &mut r)).collect::<Vec<_>>()
        };
        assert_eq!(run(7), run(7));
        assert_ne!(run(7), run(8));
        assert!(run(7).iter().filter(|m| *m != text).count() >= 10);
    }

    // frob:tests crates/frob-check/src/parity_fuzz.rs::mutate
    #[test]
    fn mutating_nothing_yields_nothing_and_unicode_does_not_panic() {
        let mut r = Rng::new(1);
        assert_eq!(mutate("", &mut r), "");
        for _ in 0..50 {
            let _ = mutate("// TODO é — 日本\nfn é() {}\n", &mut r);
        }
    }
}
