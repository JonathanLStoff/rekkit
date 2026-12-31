import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent
SYMBOL_DIRS = [ROOT / "src" / "symbols", ROOT / "src" / "age_symbols"]
OUT = ROOT / "content" / "data" / "mystcraft" / "loot_table" / "chests" / "treasure.json"


def read_symbols():
    found = {}
    literal = re.compile(r'id:\s*"([a-z0-9_]+)"[\s\S]*?rarity:\s*([0-9.]+)')
    macro = re.compile(r'!\(\s*"([a-z0-9_]+)"\s*,\s*"[^"]*"\s*,\s*([0-9.]+)')
    for directory in SYMBOL_DIRS:
        for path in sorted(directory.glob("*.rs")):
            text = path.read_text(encoding="utf-8")
            for pattern in (literal, macro):
                for symbol_id, rarity in pattern.findall(text):
                    found.setdefault(symbol_id, float(rarity))
    return {k: v for k, v in found.items() if v > 0.0}


def count_entry(name, low, high, weight):
    return {
        "type": "minecraft:item",
        "name": name,
        "weight": weight,
        "functions": [
            {
                "function": "minecraft:set_count",
                "count": {"type": "minecraft:uniform", "min": low, "max": high},
            }
        ],
    }


def page_entry(symbol_id, weight):
    return {
        "type": "minecraft:item",
        "name": "mystcraft:page",
        "weight": weight,
        "functions": [
            {
                "function": "minecraft:set_components",
                "components": {"minecraft:custom_data": {"mystcraft_symbol": symbol_id}},
            }
        ],
    }


def notebook_entry(spread, weight):
    return {
        "type": "minecraft:item",
        "name": "mystcraft:notebook",
        "weight": weight,
        "functions": [
            {
                "function": "minecraft:set_components",
                "components": {"minecraft:custom_data": {"mystcraft_random": spread}},
            }
        ],
    }


def main():
    symbols = read_symbols()
    if not symbols:
        raise SystemExit("no symbols with rarity > 0 found")
    entries = [
        count_entry("minecraft:book", 1, 8, 50),
        count_entry("minecraft:paper", 1, 32, 50),
        notebook_entry("3-8", 100),
        notebook_entry("6-16", 40),
    ]
    for symbol_id in sorted(symbols):
        entries.append(page_entry(symbol_id, max(1, round(symbols[symbol_id] * 100))))
    table = {
        "type": "minecraft:chest",
        "pools": [
            {
                "rolls": {"type": "minecraft:uniform", "min": 4, "max": 8},
                "entries": entries,
            }
        ],
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(table, indent=2) + "\n", encoding="utf-8")
    print(f"wrote {OUT} with {len(symbols)} page entries")


if __name__ == "__main__":
    main()
