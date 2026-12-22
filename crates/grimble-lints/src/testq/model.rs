//! Test-function discovery through the universal model.

// frob:ticket 01M6VRR46TR8D8C4TG0GYNK2NK

use gob_languages::Language;

use super::ScanError;
use crate::effect;
use crate::fn_spans;

pub(super) use crate::fn_spans::covers;

// frob:ticket 01M9PN9R864ENY3KGX5VNMXW2W
/// The adapter path whose extension selects the universal-model fold for `language`.
fn model_path(language: Language) -> &'static str {
    match language {
        Language::Rust => "model.rs",
        Language::Python => "model.py",
        Language::CSharp => "model.cs",
        Language::C => "model.c",
        Language::Cpp => "model.cpp",
        other => effect::model_path(other),
    }
}

/// Byte spans of every function, method and anonymous function of `text`, from the model.
pub(super) fn function_spans(
    language: Language,
    text: &str,
) -> Result<Vec<(usize, usize)>, ScanError> {
    fn_spans::function_spans(model_path(language), text).map_err(ScanError::Model)
}
