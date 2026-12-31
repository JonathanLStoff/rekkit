from pathlib import Path

ROOT = Path(__file__).resolve().parent
KINDS = ["arcane", "aspects", "crafting", "crucible", "infusion", "infusion_enchantment", "research", "smelting_bonus"]
OUT = ROOT / "hooks" / "src" / "index.rs"
REL = f"content/data/{ROOT.name}"


def main():
    lines = []
    for kind in KINDS:
        folder = "recipe" if kind == "crafting" else f"thaumcraft/{kind}"
        files = sorted((ROOT / REL / folder).glob("*.json"))
        lines.append(f"pub const {kind.upper()}: &[(&str, &str)] = &[")
        for path in files:
            lines += ["    (", f'        "{path.stem}",', f'        include_str!("../../{REL}/{folder}/{path.name}"),', "    ),"]
        lines.append("];")
        print(kind, len(files))
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
