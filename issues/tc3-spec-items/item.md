---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:1
- mod:thaumrust_3
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: spec part items

## Description

Part mode for target/fleet/parts/thaumrust_3/items.txt: outline planning/mods/thaumrust_3.parts/items.md, attributes planning/mods/thaumrust_3.parts/items.features.json, tickets planning/mods/thaumrust_3.tickets/items.json. Scope: Thaumcraft 3 for 1.4.7 only (assets/decompiled/Thaumcraft).

## Comments

### 2026-12-27T22:50:24Z · @spec-writer

[spec-writer] partial: Items part outlined (92 of 92 items) with 101 tickets; 3 of its own check errors remain because the context budget ran out before the fix ran.
Files: planning/mods/thaumrust_3.parts/items.md, planning/mods/thaumrust_3.parts/items.features.json, planning/mods/thaumrust_3.tickets/items.json
STATUS: partial
SPEC: planning/mods/thaumrust_3.parts/items.md
TICKETS: 101 tickets, 13213k tokens of effort_k in total, none over 200k or over the file and reading limits.
LEFT TO DO: (1) add two step 2 test-smith tickets, it-contract-systems-a (planning/mods/thaumrust_3.contract/wands.json, gear.json) and it-contract-systems-b (the same names in contract_b/), covers wands and gear, and put both keys in after of it-wand-vis, it-wand-build and it-gear-repair. The only check run gave exactly these three errors for items.json. (2) Run make fleet-tickets MOD=thaumrust_3 CHECK=1 again. (3) Confirm the Config line ranges in the it-recipes-* tickets: they come from the lines naming each item, the edges were not read, and Config:1120-1283 in particular was not opened. (4) Confirm that every java member named in the tickets resolves with java-show; not run. BlockCustomOreItem#colors is the least certain.
COUNTS (registered / outlined): items with a port id 92 / 92 (tin, silver and lead nuggets marked as other mods' items; nitor and the arcane door item are be2's). Item classes in the part list 47 (all but ItemInterface, ItemApi, ItemJarFilledRenderer): 46 used, ItemRunicArmor not constructed anywhere, left out. Recipes: not counted against the registry, 8 tickets by line range. Key bindings, packets, commands: not in this part.
FINDINGS: Rod of the Nine Hells: only Config:207 and 641 name it, so creative tab only, no recipe, loot, research or wand action. Flying Carpet: the class has no use method, new EntityFlyingCarpet occurs nowhere, no recipe, and its constructor sets no creative tab: the original gives no way to get or place it without commands. it-carpet-item keeps that; ent-carpet offers place_carpet, which nothing in the original would call. createHole is stopped by a block entity, the blacklist, bedrock, another hole, air or an unknown id, a block that does not block movement, and hardness -1; the charge for the whole counted distance is spent anyway. The obfuscated method b(world,x,y,z) was read as getBlocksMovement from its 1.4.7 name, not confirmed. The ll.l effect of the Triple Meat Treat was read as Regeneration the same way.
Wand of Fire: a pull let go early costs no wear in the original, because the counter is zeroed before it is charged; the tickets keep it.
READ FROM OTHER PARTS' FILES: tickets here already cover WandManager (vis, discount, crucible, Thaumonomicon, alembic refill), WorldTicker swaps, EventHandler repair and boots, BehaviorDispenseAlumetum and RenderEventHandler#blockHighlight with drawTagOnJar, so the other parts must not ticket them again. Not covered here: HandheldItemRenderer (the Thaumometer needle, which is that item's only function, and notes in the hand), GUITicker HUDs, enchantment definitions, EventHandler#playerInteract, recipe types.
DEPENDS ON PARTS WITH UNKNOWN KEYS: aura, aspect and research systems, recipe types arcane/infusion/crucible, enchantments, forming the infernal furnace and crystal core, growing greatwood and silverwood, HUD.
HOOKS: use_item_on, use_item, destroy_block, tooltip, inventory_tick, hurt_enemy, interact_entity, level_tick, player_tick, block_in_tag, item_in_tag; WorldDrawContext lines or quads for bolts and beams.
CORE: rekkit_core inventory, side, util; nothing new.
OPEN: 2

## Resolution

### 2026-12-27T23:06:27Z · @conductor

The four leftovers were done by the linking pass and other3's second run: contract pairs, check clean, Config ranges and Java members confirmed.
