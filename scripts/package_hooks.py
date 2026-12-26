#!/usr/bin/env python3
"""Assemble a mod with a hooks/ crate as one 26.4.1 native mod package in target/package/<id>.

Horizon wants a single flat folder: horizon-mod.toml, data/, assets/, Cargo.toml, src/, with
local crates under src/ and only .rs and .toml files carried from them.

    package_hooks.py <id>          for the checked-out horizon/ submodule
    package_hooks.py <id> <rev>    for another Horizon commit (one with a published SDK, to build and play)
"""

import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
ID = sys.argv[1]
MOD = REPO / "mods" / ID
HOOKS = MOD / "hooks"
OUT = REPO / "target" / "package" / ID
SDK = REPO / "horizon"
MIXINS = "4b21053b491513f3991272cca1898e39889de06c"
API = ".horizon/sdk/api/crates/horizon-mod-api"


# What serde brings in. The launcher refuses a mod that moves a package the game has locked.
SHARED = ("serde_core", "serde_derive", "itoa", "memchr", "zmij", "syn", "quote", "proc-macro2", "unicode-ident", "log")


def pins(revision: str) -> dict[str, str]:
    """The game's own version of every package it has locked (the newest, when it has two)."""
    lock = subprocess.check_output(["git", "-C", str(SDK), "show", f"{revision}:Cargo.lock"], encoding="utf-8")
    found: dict[str, str] = {}
    for package in tomllib.loads(lock)["package"]:
        found[package["name"]] = max(
            found.get(package["name"], "0"), package["version"], key=lambda v: [int(n) for n in re.findall(r"\d+", v)]
        )
    return found


def inline_bytes(source: Path, text: str) -> str:
    """`include_bytes!` and `include_str!` spelled out: the package carries no data files beside the code."""
    text = re.sub(
        r'include_str!\(\s*"([^"]+)"\s*\)',
        lambda m: 'r####"' + (source.parent / m[1]).read_text(encoding="utf-8") + '"####',
        text,
    )
    return re.sub(
        r'include_bytes!\(\s*"([^"]+)"\s*\)',
        lambda m: "&[" + ",".join(map(str, (source.parent / m[1]).read_bytes())) + "]",
        text,
    )


def copy_code(source: Path, dest: Path) -> None:
    for path in source.rglob("*.rs"):
        target = dest / path.relative_to(source)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(inline_bytes(path, path.read_text(encoding="utf-8")), encoding="utf-8")


def shared(name: str, folder: str) -> str:
    """The dependency on this mod's own copy of a shared crate. The game builds every installed mod in one
    workspace, which takes no two packages of a name, so each copy has the mod's in its own."""
    return f'{name} = {{ package = "{name}_{ID}", path = "{folder}/{name}" }}\n'


def local_crate(name: str, source: Path, dependencies: str) -> None:
    manifest = (source / "Cargo.toml").read_text(encoding="utf-8")
    head = manifest[: manifest.index("[dependencies]")]
    if name != ID:
        head = head.replace(f'name = "{name}"', f'name = "{name}_{ID}"', 1)
    dest = OUT / "src" / name
    copy_code(source / "src", dest / "src")
    (dest / "Cargo.toml").write_text(f"{head}[dependencies]\n{dependencies}", encoding="utf-8")


def main() -> None:
    if OUT.exists():
        shutil.rmtree(OUT)
    shutil.copytree(MOD / "content", OUT)
    revision = subprocess.check_output(["git", "-C", str(SDK), "rev-parse", sys.argv[2] if sys.argv[2:] else "HEAD"], text=True).strip()
    manifest = (OUT / "horizon-mod.toml").read_text(encoding="utf-8").rstrip()
    (OUT / "horizon-mod.toml").write_text(
        f'{manifest}\n\n[native]\ngame = "26.4.1"\nhorizon = "{revision}"\nmixins = "{MIXINS}"\n',
        encoding="utf-8",
    )
    pin = pins(revision)
    serde = (
        f'serde = {{ version = "={pin["serde"]}", features = ["derive"] }}\nserde_json = "={pin["serde_json"]}"\n'
    )
    local_crate("rekkit_core", REPO / "crates" / "rekkit_core", serde)
    # A path dependency is read from the folder of the crate that names it.
    api = f'mod_api = {{ package = "horizon-mod-api", path = "../../{API}" }}\n'
    core = shared("rekkit_core", "..")
    local_crate("rekkit_hooks", REPO / "crates" / "rekkit_hooks", f'{api}{core}{serde}log = "={pin["log"]}"\n')
    local_crate(ID, MOD, core + serde)
    copy_code(HOOKS / "src", OUT / "src")
    # The name the hooks crate calls the mod's own crate by.
    crates = tomllib.loads((HOOKS / "Cargo.toml").read_text(encoding="utf-8"))["dependencies"]
    alias = next(name for name, spec in crates.items() if isinstance(spec, dict) and spec.get("path") == "..")
    (OUT / "Cargo.toml").write_text(
        f'[package]\nname = "{ID}_hooks"\nversion = "0.1.0"\nedition = "2024"\n\n'
        "[dependencies]\n"
        f'mod_api = {{ package = "horizon-mod-api", path = "{API}" }}\n'
        + shared("rekkit_hooks", "src")
        + f'{alias} = {{ package = "{ID}", path = "src/{ID}" }}\n'
        + (shared("rekkit_core", "src") if "rekkit_core" in crates else "")
        + serde
        + "".join(f'{name} = "={pin[name]}"\n' for name in SHARED),
        encoding="utf-8",
    )
    print(OUT)


if __name__ == "__main__":
    main()
