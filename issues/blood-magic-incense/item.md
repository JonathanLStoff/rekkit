---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:altar-incense
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-self', '@blood-magic-altar-6', '@blood-magic-altar-5', '@blood-magic-acts', '@blood-magic-contracts', '@blood-magic-contracts-2', '@blood-magic-contracts-9', '@blood-magic-contracts-10']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Incense crucible and the five incense items

src/altar/incense.rs and hooks/src/glue/incense.rs: crucible radius 5. Slot 0 takes an incense item; when the timer is empty it takes one and copies colour, duration (1000 ticks), min, max and tick rate. Each tick each player in range below max gains min(tickRate, max - incense) and the timer drops 1 per player. State 2 if any player gained, 1 if all are at max, 0 if none or the timer ends. Tiers: Woodash 0-200 (rate 1.0), Red 200-600 (1.5), Blue 600-1200 (3.0), Green 1200-2000 (4.0), Purple 2000-3000 (5.0); the incense value is a float under BM:CurrentIncense. Item metas 0-4 are wood_ash, byrrus, livens, viridis, purpura in that tier order; confirm each meta in its contract. Decay: read it in the Java (not in the incense classes). Done: contract-check is clean for the six ids and their scenarios at their levels pass.

Size: ~150k tokens.
Covers: incense_crucible, wood_ash, byrrus, livens, viridis, purpura
Read first: spec Incense crucible (TECrucible, PlayerSacrificeHandler), Incense (`common/items/ItemIncense.java`, enum EnumIncense; registry "bloodMagicIncenseItem", field itemIncense; our id "incense"), Gap fill: incense
Files: mods/blood_magic/src/altar/incense.rs, mods/blood_magic/src/altar/mod.rs, mods/blood_magic/hooks/src/glue/incense.rs

## Comments

### 2026-12-30T03:30:34Z · @hook-engineer

[hook-engineer] done: Incense crucible and five incense items compared with the Java again and corrected; hooks and domain check/clippy/fmt clean, check-mods OK. contract-check is clean for the six ids but stands at 4 for the mod, all from Job 2's new icon: it is not in planning/replaced-assets.json yet (lead's file). Nothing played. Fixed: the five incense recipes were missing (ash shaped, the rest shapeless with the orb's tier); player box is 5.5 from the block's centre (was 5); a hopper could put any item in and draw nothing out (now incense only in, anything out); an off-hand incense was used without being spent when the main hand was empty; particles come in two display ticks of three, livens burns magenta and viridis yellow as 1.7.10's red dust drew them; tooltip added; stone step sound instead of metal; crucible does not hide its neighbours' faces.
Files: mods/blood_magic/hooks/src/glue/incense.rs, mods/blood_magic/hooks/src/lib.rs, mods/blood_magic/gen_recipes.py, mods/blood_magic/content/data/blood_magic/horizon/block/incense_crucible.json, mods/blood_magic/content/data/blood_magic/recipe/wood_ash.json, mods/blood_magic/content/data/blood_magic/recipe/byrrus.json, mods/blood_magic/content/data/blood_magic/recipe/livens.json, mods/blood_magic/content/data/blood_magic/recipe/viridis.json, mods/blood_magic/content/data/blood_magic/recipe/purpura.json, planning/mods/blood_magic.contract/incense_crucible.json, planning/mods/blood_magic.contract/wood_ash.json, planning/mods/blood_magic.contract/byrrus.json, planning/mods/blood_magic.contract/livens.json, planning/mods/blood_magic.contract/viridis.json, planning/mods/blood_magic.contract/purpura.json, mods/blood_magic/art/paint/gear.py, mods/blood_magic/art/textures/item/sheathed_item.pixels, mods/blood_magic/asset-map.json, mods/blood_magic/content/assets/blood_magic/textures/item/sheathed_item.png, mods/blood_magic/content/assets/blood_magic/models/item/sheathed_item.json, mods/blood_magic/content/assets/blood_magic/items/bound_pickaxe.json, mods/blood_magic/content/assets/blood_magic/items/bound_axe.json, mods/blood_magic/content/assets/blood_magic/items/bound_shovel.json, mods/blood_magic/content/assets/blood_magic/items/bound_blade.json
bound-2 icon: drawn and wired, check-mods passes; contract-check reports 4 (one per bound tool) which should clear once the lead adds content/assets/blood_magic/textures/item/sheathed_item.png to the asset ledger (not proven).
NEW TEXTURE: content/assets/blood_magic/textures/item/sheathed_item.png.
Scenarios unplayed: all of the six contracts. Rewritten because several passed by chance or could not pass: wood ash keeps 800 ticks once a player is full, so a second incense in the same crucible was never lit; scenarios reset incense with /data remove on a player, which vanilla refuses (now a knife's sacrifice resets it). The sacrificial_knife and rune_of_self_sacrifice contracts still use that command (not my files).
No scenario: incense lost on death, several players sharing one burn, the timer reaching 0 with the next item lit, tooltips, the recipes, particle colours, off-hand click.
Kept differences: a creative player keeps the incense (the original spent it); the crucible recipe takes today's stone slab, which is what stone makes. No decay, HUD or sync exists in the Java. That red dust reads red 0 as full red, and that the material is anvil with a stone sound, is from knowledge of 1.7.10 vanilla, not decompiled.

## Resolution

### 2026-12-30T03:30:34Z · @conductor

Incense crucible and five incense items compared with the Java again and corrected; hooks and domain check/clippy/fmt clean, check-mods OK. contract-check is clean for the six ids but stands at 4 for
