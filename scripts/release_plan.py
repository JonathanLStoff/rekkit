#!/usr/bin/env python3
"""Plan repo-versioned GitHub releases for Rekkit mods (26.4.1 single-package .hmod).

Release model:
  1. Push to `rel-<version>` (e.g. `rel-0.1.0`): builds EVERY complete mod; release `v<version>` holds the modpacks.
  2. Push to `main`: outputs ONLY mods whose version is newer than every build of it so far: the older `v*`
     releases of this repo, the internal draft, and the releases of the mod's own repo.
  The workflow puts each `.hmod` on the mod's own repo and an original-texture copy on the internal draft.

A mod is eligible for release ONLY when ALL FOUR gates pass:
  - Complete: has `hooks/` (26.4.1 single-package) and `content/horizon-mod.toml` (and step 9
    Package closed if tracked in `issues/`).
  - Renamed: `mods/<id>/rekkit-release.json` exists with `"brand_approved": true`.
  - Own art: 0 original copied assets (`original_assets(mod_dir) == []`).
  - Sound: no fault a player would notice at once (`crack_checks.serious`).
  - Played: every scenario passed in the game as it is now written (`played.py`).

Usage:
  python3 scripts/release_plan.py --mode rel --release-tag v0.1.0 --exclude example_mod
  python3 scripts/release_plan.py --mode main --exclude example_mod
  python3 scripts/release_plan.py --mod rustpower_2
  python3 scripts/release_plan.py --mod rustpower_2 --assets   # only list its original copied assets
"""
from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
if str(ROOT / "scripts") not in sys.path:
    sys.path.insert(0, str(ROOT / "scripts"))
import crack_checks  # noqa: E402
import mod_license  # noqa: E402
import needed_mods  # noqa: E402
import played  # noqa: E402
MODS_ROOT = ROOT / "mods"
INTERNAL_DRAFT = "internal-original-art"
VERSION_RE = re.compile(r"^(\d+(?:\.\d+)*)(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?$")
CLOSING_STATUSES = {"done", "fixed", "wontfix", "duplicate", "cannot-reproduce", "obsolete", "closed"}


def version_key(version: str) -> tuple | None:
    m = VERSION_RE.match(version)
    if not m:
        return None
    core = tuple(int(p) for p in m.group(1).split("."))
    core += (0,) * (4 - len(core))
    pre = m.group(2)
    if pre is None:
        return core, 1, ()
    return core, 0, tuple((0, int(p), "") if p.isdigit() else (1, 0, p) for p in pre.split("."))


def original_assets(mod_dir: Path) -> list[str]:
    """PNG/OGG/WAV files under content/assets/ that are still copied originals or unaccounted for."""
    meta_map = ROOT / "planning" / "mod-meta" / mod_dir.name / "asset-map.json"
    map_path = meta_map if meta_map.is_file() else (mod_dir / "asset-map.json")
    try:
        amap = json.loads(map_path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        amap = {}
    own = {
        e["out"]
        for key in ("slices", "copies", "generated")
        for e in amap.get(key, [])
        if e.get("out") and e.get("origin", "original" if key != "generated" else "generated") != "original"
    }
    assets = mod_dir / "content" / "assets"
    files = sorted(p for p in assets.rglob("*") if p.suffix.lower() in (".png", ".ogg", ".wav")) if assets.is_dir() else []
    return [p.relative_to(mod_dir).as_posix() for p in files if p.relative_to(mod_dir).as_posix() not in own]


def brand_approved(mod_dir: Path) -> bool:
    p = mod_dir / "rekkit-release.json"
    if not p.is_file():
        return False
    try:
        return bool(json.loads(p.read_text(encoding="utf-8")).get("brand_approved"))
    except (OSError, ValueError):
        return False


def mod_version(mod_dir: Path) -> str | None:
    p = mod_dir / "content" / "horizon-mod.toml"
    if not p.is_file():
        return None
    try:
        v = tomllib.loads(p.read_text(encoding="utf-8")).get("version")
        return str(v) if v else None
    except Exception:
        return None


def latest_repo_release() -> tuple[str, dict[str, str]]:
    """Return (release_tag, {mod_id: highest_uploaded_version}) for the current repo release."""
    tag = ""
    uploaded: dict[str, str] = {}
    if shutil.which("gh"):
        r = subprocess.run(
            ["gh", "release", "list", "--limit", "20", "--json", "tagName,isDraft"],
            cwd=ROOT, capture_output=True, text=True,
        )
        if r.returncode == 0 and r.stdout.strip():
            try:
                rels = json.loads(r.stdout)
                for rel in rels:
                    if not rel.get("isDraft") and re.match(r"^v?\d+\.\d+", rel.get("tagName", "")):
                        tag = rel["tagName"]
                        break
            except ValueError:
                pass
    if not tag:
        r = subprocess.run(["git", "-C", str(ROOT), "tag", "--sort=-v:refname"], capture_output=True, text=True)
        for ln in (r.stdout or "").splitlines():
            if re.match(r"^v?\d+\.\d+", ln.strip()):
                tag = ln.strip()
                break
    owners = {"": [tag, INTERNAL_DRAFT] if tag else [INTERNAL_DRAFT]}
    own_repo = set()
    for stamp in sorted(MODS_ROOT.glob("*/rekkit-release.json")):
        try:
            url = json.loads(stamp.read_text(encoding="utf-8")).get("standalone_repo") or ""
        except (OSError, ValueError):
            continue
        if url:
            own_repo.add(stamp.parent.name)
            owners[url.removeprefix("https://github.com/").rstrip("/").removesuffix(".git")] = [""]
    for repo, tags in owners.items() if shutil.which("gh") else ():
        for release in tags:
            r = subprocess.run(
                ["gh", "release", "view", *([release] if release else []), *(["--repo", repo] if repo else []), "--json", "assets"],
                cwd=ROOT, capture_output=True, text=True,
            )
            for a in json.loads(r.stdout).get("assets", []) if r.returncode == 0 and r.stdout.strip() else []:
                m = re.fullmatch(r"([a-z0-9_]+)-(\d+(?:\.\d+)*(?:-[0-9A-Za-z.-]+)?)\.hmod", a.get("name", "").replace("-original-art.hmod", ".hmod"))
                if m and release == INTERNAL_DRAFT and m[1] in own_repo:
                    continue  # released only once it is on its own repo
                if m and (m[1] not in uploaded or (version_key(m[2]) or ()) > (version_key(uploaded[m[1]]) or ())):
                    uploaded[m[1]] = m[2]
    return tag, uploaded


def faults_of(mod_id: str) -> list[str]:
    waits = [f"needs {i}, which is not released yet" for i in needed_mods.ours(mod_id) if not brand_approved(MODS_ROOT / i)]
    return waits + crack_checks.serious(mod_id) + [f"{len(names)} scenario(s) {why}, as '{names[0]}'" for why, names in played.open_ends(mod_id).items()]


def main() -> int:
    ap = argparse.ArgumentParser(description="Plan repo-versioned GitHub releases for Rekkit mods.")
    ap.add_argument("--mode", choices=("rel", "main"), default="main")
    ap.add_argument("--release-tag", default="", help="Target release tag for --mode rel (e.g. v0.1.0)")
    ap.add_argument("--exclude", action="append", default=[], help="Mod IDs to exclude")
    ap.add_argument("--mod", help="Check a single mod ID")
    ap.add_argument("--assets", action="store_true", help="Only list the original copied assets a mod (--mod) still has")
    args = ap.parse_args()

    if args.assets:
        if not args.mod or not (MODS_ROOT / args.mod).is_dir():
            ap.error("--assets needs --mod with a folder under mods/")
        print("\n".join(original_assets(MODS_ROOT / args.mod)) or "none")
        return 0

    excludes = set(args.exclude)
    if args.mod:
        mod_dirs = [MODS_ROOT / args.mod]
    else:
        mod_dirs = sorted(p for p in MODS_ROOT.iterdir() if p.is_dir() and p.name not in excludes)

    if args.mode == "rel":
        release_tag = args.release_tag
        if not release_tag:
            print("ERROR: --release-tag is required for --mode rel", file=sys.stderr)
            return 1
        uploaded_versions: dict[str, str] = {}
    else:
        release_tag, uploaded_versions = latest_repo_release()

    matrix: list[dict] = []
    for mod_dir in mod_dirs:
        mod_id = mod_dir.name
        ver = mod_version(mod_dir)
        if not ver or not version_key(ver):
            print(f"  skip {mod_id}: no valid version in content/horizon-mod.toml")
            continue
        if not (mod_dir / "hooks" / "Cargo.toml").is_file():
            print(f"  skip {mod_id} {ver}: no 26.4.1 hooks/ crate yet")
            continue
        if not brand_approved(mod_dir):
            print(f"  hold {mod_id} {ver}: not renamed/brand-approved yet (run `make rename-mod MOD={mod_id}`)")
            continue
        if orig := original_assets(mod_dir):
            if not mod_license.keeps_art(mod_id):
                print(f"  hold {mod_id} {ver}: {len(orig)} original copied asset(s) remaining "
                      f"(greenlight after human playtest: `make greenlight MOD={mod_id}`)")
                continue

        if args.mode == "rel":
            if faults := faults_of(mod_id):
                print(f"  hold {mod_id} {ver}: {len(faults)} open point(s) (`make contract-check MOD={mod_id}`, `make played MOD={mod_id}`): {faults[0]}")
                continue
            print(f"  release {mod_id} {ver} -> {release_tag}")
            matrix.append({"id": mod_id, "version": ver, "release_tag": release_tag})
        else:
            prev_ver = uploaded_versions.get(mod_id)
            if prev_ver is None or (version_key(ver) or ()) > (version_key(prev_ver) or ()):
                if faults := faults_of(mod_id):
                    print(f"  hold {mod_id} {ver}: {len(faults)} open point(s) (`make contract-check MOD={mod_id}`, `make played MOD={mod_id}`): {faults[0]}")
                    continue
                print(f"  update {mod_id} {prev_ver or '<new>'} -> {ver} on {release_tag}")
                matrix.append({"id": mod_id, "version": ver, "release_tag": release_tag, "previous_version": prev_ver or ""})
            else:
                print(f"  up-to-date {mod_id} {ver} (on {release_tag})")

    gh_out = os.environ.get("GITHUB_OUTPUT")
    if gh_out:
        with open(gh_out, "a", encoding="utf-8") as f:
            f.write(f"matrix={json.dumps(matrix)}\n")
            f.write(f"count={len(matrix)}\n")
            f.write(f"release_tag={release_tag}\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
