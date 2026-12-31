import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = HERE / "content/assets" / HERE.name / "lang/en_us.json"


def main():
    names = {f"itemGroup.{HERE.name}.{HERE.name}": "ThaumRust 4", f"block.{HERE.name}.aura_node": "Aura Node", f"item.{HERE.name}.wand": "Wand"}
    for path in sorted((HERE / "lang").glob("*.part.json")):
        names |= json.loads(path.read_text(encoding="utf-8"))
    OUT.write_text(json.dumps(dict(sorted(names.items())), indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    data = HERE / "content/data" / HERE.name / "horizon"
    for kind in ("block", "item"):
        missing = [p.stem for p in (data / kind).glob("*.json") if not any(f"{k}.{HERE.name}.{p.stem}" in names for k in ("block", "item"))]
        print(kind, "without a name:", missing)
    print(len(names))


if __name__ == "__main__":
    main()
