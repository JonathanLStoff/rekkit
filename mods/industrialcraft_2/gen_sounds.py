"""sounds.json: every .ogg is an event, named by its path with dots."""

from gen_lib import ASSETS, MOD, write

SOUNDS = ASSETS / "sounds"

if __name__ == "__main__":
    events = {}
    for path in sorted(SOUNDS.rglob("*.ogg")):
        name = path.relative_to(SOUNDS).with_suffix("").as_posix()
        events[name.replace("/", ".")] = {"sounds": [f"{MOD}:{name}"]}
    write(ASSETS / "sounds.json", events)
