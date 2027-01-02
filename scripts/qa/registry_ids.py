"""Ids a mod's hooks ask the game for at launch that its content does not have (the game crashes on them).
usage: python scripts/qa/registry_ids.py <mod> [...]"""
import pathlib
import re
import sys

CALL = re.compile(r'\b(?:r|registry|reg)\s*\.\s*(item|block|item_key|block_key|entity_type|entity_type_key)\(\s*"([^"]+)"', re.S)
bad = 0
for mod in sys.argv[1:]:
    root = pathlib.Path("mods") / mod
    data = root / "content/data" / mod / "horizon"
    have = {k: {str(p.relative_to(data / k).with_suffix("")).replace("\\", "/") for p in (data / k).rglob("*.json")}
            for k in ("item", "block", "entity_type")}
    have["item"] |= have["block"]
    calls = 0
    for f in sorted((root / "hooks/src").rglob("*.rs")):
        text = f.read_text(encoding="utf-8")
        for m in CALL.finditer(text):
            calls += 1
            kind, ident = m[1].removesuffix("_key"), m[2]
            space, _, path = ident.rpartition(":")
            line = text.count("\n", 0, m.start()) + 1
            if not space and path in have[kind]:
                bad += 1
                print(f"{f}:{line}: {ident}: the namespace is missing")
            elif space == mod and path not in have[kind]:
                bad += 1
                print(f"{f}:{line}: {ident}: no such {kind} in the content")
    print(f"{mod}: {calls} ids checked")
sys.exit(bool(bad))
