"""sounds.json: the steam locomotive's whistle, three of the original's recordings picked at random.

The recordings are copies of assets/extracted/rustyrails/.../sounds/locomotive/steam (no new audio).
"""

import json
import shutil
import sys
from pathlib import Path

MOD = Path(__file__).resolve().parent
ROOT = MOD.parents[1]
NS = "rustyrails"
ASSETS = MOD / "content" / "assets" / NS
SOURCE = ROOT / "assets/extracted/rustyrails/rustyrails/client/sounds"
WHISTLES = ["locomotive/steam/whistle1", "locomotive/steam/whistle2", "locomotive/steam/whistle3"]


def main():
    problems = 0
    events = {}
    for name in WHISTLES:
        src = SOURCE / f"{name}.ogg"
        if not src.is_file():
            print(f"missing {src}")
            problems += 1
            continue
        dst = ASSETS / "sounds" / f"{name}.ogg"
        dst.parent.mkdir(parents=True, exist_ok=True)
        if not dst.exists():  # our own art (gen_art.py): never overwrite it with the original
            shutil.copyfile(src, dst)
    events["locomotive.steam.whistle"] = {"sounds": [f"{NS}:{name}" for name in WHISTLES]}
    (ASSETS / "sounds.json").write_text(json.dumps(events, indent=2) + "\n", encoding="utf-8")
    print(f"sounds={len(WHISTLES)} events={len(events)} problems={problems}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
