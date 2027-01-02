# Twilight Forust (1.4.7) part B2: vanilla references resolved

Companion to twilight_forust.partB.md (not edited). Each vanilla reference that part B wrote as "obf X" or "unverified" is resolved here to a plain name. Status: resolved (name from the vanilla item/block order and usage evidence), guess (usage-based, not confirmed in a registry), or unresolved (no name source; resolve at port time from the Java constructor, not from this note). Numeric item ids still come from config.

Evidence base: no 1.4.7 jar is on this machine, so no registry check was possible. Order and usage evidence only. See the private working table in target/fleet/slices/vanilla-147-names.md.

## 1. Armour and tool numbers

Armour material numbers (section 1a of part B) are unchanged. Vanilla base durability per slot: helm 11, chest 16, legs 15, boots 13 (known vanilla constant). Steeleaf still uses the ironwood material; see part B oddity 1.

Tool material numbers (section 1b):
- Ironwood: harvest 2, uses 512, speed 6.5, damage 2, enchantability 25.
- Fiery: harvest 4, uses 1024, speed 9.0, damage 4, enchantability 10.
- Steeleaf: harvest 3, uses 131, speed 8.0, damage 3, enchantability 9.
- Minotaur axe and Mazebreaker: diamond tier (vanilla EMERALD material in 1.4.7): harvest 3, uses 1561, speed 8.0, damage 3, enchantability 10. Status: resolved.
- Tool damage base: sword 4, pickaxe 2, axe 3, shovel 1.5 (vanilla constants). Hoe none.

## 2. Recipe table (plain names)

Format: result (count): grid or shape. Enchant lines name the enchantment by role; exact enchant id is guess.

| # | Result (count) | Ingredients | Enchant |
|---|---|---|---|
| 1 | Planks (4) | Log (meta 0) | none |
| 2 | Planks (4) | Log (meta 1) | none |
| 3 | Planks (4) | Log (meta 2) | none |
| 4 | Planks (4) | Log (meta 3) gives planks meta 1 | none |
| 5 | Charcoal (smelt, 0.1 xp) | Log | none |
| 6 | Naga Scale Tunic | "# #" / "###" / "###", # = naga scale | Protection family, level 3 (guess) |
| 7 | Naga Scale Leggings | "###" / "# #" / "# #", # = naga scale | Protection family, level 3 (guess) |
| 8 | Firefly Jar (1) | shapeless: firefly block + glass bottle | none |
| 9 | Scepter of Twilight (recharged) | shapeless: scepter + ender pearl | none |
| 10 | Scepter of Life Draining (recharged) | shapeless: scepter + fermented spider eye | none |
| 11 | Zombie Scepter (recharged), 7 recipes | zombie scepter + rotten flesh + potion (meta 16281, 16313, 16345, 16377, 8201, 8265, 8233) | none |
| 12 | Magic Map Focus (1) | shapeless: raven's feather + torchberries + glowstone dust | none |
| 13 | Blank Magic Map (1) | ring: paper (#), center Magic Map Focus (X) | none |
| 14 | Blank Maze Map (1) | ring: paper (#), center Maze Map Focus (X) | none |
| 15 | Blank Maze/Ore Map (1) | shapeless: maze map + diamond boots + saddle + golden helmet (verify, looks suspicious) | none |
| 16 | Arrow (4) | X = flint, # = stick, Y = raven's feather (shape "X" / "#" / "Y") | none |
| 17 | Stick (from plant meta 14) | shapeless: 1 plant meta 14 | none |
| 18 | Torch (5) | "B" / "S": B = torchberries, S = stick | none |
| 19 | Raw Ironwood Materials (1) | shapeless: liveroot + iron ingot + gold nugget | none |
| 20 | Ironwood Ingot (2) | smelt raw ironwood (1.0 xp) | none |
| 21 | Ironwood Helm | "###" / "# #", # = ironwood ingot | Protection family, level 1 (guess) |
| 22 | Ironwood Plate | "# #" / "###" / "###" | Protection family, level 1 (guess) |
| 23 | Ironwood Legs | "###" / "# #" / "# #" | Protection family, level 1 (guess) |
| 24 | Ironwood Boots | "# #" / "# #" | Feather-falling family, level 1 (guess) |
| 25 | Ironwood Sword | "#" / "#" / "X", X = stick | Sharpness family, level 1 (guess) |
| 26 | Ironwood Shovel | "#" / "X" / "X" | Efficiency family, level 1 (guess) |
| 27 | Ironwood Pick | "###" / " X " / " X " | Efficiency family, level 1 (guess) |
| 28 | Ironwood Axe | "##" / "#X" / " X" | Efficiency family, level 1 (guess) |
| 29 | Ironwood Hoe | "##" / " X" / " X" | none |
| 30 | Uncrafting Table (1) | "###" / "#X#" / "###", # = crafting table, X = Maze Map Focus | none |
| 31 | Venison Steak | smelt raw venison (0.3 xp) | none |
| 32 | Fiery Ingot (1) | shapeless: fiery blood + iron ingot | none |
| 33 | Fiery Helm | "###" / "# #", # = fiery ingot | Fire React, level 2 |
| 34 | Fiery Plate | "# #" / "###" / "###" | Fire React, level 2 |
| 35 | Fiery Legs | "###" / "# #" / "# #" | Fire React, level 2 |
| 36 | Fiery Boots | "# #" / "# #" | Fire React, level 2 |
| 37 | Fiery Sword | "#" / "#" / "X", # = fiery ingot, X = blaze rod | Sharpness family, level 2 (guess) |
| 38 | Fiery Pick | "###" / " X " / " X ", X = blaze rod | none |
| 39 | Steeleaf Helm | "###" / "# #", # = steeleaf | Protection family, level 2 (guess) |
| 40 | Steeleaf Plate | "# #" / "###" / "###" | Protection family, level 2 (guess) |
| 41 | Steeleaf Legs | "###" / "# #" / "# #" | Protection family, level 2 (guess) |
| 42 | Steeleaf Boots | "# #" / "# #" | Feather-falling family, level 2 (guess) |
| 43 | Steeleaf Sword | "#" / "#" / "X", X = stick | Sharpness family, level 2 (guess) |
| 44 | Steeleaf Shovel | "#" / "X" / "X" | Efficiency family, level 2 (guess) |
| 45 | Steeleaf Pick | "###" / " X " / " X " | Efficiency family, level 2 (guess) |
| 46 | Steeleaf Axe | "##" / "#X" / " X" | Efficiency family, level 2 (guess) |
| 47 | Steeleaf Hoe | "##" / " X" / " X" | none |
| 48 | Meef Steak | smelt raw meef | none |
| 49 | Moonworm Queen (1) | shapeless: damaged moonworm queen (any) + 3 torchberries | none |
| 50 | Magic Map (copy) | magic map + blank magic map (cloning recipe) | none |
| 51 | Maze Map (copy) | maze map + blank maze map | none |
| 52 | Maze/Ore Map (copy) | ore map + blank ore map | none |
| 53 | Charm of Keeping II | shapeless: 4 Charm of Keeping I | none |
| 54 | Charm of Keeping III | shapeless: 4 Charm of Keeping II | none |
| 55 | Charm of Life II | shapeless: 4 Charm of Life I | none |
| 56 | Tower Wood (4, meta 0) | "##" / "##", # = TF log meta 3 | none |

Recipe notes: 13 and 50 are registered twice; register once. Blank Magic Map ring recipe 13 uses paper. Recipe 15 ingredient set looks wrong (diamond boots, saddle, golden helmet); verify against the Java before porting.

## 3. Transformation pairs (Transformation Powder)

Vanilla counterpart by name (guess, order-derived, not confirmed):
- TF Minotaur <-> Zombie Pigman
- TF Deer <-> Cow
- TF Bighorn <-> Sheep
- TF Boar <-> Pig
- TF Raven <-> Bat
- TF Hostile Wolf <-> Wolf
- TF Penguin <-> Chicken
- TF Hedge Spider <-> Spider
- TF Swarm Spider <-> Cave Spider
- TF Wraith <-> Skeleton
- TF Redcap <-> Zombie
- TF Skeleton Druid <-> Skeleton

Status: guess for every pair. Verify the vanilla class of each pair in the Java.

## 4. Treasure tables (plain names)

Chest roll rule: place a chest; common 4 rolls (1 in 4 from the useless list if not empty, otherwise the common list), uncommon 2 rolls, rare 1 roll (1 in 4 from the ultrarare list). Stack: uniform 1 to max stack size. Weight default 10. Seed (world seed * cx + cy) XOR cz.

Type 1 (hill, first): common Iron Ingot x4, Wheat x4, String x4, Wooden Door x1. Uncommon Bread x1, Ore Magnet x1, Gunpowder x4, Arrow x12, Torch x12. Rare Gold Ingot x3, Iron Pickaxe x1, Liveroot x3. Ultrarare Transformation Powder x12, Diamond x1, Steeleaf x3.

Type 2 (hill, second): common Iron Ingot x4, [unresolved vanilla item] x4, Clay Ball x6, Wooden Door x1. Uncommon [unresolved] x2, Ore Magnet x1, Ironwood Ingot x4, Arrow x12, Torch x12. Rare Naga Scale x1, Uncrafting Table x1, Transformation Powder x12. Ultrarare Peacock Fan x1, [unresolved] x6, Diamond x1, Charm of Life I x1.

Type 3 (hill, third): common Gold Nugget x9, [unresolved] x4, Raw Fish x4, Torchberries x5. Uncommon [unresolved] x1, Ore Magnet x1, Gunpowder x4, Arrow x12, Torch x12, Steeleaf x4. Rare Naga Scale x1, Ironwood Pick (Efficiency 1, Fortune 1, guess), Transformation Powder x12. Ultrarare Moonworm Queen x1, Sapling (meta 4) x1, Diamond x2, Charm of Life I x1, Charm of Keeping I x1.

Type 4 (hedge maze): common Planks x4, Brown Mushroom x4, Red Mushroom x4, Wheat x4, String x4, Stick x6. Uncommon Melon Slice x4, Melon Seeds x4, Pumpkin Seeds x4, Arrow x12, Firefly x4. Rare Cobweb x3, Shears x1, Saddle x1, Bow x1, Apple x2. Ultrarare Lapis Ore x1, Diamond x1, Obsidian x1, Torch x1.

Type 5 (labyrinth room): clears useless list. Common Iron Ingot x4, Maze Wafer x12, Gunpowder x4, Ironwood Ingot x4, Firefly x5, Milk Bucket x1. Uncommon Steeleaf x6, Steeleaf Legs x1, Steeleaf Plate x1, Steeleaf Helm x1, Steeleaf Boots x1, Steeleaf Pick x1, Ironwood Plate x1, Ironwood Sword x1, Charm of Keeping I x1. Rare Maze Map Focus x1, Flint x3, Potion (meta 16373, identity unresolved) x1.

Type 6 (labyrinth dead end): common Stick x12, Coal x12, Arrow x12, Maze Wafer x9, Paper x12, Leather x4, Mushroom Stew x1. Uncommon Milk Bucket x1, Paper x5, Iron Ingot x6, Ironwood Ingot x8, Firefly x5, Charm of Keeping I x1. Rare Steeleaf Ingot x8, Torch x1, Blaze Rod x2.

Type 7 (tower room): common Glass Bottle x6, Potion (meta 0) x1, Sugar x5, Spider Eye x3, Blaze Rod x1, Magma Cream x2, Fermented Spider Eye x1, Glistering Melon x2, Blaze Powder x3, Paper x6. Uncommon enchanted Golden Sword (level 10), enchanted Golden Boots (level 7), potions meta 16274, 16341, 16307, 16348 x1 each. Rare enchanted Golden Helmet (level 18), potions meta 16306, 16305, 32725, 32764 x1 each, Transformation Powder x12, Charm of Life I x1, Charm of Keeping I x1. Ultrarare enchanted Diamond Axe (level 20), Ender Pearl x1, Obsidian x4, Diamond x1, Moonworm Queen x1, Peacock Fan x1. Note: the enchanted Golden Sword and Golden Boots level values in the Java are the source of truth; verify.

Type 8 (tower library): common Glass Bottle x6, Potion (meta 0) x1, Clay Ball x6, Paper x6, Bone x6, Gold Nugget x6, Clay Ball x12. Uncommon enchanted Iron Leggings (level 5), Ghast Tear x3, Book x5, Ender Pearl x1, potions meta 16, 16276, 16312 x1 each. Rare enchanted Bow (level 5), enchanted Stone Sword (level 10), enchanted Wooden Sword (level 15), potions meta 32696, 16369, 16373, 16370 x1 each, Transformation Powder x12, Charm of Keeping I x1. Ultrarare enchanted Golden Pickaxe (level 10), enchanted Iron Sword (level 20), enchanted Bow (level 30), Bookshelf x5, Ender Pearl x2, Ghast Tear x6.

Type 9 (basement): common Potion (meta 0) x1, Rotten Flesh x6, [unresolved] x2, Wheat x6, [unresolved] x6, [unresolved] x6, Melon Slice x6, Chest x1, Torch x12, Blaze Rod x1, Milk Bucket x1, Melon Seeds x5. Uncommon [unresolved] x8, Steak x6, Cooked Porkchop x8, [unresolved] x8, Cooked Chicken x10, Cooked Fish x8. Rare Glistering Melon x12, Apple x12, [unresolved] x1, Charm of Keeping I x1. Ultrarare Torch x2, [unresolved] x2, Cake x1, Boat x1, Sapling (meta 4) x1.

Type 11: common Stick x12, Charcoal x12, Arrow x12, Maze Wafer x9, Wool (meta 14) x1, Redstone Dust x6. Uncommon [unresolved] x3, Iron Ingot x6, Ironwood Ingot x8, Firefly x5, Charm of Keeping I x1. Rare Steeleaf Ingot x8, Diamond x2.

Type 10 and type 13 (labyrinth vault; identical, merge in the port): clears useless list. Common Iron Ingot x9, [unresolved] x5, Maze Wafer x12, Ironwood Ingot x9, Potion (meta 16369, 16373, 16370) x1 each. Uncommon enchanted Bow (Protection-family 1, Power 2 guess), enchanted Bow (level 3 and level 1 guess), enchanted Steeleaf Shovel (efficiency 4, silk touch 2 guess), enchanted Steeleaf Axe (efficiency 5 guess), Steeleaf Ingot x12, enchanted Steeleaf Plate (level 3), Steeleaf Legs (level 4), Steeleaf Boots (level 2), Steeleaf Helm (level 3). Rare [unresolved] x1, [unresolved] x1, enchanted Steeleaf Pick (efficiency 4, silk touch 1 guess), enchanted Steeleaf Sword (sharpness 4, fire aspect 2 guess), enchanted Steeleaf Sword (level 5, level 2), enchanted Mazebreaker (efficiency 4, silk touch 3, fortune 2 guess).

Type 12 (labyrinth vault variant): clears useless list. Common Iron Ingot x4, Maze Wafer x12, Gunpowder x4, Ironwood Ingot x4, Firefly x5, Redstone Dust x12, Glowstone Dust x12. Uncommon Steeleaf Ingot x6, Steeleaf Legs x1, Steeleaf Plate x1, Steeleaf Helm x1, Steeleaf Boots x1, Steeleaf Pick x1, Ironwood Plate x1, Ironwood Sword x1, Charm of Keeping I x1. Rare Charm of Life I x1, enchanted [unresolved] (level 3, level 2, level 3 guess).

Useless list: generic items present in types 1 to 9. Cleared for types 5, 10, 12, 13.

## 5. Achievement icons

| Achievement | Icon (plain) | Status |
|---|---|---|
| The Boots Are Mine! | Iron Ore (block) | guess |
| Medium Hill [NYI] | Gold Ore (block) | guess |
| I See Right Through You | Diamond Ore (block) | guess |

## 6. Event listener and item effects (plain names)

- Charm of Life I: health to 8, regeneration level 0 for 100 ticks. Charm of Life II: health to max, regeneration level 3 for 600 ticks, plus resistance and fire resistance (level 0) for 600 ticks each. Potion identities are guesses (regeneration, resistance, fire resistance).
- Death damage scaling uses the resistance potion (guess: resistance).
- Peacock Fan right click (not sneaking): gives Jump Boost (guess) for 45 ticks.
- Scepter of Life Draining: gives Poison (guess) level 2 for 20 ticks.
- Zombie Scepter: gives Speed (guess) level 1 for 1200 ticks.
- Hydra Chop: gives Regeneration (guess) level 5 at 100%.
- Ore Magnet, Crumble Horn, Peacock Fan, Life Drain, Scepter use durations: constants not read. Status: unresolved.
- Crumble Horn: stone becomes cobblestone at 1/5; the mazestone-family block (identity unresolved) becomes its meta-2 variant at 1/5; mazestone meta 1 becomes meta 4 at 1/5; cobblestone becomes gravel at 1/5; gravel and dirt are broken at 1/20. Stone, cobblestone, gravel, dirt: resolved.
- Fiery pick can harvest Obsidian (resolved).
- Blank magic map and maze maps: achievements as in part B; no obf names.

## 7. Still unresolved (no name source, resolve at port time)

- Items: about 20 vanilla item references after the Blaze Powder range (no mapping covers those letters). Resolve from the Java ItemStack constructor.
- Potion identities for metas 16373, 16369, 16370, 16274, 16341, 16307, 16348, 16306, 16305, 32725, 32764, 16, 16276, 16312, 32696, and the zombie scepter meta set.
- Enchantment identities beyond the role guesses in section 2.
- Mazestone-family block for the crumble horn and the maze entries.
- Creature class pairs (section 3): guess only.
- Portal ignition item for the tick handler: mapped to diamond, unverified against the Java.
