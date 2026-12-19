//! The plan facts of deliverables: `artifact` items with `delivers`, `ticket`, `after`, `size` and
//! `lane` (work-truth.md 2.1), read for `grimble status --view plan` (slice W3).

// frob:ticket 01MA4K30RQS3DA18KHFX5Q859P

use crate::ast::{ClauseKind, Entity, Evidence, Header, Item, LinkKind, ParsedFile};
use crate::model::ModelFiles;
use crate::parse::{PLAN_FACT_SLICE, parse_file};
use crate::span::Span;

/// Where the plan files live.
pub const PLAN_DIR: &str = "design/plan/";

/// One deliverable of a plan file.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WorkItem {
    /// The item name.
    pub name: String,
    /// The artifact level (`component_design`, ...).
    pub level: String,
    /// The declaring file.
    pub file: String,
    /// The nodes it `satisfies`.
    pub satisfies: Vec<String>,
    /// The items it must follow (`after`).
    pub after: Vec<String>,
    /// `delivers KIND NAME`, as `(kind, name)`.
    pub delivers: Vec<(String, String)>,
    /// The ledger ticket that builds it.
    pub ticket: Option<String>,
    /// `size S`.
    pub size: Option<String>,
    /// `lane A, B`.
    pub lane: Vec<String>,
    /// How many `verified_by` obligations it states.
    pub evidence: usize,
    /// The span of the item name.
    pub span: Span,
}

/// The deliverables declared in the model files whose path starts with `prefix`, in file then source order.
pub fn work_items(files: &ModelFiles, prefix: &str) -> Vec<WorkItem> {
    let mut out = Vec::new();
    for (path, bytes) in &files.files {
        if !path.starts_with(prefix) {
            continue;
        }
        out.extend(items_in(&parse_file(path, bytes)));
    }
    out
}

/// The deliverables (`artifact` items) of one parsed file, in source order.
// frob:ticket 01MA4Z976JVZTWG66JETDH9PBC
pub fn items_in(parsed: &ParsedFile) -> Vec<WorkItem> {
    let mut out = Vec::new();
    for item in &parsed.items {
        if let Item::Entity(e) = item
            && let Header::Artifact { level } = &e.header
        {
            out.push(item_of(e, &level.text, &parsed.path));
        }
    }
    out
}

/// Each `delivers` that a later item repeats: `(first claimer, the later item, (KIND, NAME))`.
/// An item repeating its own claim is not a second claimer. WORK004 (work-truth.md 3.3) reads this.
// frob:ticket 01MA4Z976JVZTWG66JETDH9PBC
pub fn double_claims(items: &[WorkItem]) -> Vec<(String, &WorkItem, (String, String))> {
    let mut seen: std::collections::BTreeMap<&(String, String), &str> =
        std::collections::BTreeMap::new();
    let mut out = Vec::new();
    for it in items {
        for d in &it.delivers {
            match seen.get(d) {
                Some(first) if *first != it.name => out.push(((*first).to_owned(), it, d.clone())),
                Some(_) => {}
                None => {
                    seen.insert(d, &it.name);
                }
            }
        }
    }
    out
}

fn item_of(e: &Entity, level: &str, file: &str) -> WorkItem {
    let mut it = WorkItem {
        name: e.name.text.clone(),
        span: e.name.span,
        level: level.to_owned(),
        file: file.to_owned(),
        ..WorkItem::default()
    };
    for c in &e.clauses {
        match &c.kind {
            ClauseKind::Link(l) if l.kind == LinkKind::Satisfies => {
                it.satisfies.push(l.target.dotted());
            }
            ClauseKind::Evidence(Evidence::VerifiedBy(_)) => it.evidence += 1,
            ClauseKind::Unbuilt(u) if u.slice == PLAN_FACT_SLICE => {
                let rest = u.text.strip_prefix(u.word).unwrap_or("").trim();
                match u.word {
                    "delivers" => {
                        let (kind, name) = rest.split_once(' ').unwrap_or((rest, ""));
                        it.delivers
                            .push((kind.to_owned(), name.trim().trim_matches('"').to_owned()));
                    }
                    "ticket" => it.ticket = Some(rest.trim_matches('"').to_owned()),
                    "after" => it.after.push(rest.to_owned()),
                    "size" => it.size = Some(rest.to_owned()),
                    _ => it.lane = rest.split(',').map(|s| s.trim().to_owned()).collect(),
                }
            }
            _ => {}
        }
    }
    it
}

/// The productions a plan may `delivers production NAME`, each with one node-body line that
/// parses as it. A production is built when its line no longer parses as a refused (`not-built`)
/// clause: the parser's own answer, no second list (work-truth.md 3.1).
const PRODUCTIONS: &[(&str, &str)] = &[
    ("key", "key \"k1\";"),
    ("ships_with", "ships with b;"),
    ("only_slot", "only a.x, (slot=\"v\");"),
    ("offers", "offers latency = 5;"),
    ("needs", "needs latency <= 5;"),
    ("may_via", "may fs.write via \"src/a.rs::f\";"),
    ("depends_only_via", "a depends on b only via c, d;"),
    (
        "never_uses_except_via",
        "never a uses fs.write except via \"src/a.rs::f\";",
    ),
    ("survives", "g survives all but b;"),
];

/// The model source exercising production `name` (spaces read as `_`), or `None` when this table
/// has no fixture for it.
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
fn production_fixture(name: &str) -> Option<String> {
    let key = name.replace(' ', "_");
    let (_, body) = PRODUCTIONS.iter().find(|(n, _)| *n == key)?;
    Some(format!(
        "grimble = \"2\";\nmodule m;\nnode a : trusted {{\n  owns \"src/**\";\n  {body}\n}}\nnode b : trusted {{\n  owns \"lib/**\";\n}}\n"
    ))
}

/// Whether the grammar builds production `name` (spaces read as `_`): `Some(true)` when its
/// fixture parses and check does not refuse it as `not-built`, `Some(false)` when check does,
/// `None` for a production this table has no fixture for.
// frob:ticket 01MA4Z976JVZTWG66JETDH9PBC
// frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
pub fn production_built(name: &str) -> Option<bool> {
    let src = production_fixture(name)?;
    if parse_file("design/model.grmb", src.as_bytes()).is_damaged() {
        return None;
    }
    let model = ModelFiles::new()
        .with_file("design/model.grmb", src.as_bytes())
        .with_root("design/model.grmb");
    let refused = crate::check::check_model(&model)
        .iter()
        .any(|f| f.rule.to_string() == "MDL000" && f.message.contains("not-built"));
    Some(!refused)
}

/// The production names [`production_built`] can answer.
pub fn production_names() -> impl Iterator<Item = &'static str> {
    PRODUCTIONS.iter().map(|(n, _)| *n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::check_model;

    const SRC: &str = "grimble = \"2\";\nmodule m;\n\nartifact need_a : requirements {\n  ref \"x.md\";\n}\n\nartifact slice_a : component_design {\n  satisfies need_a;\n  delivers rule FLOW006;\n  delivers verb \"frob stale\";\n  ticket \"01MA4K30RQS3DA18KHFX5Q859P\";\n  size S;\n  lane E, B;\n}\n\nartifact slice_b : component_design {\n  satisfies need_a;\n  after slice_a;\n}\n";

    fn files(src: &str) -> ModelFiles {
        let mut f = ModelFiles::default();
        f.files
            .insert("design/plan/m.grmb".to_owned(), src.as_bytes().to_vec());
        f
    }

    // frob:tests crates/grimble-model/src/work_plan.rs::work_items
    // frob:ticket 01MA4K30RQS3DA18KHFX5Q859P
    #[test]
    fn plan_facts_parse_into_work_items() {
        let items = work_items(&files(SRC), "design/plan/");
        assert_eq!(items.len(), 3, "{items:?}");
        let a = &items[1];
        assert_eq!(
            a.delivers,
            [
                ("rule".to_owned(), "FLOW006".to_owned()),
                ("verb".to_owned(), "frob stale".to_owned())
            ]
        );
        assert_eq!(a.ticket.as_deref(), Some("01MA4K30RQS3DA18KHFX5Q859P"));
        assert_eq!(a.size.as_deref(), Some("S"));
        assert_eq!(a.lane, ["E", "B"]);
        assert_eq!(items[2].after, ["slice_a"]);
        assert!(work_items(&files(SRC), "elsewhere/").is_empty());
    }

    // frob:tests crates/grimble-model/src/parse/unbuilt.rs::plan_fact
    // frob:ticket 01MA4K30RQS3DA18KHFX5Q859P
    #[test]
    fn plan_facts_round_trip_through_fmt_and_pass_check() {
        let parsed = parse_file("design/plan/m.grmb", SRC.as_bytes());
        assert!(parsed.diags.is_empty(), "{:?}", parsed.diags);
        let printed = crate::fmt::format_file(&parsed).expect("formats");
        let again = parse_file("design/plan/m.grmb", printed.as_bytes());
        assert!(again.diags.is_empty(), "{:?}", again.diags);
        assert_eq!(crate::fmt::format_file(&again).expect("formats"), printed);
        let found = check_model(&files(SRC));
        assert!(
            found.iter().all(|f| f.rule.to_string() != "MDL000"),
            "plan facts are inert on an artifact: {found:?}"
        );
    }

    // frob:tests crates/grimble-model/src/parse/unbuilt.rs::plan_fact
    // frob:ticket 01MA4K30RQS3DA18KHFX5Q859P
    #[test]
    fn a_bad_delivery_kind_is_refused() {
        let bad = SRC.replace("delivers rule", "delivers widget");
        let parsed = parse_file("design/plan/m.grmb", bad.as_bytes());
        assert!(parsed.holes > 0 || !parsed.diags.is_empty());
    }

    // frob:tests crates/grimble-model/src/work_plan.rs::double_claims
    // frob:ticket 01MA4Z976JVZTWG66JETDH9PBC
    #[test]
    fn a_name_claimed_twice_is_found_once_per_later_claimer() {
        let src = "grimble = \"2\";\nmodule m;\nartifact a : component_design {\n  delivers rule X1;\n  delivers rule X1;\n}\nartifact b : component_design {\n  delivers rule X1;\n  delivers keyword k;\n}\n";
        let items = work_items(&files(src), "design/plan/");
        let d = double_claims(&items);
        assert_eq!(d.len(), 1, "{d:?}");
        assert_eq!((d[0].0.as_str(), d[0].1.name.as_str()), ("a", "b"));
        assert_eq!(d[0].2, ("rule".to_owned(), "X1".to_owned()));
    }

    // frob:tests crates/grimble-model/src/work_plan.rs::production_built
    // frob:ticket 01MA4Z976JVZTWG66JETDH9PBC
    #[test]
    fn productions_read_the_parser_not_a_list() {
        assert_eq!(production_built("survives"), Some(true));
        assert_eq!(production_built("depends only via"), Some(true));
        assert_eq!(production_built("no_such_production"), None);
        for n in production_names() {
            assert!(production_built(n).is_some(), "{n} has a broken fixture");
        }
    }

    // frob:tests crates/grimble-model/src/work_plan.rs::work_items
    // frob:ticket 01MA4K30RQS3DA18KHFX5Q859P
    #[test]
    fn the_language_v2_plan_file_declares_l0_to_l20() {
        let text = include_str!("../../../design/plan/language-v2.grmb");
        let mut f = ModelFiles::default();
        f.files.insert(
            "design/plan/language-v2.grmb".to_owned(),
            text.as_bytes().to_vec(),
        );
        let parsed = parse_file("design/plan/language-v2.grmb", text.as_bytes());
        assert!(parsed.diags.is_empty(), "{:?}", parsed.diags);
        let items = work_items(&f, "design/plan/");
        let slices: Vec<&str> = items
            .iter()
            .filter(|i| i.name.starts_with("slice_l"))
            .map(|i| i.name.as_str())
            .collect();
        assert_eq!(slices.len(), 21);
        let names: Vec<&str> = items.iter().map(|i| i.name.as_str()).collect();
        for it in &items {
            for a in &it.after {
                assert!(names.contains(&a.as_str()), "{} after unknown {a}", it.name);
            }
        }
        let mut claimed = std::collections::BTreeSet::new();
        for it in &items {
            for d in &it.delivers {
                assert!(claimed.insert(d.clone()), "two items deliver {d:?}");
            }
        }
    }

    // frob:tests crates/grimble-model/src/work_plan.rs::work_items
    // frob:ticket 01MA4K30RQS3DA18KHFX5Q859P
    #[test]
    fn the_plan_file_adds_no_finding_to_the_design_model() {
        fn collect(dir: &std::path::Path, rel: &str, out: &mut ModelFiles) {
            for e in std::fs::read_dir(dir).expect("dir").flatten() {
                let name = gob_path::Shown::with_home(std::path::Path::new(&e.file_name()), None)
                    .to_string();
                let here = format!("{rel}/{name}");
                if e.path().is_dir() {
                    collect(&e.path(), &here, out);
                } else if std::path::Path::new(&name)
                    .extension()
                    .is_some_and(|x| x == "grmb")
                {
                    out.files
                        .insert(here, std::fs::read(e.path()).expect("read"));
                }
            }
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design");
        let mut with = ModelFiles::default();
        collect(&root, "design", &mut with);
        assert!(with.files.contains_key("design/plan/language-v2.grmb"));
        let mut without = with.clone();
        without.files.remove("design/plan/language-v2.grmb");
        let lines = |f: &ModelFiles| -> Vec<String> {
            check_model(f)
                .iter()
                .map(|x| format!("{} {}", x.rule, x.message))
                .collect()
        };
        let (a, b) = (lines(&with), lines(&without));
        let extra: Vec<&String> = a.iter().filter(|l| !b.contains(l)).collect();
        assert!(extra.is_empty(), "plan file findings: {extra:?}");
    }
}
