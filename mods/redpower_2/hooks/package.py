#!/usr/bin/env python3
"""Assemble redpower_2 as one 26.4.1 native mod package in target/package/redpower_2.

Horizon wants a single flat folder: horizon-mod.toml, data/, assets/, Cargo.toml, src/, with
local crates under src/ and only .rs and .toml files carried from them.
"""

import re
import shutil
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
MOD = HERE.parent
REPO = MOD.parent.parent
OUT = REPO / "target" / "package" / "redpower_2"
SDK = REPO / "target" / "horizon-latest"
MIXINS = "4b21053b491513f3991272cca1898e39889de06c"
API = ".horizon/sdk/api/crates/horizon-mod-api"


def inline_bytes(source: Path, text: str) -> str:
    """`include_bytes!` spelled out: the package carries no data files beside the code."""
    return re.sub(
        r'include_bytes!\(\s*"([^"]+)"\s*\)',
        lambda m: "&[" + ",".join(map(str, (source.parent / m[1]).read_bytes())) + "]",
        text,
    )


def copy_code(source: Path, dest: Path) -> None:
    for path in source.rglob("*.rs"):
        target = dest / path.relative_to(source)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(inline_bytes(path, path.read_text()))


def local_crate(name: str, source: Path, dependencies: str) -> None:
    manifest = (source / "Cargo.toml").read_text()
    head = manifest[: manifest.index("[dependencies]")]
    dest = OUT / "src" / name
    copy_code(source / "src", dest / "src")
    (dest / "Cargo.toml").write_text(f"{head}[dependencies]\n{dependencies}")


def main() -> None:
    if OUT.exists():
        shutil.rmtree(OUT)
    shutil.copytree(MOD / "content", OUT)
    revision = subprocess.check_output(["git", "-C", str(SDK), "rev-parse", "HEAD"], text=True).strip()
    manifest = (OUT / "horizon-mod.toml").read_text().rstrip()
    (OUT / "horizon-mod.toml").write_text(
        f'{manifest}\n\n[native]\ngame = "26.4.1"\nhorizon = "{revision}"\nmixins = "{MIXINS}"\n'
    )
    serde = 'serde = { version = "1.0", features = ["derive"] }\nserde_json = "1.0"\n'
    local_crate("rekkit_core", REPO / "crates" / "rekkit_core", serde)
    local_crate("redpower_2", MOD, f'rekkit_core = {{ path = "../rekkit_core" }}\n{serde}')
    copy_code(HERE / "src", OUT / "src")
    (OUT / "Cargo.toml").write_text(
        '[package]\nname = "redpower_2_hooks"\nversion = "0.1.0"\nedition = "2024"\n\n'
        "[dependencies]\n"
        f'mod_api = {{ package = "horizon-mod-api", path = "{API}" }}\n'
        'rp2 = { package = "redpower_2", path = "src/redpower_2" }\n'
        'serde_json = "1.0"\nlog = "0.4"\n'
    )
    print(OUT)


if __name__ == "__main__":
    main()
