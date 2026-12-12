# grimble red-team audit, 2026-12j

> **Status:** current | **Owner:** grimble | **Decisions:** none | **Audience:** developer

Creative pass over the capability gate (CAP001): find effects a program can perform that grimble fails to attribute, plus false positives. Built grimble 0.533.4 from this branch and probed six scratch projects (Python, Rust, TypeScript, Go, Java, C#; roughly 250 probes) with `grimble check --text --only CAP001`, comparing reported `file:line callee` against the lines written.

## New findings

| Ticket | Finding |
|---|---|
| 01M9P4T2DVTE4SV6SDWG5THRXN | Rust `unsafe { }` blocks, `unsafe fn` and raw-pointer deref never raise the `unsafe` atom; only `mem::transmute` and asm do. |
| 01M9P4T5DVK86TGHDZY61YE5SR | Java: JNDI `InitialContext.lookup`, `SocketChannel.open`, `ZipFile`, `Desktop.open`, `URI.toURL().openConnection()` are not attributed (`ObjectInputStream`/`DriverManager` repeat 12h). |
| 01M9P4T5X2T7QV50N9HGF0PADE | C#: `WebClient`, `ClientWebSocket`, `ZipFile.ExtractToDirectory`, `CSharpScript`/`CodeDom` compile, `AppDomain.Load`, `Marshal.GetDelegateForFunctionPointer` are not attributed. |
| 01M9P4T6D0F8QN8H54HZY40A1E | Owned `.php`, `.rb`, `.ps1`, `.kt` code yields only a non-required no-detector unresolved, so the gate exits 0. HTML inline `<script>` is skipped with no unresolved at all (not even named in the no-detector message). |
| 01M9P4T3DR1581J8QVRGRYXPJS | Python `os.kill` (new); the rest of the ticket repeats 12g/12h. |

## Repeats of earlier passes

These were found independently and then matched against 12d, 12f, 12g and 12h. The tickets exist and should be merged with the earlier ones.

- 01M9P4T3DR1581J8QVRGRYXPJS: Python multiprocessing, ProcessPoolExecutor, runpy, gethostbyname, telnetlib, xmlrpc, `exec_module`, `logging.FileHandler` (12g item 3, 12h item 6).
- 01M9P4T3XJNKETCRSZ34WM44TW: TypeScript indirect reach (`process.mainModule.require`, `(0,eval)`, `Reflect.apply`, container calls) (12h items 1-2).
- 01M9P4T4E34GNJCHY345WVGGZ7: browser-navigation exfiltration (`new Image().src`, `location.href`, `window.open`, `import(url)`) (12f, 12h).
- 01M9P4T4YB641MJW16BH31VQ9J: Go cgo `C.system`, `net/rpc.Dial`, `zip.OpenReader` (12h item 8, 12d). `filepath.Walk` and `template.ParseFiles` were judged out of vocabulary earlier.
- 01M9P4T6D0F8QN8H54HZY40A1E (part): `.pyw`, `.vue`, `.svelte`, `.ipynb` no-detector (12h item 10).

## Checks that passed

- Basic uses are caught in all six languages, including aliases and method values (`c := exec.Command`, `let c = Command::new`, `getattr(os, "system")`, `import_module("subprocess")`, `const {exec: e} = cp`); reflection becomes an unresolved finding.
- `frob:waive CAP001`, `waive-file` and `grimble:excuse` comments, including inside strings, do not suppress CAP001.
- No false positives: locally defined `open`, `fetch`, `Command`, `read`, `Files`/`File` types, own-class methods `eval`/`exec`/`run`/`system`/`get`, shadowed params (`os`, `process`, `fs`, `http`), and look-alike strings and comments produced no findings.
- Constant-argument `eval("1+1")` in Python is exempt; dynamic `eval(s)` is flagged; TypeScript `eval("1")` is flagged.
- Missing exit/stdio/clock/rng/unsafe detectors for Go, C# and TypeScript are visible in `grimble doctor` and already known (12d); not refiled.

## Not probed

`.github` workflow `run: curl | sh` and `package.json` postinstall scripts are not judged by grimble; not filed here.
