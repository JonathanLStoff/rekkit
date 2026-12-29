"""The mod's kinds of damage (`DamageSourceTrain`, `DamageSourceBore`), and the tags that let them through armour
and invulnerability (no Rust). Run: python mods/rustyrails/gen_damage.py
"""

import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
CONTENT = HERE / "content"
DATA = CONTENT / "data" / "rustyrails"
MINECRAFT = CONTENT / "data" / "minecraft"
ASSETS = CONTENT / "assets" / "rustyrails"
MOD = "rustyrails"

# The five death texts of each kind, from the original's en_US.lang (`damage.train.N`, `damage.bore.N`).
DEATHS = {
    "train": [
        "%1$s got hit by a train",
        "%1$s was playing on the tracks",
        "%1$s played chicken with a train; the train won",
        "%1$s caught the wrong train",
        "%1$s bought a one-way ticket to the afterlife",
    ],
    "bore": [
        "%1$s got in the way of progress",
        "%1$s tried to stop the Bore",
        "%1$s was crushed by the Bore",
        "%1$s thought he could do better than John Henry",
        "%1$s got stuck between a rock and a hard place",
    ],
}


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def merge(path, change):
    """Changes a file that several generators add to."""
    data = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}
    change(data)
    write(path, data)


if __name__ == "__main__":
    types = []
    texts = {}
    for kind, lines in DEATHS.items():
        for number, text in enumerate(lines, 1):
            name = f"{kind}_{number}"
            write(DATA / f"damage_type/{name}.json",
                  {"exhaustion": 0.0, "message_id": f"{MOD}.{name}", "scaling": "never"})
            texts[f"death.attack.{MOD}.{name}"] = text
            types.append(f"{MOD}:{name}")
    merge(ASSETS / "lang/en_us.json", lambda lang: lang.update(texts))

    def add_types(tag):
        # Not required: one name the engine cannot find empties the whole vanilla tag, for every other mod too.
        kept = [v for v in tag.get("values", []) if (v["id"] if isinstance(v, dict) else v) not in types]
        tag["values"] = kept + [{"id": name, "required": False} for name in types]

    for tag in ("bypasses_armor", "bypasses_invulnerability"):
        merge(MINECRAFT / f"tags/damage_type/{tag}.json", add_types)
