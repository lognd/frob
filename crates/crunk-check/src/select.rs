//! `--only` selection: names are matched as a rule id, a family or an id prefix; a name that
//! selects no rule is refused, never a silent empty run.

// frob:ticket 01M963JYKB76RNZQQGJC8B7T1C

use std::collections::BTreeSet;
use std::path::Path;

use gob_check::CheckError;

use crate::{Crunk, packs};

/// What `--only NAME` can select: every known id and family, and whether the pack ids are live.
struct Known {
    /// Ids of the product's own rules.
    own: BTreeSet<String>,
    /// Ids of the crunk-web pack.
    pack: BTreeSet<String>,
    /// Whether the pack's switch is on.
    pack_on: bool,
}

impl Known {
    /// The ids `name` selects among `ids`: an exact family or id, or an id prefix.
    fn matching(ids: &BTreeSet<String>, name: &str) -> Vec<String> {
        ids.iter()
            .filter(|id| id.starts_with(name))
            .cloned()
            .collect()
    }

    /// Up to eight known ids and families close to `name`, for the refusal message.
    fn close(&self, name: &str) -> Vec<String> {
        let stem: String = name.chars().take(3).collect();
        let mut near: BTreeSet<String> = BTreeSet::new();
        for id in self.own.iter().chain(self.pack.iter()) {
            if id.starts_with(&stem) || name.starts_with(packs::family_of(id)) {
                near.insert(id.clone());
            }
        }
        near.into_iter().take(8).collect()
    }
}

/// Every rule id crunk has: the registry rules of its product and its declared rule set.
// frob:ticket 01MA27TGQY908Q8T0XX4RM54J3
pub(crate) fn own_rule_ids() -> BTreeSet<String> {
    let mut own: BTreeSet<String> = gob_rules::Registry::global()
        .iter()
        .filter(|m| m.product == crate::PRODUCT)
        .map(|m| m.id.to_owned())
        .collect();
    own.extend(
        gob_check::Product::rule_set(&Crunk::default())
            .defs()
            .map(|d| d.id.to_owned()),
    );
    own
}

/// The ids and switch state of the project at `root`.
fn known(root: &Path) -> Known {
    let own = own_rule_ids();
    // frob:ticket 01M96D32GDPJXKRH3Y1D1PJXCB
    // An unusable crunk.toml says nothing about the switch: do not claim the pack is off (the run
    // itself reports the config error).
    let pack_on = crunk_spec::load_spec(root).map_or(true, |s| s.packs.crunk_web);
    Known {
        own,
        pack: packs::rule_ids().into_iter().map(str::to_owned).collect(),
        pack_on,
    }
}

/// The refusal for a name that selects nothing.
fn refused(k: &Known, name: &str) -> CheckError {
    if let Some(why) = crate::web_pack::refusal(name, k.pack_on) {
        return CheckError::Only(why);
    }
    let close = k.close(name);
    let hint = if close.is_empty() {
        "see `crunk rule catalog` and docs/reference/rules".to_owned()
    } else {
        format!("close matches: {}", close.join(", "))
    };
    CheckError::Only(format!(
        "`{name}` is neither a rule family, a rule id nor an id prefix ({hint})"
    ))
}

/// The `--only` names to run: prefixes expanded to ids, and every name checked to select a rule.
///
/// # Errors
/// [`CheckError::Only`] for an empty name, a name no rule matches, or a pack rule while the pack
/// is off.
pub fn normalize(root: &Path, only: &[String]) -> Result<Vec<String>, CheckError> {
    if only.is_empty() {
        return Ok(Vec::new());
    }
    let k = known(root);
    let families: BTreeSet<&str> = k
        .own
        .iter()
        .chain(k.pack.iter())
        .map(|id| packs::family_of(id))
        .collect();
    let mut out = Vec::new();
    for raw in only {
        let name = raw.trim().to_ascii_uppercase();
        if name.is_empty() {
            return Err(CheckError::Only(
                "`--only` got an empty name; give a rule id (CONTRAST001), a family (CONTRAST) or an id prefix".to_owned(),
            ));
        }
        let mut hits = Known::matching(&k.own, &name);
        if k.pack_on {
            hits.extend(Known::matching(&k.pack, &name));
        }
        if hits.is_empty() {
            return Err(refused(&k, &name));
        }
        let exact = families.contains(name.as_str()) || hits.contains(&name);
        if exact {
            out.push(name);
        } else {
            out.extend(hits);
        }
    }
    tracing::debug!(selected = out.len(), "--only names resolved");
    Ok(out)
}
