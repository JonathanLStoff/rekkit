import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent
NS = "mystcraft"
LANG = ROOT / "content/assets/mystcraft/lang/en_us.json"
SOUNDS = ROOT / "content/assets/mystcraft/sounds.json"
SPEC = ROOT.parents[1] / "planning/mods/mystcraft.md"
RUST_TABLES = [ROOT / "src/symbols", ROOT / "src/age_symbols"]

ID_RE = re.compile(r'\bid:\s*"([a-z0-9_]+)"')
ROW_RE = re.compile(r"^\|\s*([a-z0-9_]+)\s*\|\s*([^|]+?)\s*\|", re.M)
DISPLAY_RE = re.compile(r'display name "([^"]+)"')
HEADING_RE = re.compile(r"^#+ ([^\n(]+?) \(([a-z0-9_]+)\)\s*$", re.M)
PAREN_RE = re.compile(r"\s*\([^)]*\)\s*$")

UNSTABLE_KINDS = ["black", "red", "blue", "purple", "white", "unknown"]

SYMBOL_NAMES = {
    "biocon_single": "Single Biome",
    "biocon_tiled": "Tiled Biomes",
    "biocon_native": "Native Biome Controller",
    "sun_dark": "Dark Sun",
    "moon_dark": "Dark Moon",
    "stars_dark": "Dark Stars",
    "mod_color_red": "Red",
    "mod_color_yellow": "Yellow",
    "mod_color_green": "Green",
    "mod_color_cyan": "Cyan",
    "mod_color_blue": "Blue",
    "mod_color_magenta": "Magenta",
    "mod_color_black": "Black",
    "mod_color_white": "White",
    "mod_gradient": "Gradient",
    "color_sunset": "Sunset Color",
    "env_accel": "Accelerated",
    "env_explosions": "Spontaneous Explosions",
    "env_lightning": "Charged",
    "env_meteor": "Meteors",
    "env_scorch": "Scorched Surface",
    "caves": "Caves",
    "ravines": "Ravines",
    "dense_ores": "Dense Ores",
    "star_fissure": "Star Fissure",
    "cry_form_cry": "Crystals",
    "cry_form_glow": "GlowStone Crystals",
    "huge_trees": "Huge Trees",
    "villages": "Villages",
    "dungeons": "Dungeons",
    "mod_north": "North",
    "mod_east": "East",
    "mod_south": "South",
    "mod_west": "West",
    "mod_noon": "Noon",
    "mod_end": "End",
    "mod_rising": "Rising",
    "mod_setting": "Setting",
    "mod_clear": "Clear Modifiers",
    "mod_zero": "Zero Length",
    "mod_half": "Half Length",
    "mod_full": "Full Length",
    "mod_double": "Double Length",
    "no_sea": "No Seas",
}

EXTRA = {
    f"tooltip.{NS}.agebook": "Age: %s",
    f"tooltip.{NS}.notebook": "Pages: %s",
    f"block.{NS}.black_ink": "Liquid Black Dye",
    f"gui.{NS}.notebook": "Notebook",
    f"gui.{NS}.desk": "Writing Desk",
    f"gui.{NS}.binder": "Page Binder",
    f"gui.{NS}.link_modifier": "Link Modifier",
    f"gui.{NS}.scroll_notebooks": "Scroll Notebooks",
    f"command.{NS}.instability": "Age instability: %s",
    f"command.{NS}.mode": "%s %s %s",
    f"command.{NS}.created_slot": "Created age %s",
    f"command.{NS}.no_free_slot": "No free age slot",
    f"item.{NS}.blank_page": "Blank Page",
    f"tooltip.{NS}.linkbook": "%s",
    f"entity.{NS}.linkbook_entity": "Linkbook",
    f"entity.{NS}.falling_block": "Falling Block",
    f"entity.{NS}.meteor": "Meteor",
    f"entity.{NS}.archivist": "Archivist",
}


def rust_ids():
    ids = []
    for folder in RUST_TABLES:
        for path in sorted(folder.glob("*.rs")):
            for found in ID_RE.findall(path.read_text(encoding="utf-8")):
                if found not in ids:
                    ids.append(found)
    return ids


def spec_names():
    text = SPEC.read_text(encoding="utf-8")
    names = {}
    for ident, display in ROW_RE.findall(text):
        quoted = DISPLAY_RE.search(display)
        name = quoted.group(1) if quoted else PAREN_RE.sub("", display)
        names.setdefault(ident, name)
    for display, ident in HEADING_RE.findall(text):
        names.setdefault(ident, PAREN_RE.sub("", display).strip())
    return names


def title(ident):
    return " ".join(part.capitalize() for part in ident.split("_"))


def build():
    names = spec_names()
    for ident, name in SYMBOL_NAMES.items():
        names.setdefault(ident, name)
    new = {}
    missing = []
    for ident in rust_ids():
        if ident not in names:
            missing.append(ident)
        new[f"symbol.{NS}.{ident}"] = names.get(ident, title(ident))
    for kind in UNSTABLE_KINDS:
        new[f"block.{NS}.unstable.{kind}"] = f"Unstable Block ({kind.capitalize()})"
    new.update(EXTRA)
    sounds = json.loads(SOUNDS.read_text(encoding="utf-8"))
    for event in sounds:
        new[f"subtitles.{event}"] = title(event.split(".")[-1].replace("-", "_"))
    return new, missing


def main():
    merged = json.loads(LANG.read_text(encoding="utf-8"))
    new, missing = build()
    added = sum(1 for key in new if key not in merged)
    merged.update(new)
    LANG.write_text(json.dumps(merged, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"lang keys: {len(merged)} total, {added} added, {len(new) - added} refreshed")
    if missing:
        print("symbols without spec name (title-cased id): " + ", ".join(missing))


if __name__ == "__main__":
    main()
