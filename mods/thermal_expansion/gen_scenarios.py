"""Puts the scenarios of scenarios/ in the contract files of Thermal Expansion, without making any content, and lists the
crafting attributes that have none. `python mods/thermal_expansion/gen_scenarios.py [group ...]`

The scenarios' steps are the shared ones of InrustrialCraft 2 (gen_steps.py), imported from its folder."""

import importlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MOD = "thermal_expansion"
CONTRACT = ROOT / "planning" / "mods" / f"{MOD}.contract"
sys.path.append(str(ROOT / "mods" / "inrustrialcraft_2"))
import gen_steps  # noqa: E402

gen_steps.MOD = MOD  # a block name without a namespace is this mod's, not InrustrialCraft 2's


def write(path, data):
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def main(groups):
    crafting = None
    for group in groups:
        module = importlib.import_module(f"scenarios.{group}")
        if group == "crafting":
            crafting = module
        for name, scenarios in module.SCENARIOS.items():
            path = CONTRACT / f"{name}.json"
            data = json.loads(path.read_text(encoding="utf-8"))
            ours = {s["name"] for s in scenarios}
            data["scenarios"] = [s for s in data.get("scenarios", []) if s["name"] not in ours] + [{"for": [name], **s} for s in scenarios]
            write(path, data)
    if crafting:
        report(crafting)


def report(crafting):
    """The crafting attributes with no scenario, and why: an excluded kind, a fault of the port, or nothing in the port."""
    covered = {(item, s["covers"][0]) for item, scenarios in crafting.SCENARIOS.items() for s in scenarios}
    left, total = [], 0
    for item, texts in crafting.FEATURE_ENTRIES.items():
        for text in texts:
            body = re.sub(r"^L\d: ", "", text)
            if "craft" not in body.lower():
                continue
            total += 1
            if (item, body.replace(crafting.CUT.get(item, ""), "")) in covered:
                continue
            why = "excluded (not hand crafting)" if crafting.EXCLUDED.search(item) else "no port recipe"
            left.append(f"{item}: {body} [{why}]")
    print(f"crafting attributes: {total}; covered: {len(covered)}; not covered: {len(left)}")
    print("\n".join(left))


if __name__ == "__main__":
    main(sys.argv[1:] or ["crafting", "machines", "augments", "power", "storage", "generators", "gear", "metals", "networks", "makers", "buttons", "links", "flows", "carried",
                          "basics", "boosts", "liquids", "linked", "bars", "ranged", "florbs", "lights", "plates"])
