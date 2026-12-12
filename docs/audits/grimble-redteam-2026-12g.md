# grimble red-team audit, December 2026 (pass g)

> **Status:** current | **Owner:** grimble | **Decisions:** none | **Audience:** contributor

Method: a debug `grimble check --only CAP001` against throwaway repositories (one `trusted` node owning `src/**`, no grants) holding Python, TypeScript, Rust, Go and shell files, each function exercising one effect. Every claim below was reproduced by running the tool. No earlier `grimble-redteam-*` report existed to deduplicate against.

## What held

Rust and Python detection is broad: import aliases, `functools.partial(os.system, ...)`, `map(os.system, ...)`, `sys.modules["os"].system`, `os.__dict__["system"]`, `vars(os)["system"]`, aliased `fn = sp.run`, subclassing `Popen` and default-argument aliases are all caught as `process.spawn`. Docstrings and string literals are not treated as uses.

## Findings

1. Builtin `exec`, `eval` and `compile` (Python) and `eval`, `new Function`, `vm.runInNewContext` (TypeScript) on a dynamic argument produce only `unresolved CAP001 code.eval ... receiver type could not be resolved`. `grimble check --only CAP001` exits 0 with no `code.eval` grant (ticket 01M9NGEDP6H53RDBK254SWQQ64). A builtin has no receiver, so the stated cause is wrong, and the use is certain.
2. False positive: a parameter or local that shadows a module or builtin name is matched as the capability. `def a(os): return os.system("x")`, `def h(requests): requests.get("x")`, `def i(socket)`, `def j(urllib)` and `open = lambda p: p; open("x")` each raise a CAP001 error (ticket 01M9NGEGJNYGC5K5WEP65CWY7V).
3. Python vocabulary gaps, no finding at all: `multiprocessing.Process(...).start()`, `concurrent.futures.ProcessPoolExecutor`, `runpy.run_path`, `socket.gethostbyname`, `telnetlib.Telnet`, `xmlrpc.client.ServerProxy`, `multiprocessing.connection.Client`, `fileinput.input`, `code.interact` (ticket 01M9NGEHE18BEBQYZEG4BYN0RY).
4. Other-language vocabulary gaps: Rust `std::os::unix::net::UnixStream::connect` and `ToSocketAddrs::to_socket_addrs`; TypeScript `cluster.fork()`, `navigator.sendBeacon`, `new Worker(...)`; Go `net/rpc.Dial`, `net/smtp.SendMail`, `crypto/tls.Dial`, `io/ioutil.TempFile`, `syscall.Kill`, `os.Hostname` (ticket 01M9NGEJ8NKXXRF3ASKYXXRWQJ).
5. Shell: `echo hi > /tmp/f` (redirection write), `git push` and `python3 -c '...'` yield no capability use, while `curl`, `rm` and `cat` do (ticket 01M9NGEK45BCRW59F6TWBY8WZP).
