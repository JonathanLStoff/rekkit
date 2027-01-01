#!/usr/bin/env python3
"""Canonical open-source vs permission-required classification for Rekkit mods.

Open-source mods use their upstream open-source textures (with attribution and
license compliance) and do NOT get redrawn or emailed for
permission. Permission-required (ARR / ND / unlicensed) mods go through the
greenlight flow: human test -> greenlight -> art check -> new screenshots
-> clean standalone repo & release -> permission email.
"""
from __future__ import annotations

import functools
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MOD_NAMES_PATH = ROOT / "planning" / "mod-names.json"
CREDITS_PATH = ROOT / "planning" / "mod-credits.json"
ASSET_VERSIONS_PATH = ROOT / "planning" / "asset-versions.json"
HORIZON_KEY = "RWSnKDTLhdxmTapChKxH2f9JUbqpW+gJfH+QqrVcnVYq822xUpJB3G9Z"

OPEN_SOURCE_UPSTREAMS: dict[str, dict[str, str]] = {
    "buildrust": {
        "orig_name": "BuildCraft 3.2.0",
        "authors": "SpaceToad and BuildCraft contributors",
        "license": "MMPL-1.0.1",
        "url": "https://github.com/BuildCraft/BuildCraft/tree/3.2.0",
        "license_url": "https://github.com/BuildCraft/BuildCraft/blob/3.2.0/buildcraft_resources/LICENSE.txt",
    },
    "extra_rustpipes": {
        "orig_name": "Additional Pipes",
        "authors": "Zeldo, DaStormBringer, tcooc, and Additional Pipes contributors",
        "license": "MMPL-1.0.1",
        "url": "https://github.com/tcooc/AdditionalPipesBC",
        "license_url": "https://github.com/tcooc/AdditionalPipesBC",
    },
    "blood_rust": {
        "orig_name": "Blood Magic",
        "authors": "WayofTime and Blood Magic contributors",
        "license": "CC-BY-4.0",
        "url": "https://github.com/WayofTime/BloodMagic",
        "license_url": "https://github.com/WayofTime/BloodMagic/blob/1.7.10/LICENSE",
    },
    "forustry": {
        "orig_name": "Forestry",
        "authors": "SirSengir, mezz, and Forestry contributors",
        "license": "LGPL-3.0-or-later",
        "url": "https://github.com/ForestryMC/ForestryMC",
        "license_url": "https://github.com/ForestryMC/ForestryMC/blob/mc-1.7.10/LICENSE",
    },
    "compact_solrust": {
        "orig_name": "CompactSolars",
        "authors": "cpw and CompactSolars contributors",
        "license": "GPL-3.0-only",
        "url": "https://github.com/cpw/compactsolars",
        "license_url": "https://www.gnu.org/licenses/gpl-3.0.html",
    },
    "oxidized_chests": {
        "orig_name": "IronChests",
        "authors": "cpw and IronChests contributors",
        "license": "GPL-3.0-only",
        "url": "https://github.com/cpw/ironchest",
        "license_url": "https://www.gnu.org/licenses/gpl-3.0.html",
    },
    "computerrust": {
        "orig_name": "CC: Tweaked / ComputerCraft",
        "authors": "Dan200, SquidDev, and CC: Tweaked contributors",
        "license": "CCPL",
        "url": "https://github.com/cc-tweaked/CC-Tweaked",
        "license_url": "https://github.com/cc-tweaked/CC-Tweaked/blob/mc-1.20.x/LICENSE",
    },
    "tinkers_ruststruct": {
        "orig_name": "Tinkers' Construct",
        "authors": "mDiyo, boni, KnightMiner, and SlimeKnights",
        "license": "MIT",
        "url": "https://github.com/SlimeKnights/TinkersConstruct",
        "license_url": "https://github.com/SlimeKnights/TinkersConstruct/blob/master/LICENSE",
    },
    "rust_drawers": {
        "orig_name": "Storage Drawers",
        "authors": "jaquadro",
        "license": "MIT",
        "url": "https://github.com/jaquadro/StorageDrawers",
        "license_url": "https://github.com/jaquadro/StorageDrawers/blob/master/LICENSE",
    },
    "natura": {
        "orig_name": "Natura",
        "authors": "mDiyo and progwml6",
        "license": "MIT",
        "url": "https://github.com/SlimeKnights/Natura",
        "license_url": "https://github.com/SlimeKnights/Natura",
    },
    "mariculture": {
        "orig_name": "Mariculture",
        "authors": "joshiejack",
        "license": "MIT",
        "url": "https://github.com/joshiejack/Mariculture",
        "license_url": "https://github.com/joshiejack/Mariculture",
    },
    "hqm": {
        "orig_name": "Hardcore Questing Mode",
        "authors": "Vswe, LordDusk, and Newcastlegeek",
        "license": "LGPL-3.0-or-later",
        "url": "https://github.com/lorddusk/HQM",
        "license_url": "https://github.com/lorddusk/HQM",
    },
    "refined_rustlocation": {
        "orig_name": "Refined Relocation",
        "authors": "Dynious and BlayTheNinth",
        "license": "LGPL-3.0-only",
        "url": "https://github.com/Dynious/RefinedRelocation",
        "license_url": "https://github.com/Dynious/RefinedRelocation",
    },
    "rustinses": {
        "orig_name": "Bagginses",
        "authors": "lorddusk and Gigabit101",
        "license": "LGPL-3.0-only",
        "url": "https://github.com/lorddusk/Bagginses",
        "license_url": "https://github.com/lorddusk/Bagginses",
    },
    "ae2_rustuff": {
        "orig_name": "AE2 Stuff",
        "authors": "bdew",
        "license": "MIT",
        "url": "https://github.com/bdew/ae2stuff",
        "license_url": "https://github.com/bdew/ae2stuff",
    },
    "solar_rustflux": {
        "orig_name": "Solar Flux",
        "authors": "Nauktis",
        "license": "GPL-3.0-only",
        "url": "https://github.com/Nauktis/SolarFlux",
        "license_url": "https://github.com/Nauktis/SolarFlux",
    },
    "rf_rustmill": {
        "orig_name": "RF Windmill",
        "authors": "PiePenguin",
        "license": "GPL-3.0-only",
        "url": "https://github.com/PiePenguin1995/RFWindmill",
        "license_url": "https://github.com/PiePenguin1995/RFWindmill",
    },
    "rustenters_blocks": {
        "orig_name": "Carpenter's Blocks",
        "authors": "Mineshopper",
        "license": "LGPL-2.1-only",
        "url": "https://github.com/Mineshopper/carpentersblocks",
        "license_url": "https://github.com/Mineshopper/carpentersblocks",
    },
    "openblocks": {
        "orig_name": "OpenBlocks",
        "authors": "Mikee, NeverCast, boq, Lyqyd, and the OpenMods Team",
        "license": "MIT",
        "url": "https://github.com/OpenMods/OpenBlocks",
        "license_url": "https://github.com/OpenMods/OpenBlocks/blob/master/LICENSE",
    },
    "rustybiomes_xl": {
        "orig_name": "ExtrabiomesXL",
        "authors": "ScottKillen, MisterFiber and the ExtrabiomesXL Team",
        "license": "CC-BY-SA-3.0",
        "port_license": "GPL-3.0-only",
        "url": "https://github.com/ExtrabiomesXL/ExtrabiomesXL",
        "license_url": "https://creativecommons.org/licenses/by-sa/3.0/",
    },
    "special_rustai": {
        "orig_name": "Special AI",
        "authors": "Father Toast",
        "license": "GPL-3.0-only",
        "url": "https://github.com/FatherToast/SpecialAI",
        "license_url": "https://github.com/FatherToast/SpecialAI",
    },
}

_ALIASES: dict[str, str] = {
    "compact_rustlars": "compact_solrust",
    "rust_chests": "oxidized_chests",
}


def _alias_map() -> dict[str, str]:
    out = dict(_ALIASES)
    if MOD_NAMES_PATH.is_file():
        try:
            data = json.loads(MOD_NAMES_PATH.read_text(encoding="utf-8"))
            if isinstance(data, dict):
                for orig_id, entry in data.items():
                    if isinstance(entry, dict) and entry.get("id"):
                        cid = str(entry["id"])
                        out[orig_id] = cid
                        out[cid] = cid
        except ValueError:
            pass
    return out


def canonical_mod_id(mod_id: str) -> str:
    mid = mod_id.strip().lower()
    amap = _alias_map()
    if mid in amap:
        return amap[mid]
    rel = ROOT / "mods" / mid / "rekkit-release.json"
    if rel.is_file():
        try:
            d = json.loads(rel.read_text(encoding="utf-8"))
            orig = str(d.get("original_id") or "").strip().lower()
            if orig in amap:
                return amap[orig]
        except ValueError:
            pass
    return mid


def credit(mod_id: str) -> dict | None:
    """Who made the original: planning/mod-credits.json, one entry for each folder under mods/."""
    credits = json.loads(CREDITS_PATH.read_text(encoding="utf-8"))
    mid = mod_id.strip().lower()
    return credits.get(mid) or credits.get(canonical_mod_id(mid))


def credit_line(mod_id: str) -> str:
    """`[Original](link) by its authors, under [licence](link). Note`, in Markdown; empty without a credit entry."""
    who, info = credit(mod_id), upstream_info(mod_id)
    if not who:
        return f"[{info['orig_name']}]({info['url']}) by {info['authors']}, under [{info['license']}]({info['license_url']})." if info else ""
    names = who["authors"]
    by = names[0] if len(names) == 1 else f"{', '.join(names[:-1])} and {names[-1]}"
    licence = f", under [{info['license']}]({info['license_url']})" if info else ""
    return f"[{who['original']}]({who['url']}) by {by}{licence}." + (f" {who['note']}" if who.get("note") else "")


def upstream_info(mod_id: str) -> dict[str, str] | None:
    mid = mod_id.strip().lower()
    if mid in OPEN_SOURCE_UPSTREAMS:
        return OPEN_SOURCE_UPSTREAMS[mid]
    cid = canonical_mod_id(mid)
    return OPEN_SOURCE_UPSTREAMS.get(cid)


def port_license(mod_id: str, default: str = "MIT") -> str:
    """The licence the port is listed under: the original's, unless its record names another."""
    info = upstream_info(mod_id)
    return (info.get("port_license") or info["license"]) if info else default


def with_credit(mod_id: str, description: str) -> str:
    """`description`, naming and linking the original when it does not yet."""
    line = credit_line(mod_id)
    if not line or line.split("](")[1].split(")")[0].lower() in description.lower():
        return description
    return f"{description.rstrip()}\n\n## Original mod\n- {line}"


def is_open_source(mod_id: str) -> bool:
    return upstream_info(mod_id) is not None


@functools.lru_cache(maxsize=None)
def is_mit(mod_id: str) -> bool:
    """Whether GitHub says the original's repository is MIT. No repository, no answer or any other licence is a no."""
    url = (upstream_info(mod_id) or credit(mod_id) or {}).get("url", "")
    repo = re.match(r"https?://github\.com/([^/]+/[^/#?]+)", url)
    if not repo:
        return False
    try:
        r = subprocess.run(["gh", "api", f"repos/{repo[1]}", "-q", ".license.spdx_id"], capture_output=True, text=True, timeout=30)
    except (OSError, subprocess.TimeoutExpired):
        return False
    return r.returncode == 0 and r.stdout.strip() == "MIT"


@functools.lru_cache(maxsize=None)
def accepted_by_horizon(mod_id: str) -> bool:
    """Whether Horizon's registry lists the mod under our signing key; others use some of the same ids. Stops when Horizon does not answer, so an accepted mod is never repainted."""
    r = subprocess.run(["gh", "api", f"repos/horizon-rust/horizon-mods/contents/mods/{mod_id}.toml", "-H", "Accept: application/vnd.github.raw"], capture_output=True, text=True, encoding="utf-8", timeout=30)
    if r.returncode and "HTTP 404" not in r.stderr:
        raise RuntimeError(f"cannot ask Horizon whether {mod_id} is accepted: {r.stderr.strip()}")
    return r.returncode == 0 and HORIZON_KEY in r.stdout


def keeps_art(mod_id: str) -> bool:
    """An MIT original, or a mod Horizon accepted, keeps the textures and sounds it has."""
    return is_mit(mod_id) or accepted_by_horizon(mod_id)


def shapes_wait(mod_id: str) -> str:
    """What the mod still copies from the original, while its textures have not been through drawing kit version 3."""
    entry = credit(mod_id) or {}
    copied = "" if entry.get("shapes_ok") else entry.get("copied", "")
    working = json.loads(ASSET_VERSIONS_PATH.read_text(encoding="utf-8"))["mods"].get(mod_id, {}).get("working")
    return "" if isinstance(working, (int, float)) and working >= 3 else copied
