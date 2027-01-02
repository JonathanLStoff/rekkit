#!/usr/bin/env python3
"""Build Horizon modpack (.hpack) archives for Rekkit:
  - tekkit      (rekkit-tekkit-<ver>.hpack)      Tekkit Classic 1.2.5 mods only
  - direwolf20  (rekkit-direwolf20-<ver>.hpack)  Direwolf20 1.4.7 mods only
  - agrarian    (rekkit-agrarian-<ver>.hpack)    Agrarian Skies 2 mods only
  - all         (rekkit-<ver>.hpack)             Combined all-in-one (including Voltz/Mekanism)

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

# Official Horizon 26.4.1 registry mods pulled into Rekkit modpacks (planning/priority.md).
# Live lookup against REGISTRY_INDEX_URL is attempted first for the target game
# version; these verified 26.4.1 pins are used only as an offline fallback.
EXTERNAL_REGISTRY_MODS: dict[str, dict[str, str]] = {
    "enderstorage": {
        "id": "enderstorage",
        "version": "0.2.26",
        "sha256": "e49b36ca5728fd5da047ef7747ec97c12d76d0c86f6382c1d6b6c4f4aedfa193",
        "game": "26.4.1",
    },
    "computercraft": {
        "id": "computercraft",
        "version": "0.2.88",
        "sha256": "71124d48afc2f5f7b247ac9549f33f2ba4efe487d7451957113b0460f345bbd2",
        "game": "26.4.1",
    },
    "jei_horizon": {
        "id": "jei_horizon",
        "version": "0.5.0",
        "sha256": "588612bdddc31559874a7185d1e8307321382437adbe104dd18fa4c557dd306b",
        "game": "26.4.1",
    },
    "ae2_horizon": {
        "id": "ae2_horizon",
        "version": "0.8.7-preview.12.1",
        "sha256": "4f4b10fa6c335d0215e5762290925ea1a586043296df9eb23e2126560e7ff952",
        "game": "26.4.1",
    },
    "mekanism_horizon": {
        "id": "mekanism_horizon",
        "version": "0.7.0",
        "sha256": "81e009141fabfeb00d50cab23b9160eb4b79eeef61416e47c6c837a640a11867",
        "game": "26.4.1",
    },
    "bigreactors": {
        "id": "bigreactors",
        "version": "0.2.38",
        "sha256": "30fd9d67669f82834bde84677ad8b91c501cd971665b92aa1dc49ad02af125e5",
        "game": "26.4.1",
    },
    "chisel": {
        "id": "chisel",
        "version": "0.2.72",
        "sha256": "78d8d461ac13f210292889430e7c2bf303930c45ff5500684216901b6e9b424f",
        "game": "26.4.1",
    },
    "chunkmap": {
        "id": "chunkmap",
        "version": "0.3.0",
        "sha256": "6742347f25ee2a6e34dfbfc1f8c9b1054f675a56ebc1a969ffad61fd52f4b4f0",
        "game": "26.4.1",
    },
    "bibliocraft": {
        "id": "bibliocraft",
        "version": "0.2.28",
        "sha256": "440333ef16dd956750907243e954431b7884a9f28a3234353d6305a3957a3996",
        "game": "26.4.1",
    },
    "waila": {
        "id": "waila",
        "version": "0.1.1",
        "sha256": "b794193fb59a9096225f5cfee4226697aafc49ecf071334e5458c20e715ab182",
        "game": "26.4.1",
    },
    "accelerateddecay": {
        "id": "accelerateddecay",
        "version": "0.2.5",
        "sha256": "e4997a06c0e373a57349b2bfb5aebb256beaff2935d573a24fa4e13192ba6452",
        "game": "26.4.1",
    },
    "xycraft_core": {
        "id": "xycraft_core",
        "version": "0.1.0-alpha.1",
        "sha256": "c53def1ca904d9d737f197b93cf4f380fef43b8be3e8a3686b82a84387dcf03c",
        "game": "26.4.1",
    },
    "xycraft_world": {
        "id": "xycraft_world",
        "version": "0.1.0-alpha.1",
        "sha256": "6a0f0619efd4d315102180b9b99becb8a59f34131c29418680a058fb543211ff",
        "game": "26.4.1",
    },
    "xycraft_machines": {
        "id": "xycraft_machines",
        "version": "0.1.0-alpha.1",
        "sha256": "4ad387d83cd4a431285346cc04574b12e200bc463d568ce9e6be28a31017fd33",
        "game": "26.4.1",
    },
    "xycraft_override": {
        "id": "xycraft_override",
        "version": "0.1.0-alpha.1",
        "sha256": "aef66506106a20f08e646708cd5435d9370b878a67b9f66b71143b2544c7a401",
        "game": "26.4.1",
    },
    "reliquary": {
        "id": "reliquary",
        "version": "0.1.0-alpha.1",
        "sha256": "73c77c1c27ef0e42ff86889915ff46f76beaf9eef3a54cfd72855a104b3ef787",
        "game": "26.4.1",
    },
}

TEKKIT_REKKIT_MODS: frozenset[str] = frozenset({
    "rustpower_2", "redpower_2",
    "buildrust", "buildcraft",
    "inrustrialcraft_2", "industrialcraft_2",
    "equivalent_rust_2", "equivalent_exchange_2",
    "rustyrails", "rustyrails",
    "oxidized_chests", "iron_chests",
    "compact_solrust", "compact_solars",
    "extra_rustpipes", "additional_pipes",
    "advanced_rustchines", "advanced_machines",
    "power_conrustors", "power_converters",
    "rusty_nether_ores", "nether_ores",
    "wireless_ruststone", "wireless_redstone_cbe",
    "ferris_weaponry", "balkons_weaponmod",
    "ccrustsensors", "ccsensors",
    "charging_rustbench", "charging_bench",
    "dimensional_rustanchors", "dimensional_anchors",
    "inrustrial_nuclear_control", "ic2_nuclear_control",
    "mrfs", "mffs",
    "rusttubes", "tubestuff",
})

DIREWOLF20_REKKIT_MODS: frozenset[str] = frozenset({
    "rustpower_2", "redpower_2",
    "buildrust", "buildcraft",
    "inrustrialcraft_2", "industrialcraft_2",
    "rustyrails", "rustyrails",
    "thermal_rustpansion", "thermal_expansion",
    "forustry", "forestry",
    "oxidized_chests", "iron_chests",
    "compact_solrust", "compact_solars",
    "wireless_ruststone", "wireless_redstone_cbe",
    "thaumrust_3", "thaumcraft_3",
    "twilight_forust", "twilight_forest",
    "mystic_rust", "mystcraft",
    "portal_rust", "portal_gun",
    "gravrust_gun", "gravity_gun",
    "ferris_carts_2", "steves_carts_2",
    "modular_rustsuits", "modular_powersuits",
    "rustorization", "factorization",
    "xyrust", "xycraft",
    "oxidized_shards", "soul_shards",
    "ferris_bees", "extra_bees",
    "rustybiomes_xl", "extrabiomes_xl",
    "rustitation_suite", "gravitation_suite",
    "chargerust_pads", "charge_pads",
    "chickenchunksofrust", "chickenchunks",
    "inrustrial_nuclear_control", "ic2_nuclear_control",
    "mrfs", "mffs",
    "ferrisperipherals", "misc_peripherals",
    "oxidized_pressure_plates", "obsidian_pressure_plates",
    "omnirust", "omnitools",
    "thaumrust_bees", "thaumic_bees",
    "oxidized_reliquary", "xenos_reliquary",
})

AGRARIAN_REKKIT_MODS: frozenset[str] = frozenset({
    "thermal_rustpansion", "thermal_expansion",
    "thermal_rustdation", "thermal_foundation",
    "thermal_rustnamics", "thermal_dynamics",
    "ruststone_arsenal", "redstone_arsenal",
    "forustry", "forestry",
    "oxidized_chests", "iron_chests",
    "oxidized_reliquary", "xenos_reliquary",
    "ferris_bees", "extra_bees",
    "thaumrust_bees", "thaumic_bees",
    "rustic_bees", "magic_bees",
    "genrustry", "gendustry",
    "ex_nihilo", "ex_astris", "extra_utilities",
    "blood_rust", "blood_magic",
    "rustania", "botania",
    "tinkers_ruststruct", "tconstruct",
    "extra_rusttic", "extra_tic",
    "iguana_rust_tweaks", "iguana_tinker_tweaks",
    "thermal_rusting", "thermal_casting",
    "minerustory_reloaded", "minefactory_reloaded",
    "thaumrust_tinkerer", "thaumic_tinkerer",
    "forbidden_rust", "forbidden_magic",
    "autorusty", "automagy",
    "thaumrust_horizons", "thaumic_horizons",
    "thaumrust_energistics", "thaumic_energistics",
    "rusting_gadgets", "witching_gadgets",
    "rust_drawers", "storage_drawers",
    "jarra", "jabba",
    "refined_rustlocation", "refined_relocation",
    "compact_rustorage", "compact_storage",
    "rustinses", "bagginses",
    "ae2_rustuff", "ae2_stuff",
    "autorustager", "autopackager",
    "simply_rustpacks", "simply_jetpacks",
    "solar_rustflux", "solar_flux",
    "rf_rustmill", "rf_windmill",
    "enderrustech", "endertech",
    "recall_rustones", "recall_stones",
    "rustellers_gear", "travellers_gear",
    "rustenters_blocks", "carpenters_blocks",
    "special_rustai", "special_ai",
    "hqm", "pams_harvestcraft", "natura", "mariculture", "magical_crops",
})

PACK_PROFILES: dict[str, dict] = {
    "tekkit": {
        "pack_id": "rekkit_tekkit",
        "name": "Rekkit: Tekkit Classic",
        "description": "Tekkit Classic 1.2.5 mods ported to Horizon (RustPower 2, BuildRust, InrustrialCraft 2, Equivalent Rust 2, plus EnderStorage, CC: Tweaked, JEI, and Chunk Map).",
        "rekkit_allow": TEKKIT_REKKIT_MODS,
        "external_ids": ["enderstorage", "computercraft", "jei_horizon", "chunkmap"],
    },
    "direwolf20": {
        "pack_id": "rekkit_direwolf20",
        "name": "Rekkit: Direwolf20",
        "description": "Direwolf20 1.4.7 mods ported to Horizon plus official Horizon registry companions (EnderStorage, CC: Tweaked, JEI, AE2, Chunk Map).",
        "rekkit_allow": DIREWOLF20_REKKIT_MODS,
        "external_ids": ["enderstorage", "computercraft", "jei_horizon", "ae2_horizon", "chunkmap",
                         "xycraft_core", "xycraft_world", "xycraft_machines", "xycraft_override", "reliquary"],
    },
    "agrarian": {
        "pack_id": "rekkit_agrarian",
        "name": "Rekkit: Agrarian Skies",
        "description": "Agrarian Skies 2 skyblock mods ported to Horizon plus official Horizon registry companions (AE2, JEI, Extreme Reactors, Chisel, Chunk Map).",
        "rekkit_allow": AGRARIAN_REKKIT_MODS,
        "external_ids": ["ae2_horizon", "jei_horizon", "bigreactors", "chisel", "chunkmap", "bibliocraft", "waila", "accelerateddecay",
                         "reliquary", "storagedrawers"],
    },
    "all": {
        "pack_id": "rekkit",
        "name": "Rekkit (Combined)",
        "description": "Combined classic tech & magic modpack for Horizon: Tekkit Classic, Direwolf20, Agrarian Skies, and Voltz/ICBM ports plus Mekanism, EnderStorage, CC: Tweaked, JEI, AE2, Extreme Reactors, Chisel, and Chunk Map.",
        "rekkit_allow": None,
        "external_ids": [
            "enderstorage",
            "computercraft",
            "jei_horizon",
            "ae2_horizon",
            "mekanism_horizon",  # holds Generators and Tools; the game refuses it beside the separate ones
            "bigreactors",
            "chisel",
            "chunkmap",
            "bibliocraft",
            "waila",
            "accelerateddecay",
            "xycraft_core", "xycraft_world", "xycraft_machines", "xycraft_override",
            "reliquary",
            "storagedrawers",  # joins by itself once Horizon lists a 26.4.1 build
            # Planned for Combined pack only once updated from 26.3 -> 26.4.1+:
            # "horizon_ultimine",
        ],
    },
}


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


def read_hmods(hmods_dir: Path, allow: frozenset[str] | None = None) -> list[dict[str, str]]:
    """Read every .hmod in hmods_dir, keeping the newest version per mod id."""
    best: dict[str, dict[str, str]] = {}
    if not hmods_dir.is_dir():
        return []
    for path in sorted(hmods_dir.glob("*.hmod")):
        data = path.read_bytes()
        sha256 = hashlib.sha256(data).hexdigest()
        with zipfile.ZipFile(path) as zf:
            manifest = tomllib.loads(zf.read("horizon-mod.toml").decode("utf-8"))
        mod_id = str(manifest["id"])
        if allow is not None and mod_id not in allow:
            continue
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


def listed_mods(mods: list[dict[str, str]], game: str, index_url: str) -> list[dict[str, str]]:
    """Our mods as Horizon lists them. The launcher installs a pack only when every mod, version and hash in it is listed."""
    index = fetch_registry_index(index_url) or {}
    newest: dict[str, dict[str, str]] = {}
    for project in index.get("projects", []):
        versions = [v for v in project.get("versions", []) if v.get("game") == game]
        if versions:
            top = max(versions, key=lambda v: version_key(str(v["version"])))
            newest[project["id"]] = {"id": project["id"], "version": str(top["version"]), "sha256": top["file"]["sha256"].lower()}
    for mod in mods:
        if mod["id"] not in newest:
            print(f"  left out {mod['id']}: Horizon does not list it yet")
    return [newest[mod["id"]] for mod in mods if mod["id"] in newest]


def resolve_external_mods(external_ids: list[str], game: str, index_url: str | None, until: str = "9999") -> list[dict[str, str]]:
    """The newest listed version of each mod, published on the day `until` or before."""
    index = fetch_registry_index(index_url) if index_url else None
    by_id: dict[str, dict] = {}
    if index:
        for proj in index.get("projects", []):
            pid = proj.get("id")
            if isinstance(pid, str):
                by_id[pid] = proj

    resolved: list[dict[str, str]] = []
    for pid in external_ids:
        fallback = EXTERNAL_REGISTRY_MODS.get(pid)
        chosen = None
        proj = by_id.get(pid)
        if proj:
            versions = [
                v for v in proj.get("versions", [])
                if v.get("game") == game and isinstance(v.get("file"), dict) and v["file"].get("sha256") and v.get("published", "") <= until
            ]
            if versions:
                versions.sort(key=lambda v: version_key(str(v.get("version", ""))), reverse=True)
                top = versions[0]
                chosen = {
                    "id": pid,
                    "version": str(top["version"]),
                    "sha256": str(top["file"]["sha256"]).lower(),
                    "url": str(top["file"]["url"]),
                }
        if chosen:
            print(f"  registry {pid}: {chosen['version']} ({chosen['sha256'][:12]}) [live]")
            resolved.append(chosen)
        elif fallback is None:
            print(f"  left out {pid}: Horizon has no build of it for Minecraft {game} yet")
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
    ap.add_argument("--pack", choices=tuple(PACK_PROFILES.keys()), default="all", help="Modpack profile to build (default: all).")
    ap.add_argument("--version", required=True, help="Modpack version (e.g. 0.1.1).")
    ap.add_argument("--hmods-dir", type=Path, required=True, help="Directory of Rekkit .hmod release artifacts.")
    ap.add_argument("--out", type=Path, required=True, help="Output .hpack path.")
    ap.add_argument("--id", dest="pack_id", default="", help="Override modpack id ([a-z0-9_]{1,64}).")
    ap.add_argument("--name", default="", help="Override modpack display name.")
    ap.add_argument("--game", default="26.4.1", help="Target Minecraft version.")
    ap.add_argument("--registry-index-url", default=REGISTRY_INDEX_URL, help="Horizon registry index.json URL (empty to skip live fetch).")
    args = ap.parse_args()

    profile = PACK_PROFILES[args.pack]
    pack_id = args.pack_id or profile["pack_id"]
    name = args.name or profile["name"]
    description = profile["description"]

    print(f"=== Building pack '{args.pack}' ({pack_id}) ===")
    rekkit_mods = read_hmods(args.hmods_dir, allow=profile["rekkit_allow"])
    if args.registry_index_url:
        rekkit_mods = listed_mods(rekkit_mods, args.game, args.registry_index_url)
    for m in rekkit_mods:
        print(f"  rekkit   {m['id']}: {m['version']} ({m['sha256'][:12]})")

    external_mods = resolve_external_mods(profile["external_ids"], args.game, args.registry_index_url or None)
    rekkit_ids = {m["id"] for m in rekkit_mods}
    combined = rekkit_mods + [m for m in external_mods if m["id"] not in rekkit_ids]
    if not combined:
        raise SystemExit(f"ERROR: pack '{args.pack}' resolved to 0 mods")

    manifest_text = render_manifest(
        pack_id=pack_id,
        name=name,
        version=args.version,
        description=description,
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
