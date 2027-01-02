# Twilight Forust (1.4.7) part B3: recipes, treasure, transform powder, portal ignition, open points

Replaces part B2; corrects parts B, C and C2.

Conventions. Plain names only: vanilla items, blocks and effects are named by what they are (the letter lookup comes from the vanilla name table, class prefix decides item versus block). Enchantments are not named because their identity was not confirmed; they are written "enchant (unverified identity), level N". Every row marked "unverified" is a guess the port must confirm. Ore dictionary names are given where the Java registers one.

## 1. Recipes (TFRecipes, 63 registrations)

Count by kind: 37 shaped, 19 shapeless, 4 smelting, 3 map-cloning (special); 37 + 19 + 4 + 3 = 63. Shaped rows whose result is enchanted list the enchantment as "enchant, level N".

Ore dictionary registrations made in the same class (not recipes): woodLog (TF log, magic log), treeSapling (TF sapling), treeLeaves (TF leaves, magic leaves), plankWood (tower wood).

### Shaped

| # | id | Grid | Result x count | Ingredients | Sense check |
|---|---|---|---|---|---|
| 1 | planks_from_log_0 | one cell | Oak planks x4 | TF log meta 0 | ok |
| 2 | planks_from_log_1 | one cell | Planks meta 1 x4 | TF log meta 1 | ok |
| 3 | planks_from_log_2 | one cell | Planks meta 2 x4 | TF log meta 2 | ok |
| 4 | planks_from_log_3 | one cell | Planks meta 1 x4 | TF log meta 3 | unverified: log meta 3 gives the meta 1 planks, the same result as row 2; probably a copy error (expected meta 3 planks) |
| 6 | naga_scale_tunic | ring top "# #", "###", "###" | Naga Scale Tunic x1 | Naga Scale | ok (chest shape); enchant, level 3 |
| 7 | naga_scale_leggings | "###", "# #", "# #" | Naga Scale Leggings x1 | Naga Scale | ok (legs shape); enchant, level 3 |
| 19 | empty_magic_map | 3x3 ring of paper around centre | Empty Magic Map x1 | 8 Paper, Magic Map Focus centre | ok |
| 20 | empty_maze_map | same as 19 | Empty Maze Map x1 | 8 Paper, Maze Map Focus centre | ok |
| 22 | arrow_x4 | "X" / "#" / "Y" | Arrow x4 | Flint top, Stick middle, Raven's Feather bottom | ok (vanilla arrow shape with the raven feather) |
| 24 | torch_x5 | "B" / "S" | Torch x5 | Torchberries top, Stick bottom | ok |
| 27 | ironwood_helm | "###", "# #" | Ironwood Helm | 5 Ironwood Ingot | ok; enchant, level 1 |
| 28 | ironwood_plate | "# #", "###", "###" | Ironwood Plate | 6 Ironwood Ingot | ok; enchant, level 1 |
| 29 | ironwood_legs | "###", "# #", "# #" | Ironwood Legs | 7 Ironwood Ingot | ok; enchant, level 1 |
| 30 | ironwood_boots | "# #", "# #" | Ironwood Boots | 4 Ironwood Ingot | ok; enchant, level 1 |
| 31 | ironwood_sword | "#", "#", " X" | Ironwood Sword | 2 Ironwood Ingot, 1 Stick | ok; enchant, level 1 |
| 32 | ironwood_shovel | "#", "X", "X" | Ironwood Shovel | 1 Ironwood Ingot, 2 Stick | ok; enchant, level 1 |
| 33 | ironwood_pick | "###", " X ", " X " | Ironwood Pick | 3 Ironwood Ingot, 2 Stick | ok; enchant, level 1 |
| 34 | ironwood_axe | "##", "#X", " X" | Ironwood Axe | 3 Ironwood Ingot, 2 Stick | ok; enchant, level 1 |
| 35 | ironwood_hoe | "##", " X", " X" | Ironwood Hoe | 3 Ironwood Ingot, 2 Stick | ok; no enchant |
| 36 | uncrafting_table | "###", "#X#", "###" | Uncrafting Table x1 | 8 Crafting Table around Maze Map Focus | ok |
| 39 | fiery_helm | "###", "# #" | Fiery Helm | 5 Fiery Ingot | ok; enchant (fire reaction), level 2 |
| 40 | fiery_plate | "# #", "###", "###" | Fiery Plate | 6 Fiery Ingot | ok; enchant (fire reaction), level 2 |
| 41 | fiery_legs | "###", "# #", "# #" | Fiery Legs | 7 Fiery Ingot | ok; enchant (fire reaction), level 2 |
| 42 | fiery_boots | "# #", "# #" | Fiery Boots | 4 Fiery Ingot | ok; enchant (fire reaction), level 2 |
| 43 | fiery_sword | "#", "#", " X" | Fiery Sword | 2 Fiery Ingot, 1 Blaze Rod | ok; enchant, level 2 |
| 44 | fiery_pick | "###", " X ", " X " | Fiery Pick | 3 Fiery Ingot, 2 Blaze Rod | ok; no enchant (the other fiery tools have one: noted, not an error) |
| 45 | steeleaf_helm | "###", "# #" | Steeleaf Helm | 5 Steeleaf | ok; enchant, level 2 |
| 46 | steeleaf_plate | "# #", "###", "###" | Steeleaf Plate | 6 Steeleaf | ok; enchant, level 2 |
| 47 | steeleaf_legs | "###", "# #", "# #" | Steeleaf Legs | 7 Steeleaf | ok; enchant, level 2 |
| 48 | steeleaf_boots | "# #", "# #" | Steeleaf Boots | 4 Steeleaf | ok; enchant, level 2 |
| 49 | steeleaf_sword | "#", "#", " X" | Steeleaf Sword | 2 Steeleaf, 1 Stick | ok; enchant, level 2 |
| 50 | steeleaf_shovel | "#", "X", "X" | Steeleaf Shovel | 1 Steeleaf, 2 Stick | ok; enchant, level 2 |
| 51 | steeleaf_pick | "###", " X ", " X " | Steeleaf Pick | 3 Steeleaf, 2 Stick | ok; enchant, level 2 |
| 52 | steeleaf_axe | "##", "#X", " X" | Steeleaf Axe | 3 Steeleaf, 2 Stick | ok; enchant, level 2 |
| 53 | steeleaf_hoe | "##", " X", " X" | Steeleaf Hoe | 3 Steeleaf, 2 Stick | ok; no enchant |
| 56 | empty_magic_map_again | same as 19 | Empty Magic Map x1 | same | duplicate of 19; harmless, drop it in the port |
| 63 | tower_wood_x4 | 2x2 block | Tower Wood meta 0 x4 | 4 TF log meta 3 | ok (also ore dictionary plankWood) |

Armour and tools built from the Steeleaf and Ironwood rows use the grid letters of the Java; the sticks are the vanilla stick.

### Shapeless

| # | id | Inputs | Result | Sense check |
|---|---|---|---|---|
| 8 | firefly_jar | TF Firefly block + Glass Bottle | Firefly Jar meta 0 x1 | ok |
| 9 | scepter_twilight_recharge | Scepter of Twilight (any charge) + Ender Pearl | fresh Scepter of Twilight (full charges) | ok: the spent scepter is consumed, a fresh one comes out |
| 10 | scepter_life_draining_recharge | Scepter of Life Draining (any charge) + Fermented Spider Eye | fresh Scepter of Life Draining | ok |
| 11 to 17 | zombie_scepter_recharge_a to _g | Zombie Scepter (any charge) + Rotten Flesh + Potion (meta 16281, 16313, 16345, 16377, 8201, 8265, 8233 respectively, one row each) | fresh Zombie Scepter | unverified: the potion kinds are not confirmed; all seven give the same result; the port can keep one row per variant or one row with the set |
| 18 | magic_map_focus | Raven's Feather + Torchberries + Glowstone Dust | Magic Map Focus x1 | ok |
| 21 | empty_ore_map | Maze Map (any damage) + Gold Block + Diamond Block + Iron Block | Empty Maze/Ore Map x1 | ok |
| 23 | stick_from_plant | TF Plant meta 14 | Stick x1 | unverified: one stick from one plant block; the plant meta 14 identity is not confirmed |
| 25 | ironwood_raw | Liveroot + Iron Ingot + Gold Nugget | Raw Ironwood Materials x1 | ok (iron and gold make the ironwood) |
| 34 | fiery_ingot | Fiery Blood + Iron Ingot | Fiery Ingot x1 | ok |
| 55 | moonworm_queen_refill | Moonworm Queen (any damage) + 3 Torchberries | Moonworm Queen x1 | ok (refill) |
| 57 | charm_of_keeping_2 | 4 Charm of Keeping I | Charm of Keeping II x1 | ok: four are consumed |
| 58 | charm_of_keeping_3 | 4 Charm of Keeping II | Charm of Keeping III x1 | ok |
| 59 | charm_of_life_2 | 4 Charm of Life I | Charm of Life II x1 | ok |

Count of shapeless: 19 (rows 8 to 11-17, 18, 21, 23, 25, 34, 55, 57-59).

### Smelting

| # | id | Input | Output | XP | Sense check |
|---|---|---|---|---|---|
| 5 | charcoal_from_log | any TF log | Charcoal x1 (coal meta 1) | 0.1 | ok |
| 26 | ironwood_ingot_from_raw | Raw Ironwood Materials | Ironwood Ingot x2 | 1.0 | ok |
| 37 | venison_steak_from_raw | Raw Venison | Venison Steak x1 | 0.3 | ok |
| 54 | meef_steak_from_raw | Raw Meef | Meef Steak x1 | 0.3 | ok |

### Special (map cloning, 3 rows)

| # | id | Effect | Sense check |
|---|---|---|---|
| 60 | clone_magic_map | Magic Map + Empty Magic Map gives a copy map | ok |
| 61 | clone_maze_map | Maze Map + Empty Maze Map gives a copy map | ok |
| 62 | clone_ore_map | Ore Map + Empty Ore Map gives a copy map | ok |

### Missing from the recipes

Ore Magnet, Crumble Horn, Peacock Fan, Zombie Scepter itself, Charm of Life I, Charm of Keeping I, Transform Powder, Naga Scale and the Ironwood ingot have no craft row in this class (they come from treasure or from the mobs). Charm of Life I and Charm of Keeping I come from treasure and from mob drops (part C). Not an error in the Java; the port should not invent rows.

## 2. Treasure (TFTreasure, TFTreasureTable, TFTreasureItem)

### Mechanics (all tables)

- A chest gets 4 rolls on the common list, 2 on the uncommon list and 1 on the rare list. Each roll places one stack in a random empty slot; an empty slot is searched 100 times, then the roll is lost.
- Common roll: if the useless list is not empty, 1 in 4 rolls take from the useless list instead, otherwise from the common list.
- Rare roll: if the ultrarare list is not empty, 1 in 4 rolls take from the ultrarare list instead, otherwise from the rare list.
- Uncommon roll: uncommon list only.
- Every entry has weight 10 (the constructors default to 10 and no call sets another weight), so each entry in a list is equally likely.
- Stack size is uniform from 1 to the listed count.
- A "random enchantment" entry gets a random enchantment at the given level. A fixed enchanted entry gets the listed enchantments (identity unverified, see section 6).
- The useless list is the same for every table unless cleared: rose x4, dandelion x4, feather x3, wheat seeds x2, flint x2, cactus x2, sugar cane x4, sand x4, flower pot x1, black dye x1 (dye meta 0). The useless list is cleared for tables 5, 10, 12 and 13.

### Tables (ids as in the Java: number, then the name the port uses)

Format: list = entries with count; the entry is "name xN". "ench" = enchanted with the listed level(s); "rand-ench N" = random enchant at level N.

**1 hill_1** (small hollow hill)
- common: iron ingot x4, wheat x4, string x4, bucket x1
- uncommon: bread x1, Ore Magnet x1, gunpowder x4, arrow x12, torch x12
- rare: gold ingot x3, iron pickaxe x1, Liveroot x3
- ultrarare: Transform Powder x12, diamond x1, Steeleaf Ingot x3

**2 hill_2** (medium hollow hill)
- common: iron ingot x4, carrot x4, ladder x6, bucket x1
- uncommon: baked potato x2, Ore Magnet x1, Ironwood Ingot x4, arrow x12, torch x12
- rare: Naga Scale x1, Uncrafting Table x1, Transform Powder x12
- ultrarare: Peacock Fan x1, emerald x6, diamond x1, Charm of Life I x1

**3 hill_3** (large hollow hill)
- common: gold nugget x9, potato x4, raw fish x4, Torchberries x5
- uncommon: pumpkin pie x1, Ore Magnet x1, gunpowder x4, arrow x12, torch x12, Steeleaf Ingot x4
- rare: Naga Scale x1, ench (level 1 and level 1, two enchantments) on Ironwood Pick, Transform Powder x12
- ultrarare: Moonworm Queen x1, TF sapling meta 4 x1, diamond x2, Charm of Life I x1, Charm of Keeping I x1

**4 hedge_maze**
- common: planks x4, brown mushroom x4, red mushroom x4, wheat x4, string x4, stick x6
- uncommon: melon slice x4, melon seeds x4, pumpkin seeds x4, arrow x12, TF Firefly x4
- rare: cobweb x3, shears x1, saddle x1, bow x1, apple x2
- ultrarare: diamond hoe x1, diamond x1, mushroom stew x1, golden apple x1

**5 labyrinth_room** (useless list cleared)
- common: iron ingot x4, Maze Wafer x12, gunpowder x4, Ironwood Ingot x4, TF Firefly x5, milk bucket x1
- uncommon: Steeleaf Ingot x6, Steeleaf Legs x1, Steeleaf Plate x1, Steeleaf Helm x1, Steeleaf Boots x1, Steeleaf Pick x1, Ironwood Plate x1, Ironwood Sword x1, Charm of Keeping I x1
- rare: Maze Map Focus x1, TNT x3, potion meta 16373 x1 (kind unverified)
- ultrarare: none

**6 labyrinth_deadend**
- common: stick x12, coal x12, arrow x12, Maze Wafer x9, paper x12, leather x4, mushroom stew x1
- uncommon: milk bucket x1, paper x5, iron ingot x6, Ironwood Ingot x8, TF Firefly x5, Charm of Keeping I x1
- rare: Steeleaf Ingot x8, golden apple x1, blaze rod x2
- ultrarare: none

**7 tower_room**
- common: glass bottle x6, potion meta 0 x1 (water bottle), sugar x5, spider eye x3, ghast tear x1, magma cream x2, fermented spider eye x1, glistening melon x2, blaze powder x3, paper x6
- uncommon: rand-ench 10 Golden Sword x1, rand-ench 7 Golden Boots x1, potion meta 16274 / 16341 / 16307 / 16348 x1 each
- rare: rand-ench 18 Golden Helmet x1, potion meta 16306 / 16305 / 32725 / 32764 x1 each, Transform Powder x12, Charm of Life I x1, Charm of Keeping I x1
- ultrarare: rand-ench 20 Golden Axe x1, Ender Pearl x1, obsidian x4, diamond x1, Moonworm Queen x1, Peacock Fan x1

**8 tower_library**
- common: glass bottle x6, potion meta 0 x1, ladder x6, paper x6, bone x6, gold nugget x6, clay ball x12
- uncommon: rand-ench 5 Iron Leggings x1, fire charge x3, book x5, empty map x1, potion meta 16 / 16276 / 16312 x1 each
- rare: rand-ench 5 Bow x1, rand-ench 10 Stone Sword x1, rand-ench 15 Wooden Sword x1, potion meta 32696 / 16369 / 16373 / 16370 x1 each, Transform Powder x12, Charm of Keeping I x1
- ultrarare: rand-ench 10 Golden Pickaxe x1, rand-ench 20 Iron Sword x1, rand-ench 30 Bow x1, bookshelf x5, Ender Pearl x2, bottle o' enchanting x6

**9 basement**
- common: potion meta 0 x1, rotten flesh x6, poisonous potato x2, wheat x6, potato x6, carrot x6, melon slice x6, water bucket x1, torch x12, mushroom stew x1, milk bucket x1, melon seeds x5
- uncommon: bread x8, steak x6, cooked porkchop x8, baked potato x8, cooked chicken x10, cooked fish x8
- rare: glistening melon x12, apple x12, empty map x1, Charm of Keeping I x1
- ultrarare: golden apple x2, golden carrot x2, cake x1, boat x1, TF sapling meta 4 x1

**10 labyrinth_vault** (useless list cleared)
- common: iron ingot x9, emerald x5, Maze Wafer x12, Ironwood Ingot x9, potion meta 16369 / 16373 / 16370 x1 each
- uncommon: ench (levels 1 and 2) on Bow; ench (levels 3 and 1) on Bow; ench (levels 4 and 2) on Steeleaf Shovel; ench level 5 on Steeleaf Axe; Steeleaf Ingot x12; ench level 3 on Steeleaf Plate; ench level 4 on Steeleaf Legs; ench level 2 on Steeleaf Boots; ench level 3 on Steeleaf Helm (enchantment identities unverified)
- rare: emerald block x1, ender chest x1, ench level 4 and level 1 on Steeleaf Pick; ench level 4 and level 2 on Steeleaf Sword; ench level 5 and level 2 on Steeleaf Sword; ench level 4, 3, 2 on Mazebreaker Pick

**11 darktower_cache** (useless list kept)
- common: stick x12, charcoal x12, arrow x12, Maze Wafer x9, red wool x1, redstone dust x6
- uncommon: redstone lamp off x3, iron ingot x6, Ironwood Ingot x8, TF Firefly x5, Charm of Keeping I x1
- rare: Steeleaf Ingot x8, diamond x2

**12 darktower_key** (useless list cleared)
- common: iron ingot x4, Maze Wafer x12, gunpowder x4, Ironwood Ingot x4, TF Firefly x5, glowstone dust x12
- uncommon: Steeleaf Ingot x6, Steeleaf Legs x1, Steeleaf Plate x1, Steeleaf Helm x1, Steeleaf Boots x1, Steeleaf Pick x1, Ironwood Plate x1, Ironwood Sword x1, Charm of Keeping I x1
- rare: Charm of Life I x1, the item with class letters bW (not in the name table: unverified) x1 with three enchant rows at levels 3, 2 and 3 (enchant identities unverified)

**13 darktower_vault** (useless list cleared)
- common: iron ingot x9, emerald x5, Maze Wafer x12, Ironwood Ingot x9, potion meta 16369 / 16373 / 16370 x1 each
- uncommon: identical to table 10
- rare: identical to table 10

Unverified for every table: the potion meta values (16xxx and 8xxx and 32xxx) are raw metadata numbers; the potion kinds are not confirmed and the port must decode them from the item metadata rules. The enchantment identities are unverified.

## 3. Transform Powder (ItemTFTransformPowder)

Stack 64. Right-click use on a living mob (hit test on the entity) changes it to the paired kind. Each use uses 1 powder. The transformed mob keeps position and rotation, gets the normal spawn initialisation, and the old one is removed. On the client, a zombie-remedy sound plays and the entity gets two interact calls. Each pair is two-way.

Pairs (class names are described by what the Java base class is, from the TF creature bases and their use):

| TF creature | Vanilla partner (hypothesis) | Basis |
|---|---|---|
| Minotaur | unknown hostile (base of the zombie family) | the Java base of Minotaur is the hostile-mob base shared with Redcap and Skeleton Druid; the partner class is a sibling of the zombie: unverified |
| Deer | cow | Deer extends the cow base |
| Bighorn | sheep | Bighorn extends the sheep base |
| Boar | pig | Boar extends the pig base |
| Raven | chicken | Raven extends the TF bird base, the partner is a chicken-like bird: unverified |
| Hostile Wolf | wolf | Hostile Wolf extends the wolf base |
| Penguin | squid-like swimmer | Penguin extends the TF bird base; partner unverified |
| Hedge Spider | spider | Hedge Spider extends the spider base |
| Swarm Spider | cave spider | Swarm Spider extends the spider base; the partner is the cave-spider sibling: unverified |
| Wraith | skeleton | Wraith extends a flying base and implements the ghost interface; partner unverified |
| Redcap | zombie | Redcap extends the hostile-mob base, partner unverified (zombie is the natural pair) |
| Skeleton Druid | skeleton | Skeleton Druid extends the hostile-mob base; partner unverified |

Twelve creatures in 12 pairs = 24 map entries. Two of the partners (the Minotaur and Wraith partners) are unknown, so the port must set them by behaviour: Minotaur to zombie-pigman-like, Wraith to skeleton-like. Note: Skeleton Druid and Wraith both map to skeleton-like hostiles; in the port keep them as two different pairs.

## 4. Portal ignition (TFTickHandler, BlockTFPortal)

- Item: a diamond (plain item id, not the stack size: the check reads the item only).
- Where: the diamond must be a dropped item entity lying inside water (the material check is "water" at its position). The check runs every 20 ticks for each player, over dropped items within 32 blocks of the player (4 blocks while admin-only portals is on and the player is not an admin). Only in the Overworld or the Twilight dimension (or any dimension if the allow-other-dimensions config is on).
- Effect while checking: two spell particles per check. Then the pool test runs at the item's block position. The diamond is not removed by the check (the Java never kills the item); unverified whether it is removed by the pool code.
- Pool width: exactly 2 x 2 water. The pool test allows the 2x2 to sit at any of nine anchor offsets around the item block, but any water beyond the 2x2 or any missing ring block fails the test. The ring is 12 blocks at the water level: grass or dirt. Under the water: 4 solid blocks. Above the ring at one level up: 12 nature blocks (leaves, plants or wood), checked with the material test.
- Result: the 2x2 water becomes 4 portal blocks; a lightning bolt entity is spawned at the pool. Portal blocks break (become air) if the grass or dirt frame is missing, checked each neighbour update.
- Advancement: the player gets the Twilight Portal achievement when a pool is made from the tick check.

## 5. Open points in part B, answered

- Ore Magnet: use duration is the maximum use (72000 ticks, hold to use). The pull starts after 10 ticks of use and runs once per tick. It is a stack of 1 with durability 12. Pull rule: 7 rays from the eye (centre, and 6 offsets of 10 degrees: up/down/left/right/diagonals) of 32 blocks each; the first ray that hits an ore block (after a replaceable block) pulls the vein. Ores: iron, diamond, emerald, gold, lapis, redstone (both states), the TF root meta 1, and any block whose name contains "Ore" except coal ore. Vein: flood fill of the same block and meta, max 24 blocks. Each vein block moves into the replaceable slot at the offset; the old spot becomes stone. The magnet uses one durability per tick (unverified: the use code subtracts damage per pull, not per tick; the port uses 1 per successful pull).
- The mining tree's core (ore pull used by the mining tree's core): same rule as the Ore Magnet, the same ore list and the same 24-block cap (the tree's core calls the same static pull function). Unverified: whether the tree core uses the same 32-block range; the Java pull function takes the range as a parameter at the call site.
- Crumble Horn: use duration 72000 (hold to use). From tick 10 of use, every 5 ticks (server only): a 4 x 4 x 4 box centred 3 blocks ahead (radius 2). Per block: stone becomes cobblestone at 1/5, mazestone (plain) becomes cracked mazestone at 1/5, cobblestone becomes gravel at 1/5, gravel and dirt break at 1/20 if harvestable. Each change costs one durability. Durability 1024, stack 1. Sound: sheep say, pitch 0.8, once per cycle.
- Peacock Fan: use duration 20 ticks. Not sneaking: gives Jump Boost level 1 (amplifier 0) for 45 ticks, and if the player already has it the launch rule applies (x and z velocity x3, y velocity 1.5, fall distance reset). Sneaking: fan, a 4 x 4 x 4 box centred 3 blocks ahead; each flower-type block that can be harvested is removed at 1/3 chance; each entity in the box is pushed by the look direction times 2. Durability 1024, costs 1 per fan (per block removed, unverified: the Java decrements by the count of blocks fanned).
- Scepter of Twilight: durability 99 charges, stack 1. Use duration 72000 (hold). Fires a fireball every 6 ticks while held, each shot costs 1 charge; no charge left means no shot. Recharge: Ender Pearl (row 9).
- Scepter of Life Draining: durability 99, stack 1, use duration 72000 (hold). Every 5 ticks while held, the entity under the look ray (range 20) takes life drain; each hit costs 1 charge. The target gets Slowness level 3 for 20 ticks (amplifier 2). Recharge: Fermented Spider Eye (row 10).
- Scepter of Zombie: durability 9, stack 1, use duration 30 ticks. Right-click: a loyal zombie is spawned at the look point (range 20). It gets Strength level 2 for 1200 ticks (amplifier 1). Each use costs 1 charge. Recharge: rotten flesh plus one potion variant (rows 11-17).
- Charm of Life: NOT consumed. The death check (on the hurt event) reads whether the charm is in the inventory, never removes it. Charm of Life II is checked first; Charm of Life I only if II is absent. Life I: sets health to 8 (4 hearts) and gives Regeneration level 1 for 100 ticks. Life II: full heal, Regeneration level 4 for 600 ticks, Resistance level 1 and Fire Resistance level 1 for 600 ticks each. The death is cancelled in both cases. The effect entity is cosmetic.
- Charm of Keeping: keep rules on death. Keeping III keeps everything and the charm itself. Keeping II keeps armour and the hotbar. Keeping I keeps the armour and the held item. Unverified whether the keeping charm itself is spent on death (the Java re-adds a charm to the kept list).
- Tool materials (tier, uses, speed, damage, enchantability):
  - Ironwood: harvest 2, uses 512, speed 6.5, damage 2, enchantability 25.
  - Fiery: harvest 4, uses 1024, speed 9.0, damage 4, enchantability 10.
  - Steeleaf: harvest 3, uses 131, speed 8.0, damage 3, enchantability 9.
  - Minotaur Axe and Mazebreaker Pick use the vanilla diamond tier (harvest 3, uses 1561, speed 8.0, damage 3, enchantability 10): the material identity is inferred from the enchantment numbers; unverified. Minotaur Axe attack = 4 + 3 = 7.
- Armour materials (durability base, slot reduction helm/chest/legs/boots, enchantability): slot durability = base x (helm 11, chest 16, legs 15, boots 13).
  - Naga Scale: base 21, reduction helm 2, chest 7, legs 6, boots 3 (vanilla slot order), enchantability 15. Chest durability 336, legs 315.
  - Ironwood: base 20, reduction 2 / 7 / 5 / 2, enchantability 15. Helm 220, chest 320, legs 300, boots 260.
  - Fiery: base 25, reduction 4 / 9 / 7 / 4, enchantability 10. Helm 275, chest 400, legs 375, boots 325.
  - Steeleaf: base 10, reduction 3 / 8 / 6 / 3, enchantability 9. Helm 110, chest 160, legs 150, boots 130.
  - Ironwood, Fiery and Steeleaf reduction arrays are in the same helm, chest, legs, boots order; the port must check each against the contract.

## 6. Names for the open items in parts C and C2

- Deer interaction item: the Java gives a bucket (up.aw), which does not fit a deer; the cow analogue is wheat. Unverified: take wheat. Deer breed food: same item.
- Deer drops: leather x (nextInt 3 + nextInt(1+looting)); venison steak if on fire, raw venison otherwise, count nextInt 3 + 1 + nextInt(1+looting).
- Kobold drops: wheat (not a stick, correcting part C), normal rate. Extra drop: gold nugget with 50% (nextInt 2 == 0), count 1 + looting (correcting part C, which said bottle or dye).
- Tiny bird tempt item: unverified; the seed lookup is most likely wheat seeds (the other seed-tempted birds use that item). Use wheat seeds until confirmed.
- Penguin tempt and breed item: raw fish (confirmed from the table).
- Mosquito swarm poison: the potion the Java names maps to Hunger in the potion table, not Poison (part C said poison, corrected). Use Hunger, durations 7, 7, 15, 30 s for difficulties 0 to 3 (part C table kept), amplifier 0.
- Boggard: drop rates are not in part C2 (unverified). Keep the redcap sound keys and the pig-zombie sprite.
- Mist wolf poison: Poison effect (the table's poison slot), amplifier 0, duration 0 at difficulty 0 and 1, 7 s at difficulty 2, 15 s at difficulty 3; only when the target's light is below 0.1 (part C2 correction kept).
- Nature bolt poison: the table's poison slot, amplifier 0, difficulty 0 none, difficulty 1 and 3 7 s, difficulty 2 3 s. Impact damage 2 (unverified).
- Tome bolt: impact damage 6 and one effect at amplifier 1 (kind unverified; the port uses Wither as the most likely match and must confirm), 3 s at difficulty 0, 7 s at difficulty 2 (see part C2).
- Hydra Chop (part B row): the food call gives Regeneration with amplifier 0 and duration argument 5 at chance 1.0 (part B said "level 5", which was the duration argument, not the level; the unit of the duration is unverified).

## 7. Still unclear

- Potion metadata values in the treasure tables and the zombie scepter recharges: the kinds (the high bits of the metadata) are not confirmed.
- Enchantment identities for every enchanted row (section 2, 1 and 3; section 1 armour rows).
- Which vanilla class is the partner for Minotaur, Penguin, Raven, Swarm Spider, Wraith, Redcap and Skeleton Druid (section 3). The creature bases are known; the partner names are not.
- Whether the Peacock Fan spends durability per block or per use (section 5).
- Whether the Ore Magnet spends durability per tick or per pull (section 5).
- Whether the diamond is removed when the portal forms (section 4).
- Which tables place the Dragon Egg, potion and map items exactly as named (table 9 and table 5, 6).
