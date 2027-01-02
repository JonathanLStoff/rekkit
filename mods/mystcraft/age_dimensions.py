import json
from pathlib import Path

AGES = 64
GATES = {
    "minecraft:villages": "village_gate",
    "minecraft:mineshafts": "mineshaft_gate",
    "minecraft:nether_complexes": "sealed",
    "mystcraft:nether_forts": "nether_gate",
    **{
        name: "sealed"
        for name in (
            "desert_pyramids", "jungle_temples", "igloos", "swamp_huts",
            "ocean_monuments", "shipwrecks", "trial_chambers", "ancient_cities",
            "woodland_mansions", "pillager_outposts", "ocean_ruins",
            "buried_treasures", "ruined_portals", "end_cities", "nether_fossils",
            "abandoned_camp", "trail_ruins",
        )
        for name in [f"minecraft:{name}"]
    },
}

out = Path(__file__).resolve().parent / "content" / "data" / "mystcraft" / "dimension"
out.mkdir(parents=True, exist_ok=True)
for slot in range(AGES):
    stem = {
        "type": f"mystcraft:age_{slot}",
        "generator": {
            "type": "mystcraft:age",
            "settings": "mystcraft:age",
            "biome_source": {"type": "minecraft:fixed", "biome": "mystcraft:age"},
            "horizon:structure_candidates": GATES,
        },
    }
    (out / f"age_{slot}.json").write_text(json.dumps(stem, indent=2) + "\n", encoding="utf-8")
print(f"wrote {AGES} stems to {out}")
