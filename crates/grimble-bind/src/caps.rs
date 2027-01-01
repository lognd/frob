//! CAP001 (through `grimble_capabilities::build`) and CAP002: the capability cell of a node, from observed uses and its `may` grants.
//!
//! Binding.md 7.2 item 3: a use of an ungranted atom in code a node owns is `undeclared` and
//! CAP001 (Error, P+, deny by default). Item 6: a grant whose whole scope is Must-owned,
//! detector-covered and complete, and in which no use is possible, is `declared-unused` and
//! CAP002 (Warn, P-). A use is a call that resolves to nothing in the repository and whose
//! callee text is in the callee vocabulary of an atom for the file's language
//! (`gob_ir::registry::callee_vocab`, class = the atom name). A May-owned use never fires CAP001
//! (it is Unresolved) and does prevent CAP002.
//!
//! CAP002 reads its cells from the public [`grant_cells`] matrix API (one [`GrantCell`] per judgeable
//! grant), the source the matrix verb consumes instead of rebuilding cells from CAP findings.
//!
//! Method vocabulary (ticket 2T7C4A9): `Path.m` names method `m` on a receiver whose type is
//! `pathlib.Path`, resolved textually (a `Path(..)` chain, or a name assigned or annotated as one
//! in the same file); it is a Must use. A `.m` entry on a receiver that does not resolve is a May
//! use, reported Unresolved (`docs/design/grimble/binding.md` section 7: unknown never reads as clean).
//!
//! Import resolution (ticket D36SRKP): besides the call graph, `gob_symbols::path_uses` resolves
//! each call and each function-valued reference through `use ... as`, from-imports, `let` and
//! assignment aliases (including the bare builtin `open`, ticket 8B9HSHH), literal `getattr` / `import_module` (the same use as the direct form) and explicit
//! `std::` / `tokio::` roots (which a repository type named `Command` cannot hide). Rust names are
//! followed across the repository (ticket 01M64230DV9KGPE0JH2D37NDVN, `rust_modules`): type aliases,
//! `pub use` chains over inline modules and `mod x;` files, same-file `macro_rules!` bodies and
//! literal `include!` targets resolve to the origin path; globs, fragment-path macros, computed
//! includes and missing module files are Unresolved. A Python `from m import *` (ticket G68NRS1) resolves each
//! bare name no scope binds to the single known vocabulary module that supplies it (certain);
//! several wildcards, a relative or unknown module, or a repository module that may re-export the
//! name are reported Unresolved against every atom the name could reach, and a repository
//! module's literal `__all__` (or its own definition of the name) is honoured. A name-computed lookup (`getattr`, `__import__`,
//! `importlib.import_module`, `vars(m)[n]`, `m.__dict__[n]`, `sys.modules[n]`) resolves through
//! the shared gob-ir `name_lookup` rule (ticket 6CV37RW): a literal name denotes the origin symbol
//! exactly as the direct form, any other name is reported Unresolved against every atom its known
//! prefix could reach.
//!
//! Python `eval`, `exec` and `compile` (atom `code.eval`, ticket T78E2WZ) resolve through the same
//! alias and import machinery (`e = eval`, `builtins.eval`, `from builtins import exec as run`,
//! `getattr(builtins, 'eval')`, `__builtins__['eval']`). A constant source is parsed and its uses
//! are scanned in the scopes of the call; any other source, an unparsable or over-nested one, is a
//! certain `code.eval` use (ticket 01M9NGEDP6H53RDBK254SWQQ64); a
//! function value is reported Unresolved against `code.eval`, naming the call. A spelled name alone
//! is never a certain use, but a called builtin evaluator on a non-constant source is.
//!
//! Python entry points (ticket 01M6422ZVVSTEKVMY0PR269X33): the os exec, spawn and fork family,
//! `pty`, asyncio subprocesses, `http.client`, urllib3, httpx, smtplib, ftplib, asyncio streams
//! (constructor and module-function entry points), `os.environ` / `os.environb` reads (also by
//! index or iteration), ctypes loaders, `pickle` / `marshal` / `shelve` / `dill` /
//! `cloudpickle` loaders (atom `code.eval`) and archive extraction are registered in
//! `gob_symbols::capvocab`. `tarfile` / `zipfile` `extract` / `extractall` are typed through the
//! constructing call (the pack's receiver families); an untyped receiver in a file that reaches the module
//! is Unresolved. Not covered: methods on `http.client` / `smtplib` / `ftplib` connections and
//! asyncio loop methods beyond the constructors, and the Python `ffi` detector.
//!
//! TypeScript family and C# (ticket PKW7X2J): `typescript` (TypeScript, JavaScript, Node, Deno,
//! Bun) and `csharp` files are judged by import resolution alone, never by spelled call text, so
//! a local object named `fs` or a repository class named `File` is not a capability. The
//! registry entries live in `gob_symbols::capvocab`; they are matched against paths resolved
//! through ES imports, `require`, `import x = require`, ambient globals, and C# `using`
//! (namespace, `static`, alias, `global::`). A computed `require(n)` or `obj[n]` stays Unresolved,
//! and `Assembly.Load` is never a certain use (a TypeScript `eval` / `Function` / `vm.run*` is).
//!
//! No-detector languages (ticket 01M5XNNHET0VW6RFJAF0QH7RRS): a node owning shell, Dockerfile or
//! workflow code, for which no atom has a detector, reports one CAP001 Unresolved naming the
//! unknown atoms (`cap_no_detector`) instead of reading as clean. Data files do not count.
//!
//! Python cross-module and multi-binding names (ticket 7XKRQQ2): a path written through a project
//! module (`from helpers import r`, `helpers.r(..)`, relative imports) is followed through that
//! module's own imports to its origin symbol (`python_modules`); a name bound several ways (rebound,
//! try/except fallback, conditional shadow) is reported per origin, Unresolved.
//!
//! Typed receivers (tickets YCR4M6H and 01M64230GWHHTH9R7CZ55XRPGG): a Rust vocabulary entry
//! `<type path>.<method>` (`ureq::Agent.run`) names a method call whose receiver type resolves,
//! from the syntax tree, to that path: through `use` imports (also function-local) and aliases,
//! struct fields (`self.agent`), parameters, `let` bindings scoped lexically (an inner `let` hides
//! the outer name only inside its block), constructors, the declared return types of functions and
//! methods in the file (builder chains), `?` / `unwrap` / `if let Some` / `match` unwrapping,
//! `Arc` / `Box` / `Rc` / lock wrappers, `clone()` and typed `const` / `static` items. It is a
//! Must use. A receiver typed by a generic parameter, `impl Trait`, `dyn Trait` or an associated
//! type is Unresolved: a May use of every typed method of that name. A receiver of any other
//! unknown type is not reported.
//!
//! Calls into another node (ticket 01M642304NQ5XQP3WWD0T8Z2BM, audit case q07): a use belongs to the
//! node that owns the code it sits in, but a node that calls a function owned elsewhere also
//! reaches what that function does. Every call edge the graph resolved (imports, aliases,
//! re-exports, methods with a proven receiver; any language with a call graph, so Python,
//! TypeScript/JavaScript, C# and Rust) whose callee sits in code owned by a different node carries
//! the callee's uses, and those reached through its own calls in turn, to the caller's owner
//! (`propagate_cross_node`). The carried use is certain only when every hop is a proven (`Must`,
//! symbolic) edge and the original use was certain; a hop that is `May` or a method-name guess
//! makes it a May use, reported Unresolved. The traversal keeps a visited set, so recursion and
//! call cycles terminate and there is no depth bound to hit. A call that resolves to nothing in
//! the repository carries nothing (its vocabulary match is judged directly). A callee's nested
//! units count as part of it; module-level code of the callee's file is not reached by a call.
//!
//! Function values (ticket 01M5XNNJ994RN6Y24AT6ZD117V): a reference to a function used as a value
//! (`let f = write_any;`, `for_each(write_any)`) that is not itself a call is carried as a May
//! hop, so the capability reaches the caller as Unresolved; closures and trait-object dispatch
//! already arrive as May edges. A `provides C via S` boundary (capabilities.md 5.3,
//! ticket 01M666NX8TN1R3X13Q4S9CTJ1V) stops the walk: when the traversal reaches a symbol the
//! owning node declared a provider, only the uses of the provided atom `C` found in S itself are
//! carried (the boundary's declared effect) and the calls S makes are not followed, so the
//! interior of S does not leak to its callers. A wrapper with no `provides` is never a boundary.
//! Not yet modeled: narrowing the carried use to the declared arguments of `C`, and the caller
//! side `may C via S`.
//!
//! Known limits: receiver typing is per file and textual (no cross-module constants, no
//! shadowing by unannotated parameters; typed receivers resolve only types written in the same
//! file, not values returned by calls); `open(..)` in a write mode is `fs.write` (ticket 01M4HYH9CDNJSYEZQGKRZA7WX2) but a mode other than a literal (or a `*args` / `**kw` call) is a May `fs.write` beside the read; a call is matched to its use by byte offset, so an aliased or shadowed `open` is judged symbolically (ticket 01M5XNNHY7KZDKBZKK2MM08TTF); a Rust `OpenOptions::new()` / `File::options()` builder is followed through chains and `let` bindings (`argdet.rs`): `read(true)` alone needs only `fs.read`, `write` / `append` / `create` / `truncate` need `fs.write`, a conditional or escaping builder is May; `shutil.copy*` / `fs::copy` / `shutil.move` scope `fs.read` to the source and `fs.write` to the destination; `os.open` flags are modeled from literal `os.O_*` terms joined by `|` (`O_RDONLY` reads; `O_WRONLY` / `O_APPEND` / `O_CREAT` / `O_TRUNC` / `O_EXCL` write; `O_RDWR` both; any other flag expression is a May `fs.write`; ticket 01M6607NN6SJGYE41YHRVV6B3H), `shutil.move` / `os.rename` / `os.replace` / `fs::rename` scope `fs.write` to both the source and the destination (tickets 01M61Y356JN6KCHRD81WWJ56CZ, 01M6607P2VZ5WZ4SH1TNZD5P85); other languages' open modes are not modeled; template excuses are resolved to files and CAP004 (packs-and-plugins.md 6.7) is emitted from `grimble_capabilities::excuse::cap004` (Error for a certain use, Unresolved for a May use; the use is then not also CAP001); the pack
//! severity is consulted for CAP001 (ticket K4EMP90): `[packs.severity]` for the atom, else the
//! atom row (`warn` there makes the denied use Unresolved, never an Error), else Error; the message
//! carries the row's rationale and safer alternative. CAP002 is a Warning.
//!
//! `may` arguments (ticket 5X9CAQE): a grant `may fs.read("config/**")` covers a use only when the
//! use's argument is statically known and `grimble_model::args::judge` matches it against a grant
//! argument. The argument is folded by `gob_symbols::call_args` (literals, concatenations,
//! single-assignment constants, tuples, path wrappers); a `Path("a").read_text()` receiver call is judged on the
//! constructor's literal argument (ticket QHP1AT8). A known argument outside every covering
//! grant argument is CAP001 (Error) naming both. An argument that cannot be folded, a use through
//! another receiver form, or an atom a pack declares is Unresolved with reason
//! `unresolved-edge`, never clean. Paths are compared lexically (symlinks are not followed).
//!
//! Grant scope (ticket M64HENY): a grant's `at` selector is judged against the unit of the use
//! (the call edge's from-symbol) and its enclosing symbols, not its file. `at "f.rs::allowed"`
//! covers a use in `allowed` and in anything nested in it, and a use in a sibling function of
//! the same file is CAP001. CAP002 asks whether any use falls inside the selected units.

// frob:ticket 01M4FGXTB8T0F8AHNN604XCAZV
// frob:ticket 01M4FGXX1F6W7Z1K22NFSW5067
// frob:ticket 01M4HW9Y1TXZCN4Y5RF2T7C4A9
// frob:ticket 01M5XNNJXHY369P16NZJMQ3SX6
// frob:ticket 01M64230AR8DHJZY9QQS3EC85S
// frob:ticket 01M4HEMAM737MTY3385G7VKXQ4
// frob:ticket 01M5XNNHY7KZDKBZKK2MM08TTF
// frob:ticket 01M59RWT16TFNSACMMTTXX200T
// frob:ticket 01M5XNNHBSPSM5XFG8FM64HENY
// frob:ticket 01M5XNNHJ0ES2PB6ZKAD36SRKP
// frob:ticket 01M5XNNH61Z437EDDB05X9CAQE
// frob:ticket 01M5XNNHRFE1K2DHBD7S9HQ7A6
// frob:ticket 01M5XWCAYVZQX363SSWYCR4M6H
// frob:ticket 01M4HYH9CDNJSYEZQGKRZA7WX2
// frob:ticket 01M642307T98S89GQ4APKW7X2J
// frob:ticket 01M6422Z8JGE789ZHW4G68NRS1
// frob:ticket 01M642304NQ5XQP3WWD0T8Z2BM
// frob:ticket 01M5XNNJ994RN6Y24AT6ZD117V

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use gob_ir::Answer;
use gob_ir::core_pack::{names_callee, wildcard_prefix};
use gob_ir::registry::{DetectorKind, atoms, callee_vocab, detectors};
use gob_rules::Severity;
use gob_symbols::{EdgeKind, Target};
use gob_walk::{Owner, selects_unit_or_enclosing};
use grimble_capabilities::excuse::{self, Excuse, GrantScope, UseSite};
use grimble_capabilities::{Cell, NodeInput};
use grimble_model::args::{ArgKind, Judgement, arg_kind, judge};
use grimble_model::ast::EntityKind;
use grimble_model::{PackDetectorKind, PackPin, pack_arg_kind};

mod arg_flow;
mod argdet;
mod candidates;
mod csopen;
mod db;
mod db_rust;
mod python_modules;
mod rstype;
mod rust_eval;
mod rust_modules;
// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
mod silent;
pub mod taint;

use crate::code::CodeFile;
use crate::eval::{Cx, Output};
use crate::model::Grant;
use crate::types::Reason;
use python_modules::Modules;
use rust_modules::RustModules;
use silent::Dependencies;
pub(crate) use silent::FunctionValues;

/// How many example call sites one finding names.
const EXAMPLES: usize = 3;

/// One observed use of an atom.
#[derive(Clone, Debug)]
struct Use {
    atom: String,
    file: String,
    /// The from-symbol of the call edge as text: the unit the use sits in.
    unit: String,
    /// The qualname segments of that unit (empty for module-level code).
    qual: Vec<String>,
    line: Option<u32>,
    /// The byte offset of the call when the source knows it: pins argument analysis to the exact call.
    offset: Option<usize>,
    callee: String,
    /// False when the receiver type did not resolve: a May use whoever owns the code.
    certain: bool,
    /// The statically known argument the call passes (see `attach_args`); `None` when it does not
    /// fold, which an argument-scoped grant can never clear.
    arg: Option<String>,
    /// For a use carried across a call: the file and unit of the code that does the effect (the
    /// callee side), which `except via` judges. `None` on a direct use, whose own site is it.
    // frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH
    origin: Option<(String, Vec<String>)>,
    /// True when the use is a SQL `DELETE` or `TRUNCATE` of the table in `arg` (language-v2 L16): the erased answer reads it.
    // frob:ticket 01MACRJ7C10GMSW16V2DVHQGQF
    delete: bool,
}

impl Use {
    fn site(&self) -> String {
        match self.line {
            Some(l) => format!("{}:{l} {}", self.file, self.callee),
            None => format!("{} {}", self.file, self.callee),
        }
    }
}

/// Uses by node anchor: `lo` from Must-owned code, `hi` only from May-owned code.
#[derive(Default)]
struct Uses {
    lo: BTreeMap<String, Vec<Use>>,
    hi: BTreeMap<String, Vec<Use>>,
    /// Uses in code no node owns (`Owner::Foreign`): checked against an implicit node with no
    /// grants (default-deny, ticket S9HQ7A6).
    unowned: Vec<Use>,
    /// Uses in code whose owner cannot be named and has no candidate (a hidden remainder).
    unseen: Vec<Use>,
    /// Calls into repository code the graph has no edge for: a literal `import_module` / `getattr`
    /// naming a repository function (ticket 01M9P03Q75Z8W7CCAYVTHZQM5A), by calling file.
    dynamic_hops: Vec<(String, CallHop)>,
    /// The callback bounds a call through a parameter consumed, by (file, function, parameter).
    // frob:ticket 01MA47BVQD5JWEAD49N429W1R8
    bounds_used: BTreeMap<(String, String, String), silent::UsedBound>,
    /// The bound rows no creator check could prove, reported once each.
    bound_notes: Vec<silent::BoundNote>,
}

/// Why CAP001 and CAP002 have no subject: no node owns code, so no cell exists.
pub fn caps_inapplicable(model: &crate::model::Model) -> Option<&'static str> {
    let owns = model
        .entities
        .values()
        .any(|e| e.kind == EntityKind::Node && !e.external && e.owns_code());
    (!owns).then_some("no node owns code, so no use can be observed")
}

/// Why SYS012 has no subject: no template excuse meets a node grant, so none can contradict.
pub fn sys012_inapplicable(model: &crate::model::Model) -> Option<&'static str> {
    let has = |kind, any: fn(&crate::model::Entity) -> bool| {
        model.entities.values().any(|e| e.kind == kind && any(e))
    };
    let both = has(EntityKind::Template, |e| !e.excuses.is_empty())
        && has(EntityKind::Node, |e| !e.grants.is_empty());
    (!both).then_some("no template excuse and node grant exist together to contradict")
}

/// Why CAP004 has no subject: CAP001/CAP002 are inapplicable, or no template declares an excuse.
pub fn cap004_inapplicable(model: &crate::model::Model) -> Option<&'static str> {
    if let Some(why) = caps_inapplicable(model) {
        return Some(why);
    }
    let excused = model
        .entities
        .values()
        .any(|e| e.kind == EntityKind::Template && !e.excuses.is_empty());
    (!excused).then_some("no template declares an excuse, so none can mask a use")
}

/// Why CAP006 has no subject: the model declares no `ceiling`, so no grant can exceed one.
pub fn cap006_inapplicable(model: &crate::model::Model) -> Option<&'static str> {
    model
        .ceilings
        .is_empty()
        .then_some("no `ceiling` is declared, so no grant can exceed one")
}

/// Why CLAIM004 has nothing to judge: no `never NODE uses ATOM` claim is declared.
pub fn claim004_inapplicable(model: &crate::model::Model) -> Option<&'static str> {
    let any = model
        .entities
        .values()
        .any(|e| e.kind == EntityKind::Claim && e.never.is_some());
    (!any).then_some("no `never NODE uses ATOM` claim is declared")
}

/// Why CLAIM006 has nothing to judge: no `never NODE uses ATOM except via SEL` claim is declared.
// frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH
pub fn claim006_inapplicable(model: &crate::model::Model) -> Option<&'static str> {
    let any = model
        .entities
        .values()
        .any(|e| e.never.as_ref().is_some_and(|n| n.carved));
    (!any).then_some("no `never NODE uses ATOM except via SEL` claim is declared")
}

fn callee_of(text: &str) -> &str {
    text.strip_suffix("(..)").unwrap_or(text)
}

/// The import-expanded path of each Rust call of a file, by (line, spelled text).
type Expanded = BTreeMap<(u32, String), String>;

/// The import-expanded path of every Rust path call in `src`.
// frob:ticket 01M98BEV7QARMMTN7GAFBV51ZG
fn expanded_calls(src: &str) -> Expanded {
    gob_symbols::path_uses("rust", src)
        .into_iter()
        .filter(|pu| pu.call && !pu.computed && !pu.dynamic)
        .map(|pu| ((pu.line, pu.spelled), pu.path))
        .collect()
}

/// True when the Rust call spelled `callee` at `line` names a path an import roots in a crate whose
/// `Command` is a builder (`use gob_cli::clap::Command; Command::new(..)`), so no vocabulary matches.
// frob:ticket 01M98BEV7QARMMTN7GAFBV51ZG
fn import_roots_in_non_process_crate(expanded: &Expanded, line: Option<u32>, callee: &str) -> bool {
    let Some(line) = line else { return false };
    expanded
        .get(&(line, callee.to_owned()))
        .and_then(|p| p.split_once("::"))
        .is_some_and(|(root, _)| gob_ir::core_pack::non_process_crates().contains(&root))
}

/// [`import_roots_in_non_process_crate`] for a call in `code`, expanding its file once.
// frob:ticket 01M98BEV7QARMMTN7GAFBV51ZG
fn builder_import(
    cache: &mut BTreeMap<String, Expanded>,
    code: &CodeFile,
    line: Option<u32>,
    callee: &str,
) -> bool {
    if code.language != "rust" || !callee.contains("::") {
        return false;
    }
    if !cache.contains_key(&code.path)
        && let Some(src) = code.source()
    {
        cache.insert(code.path.clone(), expanded_calls(&src));
    }
    cache
        .get(&code.path)
        .is_some_and(|x| import_roots_in_non_process_crate(x, line, callee))
}

/// True when a computed (unknown-tail) use of `path` may reach vocabulary `name`: the name lives
/// under the path, is the path, or (Rust) is spelled relative to a module the path ends in, as
/// after `use std::arch::*` (names are matched by suffix, so `arch::asm` is `std::arch::asm`).
fn computed_reaches(lang: &str, name: &str, path: &str) -> bool {
    if name == path || name.starts_with(&format!("{path}.")) {
        return true;
    }
    if let Some(p) = wildcard_prefix(name)
        && path.starts_with(p.trim_end_matches([':', '.']))
    {
        return true;
    }
    if lang != "rust" {
        return false;
    }
    if name.starts_with(&format!("{path}::")) {
        return true;
    }
    // some proper segment-prefix of the name is a segment-suffix of the path
    let segs: Vec<&str> = name.split("::").collect();
    (1..segs.len()).any(|k| {
        let q = segs[..k].join("::");
        path == q || path.ends_with(&format!("::{q}"))
    })
}

/// True for languages whose uses are found only by import resolution: a spelled call-graph text
/// (`fs.readFile`) proves nothing there, since the receiver may be any local object named `fs`.
// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
fn resolved_only(lang: &str) -> bool {
    matches!(
        lang,
        "typescript"
            | "csharp"
            | "go"
            | "java"
            | "c"
            | "cpp"
            | "shell"
            | "powershell"
            | "batch"
            | "github-actions"
    )
}

/// The stand-in atom of a computed use with nothing known about its callee: it reaches no real
/// atom, so the use is reported once as Unresolved instead of once per vocabulary atom. Its cause
/// is `opaque-value`: the callee is a value the analysis cannot read.
// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
const UNBOUNDED_OPAQUE: &str = "unbounded-effect/opaque-value";

/// The stand-in atom of a call into a dependency no vocabulary row vouches for (unknown-callee.md
/// C12): what the dependency does is unknown, so the use is reported, never passed silently.
// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
const UNBOUNDED_DEPENDENCY: &str = "unbounded-effect/unvouched-dependency";

/// The reason an uncertain use of `atom` is undecidable: `unknown-dep` for a call into an
/// unvouched dependency, `unresolved-edge` for every other uncertain use.
// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
fn uncertain_reason(atom: &str) -> Reason {
    if atom == UNBOUNDED_DEPENDENCY {
        Reason::UnknownDep
    } else {
        Reason::UnresolvedEdge
    }
}

/// The atom of the code-evaluating builtins, whose use is only ever unresolved from a name.
const CODE_EVAL: &str = "code.eval";

/// One atom a call may use and whether the call certainly does.
struct Hit {
    atom: String,
    certain: bool,
}

// frob:ticket 01M9QTR45AEB94EHD9HBD14EVM
/// Every atom with a callee vocabulary in `lang` and that vocabulary: the shared registry's atoms
/// and the atoms of the enabled repository packs whose detector row is a `callee` row.
///
/// A workflow's `run:` scripts are shell, so the `github-actions` vocabulary also holds the shell
/// command words (ticket 01M9QTR45AEB94EHD9HBD14EVM). A shell script's spawned `pwsh -Command`
/// script and a PowerShell script's spawned `bash -c` script are scanned in place, so the shell,
/// PowerShell and workflow vocabularies each hold the other shells' words (`sh.` and `ps.` paths
/// never collide; ticket 01MA0EK0F7MTRYY6PHKJJFRS14). Batch (`bat.` paths) is one more member of
/// that family (ticket 01MA1338J7JJFF79BJ63K9ATQF).
// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
fn vocabularies<'a>(
    lang: &str,
    packs: &'a BTreeMap<String, PackPin>,
) -> Vec<(&'a str, BTreeSet<&'a str>)> {
    let mut out = vocabularies_of(lang, packs);
    for other in spawned_script_languages(lang) {
        for (atom, names) in vocabularies_of(other, packs) {
            match out.iter_mut().find(|(a, _)| *a == atom) {
                Some((_, have)) => have.extend(names),
                None => out.push((atom, names)),
            }
        }
    }
    out
}

/// The other script languages whose uses a `lang` file carries: the scripts its shells spawn.
/// A `cmd /c` script is read by the batch scanner, and a batch script's `bash -c` and
/// `powershell -Command` scripts by theirs, so batch joins the shell family both ways
/// (ticket 01MA1338J7JJFF79BJ63K9ATQF).
// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
fn spawned_script_languages(lang: &str) -> &'static [&'static str] {
    match lang {
        "github-actions" => &["shell", "powershell", "batch"],
        "shell" => &["powershell", "batch"],
        "powershell" => &["shell", "batch"],
        "batch" => &["shell", "powershell"],
        _ => &[],
    }
}

/// The vocabularies of `lang` alone.
fn vocabularies_of<'a>(
    lang: &str,
    packs: &'a BTreeMap<String, PackPin>,
) -> Vec<(&'a str, BTreeSet<&'a str>)> {
    let mut out: Vec<(&'a str, BTreeSet<&'a str>)> = Vec::new();
    for a in atoms()
        .into_iter()
        .filter(|a| !gob_ir::core_pack::is_grouping(a.name))
    {
        if let Answer::Exact(names) = callee_vocab(lang, a.name) {
            out.push((a.name, names));
        }
    }
    for d in packs
        .values()
        .flat_map(|p| p.detectors.iter())
        .filter(|d| d.kind == PackDetectorKind::Callee && d.lang == lang)
    {
        let names = d.names.iter().map(String::as_str);
        match out.iter_mut().find(|(a, _)| *a == d.atom) {
            Some((_, have)) => have.extend(names),
            None => out.push((d.atom.as_str(), names.collect())),
        }
    }
    out
}

/// The atoms whose vocabulary in `lang` names the call `callee`, given the lazily computed type of
/// its receiver.
// frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
fn atoms_of(
    vocabs: &[(&str, BTreeSet<&str>)],
    lang: &str,
    callee: &str,
    receiver_is_path: &mut dyn FnMut(&str) -> bool,
    reaches_pathlib: bool,
) -> Vec<Hit> {
    let mut out = Vec::new();
    // The method forms are spelled once per call, not once per atom.
    let method = callee
        .rsplit_once('.')
        .map(|(recv, m)| (recv, m, format!(".{m}"), format!("Path.{m}")));
    for (atom, names) in vocabs {
        let atom = *atom;
        if names_callee(lang, names, callee) {
            out.push(Hit {
                atom: atom.to_owned(),
                // a spelled `builtins.eval` names no source: whether the code is constant is
                // only known to the symbolic pass, so the name alone is never proof (T78E2WZ)
                certain: atom != CODE_EVAL,
            });
            continue;
        }
        let Some((recv, m, dot_m, path_m)) = &method else {
            continue;
        };
        if !names.contains(dot_m.as_str()) {
            // A `Path.m` entry without an any-receiver `.m` form (`mkdir`, `unlink`, `rename`, ..) is
            // a Must use on a receiver proven a `pathlib.Path`, and a May use on an unproven one in
            // a file that reaches `pathlib` for the methods only a path has (ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0).
            if lang == "python" && names.contains(path_m.as_str()) {
                if receiver_is_path(recv) {
                    out.push(Hit {
                        atom: atom.to_owned(),
                        certain: true,
                    });
                } else if reaches_pathlib && PATH_ONLY_METHODS.contains(m) {
                    tracing::debug!(
                        callee,
                        atom,
                        "Path method on an unproven receiver in a pathlib file: May"
                    );
                    out.push(Hit {
                        atom: atom.to_owned(),
                        certain: false,
                    });
                }
            }
            continue;
        }
        if lang == "python"
            && gob_ir::core_pack::receiver_families(lang).any(|f| f.methods.contains(&(atom, *m)))
        {
            // typed by its receiver's constructor, not by this call's text (`scan_python_receivers`)
            continue;
        }
        if names.contains(path_m.as_str()) && receiver_is_path(recv) {
            out.push(Hit {
                atom: atom.to_owned(),
                certain: true,
            });
        } else {
            tracing::debug!(
                callee,
                atom,
                "vocabulary method on an unresolved receiver: May"
            );
            out.push(Hit {
                atom: atom.to_owned(),
                certain: false,
            });
        }
    }
    out
}

/// `pathlib.Path` methods whose names few other receivers share: an unproven receiver calling one in
/// a file that reaches `pathlib` is a May use. `replace`, `exists` and the like are left out (`str.replace`).
const PATH_ONLY_METHODS: &[&str] = &["mkdir", "touch", "unlink", "rmdir", "rename"];

/// Python receiver typing: is the expression `recv` a `pathlib.Path`? Textual and per file.
mod pytype {
    /// Methods and attributes that keep a `Path` a `Path`.
    const KEEPS: [&str; 14] = [
        "resolve",
        "absolute",
        "parent",
        "parents",
        "joinpath",
        "with_name",
        "with_suffix",
        "with_stem",
        "expanduser",
        "relative_to",
        "readlink",
        "home",
        "cwd",
        "samefile",
    ];

    fn is_ident(c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }

    /// The names already resolved in one query, with their answers.
    pub(super) type Memo = std::collections::HashMap<String, bool>;

    /// How many continuation lines one assignment's right-hand side may span.
    const MAX_RHS_LINES: usize = 200;

    /// The index just past the bracket group opening at byte `at` of `s`, honouring quotes.
    fn skip_group(s: &str, at: usize) -> Option<usize> {
        let mut depth = 0usize;
        let mut quote: Option<char> = None;
        for (i, c) in s[at..].char_indices() {
            match quote {
                Some(q) => {
                    if c == q {
                        quote = None;
                    }
                }
                None => match c {
                    '"' | '\'' => quote = Some(c),
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' => {
                        depth = depth.checked_sub(1)?;
                        if depth == 0 {
                            return Some(at + i + c.len_utf8());
                        }
                    }
                    _ => {}
                },
            }
        }
        None
    }

    /// Split `s` on top-level `/` (true division, not `//`).
    fn split_div(s: &str) -> Vec<&str> {
        let mut parts = Vec::new();
        let (mut last, mut i) = (0, 0);
        let b = s.as_bytes();
        while i < b.len() {
            match b[i] {
                b'(' | b'[' | b'{' => match skip_group(s, i) {
                    Some(end) => {
                        i = end;
                        continue;
                    }
                    None => return vec![s],
                },
                b'"' | b'\'' => {
                    let q = b[i];
                    i += 1;
                    while i < b.len() && b[i] != q {
                        i += 1;
                    }
                }
                b'/' if b.get(i + 1) != Some(&b'/') && i > 0 && b[i - 1] != b'/' => {
                    parts.push(&s[last..i]);
                    last = i + 1;
                }
                _ => {}
            }
            i += 1;
        }
        parts.push(&s[last..]);
        parts
    }

    /// True when `e` is a `Path(..)` / `Path.home()` head followed only by Path-keeping steps.
    fn path_chain(e: &str) -> bool {
        let rest = ["pathlib.Path", "Path"]
            .iter()
            .find_map(|h| e.strip_prefix(h))
            .filter(|r| !r.starts_with(is_ident));
        let Some(mut rest) = rest else { return false };
        loop {
            rest = rest.trim_start();
            if rest.is_empty() {
                return true;
            }
            if rest.starts_with('(') {
                let Some(end) = skip_group(rest, 0) else {
                    return false;
                };
                rest = &rest[end..];
                continue;
            }
            let Some(after) = rest.strip_prefix('.') else {
                return false;
            };
            let n = after.find(|c: char| !is_ident(c)).unwrap_or(after.len());
            if !KEEPS.contains(&&after[..n]) {
                return false;
            }
            rest = &after[n..];
        }
    }

    /// The right-hand sides and annotations evidencing `name` in `src`: `(is_path, is_evidence)`.
    fn evidence(src: &str, name: &str, depth: usize, memo: &mut Memo) -> Vec<bool> {
        let mut out = Vec::new();
        let mut lines = src.lines().peekable();
        while let Some(line) = lines.next() {
            let t = line.trim_start();
            let Some(after) = t.strip_prefix(name).filter(|r| !r.starts_with(is_ident)) else {
                continue;
            };
            let after = after.trim_start();
            let (ann, rest) = match after.strip_prefix(':') {
                Some(a) => match a.split_once('=') {
                    Some((ann, rhs)) if !rhs.starts_with('=') => (Some(ann.trim()), Some(rhs)),
                    _ => (Some(a.trim().trim_end_matches(',')), None),
                },
                None => (
                    None,
                    after.strip_prefix('=').filter(|r| !r.starts_with('=')),
                ),
            };
            if ann.is_none() && rest.is_none() {
                continue;
            }
            if let Some(ann) = ann {
                if ann == "Path" || ann == "pathlib.Path" {
                    out.push(true);
                    continue;
                }
                if rest.is_none() {
                    // `name: Other` in a signature or bare annotation
                    out.push(false);
                    continue;
                }
            }
            let mut rhs = rest.unwrap_or("").to_owned();
            for _ in 0..MAX_RHS_LINES {
                if skip_group_balanced(&rhs).is_some() {
                    break;
                }
                let Some(l) = lines.next() else { break };
                rhs.push(' ');
                rhs.push_str(l.trim());
            }
            out.push(is_path_expr(src, &rhs, depth + 1, memo));
        }
        // `name: Path` inside a single-line signature
        for pat in [format!("{name}: Path"), format!("{name}: pathlib.Path")] {
            for (i, _) in src.match_indices(&pat) {
                let before_ok = !src[..i].ends_with(is_ident);
                let after_ok = !src[i + pat.len()..].starts_with(is_ident);
                let line_start = src[..i].rsplit('\n').next().unwrap_or("").trim().is_empty();
                if before_ok && after_ok && !line_start {
                    out.push(true);
                }
            }
        }
        out
    }

    fn skip_group_balanced(s: &str) -> Option<()> {
        let mut depth = 0i32;
        let mut quote: Option<char> = None;
        for c in s.chars() {
            match quote {
                Some(q) if c == q => quote = None,
                Some(_) => {}
                None => match c {
                    '"' | '\'' => quote = Some(c),
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' => depth -= 1,
                    _ => {}
                },
            }
        }
        (depth <= 0).then_some(())
    }

    /// True when the expression `expr` evaluates to a `pathlib.Path` as far as `src` shows.
    pub(super) fn is_path_expr(src: &str, expr: &str, depth: usize, memo: &mut Memo) -> bool {
        if depth > 4 || !src.contains("pathlib") {
            return false;
        }
        let e = expr.trim();
        let e = e.split('#').next().unwrap_or(e).trim();
        if let Some(inner) = e
            .strip_prefix('(')
            .filter(|_| skip_group(e, 0) == Some(e.len()))
        {
            return is_path_expr(
                src,
                inner.strip_suffix(')').unwrap_or(inner),
                depth + 1,
                memo,
            );
        }
        let parts = split_div(e);
        if parts.len() > 1 {
            return parts.iter().any(|p| is_path_expr(src, p, depth + 1, memo));
        }
        if path_chain(e) {
            return true;
        }
        if !e.is_empty() && e.chars().all(is_ident) {
            return name_is_path(src, e, depth, memo);
        }
        false
    }

    /// Whether the name `e` is a `Path`, resolved once per query: a name met again (a cycle, or a
    /// sibling that names it) takes the answer already made, `false` while it is being resolved.
    fn name_is_path(src: &str, e: &str, depth: usize, memo: &mut Memo) -> bool {
        if let Some(known) = memo.get(e) {
            return *known;
        }
        memo.insert(e.to_owned(), false);
        let ev = evidence(src, e, depth, memo);
        let verdict = !ev.is_empty() && ev.iter().all(|p| *p);
        memo.insert(e.to_owned(), verdict);
        verdict
    }
}

/// Files an owner `Must` claims go to `lo` when certain, else `hi`; `May` owners get `hi`.
fn route(uses: &mut Uses, owner: &Owner, u: Use) {
    match owner {
        Owner::Must(n) if !u.certain => {
            uses.hi.entry(n.as_str().to_owned()).or_default().push(u);
        }
        Owner::Must(n) => uses.lo.entry(n.as_str().to_owned()).or_default().push(u),
        Owner::May(ns) => {
            for n in ns {
                uses.hi
                    .entry(n.as_str().to_owned())
                    .or_default()
                    .push(u.clone());
            }
        }
        // A tie names its candidates: each may own the use.
        Owner::Unknown(ns) if !ns.is_empty() => {
            for n in ns {
                uses.hi
                    .entry(n.as_str().to_owned())
                    .or_default()
                    .push(u.clone());
            }
        }
        Owner::Unknown(_) => uses.unseen.push(u),
        Owner::Foreign => uses.unowned.push(u),
    }
}

/// The owner of the unit a use sits in. A file no selector reaches has no ownership units at all
/// (see `owner::build`), so its code is `Foreign` rather than skipped; frob-owned and unwalked
/// files and units the owner pass never saw have no owner to judge (`None`).
fn owner_of_use(cx: &Cx<'_>, unit: &str, path: &str) -> Option<Owner> {
    if let Some(uo) = cx.owners.units.get(unit) {
        return Some(uo.merged.owner.clone());
    }
    let unreached = cx.owners.files.get(path).is_some_and(|fo| !fo.expanded);
    if unreached && !crate::frob_owned::is_frob_owned(path, cx.ledger_dir) {
        tracing::debug!(path, unit, "use sits in code no node owns");
        return Some(Owner::Foreign);
    }
    None
}

/// The last path segment of a vocabulary name (`fs::read` -> `read`, `subprocess.run` -> `run`).
fn last_segment(name: &str) -> &str {
    let name = name
        .trim_start_matches('.')
        .trim_end_matches('*')
        .trim_end_matches(['.', ':']);
    name.rsplit(['.', ':']).next().unwrap_or(name)
}

/// The ownership unit holding byte `offset` of a file: its innermost symbol that is a unit, else
/// the file unit. Returns the unit's symref text and qualname segments.
fn unit_at(
    cx: &Cx<'_>,
    symbols: &gob_symbols::FileSymbols,
    file_unit: &str,
    offset: usize,
) -> (String, Vec<String>) {
    let width = |s: &gob_symbols::SymbolRecord| u32::from(s.span.end()) - u32::from(s.span.start());
    let holder = symbols
        .symbols
        .iter()
        .filter(|s| {
            usize::try_from(u32::from(s.span.start())).is_ok_and(|a| a <= offset)
                && usize::try_from(u32::from(s.span.end())).is_ok_and(|b| offset < b)
        })
        .filter(|s| cx.owners.units.contains_key(&s.symref.to_string()))
        .min_by_key(|s| width(s));
    match holder {
        Some(s) => (
            s.symref.to_string(),
            match s.symref.target() {
                Target::Symbol(segs) => segs.clone(),
                _ => Vec::new(),
            },
        ),
        None => (file_unit.to_owned(), Vec::new()),
    }
}

/// frob:ticket 01M642301PNSE0VTM2F313NY13
/// True when the call edge proves no target: unresolved, or a guess by method name alone. A
/// project class that merely shares a method's name must never hide a use whose receiver may be
/// a capability type, so such an edge is judged like an unresolved call.
fn is_open_call(e: &gob_symbols::StatusEdge) -> bool {
    e.kind == EdgeKind::Calls && (e.to.is_none() || (e.basis == gob_symbols::EdgeBasis::NameOnly))
}

/// (file, line, name) of every call the graph resolved inside the repository.
fn graph_resolved_calls(cx: &Cx<'_>) -> BTreeSet<(String, u32, String)> {
    let mut local = BTreeSet::new();
    for e in cx.graph.edges_with_status() {
        if e.kind == EdgeKind::Calls
            && e.to.is_some()
            && !is_open_call(e)
            && let (Some(l), Some(n)) = (e.line, e.name.as_ref())
        {
            local.insert((e.from.path().to_owned(), l, n.clone()));
        }
    }
    local
}

/// Dedup keys (unit, line, atom, certain) of every use already recorded.
fn seen_uses(uses: &Uses) -> BTreeSet<(String, Option<u32>, String, bool)> {
    let mut set = BTreeSet::new();
    for us in uses
        .lo
        .values()
        .chain(uses.hi.values())
        .chain([&uses.unowned, &uses.unseen])
    {
        for u in us {
            set.insert((u.unit.clone(), u.line, u.atom.clone(), u.certain));
        }
    }
    set
}

/// Files the import-resolution pass reads: every unit file plus unexpanded (unowned) files.
fn scan_files<'a>(cx: &'a Cx<'_>) -> BTreeSet<&'a str> {
    cx.owners
        .units
        .values()
        .map(|u| u.file.as_str())
        .chain(
            cx.owners
                .files
                .iter()
                .filter(|(_, fo)| !fo.expanded)
                .map(|(p, _)| p.as_str()),
        )
        .collect()
}

/// Parsed relevance gate: whether `src` has any path use (a call, alias or function-valued
/// reference) at all. A lexical text test is defeatable (a function pointer or an alias names no
/// vocabulary entry), so no language is ruled out by spelling; only a file the parser finds no
/// use in is skipped (ticket 01M681KDM0YZZ6T0TJFPCEN1A8). The vocabulary is kept in the
/// signature for callers; relevance no longer depends on it.
fn file_is_relevant(language: &str, src: &str, _vocab: &[(&str, BTreeSet<&str>)]) -> bool {
    // frob:ticket 01M681KDM0YZZ6T0TJFPCEN1A8
    let relevant = !gob_symbols::path_uses(language, src).is_empty();
    tracing::trace!(language, relevant, "parsed relevance gate");
    relevant
}

/// The atoms whose vocabulary the use `callee` names: a wildcard's hits, a computed use's reachable
/// atoms, or the atoms naming the callee exactly.
// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
fn vocab_hits<'a>(
    language: &str,
    vocab: &[(&'a str, BTreeSet<&'a str>)],
    star: Option<&StarOutcome<'a>>,
    pu: &gob_symbols::PathUse,
    callee: &str,
) -> Vec<&'a str> {
    if let Some(star) = star {
        return star.hits.clone();
    }
    if let Some(atom) = spawn_poison_atom(pu) {
        return vec![atom];
    }
    // frob:ticket 01M78RWCD8SY69H44WENCV14W4
    if pu.computed && callee.is_empty() {
        tracing::debug!(
            line = pu.line,
            "empty-callee computed use collapsed to one unresolved use"
        );
        return vec![UNBOUNDED_OPAQUE];
    }
    vocab
        .iter()
        .filter(|(_, names)| {
            if pu.computed {
                // unknown tail: any atom whose vocabulary lives under the known prefix
                // (or a vocabulary entry that is the path itself: a computed use of `eval`)
                // an empty callee is handled above (ticket NCV14W4)
                names.iter().any(|n| computed_reaches(language, n, callee))
            } else {
                names_callee(language, names, callee)
            }
        })
        .map(|(a, _)| *a)
        .collect()
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
/// The atom of a spawned shell script the analysis cannot read (`gob_symbols::shell_spawn`):
/// arbitrary execution is a use of `code.eval`, an option built at run time the opaque stand-in.
/// `None` for every other use.
fn spawn_poison_atom(pu: &gob_symbols::PathUse) -> Option<&'static str> {
    match pu.path.as_str() {
        gob_symbols::shell_spawn::POISON_ARBITRARY => Some(CODE_EVAL),
        gob_symbols::shell_spawn::POISON_OPAQUE => Some(UNBOUNDED_OPAQUE),
        _ => None,
    }
}

// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
/// The callee a use is reported under: the reason, for a spawned script the analysis cannot read.
fn shown_callee(pu: &gob_symbols::PathUse, callee: &str) -> String {
    if spawn_poison_atom(pu).is_some() {
        pu.spelled.clone()
    } else {
        callee.to_owned()
    }
}

/// Whether a `code.eval` use resolved from an import is certain.
///
/// A Python `exec` / `eval` / `compile` builtin reaches here only when its source is not a
/// constant (a constant one is scanned for its own uses), and a TypeScript `eval`, `Function` or
/// `vm.run*` evaluates its argument whatever it is: the use is certain, with no receiver involved.
/// A PowerShell evaluator (`Invoke-Expression`, `Add-Type`, `[ScriptBlock]::Create`) is a command
/// the scanner resolved by name, alias and shadowing, so it keeps `base`. Every other language
/// keeps `base` only outside the resolved-only languages, which is false for a spelled evaluator.
// frob:ticket 01M9NGEDP6H53RDBK254SWQQ64
// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
fn builtin_eval_is_certain(
    language: &str,
    pu: &gob_symbols::PathUse,
    callee: &str,
    base: bool,
) -> bool {
    // frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
    // a spawned shell given a script it cannot read certainly runs it
    if pu.path == gob_symbols::shell_spawn::POISON_ARBITRARY {
        return base;
    }
    match language {
        "python" => {
            base || (pu.dynamic
                && pu.call
                && matches!(
                    callee,
                    "builtins.eval" | "builtins.exec" | "builtins.compile"
                ))
        }
        "typescript" => !pu.computed && !pu.maybe && pu.wildcards.is_empty() && pu.call,
        "powershell" => base,
        _ => base && !resolved_only(language),
    }
}

/// The paths a use may denote once repository re-exports are followed, with whether each is unproven.
fn rewrite_path(
    cx: &Cx<'_>,
    path: &str,
    language: &str,
    pu: &gob_symbols::PathUse,
    modules: &mut Modules,
    rust_modules: &mut RustModules,
) -> Vec<(String, bool)> {
    let origins = match language {
        "python" => modules.origins(cx, path, &pu.path),
        "rust" if !pu.external_root => rust_modules.origins(cx, path, &pu.path),
        _ => return vec![(pu.path.clone(), false)],
    };
    origins.into_iter().map(|o| (o.path, o.unproven)).collect()
}

/// The path uses of every relevant file, read and parsed in parallel.
///
/// Reading, the relevance prefilter and `path_uses` (a tree-sitter parse) dominate the pass and
/// depend on the file alone, so they run on the rayon pool; the order-dependent resolution that
/// follows stays serial and takes each file's result from the map.
fn prepare_path_uses<'a>(
    cx: &Cx<'_>,
    files: &BTreeSet<&'a str>,
    reaching: &BTreeSet<String>,
) -> BTreeMap<&'a str, Vec<gob_symbols::PathUse>> {
    use rayon::prelude::*;
    let vocabs: BTreeMap<&str, Vec<(&str, BTreeSet<&str>)>> = SCANNED_LANGUAGES
        .iter()
        .map(|&lang| (lang, vocabularies(lang, cx.packs)))
        .collect();
    let paths: Vec<&'a str> = files.iter().copied().collect();
    let memo = IncludeMemo::default();
    let out: BTreeMap<&'a str, Vec<gob_symbols::PathUse>> = paths
        .par_iter()
        .filter_map(|&path| {
            let code = cx.code.file(path)?;
            let vocab = vocabs.get(lang_of(code))?;
            let src = code.source()?;
            if !file_is_relevant(lang_of(code), &src, vocab) && !reaching.contains(path) {
                return None;
            }
            code.symbols()?;
            let mut found = gob_symbols::path_uses(lang_of(code), &src);
            if lang_of(code) == "rust" {
                found.extend(included_uses(cx, &memo, path, &src, 0));
            }
            Some((path, found))
        })
        .collect();
    tracing::debug!(files = out.len(), "path uses prepared in parallel");
    out
}

// frob:ticket 01M9QTR45AEB94EHD9HBD14EVM
/// The language capability detectors judge `code` under: a workflow file folds through the YAML
/// adapter but is judged as `github-actions`; every other file is judged by its adapter language.
fn lang_of(code: &crate::code::CodeFile) -> &str {
    if gob_symbols::is_workflow_path(&code.path) {
        "github-actions"
    } else {
        code.language.as_str()
    }
}

/// Languages the import-resolution pass reads.
// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
const SCANNED_LANGUAGES: [&str; 12] = [
    "rust",
    "python",
    "typescript",
    "csharp",
    "go",
    "java",
    "c",
    "cpp",
    "shell",
    "powershell",
    "batch",
    "github-actions",
];

/// Uses found by import resolution (ticket D36SRKP): calls and function values whose written
/// path names a vocabulary entry only through an alias, a from-import, a `let` binding, a literal
/// `getattr` / `import_module`, or an explicit `std::` / `tokio::` root that a same-named
/// repository item hides from the call graph. Added to `uses` unless the call-graph pass already
/// recorded the same atom on the same line of the same unit.
// frob:ticket 01M9P03Q75Z8W7CCAYVTHZQM5A
// frob:ticket 01MA0EK11FB6BGD3T8Z0SZCGMZ
// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
#[allow(clippy::too_many_lines)] // one pass per file: variants, hits and routing together
fn scan_resolved(cx: &Cx<'_>, uses: &mut Uses) {
    let local = graph_resolved_calls(cx);
    let mut seen = seen_uses(uses);
    let files = scan_files(cx);
    let mut vocabs: BTreeMap<String, Vec<(&str, BTreeSet<&str>)>> = BTreeMap::new();
    let reaching = module_reaching(cx, &files);
    let mut prepared = prepare_path_uses(cx, &files, &reaching);
    let mut stars = StarSets::default();
    let mut modules = Modules::default();
    let mut rust_modules = RustModules::default();
    let mut deps = Dependencies::default();
    let mut added = 0usize;
    for path in files {
        let Some(code) = cx.code.file(path) else {
            continue;
        };
        if !SCANNED_LANGUAGES.contains(&lang_of(code)) {
            continue;
        }
        let vocab = vocabs
            .entry(lang_of(code).to_owned())
            .or_insert_with(|| vocabularies(lang_of(code), cx.packs));
        let Some(found) = prepared.remove(path) else {
            continue;
        };
        let Some(symbols) = code.symbols() else {
            continue;
        };
        let file_unit = gob_symbols::Symref::file(path).to_string();
        for pu in found {
            // frob:ticket 01M9P03Q75Z8W7CCAYVTHZQM5A
            if lang_of(code) == "python"
                && pu.dynamic
                && !pu.computed
                && let Some(to) = repo_symbol(cx, path, &pu.path)
            {
                let (unit, qual) = unit_at(cx, symbols, &file_unit, pu.offset);
                tracing::debug!(file = path, line = pu.line, path = %pu.path, "literal dynamic lookup of a repository symbol");
                uses.dynamic_hops.push((
                    path.to_owned(),
                    CallHop {
                        from: qual,
                        unit,
                        line: Some(pu.line),
                        text: pu.spelled.clone(),
                        to,
                        proven: !pu.maybe,
                    },
                ));
            }
            if !pu.external_root
                && !pu.dynamic
                && !pu.maybe
                && local.contains(&(
                    path.to_owned(),
                    pu.line,
                    last_segment(&pu.spelled).to_owned(),
                ))
            {
                tracing::debug!(file = path, line = pu.line, spelled = %pu.spelled, "resolved path is a repository item");
                continue;
            }
            let star = (!pu.wildcards.is_empty())
                .then(|| resolve_star(cx, &mut stars, path, lang_of(code), vocab, &pu));
            // a path may be rewritten by a repository module's own re-exports (Python modules,
            // Rust modules, type aliases and `mod x;` files; ticket 01M64230DV9KGPE0JH2D37NDVN)
            let variants = if star.is_none() && !pu.computed {
                rewrite_path(
                    cx,
                    path,
                    lang_of(code),
                    &pu,
                    &mut modules,
                    &mut rust_modules,
                )
            } else {
                vec![(pu.path.clone(), false)]
            };
            for (callee, unproven) in variants {
                let mut hits = vocab_hits(lang_of(code), vocab, star.as_ref(), &pu, &callee);
                if hits.is_empty() && star.is_none() {
                    hits.extend(deps.unvouched(cx, path, lang_of(code), vocab, &pu, &callee));
                }
                if hits.is_empty() {
                    continue;
                }
                let (unit, qual) = unit_at(cx, symbols, &file_unit, pu.offset);
                let Some(owner) = owner_of_use(cx, &unit, path) else {
                    tracing::debug!(file = path, unit = %unit, "resolved use has no ownership unit");
                    continue;
                };
                // a literal lookup name denotes the origin symbol exactly as the direct form; only
                // a computed name, several possible bindings or origins are unproven
                let certain = !pu.computed
                    && !pu.maybe
                    && !unproven
                    && star.as_ref().is_none_or(|st| st.certain);
                for atom in hits {
                    // a spelled `Assembly.Load` names no source: only unproven; a builtin evaluator
                    // is certain (ticket 01M9NGEDP6H53RDBK254SWQQ64)
                    // what an unvouched dependency does is never known (ticket 01MA0FFNWXTWX4HR2Q4D11N3R9)
                    let certain = if atom == CODE_EVAL {
                        builtin_eval_is_certain(lang_of(code), &pu, &callee, certain)
                    } else {
                        certain && atom != UNBOUNDED_DEPENDENCY
                    };
                    if !seen.insert((unit.clone(), Some(pu.line), atom.to_owned(), certain)) {
                        continue;
                    }
                    tracing::debug!(file = path, line = pu.line, atom, %callee, certain, "resolved capability use");
                    added += 1;
                    route(
                        uses,
                        &owner,
                        Use {
                            atom: atom.to_owned(),
                            file: path.to_owned(),
                            unit: unit.clone(),
                            qual: qual.clone(),
                            line: Some(pu.line),
                            offset: Some(pu.offset),
                            callee: shown_callee(&pu, &callee),
                            certain,
                            arg: None,
                            origin: None,
                            delete: is_file_removal(atom, &callee),
                        },
                    );
                }
            }
        }
    }
    tracing::info!(added, "import-resolved capability uses added");
}

/// One structural detector row: the atom, its kind and its expanded grammar patterns.
type StructuralRow<'a> = (&'a str, PackDetectorKind, Vec<String>);

/// The structural detector rows of the enabled packs for `lang`: `(atom, kind, patterns)`, with
/// every `import` row's module names already expanded to the language's import patterns.
fn structural_rows<'a>(packs: &'a BTreeMap<String, PackPin>, lang: &str) -> Vec<StructuralRow<'a>> {
    packs
        .values()
        .flat_map(|p| p.detectors.iter())
        .filter(|d| d.kind.is_structural() && d.lang == lang)
        .map(|d| {
            let patterns = if d.kind == PackDetectorKind::Import {
                d.patterns
                    .iter()
                    .flat_map(|m| gob_pattern::detector::import_patterns(lang, m))
                    .collect()
            } else {
                d.patterns.clone()
            };
            (d.atom.as_str(), d.kind, patterns)
        })
        .collect()
}

/// Pack `import`, `attribute` and `pattern` detector rows (ticket 01M5XNNJHXH8FFQ9JHJP21FHB9): run
/// each row's grammar patterns over every scanned file of its language and route one certain use
/// per match to the owner of the enclosing unit. A pattern that does not compile, or a file that
/// does not parse, is logged and fires nothing (the cell is never reported clean by guessing).
// frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
fn scan_structural(cx: &Cx<'_>, uses: &mut Uses) {
    if !cx
        .packs
        .values()
        .flat_map(|p| p.detectors.iter())
        .any(|d| d.kind.is_structural())
    {
        return;
    }
    let mut seen = seen_uses(uses);
    let mut rows: BTreeMap<String, Vec<StructuralRow<'_>>> = BTreeMap::new();
    let mut added = 0usize;
    for path in scan_files(cx) {
        let Some(code) = cx.code.file(path) else {
            continue;
        };
        let rows = rows
            .entry(code.language.clone())
            .or_insert_with(|| structural_rows(cx.packs, &code.language));
        if rows.is_empty() {
            continue;
        }
        let (Some(src), Some(symbols)) = (code.source(), code.symbols()) else {
            continue;
        };
        let file_unit = gob_symbols::Symref::file(path).to_string();
        let lines = gob_text::LineIndex::new(&src).unwrap_or_default();
        for (atom, kind, patterns) in rows.iter() {
            let sites = match gob_pattern::detector::sites(&code.language, patterns, &src) {
                Ok(s) => s,
                Err(err) => {
                    tracing::warn!(file = path, atom, %err, "structural detector could not run");
                    continue;
                }
            };
            for offset in sites {
                let (unit, qual) = unit_at(cx, symbols, &file_unit, offset);
                let Some(owner) = owner_of_use(cx, &unit, path) else {
                    continue;
                };
                let line = lines.line_at(offset);
                if !seen.insert((unit.clone(), Some(line), (*atom).to_owned(), true)) {
                    continue;
                }
                tracing::debug!(file = path, line, atom, ?kind, "structural capability use");
                added += 1;
                route(
                    uses,
                    &owner,
                    Use {
                        atom: (*atom).to_owned(),
                        file: path.to_owned(),
                        unit,
                        qual,
                        line: Some(line),
                        offset: Some(offset),
                        callee: format!("{kind:?}").to_lowercase(),
                        certain: true,
                        arg: None,
                        origin: None,
                        delete: false,
                    },
                );
            }
        }
    }
    tracing::info!(added, "structural capability uses added");
}

/// The grammar patterns of Rust code that needs `unsafe`: a block, an `unsafe fn`, an `unsafe impl`
/// and an `unsafe trait`. A raw-pointer dereference is legal only inside one of these, so each
/// such use is covered by its enclosing site.
const RUST_UNSAFE_PATTERNS: [&str; 7] = [
    "unsafe { $$$A }",
    "unsafe fn $N($$$A) { $$$B }",
    "unsafe fn $N($$$A) -> $R { $$$B }",
    "pub unsafe fn $N($$$A) { $$$B }",
    "pub unsafe fn $N($$$A) -> $R { $$$B }",
    "pub(crate) unsafe fn $N($$$A) { $$$B }",
    "pub(crate) unsafe fn $N($$$A) -> $R { $$$B }",
];

// frob:ticket 01M9P4T2DVTE4SV6SDWG5THRXN
/// Rust `unsafe` blocks, `unsafe fn`s, `unsafe impl`s and `unsafe trait`s raise the `unsafe` atom,
/// found by parsing the file with grammar patterns (a spelled `unsafe` in a string or comment is
/// no site). A file that does not parse fires nothing.
// frob:ticket 01M9Q0TXB7JSX7T2YJN19JZKYP
// frob:ticket 01MA2E24R5Y2B8N67XWZQT8J62
fn scan_rust_unsafe(cx: &Cx<'_>, uses: &mut Uses) {
    let mut seen = seen_uses(uses);
    let patterns: Vec<String> = RUST_UNSAFE_PATTERNS
        .iter()
        .map(|p| (*p).to_owned())
        .collect();
    for path in scan_files(cx) {
        let Some(code) = cx.code.file(path) else {
            continue;
        };
        if code.language != "rust" {
            continue;
        }
        let (Some(src), Some(symbols)) = (code.source(), code.symbols()) else {
            continue;
        };
        // Every pattern spells the `unsafe` keyword, so a file without that text has no site.
        // frob:ticket 01MA2E24R5Y2B8N67XWZQT8J62
        if !src.contains("unsafe") {
            continue;
        }
        let Ok(sites) = gob_pattern::detector::sites("rust", &patterns, &src) else {
            tracing::warn!(file = path, "rust unsafe scan could not run");
            continue;
        };
        let file_unit = gob_symbols::Symref::file(path).to_string();
        let lines = gob_text::LineIndex::new(&src).unwrap_or_default();
        for offset in sites {
            let (unit, qual) = unit_at(cx, symbols, &file_unit, offset);
            let Some(owner) = owner_of_use(cx, &unit, path) else {
                continue;
            };
            let line = lines.line_at(offset);
            if !seen.insert((unit.clone(), Some(line), "unsafe".to_owned(), true)) {
                continue;
            }
            tracing::debug!(file = path, line, "rust unsafe capability use");
            route(
                uses,
                &owner,
                Use {
                    atom: "unsafe".to_owned(),
                    file: path.to_owned(),
                    unit,
                    qual,
                    line: Some(line),
                    offset: Some(offset),
                    callee: "unsafe".to_owned(),
                    certain: true,
                    arg: None,
                    origin: None,
                    delete: false,
                },
            );
        }
    }
}

/// The Python and Rust files that may reach a vocabulary callee through a repository re-export
/// (tickets 01M6422ZN7HKF98JDAP7XKRQQ2, 01M64230DV9KGPE0JH2D37NDVN): those that mention one, and
/// those that mention the module name of such a file. A Rust file that holds an `include!` also
/// counts. Other files are not parsed.
fn module_reaching(cx: &Cx<'_>, files: &BTreeSet<&str>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for lang in ["python", "rust"] {
        let vocab = vocabularies(lang, cx.packs);
        let sources: Vec<(String, String)> = files
            .iter()
            .filter_map(|p| {
                let code = cx.code.file(p)?;
                (code.language == lang).then_some(())?;
                Some(((*p).to_owned(), code.source()?))
            })
            .collect();
        let found = if lang == "python" {
            python_modules::reaching(
                &sources,
                |src| file_is_relevant(lang, src, &vocab),
                python_modules::stem,
            )
        } else {
            python_modules::reaching(
                &sources,
                |src| file_is_relevant(lang, src, &vocab) || src.contains("include!"),
                rust_modules::stem,
            )
        };
        out.extend(found);
    }
    out
}

/// The memoized uses of one include target; `None` when it cannot be read.
type IncludeUses = Option<std::sync::Arc<Vec<gob_symbols::PathUse>>>;

/// The uses of one `include!` target (with its own nested includes), computed once per
/// (target, depth) however many sources include it; shared by the parallel file workers.
#[derive(Default)]
struct IncludeMemo(std::sync::Mutex<HashMap<(String, usize), IncludeUses>>);

impl IncludeMemo {
    /// The memoized uses for `key`, built by `make` on first request only.
    fn get_or(
        &self,
        key: (String, usize),
        make: impl FnOnce() -> Option<Vec<gob_symbols::PathUse>>,
    ) -> Option<std::sync::Arc<Vec<gob_symbols::PathUse>>> {
        let lock = || {
            self.0
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
        };
        if let Some(hit) = lock().get(&key) {
            return hit.clone();
        }
        let built = make().map(std::sync::Arc::new);
        lock().entry(key).or_insert(built).clone()
    }
}

/// The uses of the files a Rust source pulls in with a literal `include!("file.rs")` (ticket
/// 01M64230DV9KGPE0JH2D37NDVN), re-attributed to the call site; a target that cannot be read
/// becomes one computed (Unresolved) use there. Each target is read and parsed once (`memo`).
fn included_uses(
    cx: &Cx<'_>,
    memo: &IncludeMemo,
    file: &str,
    src: &str,
    depth: usize,
) -> Vec<gob_symbols::PathUse> {
    const MAX_INCLUDE_DEPTH: usize = 4;
    let dir = file.rsplit_once('/').map_or("", |(d, _)| d);
    let mut out = Vec::new();
    for inc in gob_symbols::rust_includes(src) {
        let target = gob_path::normalize(dir, &inc.target)
            .filter(|t| depth < MAX_INCLUDE_DEPTH && cx.code.file(t).is_some());
        let nested = target.as_deref().and_then(|t| {
            memo.get_or((t.to_owned(), depth), || {
                let text = cx.code.file(t)?.source()?;
                let mut nested = gob_symbols::path_uses("rust", &text);
                nested.extend(included_uses(cx, memo, t, &text, depth + 1));
                Some(nested)
            })
        });
        let Some(nested) = nested else {
            tracing::debug!(file, line = inc.line, target = %inc.target, "include! target unreadable; unresolved");
            out.push(unresolved_include(inc.offset, inc.line));
            continue;
        };
        tracing::debug!(
            file,
            line = inc.line,
            target = ?target,
            "include! target folded into the call site"
        );
        for pu in nested.iter() {
            let mut pu = pu.clone();
            pu.offset = inc.offset;
            pu.line = inc.line;
            out.push(pu);
        }
        if out.len() > MAX_INCLUDED_USES {
            tracing::debug!(
                file,
                line = inc.line,
                "include! expansion too large; unresolved"
            );
            return vec![unresolved_include(inc.offset, inc.line)];
        }
    }
    out
}

/// The most uses one file's `include!` expansion may hold before it collapses to one unresolved
/// use: a file that includes itself, or a diamond of includes, grows as the fan-out to the depth.
const MAX_INCLUDED_USES: usize = 10_000;

/// The one computed (Unresolved) use standing for an `include!` whose code cannot be followed.
fn unresolved_include(offset: usize, line: u32) -> gob_symbols::PathUse {
    gob_symbols::PathUse {
        offset,
        line,
        spelled: "include!".to_owned(),
        path: String::new(),
        call: true,
        dynamic: true,
        external_root: false,
        computed: true,
        wildcards: Vec::new(),
        maybe: false,
    }
}

/// How a name bound by `from m import *` resolves (ticket G68NRS1).
struct StarOutcome<'a> {
    /// Atoms whose vocabulary the name may denote.
    hits: Vec<&'a str>,
    /// True only when exactly one wildcard module can supply the name and it is a known
    /// vocabulary module: the use then denotes that origin symbol exactly.
    certain: bool,
}

// frob:ticket 01M9P03Q75Z8W7CCAYVTHZQM5A
/// The repository file and qualname a dotted Python path (`pkg.mod.run`) names: the longest module
/// prefix that is a repository file, then a symbol that file itself defines. `None` for a relative
/// path, a name the module only re-exports, or a path outside the repository.
fn repo_symbol(cx: &Cx<'_>, importer: &str, dotted: &str) -> Option<(String, Vec<String>)> {
    if dotted.starts_with('.') {
        return None;
    }
    let segs: Vec<&str> = dotted.split('.').collect();
    for k in (1..segs.len()).rev() {
        let Some(file) = star_repo_file(cx, importer, &segs[..k].join(".")) else {
            continue;
        };
        let defined = cx.code.file(&file)?.symbols()?.symbols.iter().any(
            |s| matches!(s.symref.target(), Target::Symbol(t) if t.len() == 1 && t[0] == segs[k]),
        );
        return defined.then(|| (file, segs[k..].iter().map(|s| (*s).to_owned()).collect()));
    }
    None
}

/// What a repository module offers a wildcard importer under one name.
enum StarExport {
    /// `__all__` (or the private-underscore rule) keeps the name out of the import.
    Excluded,
    /// The module defines the name itself: a repository item, not a capability.
    Defined,
    /// The module may still re-export the name through its own imports.
    Maybe,
}

/// The repository file a wildcard module names: relative to the importer (`.x`, `..x`), or an
/// absolute dotted path from the root or beside the importer. `None` when no file matches.
fn star_repo_file(cx: &Cx<'_>, importer: &str, module: &str) -> Option<String> {
    let dir = importer.rsplit_once('/').map_or("", |(d, _)| d);
    let dots = module.chars().take_while(|c| *c == '.').count();
    let rest = module[dots..].replace('.', "/");
    let mut bases: Vec<String> = Vec::new();
    if dots > 0 {
        let mut base = dir;
        for _ in 1..dots {
            base = base.rsplit_once('/').map_or("", |(d, _)| d);
        }
        bases.push(base.to_owned());
    } else {
        bases.push(String::new());
        bases.push(dir.to_owned());
        bases.push("src".to_owned());
    }
    for base in bases {
        let join = |tail: &str| {
            [base.as_str(), tail]
                .iter()
                .filter(|p| !p.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join("/")
        };
        let candidates = if rest.is_empty() {
            vec![join("__init__.py")]
        } else {
            vec![
                join(&format!("{rest}.py")),
                join(&format!("{rest}/__init__.py")),
            ]
        };
        if let Some(found) = candidates.into_iter().find(|c| cx.code.file(c).is_some()) {
            return Some(found);
        }
    }
    None
}

/// Each wildcard-imported module's `__all__`, read and parsed once however many uses name it.
#[derive(Default)]
struct StarSets(HashMap<String, Option<BTreeSet<String>>>);

impl StarSets {
    /// The `__all__` of `file` (`None` when absent or unreadable), loaded by `load` on first request.
    fn all_with(
        &mut self,
        file: &str,
        load: impl FnOnce() -> Option<BTreeSet<String>>,
    ) -> Option<&BTreeSet<String>> {
        self.0.entry(file.to_owned()).or_insert_with(load).as_ref()
    }
}

/// What the repository module at `file` exports under `name` to a wildcard importer.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn star_export(cx: &Cx<'_>, stars: &mut StarSets, file: &str, name: &str) -> StarExport {
    let Some(code) = cx.code.file(file) else {
        return StarExport::Maybe;
    };
    let listed = listed_in_all(stars, file, code, name);
    let excluded = match listed {
        Some(listed) => !listed,
        None => name.starts_with('_'),
    };
    if excluded {
        return StarExport::Excluded;
    }
    if defines_top_level(code, name) {
        StarExport::Defined
    } else {
        StarExport::Maybe
    }
}

/// Whether the module `code` defines a top-level symbol called `name`.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn defines_top_level(code: &CodeFile, name: &str) -> bool {
    code.symbols().is_some_and(|fs| {
        fs.symbols.iter().any(|s| {
            matches!(s.symref.target(), Target::Symbol(segs) if segs.len() == 1 && segs[0] == name)
        })
    })
}

/// Whether the `__all__` of the module `code` at `file` lists `name`; `None` when it has none.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn listed_in_all(stars: &mut StarSets, file: &str, code: &CodeFile, name: &str) -> Option<bool> {
    stars
        .all_with(file, || {
            code.source().and_then(|src| gob_symbols::python_all(&src))
        })
        .map(|all| all.contains(name))
}

/// Resolves a Python use of a name bound by `from m import *` to the vocabulary atoms it may
/// denote. A single known vocabulary module gives the origin symbol (`os` + `getenv` ->
/// `os.getenv`, certain). Several wildcards, a relative or unknown module, or a repository module
/// that may re-export the name leave the origin unproven: every atom whose vocabulary ends in
/// the written path is reported, uncertain, never dropped silently.
fn resolve_star<'a>(
    cx: &Cx<'_>,
    stars: &mut StarSets,
    importer: &str,
    lang: &str,
    vocab: &'a [(&'a str, BTreeSet<&'a str>)],
    pu: &gob_symbols::PathUse,
) -> StarOutcome<'a> {
    let head = pu.path.split('.').next().unwrap_or(&pu.path);
    let known_module = |m: &str| {
        vocab
            .iter()
            .any(|(_, ns)| ns.iter().any(|n| n.starts_with(&format!("{m}."))))
    };
    let mut live = 0usize;
    let mut open = false;
    let mut known: Vec<&str> = Vec::new();
    for m in &pu.wildcards {
        if let Some(file) = star_repo_file(cx, importer, m) {
            match star_export(cx, stars, &file, head) {
                StarExport::Excluded => {
                    tracing::debug!(module = %m, name = head, "wildcard module does not export the name");
                }
                StarExport::Defined => live += 1,
                StarExport::Maybe => {
                    live += 1;
                    open = true;
                }
            }
        } else if !m.starts_with('.') && known_module(m) {
            live += 1;
            known.push(m);
        } else {
            tracing::debug!(module = %m, name = head, "wildcard module is unresolved");
            live += 1;
            open = true;
        }
    }
    let mut hits: Vec<&str> = vocab
        .iter()
        .filter(|(_, names)| {
            known
                .iter()
                .any(|m| names_callee(lang, names, &format!("{m}.{}", pu.path)))
        })
        .map(|(a, _)| *a)
        .collect();
    if open {
        let tail = format!(".{}", pu.path);
        for (atom, names) in vocab {
            if !hits.contains(atom) && names.iter().any(|n| *n == pu.path || n.ends_with(&tail)) {
                hits.push(atom);
            }
        }
    }
    let certain = live == 1 && !open && known.len() == 1;
    tracing::debug!(path = %pu.path, live, open, certain, hits = hits.len(), "wildcard use resolved");
    StarOutcome { hits, certain }
}

/// True for a `<type path>.<method>` vocabulary name (`ureq::Agent.run`).
fn is_typed_name(name: &str) -> bool {
    name.contains('.') && !name.starts_with('.') && name.contains("::")
}

/// The `(callee text, certain)` pairs a typed call may name: an unprovable receiver is an
/// uncertain use of any typed method, a repository path follows its re-exports to the external
/// type it names.
fn typed_callees(
    cx: &Cx<'_>,
    rust_modules: &mut RustModules,
    path: &str,
    call: &rstype::TypedCall,
    typed_methods: &BTreeSet<&str>,
) -> Vec<(String, bool)> {
    match &call.ty {
        None if typed_methods.contains(call.method.as_str()) => {
            vec![(format!("<unresolved receiver>.{}", call.method), false)]
        }
        None => Vec::new(),
        Some(ty)
            if ty.starts_with("crate::")
                || ty.starts_with("self::")
                || ty.starts_with("super::") =>
        {
            rust_modules
                .origins(cx, path, ty)
                .into_iter()
                .map(|o| (format!("{}.{}", o.path, call.method), !o.unproven))
                .collect()
        }
        Some(ty) => vec![(format!("{ty}.{}", call.method), true)],
    }
}

/// Uses found by typed-receiver resolution (ticket YCR4M6H): method calls whose receiver type
/// resolves (`rstype`) to a path a vocabulary names as `<type path>.<method>`, such as
/// `ureq::Agent.run`. A Must use, added unless an earlier pass recorded the same atom on the same
/// line of the same unit.
fn scan_typed_receivers(cx: &Cx<'_>, uses: &mut Uses) {
    let mut seen = seen_uses(uses);
    let vocab = vocabularies("rust", cx.packs);
    if !vocab
        .iter()
        .any(|(_, names)| names.iter().any(|n| is_typed_name(n)))
    {
        return;
    }
    let typed_methods: BTreeSet<&str> = vocab
        .iter()
        .flat_map(|(_, names)| names.iter())
        .filter(|n| is_typed_name(n))
        .filter_map(|n| n.rsplit_once('.').map(|(_, m)| m))
        .collect();
    let mut rust_modules = RustModules::default();
    let mut added = 0usize;
    for path in scan_files(cx) {
        let Some(code) = cx.code.file(path) else {
            continue;
        };
        if code.language != "rust" {
            continue;
        }
        let Some(src) = code.source() else { continue };
        // frob:ticket 01M9ZQW91T39JSKHS5FWZ3F4Z1
        // cheap prefilter: the file must name some typed vocabulary method. It never keys on a type
        // name, which a comment word or an inferred type would turn on or off (B14).
        if !typed_methods.iter().any(|m| {
            src.contains(&format!(".{m}"))
                || src.contains(&format!("::{m}"))
                || (*m == "write_fmt" && (src.contains("write!") || src.contains("writeln!")))
        }) {
            continue;
        }
        let Some(symbols) = code.symbols() else {
            continue;
        };
        let file_unit = gob_symbols::Symref::file(path).to_string();
        for call in rstype::typed_calls(&src) {
            let callees = typed_callees(cx, &mut rust_modules, path, &call, &typed_methods);
            for (callee, certain) in callees {
                let hits: Vec<&str> = if certain || call.ty.is_some() {
                    vocab
                        .iter()
                        .filter(|(_, names)| names.contains(callee.as_str()))
                        .map(|(a, _)| *a)
                        .collect()
                } else {
                    vocab
                        .iter()
                        .filter(|(_, names)| {
                            names.iter().any(|n| {
                                is_typed_name(n)
                                    && n.rsplit_once('.').is_some_and(|(_, m)| m == call.method)
                            })
                        })
                        .map(|(a, _)| *a)
                        .collect()
                };
                if hits.is_empty() {
                    continue;
                }
                let (unit, qual) = unit_at(cx, symbols, &file_unit, call.offset);
                let Some(owner) = owner_of_use(cx, &unit, path) else {
                    tracing::debug!(file = path, unit = %unit, "typed use has no ownership unit");
                    continue;
                };
                for atom in hits {
                    if !seen.insert((unit.clone(), Some(call.line), atom.to_owned(), certain)) {
                        continue;
                    }
                    tracing::debug!(file = path, line = call.line, atom, %callee, certain, "typed-receiver capability use");
                    added += 1;
                    route(
                        uses,
                        &owner,
                        Use {
                            atom: atom.to_owned(),
                            file: path.to_owned(),
                            unit: unit.clone(),
                            qual: qual.clone(),
                            line: Some(call.line),
                            offset: Some(call.offset),
                            callee: callee.clone(),
                            certain,
                            arg: None,
                            origin: None,
                            delete: is_file_removal(atom, &callee),
                        },
                    );
                }
            }
        }
    }
    tracing::info!(added, "typed-receiver capability uses added");
}

/// Uses found by Python receiver typing (ticket 01M6422ZRSX74XT6RD0BG4T2RC): a socket method
/// called on a receiver built by a socket constructor is a Must use, however the constructor was
/// imported or the receiver copied. A receiver of unproven origin in a file that reaches the
/// `socket` module is a May use (never passed silently); one built by another constructor, or in a
/// file that never reaches `socket`, is not a socket call. Archive `extract` and `extractall` are
/// typed the same way by `tarfile.open` / `zipfile.ZipFile` receivers (ticket
/// 01M6422ZVVSTEKVMY0PR269X33). A DB-API `execute` is refined by its SQL (`db::refine_python`),
/// one use per operation and table; two calls on one line are two uses.
// frob:ticket 01MA0FFQ79GJC9FJAJ70WDE5MW
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn scan_python_receivers(cx: &Cx<'_>, uses: &mut Uses) {
    let mut seen = seen_uses(uses);
    let mut added = 0usize;
    for path in scan_files(cx) {
        let Some(code) = cx.code.file(path) else {
            continue;
        };
        if code.language != "python" {
            continue;
        }
        let Some(src) = code.source() else { continue };
        let families: Vec<&gob_ir::core_pack::ReceiverFamily> =
            gob_ir::core_pack::receiver_families("python")
                .filter(|f| f.methods.iter().any(|(_, m)| src.contains(m)))
                .collect();
        if families.is_empty() {
            continue;
        }
        let Some(symbols) = code.symbols() else {
            continue;
        };
        let found = gob_symbols::python_receiver_calls(&src);
        let file_unit = gob_symbols::Symref::file(path).to_string();
        // the file's call arguments, parsed once on the first database call
        let mut db_calls: Option<Vec<gob_symbols::CallArgs>> = None;
        for family in families {
            let reaches = found.reaches(family.module);
            for call in &found.calls {
                let certain = match call.ty.as_deref() {
                    Some(t) if family.ctors.contains(&t) => true,
                    None if reaches => false,
                    Some(_) | None => continue,
                };
                let (unit, qual) = unit_at(cx, symbols, &file_unit, call.offset);
                let Some(owner) = owner_of_use(cx, &unit, path) else {
                    tracing::debug!(file = path, unit = %unit, "receiver use has no ownership unit");
                    continue;
                };
                for (atom, _) in family.methods.iter().filter(|(_, m)| *m == call.method) {
                    let base = Use {
                        atom: (*atom).to_owned(),
                        file: path.to_owned(),
                        unit: unit.clone(),
                        qual: qual.clone(),
                        line: Some(call.line),
                        offset: Some(call.offset),
                        callee: format!("{}.{}", call.recv, call.method),
                        certain,
                        arg: None,
                        origin: None,
                        delete: false,
                    };
                    if !seen.insert(db::seen_key(&base)) {
                        continue;
                    }
                    for u in db::refine_python(&mut db_calls, &src, family.module, base) {
                        tracing::debug!(file = path, line = call.line, atom = %u.atom, recv = %call.recv, certain, "python receiver capability use");
                        added += 1;
                        route(uses, &owner, u);
                    }
                }
            }
        }
    }
    tracing::info!(added, "python receiver capability uses added");
}

/// Drops an edge-guess May use (no byte offset) when a certain resolved use of the same method sits
/// on the same line of the same unit: the resolved call is the truth for that site, so the guess only
/// duplicates it (ticket 01M6607PD368825RS2ZYKS9CCX).
// frob:ticket 01M6607PD368825RS2ZYKS9CCX
fn drop_shadowed_guesses(uses: &mut Uses) {
    let tail = |callee: &str| last_segment(callee).to_owned();
    let resolved: BTreeSet<(String, Option<u32>, String)> = uses
        .lo
        .values()
        .flatten()
        .filter(|u| u.certain && u.offset.is_some())
        .map(|u| (u.unit.clone(), u.line, tail(&u.callee)))
        .collect();
    if resolved.is_empty() {
        return;
    }
    let mut dropped = 0usize;
    for list in uses.hi.values_mut() {
        list.retain(|u| {
            let shadowed = u.offset.is_none()
                && !u.certain
                && resolved.contains(&(u.unit.clone(), u.line, tail(&u.callee)));
            dropped += usize::from(shadowed);
            !shadowed
        });
    }
    tracing::debug!(
        dropped,
        "edge-guess uses duplicating a resolved call dropped"
    );
}

/// Whether the callee's root name is a parameter or literal local at `line` (python).
// frob:ticket 01M9NGEGJNYGC5K5WEP65CWY7V
fn shadowed_root(
    cache: &mut BTreeMap<String, gob_symbols::PythonShadows>,
    path: &str,
    code: &CodeFile,
    callee: &str,
    line: Option<u32>,
) -> bool {
    let Some(line) = line else { return false };
    let root = callee.split('.').next().unwrap_or(callee);
    cache
        .entry(path.to_owned())
        .or_insert_with(|| {
            code.source()
                .map(|src| gob_symbols::python_shadows(&src))
                .unwrap_or_default()
        })
        .shadows(root, line)
}

// frob:ticket 01M9P03RKTZKHYT2QVJYWWDBHP
fn spelled_is_no_proof(
    language: &str,
    callee: &str,
    mut hits: Vec<Hit>,
    is_path: &mut impl FnMut(&str) -> bool,
) -> Vec<Hit> {
    if language == "python" && callee.rsplit_once('.').is_some_and(|(r, _)| !is_path(r)) {
        hits.retain(|h| !h.certain);
    }
    hits
}

// frob:ticket 01M98BEV7QARMMTN7GAFBV51ZG
// frob:ticket 01M9NGEGJNYGC5K5WEP65CWY7V
// frob:ticket 01M9P03RKTZKHYT2QVJYWWDBHP
// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
#[allow(clippy::too_many_lines)]
// frob:ticket 01MA2E24R5Y2B8N67XWZQT8J62
// frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn observe_calls(cx: &Cx<'_>) -> Uses {
    let edges: Vec<_> = cx
        .graph
        .edges_with_status()
        .iter()
        .filter(|e| is_open_call(e))
        .collect();
    let mut sources: BTreeMap<String, Option<String>> = BTreeMap::new();
    let mut expanded: BTreeMap<String, Expanded> = BTreeMap::new();
    let mut uses = Uses::default();
    let mut vocabs: BTreeMap<String, Vec<(&str, BTreeSet<&str>)>> = BTreeMap::new();
    // A name-only call carries one edge per same-named method: judge the site once.
    let mut judged: BTreeSet<(String, Option<u32>, String)> = BTreeSet::new();
    let mut py_shadows: BTreeMap<String, gob_symbols::PythonShadows> = BTreeMap::new();
    let calls_started = std::time::Instant::now();
    for e in &edges {
        let Some(text) = &e.text else { continue };
        let path = e.from.path();
        if e.to.is_some() && !judged.insert((e.from.to_string(), e.line, text.clone())) {
            continue;
        }
        // Code no selector reaches has no units: its calls sit in the file unit.
        let from = if cx.owners.units.contains_key(&e.from.to_string()) {
            e.from.to_string()
        } else {
            gob_symbols::Symref::file(path).to_string()
        };
        let Some(owner) = owner_of_use(cx, &from, path) else {
            continue;
        };
        let callee = callee_of(text);
        let Some(code) = cx.code.file(path) else {
            continue;
        };
        if resolved_only(&code.language) {
            continue;
        }
        // A cut-off callee text cannot be split; fall back to the spelled method name.
        let spelled;
        let callee = if callee.ends_with("...") {
            spelled = format!("?.{}", e.name.as_deref().unwrap_or(""));
            spelled.as_str()
        } else {
            callee
        };
        let reaches_pathlib = code.language == "python"
            && sources
                .entry(path.to_owned())
                .or_insert_with(|| code.source())
                .as_deref()
                .is_some_and(|src| src.contains("pathlib"));
        let mut is_path = |recv: &str| {
            code.language == "python"
                && sources
                    .entry(path.to_owned())
                    .or_insert_with(|| code.source())
                    .as_deref()
                    .is_some_and(|src| pytype::is_path_expr(src, recv, 0, &mut pytype::Memo::new()))
        };
        let vocab = vocabs
            .entry(code.language.clone())
            .or_insert_with(|| vocabularies(&code.language, cx.packs));
        let hits = atoms_of(vocab, &code.language, callee, &mut is_path, reaches_pathlib);
        let hits = spelled_is_no_proof(&code.language, callee, hits, &mut is_path);
        // a parameter or literal local named like the callee's root is not the module (01M9NGEGJNYGC5K5WEP65CWY7V)
        if !hits.is_empty()
            && code.language == "python"
            && vocab
                .iter()
                .any(|(_, names)| names_callee(&code.language, names, callee))
            && shadowed_root(&mut py_shadows, path, code, callee, e.line)
        {
            tracing::debug!(callee, "callee root is shadowed by a local: no use");
            continue;
        }
        // frob:ticket 01M9P03RKTZKHYT2QVJYWWDBHP
        // A spelled Python `os.system` is no proof: its head may be a loop, `except`, comprehension,
        // `case` or `with` binding, so the import-resolving pass (`scan_resolved`) alone proves it.
        if !hits.is_empty() && builder_import(&mut expanded, code, e.line, callee) {
            tracing::debug!(callee, "import roots the call in a non-process crate");
            continue;
        }
        for Hit { atom, certain } in hits {
            let delete = is_file_removal(&atom, callee);
            let u = Use {
                atom,
                file: path.to_owned(),
                unit: from.clone(),
                qual: match e.from.target() {
                    Target::Symbol(segs) => segs.clone(),
                    _ => Vec::new(),
                },
                line: e.line,
                offset: None,
                callee: callee.to_owned(),
                certain,
                arg: None,
                origin: None,
                delete,
            };
            route(&mut uses, &owner, u);
        }
    }
    tracing::info!(
        stage = "observe:calls",
        ms = u64::try_from(calls_started.elapsed().as_millis()).unwrap_or(u64::MAX),
        "bind stage"
    );
    uses
}

/// What the capability scans observe: the call edges first, then every refining pass over them.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn observe(cx: &Cx<'_>) -> Uses {
    let mut uses = observe_calls(cx);
    crate::timed("observe:resolved", || scan_resolved(cx, &mut uses));
    drop_shadowed_guesses(&mut uses);
    crate::timed("observe:function-values", || {
        silent::scan_function_values(cx, &mut uses);
    });
    crate::timed("observe:typed-receivers", || {
        scan_typed_receivers(cx, &mut uses);
    });
    crate::timed("observe:python-receivers", || {
        scan_python_receivers(cx, &mut uses);
    });
    crate::timed("observe:db", || db::scan_drivers(cx, &mut uses));
    crate::timed("observe:rust-eval", || rust_eval::scan(cx, &mut uses));
    crate::timed("observe:structural", || scan_structural(cx, &mut uses));
    crate::timed("observe:rust-unsafe", || scan_rust_unsafe(cx, &mut uses));
    crate::timed("observe:open-modes", || refine_open_modes(cx, &mut uses));
    crate::timed("observe:args", || attach_args(cx, &mut uses));
    crate::timed("observe:propagate", || propagate_cross_node(cx, &mut uses));
    crate::timed("observe:callback-bounds", || {
        silent::verify_bounds(cx, &mut uses);
    });
    tracing::info!(
        must_nodes = uses.lo.len(),
        may_nodes = uses.hi.len(),
        unowned = uses.unowned.len(),
        unseen = uses.unseen.len(),
        "capability uses observed"
    );
    uses
}

/// A resolved call edge, indexed by the file of its caller.
struct CallHop {
    /// Qualname segments of the calling symbol (empty for module-level code).
    from: Vec<String>,
    /// The unit symref text the call sits in (`observe` rules).
    unit: String,
    line: Option<u32>,
    text: String,
    /// The callee file and qualname segments.
    to: (String, Vec<String>),
    /// True when the edge is proven (`Must` and symbolic), not a May edge or a name guess.
    proven: bool,
}

/// The uses of every set, once each, with the owner each was routed to dropped.
fn direct_uses(uses: &Uses) -> Vec<Use> {
    let mut seen = BTreeSet::new();
    let mut all = Vec::new();
    let sets = uses.lo.values().chain(uses.hi.values());
    for u in sets.flatten().chain(&uses.unowned).chain(&uses.unseen) {
        let key = (
            u.file.clone(),
            u.unit.clone(),
            u.line,
            u.atom.clone(),
            u.callee.clone(),
            u.certain,
        );
        if seen.insert(key) {
            all.push(u.clone());
        }
    }
    all
}

// frob:ticket 01M98T8ZAAZYR5GGH273JZ09X8
/// True when `path` is test code by the shared rule (`gob_symbols::is_test_path`), lies under a `benches` or
/// `examples` directory, or is a `build.rs`.
pub(crate) fn is_test_source(path: &str) -> bool {
    gob_symbols::is_test_path(path)
        || path
            .split('/')
            .rev()
            .skip(1)
            .any(|d| matches!(d, "benches" | "examples"))
        || path.rsplit('/').next() == Some("build.rs")
}

/// The resolved call edges of the graph with a symbol callee, by calling file.
fn call_hops(cx: &Cx<'_>) -> BTreeMap<String, Vec<CallHop>> {
    let mut by_file: BTreeMap<String, Vec<CallHop>> = BTreeMap::new();
    // A reference to a function used as a value (`let f = write_any;`, `map(write_any)`) may be
    // invoked anywhere the value flows, so it is a May hop unless the same site is also a call.
    let called: BTreeSet<(String, Option<u32>, String)> = cx
        .graph
        .edges_with_status()
        .iter()
        .filter(|e| e.kind == EdgeKind::Calls)
        .filter_map(|e| Some((e.from.to_string(), e.line, e.to.as_ref()?.to_string())))
        .collect();
    for e in cx.graph.edges_with_status() {
        let (Some(to), true) = (
            &e.to,
            matches!(e.kind, EdgeKind::Calls | EdgeKind::References),
        ) else {
            continue;
        };
        let by_value = e.kind == EdgeKind::References;
        if by_value && called.contains(&(e.from.to_string(), e.line, to.to_string())) {
            continue;
        }
        let Target::Symbol(to_segs) = to.target() else {
            continue;
        };
        let path = e.from.path();
        // A guess by name made from test code says nothing about what the shipped node calls.
        if e.basis == gob_symbols::EdgeBasis::NameOnly && is_test_source(path) {
            continue;
        }
        let unit = if cx.owners.units.contains_key(&e.from.to_string()) {
            e.from.to_string()
        } else {
            gob_symbols::Symref::file(path).to_string()
        };
        by_file.entry(path.to_owned()).or_default().push(CallHop {
            from: match e.from.target() {
                Target::Symbol(segs) => segs.clone(),
                _ => Vec::new(),
            },
            unit,
            line: e.line,
            text: e
                .text
                .clone()
                .or_else(|| e.name.clone())
                .unwrap_or_default(),
            to: (to.path().to_owned(), to_segs.clone()),
            proven: !by_value
                && e.status == gob_ir::Status::Must
                && e.basis == gob_symbols::EdgeBasis::Symbolic,
        });
    }
    by_file
}

// frob:ticket 01M9P03Q75Z8W7CCAYVTHZQM5A
/// Carry the capability uses of functions owned by another node to the nodes that call them.
///
/// For each resolved call edge whose callee unit has a different owner than the calling unit, a
/// traversal from the callee over every resolved call edge (visited set, so cycles end) collects
/// the uses of the callee and of what it reaches; those not already owned by the caller's owner
/// become uses of the caller's unit at the call line. Certainty is the conjunction of every hop.
fn propagate_cross_node(cx: &Cx<'_>, uses: &mut Uses) {
    let direct = direct_uses(uses);
    if direct.is_empty() {
        return;
    }
    let dynamic_hops = std::mem::take(&mut uses.dynamic_hops);
    let mut by_file: BTreeMap<&str, Vec<(usize, &Use)>> = BTreeMap::new();
    for (i, u) in direct.iter().enumerate() {
        by_file.entry(u.file.as_str()).or_default().push((i, u));
    }
    let mut hops = call_hops(cx);
    for (file, hop) in dynamic_hops {
        hops.entry(file).or_default().push(hop);
    }
    // Every per-use fact the carry loop compares is interned to an integer once, so the loop
    // over (edges x reached uses) does no string work for a use it drops or has already carried.
    let mut strings = Interner::default();
    let mut owners = OwnerTable::default();
    let unit_owners: Vec<Option<usize>> = direct
        .iter()
        .map(|u| owner_of_use(cx, &u.unit, &u.file).map(|o| owners.index(o)))
        .collect();
    let atom_ids: Vec<u32> = direct.iter().map(|u| strings.id(&u.atom)).collect();
    let site_ids: Vec<u32> = direct.iter().map(|u| strings.id(&u.site())).collect();
    let mut pairs = 0usize;
    let mut walk = Walk::default();
    let mut carried: Vec<(usize, Use)> = Vec::new();
    let mut seen_carried: HashSet<CarryKey> = HashSet::new();
    for (file, edges) in &hops {
        for edge in edges {
            let (callee_file, callee_segs) = &edge.to;
            let Some(caller) = owner_of_use(cx, &edge.unit, file) else {
                continue;
            };
            let callee_unit = callee_unit_text(cx, callee_file, callee_segs);
            let Some(callee_owner) = owner_of_use(cx, &callee_unit, callee_file) else {
                continue;
            };
            if callee_owner == caller {
                continue;
            }
            // The traversal from a callee depends only on (callee, proven), never on the caller,
            // so it is computed once and shared by every edge into that callee.
            let reached = walk.closure(&edge.to, edge.proven, &mut |target| {
                expand_target(cx, &by_file, &hops, target)
            });
            let caller_id = owners.index(caller);
            pairs += reached.len();
            let unit_id = strings.id(&edge.unit);
            let text_id = strings.id(&edge.text);
            for &(idx, certain) in reached.iter() {
                if unit_owners[idx] == Some(caller_id) {
                    continue;
                }
                let u = &direct[idx];
                let certain = u.certain && certain;
                let key = (
                    unit_id,
                    edge.line,
                    atom_ids[idx],
                    text_id,
                    site_ids[idx],
                    certain,
                );
                if !seen_carried.insert(key) {
                    continue;
                }
                let mut moved = u.clone();
                moved.callee = format!("{} -> {}", edge.text, u.site());
                moved.origin = Some(
                    u.origin
                        .clone()
                        .unwrap_or_else(|| (u.file.clone(), u.qual.clone())),
                );
                moved.file.clone_from(file);
                moved.unit.clone_from(&edge.unit);
                moved.qual.clone_from(&edge.from);
                moved.line = edge.line;
                moved.certain = certain;
                carried.push((caller_id, moved));
            }
        }
    }
    tracing::debug!(
        pairs,
        closures = walk.closures_computed,
        expansions = walk.expansions_computed,
        "cross-node call traversals computed"
    );
    tracing::info!(
        carried = carried.len(),
        "capability uses carried across calls into other nodes"
    );
    for (owner, u) in carried {
        route(uses, owners.get(owner), u);
    }
}

/// The dedupe key of a carried use: (caller unit, line, atom, edge text, site, certainty), interned.
type CarryKey = (u32, Option<u32>, u32, u32, u32, bool);

/// Maps each distinct string to a small integer id.
#[derive(Default)]
struct Interner(HashMap<String, u32>);

impl Interner {
    /// The id of `s`, assigning the next free one on first sight.
    fn id(&mut self, s: &str) -> u32 {
        if let Some(&i) = self.0.get(s) {
            return i;
        }
        let i = u32::try_from(self.0.len()).unwrap_or(u32::MAX);
        self.0.insert(s.to_owned(), i);
        i
    }
}

/// The distinct owners met while carrying uses, each with a small stable index.
#[derive(Default)]
struct OwnerTable {
    list: Vec<Owner>,
    ids: HashMap<String, usize>,
}

impl OwnerTable {
    /// The index of `owner`, appending it on first sight (one hash lookup, however many owners).
    fn index(&mut self, owner: Owner) -> usize {
        let key = owner_key(&owner);
        if let Some(&i) = self.ids.get(&key) {
            return i;
        }
        self.list.push(owner);
        let i = self.list.len() - 1;
        self.ids.insert(key, i);
        i
    }

    /// The owner at index `i`, as returned by [`OwnerTable::index`].
    fn get(&self, i: usize) -> &Owner {
        &self.list[i]
    }
}

/// A string that is equal for two owners exactly when the owners are equal.
fn owner_key(owner: &Owner) -> String {
    let names = |ns: &BTreeSet<gob_walk::EntityName>| {
        ns.iter()
            .map(gob_walk::EntityName::as_str)
            .collect::<Vec<_>>()
            .join("\x1f")
    };
    match owner {
        Owner::Must(n) => format!("M\x1f{}", n.as_str()),
        Owner::May(ns) => format!("m\x1f{}", names(ns)),
        Owner::Unknown(ns) => format!("u\x1f{}", names(ns)),
        Owner::Foreign => "f".to_owned(),
    }
}

/// A call-graph target: the callee file and qualname segments.
type CallTarget = (String, Vec<String>);

/// What one target contributes to a traversal, independent of who called it.
#[derive(Default)]
struct Expansion {
    /// Indices (into the direct uses) of the uses sitting under the target and let through.
    uses: Vec<usize>,
    /// The call edges leaving the target (empty at a provider boundary) with their proven flag.
    nexts: Vec<(CallTarget, bool)>,
}

/// An [`Expansion`] with its edge targets interned to ids, so a traversal never compares strings.
struct Interned {
    uses: Vec<usize>,
    nexts: Vec<(u32, bool)>,
}

/// Reached (use index, certain) pairs of one closure, shared between callers.
type Closure = std::rc::Rc<Vec<(usize, bool)>>;

/// Memoized cross-node traversals: expansions per target and closures per `(target, proven)`.
#[derive(Default)]
struct Walk {
    /// Target -> id, in first-seen order.
    ids: HashMap<CallTarget, u32>,
    /// The expansion of each target id, once computed.
    expansions: Vec<Option<std::rc::Rc<Interned>>>,
    /// The target of each id (to expand it on first reach).
    targets: Vec<CallTarget>,
    closures: HashMap<(u32, bool), Closure>,
    /// How many traversals ran (the work the memo exists to bound).
    closures_computed: usize,
    /// How many targets were expanded.
    expansions_computed: usize,
}

impl Walk {
    /// The id of `target`, assigning the next free one on first sight.
    fn id(&mut self, target: &CallTarget) -> u32 {
        if let Some(&i) = self.ids.get(target) {
            return i;
        }
        let i = u32::try_from(self.targets.len()).unwrap_or(u32::MAX);
        self.ids.insert(target.clone(), i);
        self.targets.push(target.clone());
        self.expansions.push(None);
        i
    }

    /// The `(use index, certainty)` pairs reached from `start` over the call edges, in walk order.
    fn closure(
        &mut self,
        start: &CallTarget,
        proven: bool,
        expand: &mut dyn FnMut(&CallTarget) -> Expansion,
    ) -> std::rc::Rc<Vec<(usize, bool)>> {
        let start = self.id(start);
        let key = (start, proven);
        if let Some(hit) = self.closures.get(&key) {
            return hit.clone();
        }
        self.closures_computed += 1;
        // target -> best certainty seen; an upgrade re-queues, so the walk is monotone.
        let mut visited: HashMap<u32, bool> = HashMap::new();
        let mut queue = vec![(start, proven)];
        let mut reached = Vec::new();
        while let Some((target, certain)) = queue.pop() {
            match visited.get(&target) {
                Some(&prev) if prev || !certain => continue,
                _ => {
                    visited.insert(target, certain);
                }
            }
            let exp = if let Some(e) = &self.expansions[target as usize] {
                e.clone()
            } else {
                self.expansions_computed += 1;
                let raw = expand(&self.targets[target as usize]);
                let nexts = raw.nexts.iter().map(|(t, p)| (self.id(t), *p)).collect();
                let e = std::rc::Rc::new(Interned {
                    uses: raw.uses,
                    nexts,
                });
                self.expansions[target as usize] = Some(e.clone());
                e
            };
            reached.extend(exp.uses.iter().map(|&i| (i, certain)));
            for &(next, next_proven) in &exp.nexts {
                queue.push((next, certain && next_proven));
            }
        }
        let reached = std::rc::Rc::new(reached);
        self.closures.insert(key, reached.clone());
        reached
    }
}

/// Expand one target: the direct uses under it that its provider boundary lets through, and the
/// call edges leaving it.
fn expand_target(
    cx: &Cx<'_>,
    by_file: &BTreeMap<&str, Vec<(usize, &Use)>>,
    hops: &BTreeMap<String, Vec<CallHop>>,
    target: &CallTarget,
) -> Expansion {
    let (tfile, tsegs) = target;
    let boundary = boundary_atoms(cx, tfile, tsegs);
    if let Some(atoms) = &boundary {
        tracing::debug!(file = %tfile, symbol = %tsegs.join("."), ?atoms, "provider boundary stops the walk");
    }
    let uses = by_file
        .get(tfile.as_str())
        .into_iter()
        .flatten()
        .filter(|(_, u)| u.qual.starts_with(tsegs))
        .filter(|(_, u)| {
            boundary
                .as_ref()
                .is_none_or(|atoms| atoms.iter().any(|a| provided_covers(a, &u.atom)))
        })
        .map(|&(i, _)| i)
        .collect();
    let nexts = if boundary.is_some() {
        Vec::new()
    } else {
        by_file_hops(hops, tfile, tsegs)
            .map(|h| (h.to.clone(), h.proven))
            .collect()
    };
    Expansion { uses, nexts }
}

/// True when `atom` is the provided atom `provided` or one of its children (`fs` provides `fs.write`).
fn provided_covers(provided: &str, atom: &str) -> bool {
    let granted = gob_ir::registry::canonical(provided).unwrap_or(provided);
    granted == atom
        || atom
            .strip_prefix(granted)
            .is_some_and(|rest| rest.starts_with('.'))
}

/// The atoms the node that owns `segs` in `file` provides there (`provides C via S` with S
/// selecting the symbol), or `None` when the symbol is not a declared boundary.
fn boundary_atoms<'m>(cx: &'m Cx<'_>, file: &str, segs: &[String]) -> Option<Vec<&'m str>> {
    let unit = callee_unit_text(cx, file, segs);
    let Some(Owner::Must(node)) = owner_of_use(cx, &unit, file) else {
        return None;
    };
    node_atoms(cx, node.as_str(), file, segs)
}

/// The atoms `node` provides via a selector covering `segs` in `file`, `None` when there are none.
fn node_atoms<'m>(cx: &'m Cx<'_>, node: &str, file: &str, segs: &[String]) -> Option<Vec<&'m str>> {
    let atoms: Vec<&str> = cx
        .model
        .entities
        .values()
        .filter(|e| e.anchor == node)
        .flat_map(|e| &e.providers)
        .filter(|p| selects_unit_or_enclosing(&p.via, file, segs))
        .map(|p| p.atom.as_str())
        .collect();
    (!atoms.is_empty()).then_some(atoms)
}

/// The hops whose calling symbol is `segs` or nested inside it, in `file`.
fn by_file_hops<'a>(
    hops: &'a BTreeMap<String, Vec<CallHop>>,
    file: &str,
    segs: &[String],
) -> impl Iterator<Item = &'a CallHop> {
    let segs = segs.to_vec();
    hops.get(file)
        .into_iter()
        .flatten()
        .filter(move |h| h.from.starts_with(&segs))
}

/// The unit symref text of the symbol `segs` in `file`: the nearest enclosing unit, else the file.
fn callee_unit_text(cx: &Cx<'_>, file: &str, segs: &[String]) -> String {
    for n in (1..=segs.len()).rev() {
        let r = gob_symbols::Symref::symbol(file, segs[..n].to_vec()).to_string();
        if cx.owners.units.contains_key(&r) {
            return r;
        }
    }
    gob_symbols::Symref::file(file).to_string()
}

/// True when the effect of `u` is written inside `sel`: the callee side of a carried use (the code
/// that does the effect), else the unit the use sits in. A use whose path passes through `sel` but
/// whose effect is written outside it is not selected (unknown fails closed).
// frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH
fn carved_by(sel: &gob_walk::Selector, u: &Use) -> bool {
    match &u.origin {
        Some((file, qual)) => selects_unit_or_enclosing(sel, file, qual),
        None => selects_use(sel, u),
    }
}

/// True when `sel` covers the unit a use sits in, or an enclosing symbol of it.
fn selects_use(sel: &gob_walk::Selector, u: &Use) -> bool {
    selects_unit_or_enclosing(sel, &u.file, &u.qual)
}

/// The first token of a shell string, or `None` when it holds a shell metacharacter and so may run
/// something else.
fn shell_program(cmd: &str) -> Option<String> {
    if cmd.contains([';', '|', '&', '$', '`', '<', '>', '(', ')', '\n']) {
        return None;
    }
    cmd.split_whitespace().next().map(str::to_owned)
}

/// The host pattern text of an observed `(host, port)` pair, bracketing an IPv6 host.
fn host_port(host: &str, port: Option<&str>) -> String {
    let host = if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]")
    } else {
        host.to_owned()
    };
    match port {
        Some(p) => format!("{host}:{p}"),
        None => host,
    }
}

/// The leading text of a URL argument when it already fixes the whole host (the authority ends
/// inside it, at a `/`, `?` or `#`), so the unknown rest cannot change where the call goes.
// frob:ticket 01M9N1MDEV32K7DNK0ASHFKWNP
fn host_of_prefix(prefix: &str) -> Option<String> {
    let rest = prefix.split_once("://").map_or(prefix, |(_, r)| r);
    let end = rest.find(['/', '?', '#'])?;
    (end > 0).then(|| prefix.to_owned())
}

/// A URL prefix whose host is not yet complete (`"https://evil.example" + path`), marked open-ended so
/// the host judgement can deny a literal start no granted host extends (fails closed otherwise).
// frob:ticket 01M9NKG5TNHV5VEX858FDKYKRP
fn open_host(prefix: &str) -> Option<String> {
    (!prefix.is_empty()).then(|| format!("{prefix}{}", grimble_model::args::OPEN_HOST_END))
}

/// The argument a call passes, as the string `judge` compares, for an atom of `kind`.
// frob:ticket 01M9N1MDEV32K7DNK0ASHFKWNP
fn observed_arg(
    kind: ArgKind,
    call: &gob_symbols::CallArgs,
    dir: Option<CopyEnd>,
) -> Option<String> {
    use gob_symbols::ArgValue;
    let first = match dir {
        // `shutil.copy(src, dst)`: the read is of `src` and the write is of `dst`.
        Some(end) => {
            if call.splat {
                return None;
            }
            let (slot, kw) = match end {
                CopyEnd::Source => (0, "src"),
                CopyEnd::Dest => (1, "dst"),
            };
            call.kwargs
                .get(kw)
                .or_else(|| call.args.get(slot))?
                .as_ref()?
        }
        None => call.args.first()?.as_ref()?,
    };
    match (kind, first) {
        (ArgKind::Path | ArgKind::EnvName | ArgKind::Host, ArgValue::Str(s)) => Some(s.clone()),
        (ArgKind::Host, ArgValue::Prefix(p)) => host_of_prefix(p).or_else(|| open_host(p)),
        (ArgKind::Binary, ArgValue::Str(s)) => shell_program(s),
        (ArgKind::Binary, ArgValue::Seq(v)) => v.first().cloned().flatten(),
        (ArgKind::Host, ArgValue::Seq(v)) if v.len() == 2 => {
            let host = v[0].as_deref()?;
            Some(host_port(host, v[1].as_deref()))
        }
        _ => None,
    }
}

/// Which end of a copy a use is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CopyEnd {
    /// The file read from (`src`, the first argument).
    Source,
    /// The file written to (`dst`, the second argument).
    Dest,
}

/// Copy calls whose first argument is the source and second the destination
/// (ticket 01M5XNNHY7KZDKBZKK2MM08TTF); renames are not copies: both ends are `fs.write` (see `RENAME_CALLS`).
const COPY_CALLS: &[&str] = &[
    "shutil.copy",
    "shutil.copy2",
    "shutil.copyfile",
    "shutil.copytree",
    "fs::copy",
];

/// The end of a copy that the `atom` use of `callee` concerns, or `None` for any other call.
fn copy_end(atom: &str, callee: &str) -> Option<CopyEnd> {
    let tail = |n: &str| {
        callee == n || callee.ends_with(&format!(".{n}")) || callee.ends_with(&format!("::{n}"))
    };
    if tail("shutil.move") && atom == "fs.read" {
        // `shutil.move(src, dst)` reads `src` (a copy then delete across devices); `dst` is only written
        return Some(CopyEnd::Source);
    }
    if !COPY_CALLS.iter().any(|n| tail(n)) {
        return None;
    }
    match atom {
        "fs.read" => Some(CopyEnd::Source),
        "fs.write" => Some(CopyEnd::Dest),
        _ => None,
    }
}

/// Rename calls whose second argument is a destination written to (ticket 01M61Y356JN6KCHRD81WWJ56CZ);
/// the first argument (the removed source) is judged as for any `fs.write`.
const RENAME_CALLS: &[&str] = &["os.rename", "os.replace", "shutil.move", "fs::rename"];

/// True when the `atom` use of `callee` is a rename whose destination is a second path to judge.
fn is_rename_call(atom: &str, callee: &str) -> bool {
    if atom != "fs.write" {
        return false;
    }
    let tail = |n: &str| {
        callee == n || callee.ends_with(&format!(".{n}")) || callee.ends_with(&format!("::{n}"))
    };
    RENAME_CALLS.iter().any(|n| tail(n))
        || (matches!(last_segment(callee), "rename" | "replace")
            && (callee.starts_with("Path(")
                || callee.starts_with("pathlib.Path(")
                || callee.starts_with("Path.")))
}

/// The one folded value `observed_arg` gives over every candidate call, or `None` when they
/// disagree or do not fold.
fn folded_arg(
    kind: ArgKind,
    cands: &[gob_symbols::CallArgs],
    dir: Option<CopyEnd>,
) -> Option<String> {
    let vals: BTreeSet<Option<String>> = cands.iter().map(|c| observed_arg(kind, c, dir)).collect();
    if vals.len() == 1 {
        vals.into_iter().next().flatten()
    } else {
        None
    }
}

/// The folded destination of a `Path("a").rename("b")` receiver call on `line`: the only argument
/// of the one `method` call there; anything else is `None`.
fn receiver_dest_arg(
    calls: &BTreeMap<(u32, String), Vec<gob_symbols::CallArgs>>,
    line: u32,
    method: &str,
) -> Option<String> {
    let [outer] = calls.get(&(line, method.to_owned()))?.as_slice() else {
        return None;
    };
    if outer.splat || !outer.kwargs.is_empty() {
        return None;
    }
    match outer.args.as_slice() {
        [Some(gob_symbols::ArgValue::Str(s))] => Some(s.clone()),
        _ => None,
    }
}

/// True when the vocabulary entry reaches the call through a receiver, so the first call argument
/// is not the path, name or program the atom is about (`Path.read_text`, `.read_text`).
fn receiver_entry(callee: &str) -> bool {
    callee.starts_with("Path.")
        || callee.starts_with('.')
        || callee.starts_with("?.")
        || is_typed_name(callee)
}

/// Fill `Use::arg` for the uses an argument-scoped grant could judge: parse each file once and
/// match a use to the one call on its line with the same last callee segment. An ambiguous line
/// (two such calls with different arguments), a missing call or an unfoldable argument leaves
/// `None`. Does nothing when no grant carries arguments.
fn attach_args(cx: &Cx<'_>, uses: &mut Uses) {
    let scoped = cx
        .model
        .entities
        .values()
        .any(|e| e.grants.iter().any(|g| !g.args.is_empty()))
        || cx
            .model
            .entities
            .values()
            .any(|e| e.never.as_ref().is_some_and(|n| !n.args.is_empty()));
    if scoped {
        attach_scoped_args(cx, uses);
    }
}

/// The folded path of a `Path("a").method()` receiver call on `line`: the one `method` call whose
/// callee is exactly a flat `Path(..)` / `pathlib.Path(..)` constructor, and that constructor's only
/// argument. Anything else (chained steps, `/` joins, several calls) is `None`, never guessed.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn path_receiver_arg(
    calls: &BTreeMap<(u32, String), Vec<gob_symbols::CallArgs>>,
    line: u32,
    method: &str,
) -> Option<String> {
    let [outer] = calls.get(&(line, method.to_owned()))?.as_slice() else {
        return None;
    };
    let inner_text = path_ctor_text(&outer.callee, method)?;
    if inner_text.contains(['(', ')']) {
        return None;
    }
    let [ctor] = calls.get(&(line, "Path".to_owned()))?.as_slice() else {
        return None;
    };
    if ctor.offset != outer.offset || ctor.splat || !ctor.kwargs.is_empty() {
        return None;
    }
    match ctor.args.as_slice() {
        [Some(gob_symbols::ArgValue::Str(s))] => Some(s.clone()),
        _ => None,
    }
}

/// The constructor argument text of a `Path(..).method` / `pathlib.Path(..).method` callee.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn path_ctor_text<'a>(callee: &'a str, method: &str) -> Option<&'a str> {
    let tail = format!(").{method}");
    ["Path(", "pathlib.Path("]
        .iter()
        .find_map(|p| callee.strip_prefix(p))?
        .strip_suffix(tail.as_str())
}

/// The calls on `line` that start at byte `offset`: how a call spelled through an alias
/// (`rf("a")` for `fs.readFileSync`) is found when the resolved callee name matches no spelling.
// frob:ticket 01M9ME7MJ1T1AR5N6G0JW1MFBM
fn calls_at_offset(
    calls: &BTreeMap<(u32, String), Vec<gob_symbols::CallArgs>>,
    line: u32,
    offset: Option<usize>,
) -> Vec<gob_symbols::CallArgs> {
    let Some(offset) = offset else {
        return Vec::new();
    };
    calls
        .iter()
        .filter(|((l, _), _)| *l == line)
        .flat_map(|(_, v)| v.iter())
        .filter(|c| c.offset == offset)
        .cloned()
        .collect()
}

/// Parse each used file once and attach the folded argument of the one call matching each use.
/// A `db` use carries the table its SQL names already (`db::scan_drivers`), so it is left alone.
// frob:ticket 01M9ME7MJ1T1AR5N6G0JW1MFBM
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn attach_scoped_args(cx: &Cx<'_>, uses: &mut Uses) {
    let mut parsed: BTreeMap<String, BTreeMap<(u32, String), Vec<gob_symbols::CallArgs>>> =
        BTreeMap::new();
    let (mut known, mut unknown) = (0usize, 0usize);
    for found in uses.lo.values_mut().chain(uses.hi.values_mut()) {
        let mut dests: Vec<Use> = Vec::new();
        for u in found.iter_mut() {
            let Some(kind) = use_arg_kind(cx.packs, &u.atom) else {
                continue;
            };
            if kind == ArgKind::Table {
                continue;
            }
            let Some(line) = u.line else { continue };
            let ctor_call = ["Path(", "pathlib.Path("]
                .iter()
                .any(|p| u.callee.starts_with(p));
            let receiver = kind != ArgKind::Host && (ctor_call || receiver_entry(&u.callee));
            if receiver && !(kind == ArgKind::Path && (ctor_call || u.callee.starts_with("Path.")))
            {
                unknown += 1;
                continue;
            }
            let Some(code) = cx.code.file(&u.file) else {
                continue;
            };
            let calls = parsed.entry(u.file.clone()).or_insert_with(|| {
                let mut m: BTreeMap<(u32, String), Vec<gob_symbols::CallArgs>> = BTreeMap::new();
                if let Some(src) = code.source() {
                    let subscripts = gob_symbols::subscript_args(&code.language, &src);
                    for c in gob_symbols::call_args(&code.language, &src)
                        .into_iter()
                        .chain(subscripts)
                    {
                        m.entry((c.line, last_segment(&c.callee).to_owned()))
                            .or_default()
                            .push(c);
                    }
                }
                m
            });
            if receiver {
                // `Path("a").read_text()`: the path is the constructor's argument (ticket 01M61Y35309KEQP2SPTQHP1AT8)
                u.arg = if code.language == "python" {
                    path_receiver_arg(calls, line, last_segment(&u.callee))
                } else {
                    None
                };
                tracing::debug!(file = %u.file, line, callee = %u.callee, folded = u.arg.is_some(), "receiver path argument");
                if code.language == "python" && is_rename_call(&u.atom, &u.callee) {
                    let dest = receiver_dest_arg(calls, line, last_segment(&u.callee));
                    tracing::debug!(file = %u.file, line, callee = %u.callee, folded = dest.is_some(), "rename destination argument");
                    dests.push(Use {
                        arg: dest,
                        ..u.clone()
                    });
                }
                if u.arg.is_some() {
                    known += 1;
                } else {
                    unknown += 1;
                }
                continue;
            }
            let spelled = calls.get(&(line, last_segment(&u.callee).to_owned()));
            let at_offset = spelled
                .is_none()
                .then(|| calls_at_offset(calls, line, u.offset));
            let Some(cands) = spelled.or(at_offset.as_ref().filter(|c| !c.is_empty())) else {
                unknown += 1;
                continue;
            };
            let dir = copy_end(&u.atom, &u.callee);
            u.arg = folded_arg(kind, cands, dir);
            if is_rename_call(&u.atom, &u.callee) {
                // `os.rename(src, dst)`: `dst` is written too, so it is judged as its own `fs.write` use
                let dest = folded_arg(kind, cands, Some(CopyEnd::Dest));
                tracing::debug!(file = %u.file, line, callee = %u.callee, folded = dest.is_some(), "rename destination argument");
                dests.push(Use {
                    arg: dest,
                    ..u.clone()
                });
            }
            if u.arg.is_some() {
                known += 1;
            } else {
                unknown += 1;
            }
        }
        found.extend(dests);
    }
    tracing::info!(known, unknown, "call arguments attached to uses");
}

/// What the mode argument of a Python `open` says.
#[derive(Debug, PartialEq, Eq)]
enum OpenMode {
    /// Read only (no mode, or a literal without `w`, `a`, `x` or `+`).
    Read,
    /// A literal mode that writes; `reads` when it also reads (`r+`, `w+`).
    Write { reads: bool },
    /// A mode that does not fold: it may write.
    Unknown,
}

/// Classify the mode of the `open` call `c`; a receiver form (`Path.open`) takes the mode first.
fn open_mode(c: &gob_symbols::CallArgs, receiver: bool) -> OpenMode {
    use gob_symbols::ArgValue;
    let slot = usize::from(!receiver);
    let given = match c.kwargs.get("mode") {
        Some(v) => Some(v),
        None => c.args.get(slot),
    };
    if c.splat {
        // `open(*a)` / `open(**kw)` can supply the mode from anywhere.
        return OpenMode::Unknown;
    }
    match given {
        None => OpenMode::Read,
        Some(Some(ArgValue::Str(m))) => {
            let plus = m.contains('+');
            if plus || m.contains(['w', 'a', 'x']) {
                OpenMode::Write {
                    reads: plus || m.contains('r'),
                }
            } else {
                OpenMode::Read
            }
        }
        Some(_) => OpenMode::Unknown,
    }
}

/// Classify the `flags` of the `os.open` call `c` (ticket 01M6607NN6SJGYE41YHRVV6B3H) from its source
/// text: literal `os.O_*` (or imported bare `O_*`) terms joined by `|` fold, as does a name the file
/// binds exactly once to such an expression; anything else (or a splat) is `Unknown`.
// frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
fn os_open_mode(src: &str, c: &gob_symbols::CallArgs) -> OpenMode {
    if c.splat {
        return OpenMode::Unknown;
    }
    let Some(args) = call_arg_texts(src, c.offset) else {
        return OpenMode::Unknown;
    };
    let flags = args
        .iter()
        .find_map(|a| a.strip_prefix("flags=").map(str::trim))
        .or_else(|| args.get(1).map(String::as_str).filter(|a| !a.contains('=')));
    let Some(flags) = flags else {
        return OpenMode::Unknown;
    };
    let Some((writes, write_only, rdwr)) = os_flag_terms(src, flags, 0) else {
        return OpenMode::Unknown;
    };
    if writes {
        OpenMode::Write {
            reads: rdwr || !write_only,
        }
    } else {
        OpenMode::Read
    }
}

/// `(writes, write_only, rdwr)` of the `|`-joined flag expression `flags`, or `None` when a term is
/// not modeled. A plain name folds through its single `name = expr` binding in the file, unless the
/// name is also a parameter somewhere (it could then be anything).
// frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
fn os_flag_terms(src: &str, flags: &str, depth: usize) -> Option<(bool, bool, bool)> {
    let (mut writes, mut write_only, mut rdwr) = (false, false, false);
    for term in flags.split('|').map(str::trim) {
        let flag = term.strip_prefix("os.").unwrap_or(term);
        match flag {
            "O_WRONLY" => (writes, write_only) = (true, true),
            "O_RDWR" => (writes, rdwr) = (true, true),
            "O_APPEND" | "O_CREAT" | "O_TRUNC" | "O_EXCL" => writes = true,
            "O_RDONLY" | "O_CLOEXEC" | "O_NONBLOCK" | "O_NOFOLLOW" | "O_DIRECTORY" | "O_NOCTTY"
            | "O_BINARY" | "O_NOINHERIT" => {}
            name if depth < 3
                && term == name
                && !name.is_empty()
                && name.chars().all(|ch| ch.is_alphanumeric() || ch == '_') =>
            {
                let rhs = single_binding(src, name)?;
                let (w, wo, rw) = os_flag_terms(src, &rhs, depth + 1)?;
                writes |= w;
                write_only |= wo;
                rdwr |= rw;
            }
            _ => {
                tracing::debug!(term, "os.open flag term not modeled");
                return None;
            }
        }
    }
    Some((writes, write_only, rdwr))
}

/// The right-hand side of the only `name = rhs` statement of `src`, or `None` when the name is bound
/// any other way (a second assignment, a parameter, a loop target, an import, a `global`).
// frob:ticket 01MAF11TJ23XH5YWDQCJ5VGHZ0
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn single_binding(src: &str, name: &str) -> Option<String> {
    let mut found = None;
    for line in src.lines() {
        let t = line.trim_start();
        if !mentions_word(t, name) {
            continue;
        }
        if let Some(rest) = t.strip_prefix(name)
            && let Some(rhs) = rest.trim_start().strip_prefix('=')
            && !rhs.starts_with('=')
        {
            if found.is_some() {
                return None;
            }
            found = Some(rhs.trim().to_owned());
            continue;
        }
        // any other line that mentions the name as a binder is not provable
        if binds_otherwise(t, name) {
            return None;
        }
    }
    found
}

/// Whether `line` mentions `name` as a whole identifier.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn mentions_word(line: &str, name: &str) -> bool {
    line.match_indices(name).any(|(i, _)| {
        let before = line[..i].chars().next_back();
        let after = line[i + name.len()..].chars().next();
        !before.is_some_and(|c| c.is_alphanumeric() || c == '_')
            && !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

/// Whether the trimmed line `t`, which is not a plain `name = rhs`, binds `name` some other way.
// frob:ticket 01MB6QPNQCB265H9027PGYZY9Y
fn binds_otherwise(t: &str, name: &str) -> bool {
    t.starts_with("def ")
        || t.starts_with("async def ")
        || t.starts_with("for ")
        || t.starts_with("import ")
        || t.starts_with("from ")
        || t.starts_with("global ")
        || t.starts_with("nonlocal ")
        || t.starts_with("with ")
        || t.contains(" as ")
        || t.contains(":=")
        || t.contains("lambda")
        || t.starts_with(name)
            && t[name.len()..]
                .trim_start()
                .starts_with(['+', '-', '|', '&', ',', ':'])
}

/// The calls of `code` keyed by line, in source order; empty when the source is unreadable.
// frob:ticket 01M6607PNADTX05EN95DD646KD
fn calls_by_line(code: &CodeFile) -> BTreeMap<(u32, String), Vec<gob_symbols::CallArgs>> {
    let mut m: BTreeMap<(u32, String), Vec<gob_symbols::CallArgs>> = BTreeMap::new();
    if let Some(src) = code.source() {
        for c in gob_symbols::call_args(&code.language, &src) {
            m.entry((c.line, String::new())).or_default().push(c);
        }
    }
    m
}

/// Whether the resolved TypeScript `callee` is a Node `fs` open that takes a flags argument.
// frob:ticket 01M6607PNADTX05EN95DD646KD
fn node_fs_open(callee: &str) -> bool {
    matches!(
        callee,
        "fs.open"
            | "fs.openSync"
            | "fs.promises.open"
            | "fs/promises.open"
            | "fs.promises.openSync"
            | "fs/promises.openSync"
    )
}

/// Whether the resolved C# `callee` is a stream open that a `FileMode` / `FileAccess` argument shapes.
// frob:ticket 01M6607PNADTX05EN95DD646KD
fn dotnet_open(callee: &str) -> bool {
    matches!(callee, "System.IO.File.Open" | "System.IO.FileStream")
}

/// Classify the `flags` argument (the second) of a Node `fs.open`: a literal flag string folds
/// (`r` reads, `w`, `a`, `x` and `+` write), an absent one is the default `r`, anything else
/// (a number, a constant, a callback in that slot) is `Unknown`.
// frob:ticket 01M6607PNADTX05EN95DD646KD
fn node_open_mode(c: &gob_symbols::CallArgs) -> OpenMode {
    use gob_symbols::ArgValue;
    if c.splat {
        return OpenMode::Unknown;
    }
    match c.args.get(1) {
        None => OpenMode::Read,
        Some(Some(ArgValue::Str(f))) => {
            let plus = f.contains('+');
            if plus || f.contains(['w', 'a', 'x']) {
                OpenMode::Write {
                    reads: plus || f.contains('r'),
                }
            } else {
                OpenMode::Read
            }
        }
        Some(_) => OpenMode::Unknown,
    }
}

/// Refine a TypeScript `fs.open` or C# `File.Open` / `FileStream` use by its flags; `None` when `u`
/// is neither, otherwise whether to keep it.
// frob:ticket 01M6607PNADTX05EN95DD646KD
fn refine_flag_open(
    code: &CodeFile,
    sources: &mut Sources,
    parsed: &mut BTreeMap<String, BTreeMap<(u32, String), Vec<gob_symbols::CallArgs>>>,
    u: &Use,
    added: &mut Vec<Use>,
) -> Option<bool> {
    let mode = if code.language == "typescript" && node_fs_open(&u.callee) {
        let calls = parsed
            .entry(u.file.clone())
            .or_insert_with(|| calls_by_line(code));
        match (u.line, u.offset) {
            (Some(line), Some(offset)) => calls
                .get(&(line, String::new()))
                .into_iter()
                .flatten()
                .find(|c| c.offset == offset)
                .map_or(OpenMode::Unknown, node_open_mode),
            _ => return Some(true),
        }
    } else if code.language == "csharp" && dotnet_open(&u.callee) {
        match (u.offset, sources.of(code)) {
            (Some(offset), Some(src)) => csopen::open_mode(src, offset),
            _ => OpenMode::Unknown,
        }
    } else {
        return None;
    };
    Some(apply_flag_mode(&mode, u, added))
}

/// Fold a proven open `mode` into the use `u` of an open that sits in both `fs.read` and `fs.write`
/// vocabularies; returns whether to keep `u`. A read-only open drops its write half, a write-only
/// open drops its read half and an unproven mode keeps the read and turns the write into a May use.
// frob:ticket 01M6607PNADTX05EN95DD646KD
fn apply_flag_mode(mode: &OpenMode, u: &Use, added: &mut Vec<Use>) -> bool {
    match (u.atom.as_str(), mode) {
        ("fs.read", OpenMode::Write { reads }) => *reads,
        ("fs.write", OpenMode::Read) => false,
        ("fs.write", OpenMode::Unknown) if u.certain => {
            added.push(Use {
                certain: false,
                ..u.clone()
            });
            false
        }
        _ => true,
    }
}

/// The top-level argument texts (trimmed, whitespace-free around `=`) of the call whose callee starts at
/// `offset`; `None` when the parentheses do not balance.
fn call_arg_texts(src: &str, offset: usize) -> Option<Vec<String>> {
    let rest = src.get(offset..)?;
    let open = rest.find('(')?;
    let (mut depth, mut quote) = (0usize, None::<char>);
    let (mut args, mut cur) = (Vec::new(), String::new());
    for ch in rest[open + 1..].chars() {
        if let Some(q) = quote {
            quote = (ch != q).then_some(q);
            cur.push(ch);
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth > 0 => depth -= 1,
            ')' => {
                args.push(cur.trim().to_owned());
                return Some(args.into_iter().filter(|a| !a.is_empty()).collect());
            }
            ',' if depth == 0 => {
                args.push(std::mem::take(&mut cur).trim().to_owned());
                continue;
            }
            _ => {}
        }
        if !ch.is_whitespace() || !cur.is_empty() {
            cur.push(ch);
        }
    }
    None
}

/// Refine one Rust use of an `OpenOptions` builder by its flags (ticket 01M5XNNHY7KZDKBZKK2MM08TTF); returns
/// whether to keep `u`. The builder constructors sit in both `fs.read` and `fs.write` vocabulary, so
/// each half is kept, dropped, or re-added as a May use per the proven flags.
fn refine_open_options(
    code: &CodeFile,
    sources: &mut Sources,
    u: &Use,
    added: &mut Vec<Use>,
) -> bool {
    use argdet::Tri;
    let is_builder = u.callee.ends_with("OpenOptions::new") || u.callee.ends_with("File::options");
    let (true, Some(src)) = (is_builder, is_builder.then(|| sources.of(code)).flatten()) else {
        return true;
    };
    let site = match (u.offset, u.line) {
        (Some(offset), _) => argdet::Site::Offset(offset),
        (None, Some(line)) => argdet::Site::Line(line, &u.callee),
        (None, None) => return true,
    };
    let Some(v) = argdet::rust_open_options(src, site) else {
        return true;
    };
    tracing::debug!(file = %u.file, ?site, atom = %u.atom, ?v, "open-options flags");
    match u.atom.as_str() {
        "fs.read" => v.reads != Tri::No,
        "fs.write" => match v.writes {
            Tri::Yes => true,
            Tri::No => false,
            Tri::Maybe => {
                added.push(Use {
                    certain: false,
                    ..u.clone()
                });
                false
            }
        },
        _ => true,
    }
}

/// Source texts read from disk at most once per file, however many uses of the file are refined.
#[derive(Default)]
struct Sources(HashMap<String, Option<String>>);

impl Sources {
    /// The source of `code`, read on first request; `None` when unreadable.
    fn of(&mut self, code: &CodeFile) -> Option<&str> {
        self.0
            .entry(code.path.clone())
            .or_insert_with(|| code.source())
            .as_deref()
    }
}

/// Make a Python `open` mode-aware (ticket 01M4HYH9CDNJSYEZQGKRZA7WX2): `open(p, 'w')` is `fs.write` and no longer
/// `fs.read` (unless the mode also reads), and a mode that is not a literal adds a May `fs.write`
/// beside the read. A use whose call cannot be found on its line stays a plain read. TypeScript
/// `fs.open` flags and C# `FileMode` / `FileAccess` arguments are read the same way.
// frob:ticket 01M6607PNADTX05EN95DD646KD
fn refine_open_modes(cx: &Cx<'_>, uses: &mut Uses) {
    let mut parsed: BTreeMap<String, BTreeMap<(u32, String), Vec<gob_symbols::CallArgs>>> =
        BTreeMap::new();
    let mut sources = Sources::default();
    let (mut writes, mut mays) = (0usize, 0usize);
    let mut refine = |bucket: &mut Vec<Use>| -> Vec<Use> {
        let mut added = Vec::new();
        bucket.retain(|u| {
            let Some(code) = cx.code.file(&u.file) else {
                return true;
            };
            if code.language == "rust" {
                return refine_open_options(code, &mut sources, u, &mut added);
            }
            if let Some(keep) = refine_flag_open(code, &mut sources, &mut parsed, u, &mut added) {
                return keep;
            }
            if u.atom != "fs.read" || last_segment(&u.callee) != "open" || code.language != "python"
            {
                return true;
            }
            let Some(line) = u.line else {
                return true;
            };
            let calls = parsed
                .entry(u.file.clone())
                .or_insert_with(|| calls_by_line(code));
            // Pin to the exact call by byte offset (so `from io import open as o` is found); a use
            // without an offset falls back to the calls on its line whose callee ends in `open`.
            let cands: Vec<&gob_symbols::CallArgs> = calls
                .get(&(line, String::new()))
                .into_iter()
                .flatten()
                .filter(|c| match u.offset {
                    Some(o) => c.offset == o,
                    None => last_segment(&c.callee) == "open",
                })
                .collect();
            if cands.is_empty() {
                return true;
            }
            let receiver = !matches!(u.callee.as_str(), "open" | "io.open" | "codecs.open");
            let os_open = u.callee == "os.open";
            let src = if os_open { sources.of(code) } else { None };
            let modes: Vec<OpenMode> = cands
                .iter()
                .map(|c| match (os_open, &src) {
                    (true, Some(src)) => os_open_mode(src, c),
                    (true, None) => OpenMode::Unknown,
                    _ => open_mode(c, receiver),
                })
                .collect();
            let mode = match modes.as_slice() {
                [only] => only,
                _ => &OpenMode::Unknown,
            };
            match mode {
                OpenMode::Read => true,
                OpenMode::Write { reads } => {
                    writes += 1;
                    tracing::debug!(file = %u.file, line, callee = %u.callee, reads, "open mode writes: fs.write");
                    added.push(Use { atom: "fs.write".to_owned(), ..u.clone() });
                    *reads
                }
                OpenMode::Unknown => {
                    mays += 1;
                    tracing::debug!(file = %u.file, line, callee = %u.callee, "open mode not a literal: May fs.write");
                    added.push(Use { atom: "fs.write".to_owned(), certain: false, ..u.clone() });
                    true
                }
            }
        });
        added
    };
    let mut to_hi: Vec<(String, Use)> = Vec::new();
    for (node, bucket) in &mut uses.lo {
        for u in refine(bucket) {
            if u.certain {
                bucket.push(u);
            } else {
                to_hi.push((node.clone(), u));
            }
        }
    }
    for bucket in uses.hi.values_mut() {
        let add = refine(bucket);
        bucket.extend(add);
    }
    let extra = refine(&mut uses.unowned);
    uses.unowned.extend(extra);
    for (node, u) in to_hi {
        uses.hi.entry(node).or_default().push(u);
    }
    tracing::info!(writes, mays, "open modes refined");
}

/// How the grants of a node judge one use.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Coverage {
    /// No grant names the atom in the use's unit.
    Uncovered,
    /// A grant with no arguments, or an argument the use satisfies.
    Covered,
    /// Argument-scoped grants cover the atom and unit, but the observed argument matches none.
    Mismatch {
        observed: String,
        granted: Vec<String>,
    },
    /// Argument-scoped grants cover the atom and unit and the argument is not statically known.
    Unknown { granted: Vec<String> },
}

/// The argument kind of `atom`: the registry's, else the one an enabled pack declares for it
/// (ticket 01M61Y35AKW4QDRE70W6HFQAJ5).
fn use_arg_kind(packs: &BTreeMap<String, PackPin>, atom: &str) -> Option<ArgKind> {
    arg_kind(atom).or_else(|| pack_arg_kind(packs, atom))
}

/// The `Judgement` of the use against one argument-scoped grant: any grant argument that matches
/// is `Match`; otherwise `Unknown` if any could not be decided or the use has no folded argument.
// frob:ticket 01M9PZ0G7T8PVAJJVS1YQ9RNCE
fn judge_use(packs: &BTreeMap<String, PackPin>, grant: &Grant, atom: &str, u: &Use) -> Judgement {
    let kind = use_arg_kind(packs, atom);
    // the open host `*` is every host and port, so it covers a host the binder cannot fold too;
    // the open host is undated, written at one site and priced grant-high, tier dual (l9-l12.md D6)
    if kind == Some(ArgKind::Host)
        && grant
            .args
            .iter()
            .any(|a| a == grimble_model::args::ANY_HOST)
    {
        return Judgement::Match;
    }
    let (Some(kind), Some(obs)) = (kind, u.arg.as_deref()) else {
        return Judgement::Unknown;
    };
    let mut out = Judgement::NoMatch;
    for a in &grant.args {
        match judge(kind, a, obs) {
            Judgement::Match => return Judgement::Match,
            Judgement::Unknown => out = Judgement::Unknown,
            Judgement::NoMatch => {}
        }
    }
    out
}

/// Fold the grants of a node into one `Coverage` of the use `u` of `atom`.
fn coverage(
    packs: &BTreeMap<String, PackPin>,
    profile: Option<&str>,
    grants: &[Grant],
    atom: &str,
    u: &Use,
    today: gob_time::Day,
) -> Coverage {
    let mut granted: Vec<String> = Vec::new();
    let mut unknown = false;
    for g in grants
        .iter()
        .filter(|g| live(g, &u.file, profile, today) && covers(g, atom, u))
    {
        if g.args.is_empty() {
            return Coverage::Covered;
        }
        match judge_use(packs, g, atom, u) {
            Judgement::Match => return Coverage::Covered,
            Judgement::Unknown => unknown = true,
            Judgement::NoMatch => {}
        }
        granted.extend(g.args.iter().cloned());
    }
    if granted.is_empty() {
        return Coverage::Uncovered;
    }
    match (&u.arg, unknown) {
        (Some(observed), false) => Coverage::Mismatch {
            observed: observed.clone(),
            granted,
        },
        _ => Coverage::Unknown { granted },
    }
}

/// The profile a use is judged under: the `GRIMBLE_PROFILE` environment variable, else the
/// configured `[grimble] profile`, else `prod`; a `kind test` node selects `test` (`node_profile`).
// frob:ticket 01M5XNNJTK08K3CB98MCT14W34
// frob:ticket 01M6QD4EKJ72F7J6CGQ9AK1STA
pub fn profile_of(file: &str, configured: Option<&str>) -> String {
    // Read once per process: one command, one snapshot of the environment.
    static ENV_PROFILE: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    if let Some(p) = ENV_PROFILE.get_or_init(|| {
        std::env::var("GRIMBLE_PROFILE")
            .ok()
            .filter(|p| !p.is_empty())
    }) {
        return p.clone();
    }
    if let Some(p) = configured.filter(|p| !p.is_empty()) {
        tracing::trace!(file, profile = p, "profile taken from [grimble] profile");
        return p.to_owned();
    }
    // A file name never selects the `test` profile: only a node the model declares `kind test` does
    // (see `node_profile`), so a file named `test_x.py` cannot widen a grant (F5).
    tracing::trace!(file, "no profile selected; prod");
    "prod".to_owned()
}

/// The profile the code a node owns is judged under: the configured one, else `test` for a
/// node the model declares `kind test`, else none (which resolves to `prod`).
fn node_profile<'a>(cx: &Cx<'a>, e: &crate::model::Entity) -> Option<&'a str> {
    cx.profile.or(e.test_node.then_some("test"))
}

/// True when `grant` is in force for code in `file` on `today`: not expired, and scoped to its profile.
/// `today` is the day the run pinned once, so every rule judges expiry on the same day.
// frob:ticket 01M5XNNJTK08K3CB98MCT14W34
fn live(grant: &Grant, file: &str, profile: Option<&str>, today: gob_time::Day) -> bool {
    !grant.expired(today) && grant.in_profile(&profile_of(file, profile))
}

/// True when `grant` covers the use `u` of `atom` (the atom itself or its parent) in its unit,
/// whatever its arguments say.
fn covers(grant: &Grant, atom: &str, u: &Use) -> bool {
    let granted = gob_ir::registry::canonical(&grant.atom).unwrap_or(&grant.atom);
    let named = granted == atom
        || atom
            .strip_prefix(granted)
            .is_some_and(|rest| rest.starts_with('.'));
    named && grant.at.as_ref().is_none_or(|sel| selects_use(sel, u))
}

/// True when `atom` is `named` or one of its children (`fs` names `fs.write`).
fn names_atom(named: &str, atom: &str) -> bool {
    let named = gob_ir::registry::canonical(named).unwrap_or(named);
    named == atom
        || atom
            .strip_prefix(named)
            .is_some_and(|rest| rest.starts_with('.'))
}

/// The index of the first `forbid` that removes the authority for the use `u`, if any: it names
/// the atom, `at` (when written and readable) selects the use, and no `except` carves it out. An
/// `except ATOM(ARGS)` carves out only a use whose argument matches; a use whose argument cannot
/// be folded stays forbidden (unknown fails closed).
// frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
fn forbidding(
    packs: &BTreeMap<String, PackPin>,
    forbids: &[crate::model::Forbid],
    u: &Use,
) -> Option<usize> {
    use crate::model::ForbidCarve;
    forbids.iter().position(|f| {
        if !names_atom(&f.atom, &u.atom) || f.at.as_ref().is_some_and(|s| !selects_use(s, u)) {
            return false;
        }
        match &f.except {
            None => true,
            Some(ForbidCarve::Via(sel)) => !selects_use(sel, u),
            Some(ForbidCarve::Atom { atom, args, named }) => {
                if *named || !names_atom(atom, &u.atom) {
                    return true;
                }
                if args.is_empty() {
                    return false;
                }
                let carve = Grant {
                    atom: atom.clone(),
                    written: atom.clone(),
                    args: args.clone(),
                    at: None,
                    at_text: None,
                    because: None,
                    ticket: None,
                    until: None,
                    profiles: Vec::new(),
                    via_policy: None,
                    via_flow: None,
                    slots: Vec::new(),
                    file: f.file.clone(),
                    span: f.span,
                };
                judge_use(packs, &carve, &u.atom, u) != Judgement::Match
            }
        }
    })
}

/// The canonical one-line text of a `forbid`, for messages.
fn forbid_text(f: &crate::model::Forbid) -> String {
    use crate::model::ForbidCarve;
    let mut out = format!("never uses {}", f.written);
    match &f.except {
        Some(ForbidCarve::Via(_)) => out.push_str(" except via ..."),
        Some(ForbidCarve::Atom { atom, .. }) => {
            out.push_str(" except ");
            out.push_str(atom);
        }
        None => {}
    }
    if let Some(at) = &f.at_text {
        out.push_str(" at ");
        out.push_str(at);
    }
    match &f.via_policy {
        Some(p) => format!("{out}` (from policy `{p}"),
        None => out,
    }
}

/// Every call site of `uses` as `file:line callee`. Never folded into a count: `grimble why`
/// answers from these sites, so a site hidden behind `(+N more)` would read as allowed.
// frob:ticket 01M9N1M91B94Z01B4RZ6M2FA2C
fn list(uses: &[&Use]) -> String {
    uses.iter().map(|u| u.site()).collect::<Vec<_>>().join("; ")
}

/// The narrowest `may` line that would allow `u`: its atom, the observed argument when it is
/// statically known and the atom takes one, scoped `at` the file and enclosing symbol of the call
/// (CAP diagnostics, ticket JMQ3SX6). Copy-pasteable into the node.
// frob:ticket 01M9R5GPVRPV6929Q6M1DQDKNX
fn suggested_grant(packs: &BTreeMap<String, PackPin>, u: &Use) -> String {
    let arg = match (use_arg_kind(packs, &u.atom), u.arg.as_deref()) {
        (Some(kind), Some(a)) => grimble_model::args::suggest_arg(kind, a)
            .map(|a| format!("({})", grimble_model::args::render_arg(kind, &a)))
            .unwrap_or_default(),
        // a network grant must name its host; the placeholder is for the reviewer to fill in
        (Some(ArgKind::Host), None) => {
            format!("({})", grimble_model::lex::slot_text("host", "\"<host>\""))
        }
        _ => String::new(),
    };
    let at = if u.qual.is_empty() {
        u.file.clone()
    } else {
        // the selector grammar nests qualname segments with `.`, never `::`
        format!("{}::{}", u.file, u.qual.join("."))
    };
    // `because=` is mandatory on every grant, so the suggestion parses as written
    format!("may {}{arg} at {at:?} because=\"TODO: state why\";", u.atom)
}

/// Every call site of `uses` as `file:line callee`, then the distinct narrowest grants that would
/// allow them, so a finding never nudges toward a broad grant (ticket JMQ3SX6).
fn sites_and_fixes(packs: &BTreeMap<String, PackPin>, uses: &[&Use]) -> String {
    let sites = uses.iter().map(|u| u.site()).collect::<Vec<_>>().join("; ");
    let fixes: BTreeSet<String> = uses.iter().map(|u| suggested_grant(packs, u)).collect();
    tracing::debug!(
        sites = uses.len(),
        fixes = fixes.len(),
        "CAP001 narrowest grants"
    );
    format!(
        "{sites}; narrowest grant: {}",
        fixes.into_iter().collect::<Vec<_>>().join(" ")
    )
}

/// The `(node anchor, atom, file)` triples the capability matrix marks `undeclared` (or `unknown`:
/// the callee vocabulary matched but no registry detector row exists, e.g. a pack atom) from the
/// certain uses in Must-owned code. Coverage is decided per use site (binding.md 7.2 item 3): a
/// grant that covers the atom in one unit never masks the same atom used in another unit. The
/// third element is the use's unit (its from-symbol), not its file.
fn matrix_undeclared(
    cx: &Cx<'_>,
    uses: &Uses,
    today: gob_time::Day,
) -> BTreeSet<(String, String, String)> {
    let mut out = BTreeSet::new();
    for e in cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node && !e.external && e.owns_code())
    {
        let Some(found) = uses.lo.get(&e.anchor) else {
            continue;
        };
        // One matrix input per (file, language) of the node's used code, so each use is judged
        // against the grants that cover it at its own file.
        let mut inputs: BTreeMap<(&str, &str), NodeInput> = BTreeMap::new();
        for u in found.iter().filter(|u| u.certain) {
            let Some(lang) = cx.code.file(&u.file).map(lang_of) else {
                continue;
            };
            let input = inputs
                .entry((u.unit.as_str(), lang))
                .or_insert_with(|| NodeInput {
                    node: e.anchor.clone(),
                    lang: lang.to_owned(),
                    ..NodeInput::default()
                });
            input.uses.insert(u.atom.clone());
            // An argument-scoped grant that names the atom keeps the cell declared; CAP001
            // judges its argument separately.
            if coverage(cx.packs, node_profile(cx, e), &e.grants, &u.atom, u, today)
                != Coverage::Uncovered
            {
                input.grants.insert(u.atom.clone());
            }
        }
        for ((unit, _), input) in inputs {
            let atoms: Vec<String> = input.uses.iter().cloned().collect();
            let atoms: Vec<&str> = atoms.iter().map(String::as_str).collect();
            let matrix = grimble_capabilities::build(&[input], &atoms);
            for (atom, cell) in matrix.cells.values().flatten() {
                if matches!(cell, Cell::Undeclared | Cell::Unknown) {
                    out.insert((e.anchor.clone(), atom.clone(), unit.to_owned()));
                }
            }
        }
    }
    tracing::debug!(cells = out.len(), "matrix undeclared cells");
    out
}

/// How loudly CAP001 reports a denied use of one atom.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Level {
    /// An Error finding.
    Error,
    /// An Unresolved finding: the use is reported but does not fail the gate on its own.
    Warn,
}

/// The CAP001 level of `atom`: `[packs.severity]`, else the atom row, else Error (K4EMP90).
fn level_of(cx: &Cx<'_>, atom: &str) -> Level {
    let canon = gob_ir::registry::canonical(atom).unwrap_or(atom);
    let configured = cx
        .pack_severity
        .get(atom)
        .or_else(|| cx.pack_severity.get(canon))
        .and_then(|m| m.get("CAP001").cloned())
        .or_else(|| {
            gob_ir::registry::atom_row(canon).and_then(|r| r.severity.get("CAP001").cloned())
        });
    let level = match configured.as_deref() {
        None | Some("error") => Level::Error,
        Some("warn") => Level::Warn,
        Some(other) => {
            tracing::warn!(
                atom,
                level = other,
                "unknown CAP001 severity; treated as error"
            );
            Level::Error
        }
    };
    tracing::debug!(atom, ?level, "CAP001 level resolved");
    level
}

/// The atom row's rationale and safer alternative as a message suffix; empty when the row has none.
fn advice(atom: &str) -> String {
    let Some(row) = gob_ir::registry::atom_row(atom) else {
        return String::new();
    };
    let parts: Vec<String> = [
        row.rationale
            .filter(|r| !r.is_empty())
            .map(|r| format!("why: {r}")),
        row.safer_alternative
            .filter(|a| !a.is_empty())
            .map(|a| format!("safer: {a}")),
    ]
    .into_iter()
    .flatten()
    .collect();
    if parts.is_empty() {
        String::new()
    } else {
        format!(" [{}]", parts.join("; "))
    }
}

/// Reports a certain denied use at the atom's level: Error, or Unresolved when the row says warn.
fn deny(
    out: &mut Output,
    required: bool,
    level: Level,
    message: String,
    anchor: &str,
    site: Option<(&str, (usize, usize))>,
) {
    match level {
        Level::Error => out.fire("CAP001", Severity::Error, message, anchor, site),
        Level::Warn => emit_unresolved(
            out,
            required,
            "CAP001",
            Reason::MayOnlyOwner,
            &format!("{message} (warn-level atom)"),
            anchor,
            site,
        ),
    }
}

/// True when the node's declared trust ranks below `trusted`: its unresolved findings gate the run.
pub(crate) fn below_trusted(e: &crate::model::Entity) -> bool {
    use grimble_model::fold::TRUST_LEVELS;
    let rank = |l: &str| TRUST_LEVELS.iter().position(|t| *t == l);
    match (e.trust.as_deref().and_then(rank), rank("trusted")) {
        (Some(n), Some(t)) => n < t,
        _ => false,
    }
}

/// Reports an Unresolved finding, required (exit non-zero) when `required`.
pub(crate) fn emit_unresolved(
    out: &mut Output,
    required: bool,
    rule: &'static str,
    reason: Reason,
    message: &str,
    anchor: &str,
    site: Option<(&str, (usize, usize))>,
) {
    if required {
        out.unresolved_required(rule, reason, message, anchor, site);
    } else {
        out.unresolved(rule, reason, message, anchor, site);
    }
}

/// How an `env.read` use names the environment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum EnvRead {
    /// A variable whose name carries no secret fragment.
    Plain,
    /// A variable whose name carries a secret fragment (`TOKEN`, `KEY`, ...).
    Secret,
    /// The whole environment (`os.environ`, `process.env`, `env::vars()`).
    Whole,
}

/// The name that follows a lookup marker: after optional quotes, the identifier characters.
fn env_name(rest: &str) -> &str {
    let rest = rest.trim_start_matches(|c: char| c.is_whitespace() || "\"'`".contains(c));
    let end = rest
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(rest.len());
    &rest[..end]
}

// frob:ticket 01M8MRTDYYF173MYP80QG525HZ
/// Fragments beyond the shared redaction list that mark an environment variable as secret-class.
const EXTRA_SECRET_FRAGMENTS: [&str; 6] = ["AUTH", "COOKIE", "SESSION", "PASS", "PWD", "BEARER"];

fn env_secret_name(name: &str) -> bool {
    let up = name.to_ascii_uppercase();
    gob_log::SECRET_NAME_FRAGMENTS
        .iter()
        .chain(EXTRA_SECRET_FRAGMENTS.iter())
        .any(|f| up.contains(f))
}

// frob:ticket 01M93J9RF1M8GR45T5SXDGQ3Z7
/// Classifies the environment access on one source line; the worst reading wins.
fn classify_env_line(line: &str) -> EnvRead {
    let mut worst = EnvRead::Plain;
    let mut note = |c: EnvRead| {
        worst = match (worst, c) {
            (EnvRead::Whole, _) | (_, EnvRead::Whole) => EnvRead::Whole,
            (EnvRead::Secret, _) | (_, EnvRead::Secret) => EnvRead::Secret,
            _ => EnvRead::Plain,
        };
    };
    // A property name (`process.env.NAME`) is a literal identifier.
    let named = |rest: &str| {
        if env_secret_name(env_name(rest)) {
            EnvRead::Secret
        } else {
            EnvRead::Plain
        }
    };
    // A subscript or call argument names one variable only as a quoted literal; a computed name
    // (`os.environ[k]`, `getenv(name)`) could be any variable, so it reads as the whole environment.
    // The literal must also end right after the name: `getenv("AWS_" + suffix)` or a template
    // `${}` splice builds a name the line does not spell, so it reads as the whole environment.
    let arg = |rest: &str| {
        let rest = rest.trim_start();
        let Some(q) = rest
            .chars()
            .next()
            .filter(|c| matches!(c, '"' | '\'' | '`'))
        else {
            return EnvRead::Whole;
        };
        let body = &rest[1..];
        let spelled = body
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(body.len());
        let after = body[spelled..].strip_prefix(q);
        if after.is_some_and(|a| a.trim_start().starts_with([']', ')', ','])) {
            named(rest)
        } else {
            EnvRead::Whole
        }
    };
    for marker in ["environ", "process.env"] {
        let mut from = 0;
        while let Some(i) = line[from..].find(marker) {
            let at = from + i;
            from = at + marker.len();
            let before = line[..at].chars().next_back();
            if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                continue;
            }
            let rest = &line[from..];
            if rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
                continue;
            }
            if let Some(r) = rest.strip_prefix('[') {
                note(arg(r));
            } else if marker == "process.env" && rest.starts_with('.') {
                note(named(&rest[1..]));
            } else if let Some(r) = ["get(", "pop(", "setdefault("]
                .iter()
                .find_map(|m| rest.strip_prefix('.').and_then(|r| r.strip_prefix(m)))
            {
                note(arg(r));
            } else {
                note(EnvRead::Whole);
            }
        }
    }
    for marker in [
        "getenv(",
        "env::var(",
        "env::var_os(",
        "Getenv(",
        "getenv_os(",
    ] {
        let mut from = 0;
        while let Some(i) = line[from..].find(marker) {
            from += i + marker.len();
            note(arg(&line[from..]));
        }
    }
    for marker in ["env::vars(", "env::vars_os(", "os.Environ("] {
        if line.contains(marker) {
            note(EnvRead::Whole);
        }
    }
    worst
}

/// True when the source line spells an environment access the classifier understands.
fn names_env(line: &str) -> bool {
    [
        "environ",
        "Environ",
        "process.env",
        "getenv",
        "Getenv",
        "env::var",
    ]
    .iter()
    .any(|m| line.contains(m))
}

/// The CAP001 level of an ungranted use set, and a message note: an `env.read` of a secret-class
/// name or of the whole environment in a node below `trusted` is an Error whatever the row or
/// `[packs.severity]` says (ticket 01M8MA2YN20NS2TT93C2A59NJG).
fn env_level(cx: &Cx<'_>, e: &crate::model::Entity, atom: &str, us: &[&Use]) -> (Level, String) {
    let level = level_of(cx, atom);
    let canon = gob_ir::registry::canonical(atom).unwrap_or(atom);
    if canon != "env.read" || !below_trusted(e) {
        return (level, String::new());
    }
    let mut worst = EnvRead::Plain;
    // each file is read and split into lines once, not once per use
    let mut lines: HashMap<&str, Vec<String>> = HashMap::new();
    for u in us {
        let text = u
            .line
            .and_then(|l| {
                let n = usize::try_from(l).ok()?.checked_sub(1)?;
                let file = lines.entry(u.file.as_str()).or_insert_with(|| {
                    cx.code
                        .file(&u.file)
                        .and_then(crate::code::CodeFile::source)
                        .map_or_else(Vec::new, |src| src.lines().map(str::to_owned).collect())
                });
                file.get(n).cloned()
            })
            .unwrap_or_default();
        let read = match classify_env_line(&text) {
            // The detector saw an env read the line never spells (`from os import environ as e`,
            // a read split over lines): the variable cannot be named, so it counts as the whole environment.
            EnvRead::Plain if !names_env(&text) => EnvRead::Whole,
            r => r,
        };
        match read {
            EnvRead::Whole => worst = EnvRead::Whole,
            EnvRead::Secret if worst == EnvRead::Plain => worst = EnvRead::Secret,
            _ => {}
        }
    }
    let why = match worst {
        EnvRead::Plain => return (level, String::new()),
        EnvRead::Secret => "a secret-class variable",
        EnvRead::Whole => "the whole environment",
    };
    (
        Level::Error,
        format!(
            " [error regardless of severity: reads {why} in a node below `trusted`; grant `may env.read` or move the code to a trusted node]"
        ),
    )
}

/// Why a flagged use is undecidable, or `None` when its finding is a decided denial.
// frob:ticket 01M9X0DXEKKWG38QJS3PHSRJW8
// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
fn undecided_reason(cov: &Coverage, must: bool, u: &Use) -> Option<Reason> {
    let decided = must && u.certain;
    match cov {
        Coverage::Covered => None,
        Coverage::Uncovered | Coverage::Mismatch { .. } if decided => None,
        Coverage::Uncovered if !u.certain => Some(uncertain_reason(&u.atom)),
        Coverage::Uncovered | Coverage::Mismatch { .. } => Some(Reason::MayOnlyOwner),
        Coverage::Unknown { .. } => Some(Reason::UnresolvedArgument),
    }
}

/// The hint every undecidable-use finding of `atom` ends with: its `unbounded-effect/<cause>`, when
/// the reason is about an effect, and how it can pass. An `arbitrary-execution` use names no accept.
// frob:ticket 01M9X0DXEKKWG38QJS3PHSRJW8
// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
fn pass_hint(reason: Reason, atom: &str) -> String {
    match gob_rules::unbounded::Cause::of_use(atom, Some(reason.code())) {
        Some(c) if !c.acceptable() => format!(
            "; an undecidable use fails closed{}",
            gob_rules::unbounded::finding_note(c)
        ),
        cause => format!(
            "{}; an undecidable use fails closed: grant the atom with the slot open, or `accept CAP001 for ... owner=... until=... because=... reason=\"{}\"`",
            cause
                .map(gob_rules::unbounded::finding_note)
                .unwrap_or_default(),
            reason.code()
        ),
    }
}

// frob:ticket 01MA0FCEBK7MC7STV32W98ZZSZ
// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
/// The hint a decided denial of `atom` ends with: an `accept` parks it only without a `reason=`,
/// and never when it is `arbitrary-execution`.
fn decided_hint(atom: &str) -> String {
    match gob_rules::unbounded::Cause::of_use(atom, None) {
        Some(c) if !c.acceptable() => {
            format!("; {}", gob_rules::unbounded::finding_note(c).trim_start())
        }
        _ => "; a decided use is parked only by an `accept` with no `reason=` (a `reason=` accept parks an undecidable use), at a literal `PATH::SYMBOL`".to_owned(),
    }
}

/// Argument findings keyed by (atom, observed argument or None when unfolded, granted arguments).
type ByArg<'a> = BTreeMap<(&'a str, Option<String>, Vec<String>), Vec<&'a Use>>;

/// Why a May use of `atom` stays Unresolved. A Python evaluator builtin has no receiver: its
/// unresolved use is a function value that is never traced to a call with a known source.
// frob:ticket 01M9PZBWBW3637AQ0XZA4DJC17
// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
fn unresolved_why(atom: &str) -> &'static str {
    if atom == CODE_EVAL {
        "an evaluator function value was not traced to a call with a known source"
    } else if atom == UNBOUNDED_OPAQUE {
        "the callee is a value the analysis cannot read (a name computed at run time, or a function value: a parameter, binding or closure parameter)"
    } else if atom == UNBOUNDED_DEPENDENCY {
        "the callee is in a dependency no vocabulary row vouches for, so what it does is unknown"
    } else {
        "the receiver type of the call could not be resolved"
    }
}

/// The units that certainly evaluate code: a bare reference to an evaluator in one of them is
/// covered by that use, exactly as for `pickle.loads`.
// frob:ticket 01M9PZBWBW3637AQ0XZA4DJC17
fn certain_eval_units<'a>(
    sets: [&'a BTreeMap<String, Vec<Use>>; 2],
    anchor: &str,
) -> BTreeSet<&'a str> {
    sets.into_iter()
        .filter_map(|s| s.get(anchor))
        .flatten()
        .filter(|u| u.atom == CODE_EVAL && u.certain)
        .map(|u| u.unit.as_str())
        .collect()
}

/// An observed argument as a finding shows it: a table use as its slots (`table="orders",
/// engine="sqlite"`), anything else quoted as observed.
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
fn shown_observed(kind: Option<ArgKind>, observed: &str) -> String {
    match kind {
        Some(ArgKind::Table) => format!(
            "({})",
            grimble_model::args::render_arg(ArgKind::Table, observed)
        ),
        _ => format!("{observed:?}"),
    }
}

// frob:ticket 01M9P03QYDMMHG35W3KSBFJ39G
// frob:ticket 01M9PZBWBW3637AQ0XZA4DJC17
// frob:ticket 01M9R5GR0QDFZ81K5WJ0X6FGN5
// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
// frob:ticket 01MA0FFPJREKS9053KN2Q3690V
// frob:ticket 01MA1314Z8KXX4PBHG5NJSE7JV
#[allow(clippy::too_many_lines)] // one pass per node: exact, argument and may findings together
fn cap001(cx: &Cx<'_>, uses: &Uses, excuses: &[Excuse], today: gob_time::Day, out: &mut Output) {
    let undeclared = matrix_undeclared(cx, uses, today);
    for e in cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node && !e.external && e.owns_code())
    {
        let site = Some((e.file.as_str(), (e.span.start, e.span.end)));
        // frob:ticket 01M9X0DX1SX4THQS1FKY9WYNG1
        let low = cx.unknown_gates(e);
        out.count("CAP001", 1);
        for (set, must) in [(&uses.lo, true), (&uses.hi, false)] {
            let Some(found) = set.get(&e.anchor) else {
                continue;
            };
            // (atom, receiver unresolved) -> uses; an unresolved receiver is a May use.
            let mut by_atom: BTreeMap<(&str, bool), Vec<&Use>> = BTreeMap::new();
            // (atom, forbid index, receiver unresolved) -> uses a `forbid` removes the authority for
            // frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
            let mut by_forbid: BTreeMap<(&str, usize, bool), Vec<&Use>> = BTreeMap::new();
            // argument findings: (atom, observed, granted) -> uses; observed None is unfolded
            let mut by_arg: ByArg<'_> = BTreeMap::new();
            let evaluating = certain_eval_units([&uses.lo, &uses.hi], &e.anchor);
            for u in found {
                // One root cause, one finding: a use in excused code is CAP004, not CAP001.
                if is_excused(excuses, u) {
                    continue;
                }
                if u.atom == CODE_EVAL && !u.certain && evaluating.contains(u.unit.as_str()) {
                    continue;
                }
                // A use a grant covers is no finding, so an accept is not credited with it (CAP009).
                // A `forbid` overrides every grant: the use is judged as if no grant covered it.
                // frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
                let forbidden = forbidding(cx.packs, &e.forbids, u);
                let cov = if forbidden.is_some() {
                    Coverage::Uncovered
                } else {
                    coverage(cx.packs, node_profile(cx, e), &e.grants, &u.atom, u, today)
                };
                let flagged = match cov {
                    Coverage::Covered => false,
                    Coverage::Uncovered if forbidden.is_some() => true,
                    Coverage::Uncovered => {
                        !(must && u.certain)
                            || undeclared.contains(&(
                                e.anchor.clone(),
                                u.atom.clone(),
                                u.unit.clone(),
                            ))
                    }
                    Coverage::Mismatch { .. } | Coverage::Unknown { .. } => true,
                };
                if !flagged {
                    continue;
                }
                // frob:ticket 01M9X0DXEKKWG38QJS3PHSRJW8
                // A decided finding yields to any active accept; an undecidable use yields only to
                // an accept that names its `reason=` code.
                // frob:ticket 01M9ZQW91T39JSKHS5FWZ3F4Z1
                // A use a `forbid` removes is never parked by an accept (B7): the only exit is `except`.
                let parked = match undecided_reason(&cov, must, u) {
                    _ if forbidden.is_some() => false,
                    None => crate::model::silenced(
                        e,
                        "CAP001",
                        &u.atom,
                        Some((&u.file, &u.qual)),
                        today,
                    ),
                    Some(r) => crate::model::silenced_undecided(
                        e,
                        "CAP001",
                        &u.atom,
                        Some((&u.file, &u.qual)),
                        today,
                        r.code(),
                    ),
                };
                if parked {
                    continue;
                }
                match cov {
                    Coverage::Covered => {}
                    Coverage::Mismatch { observed, granted } => by_arg
                        .entry((u.atom.as_str(), Some(observed), granted))
                        .or_default()
                        .push(u),
                    Coverage::Unknown { granted } => by_arg
                        .entry((u.atom.as_str(), None, granted))
                        .or_default()
                        .push(u),
                    Coverage::Uncovered => match forbidden {
                        Some(i) => by_forbid
                            .entry((u.atom.as_str(), i, !u.certain))
                            .or_default()
                            .push(u),
                        None => by_atom
                            .entry((u.atom.as_str(), !u.certain))
                            .or_default()
                            .push(u),
                    },
                }
            }
            // frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
            for ((atom, i, unresolved_receiver), us) in by_forbid {
                let f = &e.forbids[i];
                let rule = forbid_text(f);
                let anchor = format!("cap/{}/{atom}/forbid", e.anchor);
                push_flagged(out, e, atom, Cell::Undeclared);
                if must && !unresolved_receiver {
                    deny(
                        out,
                        low,
                        Level::Error,
                        format!(
                            "`{}` uses `{atom}`, which `{rule}` forbids ({} use(s)); a `forbid` overrides every `may`: {}{}",
                            e.anchor,
                            us.len(),
                            list(&us),
                            advice(atom)
                        ),
                        &anchor,
                        site,
                    );
                } else {
                    let reason = if unresolved_receiver {
                        uncertain_reason(atom)
                    } else {
                        Reason::MayOnlyOwner
                    };
                    emit_unresolved(
                        out,
                        low,
                        "CAP001",
                        reason,
                        &format!(
                            "`{atom}` may be used by `{}`, and `{rule}` forbids it; the use is not certain: {}{}",
                            e.anchor,
                            list(&us),
                            pass_hint(reason, atom)
                        ),
                        &anchor,
                        site,
                    );
                }
            }
            for ((atom, observed, granted), us) in by_arg {
                let kind = use_arg_kind(cx.packs, atom);
                let allowed = granted
                    .iter()
                    .map(|a| match kind {
                        Some(k) => grimble_model::args::render_arg(k, a),
                        None => format!("{a:?}"),
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                match observed {
                    Some(obs) if must && us.iter().all(|u| u.certain) => {
                        let anchor = format!("cap/{}/{atom}", e.anchor);
                        // frob:ticket 01M8MRTDYYF173MYP80QG525HZ
                        // A literal argument outside the grant is a decided violation of the
                        // narrowing the author wrote: an atom row's `warn` never softens it.
                        push_flagged(out, e, atom, deny_cell(Level::Error));
                        deny(
                            out,
                            low,
                            Level::Error,
                            format!(
                                "`{}` uses `{atom}` with argument {}, outside every granted argument ({allowed}) ({} use(s)): {}{}",
                                e.anchor,
                                shown_observed(kind, &obs),
                                us.len(),
                                sites_and_fixes(cx.packs, &us),
                                advice(atom)
                            ),
                            &anchor,
                            site,
                        );
                    }
                    Some(obs) => {
                        let anchor = format!("cap/{}/{atom}/arg", e.anchor);
                        push_flagged(out, e, atom, Cell::Unknown);
                        emit_unresolved(
                            out,
                            low,
                            "CAP001",
                            Reason::MayOnlyOwner,
                            &format!(
                                "`{atom}` may be used by `{}` with argument {}, outside every granted argument ({allowed}); the use is not certain Must-owned code: {}",
                                e.anchor,
                                shown_observed(kind, &obs),
                                list(&us)
                            ),
                            &anchor,
                            site,
                        );
                    }
                    None => {
                        let anchor = format!("cap/{}/{atom}/arg", e.anchor);
                        push_flagged(out, e, atom, Cell::Unknown);
                        // frob:ticket 01M9P03QYDMMHG35W3KSBFJ39G
                        // An argument-restricted grant cannot be checked against a dynamic argument,
                        // so the finding gates the run whatever the node's trust: a non-literal
                        // argument must not bypass the narrowing the author wrote.
                        emit_unresolved(
                            out,
                            true,
                            "CAP001",
                            Reason::UnresolvedArgument,
                            &format!(
                                "`{atom}` is used by `{}` with an argument that cannot be resolved statically, so the granted arguments ({allowed}) cannot be checked: {}; to resolve it, pass a string literal or a constant the analysis can fold, or drop the argument from the `may {atom}` grant{}",
                                e.anchor,
                                list(&us),
                                pass_hint(Reason::UnresolvedArgument, atom)
                            ),
                            &anchor,
                            site,
                        );
                    }
                }
            }
            for ((atom, unresolved_receiver), us) in by_atom {
                if must && !unresolved_receiver {
                    let anchor = format!("cap/{}/{atom}", e.anchor);
                    let (level, secret) = env_level(cx, e, atom, &us);
                    push_flagged(out, e, atom, deny_cell(level));
                    deny(
                        out,
                        low,
                        level,
                        format!(
                            "`{}` uses `{atom}` with no grant ({} use(s)): {}{}{}{}",
                            e.anchor,
                            us.len(),
                            sites_and_fixes(cx.packs, &us),
                            advice(atom),
                            secret,
                            decided_hint(atom),
                        ),
                        &anchor,
                        site,
                    );
                } else if unresolved_receiver {
                    let anchor = format!("cap/{}/{atom}/receiver", e.anchor);
                    push_flagged(out, e, atom, Cell::Unknown);
                    let reason = uncertain_reason(atom);
                    emit_unresolved(
                        out,
                        low,
                        "CAP001",
                        reason,
                        &format!(
                            "`{atom}` may be used by `{}` with no grant; {}: {}{}{}",
                            e.anchor,
                            unresolved_why(atom),
                            list(&us),
                            candidates::note(cx, &us),
                            pass_hint(reason, atom)
                        ),
                        &anchor,
                        site,
                    );
                } else {
                    let anchor = format!("cap/{}/{atom}", e.anchor);
                    push_flagged(out, e, atom, Cell::Unknown);
                    emit_unresolved(
                        out,
                        low,
                        "CAP001",
                        Reason::MayOnlyOwner,
                        &format!(
                            "`{atom}` may be used by `{}` with no grant; the code is owned only at May: {}{}",
                            e.anchor,
                            list(&us),
                            pass_hint(Reason::MayOnlyOwner, atom)
                        ),
                        &anchor,
                        site,
                    );
                }
            }
        }
    }
}

/// CAP001 for code no node owns: an implicit node with no grants, so every observed use is denied.
///
/// A certain use in `Foreign` code is an Error; an unresolved receiver, or code whose owner is
/// hidden (an unseen remainder), is Unresolved, never silent. Frob-owned and `[check] exclude`d
/// files are not in the walk of uses (see `owner_of_use`).
// frob:ticket 01M9PZBWBW3637AQ0XZA4DJC17
// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
fn cap001_unowned(cx: &Cx<'_>, uses: &Uses, out: &mut Output) {
    out.count("CAP001", 1);
    // frob:ticket 01M9X0DX1SX4THQS1FKY9WYNG1
    let gates = cx.unowned_unknown_gates();
    // (atom, receiver unresolved, owner hidden) -> uses
    let mut by_atom: BTreeMap<(&str, bool, bool), Vec<&Use>> = BTreeMap::new();
    for (set, hidden) in [(&uses.unowned, false), (&uses.unseen, true)] {
        for u in set {
            by_atom
                .entry((u.atom.as_str(), !u.certain, hidden))
                .or_default()
                .push(u);
        }
    }
    for ((atom, unresolved_receiver, hidden), us) in by_atom {
        if !unresolved_receiver && !hidden {
            let anchor = format!("cap/unowned/{atom}");
            deny(
                out,
                gates,
                level_of(cx, atom),
                format!(
                    "unowned code uses `{atom}`; no node owns it, so nothing grants it ({} use(s)): {}{}",
                    us.len(),
                    list(&us),
                    advice(atom)
                ),
                &anchor,
                None,
            );
        } else if hidden {
            let anchor = format!("cap/unowned/{atom}/hidden");
            emit_unresolved(
                out,
                gates,
                "CAP001",
                Reason::UnseenRemainder,
                &format!(
                    "`{atom}` is used in code whose owner cannot be named (unseen remainder): {}",
                    list(&us)
                ),
                &anchor,
                None,
            );
        } else {
            let anchor = format!("cap/unowned/{atom}/receiver");
            emit_unresolved(
                out,
                gates,
                "CAP001",
                uncertain_reason(atom),
                &format!(
                    "`{atom}` may be used by unowned code, which has no grant; {}: {}",
                    unresolved_why(atom),
                    list(&us)
                ),
                &anchor,
                None,
            );
        }
    }
}

/// The atoms a grant of `granted` covers: itself and its children, registered or declared by a pack.
fn expansion(granted: &str, packs: &BTreeMap<String, PackPin>) -> Vec<String> {
    atoms()
        .into_iter()
        .map(|a| a.name)
        .chain(
            packs
                .values()
                .flat_map(|p| p.atoms.iter().map(String::as_str)),
        )
        .filter(|n| *n == granted || n.strip_prefix(granted).is_some_and(|r| r.starts_with('.')))
        .map(str::to_owned)
        .collect()
}

/// How the enabled packs answer `(atom, lang)`: `Some(kind)` for a real row, `None` for no row.
///
/// A `callee` row wins over `impossible` (PACK004 reports the clash); `none` rows are no row.
fn pack_answer(
    packs: &BTreeMap<String, PackPin>,
    atom: &str,
    lang: &str,
) -> Option<PackDetectorKind> {
    let kinds: BTreeSet<PackDetectorKind> = packs
        .values()
        .flat_map(|p| p.detectors.iter())
        .filter(|d| d.atom == atom && d.lang == lang && d.kind != PackDetectorKind::None)
        .map(|d| d.kind)
        .collect();
    if kinds.contains(&PackDetectorKind::Callee) {
        Some(PackDetectorKind::Callee)
    } else {
        kinds.into_iter().next()
    }
}

/// True when another pack atom is a child of `atom` (`db` over `db.query`): it has no row of its own.
fn is_pack_parent(packs: &BTreeMap<String, PackPin>, atom: &str) -> bool {
    packs
        .values()
        .flat_map(|p| p.atoms.iter())
        .any(|n| n.strip_prefix(atom).is_some_and(|r| r.starts_with('.')))
}

/// True when `atom` is declared by an enabled pack rather than the shared registry.
fn is_pack_atom(packs: &BTreeMap<String, PackPin>, atom: &str) -> bool {
    !atom_registered(atom) && packs.values().any(|p| p.atoms.contains(atom))
}

fn atom_registered(atom: &str) -> bool {
    gob_ir::registry::atom(atom).is_some()
}

/// One Unresolved per node, pack atom and language for a granted pack atom that no enabled pack
/// has a detector for, in the languages of the node's files within the grant's scope.
fn report_no_detector(
    cx: &Cx<'_>,
    e: &crate::model::Entity,
    atoms: &[String],
    files: &[&str],
    reported: &mut BTreeSet<(String, String)>,
    site: Option<(&str, (usize, usize))>,
    out: &mut Output,
) {
    for a in atoms
        .iter()
        .filter(|a| is_pack_atom(cx.packs, a) && !is_pack_parent(cx.packs, a))
    {
        let mut no_detector: BTreeSet<&str> = BTreeSet::new();
        for f in files {
            let Some(lang) = cx.code.file(f).map(lang_of) else {
                continue;
            };
            if lang != crate::code::OPAQUE && pack_answer(cx.packs, a, lang).is_none() {
                no_detector.insert(lang);
            }
        }
        for lang in no_detector {
            if !reported.insert((a.clone(), lang.to_owned())) {
                continue;
            }
            tracing::warn!(node = %e.anchor, atom = %a, lang, "pack atom has no detector for the language; not enforced");
            // frob:ticket 01M9X0DX1SX4THQS1FKY9WYNG1
            emit_unresolved(
                out,
                cx.unknown_gates(e),
                "CAP002",
                Reason::NoDetector,
                &format!(
                    "`{a}` is granted to `{}` but no pack detector covers it in {lang} (no-detector); its use in {lang} code is not enforced",
                    e.anchor
                ),
                &format!("cap/{}/{a}/{lang}/no-detector", e.anchor),
                site,
            );
        }
    }
}

/// Count of `select_files` walks CAP002 has run in this process, a seam for the once-per-grant regression test.
pub static CAP002_SELECT_FILES_CALLS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

/// One cell of the capability matrix: the public shape shared by CAP002 and the matrix verb.
///
/// A grant cell (`Uses`, `DeclaredUnused`, `Unknown`) sits on the grant. A CAP001 cell
/// (`Undeclared`, or `Unknown` for an unresolved or warn-level site) has no grant, so `written`
/// repeats `atom` and `file`/`span` are the node's own site, where CAP001 reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantCell {
    /// Anchor of the node holding the grant.
    pub node: String,
    /// The canonical atom the grant names.
    pub atom: String,
    /// The grant as written, for messages.
    pub written: String,
    /// Source file of the grant.
    pub file: String,
    /// Byte range of the grant in `file`.
    pub span: (usize, usize),
    /// `Uses` (observed), `DeclaredUnused` (absence is Exact) or `Unknown` (absence not judgeable).
    pub cell: Cell,
}

/// Record the CAP001 cell of one flagged `atom` on node `e`, a definite cell outranking `Unknown`.
fn push_flagged(out: &mut Output, e: &crate::model::Entity, atom: &str, cell: Cell) {
    let at = (e.span.start, e.span.end);
    // A node has one file and span, so (node, atom) names the flagged cell.
    let key = (e.anchor.clone(), atom.to_owned());
    if let Some(i) = out.flagged.get(&key).copied() {
        let c = &mut out.cells[i];
        if c.cell == Cell::Unknown {
            c.cell = cell;
        }
    } else {
        out.flagged.insert(key, out.cells.len());
        out.cells.push(GrantCell {
            node: e.anchor.clone(),
            atom: atom.to_owned(),
            written: atom.to_owned(),
            file: e.file.clone(),
            span: at,
            cell,
        });
    }
    tracing::debug!(node = %e.anchor, atom, ?cell, "CAP001 matrix cell recorded");
}

/// The cell a CAP001 `deny` at `level` stands for: an Error is `Undeclared`, a warn level `Unknown`.
fn deny_cell(level: Level) -> Cell {
    match level {
        Level::Error => Cell::Undeclared,
        Level::Warn => Cell::Unknown,
    }
}

/// The matrix cell of every judgeable grant, the single source CAP002 reads (counts subjects and
/// reports undetectable pack atoms into `out` as a side effect).
pub fn grant_cells(cx: &Cx<'_>, out: &mut Output) -> Vec<GrantCell> {
    grant_cells_with(cx, &observe(cx), out)
}

/// `grant_cells` over already-observed uses, so `evaluate` observes once for CAP001 and CAP002.
// frob:ticket 01M9ME7M3DWVZN562GYQM0E10R
fn grant_cells_with(cx: &Cx<'_>, uses: &Uses, out: &mut Output) -> Vec<GrantCell> {
    let mut cells = Vec::new();
    for e in cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node && !e.external && e.owns_code())
    {
        // A node without grants is still a subject: its cells are all `denied`, nothing to judge.
        out.count("CAP002", usize::from(e.grants.is_empty()));
        let (files, may_owned) = owned_files(cx, &e.anchor);
        // A data file (package.json, a lockfile) holds no code to miss, so it judges nothing.
        let code_files = || {
            files
                .iter()
                .filter_map(|f| cx.code.file(f))
                .filter(|f| !is_data_file(f))
        };
        let langs: BTreeSet<&str> = code_files().map(|f| f.language.as_str()).collect();
        let unseen = code_files().any(CodeFile::has_unseen);
        let mut reported: BTreeSet<(String, String)> = BTreeSet::new();
        for g in &e.grants {
            out.count("CAP002", 1);
            let site = Some((g.file.as_str(), (g.span.start, g.span.end)));
            let atoms = expansion(
                gob_ir::registry::canonical(&g.atom).unwrap_or(&g.atom),
                cx.packs,
            );
            if atoms.is_empty() || files.is_empty() {
                tracing::debug!(node = %e.anchor, atom = %g.atom, "grant has no detectable atom or no owned code; not judged");
                continue;
            }
            // Scope in units: a file is in scope when the selector may reach it; a use is in
            // scope when its own unit (or an enclosing one) is selected.
            // One walk-wide selection per grant, not one per owned file (that was quadratic).
            let selected: Option<BTreeSet<String>> = g.at.as_ref().map(|sel| {
                CAP002_SELECT_FILES_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                gob_walk::select_files(sel, &cx.code.walk)
                    .into_iter()
                    .map(|m| m.path)
                    .collect()
            });
            let in_scope = |f: &str| selected.as_ref().is_none_or(|set| set.contains(f));
            let use_in_scope = |u: &Use| g.at.as_ref().is_none_or(|sel| selects_use(sel, u));
            let scoped: Vec<&str> = files.iter().copied().filter(|f| in_scope(f)).collect();
            report_no_detector(cx, e, &atoms, &scoped, &mut reported, site, out);
            let observed = [&uses.lo, &uses.hi].iter().any(|by_node| {
                by_node.get(&e.anchor).is_some_and(|us| {
                    us.iter()
                        .any(|u| atoms.contains(&u.atom) && use_in_scope(u))
                })
            });
            let cell_of = |cell| GrantCell {
                node: e.anchor.clone(),
                atom: g.atom.clone(),
                written: g.written.clone(),
                file: g.file.clone(),
                span: (g.span.start, g.span.end),
                cell,
            };
            if observed {
                cells.push(cell_of(Cell::Uses));
                continue;
            }
            let covered = atoms.iter().all(|a| {
                langs.iter().all(|l| {
                    if is_pack_atom(cx.packs, a) {
                        return is_pack_parent(cx.packs, a)
                            || pack_answer(cx.packs, a, l).is_some();
                    }
                    match detectors(a, l) {
                        Answer::Exact(kinds) => !kinds.contains(&DetectorKind::Lexical),
                        Answer::NotApplicable => true,
                        _ => false,
                    }
                })
            });
            if may_owned || unseen || !covered {
                tracing::debug!(node = %e.anchor, atom = %g.atom, may_owned, unseen, covered, "grant not judged: absence is not Exact");
                cells.push(cell_of(Cell::Unknown));
                continue;
            }
            cells.push(cell_of(Cell::DeclaredUnused));
        }
    }
    tracing::debug!(cells = cells.len(), "grant matrix cells");
    cells
}

/// The files of every unit the node `anchor` surely owns, and whether any unit is only possibly its.
pub(crate) fn owned_files<'a>(cx: &'a Cx<'_>, anchor: &str) -> (BTreeSet<&'a str>, bool) {
    let mut files: BTreeSet<&str> = BTreeSet::new();
    let mut may_owned = false;
    for uo in cx.owners.units.values() {
        match &uo.merged.owner {
            Owner::Must(n) if n.as_str() == anchor => {
                files.insert(uo.file.as_str());
            }
            Owner::May(ns) if ns.iter().any(|n| n.as_str() == anchor) => may_owned = true,
            _ => {}
        }
    }
    (files, may_owned)
}

/// The template excuses of the model with their `for` selectors resolved to the files they cover.
fn template_excuses(cx: &Cx<'_>) -> Vec<Excuse> {
    let mut out = Vec::new();
    for e in cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Template)
    {
        for x in &e.excuses {
            let files: BTreeSet<String> = gob_walk::select_files(&x.selector, &cx.code.walk)
                .into_iter()
                .map(|m| m.path)
                .collect();
            tracing::debug!(template = %e.anchor, atom = %x.atom, files = files.len(), "template excuse resolved");
            out.push(Excuse {
                template: e.anchor.clone(),
                atom: gob_ir::registry::canonical(&x.atom)
                    .unwrap_or(&x.atom)
                    .to_owned(),
                files,
                because: x.because.clone(),
            });
        }
    }
    out
}

/// The matrix view of `u`: certain only when `certain` holds and the use itself is certain.
fn use_site(u: &Use, certain: bool) -> UseSite {
    UseSite {
        atom: u.atom.clone(),
        file: u.file.clone(),
        site: u.site(),
        certain: certain && u.certain,
    }
}

/// True when some template excuse covers the atom of `u` at its file (the use is CAP004's, not CAP001's).
fn is_excused(excuses: &[Excuse], u: &Use) -> bool {
    !excuses.is_empty() && !excuse::cap004("", &[use_site(u, true)], excuses).is_empty()
}

/// CAP004 (packs-and-plugins.md 6.7, binding.md 7.2 item 3): a template excuse never masks an
/// observed use. A certain Must-owned use in excused code is an Error; a May use (unresolved
/// receiver, or code owned only at May) is Unresolved, since an excuse is not evidence of absence.
fn cap004(cx: &Cx<'_>, uses: &Uses, excuses: &[Excuse], out: &mut Output) {
    out.count("CAP004", excuses.len());
    if excuses.is_empty() {
        return;
    }
    for e in cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node && !e.external && e.owns_code())
    {
        for (set, must) in [(&uses.lo, true), (&uses.hi, false)] {
            let Some(found) = set.get(&e.anchor) else {
                continue;
            };
            let sites: Vec<UseSite> = found.iter().map(|u| use_site(u, must)).collect();
            for c in excuse::cap004(&e.anchor, &sites, excuses) {
                let list = c
                    .sites
                    .iter()
                    .take(EXAMPLES)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("; ");
                let what = format!(
                    "`{}` uses `{}` in code a template excuse covers (because \"{}\"); an excuse never masks an observed use: {list}",
                    c.node, c.atom, c.because
                );
                // The same gate CAP001 applies: an excuse never downgrades an Unresolved.
                let low = cx.unknown_gates(e);
                if c.certain {
                    let anchor = format!("cap/{}/{}/excused", c.node, c.atom);
                    out.fire("CAP004", Severity::Error, what, &anchor, None);
                } else if must {
                    let anchor = format!("cap/{}/{}/excused/receiver", c.node, c.atom);
                    emit_unresolved(
                        out,
                        low,
                        "CAP004",
                        Reason::UnresolvedEdge,
                        &what,
                        &anchor,
                        None,
                    );
                } else {
                    let anchor = format!("cap/{}/{}/excused/may", c.node, c.atom);
                    emit_unresolved(
                        out,
                        low,
                        "CAP004",
                        Reason::MayOnlyOwner,
                        &what,
                        &anchor,
                        None,
                    );
                }
            }
        }
    }
}

/// The `may` grants of every code-owning node with their scope resolved to files: the grant's `at`
/// selection, or every file the node owns (Must or May).
fn grant_scopes(cx: &Cx<'_>) -> Vec<GrantScope> {
    let mut out = Vec::new();
    for e in cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node && !e.external && e.owns_code())
    {
        if e.grants.is_empty() {
            continue;
        }
        let owned: BTreeSet<String> = cx
            .owners
            .units
            .values()
            .filter(|uo| match &uo.merged.owner {
                Owner::Must(n) => n.as_str() == e.anchor,
                Owner::May(ns) => ns.iter().any(|n| n.as_str() == e.anchor),
                _ => false,
            })
            .map(|uo| uo.file.clone())
            .collect();
        for g in &e.grants {
            let files = match &g.at {
                Some(sel) => gob_walk::select_files(sel, &cx.code.walk)
                    .into_iter()
                    .map(|m| m.path)
                    .collect(),
                None => owned.clone(),
            };
            out.push(GrantScope {
                node: e.anchor.clone(),
                atom: gob_ir::registry::canonical(&g.atom)
                    .unwrap_or(&g.atom)
                    .to_owned(),
                written: g.written.clone(),
                files,
            });
        }
    }
    out
}

/// SYS012 (binding.md 6.12): a template excuse whose atom and files overlap a node's `may` grant.
/// Model facts only, so it is always Exact and never Unresolved.
fn sys012(cx: &Cx<'_>, excuses: &[Excuse], out: &mut Output) {
    out.count("SYS012", excuses.len());
    if excuses.is_empty() {
        return;
    }
    for c in excuse::sys012(excuses, &grant_scopes(cx)) {
        let what = format!(
            "template `{}` excuses `{}` but `{}` grants `{}` over overlapping code; the excuse says the atom does not apply there and the grant says it may be used: remove one",
            c.template, c.excused, c.node, c.written
        );
        let anchor = format!("cap/{}/{}/{}/excuse-grant", c.template, c.excused, c.node);
        out.fire("SYS012", Severity::Error, what, &anchor, None);
    }
}

fn cap002(cx: &Cx<'_>, uses: &Uses, today: gob_time::Day, out: &mut Output) {
    let cells = grant_cells_with(cx, uses, out);
    out.cells.extend(cells.iter().cloned());
    for c in cells {
        if c.cell != Cell::DeclaredUnused {
            continue;
        }
        let Some(e) = cx.model.entities.values().find(|e| e.anchor == c.node) else {
            continue;
        };
        if crate::model::silenced(e, "CAP002", &c.atom, None, today) {
            continue;
        }
        out.fire(
            "CAP002",
            Severity::Error,
            format!(
                "`{}` grants `{}` but no use of it is observed in the code it owns",
                c.node, c.written
            ),
            &format!("cap/{}/{}", c.node, c.atom),
            Some((c.file.as_str(), c.span)),
        );
    }
}

/// Extensions of opaque (adapter-less) files that are executable code, so a node owning them is
/// not measured: shell, scripting and compiled languages without a capability detector. Batch
/// (`bat`, `cmd`) has its adapter and scanner (ticket 01MA1338J7JJFF79BJ63K9ATQF), so it is not
/// listed; a `.bat` / `.cmd` file is never opaque.
// frob:ticket 01MA1338J7JJFF79BJ63K9ATQF
const UNMEASURED_EXTS: &[&str] = &[
    "zsh", "fish", "ksh", "ps1", "rb", "go", "java", "kt", "php", "pl", "lua", "swift", "c", "cc",
    "cpp", "h", "hpp", "scala", "ex", "exs", "r", "dart",
];

// frob:ticket 01M9PZ0G7T8PVAJJVS1YQ9RNCE
/// Extensions of opaque files that are data, documents or media, never executed: they are neither
/// measured nor reported. Any other unlisted extension is reported by name.
const DATA_EXTS: &[&str] = &[
    "json",
    "jsonc",
    "json5",
    "yml",
    "yaml",
    "toml",
    "md",
    "markdown",
    "txt",
    "lock",
    "csv",
    "tsv",
    "xml",
    "html",
    "htm",
    "css",
    "svg",
    "png",
    "jpg",
    "jpeg",
    "gif",
    "ico",
    "webp",
    "ini",
    "cfg",
    "conf",
    "env",
    "proto",
    "sql",
    "snap",
    "log",
    "pdf",
    "map",
    "webmanifest",
    "gitignore",
    "gitattributes",
    "editorconfig",
    "license",
    "rst",
    "tex",
    "err",
    "out",
    "stdout",
    "stderr",
    "plan",
    "golden",
    "expected",
    // Fonts, allowlists, proptest seeds, rule-pack text, TLA+ specs and Lean proofs: read, never run.
    "ttf",
    "allow",
    "proptest-regressions",
    "grl",
    "tla",
    "lean",
];

/// True when `path` has no extension or one of [`DATA_EXTS`].
// frob:ticket 01M99N5RVSYBH8FXY67EWBX1Q8
pub(crate) fn is_data_ext(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .and_then(gob_path::exact_text)
        .is_none_or(|e| DATA_EXTS.contains(&e.to_ascii_lowercase().as_str()))
}

/// True when `f` is a readable opaque file with a data extension, which holds nothing executable.
// frob:ticket 01M9ME7M3DWVZN562GYQM0E10R
pub(crate) fn is_data_file(f: &crate::code::CodeFile) -> bool {
    f.is_opaque() && !f.unreadable && unmeasured_tag(f).is_none()
}

// frob:ticket 01MA0EK0F7MTRYY6PHKJJFRS14
/// Adapter languages whose files are executable but that carry no capability detector rows.
/// PowerShell has its scanner and detector row, so it is measured.
const UNMEASURED_ADAPTERS: &[&str] = &["dockerfile", "github-actions"];

/// True for a Go module manifest (`go.mod`, `go.sum`, `go.work`): dependency data, not code, even
/// though its extension (`mod`) is unlisted.
// frob:ticket 01M9N1MB9KXQ0RHCGMDK1Z0X8X
fn is_go_manifest(path: &str) -> bool {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    matches!(name, "go.mod" | "go.sum" | "go.work" | "go.work.sum")
}

/// The unmeasured-language tag of `f` (`shell`, `dockerfile`, ...), or `None` when the file is
/// data or its language has detectors.
// frob:ticket 01M99N5RVSYBH8FXY67EWBX1Q8
// frob:ticket 01M9N1MB9KXQ0RHCGMDK1Z0X8X
fn unmeasured_tag(f: &crate::code::CodeFile) -> Option<String> {
    if gob_symbols::is_workflow_path(&f.path) {
        return Some("github-actions".to_owned());
    }
    if f.language == crate::code::OPAQUE {
        if gob_symbols::is_dockerfile_path(&f.path) {
            return Some("dockerfile".to_owned());
        }
        if is_go_manifest(&f.path) {
            return None;
        }
        let gob_walk::LanguageHint::Other(ext) = &f.hint else {
            return None;
        };
        // A listed extension is known code; an unlisted one that is not data is unknown, so it is
        // named rather than assumed harmless.
        let known = UNMEASURED_EXTS.contains(&ext.as_str());
        let data = ext.is_empty() || DATA_EXTS.contains(&ext.as_str());
        return (known || !data).then(|| ext.clone());
    }
    UNMEASURED_ADAPTERS
        .contains(&f.language.as_str())
        .then(|| f.language.clone())
}

/// True when no registered atom or enabled pack detects anything in `lang` (every answer Unknown).
fn lang_has_no_detector(cx: &Cx<'_>, lang: &str) -> bool {
    let registered = gob_ir::registry::atoms()
        .iter()
        .all(|a| matches!(gob_ir::registry::detectors(a.name, lang), Answer::Unknown));
    registered
        && !cx
            .packs
            .values()
            .any(|p| p.detectors.iter().any(|d| d.lang == lang))
}

/// One Unresolved per node (ticket 01M5XNNHET0VW6RFJAF0QH7RRS) that owns executable code in a
/// language with no capability detector at all: its uses cannot be judged, so the node must not
/// read as clean. The message names the languages and every atom left unknown.
// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
fn cap_no_detector(cx: &Cx<'_>, today: gob_time::Day, out: &mut Output) {
    for e in cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node && !e.external && e.owns_code())
    {
        let mut langs: BTreeSet<String> = BTreeSet::new();
        for uo in cx.owners.units.values() {
            let Owner::Must(n) = &uo.merged.owner else {
                continue;
            };
            if n.as_str() != e.anchor {
                continue;
            }
            let Some(f) = cx.code.file(uo.file.as_str()) else {
                continue;
            };
            // frob:ticket 01M9QTR45AEB94EHD9HBD14EVM
            let tag = unmeasured_tag(f).filter(|_| lang_has_no_detector(cx, lang_of(f)));
            if let Some(t) = tag {
                langs.insert(t);
            }
        }
        if langs.is_empty() {
            continue;
        }
        let mut atoms: BTreeSet<String> = gob_ir::registry::atoms()
            .iter()
            .filter(|a| !a.detectors.is_empty())
            .map(|a| a.name.to_owned())
            .collect();
        for p in cx.packs.values() {
            atoms.extend(
                p.atoms
                    .iter()
                    .filter(|a| !is_pack_parent(cx.packs, a))
                    .cloned(),
            );
        }
        let names = atoms.iter().cloned().collect::<Vec<_>>().join(", ");
        // frob:ticket 01M9X0DX1SX4THQS1FKY9WYNG1
        // One finding per node and language, so an `accept` names one language and a new language
        // is a new finding.
        for lang in langs {
            if crate::model::silenced_undecided(e, "CAP001", "*", None, today, "no-detector") {
                continue;
            }
            tracing::warn!(node = %e.anchor, %lang, "node owns code in a language with no capability detector");
            // frob:ticket 01M9P4T6D0F8QN8H54HZY40A1E
            // gates under `error` and `trusted-exempt`: an unscanned language must not exit 0
            emit_unresolved(
                out,
                cx.unowned_unknown_gates(),
                "CAP001",
                Reason::NoDetector,
                &format!(
                    "`{}` owns {lang} code but no capability detector covers that language (no-detector); its use of {names} is unknown, not clean{}",
                    e.anchor,
                    pass_hint(Reason::NoDetector, "*")
                ),
                &format!("cap/{}/no-detector/{lang}", e.anchor),
                Some((e.file.as_str(), (e.span.start, e.span.end))),
            );
        }
    }
}

// frob:ticket 01M9P4T6D0F8QN8H54HZY40A1E
/// True when the HTML `src` holds a `<script>` element with a non-empty body whose `type` is
/// absent or names JavaScript, a module or TypeScript: code no capability detector reads. Found by
/// parsing the markup, never by spelling.
fn html_has_inline_script(src: &str) -> bool {
    use gob_languages::{Language, ParseLimits, ParseResult, parse};
    let ParseResult::Parsed(tree) = parse(Language::Html, src, &ParseLimits::default()) else {
        return false;
    };
    let text = tree.text.clone();
    let mut stack = vec![tree.root()];
    while let Some(n) = stack.pop() {
        if n.kind() == "script_element" {
            let mut cur = n.walk();
            let kids: Vec<_> = n.children(&mut cur).collect();
            let has_body = kids
                .iter()
                .any(|c| c.kind() == "raw_text" && !c.byte_range().is_empty());
            let ty = kids
                .iter()
                .filter(|c| c.kind() == "start_tag")
                .flat_map(|t| {
                    let mut w = t.walk();
                    t.children(&mut w).collect::<Vec<_>>()
                })
                .filter(|a| a.kind() == "attribute")
                .find_map(|a| {
                    let raw = text.get(a.byte_range())?;
                    let (k, v) = raw.split_once('=')?;
                    k.trim()
                        .eq_ignore_ascii_case("type")
                        .then(|| v.trim().trim_matches(['"', '\'']).to_ascii_lowercase())
                });
            let code = ty.is_none_or(|t| {
                t.is_empty()
                    || t == "module"
                    || t.contains("javascript")
                    || t.contains("ecmascript")
                    || t.contains("typescript")
            });
            if has_body && code {
                return true;
            }
            continue;
        }
        let mut cur = n.walk();
        stack.extend(n.children(&mut cur));
    }
    false
}

// frob:ticket 01M9P4T6D0F8QN8H54HZY40A1E
// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
/// One required Unresolved per node file holding an inline `<script>`: the script body is code
/// the capability scan does not read, so the node must not read as clean.
fn cap_inline_script(cx: &Cx<'_>, today: gob_time::Day, out: &mut Output) {
    for e in cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node && !e.external && e.owns_code())
    {
        let mut files: BTreeSet<&str> = BTreeSet::new();
        for uo in cx.owners.units.values() {
            let Owner::Must(n) = &uo.merged.owner else {
                continue;
            };
            if n.as_str() == e.anchor {
                files.insert(uo.file.as_str());
            }
        }
        for path in files {
            let Some(f) = cx.code.file(path) else {
                continue;
            };
            if f.language != "html" || !f.source().is_some_and(|s| html_has_inline_script(&s)) {
                continue;
            }
            if crate::model::silenced_undecided(
                e,
                "CAP001",
                "*",
                Some((path, &[])),
                today,
                "no-detector",
            ) {
                continue;
            }
            tracing::warn!(node = %e.anchor, file = path, "inline script is not scanned");
            emit_unresolved(
                out,
                cx.unowned_unknown_gates(),
                "CAP001",
                Reason::NoDetector,
                &format!(
                    "`{}` owns `{path}` with an inline `<script>` that no capability detector reads (inline-script); its uses are unknown, not clean{}",
                    e.anchor,
                    pass_hint(Reason::NoDetector, "*")
                ),
                &format!("cap/{}/inline-script/{path}", e.anchor),
                Some((path, (0, 0))),
            );
        }
    }
}

/// One Unresolved per owned file of a detector language that did not read or parse cleanly: the
/// uses in the unseen part are unknown, not absent (a parse failure never reads as clean).
// frob:ticket 01M9X0DX1SX4THQS1FKY9WYNG1
fn cap_unparsed(cx: &Cx<'_>, today: gob_time::Day, out: &mut Output) {
    for e in cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node && !e.external && e.owns_code())
    {
        let mut files: BTreeSet<&str> = BTreeSet::new();
        for uo in cx.owners.units.values() {
            let Owner::Must(n) = &uo.merged.owner else {
                continue;
            };
            if n.as_str() == e.anchor {
                files.insert(uo.file.as_str());
            }
        }
        for path in files {
            let Some(f) = cx.code.file(path) else {
                continue;
            };
            // `unreadable` is a read or fold failure; `has_unseen` also counts unexpanded macro
            // regions, which the per-use findings already report.
            if f.is_opaque() || !f.unreadable {
                continue;
            }
            if crate::model::silenced_undecided(
                e,
                "CAP001",
                "*",
                Some((path, &[])),
                today,
                "unseen-remainder",
            ) {
                continue;
            }
            tracing::warn!(node = %e.anchor, file = path, "owned file did not parse cleanly");
            emit_unresolved(
                out,
                cx.unknown_gates(e),
                "CAP001",
                Reason::UnseenRemainder,
                &format!(
                    "`{}` owns `{path}`, which did not parse cleanly (unseen-remainder); the capability uses in the unread part are unknown, not clean; fix the syntax, or `accept CAP001 for * owner=... until=... because=... reason=\"unseen-remainder\"`",
                    e.anchor
                ),
                &format!("cap/{}/unparsed/{path}", e.anchor),
                Some((path, (0, 0))),
            );
        }
    }
}

/// True when granting `grant` reaches `forbidden`: equal, narrower (`fs.write` under `fs`) or a
/// parent (`fs` covers `fs.write`), after alias canonicalisation.
// frob:ticket 01M5XNNJMSCGPFS84V3PZQKTNC
fn atom_reaches(grant: &str, forbidden: &str) -> bool {
    let g = gob_ir::registry::canonical(grant).unwrap_or(grant);
    let f = gob_ir::registry::canonical(forbidden).unwrap_or(forbidden);
    let within = |inner: &str, outer: &str| {
        inner == outer
            || inner
                .strip_prefix(outer)
                .is_some_and(|r| r.starts_with('.'))
    };
    within(g, f) || within(f, g)
}

/// The atoms whose use changes state outside the process (step-properties.md 4: `store.write`, `fs.write`, `net.connect`,
/// `process.spawn`). `net.connect` carries no read or write effect yet, so every connection counts (fail closed); the
/// `db` vocabulary is the store: an unrefined `db` use and the `db.exec`, `db.ddl` and `db.admin` refinements write.
const STATE_CHANGING: &[&str] = &[
    "store.write",
    "fs.write",
    "net.connect",
    "process.spawn",
    "db.exec",
    "db.ddl",
    "db.admin",
];

/// True when a use of `atom` may change state: a state-changing atom, an unrefined `db` use, or a stand-in for an
/// effect nothing decides (`unbounded-effect/...`), which fails closed.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
// frob:ticket 01MA7668AFTXSQX5JPG4QAHTQG
pub(crate) fn may_change_state(atom: &str) -> bool {
    let a = gob_ir::registry::canonical(atom).unwrap_or(atom);
    a == "db"
        || a.starts_with("unbounded-effect/")
        || STATE_CHANGING.iter().any(|s| atom_within(a, s))
}

/// True when `callee` is a file or directory removal of the `fs.write` family (`os.remove`, `shutil.rmtree`,
/// `Path.unlink`, `fs::remove_file`, ..): a delete of something the model cannot tie to a node (language-v2 L16).
///
/// Such a use carries no table, so a bound one leaves the erasing scenario's summary open (a required Unresolved)
/// and never answers a node.
// frob:ticket 01MACRJ7C10GMSW16V2DVHQGQF
fn is_file_removal(atom: &str, callee: &str) -> bool {
    const REMOVALS: &[&str] = &[
        "remove",
        "unlink",
        "rmdir",
        "rmtree",
        "removedirs",
        "remove_file",
        "remove_dir",
        "remove_dir_all",
    ];
    let a = gob_ir::registry::canonical(atom).unwrap_or(atom);
    let last = callee.rsplit(['.', ':']).next().unwrap_or(callee);
    a == "fs.write" && REMOVALS.contains(&last)
}

/// The tables each unit deletes from, and whether the delete is surely the unit's own (a Must owner, a resolved receiver).
///
/// A delete in code a May owner or no node owns is `must = false`: it never answers, and a reach that meets one is open.
// frob:ticket 01MACRJ7C10GMSW16V2DVHQGQF
fn delete_units(uses: &Uses) -> BTreeMap<String, Vec<crate::eval::Deleted>> {
    let mut out: BTreeMap<String, Vec<crate::eval::Deleted>> = BTreeMap::new();
    let mut add = |u: &Use, owned: bool| {
        if !u.delete {
            return;
        }
        let table = u
            .arg
            .as_deref()
            .and_then(|a| a.split_once(':'))
            .map(|(_, t)| t.to_owned());
        out.entry(u.unit.clone())
            .or_default()
            .push(crate::eval::Deleted {
                table,
                must: owned && u.certain,
            });
    };
    for u in uses.lo.values().flatten() {
        add(u, true);
    }
    for u in uses
        .hi
        .values()
        .flatten()
        .chain(&uses.unowned)
        .chain(&uses.unseen)
    {
        add(u, false);
    }
    out
}

/// Every unit, owned or not, that holds a use that may change state.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
fn write_units(uses: &Uses) -> BTreeSet<String> {
    let owned = uses.lo.values().chain(uses.hi.values()).flatten();
    let rest = uses.unowned.iter().chain(uses.unseen.iter());
    owned
        .chain(rest)
        .filter(|u| may_change_state(&u.atom))
        .map(|u| u.unit.clone())
        .collect()
}

/// True when the observed atom `used` is the forbidden atom or a child of it (`net` forbids `net.connect`).
// frob:ticket 01M5XNNJQN463MG3PT8NBEC70D
fn atom_within(used: &str, forbidden: &str) -> bool {
    let u = gob_ir::registry::canonical(used).unwrap_or(used);
    let f = gob_ir::registry::canonical(forbidden).unwrap_or(forbidden);
    u == f || u.strip_prefix(f).is_some_and(|r| r.starts_with('.'))
}

/// The `Judgement` of the use against the argument list of a never claim: no list matches every
/// use; otherwise any matching argument is `Match`, and an unfoldable argument is `Unknown`.
// frob:ticket 01M6QA50DV05MDS2GRDYHEHVFH
fn never_arg(packs: &BTreeMap<String, PackPin>, args: &[String], u: &Use) -> Judgement {
    if args.is_empty() {
        return Judgement::Match;
    }
    let (Some(kind), Some(obs)) = (use_arg_kind(packs, &u.atom), u.arg.as_deref()) else {
        return Judgement::Unknown;
    };
    let mut out = Judgement::NoMatch;
    for a in args {
        match judge(kind, a, obs) {
            Judgement::Match => return Judgement::Match,
            Judgement::Unknown => out = Judgement::Unknown,
            Judgement::NoMatch => {}
        }
    }
    out
}

/// Count the claims with a carve-out as the subjects of CLAIM006.
// frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH
fn count_carved(claims: &[&crate::model::Entity], out: &mut Output) {
    let carved = claims
        .iter()
        .filter(|e| e.never.as_ref().is_some_and(|n| n.carved))
        .count();
    out.count("CLAIM006", carved);
}

/// CLAIM004: `claim never NODE uses ATOM` is refuted by an observed use, direct or carried through
/// callees (the carried use names the call path in its callee). A certain Must-owned use is an
/// Error; a May-owned or receiver-unresolved use is Unresolved, since absence is not shown.
// frob:ticket 01M5XNNJQN463MG3PT8NBEC70D
// frob:ticket 01M9YZXE032QP5Q57MCE3A5Y0N
// frob:ticket 01MA2BYCK3VSK9WM3CQ223JRPM
fn claim004(cx: &Cx<'_>, uses: &Uses, out: &mut Output) {
    let claims: Vec<&crate::model::Entity> = cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Claim && e.never.is_some())
        .collect();
    out.count("CLAIM004", claims.len());
    count_carved(&claims, out);
    // The snapshot's completeness facts are the same for every claim: build them at most once.
    let mut scope: Option<grimble_model::completeness::ScopeFacts> = None;
    for e in claims {
        let Some(nv) = &e.never else { continue };
        let mut hit_any = false;
        // the uses the `except via` carve-out excuses, split by whether the carve-out surely needs them
        let (mut needed, mut maybe_needed) = (false, false);
        for (set, must) in [(&uses.lo, true), (&uses.hi, false)] {
            let Some(found) = set.get(&nv.node) else {
                continue;
            };
            let mut hits: Vec<&Use> = Vec::new();
            let mut matched = false;
            for u in found.iter().filter(|u| atom_within(&u.atom, &nv.atom)) {
                let judged = never_arg(cx.packs, &nv.args, u);
                if judged != Judgement::NoMatch
                    && nv.except_via.as_ref().is_some_and(|s| carved_by(s, u))
                {
                    // allowed route: never a hit, and the carve-out is needed only by a certain,
                    // surely matching use from Must-owned code
                    if must && u.certain && judged == Judgement::Match {
                        needed = true;
                    } else {
                        maybe_needed = true;
                    }
                    continue;
                }
                match judged {
                    Judgement::NoMatch => {}
                    Judgement::Match => {
                        matched |= u.certain;
                        hits.push(u);
                    }
                    Judgement::Unknown => hits.push(u),
                }
            }
            if hits.is_empty() {
                continue;
            }
            hit_any = true;
            // an argument that could not be decided never refutes: the use is Unresolved
            let certain = must && (nv.args.is_empty() || matched) && hits.iter().any(|u| u.certain);
            let list = hits
                .iter()
                .take(EXAMPLES)
                .map(|u| u.site())
                .collect::<Vec<_>>()
                .join("; ");
            let route = if nv.carved {
                " outside its `except via` route"
            } else {
                ""
            };
            let what = format!(
                "`{}` is claimed to never use `{}`{route}, but owned code does: {list}",
                nv.node, nv.written
            );
            tracing::info!(claim = %e.anchor, node = %nv.node, certain, hits = hits.len(), "never claim refuted");
            if certain {
                let anchor = format!("{}/never", e.anchor);
                out.fire("CLAIM004", Severity::Error, what, &anchor, None);
            } else if must {
                let anchor = format!("{}/never/receiver", e.anchor);
                // frob:ticket 01M9X0DX1SX4THQS1FKY9WYNG1
                emit_unresolved(
                    out,
                    cx.unowned_unknown_gates(),
                    "CLAIM004",
                    Reason::UnresolvedEdge,
                    &what,
                    &anchor,
                    None,
                );
            } else {
                let anchor = format!("{}/never/may", e.anchor);
                emit_unresolved(
                    out,
                    cx.unowned_unknown_gates(),
                    "CLAIM004",
                    Reason::MayOnlyOwner,
                    &what,
                    &anchor,
                    None,
                );
            }
        }
        if nv.carved && nv.except_via.is_some() && !needed {
            carve_unused(cx, e, nv, maybe_needed, out);
        }
        if !hit_any {
            // code-proofs.md section 6: silence is not a proof. The certificate stays open until
            // the slices compute its premises, so the claim owes its evidence as class C.
            // frob:ticket 01M9YWFADKKEPWXS5JFC4DGNK3
            let facts = scope.get_or_insert_with(|| crate::proof_facts::scope_facts(cx));
            let cert = crate::proof_facts::never_certificate(cx, facts, &nv.node);
            debug_assert!(cert.proven().is_none(), "P4 and P6 have no fact kind yet");
            tracing::info!(claim = %e.anchor, node = %nv.node, "{}", cert.observation_note("use"));
            out.never_certs.push((nv.node.clone(), cert));
        }
    }
}

/// CLAIM006 (X4 `carve-unused`): the `except via` of `never NODE uses ATOM ...` that no use needs.
/// Unresolved, never a pass, when a use that could need it is undecided (a May use, an argument that
/// does not fold) or the node owns a file no adapter reads.
// frob:ticket 01MA5FD2PHKHJ16BG6P2KZ1ZSH
fn carve_unused(
    cx: &Cx<'_>,
    e: &crate::model::Entity,
    nv: &crate::model::NeverClaim,
    maybe_needed: bool,
    out: &mut Output,
) {
    let what = format!(
        "`never {} uses {} except via ...`: {}",
        nv.node,
        nv.written,
        if maybe_needed {
            "a use inside the carve-out is not known to be certain, so the carve-out is not known to be unneeded"
        } else if crate::crossing::has_blind_file(cx, &nv.node) {
            "the node owns a file no adapter reads, which could use the atom inside the carve-out, so the carve-out is not known to be unneeded"
        } else {
            "no use of the atom sits inside the carve-out; drop `except via` (the claim then says what it means), or point it at the symbols that do the work"
        }
    );
    let anchor = format!("{}/never/carve", e.anchor);
    tracing::info!(claim = %e.anchor, node = %nv.node, maybe_needed, "never claim carve-out unused");
    if maybe_needed || crate::crossing::has_blind_file(cx, &nv.node) {
        emit_unresolved(
            out,
            cx.unowned_unknown_gates(),
            "CLAIM006",
            Reason::UnresolvedEdge,
            &what,
            &anchor,
            None,
        );
    } else {
        out.fire("CLAIM006", Severity::Error, what, &anchor, None);
    }
}

/// CAP006: a `may` grant on a node whose trust is at or below a declared ceiling forbids it.
// frob:ticket 01M5XNNJMSCGPFS84V3PZQKTNC
fn cap006(cx: &Cx<'_>, out: &mut Output) {
    use grimble_model::fold::TRUST_LEVELS;
    let rank = |l: &str| TRUST_LEVELS.iter().position(|t| *t == l);
    for e in cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node)
    {
        let Some(node_rank) = e.trust.as_deref().and_then(rank) else {
            continue;
        };
        out.count("CAP006", e.grants.len());
        for g in &e.grants {
            for c in &cx.model.ceilings {
                let Some(level) = rank(&c.level) else {
                    tracing::warn!(level = %c.level, "ceiling names an unknown trust level; ignored");
                    continue;
                };
                if node_rank > level {
                    continue;
                }
                let Some(hit) = c.atoms.iter().find(|a| atom_reaches(&g.atom, a)) else {
                    continue;
                };
                let trust = e.trust.as_deref().unwrap_or_default();
                tracing::info!(node = %e.anchor, atom = %g.written, ceiling = %c.level, "grant exceeds ceiling");
                out.fire(
                    "CAP006",
                    Severity::Error,
                    format!(
                        "`may {}` on {trust} node `{}` exceeds the `ceiling {} forbids {hit}` declared in {}",
                        g.written, e.anchor, c.level, c.file
                    ),
                    &format!("cap/{}/ceiling/{}", e.anchor, g.written),
                    Some((g.file.as_str(), (g.span.start, g.span.end))),
                );
            }
        }
    }
}

/// Why CAP007 has no subject: no `may` grant carries an `until=` date.
pub fn cap007_inapplicable(model: &crate::model::Model) -> Option<&'static str> {
    let any = model.entities.values().any(|e| {
        e.kind == EntityKind::Node
            && (e.grants.iter().any(|g| g.until.is_some()) || !e.cap_exceptions.is_empty())
    });
    (!any).then_some(
        "no `may` grant or `accept` carries an `until=` date or `ticket=`, so none can expire",
    )
}

/// Why CAP009 has no subject: no node carries a CAP001 or CAP002 `accept`.
// frob:ticket 01M8MA2XQW5MY4JRABF39CKVKD
pub fn cap009_inapplicable(model: &crate::model::Model) -> Option<&'static str> {
    let any = model
        .entities
        .values()
        .any(|e| e.kind == EntityKind::Node && !e.cap_exceptions.is_empty());
    (!any).then_some("no node carries an `accept CAP001` or `accept CAP002`, so none can be unused")
}

/// CAP009: an `accept` of CAP001 or CAP002 that silenced nothing in this run; it is dead policy that hides drift.
/// An accept of an `unbounded-effect/arbitrary-execution` site never silences anything, and its
/// finding says it is never acceptable.
// frob:ticket 01M8MA2XQW5MY4JRABF39CKVKD
// frob:ticket 01MA0FFN61Z9JR680WMNXDP62M
fn cap009(cx: &Cx<'_>, today: gob_time::Day, out: &mut Output) {
    for e in cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node)
    {
        out.count("CAP009", e.cap_exceptions.len());
        for x in e
            .cap_exceptions
            .iter()
            .filter(|x| x.active(today) && !x.used())
        {
            tracing::debug!(node = %e.anchor, rule = %x.rule, atom = %x.written, "accept silenced nothing");
            let message = match x.refusal() {
                Some(why) => format!(
                    "`accept {} for {}` on `{}` silences nothing: {why}",
                    x.rule, x.written, e.anchor
                ),
                None => format!(
                    "`accept {} for {}` on `{}` silenced nothing; remove it, or fix its `for` or `at` so it names what it excuses",
                    x.rule, x.written, e.anchor
                ),
            };
            out.fire(
                "CAP009",
                Severity::Error,
                message,
                &format!("cap/{}/unused/{}/{}", e.anchor, x.rule, x.atom),
                Some((x.file.as_str(), (x.span.start, x.span.end))),
            );
        }
    }
}

/// CAP007: a `may` grant whose `until=` date has passed no longer covers anything.
// frob:ticket 01M5XNNJTK08K3CB98MCT14W34
fn cap007(cx: &Cx<'_>, day: gob_time::Day, out: &mut Output) {
    for e in cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node)
    {
        let dated: Vec<_> = e.grants.iter().filter(|g| g.until.is_some()).collect();
        out.count("CAP007", dated.len() + e.cap_exceptions.len());
        // frob:ticket 01M8MA2XQW5MY4JRABF39CKVKD
        for x in e.cap_exceptions.iter().filter(|x| !x.active(day)) {
            tracing::debug!(node = %e.anchor, rule = %x.rule, atom = %x.written, until = ?x.until, ticket = ?x.ticket, "accept no longer live");
            // frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
            let why = x
                .exit_problem(day)
                .unwrap_or_else(|| "has no live exit".to_owned());
            out.fire(
                "CAP007",
                Severity::Error,
                format!(
                    "`accept {} for {}` on `{}` {why}",
                    x.rule, x.written, e.anchor
                ),
                &format!("cap/{}/expired-accept/{}/{}", e.anchor, x.rule, x.atom),
                Some((x.file.as_str(), (x.span.start, x.span.end))),
            );
        }
        for g in dated.into_iter().filter(|g| g.expired(day)) {
            let until = g.until.as_deref().unwrap_or_default();
            tracing::debug!(node = %e.anchor, atom = %g.written, until, "grant expired");
            let why = if until.parse::<gob_time::Day>().is_ok() {
                format!("expired on {until}; renew the date or remove the grant")
            } else {
                format!(
                    "has an unreadable `until={until}`; write `until=YYYY-MM-DD` or remove the grant"
                )
            };
            out.fire(
                "CAP007",
                Severity::Error,
                format!("`may {}` on `{}` {why}", g.written, e.anchor),
                &format!("cap/{}/expired/{}", e.anchor, g.written),
                Some((g.file.as_str(), (g.span.start, g.span.end))),
            );
        }
    }
}

/// Per-node counts of every capability matrix cell (`uses`, `denied`, `excused`, ...) into
/// `out.matrix`, over all registered atoms and each language the node's owned files use.
// frob:ticket 01M5MD33MEXJ5AW3WPKZ7G326G
fn matrix_counts(
    cx: &Cx<'_>,
    uses: &Uses,
    excuses: &[Excuse],
    today: gob_time::Day,
    out: &mut Output,
) {
    let atoms = gob_ir::registry::atoms();
    let atoms: Vec<&str> = atoms.iter().map(|a| a.name).collect();
    for e in cx
        .model
        .entities
        .values()
        .filter(|e| e.kind == EntityKind::Node && !e.external && e.owns_code())
    {
        let (files, _) = owned_files(cx, &e.anchor);
        let mut by_lang: BTreeMap<&str, NodeInput> = BTreeMap::new();
        for f in files.iter().filter_map(|f| cx.code.file(f)) {
            let input = by_lang
                .entry(f.language.as_str())
                .or_insert_with(|| NodeInput {
                    node: e.anchor.clone(),
                    lang: f.language.clone(),
                    grants: e
                        .grants
                        .iter()
                        .filter(|g| live(g, &f.path, node_profile(cx, e), today))
                        .map(|g| {
                            gob_ir::registry::canonical(&g.atom)
                                .unwrap_or(&g.atom)
                                .to_owned()
                        })
                        .collect(),
                    ..NodeInput::default()
                });
            input.excused.extend(
                excuses
                    .iter()
                    .filter(|x| x.files.contains(&f.path))
                    .map(|x| x.atom.clone()),
            );
        }
        let certain_uses = uses
            .lo
            .get(&e.anchor)
            .into_iter()
            .flatten()
            .filter(|u| u.certain);
        for u in certain_uses {
            if let Some(input) = cx
                .code
                .file(&u.file)
                .and_then(|c| by_lang.get_mut(c.language.as_str()))
            {
                input.uses.insert(u.atom.clone());
            }
        }
        let counts = out.matrix.entry(e.anchor.clone()).or_default();
        for input in by_lang.into_values() {
            let matrix = grimble_capabilities::build(&[input], &atoms);
            for cell in matrix.cells.values().flat_map(BTreeMap::values) {
                if *cell != Cell::NotApplicable {
                    *counts.entry(cell.as_str()).or_default() += 1;
                }
            }
        }
        tracing::debug!(node = %e.anchor, ?counts, "node matrix cell counts");
    }
}

// frob:ticket 01MB7FXD23X3Y0JWCT44RHCGXS
/// CAP001 over the observed uses and the notes about what bounds them.
fn judge_grants(
    cx: &Cx<'_>,
    uses: &Uses,
    excuses: &[Excuse],
    today: gob_time::Day,
    out: &mut Output,
) {
    crate::timed("cap001", || cap001(cx, uses, excuses, today, out));
    crate::timed("cap001-unowned", || cap001_unowned(cx, uses, out));
    silent::emit_bound_notes(cx, uses, out);
}

// frob:ticket 01MB7FXD23X3Y0JWCT44RHCGXS
/// The rules for files and scripts whose uses could not be observed.
fn judge_undetected(cx: &Cx<'_>, today: gob_time::Day, out: &mut Output) {
    crate::timed("cap-no-detector", || cap_no_detector(cx, today, out));
    crate::timed("cap-inline-script", || cap_inline_script(cx, today, out));
    crate::timed("cap-unparsed", || cap_unparsed(cx, today, out));
}

// frob:ticket 01MB7FXD23X3Y0JWCT44RHCGXS
/// CAP002, CAP004, SYS012 and the matrix counts over the observed uses.
fn judge_observed(
    cx: &Cx<'_>,
    uses: &Uses,
    excuses: &[Excuse],
    today: gob_time::Day,
    out: &mut Output,
) {
    crate::timed("cap002", || cap002(cx, uses, today, out));
    crate::timed("cap004", || cap004(cx, uses, excuses, out));
    sys012(cx, excuses, out);
    crate::timed("matrix", || matrix_counts(cx, uses, excuses, today, out));
}

// frob:ticket 01MB7FXD23X3Y0JWCT44RHCGXS
/// The capability rules that read the model alone: CAP006, CAP007 and CAP009.
fn judge_model_caps(cx: &Cx<'_>, today: gob_time::Day, out: &mut Output) {
    cap006(cx, out);
    crate::timed("cap007", || cap007(cx, today, out));
    crate::timed("cap009", || cap009(cx, today, out));
}

// frob:ticket 01MB7FXD23X3Y0JWCT44RHCGXS
/// CLAIM004 over the observed uses and CLAIM005 when the taint pass applies.
fn judge_claims(cx: &Cx<'_>, uses: &Uses, out: &mut Output) {
    crate::timed("claim004", || claim004(cx, uses, out));
    if taint::claim005_inapplicable(cx.model).is_none() {
        crate::timed("claim005", || taint::claim005(cx, out));
    }
}

/// Evaluate CAP001 and CAP002 over the observed uses and the node grants.
pub fn evaluate(cx: &Cx<'_>, out: &mut Output) {
    evaluate_on(
        cx,
        gob_time::Clock::today(&gob_time::SystemClock::pin()),
        out,
    );
}

/// [`evaluate`] on a day the caller pinned: one run judges every grant and exception on `today`.
// frob:ticket 01M8NH6R7M5EYWC9TX27K3K7WV
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
// frob:ticket 01MA2E24R5Y2B8N67XWZQT8J62
// frob:ticket 01MB7FXD23X3Y0JWCT44RHCGXS
pub fn evaluate_on(cx: &Cx<'_>, today: gob_time::Day, out: &mut Output) {
    let uses = crate::timed("observe", || observe(cx));
    out.writes = write_units(&uses);
    out.deletes = delete_units(&uses);
    let excuses = template_excuses(cx);
    judge_grants(cx, &uses, &excuses, today, out);
    judge_undetected(cx, today, out);
    judge_observed(cx, &uses, &excuses, today, out);
    judge_model_caps(cx, today, out);
    judge_claims(cx, &uses, out);
    tracing::info!(
        cap001 = out.subjects.get("CAP001").copied().unwrap_or(0),
        cap004 = out.subjects.get("CAP004").copied().unwrap_or(0),
        cap002 = out.subjects.get("CAP002").copied().unwrap_or(0),
        "CAP rules evaluated"
    );
}

#[cfg(test)]
mod walk_tests {
    use super::*;

    fn target(i: usize) -> CallTarget {
        ("src/a.rs".to_owned(), vec![format!("f{i}")])
    }

    // frob:ticket 01M6A73SAGJNKRZ6JHGYNRQJ09
    /// Expand chain node `t` of `n`: it uses itself and leads to the next node; counts the call.
    fn chain_expansion(expanded: &mut usize, t: &CallTarget, n: usize) -> Expansion {
        *expanded += 1;
        let i: usize = t.1[0][1..].parse().unwrap();
        Expansion {
            uses: vec![i],
            nexts: if i + 1 < n {
                vec![(target(i + 1), true)]
            } else {
                Vec::new()
            },
        }
    }

    /// Walks the closure of every chain target `edges` times; returns the total reached.
    fn drive_chain(walk: &mut Walk, expanded: &mut usize, n: usize, edges: usize) -> usize {
        let mut reached = 0usize;
        for _ in 0..edges {
            for i in 0..n {
                reached += walk
                    .closure(&target(i), true, &mut |t| chain_expansion(expanded, t, n))
                    .len();
            }
        }
        reached
    }

    // frob:tests crates/grimble-bind/src/caps.rs::propagate_cross_node
    /// A chain of N functions with many call edges into each: expansions stay linear in N.
    #[test]
    fn cross_node_walk_expands_each_target_once() {
        const N: usize = 200;
        const EDGES_PER_CALLEE: usize = 20;
        let mut expanded = 0usize;
        let mut walk = Walk::default();
        let reached = drive_chain(&mut walk, &mut expanded, N, EDGES_PER_CALLEE);
        // Every start still sees the whole tail of the chain ...
        assert_eq!(reached, EDGES_PER_CALLEE * N * (N + 1) / 2);
        // ... but each target is expanded once and each closure computed once, not once per edge.
        assert_eq!(expanded, N);
        assert_eq!(walk.expansions_computed, N);
        assert_eq!(walk.closures_computed, N);
    }
}

#[cfg(test)]
mod cell_tests {
    use super::*;

    fn names(ns: &[&str]) -> BTreeSet<gob_walk::EntityName> {
        ns.iter().map(|n| gob_walk::EntityName::from(*n)).collect()
    }

    // frob:tests crates/grimble-bind/src/caps.rs::OwnerTable.index
    // frob:tests crates/grimble-bind/src/caps.rs::OwnerTable.get
    /// Equal owners share one index and distinct owners get distinct ones, in first-seen order.
    #[test]
    fn the_owner_table_indexes_equal_owners_once() {
        let mut table = OwnerTable::default();
        let a = table.index(Owner::Must("a".into()));
        let b = table.index(Owner::Foreign);
        assert_eq!(table.index(Owner::Must("a".into())), a);
        assert_eq!(table.index(Owner::Foreign), b);
        assert_eq!((a, b), (0, 1));
        assert_eq!(table.get(a), &Owner::Must("a".into()));
    }

    // frob:tests crates/grimble-bind/src/caps.rs::owner_key
    /// Owners of different kinds or members never share a key, even over the same entity names.
    #[test]
    fn the_owner_key_separates_kinds_and_members() {
        let keys = [
            owner_key(&Owner::Must("a".into())),
            owner_key(&Owner::May(names(&["a"]))),
            owner_key(&Owner::Unknown(names(&["a"]))),
            owner_key(&Owner::May(names(&["a", "b"]))),
            owner_key(&Owner::May(names(&["ab"]))),
            owner_key(&Owner::Foreign),
        ];
        let distinct: BTreeSet<&String> = keys.iter().collect();
        assert_eq!(distinct.len(), keys.len(), "{keys:?}");
    }

    // frob:tests crates/grimble-bind/src/caps.rs::Sources.of
    /// A file's source is read once: a later change on disk is not seen, and a missing file stays unreadable.
    #[test]
    fn sources_are_read_once_per_file() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        // frob:accept LOG001 because="test fixture writes a temp source file, not log output"
        std::fs::write(dir.path().join("src/a.py"), "x = 1\n").unwrap();
        let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
        let code = crate::code::Code::build(dir.path(), &walked.files);
        let file = code.file("src/a.py").expect("indexed");
        let mut sources = Sources::default();
        assert_eq!(sources.of(file), Some("x = 1\n"));
        // frob:accept LOG001 because="test fixture rewrites a temp source file, not log output"
        std::fs::write(dir.path().join("src/a.py"), "x = 2\n").unwrap();
        assert_eq!(sources.of(file), Some("x = 1\n"));
    }

    // frob:ticket 01M6H40PZZE3V5ZA9DD3T6JNG5
    // frob:tests crates/grimble-bind/src/caps.rs::grant_cells
    /// A granted atom nothing uses yields one cell for that node and counts its CAP002 subjects.
    #[test]
    fn an_unused_grant_yields_one_cell_for_its_node() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        // frob:accept LOG001 because="test fixture writes a temp source file, not log output"
        std::fs::write(dir.path().join("src/a.py"), "def go():\n    return 1\n").unwrap();
        let text = "grimble = \"2\";\nmodule m;\nnode a : trusted {\n  owns \"src/**\";\n  may net.connect;\n}\n";
        let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
        let files = grimble_model::ModelFiles::new()
            .with_file("design/model.grmb", text.as_bytes().to_vec());
        let model = crate::model::load(&files);
        let code = crate::code::Code::build(dir.path(), &walked.files);
        let directives = crate::directives::scan(&code);
        let rel = crate::relation::build(&model, &code, &directives);
        let expand = crate::expand_files(&rel, &[], &code);
        let owners = crate::owner::build(&model.owner_inputs(), &code, &rel, &expand);
        let graph = gob_symbols::SymbolGraph::default();
        let cx = Cx {
            model: &model,
            code: &code,
            rel: &rel,
            owners: &owners,
            modeled: &[],
            strict: false,
            graph: &graph,
            ledger_dir: "tickets",
            profile: None,
            packs: &files.packs,
            pack_severity: &files.pack_severity,
            grant_ledger: None,
            unknowns: files.unknowns,
            crossing: std::sync::OnceLock::new(),
        };
        let mut out = Output::default();
        let cells = grant_cells(&cx, &mut out);
        assert_eq!(cells.len(), 1, "{cells:?}");
        assert_eq!(cells[0].atom, "net.connect");
        assert!(cells[0].node.ends_with('a'), "{}", cells[0].node);
        assert_eq!(out.subjects.get("CAP002"), Some(&1));
    }

    /// Runs CAP001 over one ungranted python file with the given `[packs.severity]` overrides.
    fn cap001_out(src: &str, sev: &[(&str, &str)]) -> Output {
        cap001_file_out("src/a.py", src, sev)
    }

    /// Runs CAP001 over one ungranted file at `rel` (under `src/`) with `[packs.severity]` overrides.
    fn cap001_file_out(rel: &str, src: &str, sev: &[(&str, &str)]) -> Output {
        cap001_files_out(&[(rel, src)], "", sev)
    }

    /// Runs CAP001 over ungranted `files` (path, source) of a node whose body also holds `extra` clauses.
    fn cap001_files_out(files: &[(&str, &str)], extra: &str, sev: &[(&str, &str)]) -> Output {
        cap001_trust_out("trusted", files, extra, sev)
    }

    /// Like [`cap001_files_out`] for a node declared at trust level `trust`.
    fn cap001_trust_out(
        trust: &str,
        files: &[(&str, &str)],
        extra: &str,
        sev: &[(&str, &str)],
    ) -> Output {
        cap001_on(trust, files, extra, sev, None)
    }

    /// Like [`cap001_trust_out`], judged on the pinned day `today` when given.
    pub(super) fn cap001_on(
        trust: &str,
        files: &[(&str, &str)],
        extra: &str,
        sev: &[(&str, &str)],
        today: Option<&str>,
    ) -> Output {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        for (rel, src) in files {
            // frob:accept LOG001 because="test fixture writes a temp source file, not log output"
            std::fs::write(dir.path().join(rel), src).unwrap();
        }
        let text = format!(
            "grimble = \"2\";\nmodule m;\nnode a : {trust} {{\n  owns \"src/**\";\n  {extra}\n}}\n"
        );
        let walked = gob_walk::walk(dir.path(), &gob_walk::WalkConfig::default()).unwrap();
        let severity = sev
            .iter()
            .map(|(a, l)| {
                (
                    (*a).to_owned(),
                    BTreeMap::from([("CAP001".to_owned(), (*l).to_owned())]),
                )
            })
            .collect();
        let files = grimble_model::ModelFiles::new()
            .with_file("design/model.grmb", text.as_bytes().to_vec())
            .with_pack_severity(severity);
        let model = crate::model::load(&files);
        let code = crate::code::Code::build(dir.path(), &walked.files);
        let directives = crate::directives::scan(&code);
        let rel = crate::relation::build(&model, &code, &directives);
        let expand = crate::expand_files(&rel, &[], &code);
        let owners = crate::owner::build(&model.owner_inputs(), &code, &rel, &expand);
        let graph = gob_symbols::SymbolGraph::default();
        let cx = Cx {
            model: &model,
            code: &code,
            rel: &rel,
            owners: &owners,
            modeled: &[],
            strict: false,
            graph: &graph,
            ledger_dir: "tickets",
            profile: None,
            packs: &files.packs,
            pack_severity: &files.pack_severity,
            grant_ledger: None,
            unknowns: files.unknowns,
            crossing: std::sync::OnceLock::new(),
        };
        let mut out = Output::default();
        match today {
            Some(d) => evaluate_on(&cx, d.parse().unwrap(), &mut out),
            None => evaluate(&cx, &mut out),
        }
        out
    }

    // frob:ticket 01M8NH6R7M5EYWC9TX27K3K7WV
    // frob:tests crates/grimble-bind/src/caps.rs::evaluate_on
    /// CAP001 (coverage) and CAP007 (expiry) judge a grant on the one day the run pinned.
    #[test]
    fn coverage_and_expiry_agree_on_the_pinned_day() {
        let src = "import subprocess

def go():
    subprocess.run([\"ls\"])
";
        let grant = "may process.spawn until=2020-01-01;";
        let count =
            |out: &Output, rule: &str| out.findings.iter().filter(|f| f.rule == rule).count();
        let before = cap001_on(
            "trusted",
            &[("src/a.py", src)],
            grant,
            &[],
            Some("2019-06-01"),
        );
        assert_eq!(count(&before, "CAP007"), 0, "{:?}", before.findings);
        assert_eq!(
            count(&before, "CAP001"),
            0,
            "live grant covers: {:?}",
            before.findings
        );
        let after = cap001_on(
            "trusted",
            &[("src/a.py", src)],
            grant,
            &[],
            Some("2021-06-01"),
        );
        assert_eq!(count(&after, "CAP007"), 1, "{:?}", after.findings);
        assert_eq!(
            count(&after, "CAP001"),
            1,
            "expired grant covers nothing: {:?}",
            after.findings
        );
    }

    // frob:ticket 01M8NH6S464BB5HKFBRFKEJJS6
    // frob:tests crates/grimble-bind/src/caps.rs::matrix_counts
    /// An expired grant does not declare its cell in the matrix summary.
    #[test]
    fn the_matrix_summary_skips_an_expired_grant() {
        let src = "import subprocess

def go():
    subprocess.run([\"ls\"])
";
        let cells = |today: &str| {
            let out = cap001_on(
                "trusted",
                &[("src/a.py", src)],
                "may process.spawn until=2020-01-01;",
                &[],
                Some(today),
            );
            out.matrix
                .values()
                .flat_map(|m| m.iter())
                .filter(|(k, _)| **k == "undeclared")
                .map(|(_, n)| *n)
                .sum::<usize>()
        };
        assert_eq!(cells("2019-06-01"), 0, "a live grant declares the cell");
        assert_eq!(
            cells("2021-06-01"),
            1,
            "an expired grant leaves it undeclared"
        );
    }

    /// The CAP001 findings of `out` with the given severity.
    fn cap001_of(out: &Output, sev: Severity) -> usize {
        out.findings
            .iter()
            .filter(|f| f.rule == "CAP001" && f.severity == sev)
            .count()
    }

    // frob:ticket 01M8MA2YN20NS2TT93C2A59NJG
    // frob:tests crates/grimble-bind/src/caps.rs::env_level
    /// An ungranted read of a secret-class variable below `trusted` is an Error, not the row's warn.
    #[test]
    fn a_secret_env_read_below_trusted_is_an_error() {
        let src = "import os\n\ndef go():\n    return os.environ[\"API_TOKEN\"]\n";
        for trust in ["foreign", "authenticated"] {
            let out = cap001_trust_out(trust, &[("src/a.py", src)], "", &[]);
            assert_eq!(
                cap001_of(&out, Severity::Error),
                1,
                "{trust}: {:?}",
                out.findings
            );
        }
    }

    // frob:ticket 01M8MA2YN20NS2TT93C2A59NJG
    // frob:tests crates/grimble-bind/src/caps.rs::env_level
    /// A read of the whole environment below `trusted` is an Error.
    #[test]
    fn a_whole_environment_read_below_trusted_is_an_error() {
        let src = "import os\n\ndef go():\n    return dict(os.environ)\n";
        let out = cap001_trust_out("foreign", &[("src/a.py", src)], "", &[]);
        assert_eq!(cap001_of(&out, Severity::Error), 1, "{:?}", out.findings);
    }

    // frob:ticket 01M8MYGK6VP15DVFY43D3DG495
    // frob:tests crates/grimble-bind/src/caps.rs::env_level
    /// An aliased `environ` hides the variable name from the line, so the read is an Error below `trusted`.
    #[test]
    fn an_aliased_environ_read_below_trusted_is_an_error() {
        let src = "from os import environ as e\n\ndef go():\n    return e[\"API_TOKEN\"]\n";
        let out = cap001_trust_out("foreign", &[("src/a.py", src)], "", &[]);
        assert_eq!(cap001_of(&out, Severity::Error), 1, "{:?}", out.findings);
    }

    // frob:ticket 01M8MYGK6VP15DVFY43D3DG495
    // frob:tests crates/grimble-bind/src/caps.rs::env_level
    /// A computed subscript could name any variable, so it is an Error below `trusted`.
    #[test]
    fn a_computed_env_subscript_below_trusted_is_an_error() {
        let src = "import os\n\ndef go(k):\n    return os.environ[k]\n";
        let out = cap001_trust_out("foreign", &[("src/a.py", src)], "", &[]);
        assert_eq!(cap001_of(&out, Severity::Error), 1, "{:?}", out.findings);
    }

    // frob:ticket 01M8MA2YN20NS2TT93C2A59NJG
    // frob:tests crates/grimble-bind/src/caps.rs::env_level
    /// A plain variable below `trusted` keeps the row's warn level.
    #[test]
    fn a_plain_env_read_below_trusted_stays_warn() {
        let out = cap001_trust_out("foreign", &[("src/a.py", ENV_USE)], "", &[]);
        assert_eq!(cap001_of(&out, Severity::Error), 0, "{:?}", out.findings);
    }

    // frob:ticket 01M8MA2YN20NS2TT93C2A59NJG
    // frob:tests crates/grimble-bind/src/caps.rs::env_level
    /// In a `trusted` node a secret-class read keeps the row's warn level: behaviour unchanged.
    #[test]
    fn a_secret_env_read_in_a_trusted_node_is_unchanged() {
        let src = "import os\n\ndef go():\n    return os.environ[\"API_TOKEN\"]\n";
        let out = cap001_trust_out("trusted", &[("src/a.py", src)], "", &[]);
        assert_eq!(cap001_of(&out, Severity::Error), 0, "{:?}", out.findings);
    }

    // frob:ticket 01M8MA2YN20NS2TT93C2A59NJG
    // frob:tests crates/grimble-bind/src/caps.rs::env_level
    /// `[packs.severity]` cannot demote the secret-class Error back to a warn.
    #[test]
    fn packs_severity_cannot_demote_a_secret_env_read() {
        let src = "import os\n\ndef go():\n    return os.getenv(\"DB_PASSWORD\")\n";
        let out = cap001_trust_out("foreign", &[("src/a.py", src)], "", &[("env.read", "warn")]);
        assert_eq!(cap001_of(&out, Severity::Error), 1, "{:?}", out.findings);
    }

    // frob:ticket 01M8MA2YN20NS2TT93C2A59NJG
    // frob:tests crates/grimble-bind/src/caps.rs::classify_env_line
    /// The classifier reads names, whole-environment access and ignores lookalikes.
    #[test]
    fn the_env_classifier_reads_names_and_whole_reads() {
        for (line, want) in [
            ("os.environ[\"HOME\"]", EnvRead::Plain),
            ("os.environ.get('GITHUB_TOKEN')", EnvRead::Secret),
            ("os.getenv(\"aws_secret_access_key\")", EnvRead::Secret),
            ("process.env.NPM_TOKEN", EnvRead::Secret),
            ("os.getenv(\"SESSION_ID\")", EnvRead::Secret),
            ("process.env.PATH", EnvRead::Plain),
            ("std::env::var(\"SIGNING_KEY\")", EnvRead::Secret),
            ("for (k, v) in std::env::vars() {", EnvRead::Whole),
            ("env = os.environ.copy()", EnvRead::Whole),
            ("Object.keys(process.env)", EnvRead::Whole),
            ("my_environment = 1", EnvRead::Plain),
            ("os.environ[name]", EnvRead::Whole),
            ("os.getenv(name)", EnvRead::Whole),
            ("os.environ.get(key, \"x\")", EnvRead::Whole),
            ("os.getenv(\"AWS_\" + suffix)", EnvRead::Whole),
            ("process.env[`TOKEN_${n}`]", EnvRead::Whole),
            ("os.environ.get(\"HOME\", \"x\")", EnvRead::Plain),
        ] {
            assert_eq!(classify_env_line(line), want, "{line}");
        }
    }

    // frob:ticket 01M93J9RF1M8GR45T5SXDGQ3Z7
    // frob:tests crates/grimble-bind/src/caps.rs::classify_env_line
    /// A multibyte space inside a quoted name reads as the whole environment, without a panic.
    #[test]
    fn a_multibyte_space_in_a_quoted_env_name_does_not_panic() {
        let line = "os.environ[\"\u{a0}x\"]";
        assert_eq!(classify_env_line(line), EnvRead::Whole);
    }

    // frob:ticket 01M8MA2YN20NS2TT93C2A59NJG
    // frob:tests crates/grimble-bind/src/caps.rs::emit_unresolved
    // frob:ticket 01M9X0DX1SX4THQS1FKY9WYNG1
    /// An undecidable use fails closed by default at every trust level: required Unresolved.
    #[test]
    fn an_unresolved_use_is_required_at_every_trust_level() {
        fn unresolved(o: &Output) -> Vec<&crate::BindFinding> {
            o.findings
                .iter()
                .filter(|f| f.rule == "CAP001" && f.severity == Severity::Unresolved)
                .collect()
        }
        let low = cap001_trust_out("foreign", &[("src/a.py", ENV_USE)], "", &[]);
        let high = cap001_trust_out("trusted", &[("src/a.py", ENV_USE)], "", &[]);
        assert!(!unresolved(&low).is_empty(), "{:?}", low.findings);
        assert!(
            unresolved(&low).iter().all(|f| f.required),
            "{:?}",
            low.findings
        );
        assert!(!unresolved(&high).is_empty(), "{:?}", high.findings);
        assert!(
            unresolved(&high).iter().all(|f| f.required),
            "{:?}",
            high.findings
        );
    }

    /// The files with a CAP001 finding for `atom` among the findings of `out`, by message text.
    fn cap001_hit(out: &Output, file: &str) -> bool {
        out.findings
            .iter()
            .any(|f| f.rule == "CAP001" && f.message.contains(file))
    }

    const SPAWN_SRC: &str = "import os\n\ndef go():\n    os.system('ls')\n";

    // frob:ticket 01M62TNXN0WGJTV9Z56WSK26Q2
    // frob:tests crates/grimble-bind/src/model.rs::silenced
    /// An `at=` exception silences the atom in the selected file only.
    #[test]
    fn cap_exception_at_silences_the_selected_file() {
        let exc = "accept CAP001 for process.spawn at \"src/a.py\" owner=lognd until=2999-01-01 because=\"x\";";
        let out = cap001_files_out(
            &[("src/a.py", SPAWN_SRC), ("src/b.py", SPAWN_SRC)],
            exc,
            &[],
        );
        assert!(!cap001_hit(&out, "src/a.py"), "{:?}", out.findings);
    }

    // frob:ticket 01M62TNXN0WGJTV9Z56WSK26Q2
    // frob:tests crates/grimble-bind/src/model.rs::silenced
    /// An `at=` exception leaves the same atom firing in files outside the selector.
    #[test]
    fn cap_exception_at_still_fires_in_other_files() {
        let exc = "accept CAP001 for process.spawn at \"src/a.py\" owner=lognd until=2999-01-01 because=\"x\";";
        let out = cap001_files_out(
            &[("src/a.py", SPAWN_SRC), ("src/b.py", SPAWN_SRC)],
            exc,
            &[],
        );
        assert!(cap001_hit(&out, "src/b.py"), "{:?}", out.findings);
    }

    // frob:ticket 01M62TNXN0WGJTV9Z56WSK26Q2
    // frob:tests crates/grimble-bind/src/model.rs::silenced
    /// An exception for another atom does not silence this one, even in the selected file.
    #[test]
    fn cap_exception_at_is_per_atom() {
        let exc = "accept CAP001 for fs.write at \"src/a.py\" owner=lognd until=2999-01-01 because=\"x\";";
        let out = cap001_files_out(&[("src/a.py", SPAWN_SRC)], exc, &[]);
        assert!(cap001_hit(&out, "src/a.py"), "{:?}", out.findings);
    }

    // frob:ticket 01M5MD33MEXJ5AW3WPKZ7G326G
    // frob:tests crates/grimble-bind/src/caps.rs::matrix_counts
    /// The matrix counts carry denied cells for a node whose code uses nothing it was granted.
    #[test]
    fn the_matrix_counts_include_denied_cells() {
        let out = cap001_out("def go():\n    return 1\n", &[]);
        let counts = out.matrix.values().next().expect("one node");
        assert!(counts.get("denied").copied().unwrap_or(0) > 0, "{counts:?}");
    }

    // frob:ticket 01M78RWCD8SY69H44WENCV14W4
    // frob:tests crates/grimble-bind/src/caps.rs::vocab_hits
    /// An empty-callee computed use yields exactly one unresolved CAP001 finding, not one per atom.
    #[test]
    fn empty_callee_computed_use_is_one_unresolved_finding() {
        let out = cap001_file_out("src/a.sh", "c=r\n$c\"m\" -rf x\n", &[]);
        let f: Vec<_> = out.findings.iter().filter(|f| f.rule == "CAP001").collect();
        let unknown: Vec<_> = f
            .iter()
            .filter(|f| f.message.contains(UNBOUNDED_OPAQUE))
            .collect();
        assert_eq!(unknown.len(), 1, "{f:?}");
        assert_eq!(f.len(), 1, "{f:?}");
        assert!(unknown[0].severity != Severity::Error, "{unknown:?}");
    }

    const ENV_USE: &str = "import os\n\ndef go():\n    return os.environ[\"HOME\"]\n";

    // frob:ticket 01M5XNNJF27AX6510KBK4EMP90
    // frob:tests crates/grimble-bind/src/caps.rs::level_of
    /// A warn-level atom row makes an ungranted use Unresolved, not an Error.
    #[test]
    fn a_warn_level_atom_row_makes_cap001_unresolved() {
        let out = cap001_out(ENV_USE, &[]);
        let f: Vec<_> = out.findings.iter().filter(|f| f.rule == "CAP001").collect();
        assert!(!f.is_empty(), "{:?}", out.findings);
        assert!(f.iter().all(|f| f.severity != Severity::Error), "{f:?}");
        assert!(f.iter().all(|f| f.reason.is_some()), "{f:?}");
    }

    // frob:ticket 01M5XNNJF27AX6510KBK4EMP90
    // frob:tests crates/grimble-bind/src/caps.rs::level_of
    /// `[packs.severity]` overrides the row: a warn atom set to error fires as an Error.
    #[test]
    fn a_packs_severity_override_beats_the_atom_row() {
        let out = cap001_out(ENV_USE, &[("env.read", "error")]);
        assert!(
            out.findings
                .iter()
                .any(|f| f.rule == "CAP001" && f.severity == Severity::Error),
            "{:?}",
            out.findings
        );
    }

    // frob:ticket 01M5XNNJF27AX6510KBK4EMP90
    // frob:tests crates/grimble-bind/src/caps.rs::level_of
    /// An error-row atom set to warn by `[packs.severity]` is no longer an Error.
    #[test]
    fn a_packs_severity_warn_demotes_an_error_atom() {
        let src =
            "import urllib.request\n\ndef go():\n    return urllib.request.urlopen(\"http://x\")\n";
        let base = cap001_out(src, &[]);
        assert!(
            base.findings
                .iter()
                .any(|f| f.rule == "CAP001" && f.severity == Severity::Error),
            "{:?}",
            base.findings
        );
        let out = cap001_out(src, &[("net.connect", "warn")]);
        assert!(
            out.findings
                .iter()
                .all(|f| f.rule != "CAP001" || f.severity != Severity::Error),
            "{:?}",
            out.findings
        );
    }

    // frob:ticket 01M5XNNJF27AX6510KBK4EMP90
    // frob:tests crates/grimble-bind/src/caps.rs::advice
    /// The message suffix carries the row's rationale and safer alternative, and is empty without.
    #[test]
    fn advice_carries_rationale_and_safer_alternative() {
        gob_ir::registry::register_rows(vec![gob_ir::registry::AtomRow {
            atom: "k4emp90.demo".to_owned(),
            rationale: Some("shells out".to_owned()),
            safer_alternative: Some("use the library API".to_owned()),
            ..Default::default()
        }]);
        let a = advice("k4emp90.demo");
        assert!(a.contains("why: shells out"), "{a}");
        assert!(a.contains("safer: use the library API"), "{a}");
        assert_eq!(advice("k4emp90.absent"), "");
    }

    /// The `CAP001` messages for `py` under a node granting only `fs.write("out/**")`.
    fn move_messages(py: &str) -> Vec<String> {
        let grant = "may fs.write(\"out/**\") because=\"o\";";
        cap001_files_out(&[("src/a.py", py)], grant, &[])
            .findings
            .into_iter()
            .filter(|f| f.rule == "CAP001" && f.message.contains("`fs.write`"))
            .map(|f| f.message)
            .collect()
    }

    // frob:ticket 01M6607P2VZ5WZ4SH1TNZD5P85
    // frob:tests crates/grimble-bind/src/caps.rs::is_rename_call
    /// `shutil.move` / `os.rename` write both paths: each end outside the grant is its own finding.
    #[test]
    fn move_and_rename_scope_fs_write_to_source_and_dest() {
        for call in ["shutil.move", "os.rename"] {
            let head = format!("import os, shutil\n\ndef go():\n    {call}");
            let clean = move_messages(&format!("{head}('out/a', 'out/b')\n"));
            assert!(clean.is_empty(), "{call} inside: {clean:?}");
            let dest = move_messages(&format!("{head}('out/a', 'etc/b')\n"));
            assert_eq!(dest.len(), 1, "{call} dest: {dest:?}");
            assert!(dest[0].contains("etc/b"), "{call}: {}", dest[0]);
            let source = move_messages(&format!("{head}('etc/a', 'out/b')\n"));
            assert_eq!(source.len(), 1, "{call} source: {source:?}");
            assert!(source[0].contains("etc/a"), "{call}: {}", source[0]);
            let both = move_messages(&format!("{head}('etc/a', 'var/b')\n"));
            assert_eq!(both.len(), 2, "{call} both: {both:?}");
        }
    }

    // frob:ticket 01M6607P2VZ5WZ4SH1TNZD5P85
    // frob:tests crates/grimble-bind/src/caps.rs::is_rename_call
    /// A `shutil.move` end that does not fold is an Unresolved finding, never clean.
    #[test]
    fn move_with_a_non_literal_end_is_never_clean() {
        let msgs = move_messages("import shutil\n\ndef go(dst):\n    shutil.move('out/a', dst)\n");
        assert_eq!(msgs.len(), 1, "{msgs:?}");
    }

    /// The `CAP001` messages naming `atom` for `py` under a grant of `fs.read("in/**")` and `fs.write("out/**")`.
    fn move_atom_messages(py: &str, atom: &str) -> Vec<String> {
        let grant = "may fs.read(\"in/**\") because=\"i\";\nmay fs.write(\"in/**\", \"out/**\") because=\"o\";";
        let needle = format!("`{atom}`");
        cap001_files_out(&[("src/a.py", py)], grant, &[])
            .findings
            .into_iter()
            .filter(|f| f.rule == "CAP001" && f.message.contains(&needle))
            .map(|f| f.message)
            .collect()
    }

    // frob:ticket 01M7K4BGAK2EWZVBFF18SDN3JW
    // frob:tests crates/grimble-bind/src/caps.rs::copy_end
    /// `shutil.move` scopes `fs.read` to the source (including `src=`), never to the destination.
    #[test]
    fn move_scopes_fs_read_to_the_source() {
        let ok = move_atom_messages(
            "import shutil\n\ndef go():\n    shutil.move('in/a', 'out/b')\n",
            "fs.read",
        );
        assert!(ok.is_empty(), "{ok:?}");
        let bad = move_atom_messages(
            "import shutil\n\ndef go():\n    shutil.move('etc/a', 'out/b')\n",
            "fs.read",
        );
        assert_eq!(bad.len(), 1, "{bad:?}");
        assert!(bad[0].contains("etc/a"), "{bad:?}");
    }

    // frob:ticket 01M7K4BGAK2EWZVBFF18SDN3JW
    // frob:tests crates/grimble-bind/src/caps.rs::copy_end
    /// `shutil.move` with keyword arguments scopes `fs.read` to `src=`.
    #[test]
    fn move_scopes_fs_read_to_the_keyword_source() {
        let kw = move_atom_messages(
            "import shutil\n\ndef go():\n    shutil.move(dst='out/b', src='etc/a')\n",
            "fs.read",
        );
        assert_eq!(kw.len(), 1, "{kw:?}");
        assert!(kw[0].contains("etc/a"), "{kw:?}");
    }

    // frob:ticket 01M9ME7MJ1T1AR5N6G0JW1MFBM
    // frob:tests crates/grimble-bind/src/caps.rs::attach_scoped_args
    /// A literal argument of a call through an aliased TypeScript import folds like the unaliased call.
    #[test]
    fn an_aliased_typescript_call_folds_its_literal_argument() {
        let ts = "import { readFileSync as rf } from \"fs\";\nexport const a = () => rf(\"in/conf.json\");\n";
        let msgs = move_atom_messages_in("src/a.ts", ts, "fs.read");
        assert!(msgs.is_empty(), "{msgs:?}");
    }

    // frob:ticket 01M9ME7MJ1T1AR5N6G0JW1MFBM
    // frob:tests crates/grimble-bind/src/caps.rs::attach_scoped_args
    /// A literal outside the grant through an aliased TypeScript import is judged, not left unresolved.
    #[test]
    fn an_aliased_typescript_call_outside_the_grant_names_its_path() {
        let ts = "import { readFileSync as rf } from \"fs\";\nexport const a = () => rf(\"etc/conf.json\");\n";
        let msgs = move_atom_messages_in("src/a.ts", ts, "fs.read");
        assert_eq!(msgs.len(), 1, "{msgs:?}");
        assert!(msgs[0].contains("etc/conf.json"), "{msgs:?}");
    }

    // frob:ticket 01M9ME7MJ1T1AR5N6G0JW1MFBM
    // frob:tests crates/grimble-bind/src/caps.rs::attach_scoped_args
    /// A Python `os.environ["NAME"]` subscript with a literal name is judged against `env.read` arguments.
    #[test]
    fn an_environ_subscript_folds_its_literal_name() {
        let py = "import os\n\ndef go():\n    return os.environ[\"API_TOKEN\"]\n";
        let grant = "may env.read(\"API_TOKEN\") because=\"t\";";
        let found = cap001_files_out(&[("src/a.py", py)], grant, &[]).findings;
        let unresolved: Vec<_> = found
            .iter()
            .filter(|f| f.rule == "CAP001" && f.message.contains("cannot be resolved"))
            .collect();
        assert!(unresolved.is_empty(), "{unresolved:?}");
    }

    /// The `CAP001` messages naming `atom` for one file `path` under `fs.read("in/**")`.
    fn move_atom_messages_in(path: &str, src: &str, atom: &str) -> Vec<String> {
        let grant = "may fs.read(\"in/**\") because=\"i\";";
        let needle = format!("`{atom}`");
        cap001_files_out(&[(path, src)], grant, &[])
            .findings
            .into_iter()
            .filter(|f| f.rule == "CAP001" && f.message.contains(&needle))
            .map(|f| f.message)
            .collect()
    }
}

#[cfg(test)]
mod relevance_tests {
    use super::*;

    // frob:ticket 01M98T8ZAAZYR5GGH273JZ09X8
    // frob:tests crates/grimble-bind/src/caps.rs::is_test_source
    /// Files under `tests`, `benches` and `examples` directories are test sources; `src` files are not.
    #[test]
    fn test_sources_are_told_by_their_directory() {
        assert!(is_test_source("crates/a/tests/it/x.rs"));
        assert!(is_test_source("crates/a/benches/b.rs"));
        assert!(!is_test_source("crates/a/src/tests.rs"));
        assert!(!is_test_source("crates/a/src/lib.rs"));
    }

    // frob:ticket 01M681KDM0YZZ6T0TJFPCEN1A8
    // frob:tests crates/grimble-bind/src/caps.rs::file_is_relevant
    /// Function-pointer-only and alias-only files stay relevant in every language, with no vocab name.
    #[test]
    fn alias_and_pointer_only_files_are_relevant() {
        let cases = [
            ("python", "import os\nf = os.getcwd\nf()\n"),
            ("python", "def go(g):\n    return getattr(g, name)()\n"),
            ("c", "void run(void (*p)(void)) { p(); }\n"),
            (
                "rust",
                "fn go(f: fn()) { f(); }\nuse std::fs as zz;\nfn h() { zz::read(\"a\"); }\n",
            ),
        ];
        for (lang, src) in cases {
            let used = !gob_symbols::path_uses(lang, src).is_empty();
            assert_eq!(file_is_relevant(lang, src, &[]), used, "{lang}: {src}");
        }
        assert!(file_is_relevant(
            "python",
            "import os\nf = os.system\nf('x')\n",
            &[]
        ));
    }

    // frob:tests crates/grimble-bind/src/caps.rs::file_is_relevant
    /// A file with no parsed use is skipped for any language, whatever words it contains.
    #[test]
    fn file_without_uses_is_not_relevant() {
        assert!(!file_is_relevant("python", "x = 1\n", &[]));
        assert!(!file_is_relevant("unknown-lang", "system(1)", &[]));
    }

    // frob:tests crates/grimble-bind/src/caps.rs::vocab_hits
    /// A computed use with a known prefix reaches only atoms under it; an empty callee (nothing
    /// known) collapses to the single `unbounded-effect/opaque-value` stand-in, never one hit per atom.
    #[test]
    fn computed_use_reaches_only_atoms_under_its_known_prefix() {
        let vocab = vec![
            ("a.one", BTreeSet::from(["os.system"])),
            ("a.two", BTreeSet::from(["subprocess.run"])),
        ];
        let pu = gob_symbols::PathUse {
            offset: 0,
            line: 1,
            spelled: String::new(),
            path: String::new(),
            call: true,
            dynamic: true,
            external_root: false,
            computed: true,
            wildcards: Vec::new(),
            maybe: false,
        };
        assert_eq!(
            vocab_hits("python", &vocab, None, &pu, ""),
            vec![UNBOUNDED_OPAQUE]
        );
        assert!(vocab_hits("python", &vocab, None, &pu, "json").is_empty());
        assert_eq!(vocab_hits("python", &vocab, None, &pu, "os"), vec!["a.one"]);
    }

    // frob:ticket 01M648G0AJCWY7TY7XBYHNK765
    // frob:tests crates/grimble-bind/src/caps.rs::vocab_hits
    /// A TypeScript `fs.readFileSync(..)` call is reported as a use of the `fs.read` atom.
    #[test]
    fn typescript_read_file_sync_is_an_fs_read_use() {
        let packs = BTreeMap::new();
        let vocab = vocabularies("typescript", &packs);
        let src =
            "import * as fs from \"fs\";\nexport const a = (p: string) => fs.readFileSync(p);\n";
        let pu = gob_symbols::path_uses("typescript", src)
            .into_iter()
            .find(|u| u.call && u.path == "fs.readFileSync")
            .expect("the parser finds the fs.readFileSync call");
        let hits = vocab_hits("typescript", &vocab, None, &pu, &pu.path);
        assert!(hits.contains(&"fs.read"), "{hits:?}");
    }

    /// The `os.open` mode of the single call in `py`.
    fn os_open_of(py: &str) -> OpenMode {
        let calls = gob_symbols::call_args("python", py);
        let c = calls
            .iter()
            .find(|c| c.callee == "os.open")
            .expect("an os.open call");
        os_open_mode(py, c)
    }

    // frob:ticket 01M6607NN6SJGYE41YHRVV6B3H
    // frob:tests crates/grimble-bind/src/caps.rs::os_open_mode
    /// `os.open(p, os.O_RDONLY)` reads only, so it is `fs.read` and not `fs.write`.
    #[test]
    fn os_open_rdonly_is_a_read() {
        assert_eq!(
            os_open_of("import os\nos.open(p, os.O_RDONLY)\n"),
            OpenMode::Read
        );
        assert_eq!(
            os_open_of("import os\nos.open(p, flags=os.O_RDONLY | os.O_CLOEXEC)\n"),
            OpenMode::Read
        );
    }

    // frob:ticket 01M6607NN6SJGYE41YHRVV6B3H
    // frob:tests crates/grimble-bind/src/caps.rs::os_open_mode
    /// Write-side flags make `os.open` an `fs.write`; `O_RDWR` also keeps the read.
    #[test]
    fn os_open_write_flags_are_a_write() {
        for (flags, reads) in [
            ("os.O_WRONLY", false),
            ("os.O_WRONLY | os.O_CREAT | os.O_APPEND", false),
            ("os.O_CREAT", true),
            ("os.O_RDWR", true),
        ] {
            let py = format!("import os\nos.open(p, {flags}, 0o644)\n");
            assert_eq!(os_open_of(&py), OpenMode::Write { reads }, "{flags}");
        }
    }

    // frob:ticket 01M6607NN6SJGYE41YHRVV6B3H
    // frob:tests crates/grimble-bind/src/caps.rs::os_open_mode
    /// A flag expression that is not literal `os.O_*` terms is unknown (a May write).
    #[test]
    fn os_open_non_literal_flags_are_unknown() {
        for call in [
            "os.open(p, f)",
            "os.open(p)",
            "os.open(p, os.O_RDONLY | extra)",
            "os.open(*a)",
        ] {
            let py = format!("import os\n{call}\n");
            assert_eq!(os_open_of(&py), OpenMode::Unknown, "{call}");
        }
    }
}

#[cfg(test)]
mod memo_tests {
    use super::*;

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/grimble-bind/src/caps.rs::StarSets.all_with
    /// A module's `__all__` is loaded once however many names are asked of it.
    #[test]
    fn star_all_loads_once_per_module() {
        let mut stars = StarSets::default();
        let mut loads = 0usize;
        for _ in 0..5 {
            // Each load names its own count, so load1 on every pass proves no second load.
            let all = stars.all_with("m.py", || {
                loads += 1;
                Some(BTreeSet::from([format!("load{loads}")]))
            });
            assert!(all.is_some_and(|a| a.contains("load1")));
        }
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    /// A module without a readable `__all__` is remembered as such, not re-read.
    #[test]
    fn star_all_remembers_an_absent_list() {
        let mut stars = StarSets::default();
        let mut loads = 0usize;
        for _ in 0..3 {
            // A re-read would find a list, so None on every pass proves the absence was remembered.
            let all = stars.all_with("m.py", || {
                loads += 1;
                (loads > 1).then(|| BTreeSet::from(["late".to_owned()]))
            });
            assert!(all.is_none());
        }
    }

    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/grimble-bind/src/caps.rs::IncludeMemo.get_or
    /// An include target is built once per (target, depth) and shared afterwards.
    #[test]
    fn include_memo_builds_each_target_once() {
        let memo = IncludeMemo::default();
        let mut builds = 0usize;
        for _ in 0..4 {
            // Only the first build yields uses, so Some on every pass proves one build.
            let got = memo.get_or(("gen.rs".to_owned(), 0), || {
                builds += 1;
                (builds == 1).then(Vec::new)
            });
            assert!(got.is_some_and(|v| v.is_empty()));
        }
        // Another depth is its own entry: built now, as the second build.
        let other = memo.get_or(("gen.rs".to_owned(), 1), || {
            builds += 1;
            (builds != 2).then(Vec::new)
        });
        assert!(other.is_none());
    }
}

#[cfg(test)]
mod pytype_tests {
    use super::*;

    /// Whether `expr` is a `Path` in `src`, from a fresh query.
    fn is_path(src: &str, expr: &str) -> bool {
        pytype::is_path_expr(src, expr, 0, &mut pytype::Memo::new())
    }

    // frob:tests crates/grimble-bind/src/caps.rs::is_path_expr
    /// A name assigned from a long chain of itself resolves once, to not a `Path`.
    #[test]
    fn a_name_divided_by_itself_is_not_a_path() {
        let chain = vec!["a"; 120].join(" / ");
        let src = format!("import pathlib\na = {chain}\n");
        assert!(!is_path(&src, "a"));
    }

    // frob:tests crates/grimble-bind/src/caps.rs::is_path_expr
    /// A name divided from a `Path` name is a `Path`.
    #[test]
    fn a_name_divided_from_a_path_is_a_path() {
        let src = "import pathlib\nbase = pathlib.Path(\"x\")\nq = base / \"y\"\n";
        assert!(is_path(src, "q"));
    }

    // frob:tests crates/grimble-bind/src/caps.rs::is_path_expr
    /// A right-hand side that never closes its bracket stops at its line cap, so a later assignment still reads.
    #[test]
    fn an_unclosed_right_hand_side_is_read_to_its_cap() {
        let body = "x\n".repeat(500);
        let src = format!("import pathlib\na = pathlib.Path(\n{body}b = pathlib.Path(\"x\")\n");
        assert!(is_path(&src, "b"));
    }
}

#[cfg(test)]
mod list_tests {
    use super::cell_tests::cap001_on;
    use super::*;

    fn use_at(line: u32) -> Use {
        Use {
            atom: "net.connect".to_owned(),
            file: "src/a.py".to_owned(),
            unit: String::new(),
            qual: Vec::new(),
            line: Some(line),
            offset: None,
            callee: "get".to_owned(),
            certain: true,
            arg: None,
            origin: None,
            delete: false,
        }
    }

    // frob:tests crates/grimble-bind/src/caps.rs::list
    /// Every site is named, however many there are, so no site hides behind a count.
    #[test]
    fn list_names_every_site() {
        let uses: Vec<Use> = (1..=9).map(use_at).collect();
        let refs: Vec<&Use> = uses.iter().collect();
        let text = list(&refs);
        assert!(text.contains("src/a.py:9 get"));
        assert!(!text.contains("more)"));
    }

    const FORBID_SRC: &str = "import subprocess

def go():
    subprocess.run([\"ls\"])

def safe():
    subprocess.run([\"ls\"])
";

    /// The CAP001 messages of `out`.
    fn cap001_messages(out: &Output) -> Vec<String> {
        out.findings
            .iter()
            .filter(|f| f.rule == "CAP001")
            .map(|f| f.message.clone())
            .collect()
    }

    // frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
    // frob:tests crates/grimble-bind/src/caps.rs::forbidding
    /// A `forbid` overrides a `may` of the same atom: the granted use is still a finding.
    #[test]
    fn forbid_overrides_a_grant() {
        let granted = cap001_on(
            "trusted",
            &[("src/a.py", FORBID_SRC)],
            "may process.spawn because=\"x\";",
            &[],
            None,
        );
        assert!(
            cap001_messages(&granted).is_empty(),
            "{:?}",
            granted.findings
        );
        let out = cap001_on(
            "trusted",
            &[("src/a.py", FORBID_SRC)],
            "may process.spawn because=\"x\";\n  never uses process.spawn;",
            &[],
            None,
        );
        let got = cap001_messages(&out);
        assert!(
            got.iter().any(|m| m.contains("never uses process.spawn")),
            "{got:?}"
        );
    }

    // frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
    // frob:tests crates/grimble-bind/src/caps.rs::forbidding
    /// `at` narrows the forbid's scope to the selected symbol.
    #[test]
    fn forbid_at_narrows_its_scope() {
        let out = cap001_on(
            "trusted",
            &[("src/a.py", FORBID_SRC)],
            "may process.spawn because=\"x\";\n  never uses process.spawn at \"src/a.py::safe\";",
            &[],
            None,
        );
        let got = cap001_messages(&out);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("never uses process.spawn at"), "{got:?}");
        assert!(
            got[0].contains("src/a.py:7"),
            "only `safe` is in scope: {got:?}"
        );
    }

    // frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
    // frob:tests crates/grimble-bind/src/caps.rs::forbidding
    /// `except via` leaves the named symbol allowed and the rest forbidden.
    #[test]
    fn forbid_except_via_allows_only_the_named_symbol() {
        let out = cap001_on(
            "trusted",
            &[("src/a.py", FORBID_SRC)],
            "may process.spawn because=\"x\";\n  never uses process.spawn except via \"src/a.py::safe\";",
            &[],
            None,
        );
        let got = cap001_messages(&out);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(
            got[0].contains("src/a.py:4"),
            "only `go` is forbidden: {got:?}"
        );
    }

    // frob:ticket 01M9Y3MYD9R3H1GYDWVBH5Q5FE
    // frob:tests crates/grimble-bind/src/caps.rs::forbidding
    /// A named `except` argument carves nothing out (its meaning is undefined): the forbid still
    /// applies exactly as the bare forbid does.
    #[test]
    fn forbid_except_named_arg_fails_closed() {
        let run = |forbid: &str| {
            let grants = format!("may process.spawn because=\"x\";\n  {forbid}");
            cap001_messages(&cap001_on(
                "trusted",
                &[("src/a.py", FORBID_SRC)],
                &grants,
                &[],
                None,
            ))
        };
        let bare = run("never uses process.spawn;");
        assert!(!bare.is_empty());
        let named = run("never uses process.spawn except process.spawn(tmp=\"**\");");
        assert_eq!(named.len(), bare.len(), "{named:?}");
    }

    // frob:ticket 01M9XHHH47CX34S6PP86JCHZGD
    // frob:tests crates/grimble-bind/src/caps.rs::forbidding
    /// A forbid of another atom decides nothing about this one.
    #[test]
    fn forbid_of_another_atom_is_silent() {
        let out = cap001_on(
            "trusted",
            &[("src/a.py", FORBID_SRC)],
            "may process.spawn because=\"x\";\n  never uses net;",
            &[],
            None,
        );
        assert!(cap001_messages(&out).is_empty(), "{:?}", out.findings);
    }
}
