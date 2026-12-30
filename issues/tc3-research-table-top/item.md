---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3
labels:
- step:5
- mod:thaumrust_3
- role:asset-smith
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Research table: parchment and ink bottle on top

The research table lacks the parchment and the ink bottle that lie on it (TileResearchTableRenderer:36-62, `make java-show DIR=assets/decompiled/Thaumcraft MEMBER=TileResearchTableRenderer#<method>`). Files, also the model: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/research_parchment.png and research_ink_bottle.png, their entries in asset-map.json, and models/block/research_table_top.json.
1. Textures from assets/direwolf20/mods/Thaumcraft.zip: thaumcraft/resources/parchment.png whole; sprite 159 of ss_core.png.
2. In the model: the parchment a flat quad at 0.6 scale turned 15 degrees; the ink bottle at 0.5 scale, turned 15 degrees. Check in the engine's model reader that a turn of 15 degrees is accepted; if not, use the nearest allowed and say so. Leave the inkwell box as it is (it follows the Java).
Done: both are in the model, `make check-mods MOD=thaumrust_3 COMPLETE=1` lists nothing for the research table, contract-check lists nothing for it.

## Comments

### 2026-12-28T14:51:06Z · @asset-smith

[asset-smith] done: The parchment and sprite 159 of ss_core.png (a quill standing in the inkwell, not a bottle) are in the research table's top model, placed as TileResearchTableRenderer places them. Not looked at in game.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/block/research_parchment.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/research_ink_bottle.png, mods/thaumrust_3/content/assets/thaumrust_3/models/block/research_table_top.json, mods/thaumrust_3/asset-map.json
STATUS: done
TEXTURES: 2 block, 0 item, 0 gui
SOUNDS: 0
UNMAPPED: none for this ticket
GENERATED: none (both are original pixels)
The engine's model reader (horizon-assets model.rs, ElementRotation::decode) takes any float angle, so both turns are exactly 15 degrees (parchment -15, quill +15 about y). Positions are worked out from the Java's transforms: parchment 9.6 px square at y 16.16, reaching over the other half as in the original; quill 8 px square, 0.2 px thick, base at y 17.6. The quill's edge faces are drawn only along the sprite's outline (the original draws all 64 edge strips and lets alpha cut them). The inkwell box is unchanged. contract-check and check-mods COMPLETE=1 list nothing for the research table; both still exit 1 on other blocks (follow_ups). Not verified: how it looks in game, including the blending of the parchment's 2184 partly transparent pixels.

## Resolution

### 2026-12-28T14:51:06Z · @conductor

The parchment and sprite 159 of ss_core.png (a quill standing in the inkwell, not a bottle) are in the research table's top model, placed as TileResearchTableRenderer places them. Not looked at in gam
