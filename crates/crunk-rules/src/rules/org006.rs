//! ORG006: a source file crunk could not read or parse cleanly (unreadable, not UTF-8, over the
//! size cap, or with a CSS syntax error). Its rules saw nothing or only part of it, so the file is
//! reported with its reason instead of reading as clean.

// frob:ticket 01M9GN67379PBQS5TBPEXWM99B

use gob_rules::{Measured, Out, RepoRule, rule};

use crate::host::{CrunkHost, missing_inputs};
use crate::sheets::{examined_sheets, site_path};

/// A stylesheet (or utility source) whose rules could not fully run.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "ORG006",
    slug = "stylesheet-not-ingested",
    severity = Error,
    polarity = Pplus,
    must_measure = true,
    scope = Repo,
    fix = Manual,
    applies = universal(needs = [Style], min_fidelity = F1),
    host = CrunkHost,
    version = 1,
    since = "0.533.4",
)]
pub struct Org006;

impl<P: ?Sized + CrunkHost> RepoRule<P> for Org006 {
    fn check(&self, host: &P, out: &mut Out<'_, Self>) {
        let (Some(spec), Some(styles)) = (host.spec(), host.styles()) else {
            return;
        };
        let css_root = spec.css_root();
        for diagnostic in styles.diagnostics.iter().filter(|d| d.path != css_root) {
            // An absent css root is a project with no stylesheets, not a broken one.
            let path = site_path(spec, &diagnostic.path);
            tracing::debug!(%path, "ORG006: file not ingested cleanly");
            out.fire_in(
                &path,
                0,
                format!(
                    "{path} could not be read or parsed cleanly ({}); the rules saw only part of it, or none",
                    diagnostic.message
                ),
            );
        }
    }

    fn inapplicable(&self, host: &P) -> Option<String> {
        missing_inputs(host)
    }
}

impl<P: ?Sized + CrunkHost> Measured<P> for Org006 {
    fn subjects(&self, host: &P) -> usize {
        host.styles().map_or(0, |styles| {
            let css_root = host.spec().map(crunk_spec::DesignSpec::css_root);
            let broken = styles
                .diagnostics
                .iter()
                .filter(|d| Some(&d.path) != css_root.as_ref())
                .count();
            examined_sheets(styles) + broken
        })
    }
}
