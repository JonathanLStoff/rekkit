#!/usr/bin/env python3
"""Assemble a mod with a hooks/ crate as one 26.4.1 native mod package in target/package/<id>.

Horizon wants a single flat folder: horizon-mod.toml, data/, assets/, Cargo.toml, src/, with
local crates under src/ and only .rs and .toml files carried from them.

    package_hooks.py <id>          for the checked-out horizon/ submodule
    package_hooks.py <id> <rev>    for another Horizon commit (one with a published SDK, to build and play)
"""

import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
import urllib.request
from pathlib import Path

import checkout
import strip_code_comments

REPO = Path(__file__).resolve().parent.parent
ID = sys.argv[1] if __name__ == "__main__" else ""  # imported (e2e_harness.py): only the helpers are used
MOD = REPO / "mods" / ID
HOOKS = MOD / "hooks"
OUT = REPO / "target" / "package" / ID
SDK = Path(os.environ["HORIZON_GIT"]) if os.environ.get("HORIZON_GIT") else checkout.shared("horizon")
MIXINS = "4b21053b491513f3991272cca1898e39889de06c"
API = ".horizon/sdk/api/crates/horizon-mod-api"


KNOWN = ("serde", "serde_json")  # what every packaged crate gets
# What serde brings in. The launcher refuses a mod that moves a package the game has locked.
SHARED = ("serde_core", "serde_derive", "itoa", "memchr", "zmij", "syn", "quote", "proc-macro2", "unicode-ident", "log")


def resolve_revision(requested_rev: str) -> str:
    """Resolve requested_rev to a 40-hex commit SHA (local horizon/ first, then GitHub API for short SHAs, else git fetch)."""
    if re.fullmatch(r"[0-9a-fA-F]{40}", requested_rev):
        return requested_rev.lower()
    r = subprocess.run(["git", "-C", str(SDK), "rev-parse", "--verify", f"{requested_rev}^{{commit}}"],
                       capture_output=True, text=True)
    if r.returncode == 0 and r.stdout.strip():
        return r.stdout.strip()
    if re.fullmatch(r"[0-9a-fA-F]{7,39}", requested_rev):
        req = urllib.request.Request(
            f"https://api.github.com/repos/horizon-rust/horizon/commits/{requested_rev}",
            headers={"Accept": "application/vnd.github.sha", "User-Agent": "rekkit-package-hooks"},
        )
        try:
            with urllib.request.urlopen(req, timeout=15) as resp:
                sha = resp.read().decode("utf-8").strip()
                if re.fullmatch(r"[0-9a-fA-F]{40}", sha):
                    return sha.lower()
        except Exception:
            pass
    subprocess.check_call(["git", "-C", str(SDK), "fetch", "--depth", "1", "origin", requested_rev])
    r = subprocess.run(["git", "-C", str(SDK), "rev-parse", "--verify", "FETCH_HEAD^{commit}"],
                       capture_output=True, text=True, check=True)
    return r.stdout.strip()


def load_lock(revision: str) -> list[dict]:
    """Read every [[package]] entry from the pinned Horizon revision's Cargo.lock (local git or GitHub raw)."""
    r = subprocess.run(["git", "-C", str(SDK), "show", f"{revision}:Cargo.lock"], capture_output=True, text=True, encoding="utf-8")
    if r.returncode == 0 and r.stdout.strip():
        return tomllib.loads(r.stdout)["package"]
    url = f"https://raw.githubusercontent.com/horizon-rust/horizon/{revision}/Cargo.lock"
    with urllib.request.urlopen(url, timeout=30) as resp:
        return tomllib.loads(resp.read().decode("utf-8"))["package"]


def pins(packages: list[dict]) -> dict[str, str]:
    """The game's own version of every package it has locked (the newest, when it has two)."""
    found: dict[str, str] = {}
    for package in packages:
        found[package["name"]] = max(
            found.get(package["name"], "0"), package["version"], key=lambda v: [int(n) for n in re.findall(r"\d+", v)]
        )
    return found


def locked_with(packages: list[dict], roots: tuple[str, ...]) -> list[dict]:
    """The game's locked packages for `roots` and everything they need, in order."""
    by_name: dict[str, list[dict]] = {}
    for pkg in packages:
        by_name.setdefault(pkg["name"], []).append(pkg)

    def pick(name: str, version: str | None = None) -> dict:
        cands = by_name[name]
        if version:
            for cand in cands:
                if cand["version"] == version:
                    return cand
        return max(cands, key=lambda c: [int(n) for n in re.findall(r"\d+", c["version"])])

    seen: dict[tuple[str, str], dict] = {}
    stack = [pick(name) for name in roots]
    while stack:
        pkg = stack.pop()
        key = (pkg["name"], pkg["version"])
        if key in seen:
            continue
        seen[key] = pkg
        for dep in pkg.get("dependencies", []):
            parts = dep.split()
            stack.append(pick(parts[0], parts[1] if len(parts) > 1 else None))
    return [pkg for _, pkg in sorted(seen.items())]


def fits(wanted: str, version: str) -> bool:
    """Whether cargo would take `version` for a dependency on `wanted` ("1", "0.18", "=1.2.3")."""
    got = re.fullmatch(r"([=^]?)(\d+(?:\.\d+){0,2})(?:\+.*)?", wanted.strip())
    if not got:
        return False
    want, have = ([int(n) for n in v.split(".")] for v in (got[2], re.match(r"\d+\.\d+\.\d+", version)[0]))
    if got[1] == "=":
        return have[: len(want)] == want
    keep = next((i for i, n in enumerate(want) if n), len(want) - 1) + 1  # up to the first number that is not 0
    return have[:keep] == want[:keep] and have >= want


def own_crates(manifest: Path, pin: dict[str, str], known: tuple[str, ...]) -> dict[str, str]:
    """The crates.io crates a manifest names beside `known`, each with its line for the package. The game must have
    them: a mod is built with the game's own version of each."""
    found: dict[str, str] = {}
    for name, spec in tomllib.loads(manifest.read_text(encoding="utf-8")).get("dependencies", {}).items():
        spec = spec if isinstance(spec, dict) else {"version": spec}
        if name in known or "path" in spec:
            continue
        if name not in pin:
            raise SystemExit(f"{manifest}: the game has no crate {name}, and a mod may only use the ones it has")
        if other := set(spec) - {"version", "features", "default-features"}:
            raise SystemExit(f"{manifest}: {name}: a package cannot carry {', '.join(sorted(other))}")
        if not fits(str(spec.get("version", "")), pin[name]):
            raise SystemExit(f"{manifest}: {name}: the game has {pin[name]}, not {spec.get('version')}; ask for that one")
        extra = "".join(f", {key} = {json.dumps(spec[key])}" for key in ("features", "default-features") if key in spec)
        found[name] = f'{name} = {{ version = "={pin[name]}"{extra} }}\n'
    return found


def write_cargo_lock(packages: list[dict], roots: tuple[str, ...]) -> None:
    """Write a deterministic Cargo.lock containing the exact crates.io pins from Horizon's Cargo.lock.

    Horizon's native mod builder refuses packages that depend on crates.io crates without a
    Cargo.lock listing those exact versions and checksums.
    """
    lines = [
        "# This file is automatically @generated by scripts/package_hooks.py.",
        "# It is not intended for manual editing.",
        "version = 4",
        "",
    ]
    for pkg in locked_with(packages, roots):
        lines.append("[[package]]")
        lines.append(f'name = "{pkg["name"]}"')
        lines.append(f'version = "{pkg["version"]}"')
        if "source" in pkg:
            lines.append(f'source = "{pkg["source"]}"')
        if "checksum" in pkg:
            lines.append(f'checksum = "{pkg["checksum"]}"')
        if pkg.get("dependencies"):
            lines.append("dependencies = [")
            for dep in pkg["dependencies"]:
                lines.append(f' "{dep}",')
            lines.append("]")
        lines.append("")
    (OUT / "Cargo.lock").write_text("\n".join(lines), encoding="utf-8")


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
        code = inline_bytes(path, path.read_text(encoding="utf-8"))
        target.write_text(strip_code_comments.strip_rust_comments(code), encoding="utf-8")


def code_folders(mod_id: str) -> dict[str, Path]:
    """Where a package keeps its .rs files: each folder in it, and the folder main() fills it from."""
    mod, crates = REPO / "mods" / mod_id, REPO / "crates"
    return {"src": mod / "hooks" / "src", f"src/{mod_id}/src": mod / "src",
            "src/rekkit_core/src": crates / "rekkit_core" / "src", "src/rekkit_hooks/src": crates / "rekkit_hooks" / "src"}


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
    (dest / "Cargo.toml").write_text(
        strip_code_comments.strip_toml_comments(f"{head}[dependencies]\n{dependencies}"),
        encoding="utf-8",
    )


CUBE = REPO / "crates" / "rekkit_core" / "content" / "creative_energy_cube"
REGISTER = re.compile(r"fn register\(\s*&self,\s*(\w+): &mut dyn Registrar,\s*(\w+): &RegistrationContext,?\s*\)\s*\{")


def add_creative_cube() -> None:
    """Give the package its own creative energy cube (crates/rekkit_core/content, rekkit_hooks::creative_cube): every mod carries
    one under its own namespace, since two mods cannot share one, in the mod's first creative tab."""
    for path in sorted(p for p in CUBE.rglob("*") if p.is_file()):
        target = OUT / path.relative_to(CUBE).as_posix().replace("_mod_", ID)
        target.parent.mkdir(parents=True, exist_ok=True)
        if path.suffix == ".json":
            target.write_text(path.read_text(encoding="utf-8").replace("_mod_", ID), encoding="utf-8")
        else:
            shutil.copy2(path, target)
    lang = OUT / "assets" / ID / "lang" / "en_us.json"
    names = json.loads(lang.read_text(encoding="utf-8")) if lang.is_file() else {}
    names[f"block.{ID}.creative_energy_cube"] = "Creative Energy Cube"
    lang.parent.mkdir(parents=True, exist_ok=True)
    lang.write_text(json.dumps(names, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    for tab in sorted((OUT / "data" / ID / "horizon" / "creative_tab").glob("*.json"))[:1]:
        listed = json.loads(tab.read_text(encoding="utf-8"))
        listed.setdefault("items", []).append(f"{ID}:creative_energy_cube")
        tab.write_text(json.dumps(listed, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    lib = OUT / "src" / "lib.rs"
    code = lib.read_text(encoding="utf-8")
    found = REGISTER.search(code)
    if not found:
        raise SystemExit(f"{ID}: hooks/src/lib.rs has no `fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {{`: "
                         "the creative energy cube is registered there")
    name = "r" if found[1].startswith("_") else found[1]
    head = found[0].replace(f"{found[1]}: &mut", f"{name}: &mut", 1)
    lib.write_text(f"{code[:found.start()]}{head}\n        rekkit_hooks::creative_cube::register({name});{code[found.end():]}", encoding="utf-8")


def main() -> None:
    if OUT.exists():
        shutil.rmtree(OUT)
    shutil.copytree(MOD / "content", OUT)
    for lic_name in ("LICENSE.txt", "LICENSE"):
        lic_file = MOD / lic_name
        if lic_file.is_file():
            shutil.copy2(lic_file, OUT / lic_name)
            break
    if (MOD / "NOTICE").is_file():
        shutil.copy2(MOD / "NOTICE", OUT / "NOTICE")
    requested_rev = sys.argv[2] if sys.argv[2:] else os.environ.get("HORIZON_REV", "").strip() or "HEAD"
    revision = resolve_revision(requested_rev)
    manifest = (OUT / "horizon-mod.toml").read_text(encoding="utf-8").rstrip()
    (OUT / "horizon-mod.toml").write_text(
        f'{manifest}\n\n[native]\ngame = "26.4.1"\nhorizon = "{revision}"\nmixins = "{MIXINS}"\n',
        encoding="utf-8",
    )
    packages = load_lock(revision)
    pin = pins(packages)
    serde = (
        f'serde = {{ version = "={pin["serde"]}", features = ["derive"] }}\nserde_json = "={pin["serde_json"]}"\n'
    )
    local_crate("rekkit_core", REPO / "crates" / "rekkit_core", serde)
    # A path dependency is read from the folder of the crate that names it.
    api = f'mod_api = {{ package = "horizon-mod-api", path = "../../{API}" }}\n'
    core = shared("rekkit_core", "..")
    local_crate("rekkit_hooks", REPO / "crates" / "rekkit_hooks", f'{api}{core}{serde}log = "={pin["log"]}"\n')
    own = own_crates(MOD / "Cargo.toml", pin, KNOWN)
    local_crate(ID, MOD, core + serde + "".join(own.values()))
    hooks_own = own_crates(HOOKS / "Cargo.toml", pin, KNOWN + SHARED)
    roots = tuple({**own, **hooks_own})
    # What those bring in is pinned like what serde brings in.
    brought = {pkg["name"]: pkg["version"] for pkg in locked_with(packages, roots)}
    brought = {name: version for name, version in brought.items() if name not in (*KNOWN, *SHARED, *hooks_own)}
    copy_code(HOOKS / "src", OUT / "src")
    add_creative_cube()
    # The name the hooks crate calls the mod's own crate by.
    hooks_toml = tomllib.loads((HOOKS / "Cargo.toml").read_text(encoding="utf-8"))
    mod_pkg = tomllib.loads((MOD / "Cargo.toml").read_text(encoding="utf-8")).get("package", {})
    hooks_pkg = hooks_toml.get("package", {})
    crates = hooks_toml["dependencies"]
    alias = next(name for name, spec in crates.items() if isinstance(spec, dict) and spec.get("path") == "..")
    pkg_authors = hooks_pkg.get("authors") or mod_pkg.get("authors") or []
    pkg_repo = hooks_pkg.get("repository") or mod_pkg.get("repository") or ""
    extra_pkg = ""
    if pkg_authors:
        extra_pkg += f"authors = {json.dumps(pkg_authors, ensure_ascii=False)}\n"
    if pkg_repo:
        extra_pkg += f"repository = {json.dumps(pkg_repo)}\n"
    (OUT / "Cargo.toml").write_text(
        f'[package]\nname = "{ID}_hooks"\nversion = "0.1.0"\nedition = "2024"\n{extra_pkg}\n'
        "[dependencies]\n"
        f'mod_api = {{ package = "horizon-mod-api", path = "{API}" }}\n'
        + shared("rekkit_hooks", "src")
        + f'{alias} = {{ package = "{ID}", path = "src/{ID}" }}\n'
        + (shared("rekkit_core", "src") if "rekkit_core" in crates else "")
        + serde
        + "".join(f'{name} = "={pin[name]}"\n' for name in SHARED)
        + "".join(hooks_own.values())
        + "".join(f'{name} = "={version}"\n' for name, version in brought.items()),
        encoding="utf-8",
    )
    write_cargo_lock(packages, KNOWN + SHARED + roots)
    print(OUT)


if __name__ == "__main__":
    main()
