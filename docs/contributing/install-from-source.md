# Install from source

> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** users

macOS binaries (the archives on a GitHub release and the PyPI wheels for
`aarch64-apple-darwin` and `x86_64-apple-darwin`) are built on a separate
best-effort path, because Apple runners can wait a long time for a machine.
They may be attached late or not at all, and a release is never held back for
them. Linux and Windows files are always part of the release. On a Mac, build
from source; it works the same on any platform.

## cargo

Install a Rust toolchain (`rustup`), then:

```sh no-run
cargo install --locked frob-cli grimble crunk
```

This installs the `frob`, `grimble` and `crunk` executables into `~/.cargo/bin`.
Use `--locked` so the dependency versions are the ones the release was tested with.

To build from a checkout instead, use the toolchain pinned in
`rust-toolchain.toml`: `cargo build --release -p frob-cli -p grimble -p crunk`; the
binaries are in `target/release/`.

## wheels with maturin

To get the same wheels PyPI carries, from a checkout of the release tag:

```sh no-run
pip install uv
cargo dev wheel --out target/wheels
uv pip install target/wheels/*.whl
```

`cargo dev wheel` renders each product's maturin project and builds one wheel
per product for the host. Add `--target x86_64-apple-darwin` (and
`rustup target add x86_64-apple-darwin`) to cross-build the Intel wheel on an
Apple Silicon Mac.
