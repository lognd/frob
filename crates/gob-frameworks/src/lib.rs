//! Framework discovery above the symbol graph: which frameworks a repository uses, per workspace member,
//! and the facts they declare (routes with path pattern, method, handler unit, page component, layout chain
//! and status; entrypoints) (D96, docs/design/shared/code-model.md section 13.4).
//!
//! # Overview
//!
//! - [`FrameworkEntry`] is the open registry (built-ins plus `inventory::submit!`): a name, [`Detector`]s
//!   (`package.json` dependency, config file, directory convention) and a `discover` function.
//! - [`detect`] evaluates the detectors for every `package.json` of the repository, so a framework in
//!   `apps/web` of a monorepo is found even when the root declares none (~5E0V6W3).
//! - [`analyze`] detects, folds the TypeScript sources over the module graph and runs each detected
//!   framework's discovery; the result is sorted and deterministic.
//! - First adapters: react-router (route objects and `<Route>` elements, paths through `const_value`) and
//!   Next.js (`app` and `pages` directories). A route whose path is not statically known is reported with
//!   status `Unknown` and no pattern, never omitted.
//!
//! - Next.js route handlers that are re-exported (`export { GET } from "./h"`, `export { f as POST }`,
//!   `export * from`) are reported per method at `Must` with the handler in the source module; a page whose
//!   default export is `export { X as default }` or `export { default } from` names the component `X`.
//! - react-router framework mode: the `route`, `index`, `layout` and `prefix` helpers of a `routes.ts`
//!   (also through constant and imported arrays) are read like route objects, with `loader` and `action`
//!   exports as handlers.
//!
//! - HTTP layer ([`ClientCall`], [`HttpEdge`], [`link`]): `FastAPI` and Flask decorators, Express handlers and
//!   axum `route` calls become routes; `fetch`, axios and ky calls become client calls; a call and a route
//!   with the same method and path template form one cross-language edge (`Must` when both are spelled out,
//!   `May` when a path is built dynamically or a method is unknown, no edge when the path is opaque).
//!
//! The syntactic limits are the adapters' own: re-exports are resolved textually over relative modules (a
//! package or a computed specifier leaves the handler or component unnamed), and routes produced by
//! `...flatRoutes()` or any other call are reported as `Unknown`.

mod exports;
mod http;
mod nextjs;
mod port;
mod react_router;
mod registry;
mod repo;
mod route_a11y;
mod terms;
mod types;

use std::path::Path;

use gob_symbols::SymbolGraph;
use gob_walk::FileEntry;
use tracing::info;

pub use http::{ClientCall, HttpEdge, Library, link};
pub use port::{
    Direction, Key, Mechanism, Outcome, Port, Provenance, Unmatched, http_ports, render_ports,
};
pub use registry::{Detector, FrameworkEntry, detect, detect_with, frameworks};
pub use repo::Repo;
pub use route_a11y::{RouteGap, RouteUnjudged, route_gaps, route_unjudged};
pub use types::{
    Analysis, Detection, Discovery, Entrypoint, EntrypointKind, Method, Problem, Route, Status,
};

/// Detects the frameworks of every workspace member under `root` and discovers their routes and entrypoints.
///
/// `graph` is the module graph of `files`; sources are read from disk under `root`.
pub fn analyze(root: &Path, files: &[FileEntry], graph: &SymbolGraph) -> Analysis {
    let (detections, mut problems) = detect(root, files);
    let mut routes = Vec::new();
    let mut entrypoints = Vec::new();
    if !detections.is_empty() {
        let repo = Repo::load(root, files, graph);
        problems.extend(repo.problems().iter().cloned());
        let entries = frameworks();
        for det in &detections {
            let Some(entry) = entries.iter().find(|e| e.name == det.framework) else {
                continue;
            };
            let found = (entry.discover)(&repo, det);
            info!(
                framework = det.framework,
                member = det.member,
                routes = found.routes.len(),
                entrypoints = found.entrypoints.len(),
                "framework discovered"
            );
            routes.extend(found.routes);
            entrypoints.extend(found.entrypoints);
        }
    }
    // frob:ticket 01M4GM5DE96WY2ZDRZP0ETTMMF
    let http = http::extract(root, files);
    routes.extend(http.routes);
    problems.extend(http.problems);
    let mut calls = http.calls;
    routes.sort();
    routes.dedup();
    calls.sort();
    calls.dedup();
    let edges = link(&calls, &routes);
    entrypoints.sort();
    entrypoints.dedup();
    problems.sort();
    problems.dedup();
    Analysis {
        detections,
        routes,
        entrypoints,
        problems,
        calls,
        edges,
    }
}
