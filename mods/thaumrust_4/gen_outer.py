import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
BIOME = ROOT / "content/data/thaumrust_4/worldgen/biome/eldritch_lands.json"

DATA = {
    "attributes": {
        "minecraft:gameplay/creature_world_gen_spawn_probability": 0.0,
        "minecraft:gameplay/natural_mob_spawns": {"argument": {"spawn_costs": {}, "spawns_by_category": {}}},
        "minecraft:visual/sky_color": 1577496,
    },
    "carvers": [],
    "downfall": 0.0,
    "effects": {"sky_color": "#181218", "water_color": "#3f76e4", "fog_color": "#0c0a0c"},
    "features": [[], [], [], [], [], [], [], [], [], [], []],
    "has_precipitation": False,
    "temperature": 0.5,
}


def main():
    BIOME.parent.mkdir(parents=True, exist_ok=True)
    BIOME.write_text(json.dumps(DATA, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(f"wrote {BIOME}")


if __name__ == "__main__":
    main()
