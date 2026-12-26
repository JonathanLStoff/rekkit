#!/usr/bin/env python3
"""Copy railcraft's GUI sheets, write its generic menu types, and check that every texture a model names exists.

    python gen_screens.py
"""
import json
import shutil
from pathlib import Path

MOD = Path(__file__).resolve().parent
ROOT = MOD.parents[1]
NS = "railcraft"
CONTENT = MOD / "content"
ASSETS = CONTENT / "assets" / NS
GUI_SRC = ROOT / "assets/extracted/railcraft/railcraft/client/textures/gui"
GUI_DST = ASSETS / "textures/gui"
MODELS = ASSETS / "models"
MENU = CONTENT / "data" / NS / "horizon/menu"
SLOT_COUNTS = [1, 2, 3, 4, 6, 9, 11, 13, 14, 18, 27]


def write_gui():
    GUI_DST.mkdir(parents=True, exist_ok=True)
    sheets = sorted(GUI_SRC.glob("*.png"))
    for sheet in sheets:
        shutil.copyfile(sheet, GUI_DST / sheet.name)
    return len(sheets)


def write_menus():
    MENU.mkdir(parents=True, exist_ok=True)
    for n in SLOT_COUNTS:
        (MENU / f"slots_{n}.json").write_text(json.dumps({"slots": n, "data_slots": 12}, indent=2) + "\n",
                                              encoding="utf-8")
    # The cart menus: an anchor's one slot and a work cart's nine grid cells and result.
    for name, n in {"cart_anchor": 1, "cart_work": 10, "cart_relayer": 3, "cart_undercutter": 8, "cart_bore": 25, "cart_steam": 6}.items():
        (MENU / f"{name}.json").write_text(json.dumps({"slots": n, "data_slots": 12}, indent=2) + "\n",
                                           encoding="utf-8")
    return len(SLOT_COUNTS) + 6


def check_textures():
    """Every texture a model names as railcraft:<path> needs textures/<path>.png."""
    named, missing = 0, []
    for model in sorted(MODELS.rglob("*.json")):
        textures = json.loads(model.read_text(encoding="utf-8")).get("textures", {})
        for value in textures.values():
            if not isinstance(value, str) or value.startswith("#") or not value.startswith(f"{NS}:"):
                continue
            named += 1
            path = ASSETS / "textures" / (value[len(NS) + 1:] + ".png")
            if not path.exists():
                missing.append(f"{model.relative_to(MODELS).as_posix()}: {value}")
    return named, missing


def main():
    sheets = write_gui()
    menus = write_menus()
    named, missing = check_textures()
    print(f"gui sheets {sheets}, menus {menus}")
    print(f"textures named by models {named}, missing {len(missing)}")
    for m in missing:
        print("  " + m)


main()
