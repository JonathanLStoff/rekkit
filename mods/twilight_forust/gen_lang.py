import json

from gen_lib import ASSETS, MOD, ROOT, write

LANG_DIR = ROOT / "mods" / MOD / "lang"
TARGET = ASSETS / "lang" / "en_us.json"


def main():
    merged = json.loads(TARGET.read_text(encoding="utf-8")) if TARGET.exists() else {}
    parts = sorted(LANG_DIR.glob("*.part.json"))
    for part in parts:
        merged.update(json.loads(part.read_text(encoding="utf-8")))
    write(TARGET, dict(sorted(merged.items())))
    print(f"merged {len(parts)} parts, {len(merged)} keys into {TARGET.name}")


if __name__ == "__main__":
    main()
