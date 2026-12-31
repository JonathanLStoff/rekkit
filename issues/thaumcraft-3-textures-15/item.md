---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:it-tex-world
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
blocked_by: ['@thaumcraft-3-textures-14']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: items on ss_world.png and worn armour

Slice the item sprites given as world#<index> out of ss_world.png, and bring over the armour layers thaumium_1/2, robes_1/2, goggles and bootstraveler, as equipment textures. Licence as in the spec. Done: files in place, make check-mods reports none missing. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~90k tokens.
Read first: spec Resources and shards, Nuggets, clusters and food, Thaumium tools and armour, Goggles, robes and Traveller boots
Files: mods/thaumrust_3/asset-map.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/equipment

## Comments

### 2026-12-28T05:46:18Z · @asset-smith

[asset-smith] done: Sliced all 25 item sprites the contract takes from ss_world.png and copied the six worn-armour layers; all recorded in asset-map.json.
Files: mods/thaumrust_3/asset-map.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/item/{alumentum,amber,beef_nugget,chicken_nugget,enchanted_fabric,flux_filter,knowledge_fragment,lead_nugget,magic_tallow,mirrored_glass,native_copper_cluster,native_gold_cluster,native_iron_cluster,native_lead_cluster,native_silver_cluster,native_tin_cluster,nitor,pork_nugget,quicksilver,quicksilver_drop,silver_nugget,thaumium_ingot,tin_nugget,triple_meat_treat,zombie_brain}.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/equipment/humanoid/{thaumium,robes,goggles,bootstraveler}.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/entity/equipment/humanoid_leggings/{thaumium,robes}.png
TEXTURES: 0 block, 25 item, 0 gui, 6 armour layers. SOUNDS: 0. UNMAPPED: none in this ticket. GENERATED: none.
Layer names: thaumium_1 -> humanoid/thaumium, thaumium_2 -> humanoid_leggings/thaumium, robes_1 -> humanoid/robes, robes_2 -> humanoid_leggings/robes, goggles -> humanoid/goggles (128x64 in the original, kept), bootstraveler -> humanoid/bootstraveler.
Checks: contract-check OWNER=asset-smith is clean. check-mods COMPLETE=1 still exits 1 with 48 missing assets, none an item or armour texture: 35 block textures (crucible 6, infernal furnace 25, empty_space 1, arcane pressure plate 3), which look like the open tickets textures-20 and textures-21 (matched by name and title, not read in full); 11 models without a particle texture; 2 creative tab entries.

## Resolution

### 2026-12-28T05:46:19Z · @conductor

Sliced all 25 item sprites the contract takes from ss_world.png and copied the six worn-armour layers; all recorded in asset-map.json.
