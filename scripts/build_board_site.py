#!/usr/bin/env python3
"""Build a self-contained static HTML ticket board site from `issues/`,
`planning/mod-names.json`, `planning/fleet-board.md`, `README.md`, and
`mods/*/rekkit-release.json`.

Pure Python 3.11+ standard library only (zero external deps, no `issuectl`
required), designed to run both locally (`file://` friendly) and in GitHub
Actions for GitHub Pages.

Writes the Blueprint home page (index.html), the live 3D progress tracker
(progress/index.html + world.json), direct downloads (downloads/index.html +
downloads.json), and the full ticket board (tickets/index.html).

Usage:
  python scripts/build_board_site.py --out target/board-site
"""
from __future__ import annotations

import argparse
import base64
import datetime
import html
import importlib.util
import io
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import tomllib
import urllib.error
import urllib.request
import zipfile
import zlib
from collections import Counter, defaultdict
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
ISSUES_DIR = ROOT / "issues"
MODS_DIR = ROOT / "mods"
MOD_NAMES_PATH = ROOT / "planning" / "mod-names.json"
README_PATH = ROOT / "README.md"
HOME_TEMPLATE = ROOT / "scripts" / "site" / "index.html"
PROGRESS_TEMPLATE = ROOT / "scripts" / "site" / "progress.html"
DOWNLOADS_TEMPLATE = ROOT / "scripts" / "site" / "downloads.html"
PACK_HPACK_SCRIPT = ROOT / "scripts" / "pack_hpack.py"
<<<<<<< HEAD
INSTALL_GUIDE = ROOT / "scripts" / "site" / "install.html"
=======
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
FLEET_BOARD_PATH = ROOT / "planning" / "fleet-board.md"
PRIORITY_PATH = ROOT / "planning" / "priority.md"
PLAN_MODS_DIR = ROOT / "planning" / "mods"
HORIZON_MODS_REPO = "horizon-rust/horizon-mods"
WORLD_SCHEMA = 3

STEPS = [
    (1, "Spec"),
    (2, "Scaffold"),
    (3, "Code"),
    (4, "Check"),
    (5, "Extract"),
    (6, "New Art"),
    (7, "Recheck"),
    (8, "Harness"),
    (9, "Package"),
    (10, "Human"),
    (11, "Own Art"),
]
# The tracker's words for the steps, for readers who do not know the fleet's.
FLOOR_NAMES = [
    "Spec", "Scaffold", "Code", "Check", "Original art", "New art", "Recheck", "In-game test", "Package", "Play test", "Own art",
]
# Original mod names that title-casing the id gets wrong.
ORIGINAL_NAMES = {
    "ae2_stuff": "AE2 Stuff", "balkons_weaponmod": "Balkon's WeaponMod", "ferris_weaponry": "Balkon's WeaponMod",
    "buildcraft": "BuildCraft", "carpenters_blocks": "Carpenter's Blocks", "ccrustsensors": "ccSensors",
    "chickenchunks": "ChickenChunks", "computercraft": "ComputerCraft", "enderstorage": "EnderStorage",
    "endertech": "EnderTech", "ex_astris": "Ex Astris", "ex_nihilo": "Ex Nihilo", "extra_tic": "ExtraTiC",
    "rustybiomes_xl": "ExtrabiomesXL", "hqm": "HQM", "ic2_nuclear_control": "IC2 Nuclear Control",
    "icbm": "ICBM", "rustbm": "ICBM", "industrialcraft_2": "IndustrialCraft 2", "jabba": "JABBA",
<<<<<<< HEAD
    "mrfs": "Modular Force Field System", "minefactory_reloaded": "MineFactory Reloaded",
    "obsidian_pressure_plates": "ObsidiPlates", "omnitools": "OmniTools",
    "pams_harvestcraft": "Pam's HarvestCraft", "railcraft": "Railcraft", "redpower_2": "RedPower 2",
    "rf_windmill": "RF Windmill", "special_ai": "Special AI", "steves_carts_2": "Steve's Carts 2",
    "tconstruct": "Tinkers' Construct", "thaumcraft_3": "Thaumcraft 3", "thaumrust_4": "Thaumcraft 4",
=======
    "mffs": "Modular Force Field System", "minefactory_reloaded": "MineFactory Reloaded",
    "obsidian_pressure_plates": "ObsidiPlates", "omnitools": "OmniTools",
    "pams_harvestcraft": "Pam's HarvestCraft", "railcraft": "Railcraft", "redpower_2": "RedPower 2",
    "rf_windmill": "RF Windmill", "special_ai": "Special AI", "steves_carts_2": "Steve's Carts 2",
    "tconstruct": "Tinkers' Construct", "thaumcraft_3": "Thaumcraft 3", "thaumcraft_4": "Thaumcraft 4",
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
    "travellers_gear": "Traveller's Gear", "wireless_redstone_cbe": "Wireless Redstone CBE",
    "xenos_reliquary": "Xeno's Reliquary", "xycraft": "XyCraft",
}
EXTERNAL_REGISTRY_NAMES = {
    "enderstorage": "EnderStorage",
    "computercraft": "CC: Tweaked",
    "jei_horizon": "JEI",
    "ae2_horizon": "Applied Energistics 2",
    "mekanism_horizon": "Mekanism",
    "mekanismgenerators": "Mekanism Generators",
    "mekanismtools": "Mekanism Tools",
    "bigreactors": "Extreme Reactors",
    "chisel": "Chisel",
    "chunkmap": "Chunk Map",
    "bibliocraft": "BiblioCraft",
    "waila": "WAILA",
    "accelerateddecay": "Accelerated Decay",
}
CLOSING_STATUSES = {"done", "fixed", "wontfix", "duplicate", "cannot-reproduce", "obsolete", "closed", "resolved"}
STATUS_MAP = {
    "open": "open",
    "untriaged": "open",
    "in-progress": "in_progress",
    "in_progress": "in_progress",
    "testing": "in_progress",
    "deferred": "deferred",
    "needs-info": "blocked",
}
PRIORITY_ORDER = {"high": 1, "normal": 2, "low": 3}
SHOT_EXTS = {".png", ".jpg", ".jpeg"}


def git_info(repo_override: str | None = None) -> dict[str, str]:
    sha = ""
    branch = "main"
    repo = repo_override or "JonathanLStoff/rekkit"
    try:
        r = subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--short", "HEAD"], capture_output=True, text=True)
        if r.returncode == 0:
            sha = r.stdout.strip()
        r2 = subprocess.run(["git", "-C", str(ROOT), "branch", "--show-current"], capture_output=True, text=True)
        if r2.returncode == 0 and r2.stdout.strip():
            branch = r2.stdout.strip()
    except OSError:
        pass
    return {
        "repo": repo,
        "branch": branch,
        "sha": sha or "local",
        "built_at": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d %H:%M UTC"),
    }


def _strip_quotes(val: str) -> str:
    val = val.strip()
    if len(val) >= 2 and val[0] == val[-1] and val[0] in ("'", '"'):
        return val[1:-1]
    return val


def parse_frontmatter(text: str) -> tuple[dict[str, Any], str]:
    """Parse issuectl YAML frontmatter without PyYAML."""
    text = text.replace("\r\n", "\n")
    if not text.startswith("---\n"):
        return {}, text.strip()
    end = text.find("\n---\n", 4)
    if end == -1:
        if text.endswith("\n---"):
            end = len(text) - 4
            body = ""
        else:
            return {}, text.strip()
    else:
        body = text[end + 5 :].strip()
    fm_block = text[4:end]
    meta: dict[str, Any] = {}
    cur_list_key: str | None = None
    for raw_line in fm_block.splitlines():
        if not raw_line.strip() or raw_line.lstrip().startswith("#"):
            continue
        if re.match(r"^\s*-\s+", raw_line) and cur_list_key is not None:
            item = re.sub(r"^\s*-\s+", "", raw_line).strip()
            meta.setdefault(cur_list_key, []).append(_strip_quotes(item))
            continue
        m = re.match(r"^([A-Za-z0-9_-]+)\s*:\s*(.*)$", raw_line)
        if not m:
            cur_list_key = None
            continue
        key, val = m.group(1), m.group(2).strip()
        if not val:
            meta[key] = []
            cur_list_key = key
        elif val.startswith("[") and val.endswith("]"):
            inner = val[1:-1].strip()
            meta[key] = [_strip_quotes(x) for x in inner.split(",") if x.strip()] if inner else []
            cur_list_key = None
        else:
            meta[key] = _strip_quotes(val)
            cur_list_key = None
    return meta, body


def load_issues() -> list[dict[str, Any]]:
    issues: list[dict[str, Any]] = []
    if not ISSUES_DIR.is_dir():
        return issues
    for item_path in sorted(ISSUES_DIR.glob("*/item.md")):
        slug = item_path.parent.name
        if slug.startswith("."):
            continue
        try:
            raw = item_path.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        meta, body = parse_frontmatter(raw)
        title = slug
        desc = body
        if body.startswith("# "):
            first, _, rest = body.partition("\n")
            title = first[2:].strip() or slug
            desc = rest.strip()
        desc = re.split(r"(?m)^## Beads import\b", desc, maxsplit=1)[0].strip()

        raw_status = str(meta.get("status") or "open").strip().lower()
        norm_status = "closed" if raw_status in CLOSING_STATUSES else STATUS_MAP.get(raw_status, "open")
        labels = meta.get("labels") if isinstance(meta.get("labels"), list) else []
        raw_type = str(meta.get("type") or "task").strip().lower()
        issue_type = "story" if "story" in labels else raw_type
        priority = str(meta.get("priority") or "normal").strip().lower()
        blocked_by = meta.get("blocked_by") if isinstance(meta.get("blocked_by"), list) else []
        blocked_by = [str(b).lstrip("@").strip() for b in blocked_by if str(b).strip()]

        # Cap long descriptions for fast page payload while keeping plenty of context
        if len(desc) > 1200:
            desc = desc[:1200].rstrip() + "\n…"

        issues.append(
            {
                "id": slug,
                "title": title,
                "type": issue_type,
                "raw_status": raw_status,
                "status": norm_status,
                "priority": priority,
                "priority_num": PRIORITY_ORDER.get(priority, 2),
                "epic": str(meta.get("epic") or ""),
                "labels": labels,
                "blocked_by": blocked_by,
                "created": str(meta.get("created") or ""),
                "updated": str(meta.get("updated") or ""),
                "closed": str(meta.get("closed") or ""),
                "description": desc,
            }
        )
    return issues


def load_mod_names() -> dict[str, dict[str, str]]:
    if not MOD_NAMES_PATH.is_file():
        return {}
    try:
        data = json.loads(MOD_NAMES_PATH.read_text(encoding="utf-8"))
        return data if isinstance(data, dict) else {}
    except Exception:
        return {}


def load_readme_progress() -> dict[str, dict[str, bool]]:
    """Parse README.md MOD-PROGRESS table keyed by lowercase display name."""
    out: dict[str, dict[str, bool]] = {}
    if not README_PATH.is_file():
        return out
    text = README_PATH.read_text(encoding="utf-8", errors="replace")
    m = re.search(r"<!-- MOD-PROGRESS:START -->(.*?)<!-- MOD-PROGRESS:END -->", text, re.S)
    if not m:
        return out
    for line in m.group(1).splitlines():
        if not line.startswith("|") or line.startswith("|---") or "Planning" in line:
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if len(cells) >= 6:
            out[cells[0].lower()] = {
                "planning": "✅" in cells[1],
                "code": "✅" in cells[2],
                "parity": "✅" in cells[3],
                "assets": "✅" in cells[4],
                "done": "✅" in cells[5],
            }
    return out


def load_horizon_provided() -> dict[str, str]:
    """Parse mods marked 'Provided by Horizon Registry (Do Not Port)' in planning/priority.md."""
    out: dict[str, str] = {}
    if not PRIORITY_PATH.is_file():
        return out
    text = PRIORITY_PATH.read_text(encoding="utf-8", errors="replace")
    m = re.search(r"##\s+Provided by Horizon Registry[^\n]*\n(.*?)(?=\n##\s|\Z)", text, re.S)
    if not m:
        return out
    orig_by_lower = {v.lower(): k for k, v in ORIGINAL_NAMES.items()}
    for line in m.group(1).splitlines():
        if not line.startswith("|") or line.startswith("|---") or "Rekkit Slot" in line:
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if len(cells) < 2:
            continue
        slot = cells[0]
        repl = re.sub(r"`", "", cells[1]).split()[0] if cells[1] else ""
        slug = orig_by_lower.get(slot.lower()) or re.sub(r"[^a-z0-9]+", "_", slot.lower()).strip("_")
        if slug:
            out[slug] = repl
    return out


def mod_asset_progress(mod_dir: Path) -> tuple[int, int]:
    """Return (own_assets_count, total_assets_count) matching scripts/release_plan.py::original_assets."""
    assets = mod_dir / "content" / "assets"
    if not assets.is_dir():
        return 0, 0
    files = sorted(p for p in assets.rglob("*") if p.is_file() and p.suffix.lower() in (".png", ".ogg", ".wav"))
    if not files:
        return 0, 0
    try:
        amap = json.loads((mod_dir / "asset-map.json").read_text(encoding="utf-8"))
    except (OSError, ValueError):
        amap = {}
    own = {
        e["out"]
        for key in ("slices", "copies", "generated")
        for e in amap.get(key, [])
        if e.get("out") and e.get("origin", "original" if key != "generated" else "generated") != "original"
    }
    own_count = sum(1 for p in files if p.relative_to(mod_dir).as_posix() in own)
    return own_count, len(files)


def fetch_horizon_registry_status(mod_ids: set[str]) -> dict[str, dict[str, str]]:
    """Best-effort lookup of which Rekkit mods are live on Horizon or have an open registry PR."""
    out: dict[str, dict[str, str]] = {}
    if not mod_ids:
        return out
    headers = {"Accept": "application/vnd.github+json", "User-Agent": "rekkit-tracker"}
    tok = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN") or ""
    if tok:
        headers["Authorization"] = f"Bearer {tok}"

    def gh_get(url: str) -> Any:
        req = urllib.request.Request(url, headers=headers)
        with urllib.request.urlopen(req, timeout=8) as resp:
            return json.loads(resp.read().decode("utf-8", errors="replace"))

    try:
        items = gh_get(f"https://api.github.com/repos/{HORIZON_MODS_REPO}/contents/mods")
        if isinstance(items, list):
            live = {str(it.get("name", ""))[:-5] for it in items if str(it.get("name", "")).endswith(".toml")}
            for mid in mod_ids & live:
                out[mid] = {"status": "released", "url": f"https://playhorizon.dev/mods/{mid}"}
    except Exception:
        pass
    try:
        prs = gh_get(f"https://api.github.com/repos/{HORIZON_MODS_REPO}/pulls?state=open&per_page=100")
        if isinstance(prs, list):
            for pr in prs:
                head = str((pr.get("head") or {}).get("ref") or "")
                if head.startswith("rekkit-"):
                    mid = head[len("rekkit-") :]
                    if mid in mod_ids and mid not in out:
                        out[mid] = {"status": "pr_open", "url": str(pr.get("html_url") or "")}
    except Exception:
        pass
    return out


def load_active_claims(mod_names: dict[str, dict[str, str]]) -> dict[str, dict[str, str]]:
    """Fetch and parse non-expired `claims/<mod>` lease branches (public fields only: claimer, timestamps)."""
    env = {**os.environ, "GIT_TERMINAL_PROMPT": "0"}
    try:
        subprocess.run(
            ["git", "-C", str(ROOT), "fetch", "--prune", "--no-tags", "origin", "+refs/heads/claims/*:refs/rekkit-claims/*"],
            capture_output=True, text=True, env=env, timeout=20,
        )
    except (OSError, subprocess.SubprocessError):
        pass
    try:
        r = subprocess.run(
            ["git", "-C", str(ROOT), "for-each-ref", "--format=%(refname)%00%(contents)%1e", "refs/rekkit-claims/"],
            capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=10,
        )
    except (OSError, subprocess.SubprocessError):
        return {}
    if r.returncode != 0:
        return {}

    aliases: dict[str, set[str]] = defaultdict(set)
    for orig_id, entry in mod_names.items():
        if isinstance(entry, dict):
            new_id = str(entry.get("id") or orig_id)
            aliases[orig_id].update((orig_id, new_id))
            aliases[new_id].update((orig_id, new_id))

    now = datetime.datetime.now(datetime.timezone.utc)
    active: dict[str, dict[str, str]] = {}
    for block in r.stdout.split("\x1e"):
        block = block.strip("\r\n")
        if "\x00" not in block:
            continue
        refname, body = block.split("\x00", 1)
        mod_id = refname.removeprefix("refs/rekkit-claims/")
        try:
            meta = json.loads(body.strip())
        except ValueError:
            continue
        if not isinstance(meta, dict):
            continue
        exp_raw = str(meta.get("expires_at") or "")
        if exp_raw:
            try:
                exp = datetime.datetime.fromisoformat(exp_raw.replace("Z", "+00:00"))
                if exp <= now:
                    continue
            except ValueError:
                pass
        claimer = str(meta.get("github_user") or meta.get("name") or "").strip()
        if not claimer:
            continue
        claimer = {
            "jonathan stoff": "JonathanLStoff",
            "jonathanlstoff": "JonathanLStoff",
            "taylor gratzer": "Nickardson",
            "nickardson": "Nickardson",
            "ryan shavell": "Ornamus",
            "ornamus": "Ornamus",
        }.get(claimer.lower(), claimer)
        info = {
            "claimer": claimer,
            "claimed_at": str(meta.get("claimed_at") or ""),
            "expires_at": exp_raw,
        }
        for key in aliases.get(mod_id, {mod_id}):
            active[key] = info
    return active


def load_release_metadata() -> dict[str, dict[str, Any]]:
    """Load mods/*/rekkit-release.json + screenshot counts + asset replacement counts."""
    out: dict[str, dict[str, Any]] = {}
    if not MODS_DIR.is_dir():
        return out
    for mod_dir in sorted(MODS_DIR.iterdir()):
        if not mod_dir.is_dir() or mod_dir.name == "example_mod":
            continue
        mid = mod_dir.name
        rel_path = mod_dir / "rekkit-release.json"
        rel: dict[str, Any] = {}
        if rel_path.is_file():
            try:
                rel = json.loads(rel_path.read_text(encoding="utf-8"))
            except Exception:
                rel = {}
        shots_dir = mod_dir / "screenshots"
        shots: list[str] = []
        if shots_dir.is_dir():
            for f in sorted(shots_dir.iterdir()):
                if f.is_file() and f.suffix.lower() in SHOT_EXTS and f.stat().st_size <= 1024 * 1024:
                    shots.append(f.name)
        has_hooks = (mod_dir / "hooks" / "Cargo.toml").is_file()
        has_content = (mod_dir / "content" / "horizon-mod.toml").is_file()
        has_src = (mod_dir / "src").is_dir()
        has_scaffold = (mod_dir / "Cargo.toml").is_file() or has_content
        own_assets, total_assets = mod_asset_progress(mod_dir)
        orig_id = str(rel.get("original_id") or mid)
        has_spec = (PLAN_MODS_DIR / f"{mid}.md").is_file() or (PLAN_MODS_DIR / f"{orig_id}.md").is_file()
        info = {
            "mod_id": mid,
            "original_id": orig_id,
            "display_name": str(rel.get("display_name") or ""),
            "brand_approved": bool(rel.get("brand_approved", False)),
            "human_approved": bool(rel.get("human_approved", False)),
            "human_approved_at": str(rel.get("human_approved_at") or ""),
            "screenshots": shots,
            "has_spec": has_spec,
            "has_scaffold": has_scaffold,
            "has_hooks": has_hooks,
            "has_content": has_content,
            "has_src": has_src,
            "own_assets": own_assets,
            "total_assets": total_assets,
        }
        out[mid] = info
        if info["original_id"] and info["original_id"] != mid:
            out[info["original_id"]] = info
    return out


def original_name(mod_id: str) -> str:
    return ORIGINAL_NAMES.get(mod_id, mod_id.replace("_", " ").title())


def label_val(labels: list[str], prefix: str) -> str:
    for lb in labels:
        if lb.startswith(prefix):
            return lb[len(prefix) :]
    return ""


def build_board_data(repo_override: str | None = None) -> dict[str, Any]:
    issues = load_issues()
    mod_names = load_mod_names()
    readme_prog = load_readme_progress()
    rel_meta = load_release_metadata()
    horizon_provided = load_horizon_provided()
    horizon_registry = fetch_horizon_registry_status(set(rel_meta.keys()))
    active_claims = load_active_claims(mod_names)

    # Map both original_id and renamed id -> display_name
    display_by_id: dict[str, str] = {}
    for orig_id, entry in mod_names.items():
        if isinstance(entry, dict):
            disp = str(entry.get("display_name") or orig_id)
            new_id = str(entry.get("id") or orig_id)
            display_by_id[orig_id] = disp
            display_by_id[new_id] = disp
    for mid, info in rel_meta.items():
        if info.get("display_name"):
            display_by_id[mid] = info["display_name"]

    # Canonical 1-epic-per-mod selection (matches scripts/fleet/tracker.py::epics())
    direct_kids: dict[str, list[dict[str, Any]]] = defaultdict(list)
    for it in issues:
        if it["epic"]:
            direct_kids[it["epic"]].append(it)

    mod_epic_cands: dict[str, list[dict[str, Any]]] = defaultdict(list)
    for it in issues:
        if it["type"] == "epic" and "mod" in it["labels"]:
            mid = label_val(it["labels"], "mod:")
            if mid:
                mod_epic_cands[mid].append(it)

    canonical_epics: dict[str, dict[str, Any]] = {}
    for mid, cands in mod_epic_cands.items():
        canonical_epics[mid] = min(
            cands,
            key=lambda e: (e["status"] != "in_progress", -len(direct_kids.get(e["id"], [])), e["created"], e["id"]),
        )

    # Map every issue to its canonical mod_id (walking epic -> story -> leaf, plus mod:<id> label)
    canonical_id_to_mod = {ep["id"]: mid for mid, ep in canonical_epics.items()}
    story_to_mod: dict[str, str] = {}
    for mid, ep in canonical_epics.items():
        for ch in direct_kids.get(ep["id"], []):
            story_to_mod[ch["id"]] = mid

    tickets_by_mod: dict[str, list[dict[str, Any]]] = defaultdict(list)
    seen_per_mod: dict[str, set[str]] = defaultdict(set)
    for it in issues:
        if it["type"] == "epic":
            continue
        mid = (
            canonical_id_to_mod.get(it["epic"])
            or story_to_mod.get(it["epic"])
            or label_val(it["labels"], "mod:")
            or ""
        )
        if mid and mid in canonical_epics and it["id"] not in seen_per_mod[mid]:
            seen_per_mod[mid].add(it["id"])
            tickets_by_mod[mid].append(it)
            it["mod_id"] = mid
        else:
            it["mod_id"] = mid

    mod_cards: list[dict[str, Any]] = []
    for mod_id, ep in canonical_epics.items():
        # Mods already on Horizon (listed under "Provided by Horizon Registry (Do Not Port)" in priority.md)
        # are excluded from Rekkit's porting counts so they do not appear as finished Rekkit ports.
        if mod_id in horizon_provided:
            continue
        wave = label_val(ep["labels"], "wave:") or ("core" if mod_id == "rekkit_core" else "other")
        tier = label_val(ep["labels"], "tier:") or "—"
        path = label_val(ep["labels"], "path:") or f"mods/{mod_id}"
        needs = [lb[len("needs:") :] for lb in ep["labels"] if lb.startswith("needs:")]
        kids = tickets_by_mod.get(mod_id, [])

        stories = [k for k in kids if k["type"] == "story"]
        non_story = [k for k in kids if k["type"] != "story"]
        story_by_step = {label_val(s["labels"], "step:"): s for s in stories}

        step_states: dict[str, dict[str, Any]] = {}
        for num, name in STEPS:
            st = story_by_step.get(str(num))
            if st:
                step_kids = [
                    k for k in non_story
                    if k["epic"] == st["id"] or f"step:{num}" in k["labels"]
                ]
                done_c = sum(1 for k in step_kids if k["status"] == "closed")
                step_states[str(num)] = {
                    "name": name,
                    "status": st["status"],
                    "done": done_c,
                    "total": len(step_kids),
                }
            else:
                step_states[str(num)] = {"name": name, "status": "open", "done": 0, "total": 0}

        # Derive high-level board state matching tracker.py
        if ep["status"] == "closed":
            state = "done"
        elif ep["status"] == "deferred":
            state = "deferred"
        elif ep["status"] == "blocked" or any(k["status"] == "blocked" for k in kids):
            state = "blocked"
        elif ep["status"] == "in_progress" or any(k["status"] == "in_progress" for k in kids):
            state = "active"
        else:
            state = "queued"

        total_tickets = len(kids)
        closed_tickets = sum(1 for k in kids if k["status"] == "closed")
        open_tickets = sum(1 for k in kids if k["status"] in ("open", "in_progress", "blocked"))
        blocked_tickets = sum(1 for k in kids if k["status"] == "blocked")
        bug_open = sum(1 for k in kids if k["type"] == "bug" and k["status"] != "closed")

        disp = display_by_id.get(mod_id) or original_name(mod_id)
        rel = rel_meta.get(mod_id, {})
        rm = readme_prog.get(disp.lower(), {})
        shots = rel.get("screenshots") or []
        own_assets = int(rel.get("own_assets") or 0)
        total_assets = int(rel.get("total_assets") or 0)
        orig_remaining = max(total_assets - own_assets, 0)
        own_art_done = total_assets > 0 and orig_remaining == 0
        if own_art_done:
            step_states["11"] = {"name": "Own Art", "status": "closed", "done": total_assets, "total": total_assets}
        elif total_assets > 0 and (own_assets > 0 or rel.get("human_approved")) and step_states["11"]["status"] != "closed":
            step_states["11"] = {
                "name": "Own Art",
                "status": "in_progress" if own_assets > 0 else "open",
                "done": own_assets,
                "total": total_assets,
            }

        # A person approves a mod by playing it (rename_mod.py --approve), so every step up to and including
        # the play test is behind it, whatever its step tickets still say.
        if rel.get("human_approved"):
            for num in range(1, 11):
                step_states[str(num)]["status"] = "closed"
        if ep["status"] == "closed" or rm.get("done"):
            state = "done"
            for num in range(1, 12):
                step_states[str(num)]["status"] = "closed"
        elif rel.get("human_approved"):
            state = "approved"
        horizon_ready = bool(
            rel.get("brand_approved")
            and rel.get("human_approved")
            and len(shots) > 0
            and own_art_done
            and rel.get("has_hooks")
            and rel.get("has_content")
        )
        hreg = horizon_registry.get(mod_id) or horizon_registry.get(str(rel.get("mod_id") or "")) or {}
        horizon_status = hreg.get("status") or ("ready" if horizon_ready else "")
        horizon_url = hreg.get("url") or ""
        claim = active_claims.get(mod_id) or active_claims.get(str(rel.get("mod_id") or ""))
        if claim and state not in ("done", "approved"):
            state = "active"
        else:
            claim = None

        mod_cards.append(
            {
                "epic_id": ep["id"],
                "mod_id": mod_id,
                "display_name": disp,
                "path": path,
                "wave": wave,
                "tier": tier,
                "needs": needs,
                "state": state,
                "claimer": claim["claimer"] if claim else "",
                "claimed_at": claim["claimed_at"] if claim else "",
                "claim_expires": claim["expires_at"] if claim else "",
                "priority": ep["priority"],
                "notes": (ep["description"].splitlines()[0] if ep["description"] else ""),
                "total_tickets": total_tickets,
                "closed_tickets": closed_tickets,
                "open_tickets": open_tickets,
                "blocked_tickets": blocked_tickets,
                "open_bugs": bug_open,
                "steps": step_states,
                "readme": rm,
                "release": {
                    "dir_name": str(rel.get("mod_id") or ""),
                    "brand_approved": bool(rel.get("brand_approved", False)),
                    "human_approved": bool(rel.get("human_approved", False)),
                    "human_approved_at": str(rel.get("human_approved_at") or ""),
                    "screenshots": shots,
                    "has_spec": bool(rel.get("has_spec", False)) or (PLAN_MODS_DIR / f"{mod_id}.md").is_file(),
                    "has_scaffold": bool(rel.get("has_scaffold", False)),
                    "has_hooks": bool(rel.get("has_hooks", False)),
                    "has_content": bool(rel.get("has_content", False)),
                    "has_src": bool(rel.get("has_src", False)),
                    "own_assets": own_assets,
                    "total_assets": total_assets,
                    "horizon_ready": horizon_ready,
                    "horizon_status": horizon_status,
                    "horizon_url": horizon_url,
                },
            }
        )

    state_rank = {"approved": -1, "active": 0, "blocked": 1, "queued": 2, "done": 3, "deferred": 4}
    wave_rank = {"core": 0, "1": 1, "2": 2, "3": 3, "4": 4}
    mod_cards.sort(
        key=lambda m: (
            0 if m["release"]["horizon_ready"] else 1,
            state_rank.get(m["state"], 5),
            wave_rank.get(str(m["wave"]), 9),
            m["display_name"].lower(),
        )
    )

    status_counts = Counter(i["status"] for i in issues)
    type_counts = Counter(i["type"] for i in issues)
    state_counts = Counter(m["state"] for m in mod_cards)
    horizon_ready_count = sum(1 for m in mod_cards if m["release"]["horizon_ready"])

    # Sort tickets: open/blocked/in_progress first, then priority, then recently updated
    ticket_rank = {"blocked": 0, "in_progress": 1, "open": 2, "deferred": 3, "closed": 4}
    issues.sort(
        key=lambda i: (
            ticket_rank.get(i["status"], 5),
            i["priority_num"],
            -(int(i["updated"].replace("-", "")) if re.fullmatch(r"\d{4}-\d{2}-\d{2}", i["updated"]) else 0),
            i["id"],
        )
    )

    mod_label_map = {m["mod_id"]: m["display_name"] for m in mod_cards}
    epic_label_map = {m["epic_id"]: m["display_name"] for m in mod_cards}
    for i in issues:
        i["epic_name"] = mod_label_map.get(i.get("mod_id", ""), "") or epic_label_map.get(i["epic"], "")

    return {
        "meta": git_info(repo_override),
        "summary": {
            "mods_total": len(mod_cards),
            "mods_approved": state_counts.get("approved", 0),
            "mods_active": state_counts.get("active", 0),
            "mods_blocked": state_counts.get("blocked", 0),
            "mods_queued": state_counts.get("queued", 0),
            "mods_done": state_counts.get("done", 0),
            "mods_horizon_ready": horizon_ready_count,
            "tickets_total": len(issues),
            "tickets_open": status_counts.get("open", 0) + status_counts.get("in_progress", 0) + status_counts.get("blocked", 0),
            "tickets_in_progress": status_counts.get("in_progress", 0),
            "tickets_blocked": status_counts.get("blocked", 0),
            "tickets_closed": status_counts.get("closed", 0),
            "tickets_deferred": status_counts.get("deferred", 0),
            "types": dict(type_counts),
        },
        "steps": [{"num": n, "name": lbl} for n, lbl in STEPS],
        "mods": mod_cards,
        "issues": issues,
    }


HTML_TEMPLATE = r"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Rekkit tickets</title>
<meta name="theme-color" content="#1a4bc0">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Saira:wdth,wght@75..125,400..800&display=swap">
<style>
  :root {
    --plan: #1a4bc0; --deep: #0d2c7c; --paper: #f1f5ff; --hair: #b6c6ee; --edge: #8ea6de; --soft: #4a5f9a; --wash: #dfe8ff; --laser: #c4231a;
  }
  * { box-sizing: border-box; }
  body { margin: 0; font: 400 1rem/1.5 Saira, "Bahnschrift", "DIN Alternate", sans-serif; background: var(--paper); color: var(--deep); font-variant-numeric: tabular-nums; }
  a { color: inherit; text-underline-offset: .2em; text-decoration-thickness: 1px; }
  a:hover { text-decoration-thickness: 2px; }
  button, input, select { font: inherit; color: inherit; border-radius: 0; }
  button { cursor: pointer; }
  :focus-visible { outline: 3px solid var(--plan); outline-offset: 2px; }
  header :focus-visible { outline-color: #fff; }
  header {
    background: var(--plan); color: #fff; padding: 1.25rem clamp(1rem, 3vw, 2.5rem);
    display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: .5rem 1.5rem;
  }
  .brand { display: flex; align-items: baseline; gap: 1rem; }
  .brand a { text-decoration: none; }
  .brand h1 { margin: 0; font-size: 1.4rem; font-weight: 800; font-stretch: 125%; }
  .meta-bar { display: flex; flex-wrap: wrap; align-items: baseline; gap: .35rem 1.35rem; }
  .meta-bar nav { display: flex; flex-wrap: wrap; gap: .35rem 1.35rem; align-items: baseline; }
  .meta-bar nav a { text-decoration: none; padding-bottom: .18rem; border-bottom: 2px solid transparent; opacity: .88; }
  .meta-bar nav a:hover { opacity: 1; border-bottom-color: rgb(213 226 255 / .45); }
  .meta-bar nav a.current { opacity: 1; font-weight: 700; border-bottom-color: #fff; }
  #build-meta { font-size: .88rem; color: #d5e2ff; }
  main { max-width: 83rem; margin: 0 auto; padding: 2rem clamp(1rem, 3vw, 2.5rem) 4rem; }
  .btn { background: #fff; border: 1px solid var(--plan); padding: .5rem 1rem; }
  .btn:hover { background: var(--wash); }

  .kpis { display: grid; grid-template-columns: repeat(auto-fit, minmax(9.5rem, 1fr)); border: 1px solid var(--plan); margin-bottom: 2.5rem; }
  .kpi { padding: .6rem 1rem .7rem; box-shadow: -1px 0 var(--hair); }
  .kpi .label, .kpi .sub { font-size: .88rem; font-stretch: 90%; color: var(--soft); }
  .kpi .val { font-size: 1.5rem; font-weight: 700; line-height: 1.2; }

  .tabs { display: flex; flex-wrap: wrap; gap: 0 2rem; border-bottom: 1px solid var(--plan); margin-bottom: 1.25rem; }
  .tab { background: none; border: 0; padding: .5rem 0; font-size: 1.2rem; font-weight: 700; color: var(--soft); }
  .tab.active { color: var(--deep); box-shadow: inset 0 -4px var(--plan); }
  .tab .cnt { font-weight: 400; margin-left: .3rem; }

  .toolbar { display: flex; flex-wrap: wrap; gap: .6rem; align-items: center; margin-bottom: 1.25rem; }
  .search, select.filter-sel { background: #fff; border: 1px solid var(--plan); padding: .5rem .7rem; }
  .search { flex: 1; min-width: min(20rem, 100%); }
  .pills { display: flex; flex-wrap: wrap; border: 1px solid var(--plan); background: #fff; }
  .fpill { background: none; border: 0; padding: .5rem .8rem; }
  .fpill:hover { background: var(--wash); }
  .fpill.active { background: var(--plan); color: #fff; }

  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(21rem, 100%), 1fr)); gap: 0 2.5rem; }
  .card { border-top: 1px solid var(--hair); padding: 1rem 0 1.4rem; cursor: pointer; display: flex; flex-direction: column; gap: .5rem; }
  .card:hover .card-title { text-decoration: underline; text-underline-offset: .2em; }
  .card-head { display: grid; gap: .25rem; }
  .card-title { font-weight: 650; font-size: 1.12rem; }
  .card-id, .trow-slug { font-size: .88rem; font-stretch: 85%; color: var(--soft); overflow-wrap: anywhere; }
  .badges { display: flex; flex-wrap: wrap; gap: .15rem .7rem; }
  .badge { font-size: .88rem; font-stretch: 90%; font-weight: 600; white-space: nowrap; color: var(--soft); }
  .b-active, .b-approved, .b-in_progress { background: var(--plan); color: #fff; padding: 0 .4rem; }
  .b-blocked { background: var(--laser); color: #fff; padding: 0 .4rem; }
  .b-bug, .b-high { color: var(--laser); }
  .b-done, .b-closed, .b-ok, .b-horizon { color: var(--plan); }

  .pbar { height: .5rem; border: 1px solid var(--edge); }
  .pbar > span { display: block; height: 100%; background: var(--plan); }
  .pmeta { display: flex; justify-content: space-between; font-size: .88rem; color: var(--soft); }
  .steps { display: grid; grid-template-columns: repeat(11, 1fr); gap: 3px; }
  .st { height: 1.4rem; font-size: .8rem; font-weight: 600; display: grid; place-items: center; border: 1px solid var(--edge); }
  .st.closed { background: var(--plan); border-color: var(--plan); color: #fff; }
  .st.in_progress { background: #bccdf6; }
  .st.blocked { background: var(--laser); border-color: var(--laser); color: #fff; }
  .st.deferred { border-style: dotted; color: var(--soft); }

  .trow { border-top: 1px solid var(--hair); padding: .7rem 0; }
  .trow-top { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: .25rem 1rem; cursor: pointer; }
  .trow-top:hover .trow-title { text-decoration: underline; text-underline-offset: .2em; }
  .trow-left { display: flex; align-items: baseline; gap: .25rem .75rem; flex-wrap: wrap; min-width: 0; }
  .trow-title { font-weight: 600; }
  .trow-body { max-width: 75ch; margin-top: .6rem; overflow-wrap: anywhere; display: none; }
  .trow.expanded .trow-body { display: block; }

  #panel-release { overflow-x: auto; }
  table.rel-table { width: 100%; border-collapse: collapse; }
  table.rel-table th, table.rel-table td { padding: .65rem 1rem .65rem 0; border-bottom: 1px solid var(--hair); text-align: left; }
  table.rel-table th { font-weight: 650; border-color: var(--plan); }

  .drawer-backdrop { position: fixed; inset: 0; background: rgb(13 44 124 / .55); z-index: 40; display: none; justify-content: flex-end; }
  .drawer-backdrop.open { display: flex; }
  .drawer { width: min(45rem, 100vw); height: 100%; background: var(--paper); padding: 1.5rem 1.75rem 2rem; overflow-y: auto; display: flex; flex-direction: column; gap: 1rem; }
  .drawer-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 1rem; }
  .empty { padding: 2rem 0; }
  .hidden { display: none !important; }
</style>
</head>
<body>
<header>
  <div class="brand">
    <a href="../"><h1>Rekkit</h1></a>
    <span class="pill" id="branch-pill">main</span>
  </div>
  <div class="meta-bar">
    <span id="build-meta"></span>
    <nav aria-label="Primary">
      <a href="../">Home</a>
      <a href="../progress/">Progress</a>
      <a href="../downloads/">Downloads</a>
      <a href="./" class="current" aria-current="page">Tickets</a>
    </nav>
  </div>
</header>

<main>
  <section class="kpis" id="kpis"></section>

  <nav class="tabs">
    <button class="tab active" data-tab="mods">Mods <span class="cnt" id="cnt-mods">0</span></button>
    <button class="tab" data-tab="tickets">Tickets <span class="cnt" id="cnt-tickets">0</span></button>
    <button class="tab" data-tab="release">Release checks <span class="cnt" id="cnt-release">0</span></button>
  </nav>

  <section id="panel-mods">
    <div class="toolbar">
      <input class="search" id="mod-search" placeholder="Search mods by Rust name, original ID, or notes...">
      <div class="pills" id="mod-state-pills"></div>
      <select class="filter-sel" id="mod-wave-sel">
        <option value="all">All waves</option>
        <option value="core">Core</option>
        <option value="1">Wave 1</option>
        <option value="2">Wave 2</option>
        <option value="3">Wave 3</option>
        <option value="4">Wave 4</option>
      </select>
    </div>
    <div class="grid" id="mods-grid"></div>
  </section>

  <section id="panel-tickets" class="hidden">
    <div class="toolbar">
      <input class="search" id="ticket-search" placeholder="Search tickets by title, slug, label, or description...">
      <select class="filter-sel" id="t-status">
        <option value="active_all">Open + In Progress + Blocked</option>
        <option value="all">All statuses</option>
        <option value="open">Open</option>
        <option value="in_progress">In Progress</option>
        <option value="blocked">Blocked</option>
        <option value="deferred">Deferred</option>
        <option value="closed">Closed</option>
      </select>
      <select class="filter-sel" id="t-type">
        <option value="all">All types</option>
        <option value="bug">Bug</option>
        <option value="feature">Feature</option>
        <option value="task">Task</option>
        <option value="story">Story</option>
        <option value="epic">Epic</option>
        <option value="improvement">Improvement</option>
        <option value="chore">Chore</option>
      </select>
      <select class="filter-sel" id="t-priority">
        <option value="all">All priorities</option>
        <option value="high">High</option>
        <option value="normal">Normal</option>
        <option value="low">Low</option>
      </select>
      <select class="filter-sel" id="t-epic">
        <option value="all">All mods / epics</option>
      </select>
    </div>
    <div class="meta-bar" style="margin-bottom:10px;"><span id="ticket-count-label"></span></div>
    <div class="ticket-list" id="tickets-list"></div>
    <div style="text-align:center;margin-top:14px;">
      <button class="btn hidden" id="load-more-btn" type="button">Load 50 more</button>
    </div>
  </section>

  <section id="panel-release" class="hidden">
    <table class="rel-table">
      <thead>
        <tr>
          <th>Mod</th>
          <th>Brand Renamed</th>
          <th>26.4.1 Hooks</th>
          <th>Screenshots (&le;1 MiB)</th>
          <th>Human Approved</th>
          <th>Horizon PR Gate</th>
        </tr>
      </thead>
      <tbody id="release-tbody"></tbody>
    </table>
  </section>
</main>

<div class="drawer-backdrop" id="drawer-backdrop">
  <div class="drawer">
    <div class="drawer-head">
      <div>
        <h2 id="d-title" style="margin:0 0 4px;"></h2>
        <div class="card-id" id="d-sub"></div>
      </div>
      <button class="btn" id="drawer-close" type="button">Close</button>
    </div>
    <div class="badges" id="d-badges"></div>
    <div id="d-steps" class="steps"></div>
    <div class="pills" id="d-filter-pills"></div>
    <div class="ticket-list" id="d-tickets"></div>
  </div>
</div>

<script id="board-data" type="application/json">__BOARD_DATA_JSON__</script>
<script>
(() => {
  const DATA = JSON.parse(document.getElementById("board-data").textContent);
  const REPO_URL = "https://github.com/" + DATA.meta.repo;
  const BRANCH = DATA.meta.branch || "main";

  const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({
    "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"
  }[c]));

  // Header & Theme
  document.getElementById("branch-pill").textContent = BRANCH + " @ " + DATA.meta.sha;
  document.getElementById("build-meta").textContent = "Updated " + DATA.meta.built_at;


  // KPIs
  const S = DATA.summary;
  const pct = S.tickets_total ? Math.round((S.tickets_closed / S.tickets_total) * 100) : 0;
  document.getElementById("kpis").innerHTML = [
    { l: "Mods", v: S.mods_total, s: `${S.mods_approved} approved, ${S.mods_active} active, ${S.mods_blocked} blocked, ${S.mods_done} done` },
    { l: "Ready for Horizon", v: S.mods_horizon_ready, s: "Approved + screenshots verified" },
    { l: "Open tickets", v: S.tickets_open, s: `${S.tickets_in_progress} in progress, ${S.tickets_blocked} blocked` },
    { l: "Closed tickets", v: S.tickets_closed, s: `${pct}% of ${S.tickets_total} total issues` },
  ].map(k => `<div class="kpi"><div class="label">${esc(k.l)}</div><div class="val">${esc(k.v)}</div><div class="sub">${esc(k.s)}</div></div>`).join("");

  document.getElementById("cnt-mods").textContent = DATA.mods.length;
  document.getElementById("cnt-tickets").textContent = DATA.issues.length;
  const relMods = DATA.mods.filter(m => m.release.brand_approved || m.release.has_hooks || m.release.screenshots.length > 0);
  document.getElementById("cnt-release").textContent = relMods.length;

  // Tabs
  document.querySelectorAll(".tab").forEach(btn => {
    btn.onclick = () => {
      document.querySelectorAll(".tab").forEach(b => b.classList.remove("active"));
      btn.classList.add("active");
      const tab = btn.dataset.tab;
      ["mods", "tickets", "release"].forEach(p => {
        document.getElementById("panel-" + p).classList.toggle("hidden", p !== tab);
      });
    };
  });

  // Mod Board
  let modStateFilter = "all";
  const statePills = [
    ["all", "All"],
    ["horizon", "Horizon Ready"],
    ["approved", "Approved"],
    ["active", "Active"],
    ["blocked", "Blocked"],
    ["queued", "Queued"],
    ["done", "Done"],
  ];
  const pillsEl = document.getElementById("mod-state-pills");
  function renderStatePills() {
    pillsEl.innerHTML = statePills.map(([k, lbl]) =>
      `<button class="fpill ${modStateFilter === k ? "active" : ""}" data-k="${k}">${esc(lbl)}</button>`
    ).join("");
    pillsEl.querySelectorAll("button").forEach(b => {
      b.onclick = () => { modStateFilter = b.dataset.k; renderStatePills(); renderMods(); };
    });
  }

  function stepStripHtml(steps) {
    return DATA.steps.map(st => {
      const info = steps[String(st.num)] || { status: "open", done: 0, total: 0 };
      const title = `${st.num}. ${st.name}: ${info.status}` + (info.total ? ` (${info.done}/${info.total})` : "");
      return `<div class="st ${esc(info.status)}" title="${esc(title)}">${st.num}</div>`;
    }).join("");
  }

  function renderMods() {
    const q = document.getElementById("mod-search").value.trim().toLowerCase();
    const w = document.getElementById("mod-wave-sel").value;
    const filtered = DATA.mods.filter(m => {
      if (modStateFilter === "horizon" && !m.release.horizon_ready) return false;
      if (modStateFilter !== "all" && modStateFilter !== "horizon" && m.state !== modStateFilter) return false;
      if (w !== "all" && String(m.wave) !== w) return false;
      if (q) {
        const hay = `${m.display_name} ${m.mod_id} ${m.notes} ${m.epic_id}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });

    const grid = document.getElementById("mods-grid");
    if (!filtered.length) {
      grid.innerHTML = `<div class="empty">No mods match this filter.</div>`;
      return;
    }
    grid.innerHTML = filtered.map(m => {
      const pctM = m.total_tickets ? Math.round((m.closed_tickets / m.total_tickets) * 100) : (m.state === "done" ? 100 : 0);
      const badges = [
        `<span class="badge b-${esc(m.state)}">${esc(m.state)}</span>`,
        `<span class="badge b-queued">W${esc(m.wave)}, ${esc(m.tier)}</span>`,
      ];
      if (m.release.horizon_ready) badges.push(`<span class="badge b-horizon">Ready for Horizon</span>`);
      else if (m.release.screenshots.length) badges.push(`<span class="badge b-ok">${m.release.screenshots.length} shot(s)</span>`);
      if (m.open_bugs > 0) badges.push(`<span class="badge b-bug">${m.open_bugs} open bug(s)</span>`);

      return `<div class="card" data-epic="${esc(m.epic_id)}">
        <div class="card-head">
          <div>
            <div class="card-title">${esc(m.display_name)}</div>
            <div class="card-id">${esc(m.mod_id)}</div>
          </div>
          <div class="badges">${badges.join("")}</div>
        </div>
        <div>
          <div class="pbar"><span style="width:${pctM}%"></span></div>
          <div class="pmeta" style="margin-top:4px;">
            <span>${m.closed_tickets} / ${m.total_tickets} tickets closed</span>
            <span>${pctM}%</span>
          </div>
        </div>
        <div class="steps">${stepStripHtml(m.steps)}</div>
      </div>`;
    }).join("");

    grid.querySelectorAll(".card").forEach(card => {
      card.onclick = () => openDrawer(card.dataset.epic);
    });
  }

  // Ticket row template
  function ticketRowHtml(t) {
    const ghUrl = `${REPO_URL}/blob/${BRANCH}/issues/${encodeURIComponent(t.id)}/item.md`;
    const blockedHtml = t.blocked_by.length ? `<div><strong>Blocked by:</strong> ${t.blocked_by.map(esc).join(", ")}</div>` : "";
    const labelsHtml = t.labels.length ? `<div style="margin-top:4px;"><strong>Labels:</strong> ${t.labels.map(esc).join(", ")}</div>` : "";
    return `<div class="trow">
      <div class="trow-top">
        <div class="trow-left">
          <span class="badge b-${esc(t.status)}">${esc(t.status.replace("_", " "))}</span>
          <span class="badge b-${esc(t.type)}">${esc(t.type)}</span>
          ${t.priority === "high" ? `<span class="badge b-high">high</span>` : ""}
          <span class="trow-title">${esc(t.title)}</span>
          ${t.epic_name ? `<span class="badge b-queued">${esc(t.epic_name)}</span>` : ""}
        </div>
        <div class="trow-slug">${esc(t.id)}</div>
      </div>
      <div class="trow-body">
        ${t.description ? `<div style="white-space:pre-wrap;margin-bottom:.6rem">${esc(t.description)}</div>` : ""}
        ${blockedHtml}${labelsHtml}
        <div style="margin-top:6px;">
          Updated: ${esc(t.updated || t.created || "unknown")}
          <a href="${ghUrl}" target="_blank" rel="noopener">View on GitHub</a>
        </div>
      </div>
    </div>`;
  }

  function bindExpand(container) {
    container.querySelectorAll(".trow-top").forEach(top => {
      top.onclick = () => top.parentElement.classList.toggle("expanded");
    });
  }

  // Drawer for a mod
  let curDrawerEpic = null;
  let drawerFilter = "active";
  const backdrop = document.getElementById("drawer-backdrop");
  document.getElementById("drawer-close").onclick = () => backdrop.classList.remove("open");
  backdrop.onclick = (e) => { if (e.target === backdrop) backdrop.classList.remove("open"); };

  function openDrawer(epicId) {
    const m = DATA.mods.find(x => x.epic_id === epicId);
    if (!m) return;
    curDrawerEpic = epicId;
    drawerFilter = "active";
    document.getElementById("d-title").textContent = m.display_name;
    document.getElementById("d-sub").textContent = `${m.mod_id}, ${m.path}, epic: ${m.epic_id}`;
    const b = [
      `<span class="badge b-${esc(m.state)}">${esc(m.state)}</span>`,
      `<span class="badge b-queued">Wave ${esc(m.wave)}, ${esc(m.tier)}</span>`,
      m.release.brand_approved ? `<span class="badge b-ok">Renamed</span>` : `<span class="badge b-queued">Not renamed</span>`,
      m.release.screenshots.length ? `<span class="badge b-ok">${m.release.screenshots.length} screenshot(s)</span>` : `<span class="badge b-queued">0 screenshots</span>`,
      m.release.human_approved ? `<span class="badge b-horizon">Human approved (${esc(m.release.human_approved_at || "yes")})</span>` : `<span class="badge b-queued">Awaiting human test</span>`,
    ];
    document.getElementById("d-badges").innerHTML = b.join("");
    document.getElementById("d-steps").innerHTML = stepStripHtml(m.steps);
    renderDrawerTickets();
    backdrop.classList.add("open");
  }

  function renderDrawerTickets() {
    const m = DATA.mods.find(x => x.epic_id === curDrawerEpic);
    if (!m) return;
    const all = DATA.issues.filter(i => i.type !== "epic" && (i.mod_id === m.mod_id || i.epic === m.epic_id));
    const pills = [
      ["active", `Open (${all.filter(x => x.status !== "closed" && x.status !== "deferred").length})`],
      ["closed", `Closed (${all.filter(x => x.status === "closed").length})`],
      ["all", `All (${all.length})`],
    ];
    const pEl = document.getElementById("d-filter-pills");
    pEl.innerHTML = pills.map(([k, lbl]) =>
      `<button class="fpill ${drawerFilter === k ? "active" : ""}" data-k="${k}">${esc(lbl)}</button>`
    ).join("");
    pEl.querySelectorAll("button").forEach(b => {
      b.onclick = () => { drawerFilter = b.dataset.k; renderDrawerTickets(); };
    });

    const list = all.filter(x => {
      if (drawerFilter === "active") return x.status !== "closed" && x.status !== "deferred";
      if (drawerFilter === "closed") return x.status === "closed";
      return true;
    });
    const el = document.getElementById("d-tickets");
    el.innerHTML = list.length ? list.slice(0, 200).map(ticketRowHtml).join("") : `<div class="empty">No tickets in this bucket.</div>`;
    bindExpand(el);
  }

  // All Tickets explorer
  const epicSel = document.getElementById("t-epic");
  DATA.mods.forEach(m => {
    const opt = document.createElement("option");
    opt.value = m.mod_id;
    opt.textContent = `${m.display_name} (${m.mod_id})`;
    epicSel.appendChild(opt);
  });

  let ticketLimit = 50;
  function renderTickets(resetLimit = false) {
    if (resetLimit) ticketLimit = 50;
    const q = document.getElementById("ticket-search").value.trim().toLowerCase();
    const st = document.getElementById("t-status").value;
    const ty = document.getElementById("t-type").value;
    const pr = document.getElementById("t-priority").value;
    const ep = document.getElementById("t-epic").value;

    const filtered = DATA.issues.filter(i => {
      if (st === "active_all" && !["open", "in_progress", "blocked"].includes(i.status)) return false;
      if (st !== "all" && st !== "active_all" && i.status !== st) return false;
      if (ty !== "all" && i.type !== ty) return false;
      if (pr !== "all" && i.priority !== pr) return false;
      if (ep !== "all" && i.mod_id !== ep && !i.labels.includes("mod:" + ep)) return false;
      if (q) {
        const hay = `${i.title} ${i.id} ${i.epic_name} ${i.labels.join(" ")} ${i.description}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });

    document.getElementById("ticket-count-label").textContent =
      `Showing ${Math.min(ticketLimit, filtered.length)} of ${filtered.length} matching tickets`;
    const listEl = document.getElementById("tickets-list");
    listEl.innerHTML = filtered.length
      ? filtered.slice(0, ticketLimit).map(ticketRowHtml).join("")
      : `<div class="empty">No tickets match these filters.</div>`;
    bindExpand(listEl);

    const moreBtn = document.getElementById("load-more-btn");
    moreBtn.classList.toggle("hidden", filtered.length <= ticketLimit);
  }

  document.getElementById("load-more-btn").onclick = () => { ticketLimit += 50; renderTickets(false); };
  ["ticket-search", "t-status", "t-type", "t-priority", "t-epic"].forEach(id => {
    document.getElementById(id).addEventListener("input", () => renderTickets(true));
    document.getElementById(id).addEventListener("change", () => renderTickets(true));
  });

  // Horizon Release Table
  const yn = (ok, text) => `<span class="badge ${ok ? "b-ok" : "b-queued"}">${esc(text)}</span>`;
  document.getElementById("release-tbody").innerHTML = relMods.map(m => {
    const r = m.release;
    return `<tr>
      <td><strong>${esc(m.display_name)}</strong><div class="card-id">${esc(m.mod_id)}</div></td>
      <td>${yn(r.brand_approved, r.brand_approved ? "Approved" : "Pending")}</td>
      <td>${yn(r.has_hooks, r.has_hooks ? "26.4.1 hooks" : "Missing")}</td>
      <td>${yn(r.screenshots.length > 0, r.screenshots.length ? r.screenshots.length + " verified" : "0")}</td>
      <td>${yn(r.human_approved, r.human_approved ? (r.human_approved_at || "Approved") : "Needs test")}</td>
      <td>${r.horizon_ready ? `<span class="badge b-horizon">READY FOR PR</span>` : `<span class="badge b-queued">HOLD</span>`}</td>
    </tr>`;
  }).join("") || `<tr><td colspan="6" class="empty">No mods with release metadata yet.</td></tr>`;

  document.getElementById("mod-search").addEventListener("input", renderMods);
  document.getElementById("mod-wave-sel").addEventListener("change", renderMods);

  renderStatePills();
  renderMods();
  renderTickets(true);
})();
</script>
</body>
</html>
"""


def opaque_texture(path: Path) -> bytes | None:
    """A 16x16 8-bit RGB, RGBA or palette PNG as raw RGB, or None for any other or see-through image."""
    raw = path.read_bytes()
    w, h, depth, ctype, _, _, interlace = struct.unpack(">IIBBBBB", raw[16:29])
    if (w, h, depth, interlace) != (16, 16, 8, 0) or ctype not in (2, 3, 6):
        return None
    pos, chunks = 8, defaultdict(bytes)
    while pos < len(raw):
        size, kind = struct.unpack(">I4s", raw[pos : pos + 8])
        chunks[kind] += raw[pos + 8 : pos + 8 + size]
        pos += size + 12
    data, bpp = zlib.decompress(chunks[b"IDAT"]), {2: 3, 3: 1, 6: 4}[ctype]
    stride, prev, out = 16 * bpp, bytearray(16 * bpp), bytearray()
    for y in range(16):
        filt = data[y * (stride + 1)]
        row = bytearray(data[y * (stride + 1) + 1 : (y + 1) * (stride + 1)])
        for x in range(stride):
            left = row[x - bpp] if x >= bpp else 0
            up, diag = prev[x], prev[x - bpp] if x >= bpp else 0
            est = left + up - diag
            paeth = min((left, up, diag), key=lambda v: abs(est - v))
            row[x] = (row[x] + (0, left, up, (left + up) // 2, paeth)[filt]) & 255
        out += row
        prev = row
    if ctype == 3:
        if any(i < len(chunks[b"tRNS"]) and chunks[b"tRNS"][i] < 255 for i in out):
            return None
        return b"".join(chunks[b"PLTE"][i * 3 : i * 3 + 3] for i in out)
    if ctype == 2:
        return bytes(out)
    if any(alpha < 255 for alpha in out[3::4]):
        return None
    return bytes(v for i, v in enumerate(out) if i % 4 != 3)


def mod_textures(path: str) -> list[str]:
    """One of the mod's own block textures per floor, as base64 RGB; [] when it has no art yet."""
    found: dict[bytes, None] = {}
    for png in sorted((ROOT / path).glob("content/assets/*/textures/block/*.png")):
        rgb = opaque_texture(png)
        # Fewer than 5 colours is a flat fill or a mask, and a near-black face reads as a hole.
        if rgb and len({rgb[i : i + 3] for i in range(0, 768, 3)}) >= 5 and sum(rgb) / 768 > 60:
            found[rgb] = None
    faces = list(found)
    return [base64.b64encode(faces[i * len(faces) // len(STEPS)]).decode() for i in range(len(STEPS))] if faces else []


def recent_commits() -> list[dict[str, str]]:
    r = subprocess.run(
        ["git", "-C", str(ROOT), "log", "-12", "--no-merges", "--format=%h%x1f%cs%x1f%s"],
        capture_output=True, text=True, encoding="utf-8",
    )
    return [dict(zip(("sha", "date", "subject"), line.split("\x1f"))) for line in r.stdout.splitlines()]


def build_world(data: dict[str, Any]) -> dict[str, Any]:
    """What the tracker draws: a tower per mod, a floor per step, each floor 0..1 built."""
    originals = {e["id"]: orig for orig, e in load_mod_names().items() if isinstance(e, dict) and e.get("id")}
    open_by_mod: dict[str, list[dict[str, str]]] = defaultdict(list)
    for t in data["issues"]:
        if t["status"] in ("blocked", "in_progress", "open") and t["type"] not in ("epic", "story"):
            open_by_mod[t["mod_id"]].append({"id": t["id"], "title": t["title"], "status": t["status"]})
    towers = []
    for m in data["mods"]:
        # Combine step tickets with real repo files and the README progress table.
        rm = m["readme"]
        r = m["release"]
        code_on_disk = bool(r.get("has_hooks") and r.get("has_content") and r.get("has_src"))
        merged = {
            "1": rm.get("planning") or r.get("has_spec"),
            "2": rm.get("code") or r.get("has_scaffold"),
            "3": rm.get("code") or code_on_disk,
            "4": rm.get("parity"),
            "5": rm.get("assets") or int(r.get("total_assets") or 0) > 0,
        }
        floors: list[float | None] = []
        for num, _ in STEPS:
            st = m["steps"][str(num)]
            if m["state"] == "done" or st["status"] == "closed" or merged.get(str(num)):
                floors.append(1)
            elif st["status"] == "deferred":
                floors.append(None)
            else:
                floors.append(round(st["done"] / st["total"], 3) if st["total"] else 0)
        if m["mod_id"] == "rekkit_core":  # grows with the mods: no steps of its own, only tickets
            built = len(STEPS) * m["closed_tickets"] / max(m["total_tickets"], 1)
            floors = [round(min(max(built - i, 0), 1), 3) for i in range(len(STEPS))]
        state = "started" if m["state"] == "queued" and any(floors) else m["state"]
        original = original_name(originals.get(m["mod_id"], m["mod_id"]))
        towers.append(
            {
                "id": m["mod_id"],
                "name": m["display_name"],
                "original": original if original.lower() != m["display_name"].lower() else "",
                "path": m["path"] if (ROOT / m["path"]).is_dir() else "",
                "epic": m["epic_id"],
                "wave": m["wave"],
                "tier": m["tier"],
                "needs": m["needs"],
                "state": state,
                "floors": floors,
                "closed": m["closed_tickets"],
                "total": m["total_tickets"],
                "open": open_by_mod[m["mod_id"]][:5],
                "approved": r["human_approved_at"] if r["human_approved"] else "",
                "claimer": m.get("claimer") or "",
                "claimed_at": m.get("claimed_at") or "",
                "horizon": r.get("horizon_status") or "",
                "horizon_url": r.get("horizon_url") or "",
                "shots": [f"shots/{m['mod_id']}/{s}" for s in r["screenshots"]],
                "tex": mod_textures(m["path"]),
            }
        )
    return {
        "schema": WORLD_SCHEMA,
        "meta": data["meta"],
        "steps": FLOOR_NAMES,
        "tickets": {"closed": data["summary"]["tickets_closed"], "total": data["summary"]["tickets_total"]},
        "commits": recent_commits(),
        "mods": towers,
    }


def inline_json(value: Any) -> str:
    # Escape `</script>` defensively so issue bodies can never break the inline script tag
    return json.dumps(value, ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/")


def _load_pack_hpack_module() -> Any:
    if not PACK_HPACK_SCRIPT.is_file():
        return None
    spec = importlib.util.spec_from_file_location("_rekkit_pack_hpack", PACK_HPACK_SCRIPT)
    if not spec or not spec.loader:
        return None
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def _fallback_version_key(version: str) -> tuple:
    m = re.match(r"^(\d+(?:\.\d+)*)(?:-([0-9A-Za-z.-]+))?", str(version or ""))
    if not m:
        return ((), 0, ())
    core = tuple(int(p) for p in m.group(1).split("."))
    core += (0,) * (4 - len(core))
    pre = m.group(2)
    if pre is None:
        return core, 1, ()
    return core, 0, tuple((0, int(p), "") if p.isdigit() else (1, 0, p) for p in pre.split("."))


def _fetch_hpack_mods(url: str, headers: dict[str, str]) -> list[dict[str, str]] | None:
    try:
        req = urllib.request.Request(url, headers={k: v for k, v in headers.items() if k != "Accept"})
        with urllib.request.urlopen(req, timeout=15) as resp:
            raw = resp.read()
        with zipfile.ZipFile(io.BytesIO(raw)) as zf:
            manifest = tomllib.loads(zf.read("horizon-modpack.toml").decode("utf-8"))
        mods = manifest.get("mods") or []
        return [
            {"id": str(entry.get("id") or ""), "version": str(entry.get("version") or "")}
            for entry in mods
            if isinstance(entry, dict) and entry.get("id")
        ]
    except Exception:
        return None


def load_mod_repos() -> dict[str, dict[str, str]]:
    """Parse standalone per-mod GitHub repositories from .gitmodules (`mods/<id>`)."""
    out: dict[str, dict[str, str]] = {}
    gm = ROOT / ".gitmodules"
    if not gm.is_file():
        return out
    cur_path = ""
    for raw in gm.read_text(encoding="utf-8", errors="replace").splitlines():
        line = raw.strip()
        if line.startswith("[submodule "):
            cur_path = ""
        elif line.startswith("path ="):
            cur_path = line.split("=", 1)[1].strip()
        elif line.startswith("url =") and cur_path.startswith("mods/"):
            mod_id = cur_path.removeprefix("mods/").strip("/")
            url = line.split("=", 1)[1].strip()
            if url.endswith(".git"):
                url = url[:-4]
            m = re.match(r"^https?://github\.com/([^/]+/[^/]+?)/?$", url)
            if mod_id and m:
                out[mod_id] = {"url": f"https://github.com/{m.group(1)}", "slug": m.group(1)}
    return out


def build_downloads_data(data: dict[str, Any]) -> dict[str, Any]:
    """Resolve newest direct .hmod and .hpack release URLs and pack mod breakdowns."""
    repo = str(data["meta"].get("repo") or "JonathanLStoff/rekkit")
    mod_names = load_mod_names()
    horizon_provided = load_horizon_provided()
    mod_repos = load_mod_repos()
    pack_mod = _load_pack_hpack_module()
    pack_profiles = getattr(pack_mod, "PACK_PROFILES", {}) if pack_mod else {}
    ext_registry = getattr(pack_mod, "EXTERNAL_REGISTRY_MODS", {}) if pack_mod else {}
    vkey = getattr(pack_mod, "version_key", _fallback_version_key) if pack_mod else _fallback_version_key

    alias_to_canon: dict[str, str] = {}
    display_by_id: dict[str, str] = {}
    original_by_id: dict[str, str] = {}
    horizon_by_id: dict[str, str] = {}

    for orig_id, entry in mod_names.items():
        if not isinstance(entry, dict):
            continue
        canon = str(entry.get("id") or orig_id)
        disp = str(entry.get("display_name") or original_name(orig_id))
        alias_to_canon[orig_id] = canon
        alias_to_canon[canon] = canon
        display_by_id[canon] = disp
        display_by_id[orig_id] = disp
        orig_disp = original_name(orig_id)
        if orig_disp.lower() != disp.lower():
            original_by_id[canon] = orig_disp

    for m in data["mods"]:
        mid = m["mod_id"]
        canon = alias_to_canon.get(mid, mid)
        alias_to_canon[mid] = canon
        display_by_id.setdefault(canon, m["display_name"])
        horizon_by_id[canon] = str(m["release"].get("horizon_status") or "")

    headers = {"Accept": "application/vnd.github+json", "User-Agent": "rekkit-tracker"}
    tok = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN") or ""
    if tok:
        headers["Authorization"] = f"Bearer {tok}"

    def fetch_repo_releases(slug: str, per_page: int = 10) -> list[dict[str, Any]]:
        try:
            req = urllib.request.Request(
                f"https://api.github.com/repos/{slug}/releases?per_page={per_page}",
                headers=headers,
            )
            with urllib.request.urlopen(req, timeout=15) as resp:
                parsed = json.loads(resp.read().decode("utf-8", errors="replace"))
                return parsed if isinstance(parsed, list) else []
        except Exception:
            return []

    releases = fetch_repo_releases(repo, per_page=30)

<<<<<<< HEAD
    # Mods with a repository of their own that is not a submodule here
    try:
        owner = repo.split("/")[0]
        req = urllib.request.Request(f"https://api.github.com/users/{owner}/repos?per_page=100&sort=pushed", headers=headers)
        with urllib.request.urlopen(req, timeout=15) as resp:
            for r in json.loads(resp.read().decode("utf-8")):
                if alias_to_canon.get(r["name"]) == r["name"]:
                    mod_repos.setdefault(r["name"], {"url": r["html_url"], "slug": r["full_name"]})
    except (OSError, ValueError) as exc:
        print(f"note: could not list {repo}'s sibling repositories ({exc})", file=sys.stderr)
    install_urls: dict[str, str] = {}

=======
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
    hmod_rx = re.compile(r"^([a-z0-9_]+)-([0-9][0-9A-Za-z.+-]*)\.hmod$")
    pack_rxs = [
        ("tekkit", re.compile(r"^rekkit-tekkit-([0-9][0-9A-Za-z.+-]*)\.hpack$")),
        ("direwolf20", re.compile(r"^rekkit-direwolf20-([0-9][0-9A-Za-z.+-]*)\.hpack$")),
        ("agrarian", re.compile(r"^rekkit-agrarian-([0-9][0-9A-Za-z.+-]*)\.hpack$")),
        ("all", re.compile(r"^rekkit-([0-9][0-9A-Za-z.+-]*)\.hpack$")),
    ]

    best_mods: dict[str, dict[str, Any]] = {}
    best_packs: dict[str, dict[str, Any]] = {}

    def record_hmod(fname: str, url: str, size: int, tag: str, pub: str, standalone: bool) -> None:
        mm = hmod_rx.match(fname)
        if not mm:
            return
        raw_id, ver = mm.group(1), mm.group(2)
        cid = alias_to_canon.get(raw_id, raw_id)
        # Prefer higher semver; on equal semver prefer standalone mod repo release over aggregate release
        cand_rank = (vkey(ver), 1 if standalone else 0, pub)
        prev = best_mods.get(cid)
        if prev is None or cand_rank > prev["_rank"]:
            rinfo = mod_repos.get(cid) or {}
            best_mods[cid] = {
                "_rank": cand_rank,
                "id": cid,
                "name": display_by_id.get(cid) or original_name(cid),
                "original": original_by_id.get(cid, ""),
                "version": ver,
                "filename": fname,
                "download_url": url,
                "size": size,
                "tag": tag,
                "published_at": pub,
                "horizon": horizon_by_id.get(cid, ""),
                "repo_url": rinfo.get("url", ""),
                "repo_slug": rinfo.get("slug", ""),
            }

    for rel in releases:
        if not isinstance(rel, dict) or rel.get("draft"):
            continue
        tag = str(rel.get("tag_name") or "")
        pub = str(rel.get("published_at") or "")
        for asset in rel.get("assets") or []:
            if not isinstance(asset, dict):
                continue
            fname = str(asset.get("name") or "")
            url = str(asset.get("browser_download_url") or "")
            size = int(asset.get("size") or 0)
            if not url:
                continue
<<<<<<< HEAD
            if mm := hmod_rx.match(fname):
                record_hmod(fname, url, size, tag, pub, standalone=False)
                # The launcher takes the first mod of a release, so only a release of one mod is a link to it
                if tag == mm.group(1):
                    install_urls[alias_to_canon.get(tag, tag)] = f"https://github.com/{repo}/releases/tag/{tag}"
=======
            if hmod_rx.match(fname):
                record_hmod(fname, url, size, tag, pub, standalone=False)
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
                continue
            for pkey, prx in pack_rxs:
                pm = prx.match(fname)
                if not pm:
                    continue
                ver = pm.group(1)
                cand_rank = (vkey(ver), pub)
                prev = best_packs.get(pkey)
                if prev is None or cand_rank > prev["_rank"]:
                    best_packs[pkey] = {
                        "_rank": cand_rank,
                        "version": ver,
                        "filename": fname,
                        "download_url": url,
                        "size": size,
                        "tag": tag,
                        "published_at": pub,
                    }
                break

    # Also query each standalone mod repo so individual downloads pull directly from each mod's own repo
    for mid, rinfo in mod_repos.items():
        for rel in fetch_repo_releases(rinfo["slug"], per_page=5):
            if not isinstance(rel, dict) or rel.get("draft"):
                continue
            tag = str(rel.get("tag_name") or "")
            pub = str(rel.get("published_at") or "")
            for asset in rel.get("assets") or []:
                if not isinstance(asset, dict):
                    continue
                fname = str(asset.get("name") or "")
                url = str(asset.get("browser_download_url") or "")
                size = int(asset.get("size") or 0)
                if url and hmod_rx.match(fname):
                    record_hmod(fname, url, size, tag, pub, standalone=True)
<<<<<<< HEAD
                    install_urls[mid] = rinfo["url"]
=======
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819

    all_planned_canon = {
        alias_to_canon.get(m["mod_id"], m["mod_id"])
        for m in data["mods"]
        if m["mod_id"] != "rekkit_core" and "triage" not in m["mod_id"]
    }

    packs_out: list[dict[str, Any]] = []
    for pkey in ("all", "tekkit", "direwolf20", "agrarian"):
        prof = pack_profiles.get(pkey)
        if not prof:
            continue
        asset_info = best_packs.get(pkey) or {}
        bundled_raw = _fetch_hpack_mods(asset_info["download_url"], headers) if asset_info.get("download_url") else None

        inc_rekkit_map: dict[str, dict[str, str]] = {}
        inc_ext_map: dict[str, dict[str, str]] = {}

        if bundled_raw is not None:
            for entry in bundled_raw:
                mid = entry["id"]
                ver = entry["version"]
                if mid in ext_registry or mid in EXTERNAL_REGISTRY_NAMES:
                    inc_ext_map[mid] = {
                        "id": mid,
                        "name": EXTERNAL_REGISTRY_NAMES.get(mid) or original_name(mid),
                        "version": ver,
                    }
                else:
                    cid = alias_to_canon.get(mid, mid)
                    inc_rekkit_map[cid] = {
                        "id": cid,
                        "name": display_by_id.get(cid) or original_name(cid),
                        "original": original_by_id.get(cid, ""),
                        "version": ver,
                    }
        else:
            for eid in prof.get("external_ids") or []:
                pin = ext_registry.get(eid) or {}
                inc_ext_map[eid] = {
                    "id": eid,
                    "name": EXTERNAL_REGISTRY_NAMES.get(eid) or original_name(eid),
                    "version": str(pin.get("version") or ""),
                }

        allow = prof.get("rekkit_allow")
        if allow is None:
            planned_ids = set(all_planned_canon) | set(inc_rekkit_map.keys())
        else:
            planned_ids = {
                alias_to_canon.get(mid, mid)
                for mid in allow
                if mid not in horizon_provided and alias_to_canon.get(mid, mid) not in horizon_provided
            } | set(inc_rekkit_map.keys())

        coming_soon = [
            {
                "id": cid,
                "name": display_by_id.get(cid) or original_name(cid),
                "original": original_by_id.get(cid, ""),
            }
            for cid in planned_ids
            if cid not in inc_rekkit_map
        ]
        coming_soon.sort(key=lambda x: x["name"].lower())

        inc_rekkit = sorted(inc_rekkit_map.values(), key=lambda x: x["name"].lower())
        inc_ext = sorted(inc_ext_map.values(), key=lambda x: x["name"].lower())

        packs_out.append(
            {
                "key": pkey,
                "pack_id": str(prof.get("pack_id") or pkey),
                "name": str(prof.get("name") or pkey),
                "description": str(prof.get("description") or ""),
                "version": str(asset_info.get("version") or ""),
                "filename": str(asset_info.get("filename") or ""),
                "download_url": str(asset_info.get("download_url") or ""),
                "size": int(asset_info.get("size") or 0),
                "tag": str(asset_info.get("tag") or ""),
                "published_at": str(asset_info.get("published_at") or ""),
                "included_rekkit": inc_rekkit,
                "included_external": inc_ext,
                "coming_soon": coming_soon,
            }
        )

    mods_out = [
<<<<<<< HEAD
        {**{k: v for k, v in item.items() if k != "_rank"}, "install_url": install_urls.get(item["id"], "")}
=======
        {k: v for k, v in item.items() if k != "_rank"}
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
        for item in sorted(best_mods.values(), key=lambda x: x["name"].lower())
    ]
    live_ids = {m["id"] for m in mods_out}
    coming_soon_mods = [
        {
            "id": cid,
            "name": display_by_id.get(cid) or original_name(cid),
            "original": original_by_id.get(cid, ""),
            "repo_url": (mod_repos.get(cid) or {}).get("url", ""),
        }
        for cid in all_planned_canon
        if cid not in live_ids
    ]
    coming_soon_mods.sort(key=lambda x: x["name"].lower())

    public_meta = {
        "sha": data["meta"].get("sha", ""),
        "built_at": data["meta"].get("built_at", ""),
    }

    return {
        "meta": public_meta,
        "packs": packs_out,
        "mods": mods_out,
        "coming_soon_mods": coming_soon_mods,
    }


def render_site(data: dict[str, Any], out_dir: Path) -> None:
    (out_dir / "progress").mkdir(parents=True, exist_ok=True)
    (out_dir / "downloads").mkdir(parents=True, exist_ok=True)
    (out_dir / "tickets").mkdir(parents=True, exist_ok=True)

    world = build_world(data)
    downloads = build_downloads_data(data)

<<<<<<< HEAD
    guide = INSTALL_GUIDE.read_text(encoding="utf-8")
    shutil.copytree(INSTALL_GUIDE.with_suffix(""), out_dir / "install", dirs_exist_ok=True)

=======
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
    home_world = {
        "meta": {"sha": world["meta"]["sha"], "built_at": world["meta"]["built_at"]},
        "tickets": world["tickets"],
        "mods": [{"id": m["id"], "state": m["state"], "floors": m["floors"]} for m in world["mods"]],
    }
    home_page = (
        HOME_TEMPLATE.read_text(encoding="utf-8")
<<<<<<< HEAD
        .replace("__INSTALL__", guide.replace("__ROOT__", ""))
=======
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
        .replace("__WORLD_JSON__", inline_json(home_world))
        .replace("__DOWNLOADS_JSON__", inline_json(downloads))
    )
    (out_dir / "index.html").write_text(home_page, encoding="utf-8")

    progress_page = PROGRESS_TEMPLATE.read_text(encoding="utf-8").replace("__WORLD_JSON__", inline_json(world))
    (out_dir / "progress" / "index.html").write_text(progress_page, encoding="utf-8")

<<<<<<< HEAD
    downloads_page = DOWNLOADS_TEMPLATE.read_text(encoding="utf-8").replace("__INSTALL__", guide.replace("__ROOT__", "../")).replace("__DOWNLOADS_JSON__", inline_json(downloads))
=======
    downloads_page = DOWNLOADS_TEMPLATE.read_text(encoding="utf-8").replace("__DOWNLOADS_JSON__", inline_json(downloads))
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
    (out_dir / "downloads" / "index.html").write_text(downloads_page, encoding="utf-8")

    (out_dir / "world.json").write_text(json.dumps(world, ensure_ascii=False), encoding="utf-8")
    (out_dir / "downloads.json").write_text(json.dumps(downloads, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    board = HTML_TEMPLATE.replace("__BOARD_DATA_JSON__", inline_json(data))
    (out_dir / "tickets" / "index.html").write_text(board, encoding="utf-8")
    (out_dir / "board-data.json").write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    (out_dir / ".nojekyll").write_text("", encoding="utf-8")
    for m in data["mods"]:
        for shot in m["release"]["screenshots"]:
            src = ROOT / m["path"] / "screenshots" / shot
            if not src.is_file() and m["release"].get("dir_name"):
                src = MODS_DIR / m["release"]["dir_name"] / "screenshots" / shot
            if not src.is_file():
                continue
            dest = out_dir / "shots" / m["mod_id"] / shot
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(src, dest)


def main() -> int:
    ap = argparse.ArgumentParser(description="Build static Rekkit ticket board site for GitHub Pages.")
    ap.add_argument("--out", default=str(ROOT / "target" / "board-site"), help="Output directory (default: target/board-site)")
    ap.add_argument("--repo", default=None, help="GitHub owner/repo slug for issue links")
    args = ap.parse_args()

    out_dir = Path(args.out)
    data = build_board_data(args.repo)
    render_site(data, out_dir)
    s = data["summary"]
    idx = out_dir / "index.html"
    print(
        f"Built board site in {out_dir} ({idx.stat().st_size:,} bytes): "
        f"{s['mods_total']} mods ({s['mods_horizon_ready']} Horizon-ready), "
        f"{s['tickets_total']} tickets ({s['tickets_open']} open, {s['tickets_closed']} closed)."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
