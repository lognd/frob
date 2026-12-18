//! The adoption ladder (`docs/design/shared/adoption.md` section 4, slice AD5): `[adoption] level` and `LADDER001`.
//!
//! A repository that writes `[adoption] level = N` states a fact: every predicate of levels 0 to N
//! holds today. `LADDER001` (Error) fires when one stops holding or when the level is lowered or
//! removed against the `[check] base` ref, so the ratchet only goes up. A repository without the
//! key is never judged: a heuristic never fails a build, only an opt-in does.
//!
//! Only the levels whose predicates are cheap, deterministic facts are evaluable; a higher level
//! is refused (an Error naming the highest) rather than trusted, so the file never lies.

// frob:ticket 01MA567V9PQ0KZY3ARC2VS2NWF

use std::path::Path;

use gob_check::Snapshot;
use gob_config::ConfigTable;
use gob_rules::{Finding, Rule, RuleId, Severity};
use gob_text::{FileInterner, Span, TextRange, TextSize};

use crate::product::Frob;

/// The highest level whose predicates are evaluated today (`Observe` and `Gate`).
pub const MAX_LEVEL: u8 = 1;

/// The `[adoption]` table of `frob.toml`.
#[derive(Debug, Clone, ConfigTable)]
#[config(table = "adoption")]
pub struct AdoptionTable {
    /// The highest adoption level this repository holds (0 observe, 1 gate); absent means no ratchet.
    pub level: Option<u8>,
}

/// A repository that declared an adoption level and no longer holds it.
///
/// With `[adoption] level = N` set, the rule fires once per predicate of levels 0 to N that no
/// longer holds (level 1 needs a CI workflow that runs `frob check`), and when the level is lower
/// at the working tree than at the `[check] base` ref, or removed. A level this frob cannot yet
/// evaluate fires too, so the declared level is never taken on trust. A repository with no
/// `[adoption]` level is never judged.
///
/// ## Remedy
///
/// Restore the named predicate with the command in the message. Raising the level is free; there
/// is no waiver yet, so a deliberate lowering waits for the approval path of the adoption design.
#[derive(Debug, Clone, Copy, Default, Rule)]
#[rule(
    id = "LADDER001",
    slug = "adoption-regressed",
    family = "LADDER",
    severity = Error,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Ladder001;

/// A machine predicate over repository facts, named in the finding that its failure raises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Predicate {
    /// `frob.toml` parses (judged by loading it, so it holds whenever this rule runs).
    ConfigParses,
    /// Some workflow under `.github/workflows` runs `frob check`.
    CiRunsCheck,
}

impl Predicate {
    /// The predicate's name in `adoption.md`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::ConfigParses => "config.parses",
            Self::CiRunsCheck => "ci.runs_check",
        }
    }

    /// The fact that is missing and the command that restores it.
    #[must_use]
    pub fn restore(self) -> &'static str {
        match self {
            Self::ConfigParses => {
                "frob.toml no longer parses; fix it (`frob doctor` names the key)"
            }
            Self::CiRunsCheck => {
                "no CI workflow under .github/workflows runs `frob check`; `frob next --ci` prints the step to add"
            }
        }
    }

    /// Whether the predicate holds given the CI `workflows` (path, text).
    fn holds(self, workflows: &[(String, String)]) -> bool {
        match self {
            Self::ConfigParses => true,
            Self::CiRunsCheck => gob_check::adoption::runs_frob_check(workflows),
        }
    }
}

/// The predicates a repository at `level` must satisfy: those of every level up to and including it.
#[must_use]
pub fn predicates(level: u8) -> Vec<Predicate> {
    let mut out = vec![Predicate::ConfigParses];
    if level >= 1 {
        out.push(Predicate::CiRunsCheck);
    }
    out
}

/// The `[adoption] level` in a `frob.toml` text, `None` when absent or not a small integer.
fn level_in(text: &str) -> Option<u8> {
    let table: toml::Table = text.parse().ok()?;
    let level = table
        .get("adoption")?
        .as_table()?
        .get("level")?
        .as_integer()?;
    u8::try_from(level).ok()
}

/// The `[adoption] level` committed at `base_ref`, `None` when the ref has no `frob.toml` or no level.
fn base_level(root: &Path, base_ref: &str) -> Option<u8> {
    let repo = gob_git::Repo::discover_shared(root).ok()?;
    let bytes = repo
        .read_blob_at_capped(base_ref, "frob.toml", gob_fs::MAX_CONFIG_BYTES)
        .inspect_err(|err| tracing::debug!(%err, base_ref, "no frob.toml at the base ref"))
        .ok()
        .flatten()?;
    level_in(&String::from_utf8(bytes).ok()?)
}

fn rule_id() -> RuleId {
    Ladder001
        .meta()
        .rule_id()
        .unwrap_or_else(|e| unreachable!("derive validates the id: {e}"))
}

/// The messages of every way the repository at `root` falls short of its declared level.
///
/// `head` is the working-tree level, `base` the level at the base ref, `workflows` the CI files.
fn problems(head: Option<u8>, base: Option<u8>, workflows: &[(String, String)]) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(was) = base
        && head.is_none_or(|now| now < was)
    {
        let now = head.map_or("removed".to_owned(), |n| format!("lowered to {n}"));
        out.push(format!(
            "`[adoption] level` was {was} at the base ref and is {now}; the ratchet only goes up, and a deliberate lowering needs an approved waiver"
        ));
    }
    let Some(level) = head else {
        return out;
    };
    if level > MAX_LEVEL {
        out.push(format!(
            "`[adoption] level = {level}` needs predicates this frob does not evaluate yet (highest evaluable level: {MAX_LEVEL}); declare {MAX_LEVEL} or lower so the file never claims more than is checked"
        ));
        return out;
    }
    for p in predicates(level) {
        if !p.holds(workflows) {
            out.push(format!(
                "`[adoption] level = {level}` is declared but `{}` no longer holds: {}",
                p.name(),
                p.restore()
            ));
        }
    }
    out
}

/// The `LADDER001` findings of the repository at `root` against `base_ref`.
pub(crate) fn findings(
    snap: &Snapshot<Frob>,
    files: &mut FileInterner,
    base_ref: Option<&str>,
) -> Vec<Finding> {
    let root = &snap.core.root;
    let head = match gob_config::load::<AdoptionTable>(root, "frob") {
        Ok(t) => t.value.level,
        Err(err) => {
            tracing::warn!(%err, "LADDER001: [adoption] unreadable; not judged");
            return Vec::new();
        }
    };
    let base_ref = base_ref.map_or_else(
        || gob_check::CheckTable::load(root, "frob").map_or_else(|_| "main".to_owned(), |t| t.base),
        str::to_owned,
    );
    let base = base_level(root, &base_ref);
    let workflows = gob_check::adoption::read_workflows(root);
    tracing::debug!(?head, ?base, base_ref, "ladder judged");
    let file = files.intern("frob.toml");
    let span = Span::new(file, TextRange::empty(TextSize::new(0)));
    problems(head, base, &workflows)
        .into_iter()
        .map(|msg| {
            Finding::new(
                rule_id(),
                Severity::Error,
                Some(span),
                msg,
                "adoption.level",
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ci(text: &str) -> Vec<(String, String)> {
        vec![(".github/workflows/ci.yml".to_owned(), text.to_owned())]
    }

    // frob:tests crates/frob-check/src/ladder.rs::level_in
    #[test]
    fn the_level_is_read_from_the_adoption_table() {
        assert_eq!(level_in("[adoption]\nlevel = 1\n"), Some(1));
        assert_eq!(level_in("[check]\nbase = \"main\"\n"), None);
        assert_eq!(level_in("[adoption]\nlevel = -1\n"), None);
        assert_eq!(level_in("not toml ["), None);
    }

    // frob:tests crates/frob-check/src/ladder.rs::problems
    #[test]
    fn a_repository_without_a_level_is_never_judged() {
        assert!(problems(None, None, &[]).is_empty());
    }

    // frob:tests crates/frob-check/src/ladder.rs::problems
    #[test]
    fn level_zero_holds_without_ci_and_level_one_needs_the_check_step() {
        assert!(problems(Some(0), None, &[]).is_empty());
        let missing = problems(Some(1), None, &ci("run: cargo test"));
        assert_eq!(missing.len(), 1);
        assert!(missing[0].contains("ci.runs_check"), "{missing:?}");
        assert!(problems(Some(1), None, &ci("run: frob check")).is_empty());
    }

    // frob:tests crates/frob-check/src/ladder.rs::problems
    #[test]
    fn lowering_or_removing_the_level_against_the_base_is_a_regression() {
        let green = ci("run: frob check");
        assert_eq!(problems(Some(0), Some(1), &green).len(), 1);
        assert_eq!(problems(None, Some(0), &green).len(), 1);
        assert!(problems(Some(1), Some(0), &green).is_empty());
        assert!(problems(Some(1), Some(1), &green).is_empty());
    }

    // frob:tests crates/frob-check/src/ladder.rs::problems
    #[test]
    fn a_level_this_frob_cannot_evaluate_is_refused() {
        let found = problems(Some(3), None, &ci("run: frob check"));
        assert_eq!(found.len(), 1);
        assert!(found[0].contains("does not evaluate"), "{found:?}");
    }
}
