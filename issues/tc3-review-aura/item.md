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

# thaumrust_3: review aura, nodes, flux, aspects, vis and wands

# thaumrust_3: review aura, nodes, flux, aspects, vis and wands against the Java

Check mode of the parity-critic, for this part of the mod only (all of it is new code): every formula, constant, table, chance, timer and state machine behaves as the decompiled Java (`assets/decompiled/Thaumcraft`, `make java-outline`, `make java-show`), and every hook checks its namespace. Take the behaviour a player meets first and the parts with numbers; skip formatting and style. The spec's corrections and port rules win over the Java where they say so.

Files (under mods/thaumrust_3): src/aura, src/aspects, src/flux_goo.rs, src/crystal_*.rs, src/config.rs, hooks/src/glue/{aura*,flux_events,aspect_table,derived_aspects,config,net}.rs, hooks/src/glue/items/{casting_wand,attack_wands,world_wands,use_items}.rs

Also settle these open questions of earlier agents by reading the Java (answer each in one line of the notes; a real difference is a follow_up):
- Equal Trade: decide how a remembered block with a rotated state is paid for
- check which sprite the original's falling flux goo uses (#14 or #15)
- confirm what the major Weather event does to the sky in 1.4.7
- contract of warded_jar and brain_in_a_jar should say light 9
- fleet-task: put the contract format and the mod's test commands in the brief of  contract tickets
- no enchantment data found for Frugal, Charging, Potency and Wand Fortune
- check the arcane ear's instrument table against the game's block-behaviours.json

Every finding: file:line of the port, the Java member and line, what differs, the fix, severity. No code changes.

## Comments

### 2026-12-28T21:19:37Z · @parity-critic

[parity-critic] partial: Aura engine, flux, flux events, the aspect list, the vanilla/own aspect tables, gear bonuses and the Fire, Lightning, Frost, Excavation and Equal Trade wands were read against the Java. 2 differences found. The token budget ended the run before the rest: derived aspects, mod-metal aspects, crystals, flux goo, config, network, node drawing, casting wand, use items, portable hole, and 5 of the 7 open questions.
READ AGAINST THE JAVA, no difference except the follow_ups: src/aura/{node,exchange,flux}.rs; hooks/src/glue/{aura,aura_sync,flux_events}.rs; src/aspects/{aspect,list,bonus}.rs; content item_aspects/{vanilla_plain,vanilla_complex,own}.json against Config#initTags; src/items/charged_wand.rs; hooks/src/glue/items/attack_wands.rs; src/items/swap_queue.rs; src/items/excavation.rs up to line 157; hooks/src/glue/items/world_wands.rs up to line 559. Read by eye, nothing was run. Test modules were not read.

NOT REVIEWED, for the next agent: src/aspects/derive.rs and hooks/src/glue/derived_aspects.rs against ThaumcraftCraftingManager:600-1028; src/aspects/table.rs from line 60 and hooks/src/glue/aspect_table.rs; src/aspects/objects_mods.rs against Config:2822-3086; src/flux_goo.rs against BlockFluxGoo; src/crystal_{capacitor,cluster,core}.rs against TileCrystalCapacitor, TileCrystal, TileCrystalCore; src/config.rs and hooks/src/glue/config.rs; hooks/src/glue/{net,net_effects,aura_render}.rs; hooks/src/glue/items/{casting_wand,use_items}.rs; world_wands.rs from line 560 (rest of the aim, portable hole); excavation.rs from line 158; shoot_frost_shard and its potency; the namespace check of every hook in these files (only the part registration by item key was seen).

OPEN QUESTIONS
1. Equal Trade, rotated state: PARTLY SETTLED. WorldTicker:115 looks for new ItemStack(target id, 1, target damage) in the inventory, so the original wants an item with the block's own damage; a rotated log's damage is on no item a player normally has, so such a swap would never be paid. That last step assumes Utils#isPlayerCarrying compares the damage: it was not read. The port (world_wands.rs:330 payment, swap_queue.rs:76) pays with one plain item of the block. Read Utils#isPlayerCarrying, then keep the port's rule as a deliberate change or refuse it.
2. Falling flux goo sprite #14 or #15: NOT SETTLED (EntityFallingFluxGooRenderer:12-50 not read).
3. Major Weather event: SETTLED as far as the mod's Java goes, see follow_up 1. The step inside vanilla 1.4.7 is from memory: no decompiled vanilla was looked at.
4. warded_jar and brain_in_a_jar light 9: NOT SETTLED.
5. Contract format and test commands in the brief: tooling, not a Java question; NOT LOOKED AT.
6. Enchantment data of Frugal, Charging, Potency, Wand Fortune: NOT SETTLED. From the Java for whoever does it: Frugal has 3 levels, does not go with Charging, goes on every ItemWandBasic and on class sz but not on the Rod of the Nine Hells (EnchantmentFrugal:22-40).
7. Arcane ear instrument table: NOT SETTLED.

SMALLER REMARKS, no follow_up: Growth, flux_events.rs:151 and 347: Utils:740-748 takes the first block from y 10 up with air above it, which can be a cave floor, so the original's event often fails; the spec says surface, so the port follows the spec. Aura saving, aura.rs:367 keep: all nodes of the level are encoded to JSON in every tick in which one changed; cost not measured, worth a look on a large world.

CHECKS: make contract-check and make agent-gate were NOT run: the budget ended first, and the task said not to run cargo while others edit.

VERDICT: fail

### 2026-12-28T21:19:37Z · @parity-critic

[parity-critic] partial: Aura engine, flux, flux events, the aspect list, the vanilla/own aspect tables, gear bonuses and the Fire, Lightning, Frost, Excavation and Equal Trade wands were read against the Java. 2 differences found. The token budget ended the run before the rest: derived aspects, mod-metal aspects, crystals, flux goo, config, network, node drawing, casting wand, use items, portable hole, and 5 of the 7 open questions.
READ AGAINST THE JAVA, no difference except the follow_ups: src/aura/{node,exchange,flux}.rs; hooks/src/glue/{aura,aura_sync,flux_events}.rs; src/aspects/{aspect,list,bonus}.rs; content item_aspects/{vanilla_plain,vanilla_complex,own}.json against Config#initTags; src/items/charged_wand.rs; hooks/src/glue/items/attack_wands.rs; src/items/swap_queue.rs; src/items/excavation.rs up to line 157; hooks/src/glue/items/world_wands.rs up to line 559. Read by eye, nothing was run. Test modules were not read.

NOT REVIEWED, for the next agent: src/aspects/derive.rs and hooks/src/glue/derived_aspects.rs against ThaumcraftCraftingManager:600-1028; src/aspects/table.rs from line 60 and hooks/src/glue/aspect_table.rs; src/aspects/objects_mods.rs against Config:2822-3086; src/flux_goo.rs against BlockFluxGoo; src/crystal_{capacitor,cluster,core}.rs against TileCrystalCapacitor, TileCrystal, TileCrystalCore; src/config.rs and hooks/src/glue/config.rs; hooks/src/glue/{net,net_effects,aura_render}.rs; hooks/src/glue/items/{casting_wand,use_items}.rs; world_wands.rs from line 560 (rest of the aim, portable hole); excavation.rs from line 158; shoot_frost_shard and its potency; the namespace check of every hook in these files (only the part registration by item key was seen).

OPEN QUESTIONS
1. Equal Trade, rotated state: PARTLY SETTLED. WorldTicker:115 looks for new ItemStack(target id, 1, target damage) in the inventory, so the original wants an item with the block's own damage; a rotated log's damage is on no item a player normally has, so such a swap would never be paid. That last step assumes Utils#isPlayerCarrying compares the damage: it was not read. The port (world_wands.rs:330 payment, swap_queue.rs:76) pays with one plain item of the block. Read Utils#isPlayerCarrying, then keep the port's rule as a deliberate change or refuse it.
2. Falling flux goo sprite #14 or #15: NOT SETTLED (EntityFallingFluxGooRenderer:12-50 not read).
3. Major Weather event: SETTLED as far as the mod's Java goes, see follow_up 1. The step inside vanilla 1.4.7 is from memory: no decompiled vanilla was looked at.
4. warded_jar and brain_in_a_jar light 9: NOT SETTLED.
5. Contract format and test commands in the brief: tooling, not a Java question; NOT LOOKED AT.
6. Enchantment data of Frugal, Charging, Potency, Wand Fortune: NOT SETTLED. From the Java for whoever does it: Frugal has 3 levels, does not go with Charging, goes on every ItemWandBasic and on class sz but not on the Rod of the Nine Hells (EnchantmentFrugal:22-40).
7. Arcane ear instrument table: NOT SETTLED.

SMALLER REMARKS, no follow_up: Growth, flux_events.rs:151 and 347: Utils:740-748 takes the first block from y 10 up with air above it, which can be a cave floor, so the original's event often fails; the spec says surface, so the port follows the spec. Aura saving, aura.rs:367 keep: all nodes of the level are encoded to JSON in every tick in which one changed; cost not measured, worth a look on a large world.

CHECKS: make contract-check and make agent-gate were NOT run: the budget ended first, and the task said not to run cargo while others edit.

VERDICT: fail

## Resolution

### 2026-12-28T21:23:54Z · @conductor

Part reviewed; the rest in tc3-review-book / tc3-review-wands.
