//! Information-architecture files: `design/ia/sitemap.toml` (routes, labels, parent links) and
//! `design/ia/content-model.toml` (content types), validated without any project context.
//!
//! A cycle in parent links is a schema error here; route/screen agreement, depth, label and
//! reachability are project-level findings made by crunk-rules.

// frob:ticket 01M5XCZ0XPCPA1DT2QB5VGHDZC

use std::collections::{HashMap, HashSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The sitemap's home route when the file names none.
pub const DEFAULT_HOME: &str = "/";

/// The deepest page depth allowed when the file sets no `max_depth` (home is depth 0).
pub const DEFAULT_MAX_DEPTH: usize = 3;

fn default_home() -> String {
    DEFAULT_HOME.to_owned()
}

/// One sitemap file: the home route, the depth limit and the pages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Sitemap {
    /// The home route every page must be reachable from.
    #[serde(default = "default_home")]
    pub home: String,
    /// Deepest allowed page depth, home being 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_depth: Option<usize>,
    /// The pages, one per route.
    #[serde(default)]
    pub pages: Vec<SitePage>,
}

/// One page of the sitemap.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SitePage {
    /// The route; a dynamic segment is `:name`, `[name]` or `{name}`.
    pub route: String,
    /// The navigation label.
    pub label: String,
    /// The screen id serving the route; absent means match a screen by its entry route.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screen: Option<String>,
    /// The route of the parent page, absent for a root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Routes this page links to besides its children.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<String>,
}

impl Sitemap {
    /// The deepest allowed depth, defaulted.
    #[must_use]
    pub fn depth_limit(&self) -> usize {
        self.max_depth.unwrap_or(DEFAULT_MAX_DEPTH)
    }

    /// The page with exactly this route.
    #[must_use]
    pub fn page(&self, route: &str) -> Option<&SitePage> {
        self.pages.iter().find(|p| p.route == route)
    }

    /// Depth of every page, aligned with `pages`: parent hops to a root (home is a root unless it
    /// names a parent). One pass with a route index and memoised chains, so a long parent chain
    /// costs linear time, not a rescan of the pages per hop; a cycle (a schema error) ends the walk.
    #[must_use]
    pub fn depths(&self) -> Vec<usize> {
        let mut by_route: HashMap<&str, usize> = HashMap::new();
        for (i, p) in self.pages.iter().enumerate() {
            by_route.entry(p.route.as_str()).or_insert(i);
        }
        let mut memo: Vec<Option<usize>> = vec![None; self.pages.len()];
        for start in 0..self.pages.len() {
            let mut chain = Vec::new();
            let mut at = start;
            let known = loop {
                if let Some(d) = memo[at] {
                    break Some(d);
                }
                if chain.len() > self.pages.len() {
                    break None;
                }
                chain.push(at);
                let next = self.pages[at]
                    .parent
                    .as_deref()
                    .and_then(|r| by_route.get(r));
                match next {
                    Some(&n) => at = n,
                    None => break None,
                }
            };
            let base = known.map_or(0, |d| d + 1);
            for (depth, &i) in (base..).zip(chain.iter().rev()) {
                memo[i].get_or_insert(depth);
            }
        }
        memo.into_iter().map(Option::unwrap_or_default).collect()
    }

    /// The routes reachable from home over parent-to-child and `links` edges, home included.
    #[must_use]
    pub fn reachable(&self) -> HashSet<&str> {
        let mut children: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut links: HashMap<&str, Vec<&str>> = HashMap::new();
        for page in &self.pages {
            if let Some(parent) = page.parent.as_deref() {
                children
                    .entry(parent)
                    .or_default()
                    .push(page.route.as_str());
            }
            links
                .entry(page.route.as_str())
                .or_default()
                .extend(page.links.iter().map(String::as_str));
        }
        let mut seen: HashSet<&str> = HashSet::new();
        let mut stack = vec![self.home.as_str()];
        while let Some(route) = stack.pop() {
            if !seen.insert(route) {
                continue;
            }
            stack.extend(children.get(route).into_iter().flatten().copied());
            stack.extend(links.get(route).into_iter().flatten().copied());
        }
        seen
    }
}

/// One content type of the content model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContentType {
    /// The type name, unique in the model.
    pub name: String,
    /// The field names the type carries.
    #[serde(default)]
    pub fields: Vec<String>,
}

/// One content-model file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContentModel {
    /// The content types.
    #[serde(default)]
    pub types: Vec<ContentType>,
}

/// Why an IA file was rejected; every variant has a stable code.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum IaFileError {
    /// Not valid TOML, a missing or unknown key, or a wrongly typed value.
    #[error("invalid IA file: {0}")]
    Parse(String),
    /// A page route or label is blank, or a route does not start with `/`.
    #[error("`pages[{index}].{field}` is blank or not a route")]
    BadField {
        /// Position in `pages`.
        index: usize,
        /// `route` or `label`.
        field: &'static str,
    },
    /// Two pages share a route.
    #[error("`pages[{index}]` repeats route `{route}`")]
    DuplicateRoute {
        /// Position of the repeat.
        index: usize,
        /// The repeated route.
        route: String,
    },
    /// A `parent` names no page.
    #[error("`pages[{index}].parent` names unknown route `{parent}`")]
    UnknownParent {
        /// Position in `pages`.
        index: usize,
        /// The missing parent.
        parent: String,
    },
    /// Parent links loop back on themselves.
    #[error("`pages[{index}]` is in a parent cycle through `{route}`")]
    ParentCycle {
        /// Position of a page on the cycle.
        index: usize,
        /// That page's route.
        route: String,
    },
    /// Two content types share a name.
    #[error("`types[{index}]` repeats content type `{name}`")]
    DuplicateType {
        /// Position of the repeat.
        index: usize,
        /// The repeated name.
        name: String,
    },
}

impl IaFileError {
    /// The stable error code.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Parse(_) => "E-IA-PARSE",
            Self::BadField { .. } => "E-IA-FIELD",
            Self::DuplicateRoute { .. } => "E-IA-DUP-ROUTE",
            Self::UnknownParent { .. } => "E-IA-PARENT",
            Self::ParentCycle { .. } => "E-IA-CYCLE",
            Self::DuplicateType { .. } => "E-IA-DUP-TYPE",
        }
    }
}

/// True when `route` is a non-blank path starting with `/`.
fn is_route(route: &str) -> bool {
    route.starts_with('/') && !route.contains(char::is_whitespace)
}

/// The route with every dynamic segment (`:id`, `[id]`, `{id}`) replaced by `{}`: its param shape.
#[must_use]
pub fn route_shape(route: &str) -> String {
    let segments: Vec<&str> = route
        .split('/')
        .map(|seg| {
            let dynamic = seg.starts_with(':')
                || (seg.starts_with('[') && seg.ends_with(']'))
                || (seg.starts_with('{') && seg.ends_with('}'));
            if dynamic { "{}" } else { seg }
        })
        .collect();
    let joined = segments.join("/");
    if joined.len() > 1 {
        joined.trim_end_matches('/').to_owned()
    } else {
        joined
    }
}

/// Check each page's fields and route uniqueness.
fn check_pages(map: &Sitemap) -> Result<(), IaFileError> {
    let mut seen: HashSet<&str> = HashSet::new();
    for (index, page) in map.pages.iter().enumerate() {
        if !is_route(&page.route) {
            return Err(IaFileError::BadField {
                index,
                field: "route",
            });
        }
        if page.label.trim().is_empty() {
            return Err(IaFileError::BadField {
                index,
                field: "label",
            });
        }
        if !seen.insert(page.route.as_str()) {
            return Err(IaFileError::DuplicateRoute {
                index,
                route: page.route.clone(),
            });
        }
    }
    Ok(())
}

// frob:ticket 01M8ZGMV2TKTKK95J8ZMFQ2F2D
/// Routes that sit on a parent cycle, found with one coloured walk over the parent links.
fn routes_on_cycles<'a>(parents: &HashMap<&'a str, &'a str>) -> HashSet<&'a str> {
    // Visited routes: in the trail being walked or settled by an earlier walk.
    let mut seen: HashSet<&str> = HashSet::new();
    let mut on_cycle: HashSet<&str> = HashSet::new();
    for &start in parents.keys() {
        let mut trail: Vec<&str> = Vec::new();
        let mut at = start;
        let mut revisited = false;
        loop {
            if !seen.insert(at) {
                revisited = true;
                break;
            }
            trail.push(at);
            match parents.get(at) {
                Some(&next) => at = next,
                None => break,
            }
        }
        // The walk stopped on a route already seen: it closed a cycle only when that route is
        // in this walk's own trail.
        if revisited && let Some(from) = trail.iter().position(|r| *r == at) {
            on_cycle.extend(trail.iter().skip(from).copied());
        }
    }
    on_cycle
}

/// Check every parent names a page and no parent chain loops.
///
/// Linear: a route set answers "is this a page" in one lookup and the cycles are found once, so a
/// long chain of pages costs one step each, not one chain walk each.
fn check_parents(map: &Sitemap) -> Result<(), IaFileError> {
    let routes: HashSet<&str> = map.pages.iter().map(|p| p.route.as_str()).collect();
    let parents: HashMap<&str, &str> = map
        .pages
        .iter()
        .filter_map(|p| p.parent.as_deref().map(|par| (p.route.as_str(), par)))
        .collect();
    let on_cycle = routes_on_cycles(&parents);
    for (index, page) in map.pages.iter().enumerate() {
        if let Some(parent) = page.parent.as_deref()
            && !routes.contains(parent)
        {
            return Err(IaFileError::UnknownParent {
                index,
                parent: parent.to_owned(),
            });
        }
        if on_cycle.contains(page.route.as_str()) {
            return Err(IaFileError::ParentCycle {
                index,
                route: page.route.clone(),
            });
        }
    }
    Ok(())
}

/// Parse and validate a sitemap file's text.
///
/// # Errors
/// [`IaFileError`] on bad TOML, an unknown key, a blank or non-`/` route, a blank label, a
/// repeated route, a parent naming no page, or a cycle in parent links.
pub fn parse_sitemap(text: &str) -> Result<Sitemap, IaFileError> {
    let map: Sitemap =
        toml_edit::de::from_str(text).map_err(|e| IaFileError::Parse(e.to_string()))?;
    check_pages(&map)?;
    check_parents(&map)?;
    tracing::debug!(pages = map.pages.len(), home = %map.home, "parsed sitemap");
    Ok(map)
}

/// Parse and validate a content-model file's text.
///
/// # Errors
/// [`IaFileError`] on bad TOML, an unknown key or a repeated type name.
pub fn parse_content_model(text: &str) -> Result<ContentModel, IaFileError> {
    let model: ContentModel =
        toml_edit::de::from_str(text).map_err(|e| IaFileError::Parse(e.to_string()))?;
    let mut seen: HashSet<&str> = HashSet::new();
    for (index, ty) in model.types.iter().enumerate() {
        if !seen.insert(ty.name.as_str()) {
            return Err(IaFileError::DuplicateType {
                index,
                name: ty.name.clone(),
            });
        }
    }
    tracing::debug!(types = model.types.len(), "parsed content model");
    Ok(model)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "home = \"/\"\n[[pages]]\nroute = \"/\"\nlabel = \"Home\"\n[[pages]]\nroute = \"/a\"\nlabel = \"A\"\nparent = \"/\"\n";

    fn code(text: &str) -> &'static str {
        parse_sitemap(text).expect_err("rejected").code()
    }

    // frob:tests crates/crunk-spec/src/ia.rs::parse_sitemap
    // frob:tests crates/crunk-spec/src/ia.rs::Sitemap.depths
    #[test]
    fn a_good_sitemap_measures_depth() {
        let map = parse_sitemap(GOOD).expect("parses");
        assert_eq!(map.depths(), vec![0, 1]);
    }

    /// A sitemap whose `/p{i}` pages each hang off the previous one, `n` pages long.
    fn chain_text(n: usize) -> String {
        let mut parts = vec!["home = \"/p0\"\n".to_owned()];
        for i in 0..n {
            parts.push(format!("[[pages]]\nroute = \"/p{i}\"\nlabel = \"L\"\n"));
            if i > 0 {
                parts.push(format!("parent = \"/p{}\"\n", i - 1));
            }
        }
        parts.concat()
    }

    // frob:tests crates/crunk-spec/src/ia.rs::parse_sitemap
    // frob:tests crates/crunk-spec/src/ia.rs::Sitemap.page
    #[test]
    fn a_sitemap_finds_a_page_by_its_exact_route() {
        let map = parse_sitemap(GOOD).expect("parses");
        assert_eq!(map.page("/a").map(|p| p.label.as_str()), Some("A"));
        assert!(map.page("/missing").is_none());
    }

    // frob:tests crates/crunk-spec/src/ia.rs::parse_sitemap
    #[test]
    fn a_long_parent_chain_parses() {
        let map = parse_sitemap(&chain_text(20_000)).expect("a chain is fine");
        assert_eq!(map.pages.len(), 20_000);
    }

    // frob:tests crates/crunk-spec/src/ia.rs::parse_sitemap
    #[test]
    fn a_page_hanging_off_a_cycle_reports_the_first_cycle_member() {
        let hang = "home = \"/\"\n[[pages]]\nroute = \"/\"\nlabel = \"H\"\nparent = \"/x\"\n[[pages]]\nroute = \"/x\"\nlabel = \"X\"\nparent = \"/y\"\n[[pages]]\nroute = \"/y\"\nlabel = \"Y\"\nparent = \"/x\"\n";
        match parse_sitemap(hang).expect_err("cycle") {
            IaFileError::ParentCycle { index, route } => {
                assert_eq!((index, route.as_str()), (1, "/x"));
            }
            other => panic!("wrong error {other:?}"),
        }
    }

    // frob:tests crates/crunk-spec/src/ia.rs::parse_sitemap
    #[test]
    fn a_page_that_is_its_own_parent_is_a_cycle() {
        let selfloop = "home = \"/\"\n[[pages]]\nroute = \"/\"\nlabel = \"H\"\nparent = \"/\"\n";
        assert_eq!(code(selfloop), "E-IA-CYCLE");
    }

    // frob:tests crates/crunk-spec/src/ia.rs::parse_sitemap
    #[test]
    fn an_unknown_parent_is_refused() {
        let unknown = "home = \"/\"\n[[pages]]\nroute = \"/\"\nlabel = \"H\"\n[[pages]]\nroute = \"/a\"\nlabel = \"A\"\nparent = \"/nope\"\n";
        assert_eq!(code(unknown), "E-IA-PARENT");
    }

    /// A page at `route` under `parent`, labelled by its route.
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    fn site_page(route: &str, parent: Option<&str>) -> SitePage {
        SitePage {
            route: route.to_owned(),
            label: route.to_owned(),
            screen: None,
            parent: parent.map(str::to_owned),
            links: Vec::new(),
        }
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/crunk-spec/src/ia.rs::Sitemap.depths
    #[test]
    fn a_long_parent_chain_is_measured_in_one_pass() {
        let mut pages: Vec<SitePage> = (0..20_000)
            .map(|i| {
                site_page(
                    &format!("/{i}"),
                    (i > 0).then(|| format!("/{}", i - 1)).as_deref(),
                )
            })
            .collect();
        pages.reverse();
        let chain = Sitemap {
            home: "/0".to_owned(),
            max_depth: None,
            pages,
        };
        let depths = chain.depths();
        assert_eq!(depths[0], 19_999);
        assert_eq!(depths[19_999], 0);
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/crunk-spec/src/ia.rs::Sitemap.depths
    #[test]
    fn a_parent_cycle_ends() {
        let cycle = Sitemap {
            home: "/a".to_owned(),
            max_depth: None,
            pages: vec![site_page("/a", Some("/b")), site_page("/b", Some("/a"))],
        };
        assert_eq!(cycle.depths().len(), 2);
    }

    // frob:tests crates/crunk-spec/src/ia.rs::Sitemap.depth_limit
    #[test]
    fn a_sitemap_without_max_depth_uses_the_default_limit() {
        let map = parse_sitemap(GOOD).expect("parses");
        assert_eq!(map.depth_limit(), DEFAULT_MAX_DEPTH);
    }

    // frob:tests crates/crunk-spec/src/ia.rs::Sitemap.reachable
    #[test]
    fn children_are_reachable_through_their_parent() {
        let map = parse_sitemap(GOOD).expect("parses");
        assert!(map.reachable().contains("/a"));
    }

    // frob:tests crates/crunk-spec/src/ia.rs::parse_sitemap
    // frob:tests crates/crunk-spec/src/ia.rs::IaFileError.code
    #[test]
    fn a_sitemap_with_an_unknown_key_is_a_parse_error() {
        assert_eq!(code("x = 1"), "E-IA-PARSE");
    }

    // frob:tests crates/crunk-spec/src/ia.rs::parse_sitemap
    #[test]
    fn a_sitemap_with_a_bad_route_is_a_field_error() {
        let route = "[[pages]]\nroute = \"a\"\nlabel = \"A\"\n";
        assert_eq!(code(route), "E-IA-FIELD");
    }

    // frob:tests crates/crunk-spec/src/ia.rs::parse_sitemap
    #[test]
    fn a_sitemap_with_a_blank_label_is_a_field_error() {
        let label = "[[pages]]\nroute = \"/a\"\nlabel = \" \"\n";
        assert_eq!(code(label), "E-IA-FIELD");
    }

    // frob:tests crates/crunk-spec/src/ia.rs::parse_sitemap
    #[test]
    fn a_sitemap_with_a_repeated_route_is_refused() {
        let dup =
            "[[pages]]\nroute = \"/a\"\nlabel = \"A\"\n[[pages]]\nroute = \"/a\"\nlabel = \"B\"\n";
        assert_eq!(code(dup), "E-IA-DUP-ROUTE");
    }

    // frob:tests crates/crunk-spec/src/ia.rs::parse_sitemap
    #[test]
    fn a_sitemap_with_an_unknown_parent_is_refused() {
        let orphan = "[[pages]]\nroute = \"/a\"\nlabel = \"A\"\nparent = \"/z\"\n";
        assert_eq!(code(orphan), "E-IA-PARENT");
    }

    // frob:tests crates/crunk-spec/src/ia.rs::parse_sitemap
    #[test]
    fn a_sitemap_with_a_parent_cycle_is_refused() {
        let cycle = "[[pages]]\nroute = \"/a\"\nlabel = \"A\"\nparent = \"/b\"\n[[pages]]\nroute = \"/b\"\nlabel = \"B\"\nparent = \"/a\"\n";
        assert_eq!(code(cycle), "E-IA-CYCLE");
    }

    // frob:tests crates/crunk-spec/src/ia.rs::route_shape
    #[test]
    fn dynamic_segments_share_one_shape() {
        assert_eq!(route_shape("/u/:id"), route_shape("/u/[name]"));
        assert_eq!(route_shape("/u/{x}/"), "/u/{}");
        assert_ne!(route_shape("/u/:id"), route_shape("/u"));
        assert_eq!(route_shape("/"), "/");
    }

    // frob:tests crates/crunk-spec/src/ia.rs::Sitemap.reachable
    #[test]
    fn links_extend_reachability_and_orphans_stay_out() {
        let text = "[[pages]]\nroute = \"/\"\nlabel = \"H\"\nlinks = [\"/l\"]\n[[pages]]\nroute = \"/l\"\nlabel = \"L\"\n[[pages]]\nroute = \"/o\"\nlabel = \"O\"\n";
        let map = parse_sitemap(text).expect("parses");
        let r = map.reachable();
        assert!(r.contains("/l") && !r.contains("/o"));
    }

    // frob:tests crates/crunk-spec/src/ia.rs::parse_content_model
    #[test]
    fn a_content_model_with_distinct_types_parses() {
        let ok = parse_content_model("[[types]]\nname = \"post\"\nfields = [\"title\"]\n");
        assert_eq!(ok.expect("parses").types.len(), 1);
    }

    // frob:tests crates/crunk-spec/src/ia.rs::parse_content_model
    #[test]
    fn a_content_model_rejects_a_repeated_type() {
        let dup = "[[types]]\nname = \"a\"\n[[types]]\nname = \"a\"\n";
        assert_eq!(
            parse_content_model(dup).expect_err("dup").code(),
            "E-IA-DUP-TYPE"
        );
    }
}
