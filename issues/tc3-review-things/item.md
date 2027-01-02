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

# thaumrust_3: review tools, armour, enchantments, the other blocks, world generation

# thaumrust_3: review tools, armour, enchantments, the other blocks, world generation against the Java

Check mode of the parity-critic, for this part of the mod only (all of it is new code): every formula, constant, table, chance, timer and state machine behaves as the decompiled Java (`assets/decompiled/Thaumcraft`, `make java-outline`, `make java-show`), and every hook checks its namespace. Take the behaviour a player meets first and the parts with numbers; skip formatting and style. The spec's corrections and port rules win over the Java where they say so.

Files (under mods/thaumrust_3): src/items, src/arcane_{bore*,door,ear,levitator,pressure_plate}.rs, src/magic_mirror, src/hungry_chest.rs, src/ward*.rs, src/portable_hole.rs, src/tallow_candle.rs, src/magical_*.rs, src/worldgen, hooks/src/glue/{worldgen,items}, the matching hooks/src/glue/blocks

Also settle these open questions of earlier agents by reading the Java (answer each in one line of the notes; a real difference is a follow_up):
- check that sword_of_the_zephyr's enchantment tags exist in 26.4.1
- check that wands cannot be repaired by combining two
- check the TileOwned and WorldTicker citations in the warded stone contracts (copy A)
- check the six shard tints (contract has no tint key)
- confirm RedPower's rubber log is registered as woodRubber
- confirm that the biome's c() in WorldGenHilltopStones#a means snowy
- confirm the heights WorldGenMound passes to LocationIsValidSpawn
- confirm the six enchantments' anvil_cost against the 1.4.7 anvil
- confirm the tower chest's stack count, 4-9 or 4-8
- confirm the wizard tower's five vanilla loot items and the 4 to 9 stack count
- confirm whether the wizard tower is sandstone in desert villages
- decide where extreme hills edge and jungle hills live in current biomes
- decide whether a player can plant cinderpearl on sand
- decide whether an arcane plate's guest list opens a door
- decide whether the Axe of the Stream follows logs of another vanilla wood
- outline: arcane_worktable lacks 'hoppers neither fill nor empty it' (L6)
- outline: blacksmith chests hold only thaumium ingots
- outline: bore stands only on a bore base and drops with its tools when the base goes
- outline: decide whether thaumium swords block on right-click
- outline: shimmerleaf and cinderpearl need light 8 or open sky to stay
- outline: thaumium sword does not hit harder than an iron sword
- spec: a golden hoe gives Tool 1, not 2; vi and uo are shears and hoe
- warded_glass explosion resistance is 999, the warded stones' contract says 599.4
- check the infernal furnace's shell and grate sprites
- settle the burn time of greatwood and silverwood logs (400 / none, or 300 for both)

Every finding: file:line of the port, the Java member and line, what differs, the fix, severity. No code changes.

## Comments

### 2026-12-28T21:42:30Z · @parity-critic

[parity-critic] partial: Compared the elemental tools, thaumium gear, worn gear, the six enchantments, repair by vis, and the arcane bore's dig logic with the Java. One medium difference (Haste gives no air speed) and four low ones. The arcane door and pressure plate were read in the domain crate only. Ear, levitator, mirror, hungry chest, warded blocks, wands and world generation were not reviewed.
READ AND COMPARED, port against Java: src/items/{earthmover,core_pickaxe,growth_hoe,zephyr_sword,connected_logs,vis_repair}.rs; hooks/src/glue/items/{tools,worn}.rs; 6 enchantment files and the enchantable / exclusive_set tags; 13 of the horizon/item files (thaumium sword, axe, hoe, pickaxe, helmet, boots; sword_of_the_zephyr, axe_of_the_stream, hoe_of_growth, goggles, robe, robe boots, traveller boots); src/arcane_bore_dig.rs and hooks/src/glue/blocks/arcane_bore_dig.rs (lines 40-356). Damage, speed, uses, armour points, enchantability, rarity and repair material match in those 13 files.
PARTLY READ: src/arcane_door.rs and src/arcane_pressure_plate.rs against the click, plate and sensing Java only; their glue was not read. src/arcane_bore.rs by function names only.
NOT READ (needs another reviewer): shovels, thaumium chestplate and leggings, pickaxe_of_the_core and robe leggings item files; arcane_bore_base, arcane_bore_screen, glue arcane_bore.rs and the bore renderer; arcane_ear; arcane_levitator; glue of door and plate; magic_mirror; hungry_chest; warding (except shares_people), warded_stone, warded_glass, warded_jar; portable_hole; tallow_candle; magical_*; the wands (charged_wand, excavation, swap_queue, wand_structures, wand_vis and their glue); golem_items; research_items; worn_draw (goggles HUD); all world generation.
Not settled in the bore: I did not find the definition of native_insert_item, so I did not check that hand_out throws the stack when there is no chest beside the base. If it returns None there, the `else continue` in hand_out loses the drop.

OPEN QUESTIONS ANSWERED:
- Thaumium sword against iron: equal. ThaumcraftApi:22 gives damage +2, the port's file adds 5 to the base 1, so 6. That iron is also +2 is from knowledge of vanilla 1.4.7, not a source here.
- Thaumium swords blocking on right-click: the spec already decided no ('Thaumium tools and armour'). Not a finding.
- Axe of the Stream and logs of another vanilla wood: yes, it follows them. ItemElementalAxe#findBlocks (138) compares the block id only. The port does this for vanilla overworld logs.
- Arcane plate's guest list opening a door: in the Java, no. BlockArcaneDoor:274 and 284 compare a bare name with entries that carry a 0 or 1 prefix, so only the plate's owner counts. The port lets guests count; see the follow_up.
- Golden hoe / uo: ItemThaumiumHoe and ItemElementalHoe extend uo, so uo is the hoe. The Tool amount and vi were not checked.
- Six enchantments' anvil_cost: charging, frugal and repair agree with the 1.4.7 table as I remember it; haste, potency and wandfortune do not. See the follow_up.

OPEN QUESTIONS NOT ANSWERED: zephyr's enchantment tags in 26.4.1 (the port adds it to enchantable/melee_weapon and enchantable/durability; I found no vanilla tag data to check the names against); wands repaired by combining; TileOwned and WorldTicker citations; shard tints; RedPower rubber log (Config:2950 reads the ore name woodRubber, but RedPower's own registration was not checked); biome c() in WorldGenHilltopStones; WorldGenMound heights; tower chest stack count; tower loot items; tower sandstone in deserts; extreme hills edge and jungle hills; cinderpearl on sand; arcane_worktable and hoppers; blacksmith chests; bore standing only on a base; shimmerleaf and cinderpearl light; warded_glass resistance 999 against 599.4; infernal furnace sprites; burn time of the logs.

Spec-decided, so not filed on its own: with Traveller boots the original gives Haste 0.007 a level (EventHandler:261-265), the port 0.015, so Haste III walks at 0.200 instead of 0.176. The spec chose one Haste for all boots.

CHECKS: make contract-check MOD=thaumrust_3 passed ('thaumrust_3 matches its contract'). make agent-gate was NOT run: the conductor said not to run cargo while others edit the mod, and I took the gate to run it. No cargo and no game were run, so every finding is from reading.

VERDICT: fail (one medium finding, and most of the part is still unreviewed)

## Resolution

### 2026-12-28T21:43:15Z · @conductor

Part reviewed; the rest in tc3-review-blocks and tc3-review-world.
