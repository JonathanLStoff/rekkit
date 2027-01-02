import json
from pathlib import Path

from contract_scenarios import SCENARIOS
from contract_scenarios_core import SCENARIOS_CORE

for _block, _extra in SCENARIOS_CORE.items():
    SCENARIOS.setdefault(_block, []).extend(_extra)

ROOT = Path(__file__).resolve().parents[2]
CONTRACT = ROOT / "planning" / "mods" / "mystcraft.contract"


def merged(existing, generated):
    if existing:
        return existing
    return generated


def main():
    for block, extra in SCENARIOS.items():
        path = CONTRACT / f"{block}.json"
        data = json.loads(path.read_text(encoding="utf-8"))
        data["scenarios"] = merged(data.get("scenarios", []), extra)
        path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
