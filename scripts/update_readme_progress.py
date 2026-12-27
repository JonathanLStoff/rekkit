#!/usr/bin/env python3
"""Update the <!-- MOD-PROGRESS:START --> ... <!-- MOD-PROGRESS:END --> table in README.md."""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import release_plan as rp

NAMES_PATH = ROOT / "planning" / "mod-names.json"
README_PATH = ROOT / "README.md"
MODS_ROOT = ROOT / "mods"
PLAN_ROOT = ROOT / "planning" / "mods"
COMPLETED_PATH = ROOT / "tmp" / "qa" / "swarm-completed.txt"

START = "<!-- MOD-PROGRESS:START -->"
END = "<!-- MOD-PROGRESS:END -->"


def mark(ok: bool) -> str:
    return "✅" if ok else "❌"


def main() -> int:
    names = json.loads(NAMES_PATH.read_text(encoding="utf-8"))
    completed = set()
    if COMPLETED_PATH.is_file():
        for ln in COMPLETED_PATH.read_text(encoding="utf-8", errors="replace").splitlines():
            tok = ln.strip().split()[0] if ln.strip() else ""
            if tok and not tok.startswith("#"):
                completed.add(tok)

    lines = [
        START,
        "| Mod | Planning | Code Finished | Parity Tested | Assets Created | Done |",
        "|---|:---:|:---:|:---:|:---:|:---:|",
    ]
    planned_later: list[tuple[str, str]] = []
    active_count = 0
    for orig_id, info in names.items():
        disp = info["display_name"]
        if info.get("planned_for_later"):
            planned_later.append((disp, info.get("planned_note", "")))
            continue
        active_count += 1
        new_id = info["id"]
        mod_dir = (
            MODS_ROOT / new_id if (MODS_ROOT / new_id).is_dir()
            else (MODS_ROOT / orig_id if (MODS_ROOT / orig_id).is_dir() else None)
        )
        planned = (PLAN_ROOT / f"{new_id}.md").is_file() or (PLAN_ROOT / f"{orig_id}.md").is_file()
        code_done = bool(mod_dir and (mod_dir / "hooks" / "Cargo.toml").is_file() and (mod_dir / "src").is_dir())
        parity = bool(mod_dir and (mod_dir.name in completed or orig_id in completed or new_id in completed))
        assets_done = bool(mod_dir and (mod_dir / "content" / "assets").is_dir() and len(rp.original_assets(mod_dir)) == 0)
        done = bool(mod_dir and rp.brand_approved(mod_dir) and assets_done and parity)
        lines.append(
            f"| {disp} | {mark(planned)} | {mark(code_done)} | {mark(parity)} | {mark(assets_done)} | {mark(done)} |"
        )
    if planned_later:
        lines.extend(["", "### Planned for Later", ""])
        for disp, note in planned_later:
            lines.append(f"- **{disp}**" + (f" — {note}" if note else ""))
    lines.append(END)

    readme = README_PATH.read_text(encoding="utf-8")
    if START not in readme or END not in readme:
        print("README.md is missing MOD-PROGRESS markers.", file=sys.stderr)
        return 1
    updated = re.sub(rf"{re.escape(START)}.*?{re.escape(END)}", "\n".join(lines), readme, flags=re.S)
    README_PATH.write_text(updated, encoding="utf-8")
    print(f"Updated README.md mod progress table ({active_count} active, {len(planned_later)} planned for later).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
