#!/usr/bin/env python3
"""power_map.py [--write]: compare the energy every mod uses with planning/power-map.json; --write records what the code uses.

Thermal and BuildRust once ran on two energies that never met. So a mod takes and gives energy only through core
(rekkit_hooks::power, rf, eu, energies), whose lookups join RF and MJ, and takes its exchange rates from rekkit_core::energy."""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MAP = ROOT / "planning" / "power-map.json"
USES = {
    "MJ": r"\bMJ,|\bMJ_CONDUIT\b|power::(receiver|offer)\(",
    "RF": r"&(rf::)?RF,|\brf::(receiver|offer)\(|\bRfReceiver for\b",
    "EU": r"&(eu::)?EU,|\bEU_ITEM\b|\beu::(give|tile)\(|\bEuTile for\b|\bcircuit::|\beu_machine::",
    "EMC": r"\bEmcNode\b",
    "blutricity": r"\bBLUTRICITY\b",
    "LP": r"\bLIFE_ESSENCE\b",
}
OWN_LINK = re.compile(r"CapabilityKey::(?:extension|new)\(\s*\"[^\"]*(?:energy|power|\brf|\bmj|\beu|emc|joule|blutric|life_essence)[^\"]*\"", re.I)
OWN_RATE = re.compile(r"const\s+\w*(?:RF|MJ|EU|JOULES|AE)_PER_(?:RF|MJ|EU|JOULE)\w*\s*:\s*\w+\s*=\s*[\d_.]+\s*;")
NEIGHBOUR = re.compile(r"\.capability\(\s*[^,()]*(?:\([^)]*\))?[^,()]*,\s*&(?:\w+::)*(MJ|RF|EU)\b")

RAW_OFFER = re.compile(r"block_entity_capability\w*\(\s*&(?:\w+::)*(MJ|RF)\b")


def sources(mod_id: str) -> dict[str, str]:
    base = ROOT / "mods" / mod_id
    return {p.relative_to(ROOT / "mods").as_posix(): p.read_text(encoding="utf-8")
            for part in ("src", "hooks/src") for p in sorted((base / part).rglob("*.rs"))}


def uses(code: dict[str, str]) -> list[str]:
    text = "\n".join(code.values())
    return [kind for kind, sign in USES.items() if re.search(sign, text)]


def problems(mod_id: str) -> list[tuple]:
    """(mod, kind, owner, why), as look_checks.py reports them."""
    plan, code = json.loads(MAP.read_text(encoding="utf-8")), sources(mod_id)
    found, now = [], uses(code)
    planned = plan["mods"].get(mod_id)
    if planned is None:
        found.append(f"is not in planning/power-map.json (its code uses {', '.join(now) or 'no energy'}): "
                     "check that against planning/power-map.md, then run scripts/power_map.py --write")
    elif sorted(planned) != sorted(now):
        found.append(f"uses {', '.join(now) or 'no energy'}, but planning/power-map.json says {', '.join(planned) or 'none'}")
    for path, text in code.items():
        if hit := OWN_LINK.search(text):
            found.append(f"{path} makes an energy link of its own ({hit[0]}): use core's, or add it to rekkit_hooks::energies")
        if hit := OWN_RATE.search(text):
            found.append(f"{path} has an exchange rate of its own ({hit[0]}): use rekkit_core::energy's")
        if (hit := NEIGHBOUR.search(text)) and path not in plan["reads_directly"]:
            found.append(f"{path} looks {hit[1]} up itself, so a block with the other energy is missed: "
                         "use rekkit_hooks::power::receiver, rf::receiver or eu::tile")
        if (hit := RAW_OFFER.search(text)) and "rf::offer(" not in text and path not in plan["reads_directly"]:
            found.append(f"{path} offers {hit[1]} itself, so Mekanism and other mods on Horizon's shared energy miss it: "
                         "use rekkit_hooks::power::offer or rf::offer")
    return [(mod_id, "shared energy", "hook-engineer", why) for why in found]


def main() -> int:
    mods = sorted(p.parents[1].name for p in (ROOT / "mods").glob("*/hooks/Cargo.toml"))
    if "--write" in sys.argv[1:]:
        plan = json.loads(MAP.read_text(encoding="utf-8"))
        plan["mods"] = {m: uses(sources(m)) for m in mods}
        MAP.write_text(json.dumps(plan, indent=2) + "\n", encoding="utf-8")
    found = [p for m in mods for p in problems(m)]
    for mod_id, kind, _, why in found:
        print(f"{mod_id}: {kind}: {why}")
    print(f"{len(mods)} mods checked, {len(found)} problems")
    return bool(found)


if __name__ == "__main__":
    sys.exit(main())
