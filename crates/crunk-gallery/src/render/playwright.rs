//! The `web` renderer: Playwright, out of process, driven by a small embedded Node script.

// frob:ticket 01M43ATDR7DWY5RZPB3QB3GE3K

use std::path::{Path, PathBuf};

use crunk_spec::DesignSpec;
use crunk_spec::model::WebRendererParams;
use gob_exec::{Outcome, Runner};
use gob_path::Shown;
use serde_json::{Value, json};
use tracing::{debug, warn};

use super::{
    RenderError, RenderOptions, Resolved, arg, cell_stem, render_env, require_success, spec_for,
};
use crate::cells::Cell;

/// The Node script, shipped inside the crate and written next to the artifacts at render time.
pub const SCRIPT: &str = include_str!("../../node/render.mjs");

/// The command that installs Playwright and a browser.
pub const REMEDY: &str = "npm install --save-dev playwright && npx playwright install chromium";

/// Hidden directory inside the artifacts dir that holds the script and request files.
pub(crate) const WORK_DIR: &str = ".crunk";

/// Check that Node can resolve `playwright` from the project root.
///
/// # Errors
/// [`RenderError::PlaywrightMissing`] when Node is absent or cannot resolve the package.
pub(crate) fn probe(runner: &Runner, opts: &RenderOptions, root: &Path) -> Result<(), RenderError> {
    let exec = spec_for(
        opts.node.clone(),
        vec!["-e".to_owned(), "require.resolve('playwright')".to_owned()],
        Some(root),
        Vec::new(),
        opts.timeout,
    );
    let missing = |reason: String| RenderError::PlaywrightMissing {
        reason,
        remedy: REMEDY.to_owned(),
    };
    match runner.run_with_env(&exec, &render_env()) {
        Ok(out) if out.status == Outcome::Exited(0) => {
            debug!("playwright resolved");
            Ok(())
        }
        Ok(out) => {
            warn!(status = ?out.status, "playwright did not resolve");
            Err(missing("the `playwright` package was not found".to_owned()))
        }
        Err(gob_exec::ExecError::NotFound { program }) => {
            Err(missing(format!("`{program}` was not found on PATH")))
        }
        Err(e) => Err(RenderError::Exec(e)),
    }
}

/// URL schemes a screen entry may name; `javascript:`, `data:`, `chrome:` and the like are refused.
const ALLOWED_SCHEMES: &[&str] = &["http", "https", "file"];

/// The scheme of `entry` when it starts with `<scheme>://`; a path that merely contains `://`
/// later (`/go?next=http://x`) has none.
fn url_scheme(entry: &str) -> Option<&str> {
    let (scheme, _) = entry.split_once("://")?;
    let mut chars = scheme.chars();
    let valid = chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    valid.then_some(scheme)
}

/// The absolute URL of the screen entry: the entry itself, or it joined onto the platform `base_url`.
pub(crate) fn entry_url(
    resolved: &Resolved<'_>,
    web: &WebRendererParams,
) -> Result<String, RenderError> {
    let entry = &resolved.screen.entry;
    if let Some(scheme) = url_scheme(entry) {
        return if ALLOWED_SCHEMES
            .iter()
            .any(|s| scheme.eq_ignore_ascii_case(s))
        {
            Ok(entry.clone())
        } else {
            Err(RenderError::BadCell(format!(
                "entry `{entry}` uses the scheme `{scheme}`; only http, https and file pages are rendered"
            )))
        };
    }
    let base = web.base_url.as_deref().ok_or_else(|| {
        RenderError::BadCell(format!(
            "platform `{}` has no base_url for entry `{entry}`",
            resolved.platform.id
        ))
    })?;
    Ok(format!(
        "{}/{}",
        base.trim_end_matches('/'),
        entry.trim_start_matches('/')
    ))
}

/// The request document the script reads: the resolved web platform plus the state's script.
pub(crate) fn request(
    spec: &DesignSpec,
    resolved: &Resolved<'_>,
    web: &WebRendererParams,
    target: &Path,
) -> Result<Value, RenderError> {
    let url = entry_url(resolved, web)?;
    let state = resolved.state;
    let media = state.media.as_ref().unwrap_or(&web.media);
    debug!(root = %Shown::of(&spec.root), %url, "built playwright request");
    Ok(json!({
        "engine": web.engine,
        "url": url,
        "viewport": web.viewport,
        "device_scale": web.device_scale,
        "media": media,
        "locale": web.locale,
        "java_script_enabled": web.java_script_enabled,
        "init_scripts": web.init_scripts,
        "cpu_throttle": web.cpu_throttle,
        "network_throttle": web.network_throttle,
        "settle_ms": state.settle_ms.unwrap_or(web.settle_ms),
        "actions": state.actions,
        "network": state.network,
        "expect_url": state.expect_url,
        "output": target,
        "axe_output": Value::Null,
    }))
}

/// Writes the Node script and the request `body` of `cell` (as `<cell>.<kind>.json`) under the
/// work dir of the artifacts dir; returns their paths.
///
/// # Errors
/// [`RenderError::BadCell`] when a cell id carries path syntax, [`RenderError::Io`] on a write failure.
pub(crate) fn write_request(
    opts: &RenderOptions,
    cell: &Cell,
    kind: &str,
    body: &Value,
) -> Result<(PathBuf, PathBuf), RenderError> {
    let stem = cell_stem(cell)?;
    let work = opts.out_dir.join(WORK_DIR);
    std::fs::create_dir_all(&work)?;
    let script = work.join("render.mjs");
    std::fs::write(&script, SCRIPT)?;
    let req = work.join(format!("{stem}.{kind}.json"));
    std::fs::write(&req, body.to_string())?;
    Ok((script, req))
}

/// Screenshot one cell with Playwright into `target`.
///
/// # Errors
/// [`RenderError::BadCell`] without a usable URL, [`RenderError::TimedOut`] when the browser
/// outlives the timeout (it is killed), [`RenderError::Failed`] on a script failure.
pub(crate) fn render(
    runner: &Runner,
    spec: &DesignSpec,
    cell: &Cell,
    resolved: &Resolved<'_>,
    web: &WebRendererParams,
    opts: &RenderOptions,
    target: &Path,
) -> Result<(), RenderError> {
    let body = request(spec, resolved, web, target)?;
    let (script, req) = write_request(opts, cell, "request", &body)?;
    let exec = spec_for(
        opts.node.clone(),
        vec![arg(&script)?, arg(&req)?],
        Some(&spec.root),
        vec![("CRUNK_OUTPUT".to_owned(), arg(target)?)],
        opts.timeout,
    );
    let out = runner.run_with_env(&exec, &render_env())?;
    require_success(out, opts.timeout).map(|_| ())
}
