---
created: 2026-12-30
updated: 2026-12-31
type: task
status: done
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: own names for the game's mob textures in the atlas, break particles for three models

## Description

## Comments

### 2026-12-31T05:44:55Z · @domain-builder-pro

[domain-builder-pro] done: The 29 game textures have names of ours in the block atlas; the five models have a particle texture; make check-mods MOD=openblocks COMPLETE=1 is clean.
Files: mods/openblocks/content/assets/minecraft/atlases/blocks.json, mods/openblocks/content/assets/openblocks/models/item/trophy/*.obj, mods/openblocks/content/assets/openblocks/models/item/trophy/trophies.mtl, mods/openblocks/content/assets/openblocks/models/block/block_placer_{turned,up,down}.json, mods/openblocks/content/assets/openblocks/models/block/blockbreaker_{turned,up,down,active_up,active_down}.json, mods/openblocks/content/assets/openblocks/models/item/{block_placer,blockbreaker,ladder}.json, mods/openblocks/content/assets/openblocks/blockstates/{block_placer,blockbreaker}.json, mods/openblocks/src/decor/trophy_draw.rs, mods/openblocks/src/luggage/render.rs, mods/openblocks/hooks/src/decor/trophy_item_models.rs, mods/openblocks/hooks/src/machines/autoenchantmenttable_draw.rs, planning/mods/openblocks.contract/zz_gate.json
build 2 = data-builds/native-data-492ae6fdcf3c; old build = data-builds/native-data-e0e5dbecf7fb. TEST: clippy without a warning and all unit tests pass in both crates. Played on build 2: gta2 (25 trophies in the world, pieces of placer and breaker), gta3 (table and trophy scenarios with photos), gta4, gta5 (30 of 34: enderman, witch and mooshroom trophy failed once in short waits and passed in gta7; the fourth was a wrong pattern in my trial, corrected, passed in gta7), gta6 (52 of 52), gta8 (the table's three tabs). 25 trophies in slots: gta1 on build 1, same files. Before and after photos looked at side by side: same trophies, book, luggage. Particle side: getIcon(0, metadata), the side that looks down; OpenBlock#func_149691_a turns it with the block: up = bottom texture, down = top, the rest = side. That the game takes side 0 is from memory of 1.7.10 EntityDiggingFX (not on this machine). Item models: ItemBlock takes side 1 at metadata 0 = bottom texture (also from memory). The turned models never were magenta: they inherited the particle. The piece scenarios pass on the old build too; the right texture was judged by eye. The .obj files were renamed by script, the ignored writer test was not run again.

## Resolution

### 2026-12-31T05:44:55Z · @conductor

The 29 game textures have names of ours in the block atlas; the five models have a particle texture; make check-mods MOD=openblocks COMPLETE=1 is clean.
