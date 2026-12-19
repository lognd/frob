//! The error-code registry: what a stable refusal code means, the command to run next and the
//! tutorial topic that teaches it, so `explain E-NO-CONFIG` reads the same entry the refusal's
//! remedy is built from (docs/design/shared/discoverability.md section 6, slice DS9).
//!
//! A product declares each code once as a `const` [`ErrorDoc`], submits it with
//! [`error_docs!`](crate::error_docs!), and builds the refusal's command from
//! [`ErrorDoc::command`]; `Cli::crumb_problems` proves every `next` and `topic` resolves.
// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7

use gob_diagnostics::RemedyCommand;

use crate::crumbs::Crumbs;

/// One error code's registry entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErrorDoc {
    /// The stable code (`E-NO-CONFIG`).
    pub code: &'static str,
    /// The product that raises it, or `None` for a code every product raises (`E-USAGE`).
    pub product: Option<&'static str>,
    /// When the code is raised, one sentence.
    pub summary: &'static str,
    /// The command to run next, without the product word (`init`).
    pub next: &'static str,
    /// The tutorial topic id that teaches the way out (`first`).
    pub topic: &'static str,
}

impl ErrorDoc {
    /// The breadcrumbs `explain` prints for the code: `Next:` and `Learn:` (an error has no example).
    pub const fn crumbs(&self) -> Crumbs {
        Crumbs {
            next: Some(self.next),
            topic: Some(self.topic),
            example: None,
        }
    }

    /// The refusal's structured remedy for `product`: `next` as a bare verb path.
    ///
    /// Only for a `next` with no arguments; a refusal that needs arguments adds them itself.
    pub fn command(&self, product: &str) -> RemedyCommand {
        RemedyCommand::new(product, self.next)
    }

    /// True when `product` raises this code.
    pub fn applies_to(&self, product: &str) -> bool {
        self.product.is_none_or(|p| p == product)
    }
}

/// An inventory record of one [`ErrorDoc`], submitted by [`error_docs!`](crate::error_docs!).
pub struct ErrorEntry {
    doc: &'static ErrorDoc,
}

impl ErrorEntry {
    /// Wrap an error doc for registration.
    pub const fn new(doc: &'static ErrorDoc) -> Self {
        Self { doc }
    }
}

inventory::collect!(ErrorEntry);

/// Submit each listed `const` [`ErrorDoc`] to the error-code registry.
#[macro_export]
macro_rules! error_docs {
    ($($doc:path),+ $(,)?) => {
        $(
            $crate::inventory::submit! {
                $crate::ErrorEntry::new(&$doc)
            }
        )+
    };
}

/// Every error doc `product` raises, sorted by code.
pub fn error_docs(product: &str) -> Vec<&'static ErrorDoc> {
    let mut docs: Vec<&'static ErrorDoc> = inventory::iter::<ErrorEntry>()
        .map(|e| e.doc)
        .filter(|d| d.applies_to(product))
        .collect();
    docs.sort_by_key(|d| d.code);
    docs
}

/// The doc of `code` (any case) as `product` raises it, the product's own entry before a shared one.
pub fn error_doc(product: &str, code: &str) -> Option<&'static ErrorDoc> {
    let wanted = code.trim().to_ascii_uppercase();
    let docs = error_docs(product);
    let own = docs
        .iter()
        .find(|d| d.code == wanted && d.product.is_some());
    own.or_else(|| docs.iter().find(|d| d.code == wanted))
        .copied()
}

/// A usage error: the words or flags did not parse.
pub const USAGE: ErrorDoc = ErrorDoc {
    code: "E-USAGE",
    product: None,
    summary: "The words or flags did not parse; the error's `example` and `next_command` are the verb's registry example, the form to run instead.",
    next: "tutorial",
    topic: "first",
};

crate::error_docs!(USAGE);

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: ErrorDoc = ErrorDoc {
        code: "E-X",
        product: Some("p"),
        summary: "s",
        next: "init",
        topic: "first",
    };

    // frob:tests crates/gob-cli/src/error_doc.rs::ErrorDoc.applies_to
    #[test]
    fn a_shared_code_applies_to_every_product_and_an_own_code_to_one() {
        assert!(USAGE.applies_to("frob"));
        assert!(OWN.applies_to("p"));
        assert!(!OWN.applies_to("q"));
    }

    // frob:tests crates/gob-cli/src/error_doc.rs::ErrorDoc.command
    #[test]
    fn the_remedy_command_is_the_next_verb_of_the_product() {
        assert_eq!(OWN.command("p").render(), "p init");
    }

    // frob:tests crates/gob-cli/src/error_doc.rs::ErrorDoc.crumbs
    #[test]
    fn an_error_prints_next_and_learn_but_no_example() {
        assert_eq!(
            OWN.crumbs().epilogue("p").as_deref(),
            Some("Next: p init\nLearn: p tutorial first")
        );
    }

    // frob:tests crates/gob-cli/src/error_doc.rs::error_doc
    #[test]
    fn the_shared_usage_code_is_found_in_any_case() {
        assert_eq!(error_doc("anything", "e-usage"), Some(&USAGE));
        assert_eq!(error_doc("anything", "E-NOPE"), None);
    }
}
