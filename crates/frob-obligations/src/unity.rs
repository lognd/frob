//! The opt-in `unity` pack as the obligation rules read it: which fields the engine writes.
//!
//! The first vocabulary names engine entry points (COV001 roots). The second names serialized state:
//! a `[SerializeField]` field, or a public instance field of a type deriving from `MonoBehaviour` or
//! `ScriptableObject`, is written from outside the code (scenes, prefabs, the Inspector), so a
//! never-assigned report does not fire for it. With the pack disabled nothing is external.

// frob:ticket 01M44YQY6KR3NCCNGKJ9QK3N9A

use std::collections::BTreeSet;
use std::path::Path;

use frob_tests::reach::{Sources, engine_derived_types, leading_attribute_specs};
use gob_ir::engine::FieldFacts;
use gob_packs::unity::{self, UnityGate, UnityPack};
use gob_rules::{Finding, RuleDecl, Severity};
use gob_symbols::{FieldWrites, SymbolGraph, SymbolKind, SymbolRecord, Symref};
use gob_text::{FileInterner, Span};

use crate::rules::{
    unity001::Unity001, unity002::Unity002, unity003::Unity003, unity004::Unity004,
};
use crate::todo::range;
use crate::util::{def_id, finding_def};

/// The gate that says where the unity pack is on, with the pack itself.
pub type EnabledPack = (UnityGate, UnityPack);

/// The pack and the gate that says where it is on, when the root config enables it.
pub fn enabled_pack(root: &Path) -> Option<EnabledPack> {
    let config = gob_fs::read_repo_file_capped(root, "frob.toml", gob_fs::MAX_CONFIG_BYTES)
        .ok()
        .flatten()?;
    let gate = match UnityGate::parse("frob.toml", &config) {
        Ok(g) if g.is_enabled() => g,
        Ok(_) => return None,
        Err(e) => {
            tracing::warn!(error = %e, "frob.toml [packs] unreadable; unity pack treated as disabled");
            return None;
        }
    };
    match UnityPack::builtin() {
        Ok(p) => Some((gate, p)),
        Err(e) => {
            tracing::error!(error = %e, "built-in {} pack is invalid", unity::NAME);
            None
        }
    }
}

/// True for a `.cs` record.
fn is_cs(r: &SymbolRecord) -> bool {
    Path::new(r.symref.path())
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("cs"))
}

/// The C# attribute that makes a nested type's public fields serialized.
const SERIALIZABLE: &str = "Serializable";

/// One declaration the never-written scan looks at.
struct Candidate {
    symref: Symref,
    name: String,
    initialized: bool,
    facts_owner: Option<Symref>,
    attributes: Vec<String>,
    words: Vec<String>,
    is_property: bool,
}

/// Reads `rec` (a field, or an auto-property carrying `[field: ...]` attributes) as a candidate.
fn candidate(rec: &SymbolRecord, sources: &mut Sources) -> Option<Candidate> {
    let is_property = match rec.kind {
        SymbolKind::Field => false,
        SymbolKind::Property => true,
        _ => return None,
    };
    let name = rec.symref.name()?.to_owned();
    let span = record_text(rec, sources)?;
    let (specs, after) = leading_attribute_specs(span, 0);
    let rest = span.get(after..)?;
    let attributes: Vec<String> = specs
        .into_iter()
        .filter(|(target, _)| !is_property || target.as_deref() == Some("field"))
        .map(|(_, n)| n)
        .collect();
    let header_end = rest.find(['=', ';', '{']).unwrap_or(rest.len());
    let words: Vec<String> = rest[..header_end]
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect();
    let initialized = is_property && {
        let tail = rest.rfind('}').map_or("", |i| rest[i + 1..].trim_start());
        tail.starts_with('=') && !tail.starts_with("==") && !tail.starts_with("=>")
    };
    // An auto-property without a `field:` attribute, or a computed property, is not a field candidate.
    if is_property && (attributes.is_empty() || !rest.contains("get;") && !rest.contains("get ;")) {
        return None;
    }
    Some(Candidate {
        symref: rec.symref.clone(),
        name,
        initialized,
        facts_owner: rec.parent.clone(),
        attributes,
        words,
        is_property,
    })
}

/// True when the enabled `unity` pack gives `c` an external writer (a serialized field the engine assigns).
fn has_external_writer(
    c: &Candidate,
    pack: Option<&(UnityGate, UnityPack)>,
    engine_types: &BTreeSet<Symref>,
) -> bool {
    pack.is_some_and(|(gate, p)| {
        let has = |w: &str| c.words.iter().any(|x| x == w);
        let facts = FieldFacts {
            attributes: &c.attributes,
            is_public: has("public"),
            is_static: has("static"),
            is_const: has("const"),
            is_readonly: has("readonly"),
            is_property: c.is_property,
            owner_is_engine: c
                .facts_owner
                .as_ref()
                .is_some_and(|o| engine_types.contains(o)),
        };
        gate.is_active_for(c.symref.path()) && p.vocab.has_external_writer(&facts)
    })
}

/// The `.cs` file paths of `graph` and the field candidates declared in them.
fn cs_candidates<'g>(
    graph: &'g SymbolGraph,
    sources: &mut Sources,
) -> (BTreeSet<&'g str>, Vec<Candidate>) {
    let mut paths: BTreeSet<&str> = BTreeSet::new();
    let mut candidates = Vec::new();
    for r in graph.records().filter(|r| is_cs(r)) {
        paths.insert(r.symref.path());
        if let Some(c) = candidate(r, sources) {
            candidates.push(c);
        }
    }
    (paths, candidates)
}

/// The field-write graph of the `.cs` files at `paths`.
fn written_in(paths: &BTreeSet<&str>, sources: &mut Sources) -> FieldWrites {
    let mut writes = FieldWrites::default();
    for p in paths {
        if let Some(text) = sources.get(p) {
            writes.scan_file(p, text);
        }
    }
    writes
}

/// The source text `rec` spans, when it is readable.
fn record_text<'s>(rec: &SymbolRecord, sources: &'s mut Sources) -> Option<&'s str> {
    let start = usize::try_from(u32::from(rec.span.start())).ok()?;
    let end = usize::try_from(u32::from(rec.span.end())).ok()?;
    sources.get(rec.symref.path())?.get(start..end)
}

/// True when the type declared by `rec` carries a `[Serializable]` attribute.
fn is_serializable_type(rec: &SymbolRecord, sources: &mut Sources) -> bool {
    record_text(rec, sources).is_some_and(|text| {
        leading_attribute_specs(text, 0)
            .0
            .iter()
            .any(|(_, n)| n == SERIALIZABLE)
    })
}

/// The `[Serializable]` types nested directly in an engine type: their public fields are serialized.
fn serializable_nested(
    graph: &SymbolGraph,
    sources: &mut Sources,
    engine_types: &BTreeSet<Symref>,
) -> BTreeSet<Symref> {
    let nested: BTreeSet<Symref> = graph
        .records()
        .filter(|r| {
            is_cs(r)
                && matches!(r.kind, SymbolKind::Class | SymbolKind::Struct)
                && r.parent.as_ref().is_some_and(|p| engine_types.contains(p))
        })
        .filter(|r| is_serializable_type(r, sources))
        .map(|r| r.symref.clone())
        .collect();
    tracing::debug!(types = nested.len(), "serializable nested types found");
    nested
}

/// C# fields no code assigns and the engine does not write either, sorted.
///
/// A candidate is a field, or an auto-property with `[field: ...]` attributes. It counts as written
/// when its name is assigned anywhere in the repository's `.cs` files (a lexical, name-based scan) or
/// it has an initializer; the writes are a [`FieldWrites`] graph. With the root config's `unity` pack enabled for the file, a serialized field
/// (`[SerializeField]`, or public on a `MonoBehaviour`/`ScriptableObject` type or on a `[Serializable]`
/// class nested in one) has an external writer
/// and is not reported; `[NonSerialized]`, static, const and readonly members still are. With the pack
/// disabled every unassigned field is reported.
pub fn never_written_fields(root: &Path, graph: &SymbolGraph) -> Vec<Symref> {
    let mut sources = Sources::new(root);
    let pack = enabled_pack(root);
    let mut engine_types: BTreeSet<Symref> = match &pack {
        Some((_, p)) => engine_derived_types(graph, &mut sources, &p.vocab),
        None => BTreeSet::new(),
    };
    // A `[Serializable]` class nested in an engine type serializes its public fields like the engine type.
    let nested = serializable_nested(graph, &mut sources, &engine_types);
    engine_types.extend(nested);
    let unwritten = unwritten_candidates(graph, &mut sources);
    without_external_writer(unwritten, pack.as_ref(), &engine_types)
}

/// The candidates that are not initialized and whose name no `.cs` file assigns.
fn unwritten_candidates(graph: &SymbolGraph, sources: &mut Sources) -> Vec<Candidate> {
    let (paths, candidates) = cs_candidates(graph, sources);
    let written = written_in(&paths, sources);
    candidates
        .into_iter()
        .filter(|c| !(c.initialized || written.is_written(&c.name)))
        .collect()
}

/// The symrefs of `candidates` that nothing outside the code writes, sorted.
fn without_external_writer(
    candidates: Vec<Candidate>,
    pack: Option<&(UnityGate, UnityPack)>,
    engine_types: &BTreeSet<Symref>,
) -> Vec<Symref> {
    let mut out = Vec::new();
    for c in candidates {
        let external = has_external_writer(&c, pack, engine_types);
        if external {
            tracing::debug!(symref = %c.symref, "serialized field has an external writer");
            continue;
        }
        tracing::info!(symref = %c.symref, "field is never written");
        out.push(c.symref);
    }
    out.sort();
    out
}

// frob:ticket 01M44YQZ1A507E2J3JETAWMMAV
/// What the `.meta` pairing and GUID scan found over a set of tracked paths.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct MetaReport {
    /// Assets (files and folders) with no tracked `.meta`, sorted.
    pub missing: Vec<String>,
    /// Tracked `.meta` files whose asset is not tracked, sorted.
    pub orphans: Vec<String>,
    /// GUIDs shared by two or more `.meta` files, with the sorted files.
    pub duplicates: Vec<(String, Vec<String>)>,
    /// `.meta` files with a missing or malformed `guid:` line, sorted.
    pub malformed: Vec<String>,
}

/// True when Unity skips `name`: leading dot, trailing `~`, `cvs`, or a `.tmp` extension.
fn unity_ignored_name(name: &str) -> bool {
    name.starts_with('.')
        || name.ends_with('~')
        || name.eq_ignore_ascii_case("cvs")
        || Path::new(name)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("tmp"))
}

/// True when any slash-separated segment of `path` is a Unity-ignored name.
fn unity_ignored(path: &str) -> bool {
    for seg in path.split('/') {
        if unity_ignored_name(seg) {
            return true;
        }
    }
    false
}

/// The asset roots `.meta` pairing covers: `Assets` and every embedded package under `Packages`.
///
/// A folder under `Packages/` is embedded when it tracks a `package.json`; registry packages live in
/// the untracked `Library/PackageCache`. `Packages/manifest.json` and `packages-lock.json` sit outside
/// any package, so they are never in scope.
fn asset_roots(tracked: &BTreeSet<&str>) -> Vec<String> {
    let mut roots = vec!["Assets".to_owned()];
    for p in tracked {
        let Some(rest) = p.strip_prefix("Packages/") else {
            continue;
        };
        if let Some((pkg, "package.json")) = rest.split_once('/') {
            roots.push(format!("Packages/{pkg}"));
        }
    }
    roots
}

/// The `guid:` value of a `.meta` body, when it is 32 hex digits (lowercased).
fn parse_guid(text: &str) -> Option<String> {
    let v = text.lines().find_map(|l| l.strip_prefix("guid:"))?.trim();
    (v.len() == 32 && v.bytes().all(|b| b.is_ascii_hexdigit())).then(|| v.to_ascii_lowercase())
}

/// Scan `tracked` (repo-relative, slash-separated, git-tracked) for `.meta` problems.
///
/// `read_meta` returns the text of a tracked `.meta`, or `None` when it cannot be read; an unreadable
/// or guid-less `.meta` contributes to `malformed` (readable but bad) and never to duplicates.
pub(crate) fn scan_meta(
    tracked: &[String],
    read_meta: impl Fn(&str) -> Option<String>,
) -> MetaReport {
    let set: BTreeSet<&str> = tracked.iter().map(String::as_str).collect();
    let roots = asset_roots(&set);
    let (assets, required, metas) = classify_assets(&set, &roots);
    let mut report = MetaReport {
        missing: missing_metas(&required, &set),
        ..MetaReport::default()
    };
    scan_guids(&metas, &assets, &read_meta, &mut report);
    report
}

/// Split the tracked paths under `roots` into every asset, the assets that need a `.meta`, and the `.meta` files.
fn classify_assets<'a>(
    set: &BTreeSet<&'a str>,
    roots: &[String],
) -> (BTreeSet<String>, BTreeSet<String>, Vec<&'a str>) {
    // Every tracked asset or folder under a root, minus the roots themselves.
    let mut assets: BTreeSet<String> = roots.iter().cloned().collect();
    let mut required: BTreeSet<String> = BTreeSet::new();
    let mut metas: Vec<&str> = Vec::new();
    for p in set {
        let Some(root) = roots.iter().find(|r| {
            p.strip_prefix(r.as_str())
                .is_some_and(|t| t.starts_with('/'))
        }) else {
            continue;
        };
        if unity_ignored(p) {
            tracing::trace!(path = p, "unity-ignored path skipped");
            continue;
        }
        if Path::new(p)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("meta"))
        {
            metas.push(p);
            continue;
        }
        required.insert((*p).to_owned());
        assets.insert((*p).to_owned());
        let mut dir = *p;
        while let Some((parent, _)) = dir.rsplit_once('/') {
            if parent.len() <= root.len() {
                break;
            }
            required.insert(parent.to_owned());
            assets.insert(parent.to_owned());
            dir = parent;
        }
    }
    (assets, required, metas)
}

/// The `required` assets that have no tracked `.meta` in `set`, in order.
fn missing_metas(required: &BTreeSet<String>, set: &BTreeSet<&str>) -> Vec<String> {
    let mut missing = Vec::new();
    for a in required {
        if !set.contains(format!("{a}.meta").as_str()) {
            tracing::info!(asset = a, "tracked asset has no .meta");
            missing.push(a.clone());
        }
    }
    missing
}

/// Fill `report` with the orphan, malformed and duplicate-guid problems of `metas`.
fn scan_guids(
    metas: &[&str],
    assets: &BTreeSet<String>,
    read_meta: &impl Fn(&str) -> Option<String>,
    report: &mut MetaReport,
) {
    let mut by_guid: std::collections::BTreeMap<String, Vec<String>> =
        std::collections::BTreeMap::default();
    for m in metas.iter().copied() {
        let asset = m.strip_suffix(".meta").unwrap_or(m);
        if !assets.contains(asset) {
            tracing::info!(meta = m, "tracked .meta has no tracked asset");
            report.orphans.push(m.to_owned());
        }
        let guid = match read_meta(m) {
            Some(text) => parse_guid(&text),
            None => None,
        };
        if let Some(g) = guid {
            by_guid.entry(g).or_default().push(m.to_owned());
        } else {
            tracing::warn!(meta = m, "no readable 32-hex guid in .meta");
            report.malformed.push(m.to_owned());
        }
    }
    report.duplicates = by_guid.into_iter().filter(|(_, f)| f.len() > 1).collect();
    for (g, f) in &report.duplicates {
        tracing::info!(guid = g, files = f.len(), "duplicate guid");
    }
}

/// The git-tracked paths under `root`: `HEAD` plus the staged changes, else a gitignore-aware walk.
pub(crate) fn tracked_paths(root: &Path) -> Vec<String> {
    match tracked_from_git(root) {
        Ok(v) => v,
        Err(why) => {
            tracing::debug!(%why, "no usable git repo for unity .meta scan; walking the tree");
            match gob_walk::walk_paths(root, &gob_walk::WalkConfig::default()) {
                Ok(w) => w.files.into_iter().map(|e| e.path).collect(),
                Err(e) => {
                    tracing::warn!(error = %e, "unity .meta scan could not list files");
                    Vec::new()
                }
            }
        }
    }
}

/// The tracked paths minus those the `[check] exclude` globs remove from the check walk, so a
/// path-listing rule honours the same excludes as every walking rule.
// frob:ticket 01M9P49CH0CGSB9RZYD1H47B6B
pub(crate) fn checked_paths(root: &Path) -> Vec<String> {
    let tracked = tracked_paths(root);
    let exclude = match gob_check::CheckTable::load(root, "frob") {
        Ok(t) => t.exclude,
        Err(e) => {
            tracing::debug!(error = %e, "no readable [check] table; no excludes applied");
            return tracked;
        }
    };
    if exclude.is_empty() {
        return tracked;
    }
    let walk = |exclude: Vec<String>| {
        gob_walk::walk_paths(
            root,
            &gob_walk::WalkConfig {
                exclude,
                ..gob_walk::WalkConfig::default()
            },
        )
        .map(|w| {
            w.files
                .into_iter()
                .map(|e| e.path)
                .collect::<std::collections::HashSet<_>>()
        })
    };
    match (walk(Vec::new()), walk(exclude)) {
        (Ok(all), Ok(kept)) => tracked
            .into_iter()
            .filter(|p| !all.contains(p) || kept.contains(p))
            .collect(),
        (_, Err(e)) | (Err(e), _) => {
            tracing::warn!(error = %e, "[check] exclude could not be applied to the path listing");
            tracked
        }
    }
}

/// `HEAD` tree adjusted by `HEAD` vs index, when `root` is the work tree of a repo with a commit.
fn tracked_from_git(root: &Path) -> Result<Vec<String>, String> {
    use gob_git::{ChangeKind, Repo, TreeRef};
    let repo = Repo::discover(root).map_err(|e| e.to_string())?;
    let same = repo
        .work_dir()
        .and_then(|w| Some((gob_fs::canonical(w).ok()?, gob_fs::canonical(root).ok()?)))
        .is_some_and(|(a, b)| a == b);
    if !same {
        return Err("root is not the repo work tree".to_owned());
    }
    let mut set: BTreeSet<String> = repo
        .tracked_files_at("HEAD")
        .map_err(|e| e.to_string())?
        .into_iter()
        .collect();
    for c in repo
        .diff_names(&TreeRef::Head, &TreeRef::Index)
        .map_err(|e| e.to_string())?
    {
        match c.kind {
            ChangeKind::Added => set.insert(c.path),
            ChangeKind::Deleted => set.remove(&c.path),
            ChangeKind::Modified => false,
        };
    }
    Ok(set.into_iter().collect())
}

/// The `.meta` report for `root` when the unity pack is enabled; `None` when it is off.
pub(crate) fn meta_report(root: &Path, pack: Option<&EnabledPack>) -> Option<MetaReport> {
    pack?;
    let tracked = tracked_paths(root);
    tracing::debug!(tracked = tracked.len(), "unity .meta scan");
    Some(scan_meta(&tracked, |m| {
        gob_fs::read_repo_file_capped(root, m, gob_fs::MAX_CONFIG_BYTES)
            .ok()
            .flatten()
    }))
}

/// A finding of `def` anchored at the start of the repo file `path`.
fn at_file(
    def: &gob_rules::RuleDef,
    files: &mut FileInterner,
    path: &str,
    message: String,
    anchor: &str,
) -> Finding {
    let span = Span::new(files.intern(path), range(0, 0));
    finding_def(def, Some(span), message, anchor)
}

/// One finding of `def` per path `pick` takes from the `.meta` report; none when the pack is off.
fn per_path(
    root: &Path,
    pack: Option<&EnabledPack>,
    files: &mut FileInterner,
    def: &gob_rules::RuleDef,
    select: fn(&MetaReport) -> &[String],
    message: fn(&str) -> String,
) -> Vec<Finding> {
    let Some(r) = meta_report(root, pack) else {
        return Vec::new();
    };
    select(&r)
        .iter()
        .map(|p| at_file(def, files, p, message(p), p))
        .collect()
}

/// UNITY001: one finding per tracked asset or folder with no tracked `.meta`.
pub(crate) fn unity001(
    root: &Path,
    pack: Option<&EnabledPack>,
    files: &mut FileInterner,
) -> Vec<Finding> {
    per_path(
        root,
        pack,
        files,
        Unity001::DEF,
        |r| &r.missing,
        |a| format!("`{a}` is tracked but `{a}.meta` is not; Unity would assign a fresh guid"),
    )
}

/// UNITY002: one finding per tracked `.meta` whose asset is not tracked.
pub(crate) fn unity002(
    root: &Path,
    pack: Option<&EnabledPack>,
    files: &mut FileInterner,
) -> Vec<Finding> {
    per_path(
        root,
        pack,
        files,
        Unity002::DEF,
        |r| &r.orphans,
        |m| format!("`{m}` is tracked but its asset is not"),
    )
}

/// UNITY003: one Error per duplicated guid naming every file, plus Unresolved for unreadable guids.
pub(crate) fn unity003(
    root: &Path,
    pack: Option<&EnabledPack>,
    files: &mut FileInterner,
) -> Vec<Finding> {
    let Some(r) = meta_report(root, pack) else {
        return Vec::new();
    };
    let mut out: Vec<Finding> = r
        .duplicates
        .iter()
        .map(|(guid, metas)| {
            let names = metas
                .iter()
                .map(|m| format!("`{m}`"))
                .collect::<Vec<_>>()
                .join(", ");
            let msg = format!("guid {guid} is shared by {names}");
            at_file(Unity003::DEF, files, &metas[0], msg, guid)
        })
        .collect();
    for m in &r.malformed {
        let span = Span::new(files.intern(m), range(0, 0));
        out.push(Finding::new(
            def_id(Unity003::DEF),
            Severity::Unresolved,
            Some(span),
            format!("`{m}` has no readable 32-hex `guid:` line; duplicates cannot be checked"),
            m,
        ));
    }
    out
}

// frob:ticket 01M5FRZGDQ88QYMF8R547WNTP3
/// UNITY004: one finding per never-written C# field, anchored at the field; none when the pack is off.
pub(crate) fn unity004(
    root: &Path,
    graph: &SymbolGraph,
    pack: Option<&EnabledPack>,
    files: &mut FileInterner,
) -> Vec<Finding> {
    if pack.is_none() {
        return Vec::new();
    }
    never_written_fields(root, graph)
        .into_iter()
        .filter_map(|sym| {
            let rec = graph.get(&sym)?;
            let span = Span::new(files.intern(sym.path()), rec.span);
            let msg = format!("field `{sym}` is never assigned and the engine does not write it");
            Some(finding_def(
                Unity004::DEF,
                Some(span),
                msg,
                &sym.to_string(),
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Findings UNITY004 reports for a `Hero.cs` with one unassigned field and `config` as frob.toml.
    fn unity004_found(config: &str) -> usize {
        let src = "public class Hero\n{\n    private int plain;\n}\n";
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(dir.path().join("Assets")).expect("mkdir");
        std::fs::write(dir.path().join("Assets/Hero.cs"), src).expect("write");
        std::fs::write(dir.path().join("frob.toml"), config).expect("write");
        let collected = crate::collect(dir.path()).expect("collect");
        let pack = enabled_pack(dir.path());
        let mut files = FileInterner::default();
        unity004(dir.path(), &collected.graph, pack.as_ref(), &mut files).len()
    }

    // frob:tests unity004
    #[test]
    fn unity004_reports_unassigned_field_with_the_pack_enabled() {
        assert_eq!(unity004_found("[[packs.enable]]\nname = \"unity\"\n"), 1);
    }

    // frob:tests unity004
    #[test]
    fn unity004_is_silent_with_the_pack_disabled() {
        assert_eq!(unity004_found(""), 0);
    }
}
