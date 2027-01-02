---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:parity-critic
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: review the casting wand, portable hole, aspects of recipes, flux goo, crystals and network

# thaumrust_3: review the casting wand, portable hole, aspects of recipes, flux goo, crystals and network against the Java

Check mode of the parity-critic, for this part of the mod only (all new code): every formula, constant, table, chance, timer and state machine behaves as the decompiled Java (`assets/decompiled/Thaumcraft`, `make java-outline`, `make java-show`). Behaviour a player meets first and the parts with numbers; skip formatting and style. The spec's corrections and port rules win over the Java where they say so. Keep your context under 150k tokens: read a method or a range of lines at a time and write each finding to the progress file when you make it.

Files (under mods/thaumrust_3): src/aspects/{derive,table,objects_mods}.rs, src/flux_goo.rs, src/crystal_*.rs, src/config.rs, hooks/src/glue/{derived_aspects,aspect_table,config,net,net_effects,aura_render}.rs, hooks/src/glue/items/{casting_wand,use_items,attack_wands}.rs (shoot_frost_shard), the portable hole in world_wands.rs, src/portable_hole.rs.\n\nAlso settle: the sprite of the falling flux goo (#14 or #15); light 9 on the jars; the arcane ear's instrument table; does every hook check its namespace.

Every finding: file:line of the port, the Java member and line, what differs, the fix, severity. No code changes.

## Comments

### 2026-12-28T21:31:04Z · @parity-critic

[parity-critic] partial: Casting wands, portable hole, flux goo, crystals, config, network and the recipe derivation were compared with the Java by reading: 3 findings (1 medium, 2 low). The context limit was reached before the aspect tables, use_items, the frost shard, aura_render and three of the four questions to settle; the notes have the exact list.
READ AND COMPARED (by reading only, nothing was run): hooks/src/glue/items/casting_wand.rs, src/items/wand_vis.rs, src/items/wand_structures.rs, src/portable_hole.rs, hooks/src/glue/blocks/portable_hole.rs, the portable hole part of items/world_wands.rs, src/flux_goo.rs, hooks/src/glue/blocks/flux_goo.rs, hooks/src/glue/entities/falling_goo.rs, src/crystal_{cluster,capacitor,core}.rs with their glue, the crystal core and capacitor loot tables, src/config.rs, glue/config.rs, glue/net.rs, glue/net_effects.rs, src/aspects/derive.rs (against ThaumcraftCraftingManager:600-1028).

LEFT, not reviewed: src/aspects/table.rs, src/aspects/objects_mods.rs, src/aspects/bonus.rs (not in the ticket's file list, but it holds getBonusTags and the potion and jar aspects, ThaumcraftCraftingManager:386-596), glue/derived_aspects.rs, glue/aspect_table.rs, glue/aura_render.rs, items/use_items.rs, items/attack_wands.rs (shoot_frost_shard, against ItemWandFrost and EntityFrostShard).

TO SETTLE: (1) falling flux goo sprite: settled, #14 (EntityFallingFluxGooRenderer:17), see the follow_up. (2) Light 9 on the jars: NOT looked at. (3) The arcane ear's instrument table: NOT looked at. (4) Does every hook check its namespace: NOT settled; falling_goo.rs checks its own entity id in tick and impact, and the parts I read are registered on this mod's own ids, but the mod's global hooks were not swept.

SMALLER THINGS NOT CHECKED inside the parts I read: whether the tag portable_hole_blacklist covers every block that the original's blockInfusionWorkbench (unbuilt arcane stone, metadata 0) and blockWooden became in the port; the empty space block's light (BlockHole sets 0.7F) and the crystals' light (BlockCrystal sets 0.4F) against the port's block data; TileAlembic#spillRemnants against what casting_wand.rs does when sneaking; what ThaumcraftApi#registerObjectTag and #exists do with a null list, which derive.rs's comment on what is remembered depends on.

CHECKS NOT RUN: make contract-check MOD=thaumrust_3 and make agent-gate MOD=thaumrust_3. The context limit came first; also, I was told not to run cargo while others edit, and I did not check whether agent-gate runs it.

Line numbers of the port are missing from the follow_ups because I read the files without numbering; the function or constant is named instead.

VERDICT: fail (findings open, and the review is incomplete)

## Resolution

### 2026-12-28T21:32:35Z · @conductor

Part reviewed; the rest in tc3-review-aspects.
