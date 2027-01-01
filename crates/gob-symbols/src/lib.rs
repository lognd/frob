//! Adapters that fold files into U terms (gob-ir), and the symbol views, imports
//! and call graph computed from them (D31, D56, code-model sections 2 and 3,
//! docs/design/shared/universal-model.md section 3, 7 and 8).
//!
//! # Overview
//!
//! - [`Adapter`]: the contract `parse`, `fold`, `capabilities`, `fidelity`.
//!   [`RustAdapter`] (F4), [`PythonAdapter`] (F3), [`CSharpAdapter`] (F1), [`GoAdapter`] (F1), [`JavaAdapter`] (F1), [`CAdapter`] (F1, C and C++), [`ShellAdapter`] (F1), [`PowerShellAdapter`] (F1), [`BatchAdapter`] (F1), [`TypeScriptAdapter`] (F3), [`CssAdapter`] (F2), [`ScssAdapter`] (F2), [`HtmlAdapter`] (F0), [`MarkdownAdapter`] (F3) and [`OpaqueAdapter`] (F0, for
//!   every file with no adapter) each produce a [`gob_ir::Term`] and a
//!   [`gob_ir::ScopeGraph`] ([`Folded`]); [`adapters`] lists them and the `inventory`-based registry
//!   ([`AdapterEntry`]) lets crates that depend on this one add more.
//! - [`SymbolRecord`] with [`Digests`] (`sig`, `body`, `doc`, `attr`, `contract`):
//!   the `unit` view of a term; digests are gob-ir scheme 2, BLAKE3 over the
//!   canonical facet stream (trivia excluded, outer attributes in Sig, G7-G9).
//! - [`extract_file`]: one file to a [`FileSymbols`] (symbols, imports, call sites,
//!   value references, `use` bindings, parse status and fidelity); [`fold_file`]
//!   also returns the term and scope graph.
//! - [`SymbolGraph`]: petgraph nodes per symbol (plus one node per file) with
//!   Contains, Imports, Calls, References and Links edges, each with a
//!   [`Status`]; [`SymbolGraph::public_api`] (re-exports followed, G10),
//!   [`SymbolGraph::affects`], [`SymbolGraph::reach`],
//!   [`SymbolGraph::affects_with_status`], [`SymbolGraph::reach_with_status`]
//!   (unresolved calls poison reach, G1-G3), [`SymbolGraph::edges_with_status`],
//!   [`SymbolGraph::graph_digest`] and [`SymbolGraph::resolve`].
//! - [`model_of_source`]: example source text plus a language tag to a [`gob_ir::Model`]; syntax
//!   errors become hole nodes, never a failure.
//! - [`build_graph`]: parallel (rayon) and incremental (per-file artifacts in
//!   [`gob_cache::Cache`]) pipeline.
//!
//! # Conventions
//!
//! - Files are symbols too: the whole-file symref `path` is a
//!   [`SymbolKind::Module`] node that contains the file's top-level items; a file
//!   no adapter claims is that node alone, folded as one `opaque(no-adapter)` unit
//!   at F0 with `parse_status` `NotParsed` (G19).
//! - An impl block is `Type[Trait]` (or `Type[impl]`); its members are
//!   `Type.method`, becoming `Type[Trait].method` only on a collision (the term
//!   itself spells members `Type[Trait].method`; the view compresses).
//! - A call edge is Must for a unique same-crate free function (or an inherent
//!   associated function named through its type), May for methods, trait
//!   dispatch, globs, ambiguous names and calls inside macros, Unknown for an
//!   unresolved or dynamic callee. A function used as a value is a May
//!   reference edge (G4).
//! - Cached payloads are serialized with `postcard` (compact, stable wire
//!   format, serde-derived) under the adapter identity
//!   `gob-symbols/v<EXTRACTOR_VERSION>/<grammar identity>`. Folded terms
//!   are cached too (`gob_ir::wire`, read by `grimble-bind`'s
//!   `CodeFile::folded`); a miss re-folds from source.

mod adapter;
mod ambient;
mod arg_shape;
mod call_args;
mod canon;
mod capvocab;
mod code_text;
mod crates;
mod def_use;
// frob:ticket 01M43ARY26XF7A4MSRAZ8V73JM
mod css;
mod html;
mod scss;
// frob:ticket 01M44YQSZ3YEXRDW9RKER9HRA2
mod csharp;
// frob:ticket 01M64VBRCNYQ3WC895EYXR6GME
mod go;
mod go_uses;
// frob:ticket 01M64VBRFWT0EKCG800ANRZDTE
mod c;
mod c_errors;
mod c_recv;
mod c_test;
mod c_uses;
mod java;
// frob:ticket 01M6CN4WNECMHQ1T65JT6CSE34
mod java_uses;
mod shell;
// frob:ticket 01MA0EJXY1PNPS1CQKY3WQPBAN
mod powershell;
mod powershell_calls;
// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
mod powershell_uses;
mod powershell_vocab;
// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
mod batch;
mod batch_lex;
mod batch_uses;
mod batch_vocab;
// frob:ticket 01M4H0RKJHHWWT0XC17W5JD1VG
mod docstatus;
mod field_writes;
// frob:ticket 01M44YQW33GJMXQ8PQBECEBCQ1
mod dotnet;
mod fold;
mod fold_memo;
mod graph;
mod markdown;
mod model;
// frob:ticket 01M47QKTN549397AFFSC3DEAQX
mod dotenv;
mod lang;
mod languages_page;
mod lexscope;
mod lookups;
mod manifest_read;
mod nodejs;
mod opaque;
mod paths;
// frob:ticket 01M3Z71542Y6NZG3G8A83EFRF2
mod actions;
mod actions_uses;
mod docker_image;
mod pin;
mod pipeline;
mod pyrecv;
mod pyshadow;
mod python;
mod qualifier;
mod registry;
mod rust;
mod rust_scan;
mod shell_script;
mod signature;
// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
pub mod shell_spawn;
mod shell_uses;
pub use shell_uses::spawn_uses;
pub use signature::{
    FileSignatures, FnSignature, Member, RetShape, SigLang, SigType, TypeDecl, file_signatures,
};
// frob:ticket 01M4MC43CFCTQ7TQCHCF0C0YRR
mod fn_index;
// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
mod arg_flow;
mod fn_literals;
mod source_model;
mod stdtypes;
mod symref;
mod tailwind_config;
mod test_path;
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
mod test_scope;
mod tree_text;
mod types;
// frob:ticket 01M43ARXMH7RJ63G8096KKJF80
mod typescript;
// frob:ticket 01M44YQWGP5553K61QKC8HB0GQ
mod unity_project;
mod view;
mod workflow_uses;
mod yaml;

pub use actions::{ActionsAdapter, is_workflow_path};
pub use adapter::{
    Adapter, Capability, CapabilityDecl, ConcreteTree, Fidelity, FileInput, FoldError, Folded,
    ParseStatus, Precision,
};
pub use ambient::{AMBIENT_CLASSES, is_ambient_name};
pub use arg_flow::{
    ArgShape, CallUse, FnSig, FnVisibility, NameUses, ParamSite, function_span, name_uses,
    param_site_of,
};
pub use arg_shape::{arg_shape, arg_text, kwarg_text};
pub use batch::{BatchAdapter, is_batch_path};
pub use c::{CAdapter, is_c_path, is_cpp_path};
pub use c_errors::c_error_facts;
pub use c_test::{
    CTest, CTestCase, CTestFramework, CTestScan, CTestUnknown, CmakeTest, c_test, c_test_scan,
    cmake_tests, is_c_test_file, is_c_test_fn, is_c_test_text, is_cmake_path,
};
pub use call_args::{ArgValue, CallArgs, call_args, sql_call_args, subscript_args};
pub use canon::{
    PathUse, PythonBinding, PythonModule, RustBinding, RustInclude, RustModule, path_uses,
    python_all, python_module, rust_includes, rust_module, rust_opens_include,
};
pub use crates::{CrateDeps, registry_dependencies};
pub use csharp::{
    CSharpAdapter, CsharpDynamicCall, CsharpTest, CsharpTestFramework, csharp_dynamic_calls,
    csharp_test, is_csharp_path, is_csharp_test_file, is_csharp_test_fn, is_csharp_test_text,
    leading_attribute_specs, leading_attributes,
};
pub use css::{CssAdapter, is_css_path};
pub use def_use::{PYTHON_SYNTAX, RUST_SYNTAX, TYPESCRIPT_SYNTAX, def_use_of, syntax_for};
pub use docker_image::{DockerfileAdapter, is_dockerfile_path};
pub use docstatus::{DocHeader, DocStatus, StatusProblem, is_generated, parse_header};
pub use dotenv::{DotenvAdapter, is_dotenv_template_path};
pub use dotnet::{
    Assignment, DotnetError, DotnetProjects, MalformedProject, NullableSetting, Project,
    SolutionEntry, parse_project, parse_solution,
};
pub use field_writes::{FieldWrites, written_names};
pub use fn_index::{IndexedFn, fn_index};
pub use fn_literals::{LiteralFunctions, literal_function_names, literal_functions};
pub use go::{GoAdapter, is_go_path};
pub use gob_caps::Lang;
/// The facet digest scheme these digests are computed under (recorded in every lock file).
pub use gob_ir::DIGEST_SCHEME;
pub use gob_ir::registry::vocab_digest;
pub use graph::{
    AccessOwner, CallEdge, EdgeBasis, EdgeKind, FileInfo, GapReason, InputsHasher, LinkCache,
    ReachSet, ResolveError, Status, StatusEdge, SymbolGraph, UnitAccess, UnitAccessKind,
};
pub use html::{HtmlAdapter, is_html_path};
pub use java::{JavaAdapter, is_java_path};
pub use lang::{lang_of_hint, lang_of_language, lang_of_tag};
pub use languages_page::languages_page;
pub use manifest_read::{
    MAX_MANIFEST_BYTES, read_manifest, read_manifest_capped, read_manifest_under,
};
pub use markdown::{MarkdownAdapter, slugify};
pub use model::{
    AttributeFact, CallRef, CallSite, DeriveDecl, Digests, FacetDigest, FieldAccess,
    FieldAccessKind, FieldDecl, FileSymbols, ImportEdge, LocalBinding, MacroUse, MapKind,
    MethodSig, Receiver, RefKind, RefSite, RetType, SelfKind, SymbolKind, SymbolRecord, UnitExtras,
    UnitFacts, UnitSpan, UseBinding, UseKind, Visibility, collapse_ws,
};
pub use nodejs::{
    JsResolution, NodeError, NodeProjects, Package, PathAlias, TsConfig, parse_package,
    pnpm_workspace_patterns,
};
pub use opaque::OpaqueAdapter;
pub use pipeline::{
    BuildStats, EXTRACTOR_VERSION, SkipKind, SkippedFile, build_graph, build_graph_with_stats,
    build_graph_with_stats_typed, extract_file, fold_file, key, workspace_c_error_facts,
    workspace_python_error_facts, workspace_rust_error_facts, workspace_typescript_error_facts,
};
pub use powershell::{PowerShellAdapter, is_powershell_path};
pub use pyrecv::{PythonReceivers, ReceiverCall, python_receiver_calls};
pub use pyshadow::{PythonShadows, python_shadows};
pub use python::{
    PythonAdapter, UnitErrorFacts, is_python_path, is_python_test_file, is_python_test_fn,
    is_python_test_module, python_error_facts,
};
pub use qualifier::{Admit, CallQualifier};
pub use registry::{
    AdapterEntry, AdapterReport, DuplicateExtension, adapter_for, adapter_for_entry,
    adapter_for_path, adapters, fidelity_report, opaque_adapter, registry_conflicts,
};
pub use rust::{RustAdapter, rust_error_facts, rust_error_facts_linked};
pub use rust_scan::{MacroCall, rust_test_spans_and_macros};
pub use scss::{ScssAdapter, is_scss_path};
pub use shell::{ShellAdapter, is_shell_path};
pub use shell_script::{Env as ShellEnv, Flow as ShellFlow, Script as ShellScript, shell_script};
pub use types::{AnnotationWeight, FnErrorFacts, TypeFacts, TypesTrust};
pub use workflow_uses::{UsesSite, workflow_uses_sites};
// frob:ticket 01M4MC43CFCTQ7TQCHCF0C0YRR
pub use source_model::{
    SourceModelError, model_of_source, model_of_source_at, model_of_source_checked,
};
pub use symref::{Symref, SymrefError, Target};
pub use tailwind_config::{
    Entry as TailwindEntry, JsonLoader, V3Read as TailwindV3Read, Val as TailwindVal,
    read_v3 as read_tailwind_v3,
};
pub use test_path::{is_bench_path, is_test_module_segment, is_test_path};
pub use test_scope::{
    Class as ScopeClass, DepKind, Dependency, FileScope, Package as CargoPackage, ScopeInput,
    ScopeMap, Target as CargoTarget, TargetKind, Undecided as ScopeUndecided,
    UndecidedReason as ScopeUndecidedReason, classify as classify_scope, packages_from_metadata,
};
pub use typescript::{
    ConstProject, Evaluated, JsxElement, JsxKind, Origin, TestItem, TestRole, TypeScriptAdapter,
    Unresolved, is_typescript_path, is_typescript_runner_test_file, is_typescript_test_file,
    is_typescript_test_fn, is_unitless, jsx_elements, numeric_raw, test_items, test_unit_name,
    typescript_error_facts,
};
pub use unity_project::{
    Assembly as UnityAssembly, TestMode as UnityTestMode, UnityAssignment, UnityProjects,
};
pub use view::model_symbols;
