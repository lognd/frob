//! Proc macros for the goblins: `#[derive(Rule)]`, `#[derive(ConfigTable)]`,
//! `#[derive(Command)]`, `#[derive(Directive)]` and `#[derive(TicketSchema)]`.
//!
//! Do not depend on this crate directly: use `gob_rules::Rule`, which
//! re-exports the derive together with the runtime it expands against
//! (likewise `gob_config::ConfigTable`, `gob_cli::Command` and
//! `gob_directives::Directive`).

// The darling derive output trips this pedantic lint; nothing we can edit.
#![allow(clippy::needless_continue)]

mod command;
mod config_table;
mod directive;
mod rule_attr;
mod rule_doc;
mod ticket_schema;

use darling::{FromDeriveInput, FromMeta};
use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{DeriveInput, Expr, ExprLit, ExprPath, Lit, parse_macro_input};

/// An enum-like attribute value written as a bare ident or a string.
#[derive(Debug)]
struct Choice(String);

impl FromMeta for Choice {
    fn from_expr(expr: &Expr) -> darling::Result<Self> {
        match expr {
            Expr::Path(ExprPath { path, .. }) if path.get_ident().is_some() => Ok(Choice(
                path.get_ident()
                    .map(ToString::to_string)
                    .unwrap_or_default(),
            )),
            Expr::Lit(ExprLit {
                lit: Lit::Str(s), ..
            }) => Ok(Choice(s.value())),
            other => Err(darling::Error::unexpected_expr_type(other)),
        }
    }
}

impl Choice {
    /// Resolve against the allowed variant names, erroring on a miss.
    fn pick(&self, what: &str, allowed: &[&str]) -> darling::Result<syn::Ident> {
        if allowed.contains(&self.0.as_str()) {
            Ok(syn::Ident::new(&self.0, proc_macro2::Span::call_site()))
        } else {
            Err(darling::Error::custom(format!(
                "invalid {what} `{}`; expected one of: {}",
                self.0,
                allowed.join(", ")
            )))
        }
    }
}

#[derive(Debug, FromDeriveInput)]
#[darling(attributes(rule), forward_attrs(doc), supports(struct_any, enum_any))]
struct RuleArgs {
    ident: syn::Ident,
    generics: syn::Generics,
    attrs: Vec<syn::Attribute>,
    id: String,
    slug: String,
    family: String,
    #[darling(default = "default_product")]
    product: String,
    severity: Choice,
    tier: Choice,
    scope: Choice,
    fix: Choice,
    #[darling(default)]
    polarity: Option<Choice>,
    #[darling(default)]
    must_measure: bool,
    #[darling(default)]
    needs: Option<Choice>,
    version: u32,
    #[darling(default = "default_since")]
    since: String,
}

fn default_product() -> String {
    "frob".to_owned()
}

fn default_since() -> String {
    "2.0.0".to_owned()
}

/// Error text shared by every site that rejects a malformed rule id.
const ID_EXPECTED: &str = "expected FAMILY (2-12 chars: an uppercase letter, then uppercase letters or digits) + 3 digits, e.g. COV006 or I18N001";

/// Returns the family of `id` when it is a valid rule id: 2..=12 chars (an
/// uppercase letter then uppercase letters or ASCII digits) plus exactly 3 digits.
fn valid_id(id: &str) -> Option<&str> {
    let split = id.len().checked_sub(3)?;
    let (fam, digits) = id.split_at_checked(split)?;
    let mut bytes = fam.bytes();
    let ok = (2..=12).contains(&fam.len())
        && bytes.next().is_some_and(|b| b.is_ascii_uppercase())
        && bytes.all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        && digits.bytes().all(|b| b.is_ascii_digit());
    ok.then_some(fam)
}

/// True for non-empty lowercase kebab-case.
fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && !slug.starts_with('-')
        && !slug.ends_with('-')
        && !slug.contains("--")
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Derive `frob_ledger::schema::TicketSchema` for a frontmatter struct.
///
/// Struct attribute `#[ticket(crate = "path")]` overrides the runtime crate
/// (default `::frob_ledger`). Field attributes: `required`, `settable`,
/// `default = <expr>` (exclusive with `required`), `since = "x.y.z"`,
/// `kind = "enum"|"list"|"scalar"|"table"` (default: list for `Vec`, else
/// scalar) and `key = ".."` (the TOML key when it differs from the field
/// name). Every field and the struct need a `///` doc comment.
#[proc_macro_derive(TicketSchema, attributes(ticket))]
pub fn derive_ticket_schema(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match ticket_schema::expand(&input) {
        Ok(ts) => ts.into(),
        Err(e) => e.write_errors().into(),
    }
}

/// The `#[rule(..)]` attribute of D107 (docs/design/shared/rules.md section 11.2), expanded against `gob_rules`.
///
/// Every field is required; the colocated `<id>.md` is validated and `include_str!`d. Re-exported
/// as `gob_rules::rule`; the old `#[derive(Rule)]` is deprecated in its favour.
#[proc_macro_attribute]
pub fn rule(attr: TokenStream, item: TokenStream) -> TokenStream {
    let item = parse_macro_input!(item as syn::ItemStruct);
    match rule_attr::expand(attr.into(), &item) {
        Ok(ts) => ts.into(),
        Err(e) => {
            let mut out = e.to_compile_error();
            // Keep the item and a poisoned `Rule` impl so one mistake is one error, not a cascade.
            let name = &item.ident;
            out.extend(quote!(
                #item
                impl ::gob_rules::RuleDecl for #name {
                    const DEF: &'static ::gob_rules::RuleDef =
                        &::gob_rules::RuleDef::POISONED;
                }
            ));
            out.into()
        }
    }
}

/// Collect `///` lines (trimmed of one leading space) from forwarded attrs.
pub(crate) fn doc_lines(attrs: &[syn::Attribute]) -> Vec<String> {
    attrs
        .iter()
        .filter_map(|a| match &a.meta {
            syn::Meta::NameValue(nv) => match &nv.value {
                Expr::Lit(ExprLit {
                    lit: Lit::Str(s), ..
                }) => {
                    let v = s.value();
                    Some(v.strip_prefix(' ').unwrap_or(&v).trim_end().to_owned())
                }
                _ => None,
            },
            _ => None,
        })
        .collect()
}

#[allow(clippy::too_many_lines)] // the superseded derive (~H5W28EA) is one flat field list
fn expand(input: &DeriveInput) -> darling::Result<TokenStream2> {
    let args = RuleArgs::from_derive_input(input)?;
    let mut errors = darling::Error::accumulator();

    let fam = valid_id(&args.id);
    if fam.is_none() {
        errors.push(darling::Error::custom(format!(
            "invalid rule id `{}`; {ID_EXPECTED}",
            args.id
        )));
    }
    if fam.is_some_and(|f| f != args.family) {
        errors.push(darling::Error::custom(format!(
            "family `{}` does not match the prefix of id `{}`",
            args.family, args.id
        )));
    }
    if !valid_slug(&args.slug) {
        errors.push(darling::Error::custom(format!(
            "invalid slug `{}`; expected lowercase kebab-case",
            args.slug
        )));
    }
    let severity = errors.handle(args.severity.pick("severity", &["Error", "Unresolved"]));
    let tier = errors.handle(args.tier.pick("tier", &["Universal", "Lang"]));
    let scope = errors.handle(args.scope.pick("scope", &["File", "Repo"]));
    let fix = errors.handle(
        args.fix
            .pick("fix", &["Manual", "Deterministic", "VerifyCommit", "FixIt"]),
    );

    let polarity = match &args.polarity {
        Some(c) => errors.handle(c.pick("polarity", &["Pplus", "Pminus", "P0", "Pn", "Pc"])),
        None => Some(syn::Ident::new("Pplus", proc_macro2::Span::call_site())),
    };

    if !args.generics.params.is_empty() {
        errors.push(darling::Error::custom(
            "#[derive(Rule)] does not support generic types",
        ));
    }
    let needs = match &args.needs {
        Some(c) => errors.handle(c.pick("needs", &["Structural", "Lexical"])),
        None => Some(syn::Ident::new(
            "Structural",
            proc_macro2::Span::call_site(),
        )),
    };
    let docs = doc_lines(&args.attrs);
    let summary = docs
        .iter()
        .find(|l| !l.trim().is_empty())
        .cloned()
        .unwrap_or_default();
    if summary.is_empty() {
        errors.push(darling::Error::custom(
            "a rule needs a `///` doc comment (its summary and explanation)",
        ));
    }
    errors.finish()?;
    let polarity = polarity.unwrap_or_else(|| unreachable!("finish() errs when a pick failed"));
    let needs = needs.unwrap_or_else(|| unreachable!("finish() errs when a pick failed"));
    let (severity, tier, scope, fix) = (
        severity.unwrap_or_else(|| unreachable!("finish() errs when a pick failed")),
        tier.unwrap_or_else(|| unreachable!("finish() errs when a pick failed")),
        scope.unwrap_or_else(|| unreachable!("finish() errs when a pick failed")),
        fix.unwrap_or_else(|| unreachable!("finish() errs when a pick failed")),
    );
    let explanation = docs.join("\n");
    let RuleArgs {
        ident,
        id,
        slug,
        family,
        product,
        version,
        since,
        must_measure,
        ..
    } = args;
    Ok(quote! {
        impl #ident {
            /// Static metadata for this rule, generated by `#[derive(Rule)]`.
            pub const META: ::gob_rules::RuleMeta = ::gob_rules::RuleMeta {
                id: #id,
                slug: #slug,
                family: #family,
                product: #product,
                severity: ::gob_rules::Severity::#severity,
                summary: #summary,
                explanation: #explanation,
                tier: ::gob_rules::Tier::#tier,
                scope: ::gob_rules::Scope::#scope,
                fix: ::gob_rules::FixKind::#fix,
                polarity: ::gob_rules::Polarity::#polarity,
                must_measure: #must_measure,
                needs: ::gob_rules::Needs::#needs,
                version: #version,
                since: #since,
                module: ::core::module_path!(),
            };
        }

        impl ::gob_rules::Rule for #ident {
            fn meta(&self) -> &'static ::gob_rules::RuleMeta {
                &Self::META
            }
        }

        ::gob_rules::inventory::submit! {
            ::gob_rules::RuleEntry::new(&#ident::META)
        }
    })
}

/// Derive `gob_rules::Rule` plus an `inventory` registration for the type.
///
/// Attributes: `#[rule(id, slug, family, severity, tier, scope, fix, version)]`
/// with optional `product` (default "frob"), `since` (default "2.0.0"),
/// `polarity = Pplus | Pminus | P0 | Pn | Pc`, `needs = Structural | Lexical` and `must_measure = true`.
/// `polarity` defaults to `Pplus` and `must_measure` to false, so a rule that
/// does not declare them is read as a presence rule that may examine nothing;
/// declare both explicitly on every new rule (`docs/design/shared/rules.md section 2`).
/// The explanation comes from the item's `///` doc comment.
///
/// Superseded by `#[gob_rules::rule(..)]` (D107); removed by ~H5W28EA after the migration tickets.
#[proc_macro_derive(Rule, attributes(rule))]
pub fn derive_rule(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand(&input) {
        Ok(ts) => ts.into(),
        Err(e) => e.write_errors().into(),
    }
}

/// Derive `gob_config::ConfigTable`, `Default`, `Deserialize` and an inventory entry.
///
/// Struct attribute `#[config(table = "tickets", materialize)]`; field attribute
/// `#[config(default = <expr>, enforcement)]`. `///` docs become the generated
/// documentation. An `enforcement` field must declare a default.
#[proc_macro_derive(ConfigTable, attributes(config))]
pub fn derive_config_table(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match config_table::expand(&input) {
        Ok(ts) => ts.into(),
        Err(e) => e.write_errors().into(),
    }
}

/// Derive `gob_cli::Described` plus an `inventory` registration for a verb.
///
/// Attribute `#[command(verb = "doctor", product = "frob", idempotent = true,
/// dry_run, exits(ok, refused))]`; `idempotent` and `dry_run` default to
/// false. The summary comes from the first non-empty `///` doc line. The `--help`
/// breadcrumbs `next = "check"`, `topic = "first"` and `example = "doctor"` are
/// written without the product word.
#[proc_macro_derive(Command, attributes(command))]
pub fn derive_command(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match command::expand(&input) {
        Ok(ts) => ts.into(),
        Err(e) => e.write_errors().into(),
    }
}

/// Derive `gob_directives::Directive`, a `DirectiveMeta` and an inventory entry.
///
/// Struct attribute `#[directive(namespace = "frob", verb = "ticket")]`; field
/// attributes `#[arg(positional)]` (the default), `#[arg(key = "because")]`,
/// `#[arg(list)]` (a `Vec<T>` taking the remaining positionals),
/// `#[arg(rest)]` (a plain `T: FromArgs` parsed from all remaining positionals), plus
/// `optional` (needs `Option<T>`) and `ticket_ref` (value is a ticket id).
/// The summary comes from the first non-empty `///` doc line.
#[proc_macro_derive(Directive, attributes(directive, arg))]
pub fn derive_directive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match directive::expand(&input) {
        Ok(ts) => ts.into(),
        Err(e) => e.write_errors().into(),
    }
}

#[cfg(test)]
mod tests {
    use super::valid_id;

    // frob:tests crates/gob-macros/src/lib.rs::valid_id
    #[test]
    fn valid_id_accepts_digits_after_first_letter() {
        assert_eq!(valid_id("I18N001"), Some("I18N"));
        assert_eq!(valid_id("COV006"), Some("COV"));
        for bad in [
            "",
            "todo1",
            "I18N01",
            "1ABC001",
            "I18n001",
            "A001",
            "ABCDEFGHIJKLM001",
            "ABC0001x",
            "ABCDEF",
        ] {
            assert!(valid_id(bad).is_none(), "{bad} should be rejected");
        }
    }
}
