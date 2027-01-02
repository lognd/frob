#!/usr/bin/env python3
"""Render one product's maturin project from products.toml (the single PyPI product list).

Usage:
    render.py list                       print the product names, one per line
    render.py render PRODUCT OUT_DIR     write pyproject.toml, README.md and LICENSE into OUT_DIR
    render.py version                    print the lockstep version as PEP 440

The version is the workspace lockstep version from `cargo metadata` (the frob-cli package), so a
`frob release bump` needs no edit here and a sibling pin can never drift from the wheel version.
Needs Python 3.11+ (tomllib); standard library only.
"""

import json
import logging
import os
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
VERSION_PACKAGE = "frob-cli"
log = logging.getLogger("render")
PRE_TAGS = {"alpha": "a", "beta": "b", "rc": "rc"}


def products() -> list[dict]:
    """The product tables of products.toml, in file order."""
    with open(HERE / "products.toml", "rb") as f:
        return tomllib.load(f)["product"]


def pep440(semver: str) -> str:
    """Convert a workspace SemVer to the PEP 440 form maturin gives the wheel."""
    m = re.fullmatch(r"(\d+\.\d+\.\d+)(?:-(alpha|beta|rc)\.?(\d+))?", semver)
    if not m:
        raise SystemExit(f"render: cannot express version {semver!r} as PEP 440")
    base, pre, n = m.groups()
    if pre is None:
        return base
    return base + PRE_TAGS[pre] + n


def lockstep_version() -> str:
    """The version of the frob-cli package, PEP 440."""
    # frob:accept LOG001 because="false positive: output is captured and parsed, never inherited by the std streams"
    out = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked"],
        cwd=ROOT, check=True, capture_output=True, text=True,
    ).stdout
    for pkg in json.loads(out)["packages"]:
        if pkg["name"] == VERSION_PACKAGE:
            return pep440(pkg["version"])
    raise SystemExit(f"render: package {VERSION_PACKAGE} not found in the workspace")


def fill(template: str, fields: dict[str, str]) -> str:
    """Replace every @KEY@ in template; an unknown or unused key is a bug."""
    for key, value in fields.items():
        template = template.replace(f"@{key}@", value)
    left = re.findall(r"@[A-Z_]+@", template)
    if left:
        raise SystemExit(f"render: unfilled template fields {left}")
    return template


# frob:ticket 01MBAAPF0YXKNCRW656SQ0TN34
def unknown_product_message(name: str) -> str:
    """The error text for a product `name` that products.toml does not list."""
    known = [p["name"] for p in products()]
    return f"render: unknown product {name!r}; known: {known}"


# frob:ticket 01MBAAPF0YXKNCRW656SQ0TN34
def table_named(tables: list[dict], name: str) -> dict | None:
    """The table of `tables` named `name`, or None when none is."""
    return next((p for p in tables if p["name"] == name), None)


# frob:ticket 01MBAAPF0YXKNCRW656SQ0TN34
def find_product(name: str) -> dict | None:
    """The products.toml table named `name`, or None when it lists no such product."""
    return table_named(products(), name)


# frob:ticket 01MBAAPF0YXKNCRW656SQ0TN34
def require_product(table: dict | None, name: str) -> dict:
    """`table` itself; a missing one ends the run naming `name` and the known products."""
    if table is None:
        raise SystemExit(unknown_product_message(name))
    return table


# frob:ticket 01MBAAPF0YXKNCRW656SQ0TN34
def product_named(name: str) -> dict:
    """The products.toml table named `name`; an unknown name ends the run."""
    return require_product(find_product(name), name)


# frob:ticket 01MBAAPF0YXKNCRW656SQ0TN34
def template_fields(table: dict, version: str, out: Path) -> dict[str, str]:
    """The @KEY@ values of `table` at `version`, with the manifest path relative to `out`."""
    manifest = Path(ROOT / table["manifest"])
    deps = [f"{d}=={version}" for d in table["depends"]]
    note = ""
    if deps:
        note = "Installing it also installs " + ", ".join(f"`{d}`" for d in deps) + " (same version).\n\n"
    return {
        "NAME": table["name"],
        "VERSION": version,
        "SUMMARY": table["summary"],
        "KEYWORDS": json.dumps(table["keywords"]),
        "DEPENDENCIES": json.dumps(deps),
        "MANIFEST": Path(os.path.relpath(manifest, out)).as_posix(),
        "DEPENDS_NOTE": note,
    }


# frob:ticket 01MBAAPF0YXKNCRW656SQ0TN34
def write_project(out: Path, fields: dict[str, str]) -> None:
    """Write pyproject.toml, README.md and LICENSE into `out` from the templates."""
    out.mkdir(parents=True, exist_ok=True)
    (out / "pyproject.toml").write_text(fill((HERE / "pyproject.template.toml").read_text(), fields))
    (out / "README.md").write_text(fill((HERE / "readme.template.md").read_text(), fields))
    shutil.copyfile(HERE / "LICENSE", out / "LICENSE")


# frob:ticket 01MBAAPF0YXKNCRW656SQ0TN34
def render(name: str, out: Path) -> None:
    """Write the maturin project of product `name` into `out`."""
    table = product_named(name)
    version = lockstep_version()
    write_project(out, template_fields(table, version, out))
    log.info("rendered %s %s into %s", table["name"], version, out)


def main(argv: list[str]) -> int:
    """Dispatch the three subcommands."""
    # frob:accept COH002 because="argv dispatch is the script entry point; each branch is a single subcommand call, not a decision on computed data"
    # frob:accept LOG001 because="standalone CLI script outside the logging module; this is its single logging configuration point"
    logging.basicConfig(level=logging.INFO, format="render: %(message)s", stream=sys.stderr)
    if argv == ["list"]:
        # frob:accept LOG001 because="stdout is the product: callers (CI, shell) read the product names from it"
        print("\n".join(p["name"] for p in products()))
    elif argv == ["version"]:
        # frob:accept LOG001 because="stdout is the product: callers (CI, shell) read the version from it"
        print(lockstep_version())
    elif len(argv) == 3 and argv[0] == "render":
        render(argv[1], Path(argv[2]).resolve())
    else:
        log.error("%s", __doc__)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
