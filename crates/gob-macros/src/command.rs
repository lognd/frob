//! `#[derive(Command)]` expansion.

use darling::FromDeriveInput;
use darling::util::PathList;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::DeriveInput;

use crate::doc_lines;

/// Exit-code names accepted inside `exits(...)`, paired with their variants.
const EXITS: [(&str, &str); 5] = [
    ("ok", "Ok"),
    ("negative", "Negative"),
    ("usage", "Usage"),
    ("refused", "Refused"),
    ("internal", "Internal"),
];

#[derive(Debug, FromDeriveInput)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "one bool per #[command(...)] switch"
)]
#[darling(attributes(command), forward_attrs(doc), supports(struct_any))]
struct CommandArgs {
    ident: syn::Ident,
    generics: syn::Generics,
    attrs: Vec<syn::Attribute>,
    verb: String,
    product: String,
    #[darling(default)]
    idempotent: bool,
    #[darling(default)]
    dry_run: bool,
    exits: PathList,
    #[darling(default)]
    deprecated: Option<String>,
    #[darling(default)]
    markdown: bool,
    #[darling(default)]
    read_only: bool,
    // frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D
    #[darling(default)]
    next: Option<String>,
    #[darling(default)]
    topic: Option<String>,
    #[darling(default)]
    example: Option<String>,
}

// frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D
/// Why a breadcrumb command (`next`, `example`) is malformed: empty, padded, quoted in backticks or
/// led by the product word the `--help` epilogue adds itself.
fn crumb_command_error(field: &str, value: &str, product: &str) -> Option<String> {
    let first = value.split(' ').next().unwrap_or_default();
    if value.trim().is_empty()
        || value.trim() != value
        || value.contains('`')
        || value.contains('\n')
    {
        Some(format!(
            "invalid `{field}` `{value}`; expected one command line without backticks, e.g. `check --ticket <ticket>`"
        ))
    } else if first == product {
        Some(format!(
            "`{field}` `{value}` starts with the product; write it without `{product}`, the epilogue adds it"
        ))
    } else {
        None
    }
}

// frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D
/// True for a tutorial topic id: lowercase letters, digits and `-`.
fn valid_topic(topic: &str) -> bool {
    !topic.is_empty()
        && topic
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// `Some(value)` as tokens, or `None`.
fn opt_str(value: Option<&String>) -> TokenStream2 {
    value.map_or_else(
        || quote!(::core::option::Option::None),
        |v| quote!(::core::option::Option::Some(#v)),
    )
}

/// True for lowercase words separated by single spaces (`config show`).
fn valid_verb(verb: &str) -> bool {
    !verb.is_empty()
        && verb.split(' ').all(|w| {
            !w.is_empty()
                && w.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}

/// Why a `deprecated = "..."` form is refused: malformed, naming itself, or on a markdown verb.
fn deprecated_errors(args: &CommandArgs) -> Vec<String> {
    let Some(form) = &args.deprecated else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let first = form.split(' ').next().unwrap_or_default();
    if !valid_verb(first)
        || first.starts_with('-')
        || form.contains('`')
        || form.contains("  ")
        || form.ends_with(' ')
    {
        out.push(format!(
            "invalid deprecated form `{form}`; expected a registered verb followed by flags, e.g. `ticket show --format md`"
        ));
    } else if form == &args.verb || form.starts_with(&format!("{} ", args.verb)) {
        out.push("a deprecated alias cannot name itself as its replacement".to_owned());
    }
    if args.markdown {
        out.push(
            "a deprecated alias cannot declare `markdown`; the replacement owns the markdown view"
                .to_owned(),
        );
    }
    out
}

// frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D
/// Why the breadcrumbs `next`, `example` and `topic` are refused, one message each.
fn crumb_errors(args: &CommandArgs) -> Vec<String> {
    let commands = [("next", &args.next), ("example", &args.example)]
        .into_iter()
        .filter_map(|(field, value)| {
            value
                .as_deref()
                .and_then(|v| crumb_command_error(field, v, &args.product))
        });
    let topic =
        args.topic.as_deref().filter(|t| !valid_topic(t)).map(|t| {
            format!("invalid `topic` `{t}`; expected a tutorial topic id such as `first`")
        });
    commands.chain(topic).collect()
}

// frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D
/// The `crumbs: Crumbs { .. }` value of the generated metadata.
fn crumbs_tokens(args: &CommandArgs) -> TokenStream2 {
    let (next, topic, example) = (
        opt_str(args.next.as_ref()),
        opt_str(args.topic.as_ref()),
        opt_str(args.example.as_ref()),
    );
    quote!(::gob_cli::Crumbs {
        next: #next,
        topic: #topic,
        example: #example,
    })
}

pub(crate) fn expand(input: &DeriveInput) -> darling::Result<TokenStream2> {
    let args = CommandArgs::from_derive_input(input)?;
    let mut errors = darling::Error::accumulator();

    if !valid_verb(&args.verb) {
        errors.push(darling::Error::custom(format!(
            "invalid verb `{}`; expected lowercase words separated by single spaces, e.g. `config show`",
            args.verb
        )));
    }
    if !args.generics.params.is_empty() {
        errors.push(darling::Error::custom(
            "#[derive(Command)] does not support generic types",
        ));
    }
    let mut exits = Vec::new();
    for path in args.exits.iter() {
        let name = path
            .get_ident()
            .map(ToString::to_string)
            .unwrap_or_default();
        match EXITS.iter().find(|(n, _)| *n == name) {
            Some((_, variant)) => {
                exits.push(syn::Ident::new(variant, proc_macro2::Span::call_site()));
            }
            None => errors.push(darling::Error::custom(format!(
                "invalid exit `{name}`; expected one of: {}",
                EXITS.map(|(n, _)| n).join(", ")
            ))),
        }
    }
    if exits.is_empty() {
        errors.push(darling::Error::custom(
            "`exits(...)` must name at least one exit code",
        ));
    }
    for why in deprecated_errors(&args)
        .into_iter()
        .chain(crumb_errors(&args))
    {
        errors.push(darling::Error::custom(why));
    }
    let summary = doc_lines(&args.attrs)
        .into_iter()
        .find(|l| !l.trim().is_empty())
        .unwrap_or_default();
    if summary.is_empty() {
        errors.push(darling::Error::custom(
            "a command needs a `///` doc comment (its summary)",
        ));
    }
    errors.finish()?;

    let crumbs = crumbs_tokens(&args);
    let CommandArgs {
        ident,
        verb,
        product,
        idempotent,
        dry_run,
        markdown,
        read_only,
        deprecated,
        ..
    } = args;
    let deprecated = deprecated.map_or_else(
        || quote!(::core::option::Option::None),
        |form| quote!(::core::option::Option::Some(#form)),
    );
    Ok(quote! {
        impl ::gob_cli::Described for #ident {
            const META: ::gob_cli::CommandMeta = ::gob_cli::CommandMeta {
                verb: #verb,
                product: #product,
                idempotent: #idempotent,
                dry_run: #dry_run,
                exits: &[#(::gob_cli::ExitCode::#exits),*],
                summary: #summary,
                module: ::core::module_path!(),
                deprecated: #deprecated,
                markdown: #markdown,
                read_only: #read_only,
                crumbs: #crumbs,
            };
        }

        ::gob_cli::inventory::submit! {
            ::gob_cli::CommandEntry::new(&<#ident as ::gob_cli::Described>::META)
        }
    })
}
