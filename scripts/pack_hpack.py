#!/usr/bin/env python3
"""Build a Horizon modpack (.hpack) combining all Rekkit release .hmod files with
the skipped official Horizon registry mods (EnderStorage, ComputerCraft, JEI, AE2).

Format follows horizon/crates/horizon-mod-package/src/modpack.rs (format = 1):
a zip containing `horizon-modpack.toml` with `[[mods]]` entries pinned by id,
version, and lowercase hex SHA-256.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
import tomllib
import urllib.error
import urllib.request
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REGISTRY_INDEX_URL = "https://horizon-rust.github.io/horizon-mods/index.json"
ID_RE = re.compile(r"^[a-z0-9_]{1,64}$")
SHA_RE = re.compile(r"^[0-9a-f]{64}$")
VERSION_RE = re.compile(r"^(\d+(?:\.\d+)*)(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?$")

# Skipped mods already hosted on Horizon's official registry (planning/priority.md).
# Live lookup against REGISTRY_INDEX_URL is attempted first for the target game
# version; these verified 26.4.1 pins are used only as an offline fallback.
EXTERNAL_REGISTRY_MODS: list[dict[str, str]] = [
    {
        "id": "enderstorage",
        "version": "0.2.26",
        "sha256": "e49b36ca5728fd5da047ef7747ec97c12d76d0c86f6382c1d6b6c4f4aedfa193",
        "game": "26.4.1",
    },
    {
        "id": "computercraft",
        "version": "0.2.88",
        "sha256": "71124d48afc2f5f7b247ac9549f33f2ba4efe487d7451957113b0460f345bbd2",
        "game": "26.4.1",
    },
    {
        "id": "jei_horizon",
        "version": "0.5.0",
        "sha256": "588612bdddc31559874a7185d1e8307321382437adbe104dd18fa4c557dd306b",
        "game": "26.4.1",
    },
    {
        "id": "ae2_horizon",
        "version": "0.8.7-preview.12.1",
        "sha256": "4f4b10fa6c335d0215e5762290925ea1a586043296df9eb23e2126560e7ff952",
        "game": "26.4.1",
    },
]


def version_key(version: str) -> tuple:
    m = VERSION_RE.match(version)
    if not m:
        return ((), 0, ())
    core = tuple(int(p) for p in m.group(1).split("."))
    core += (0,) * (4 - len(core))
    pre = m.group(2)
    if pre is None:
        return core, 1, ()
    return core, 0, tuple((0, int(p), "") if p.isdigit() else (1, 0, p) for p in pre.split("."))


def read_hmods(hmods_dir: Path) -> list[dict[str, str]]:
    """Read every .hmod in hmods_dir, keeping the newest version per mod id."""
    best: dict[str, dict[str, str]] = {}
    for path in sorted(hmods_dir.glob("*.hmod")):
        data = path.read_bytes()
        sha256 = hashlib.sha256(data).hexdigest()
        with zipfile.ZipFile(path) as zf:
            manifest = tomllib.loads(zf.read("horizon-mod.toml").decode("utf-8"))
        mod_id = str(manifest["id"])
        ver = str(manifest["version"])
        prev = best.get(mod_id)
        if prev is None or version_key(ver) > version_key(prev["version"]):
            best[mod_id] = {"id": mod_id, "version": ver, "sha256": sha256}
    return [best[k] for k in sorted(best)]


def fetch_registry_index(url: str) -> dict | None:
    try:
        req = urllib.request.Request(url, headers={"User-Agent": "rekkit-pack-hpack/1.0"})
        with urllib.request.urlopen(req, timeout=20) as resp:
            return json.loads(resp.read().decode("utf-8"))
    except (OSError, urllib.error.URLError, ValueError) as exc:
        print(f"note: could not fetch {url} ({exc}); using pinned fallback versions", file=sys.stderr)
        return None


def resolve_external_mods(game: str, index_url: str | None) -> list[dict[str, str]]:
    index = fetch_registry_index(index_url) if index_url else None
    by_id: dict[str, dict] = {}
    if index:
        for proj in index.get("projects", []):
            pid = proj.get("id")
            if isinstance(pid, str):
                by_id[pid] = proj

    resolved: list[dict[str, str]] = []
    for fallback in EXTERNAL_REGISTRY_MODS:
        pid = fallback["id"]
        chosen = None
        proj = by_id.get(pid)
        if proj:
            versions = [
                v for v in proj.get("versions", [])
                if v.get("game") == game and isinstance(v.get("file"), dict) and v["file"].get("sha256")
            ]
            if versions:
                versions.sort(key=lambda v: version_key(str(v.get("version", ""))), reverse=True)
                top = versions[0]
                chosen = {
                    "id": pid,
                    "version": str(top["version"]),
                    "sha256": str(top["file"]["sha256"]).lower(),
                }
        if chosen:
            print(f"  registry {pid}: {chosen['version']} ({chosen['sha256'][:12]}) [live]")
            resolved.append(chosen)
        else:
            print(f"  registry {pid}: {fallback['version']} ({fallback['sha256'][:12]}) [pinned]")
            resolved.append({"id": pid, "version": fallback["version"], "sha256": fallback["sha256"]})
    return resolved


def render_manifest(
    pack_id: str,
    name: str,
    version: str,
    description: str,
    authors: list[str],
    game: str,
    mods: list[dict[str, str]],
) -> str:
    def q(s: str) -> str:
        return json.dumps(s, ensure_ascii=False)

    lines = [
        "format = 1",
        f"id = {q(pack_id)}",
        f"name = {q(name)}",
        f"version = {q(version)}",
        f"description = {q(description)}",
        f"authors = [{', '.join(q(a) for a in authors)}]",
        f"game = {q(game)}",
        "",
    ]
    for mod in mods:
        lines.extend([
            "[[mods]]",
            f"id = {q(mod['id'])}",
            f"version = {q(mod['version'])}",
            f"sha256 = {q(mod['sha256'])}",
            "on = true",
            "",
        ])
    return "\n".join(lines)


def validate_manifest(text: str) -> dict:
    m = tomllib.loads(text)
    if m.get("format") != 1:
        raise SystemExit(f"ERROR: invalid format {m.get('format')!r}")
    if not ID_RE.fullmatch(str(m.get("id", ""))):
        raise SystemExit(f"ERROR: invalid pack id {m.get('id')!r}")
    seen: set[str] = set()
    for pm in m.get("mods", []):
        mid = str(pm.get("id", ""))
        ver = str(pm.get("version", ""))
        sha = str(pm.get("sha256", ""))
        if not ID_RE.fullmatch(mid) or not ver or not SHA_RE.fullmatch(sha):
            raise SystemExit(f"ERROR: invalid mod entry {pm!r}")
        if mid in seen:
            raise SystemExit(f"ERROR: duplicate mod id {mid!r}")
        seen.add(mid)
    return m


def main() -> int:
    ap = argparse.ArgumentParser(description="Build a Rekkit .hpack modpack archive.")
    ap.add_argument("--version", required=True, help="Modpack version (e.g. 0.1.0).")
    ap.add_argument("--hmods-dir", type=Path, required=True, help="Directory of Rekkit .hmod release artifacts.")
    ap.add_argument("--out", type=Path, required=True, help="Output .hpack path.")
    ap.add_argument("--id", dest="pack_id", default="rekkit", help="Modpack id ([a-z0-9_]{1,64}).")
    ap.add_argument("--name", default="Rekkit", help="Modpack display name.")
    ap.add_argument("--game", default="26.4.1", help="Target Minecraft version.")
    ap.add_argument("--registry-index-url", default=REGISTRY_INDEX_URL, help="Horizon registry index.json URL (empty to skip live fetch).")
    args = ap.parse_args()

    rekkit_mods = read_hmods(args.hmods_dir)
    if not rekkit_mods:
        raise SystemExit(f"ERROR: no .hmod files found in {args.hmods_dir}")
    for m in rekkit_mods:
        print(f"  rekkit   {m['id']}: {m['version']} ({m['sha256'][:12]})")

    external_mods = resolve_external_mods(args.game, args.registry_index_url or None)
    rekkit_ids = {m["id"] for m in rekkit_mods}
    combined = rekkit_mods + [m for m in external_mods if m["id"] not in rekkit_ids]

    manifest_text = render_manifest(
        pack_id=args.pack_id,
        name=args.name,
        version=args.version,
        description="Classic tech & magic modpack for Horizon: Rekkit ports plus official Horizon registry companions (EnderStorage, CC: Tweaked, JEI, Applied Energistics 2).",
        authors=["Rekkit Contributors"],
        game=args.game,
        mods=combined,
    )
    validate_manifest(manifest_text)

    args.out.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(args.out, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        zi = zipfile.ZipInfo("horizon-modpack.toml", date_time=(2026, 1, 1, 0, 0, 0))
        zf.writestr(zi, manifest_text.encode("utf-8"))

    print(f"Built {args.out} ({args.out.stat().st_size} bytes, {len(combined)} mods)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
