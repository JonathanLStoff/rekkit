#!/usr/bin/env python3
"""Generate/refresh planning/replaced-assets.json: the repo-wide JSON of truth for replaced vs original assets."""
from __future__ import annotations

import argparse
import datetime
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import release_plan as rp

MODS_ROOT = ROOT / "mods"
LEDGER_PATH = ROOT / "planning" / "replaced-assets.json"
NAMES_PATH = ROOT / "planning" / "mod-names.json"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--mod", help="Refresh this mod's entry only; the others stay as they are")
    only = ap.parse_args().mod
    old = json.loads(LEDGER_PATH.read_text(encoding="utf-8")).get("mods", {}) if LEDGER_PATH.is_file() else {}
    names = {}
    if NAMES_PATH.is_file():
        try:
            names = json.loads(NAMES_PATH.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            names = {}

    mods_out: dict[str, dict] = {}
    total_all = 0
    total_replaced = 0
    total_remaining = 0

    for mod_dir in sorted(p for p in MODS_ROOT.iterdir() if p.is_dir() and p.name != "example_mod"):
        assets_dir = mod_dir / "content" / "assets"
        # A mod whose submodule is not checked out has no files here: its entry stays as it is.
        if not assets_dir.is_dir() or (only and mod_dir.name != only):
            if entry := old.get(mod_dir.name):
                mods_out[mod_dir.name] = entry
                total_all += entry["total"]
                total_replaced += entry["replaced"]
                total_remaining += entry["remaining_original"]
            continue
        all_files = sorted(
            p.relative_to(mod_dir).as_posix()
            for p in assets_dir.rglob("*")
            if p.is_file() and p.suffix.lower() in (".png", ".ogg", ".wav")
        )
        orig_files = rp.original_assets(mod_dir)
        orig_set = set(orig_files)
        replaced_files = [f for f in all_files if f not in orig_set]

        total_all += len(all_files)
        total_replaced += len(replaced_files)
        total_remaining += len(orig_files)

        disp = mod_dir.name
        for orig_id, info in names.items():
            if info.get("id") == mod_dir.name or orig_id == mod_dir.name:
                disp = info.get("display_name", disp)
                break

        mods_out[mod_dir.name] = {
            "display_name": disp,
            "total": len(all_files),
            "replaced": len(replaced_files),
            "remaining_original": len(orig_files),
            "complete": len(orig_files) == 0,
            "replaced_files": replaced_files,
        }

    ledger = {
        "updated_at": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
        "summary": {
            "mods_with_assets": len(mods_out),
            "total_assets": total_all,
            "replaced": total_replaced,
            "remaining_original": total_remaining,
        },
        "mods": mods_out,
    }
    LEDGER_PATH.parent.mkdir(parents=True, exist_ok=True)
    LEDGER_PATH.write_text(json.dumps(ledger, indent=2) + "\n", encoding="utf-8")
    print(
        f"Updated {LEDGER_PATH.relative_to(ROOT)}: "
        f"{total_replaced}/{total_all} replaced ({total_remaining} original remaining across {len(mods_out)} mods)."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
