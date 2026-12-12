//! TW001: an arbitrary-value Tailwind utility (`bg-[#282828]`, `p-[13px]`, `z-[99]`) judged on
//! the CSS Tailwind itself compiles it to (port of `crunk/rules/_tailwind.py` `tw001`): a `z-index`
//! against the declared layers (only when layers are declared), a colour against the palette, a
//! governed length family against its scale (off the scale by construction when the compiled value
//! is not px-comparable). A utility Tailwind could not answer for is Unresolved; one it reports as
//! not Tailwind syntax has no CSS to judge and is exempt.

// frob:ticket 01M43ATBY4CHA4FYVC7BWK6MXR

use crunk_spec::DesignSpec;
use crunk_spec::naming::color_token;
use crunk_tailwind::runtime::ClassDeclaration;
use crunk_values::{Color, Length, LengthKind};
use gob_rules::{Measured, Out, RepoRule, rule};

use crate::color::Palette;
use crate::host::CrunkHost;
use crate::scales::off_scale;
use crate::sheets::{LineStarts, examined_sheets, site_path};
use crate::tailwind::{
    ClassState, ZINDEX_PREFIXES, arbitrary_prefix, length_family, missing_facts,
    resolve_tailwind_vars, scale_and_token, unresolved_message,
};

/// An arbitrary-value utility whose compiled CSS is off the palette, the scales or the layers.
#[derive(Debug, Clone, Copy, Default)]
#[rule(
    id = "TW001",
    slug = "arbitrary-value-off-design",
    severity = Error,
    polarity = Pplus,
    must_measure = true,
    scope = Repo,
    fix = Manual,
    applies = universal(needs = [Style], min_fidelity = F1),
    host = CrunkHost,
    version = 1,
    since = "0.532.0",
)]
pub struct Tw001;

/// What every utility of a run is judged against, built once rather than per utility.
struct Basis<'a> {
    spec: &'a DesignSpec,
    palette: Palette<'a>,
    /// The declared layer z-indexes, sorted.
    layers: Vec<i64>,
}

impl<'a> Basis<'a> {
    fn new(spec: &'a DesignSpec) -> Self {
        let mut layers: Vec<i64> = spec.layers.values().copied().collect();
        layers.sort_unstable();
        Self {
            spec,
            palette: Palette::new(spec.palette.iter().map(|(n, c)| (n.as_str(), *c)).collect()),
            layers,
        }
    }
}

fn zindex_message(basis: &Basis<'_>, utility: &str, decls: &[ClassDeclaration]) -> Option<String> {
    let value = decls
        .iter()
        .find(|d| d.property == "z-index")
        .and_then(|d| d.value.parse::<i64>().ok())?;
    let declared = &basis.layers;
    if declared.contains(&value) {
        return None;
    }
    Some(format!(
        "arbitrary value '{utility}' is z-index {value}, not among declared layers {declared:?}"
    ))
}

fn color_message(basis: &Basis<'_>, utility: &str, color: Color) -> Option<String> {
    if basis.palette.conforms(color) {
        return None;
    }
    let (name, distance) = basis.palette.nearest(color)?;
    let token = color_token(&basis.spec.tokens, name);
    Some(format!(
        "arbitrary value '{utility}' is not a palette color; nearest is {token} (distance {distance:.2})"
    ))
}

// frob:ticket 01M9GN6QX3QE53JDR9H6FGDY1N
/// Where an off-scale length falls: between two steps, or past the end of the scale (where both
/// neighbours are the same step, so "between X and X" would be nonsense).
fn scale_edge_message(utility: &str, lower: &str, upper: &str, above: bool) -> String {
    if lower != upper {
        return format!(
            "arbitrary value '{utility}' is off the scale; between var({lower}) and var({upper})"
        );
    }
    let side = if above {
        "above the largest"
    } else {
        "below the smallest"
    };
    format!("arbitrary value '{utility}' is off the scale; {side} step var({lower})")
}

// frob:ticket 01M9GN6QX3QE53JDR9H6FGDY1N
// frob:ticket 01M9MHPVRMWHG18PBFNQ25VB1N
fn length_message(
    spec: &DesignSpec,
    utility: &str,
    prefix: &str,
    decls: &[ClassDeclaration],
) -> Option<String> {
    let candidates: Vec<&ClassDeclaration> = decls
        .iter()
        .filter(|d| !d.property.ends_with("color") && !d.value.contains("var("))
        .collect();
    for decl in &candidates {
        let Ok(length) = Length::parse(&decl.value, spec.project.root_font_size) else {
            continue;
        };
        if !matches!(length.kind, LengthKind::Px | LengthKind::Rem) {
            continue;
        }
        let (scale, _) = scale_and_token(spec, prefix, 0.0);
        let off = off_scale(&length, &scale, spec.lint.fix_tolerance)?;
        let token = |step: f64| scale_and_token(spec, prefix, step).1;
        let (lower, upper) = (token(off.lower), token(off.upper));
        return Some(scale_edge_message(
            utility,
            &lower,
            &upper,
            length.px.is_some_and(|px| px.abs() > off.upper),
        ));
    }
    (!candidates.is_empty()).then(|| {
        format!(
            "arbitrary value '{utility}' uses a unit that cannot be compared to the px scale; '{prefix}' is a governed scale family"
        )
    })
}

// frob:ticket 01M9GN6QX3QE53JDR9H6FGDY1N
fn judge(
    basis: &Basis<'_>,
    utility: &str,
    prefix: &str,
    decls: &[ClassDeclaration],
) -> Option<String> {
    if ZINDEX_PREFIXES.contains(&prefix) {
        return zindex_message(basis, utility, decls);
    }
    if let Some(color) = declared_colour(decls) {
        return color_message(basis, utility, color);
    }
    let family = length_family(prefix)?;
    length_message(basis.spec, utility, family, decls)
}

// frob:ticket 01M9GN6QX3QE53JDR9H6FGDY1N
/// The first declaration of the class that resolves to a colour, with its variables substituted.
fn declared_colour(decls: &[ClassDeclaration]) -> Option<Color> {
    decls
        .iter()
        .find_map(|d| Color::parse(&resolve_tailwind_vars(&d.value, decls)).ok())
}

impl<P: ?Sized + CrunkHost> RepoRule<P> for Tw001 {
    // frob:ticket 01M9MHQ25W3TDT3TFVTJ0580BN
    fn check(&self, host: &P, out: &mut Out<'_, Self>) {
        let (Some(spec), Some(styles), Some(facts)) = (host.spec(), host.styles(), host.tailwind())
        else {
            return;
        };
        let basis = Basis::new(spec);
        for sheet in &styles.sheets {
            let path = site_path(spec, &sheet.path);
            let lines = LineStarts::new(&sheet.source);
            for utility in &sheet.utilities {
                let Some(prefix) = arbitrary_prefix(&utility.name) else {
                    continue;
                };
                if ZINDEX_PREFIXES.contains(&prefix) && spec.layers.is_empty() {
                    continue;
                }
                let (start, end) = lines.utility_range(utility);
                match facts.class(&utility.name) {
                    ClassState::Unresolved(why) => {
                        out.unresolved_range_in(
                            &path,
                            start,
                            end,
                            unresolved_message(&utility.name, why),
                        );
                    }
                    ClassState::Invalid => {}
                    ClassState::Valid(decls) => {
                        if let Some(message) = judge(&basis, &utility.name, prefix, decls) {
                            tracing::debug!(%path, line = utility.line, name = %utility.name, "TW001: off-design arbitrary value");
                            out.fire_range_in(&path, start, end, message);
                        }
                    }
                }
            }
        }
    }

    fn inapplicable(&self, host: &P) -> Option<String> {
        missing_facts(host)
    }
}

impl<P: ?Sized + CrunkHost> Measured<P> for Tw001 {
    fn subjects(&self, host: &P) -> usize {
        host.styles().map_or(0, examined_sheets)
    }
}
