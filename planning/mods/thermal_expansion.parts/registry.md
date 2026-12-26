# Thermal Expansion registry: items, simple blocks, ores, fluids, tools, recipes

Sources: `ThermalFoundation-[1.7.10]1.2.6-118` (materials, ores, storage, fluids, equipment), `ThermalExpansion-[1.7.10]4.1.5-248` (newer; wins where both have a thing), `thermalexpansion` (old 1.4.7 build; read only where noted). Every fact is `Class#member` or `Class:lines`. Items are registered under the `thermalfoundation` or `thermalexpansion` item class; ItemHelper's `addOreDictItem` helper is in a class not in these dumps: UNSURE for its stack size and third (rarity-like) argument.

## Shared materials (ThermalFoundation)

Other mods share the same names. Port should use `c:` tags for these.

| Material | Also in other mods (shared) | TF source |
|---|---|---|
| Copper, Tin, Silver, Lead, Nickel, Platinum | Copper, Tin, Silver, Lead, Nickel, Platinum are common names (ore dict `ingotCopper`, `oreTin`, etc.) | TFItems#preInit, BlockOre#NAMES |
| Iron, Gold, Coal, Charcoal, Redstone | vanilla | TFItems#preInit |
| Electrum, Invar, Bronze | Electrum, Bronze are shared with other mods; Invar is TF-only in these dumps | TFItems#preInit |
| Mithril, Signalum, Lumium, Enderium | TF-only in these dumps | TFItems#preInit |

## Ores (ThermalFoundation block BlockOre)

Block class: `BlockOre` (`BlockOre#NAMES` = copper, tin, silver, lead, nickel, platinum, mithril). Meta = index.

| meta | name (texture `thermalfoundation:ore/Ore_<Title>`) | light (`BlockOre#LIGHT`) | rarity (`BlockOre#RARITY`, use unknown) | harvest level (pickaxe) | smelts to (`BlockOre#postInit`, xp) |
|---|---|---|---|---|---|
| 0 | copper | 0 | 0 | 1 (`setHarvestLevel("pickaxe",1,0)`) | ingotCopper (0.6) |
| 1 | tin | 0 | 0 | 1 | ingotTin (0.7) |
| 2 | silver | 4 | 0 | 2 (default) | ingotSilver (0.9) |
| 3 | lead | 0 | 0 | 2 (default) | ingotLead (0.8) |
| 4 | nickel | 0 | 0 | 2 (default) | ingotNickel (1.0) |
| 5 | platinum | 4 | 1 | 2 (default) | ingotPlatinum (1.0) |
| 6 | mithril | 8 | 2 | 3 (`setHarvestLevel("pickaxe",3,6)`) | ingotMithril (1.5) |

- Hardness: `func_149711_c(3.0F)` (`BlockOre()`); blast resistance `func_149752_b(5.0F)` (i.e. 5.0). Material `Material.field_151576_e` (rock). Sound stone.
- Creative tab: `ThermalFoundation.tabCommon`. Unlocalized `thermalfoundation.ore`.
- Ore block item class `ItemBlockOre` (meta-aware).
- Ore gen (count per chunk, y range, vein size): NOT in these dumps (UNSURE). Only the `RARITY` array above is present.

## Storage blocks (ThermalFoundation block BlockStorage)

`BlockStorage()`: hardness 5.0, blast 10.0, sound metal, pickaxe harvest 2 default; meta 0,1 level 1; meta 6 and 12 level 3. Tab `tabCommon`, unlocalized `thermalfoundation.storage`. Block class `BlockStorage`, item class `ItemBlockStorage`. Block registry names `blockCopper`, `blockTin`, `blockSilver`, `blockLead`, `blockNickel`, `blockPlatinum`, `blockMithril`, `blockElectrum`, `blockInvar`, `blockBronze`, `blockSignalum`, `blockLumium`, `blockEnderium` are used as the reverse-storage ore dict names (TFItems#postInit). Meta-to-material mapping for BlockStorage: UNSURE (its per-meta table was not read yet).

## Materials (ThermalFoundation TFItems)

Item class `ItemBase` (meta-based, `func_77637_a` tab `ThermalFoundation.tabCommon`). Two item groups: `itemMaterial` (unlocalized `thermalfoundation.material`) and `itemBucket` (unlocalized `thermalfoundation.bucket`, class `ItemBucket`). Lexicon item `ItemLexicon` ("lexicon"). Meta column below is the `addOreDictItem`/`addItem` first argument (the item meta).

Dusts (`itemMaterial`, meta):

| name | meta | notes |
|---|---|---|
| dustIron | 0 | smelts to ingotIron (0.0 xp) |
| dustGold | 1 | smelts to ingot Gold |
| dustCoal | 2 | fuel? UNSURE; dye ore dict `dyeBlack` |
| dustCharcoal | 3 | dye ore dict `dyeBlack` |
| dustObsidian | 4 | |
| dustSulfur | 16 | dye `dyeYellow`; TFProps.dropSulfurFireImmune |
| dustNiter | 17 (addItem, no oredict item) | ore dict `dustSaltpeter` |
| crystalCinnabar | 20 | |
| dustCopper | 32 | smelts from/to ingot (ingot<->dust, `ItemHelper.addSmelting(ingot, dust, 0.0F)`) |
| dustTin | 33 | |
| dustSilver | 34 | |
| dustLead | 35 | |
| dustNickel | 36 | |
| dustPlatinum | 37 | rarity arg 1 |
| dustMithril | 38 | rarity arg 2 |
| dustElectrum | 39 | |
| dustInvar | 40 | |
| dustBronze | 41 | |
| dustSignalum | 42 | rarity 1 |
| dustLumium | 43 | rarity 1 |
| dustEnderium | 44 | rarity 2 |
| dustPyrotheum | 512 | furnace fuel, burn time `TFProps.dustPyrotheumFuel` = 24000 ticks |
| dustCryotheum | 513 | |
| dustAerotheum | 514 | |
| dustPetrotheum | 515 | |
| dustMana | 516 (addItem, no oredict) | rarity 3 |
| dustBlizz | 1025 | |
| dustBlitz | 1027 | |
| dustBasalz | 1029 | |

Ingots (`itemMaterial`):

| name | meta | ingot to nugget |
|---|---|---|
| ingotCopper | 64 | 96 nuggetCopper |
| ingotTin | 65 | 97 |
| ingotSilver | 66 | 98 |
| ingotLead | 67 | 99 |
| ingotNickel | 68 | 100 |
| ingotPlatinum | 69 | 101 (rarity 1) |
| ingotMithril | 70 | 102 (rarity 2) |
| ingotElectrum | 71 | 103 |
| ingotInvar | 72 | 104 |
| ingotBronze | 73 | 105 |
| ingotSignalum | 74 | 106 (rarity 1) |
| ingotLumium | 75 | 107 (rarity 1) |
| ingotEnderium | 76 | 108 (rarity 2) |

Ingot iron and gold are vanilla (`Items.field_151042_j`, `field_151043_k`); nuggetGold vanilla (`field_151074_bl`). Iron nugget meta 8, `nuggetIron` in the same item.

Nuggets: meta above (96-108) for ingots; `nuggetIron` meta 8.

Gears (`itemMaterial`): gearIron 12, gearGold 13, gearCopper 128, gearTin 129, gearSilver 130, gearLead 131, gearNickel 132, gearPlatinum 133 (rarity 1), gearMithril 134 (rarity 2), gearElectrum 135, gearInvar 136, gearBronze 137, gearSignalum 138 (rarity 1), gearLumium 139 (rarity 1), gearEnderium 140 (rarity 2).

Rods (Blizz/Blitz/Basalz): rodBlizz 1024, rodBlitz 1026, rodBasalz 1028.

Dust, ingot, nugget, gear item stack sizes: UNSURE (ItemBase's default `setMaxStackSize` not in these dumps; likely 64).

Texture names per item: UNSURE (ItemBase icon paths not read).

### Recipes (ThermalFoundation TFItems#postInit, `ItemHelper`)

- Lexicon: shaped `" D ", "GBI", " R "`, D = Items.field_151045_i (diamond), G = ingotGold, B = Items.field_151122_aG (book), I = ingotIron, R = dustRedstone. Output 1 lexicon.
- Pyrotheum dust: shapeless 2x from dustCoal, dustSulfur, dustRedstone, Items.field_151065_br (blaze powder).
- Cryotheum dust: shapeless 2x from Items.field_151126_ay (snowball), dustSaltpeter, dustRedstone, dustBlizz.
- Aerotheum dust: shapeless 2x from sand, dustSaltpeter, dustRedstone, dustBlitz.
- Petrotheum dust: shapeless 2x from Items.field_151119_aD (ender? UNSURE, check vanilla id), dustObsidian, dustRedstone, dustBasalz.
- dustBlizz 2x from rodBlizz; dustBlitz 2x from rodBlitz; dustBasalz 2x from rodBasalz.
- dustElectrum 2x from dustGold + dustSilver.
- dustInvar 3x from dustIron, dustIron, dustNickel.
- dustBronze 4x from dustCopper x3 + dustTin.
- dustSignalum 4x from dustCopper x3, dustSilver, bucketRedstone.
- dustLumium 4x from dustTin x3, dustSilver, bucketGlowstone.
- dustEnderium 4x from dustTin x2, dustSilver, dustPlatinum, bucketEnder.
- Two-way storage (1 ingot <-> 9 nuggets): for all of ingot Copper, Tin, Silver, Lead, Nickel, Platinum, Mithril, Electrum, Invar, Bronze, Signalum, Lumium, Enderium (via `ItemHelper.addTwoWayStorageRecipe`).
- Reverse storage (block -> 9 ingots): blockCopper, blockTin, blockSilver, blockLead, blockNickel, blockPlatinum, blockMithril, blockElectrum, blockInvar, blockBronze, blockSignalum, blockLumium, blockEnderium (`addReverseStorageRecipe`).
- Gears: `ItemHelper.addGearRecipe(gear, ingot)` for Iron, Gold, Copper, Tin, Silver, Lead, Nickel, Platinum, Mithril, Electrum, Invar, Bronze, Signalum, Lumium, Enderium. Exact shape: in the ItemHelper class (not in dumps): UNSURE.
- Smelting: ingotIron <- dustIron, ingotGold <- dustGold, ingot<-dust for every ingot above (all at 0.0 xp).

## Fluids (ThermalFoundation TFFluids#preInit)

Fluid class `Fluid` (name, luminosity, density, viscosity, temperature, gaseous, rarity). Block classes are `BlockFluid*` (see below). Each fluid is registered with `FluidRegistry` under its name.

| fluid | luminosity (light) | density | viscosity | temperature (K) | gaseous | rarity |
|---|---|---|---|---|---|---|
| redstone | 7 | 1200 | 1500 | 300 | no | uncommon |
| glowstone | 15 | -500 | 100 | 300 | yes | uncommon |
| ender | 3 | 4000 | 3000 | 300 | no | uncommon |
| pyrotheum | 15 | 2000 | 1200 | 4000 | no | rare |
| cryotheum | 0 | 4000 | 3000 | 50 | no | rare |
| aerotheum | 0 | -800 | 100 | 300 | yes | rare |
| petrotheum | 0 | 4000 | 1500 | 400 | no | rare |
| mana | 15 | 600 | 6000 | 350 | no | epic |
| steam | 0 | -1000 | 200 | 750 | yes | (common) |
| coal | 0 | 900 | 2000 | 300 | no | (common) |

Bucket items: redstone, glowstone, ender, pyrotheum, cryotheum, aerotheum, petrotheum, mana, coal (TFItems#initialize). Bucket meta: `itemBucket.addOreDictItem(0..8)`; mana bucket rarity 3. Steam has no bucket and no TF bucket.

Effect on touch (`BlockFluid*`, e.g. Cryotheum, Pyrotheum, Petrotheum, Mana): NOT READ YET.

## Equipment (ThermalFoundation Equipment enum)

Nine materials, each with a tool set (sword, shovel, pickaxe, axe, hoe, shears, fishing rod, sickle, bow) and four armor pieces. Armor and tool recipes use the ingot (`ingot<Name>`) and `stickWood`.

| material | tool harvest level | tool uses (durability) | tool speed | attack damage | enchant (tool) | armor durability mult | armor damage reduction array (helmet, plate, legs, boots as passed) | enchant (armor) |
|---|---|---|---|---|---|---|---|---|
| Copper | 1 | 175 | 4.0 | 0.75 | 6 | 6 | [1,3,3,1] | 6 |
| Tin | 1 | 200 | 4.5 | 1.0 | 7 | 8 | [1,4,3,1] | 7 |
| Silver | 2 | 200 | 6.0 | 1.5 | 20 | 11 | [2,4,4,1] | 20 |
| Lead | 1 | 150 | 5.0 | 1.0 | 9 | 15 | [2,5,4,3] | 9 |
| Nickel | 2 | 300 | 6.5 | 2.5 | 18 | 15 | [2,5,5,2] | 18 |
| Electrum | 0 | 100 | 14.0 | 0.5 | 30 | 8 | [2,4,4,2] | 30 |
| Invar | 2 | 450 | 7.0 | 3.0 | 16 | 21 | [2,7,5,2] | 16 |
| Bronze | 2 | 500 | 6.0 | 2.0 | 15 | 18 | [3,6,6,2] | 15 |
| Platinum | 4 | 1700 | 9.0 | 4.0 | 9 | 40 | [3,8,6,3] | 9 |

Source: `Equipment` constructor args (harvest, uses, speed, damage, enchant, armor-mult, armor-reduction). Armor's enchant is the constructor's 5th-to-last (`var7`), passed as both.
- Derived: tool `luckModifier = harvest/2`; `speedModifier = (int)(speed/5)`; bow arrow damage = `1 + damage/8`, arrow speed 2.0.
- Lead armor (`Equipment$4`): all four pieces get knockback resistance +0.25 and movement speed -0.15 (op 2). Platinum: knockback +0.2 (helmet, boots) or +0.25 (plate, legs); movement speed -0.08.
- Item registry: `armor.helmet<Name>`, `armor.plate<Name>`, `armor.legs<Name>`, `armor.boots<Name>`, `tool.sword<Name>`, `tool.shovel<Name>`, `tool.pickaxe<Name>`, `tool.axe<Name>`, `tool.hoe<Name>`, `tool.shears<Name>`, `tool.fishingRod<Name>`, `tool.sickle<Name>`, `tool.bow<Name>`.
- Item icons: armor `thermalfoundation:armor/<name>/<Piece>` (Helmet, Chestplate, Legs, Boots); tools `thermalfoundation:tool/<name>/<Tool>` (Sword, Shovel, Pickaxe, Axe, Hoe, Shears, FishingRod, Bow, Sickle). Armor worn textures `thermalfoundation:textures/armor/<Name>_1.png` and `_2.png`.
- Config keys: each piece is toggled by `Equipment.<Name>.Armor` and `Equipment.<Name>.Tools.<Tool>`, default true. `TFProps.disableAllTools` and `disableAllArmor` default false.
- Recipes (`Equipment#postInitv`, ingot = `ingot<Name>`, S = `stickWood`):
  - Helmet: `III / I I` (5 ingots). Plate: `I I / III / III` (8). Legs: `III / I I / I I` (7). Boots: `I I / I I` (4).
  - Sword: `I / I / S`. Shovel: `I / S / S`. Pickaxe: `III /  S  /  S `. Axe: `II / IS / ` S`. Hoe: `II /  S /  S `. Shears: ` I / I ` (2 ingots, diagonal). Fishing rod: `  I / I# / S #` (# = Items.field_151007_F, string). Sickle: ` I  /   I / SI `. Bow: ` I# / S # /  I#` (# = string).

## Thermal Expansion items (ThermalExpansion, TEItems#preInit/initialize/postInit; newer wins)

Registry: `TEItems`. Material item class `ItemBase("thermalexpansion")`, unlocalized `material`, tab `ThermalExpansion.tabItems`.

### Tools (see the tools section below for behaviour)

| item | class | unlocalized / registry | meta / variants | recipe (shape; key) |
|---|---|---|---|---|
| Wrench | ItemWrench | `tool.wrench` | single | `I I / _T_ / _I_`; I = ingotIron (3), T = ingotTin (1) |
| Battle Wrench | ItemWrenchBattle (Invar tool material, repair ingotInvar) | `tool.battleWrenchInvar` | single | `I I / _G_ / _W_`; I = ingotInvar, G = gearInvar, W = Wrench. Config `Item.Tool.BattleWrench.BattleWrench` |
| Multimeter | ItemMultimeter | `tool.meter` | meta 0 "multimeter", meta 1 "debugger" (`addItem`) | `C C / L P L / _G_`; C = ingotCopper, L = ingotLead, P = powerCoilElectrum, G = gearElectrum (multimeter only; debugger has no recipe in these dumps) |
| Igniter | ItemIgniter | `tool.igniter` | single | `_R_ / I X I / _G_`; I = ingotIron, R = dustRedstone, X = capacitorBasic, G = Items.field_151145_ak (UNSURE: flint and steel) |
| Chiller | ItemChiller | `tool.chiller` | single | same shape; G = Items.field_151126_ay (snowball) |
| Pump | ItemPump | `tool.pump` | single | `R R _ / R G I / _ X Y`; I = ingotInvar, R = dustRedstone, X = capacitorBasic, Y = Items.field_151133_ar (bucket), G = gearBronze |
| Transfuser | ItemTransfuser | `tool.transfuser` | single | `R R _ / R G I / _ I Y`; I = ingotInvar, R = dustRedstone, Y = powerCoilElectrum, G = gearElectrum (key X = ingotSignalum is declared but unused in the pattern) |
| Miner | ItemMiner | UNSURE | UNSURE | UNSURE (not read) |

### Energy and storage items

| item | class | unlocalized | max stack | durability | variants (meta: name) | recipe |
|---|---|---|---|---|---|---|
| Capacitor | ItemCapacitor | `capacitor` | 1 (`func_77625_d(1)`) | max damage 1 (energy bar is the display damage) | 0 creative, 1 potato, 2 basic, 3 hardened, 4 reinforced, 5 resonant | see recipes |
| Satchel | ItemSatchel | `satchel` | 1 | no repair (`setNoRepair`) | 0 creative, 1 basic, 2 hardened, 3 reinforced, 4 resonant | see recipes |
| Diagram | ItemDiagram | `diagram` | default | default | schematic, redprint, pattern (`Types` enum; meta order UNSURE) | schematic = paper x2 + dyeBlue (shapeless); redprint = paper x2 + dustRedstone (shapeless) |
| Florb | ItemFlorb | `florb` | 16 (`func_77625_d(16)`) | default | 0 = florb for fluids below 1000 K, 1 = magmatic florb (1000 K and up); one florb per fluid in `TEFlorbs.florbList` | none in this class (made by fluid, see TEFlorbs; UNSURE) |

Capacitor energy (`ItemCapacitor` arrays; SEND = max extract per use, RECEIVE = max insert, CAPACITY = stored energy, all in RF):

| meta | name | send | receive | capacity |
|---|---|---|---|---|
| 0 | creative | 100000 | 0 | 100000 (receives do not store; infinite) |
| 1 | potato | 160 | 0 | 32000 (empties into a vanilla item when drained, `Items.field_151168_bH`, UNSURE which) |
| 2 | basic | 80 | 200 | 80000 |
| 3 | hardened | 400 | 800 | 400000 |
| 4 | reinforced | 4000 | 8000 | 4000000 |
| 5 | resonant | 16000 | 32000 | 20000000 |

Capacitor behaviour: sneak + right-click toggles its active state (`setActiveState`, sound `random.orb`); `func_77648_a` (use on block) returns false; no enchant glint (`func_77616_k` false). Receive/extract only when not creative; potato and creative cannot receive (potato receive = 0).

Satchel behaviour: no repair; enchant glint on (`func_77616_k` true). `ItemSatchel.enableSecurity` (config `Security.Satchel.All.Securable`, default true) allows satchels to be locked to an owner (`canPlayerAccess`). Satchel inventory size: UNSURE (not read).

Florb behaviour: right-click (`func_77659_a`) throws an `EntityFlorb` (EntityThrowable) carrying the fluid, one per use; consumes one from stack unless creative. Tooltip lists the fluid's transposer use (shift). Textures `thermalexpansion:florb/Florb`, `FlorbMagmatic`, `FlorbMask`, `FlorbOutline`.

Diagram behaviour: sneak + right-click clears the stored NBT (schematic or redprint data); pattern has no name/info.

### Material items (`itemMaterial`, ItemBase meta)

| name | meta | recipe |
|---|---|---|
| pneumaticServo | 0 | `_I_ / G R G / _I_`; I = ingotIron, R = dustRedstone, G = blockGlass. Alt I = ingotSilver / ingotInvar / ingotBronze / ingotSteel behind config `General.PneumaticServo.Allow*` (default false) |
| powerCoilGold | 1 | `_ _ R / _ G _ / R _ _`; R = dustRedstone, G = ingotGold |
| powerCoilSilver | 2 | same; G = ingotSilver |
| powerCoilElectrum | 3 | mirrored: `R _ _ / _ G _ / _ _ R`; G = ingotElectrum |
| lock | 16 | `_S_ / S B S / S S S`; B = ingotBronze, S = nuggetSignalum |
| sawdust (dustWood) | 512 | ore dict `dustWood`; no recipe here (output of sawmill, see sawmill section) |
| sawdustCompressed (dustWoodCompressed) | 513 | `# # # / # _ # / # # #`, # = dustWood; smelts to Items.field_151044_h meta 1 (charcoal) at 0.15 xp |
| slag | 514 | no recipe here |
| slagRich | 515 | no recipe here |
| fertilizer | 516 | 8x: dustWood x2 + dustSaltpeter + slag (shapeless); 32x: dustCharcoal + dustSaltpeter + slag |
| fertilizerRich | 517 | 8x: dustWood x2 + dustSaltpeter + slagRich; 32x: dustCharcoal + dustSaltpeter + slagRich |

Other shapeless: 2x gunpowder (Items.field_151016_H) from dustSaltpeter x2 + dustSulfur + dustCoal (or dustCharcoal). 4x Items.field_151119_aD from slag x2 + dirt (Blocks.field_150346_d) + one more ingredient (UNSURE which vanilla item).

Capacitor recipes (`TEItems#postInit`): potato = potato (Items.field_151174_bG) or Items.field_151170_bI, + dustRedstone + nuggetLead (shapeless). Basic = `_R_ / I X I / R Y R`; I = ingotLead, R = dustRedstone, X = ingotCopper, Y = dustSulfur. Hardened (RecipeUpgrade) = same shape; I = ingotInvar, X = capacitorBasic, Y = ingotTin. Reinforced (upgrade) I = ingotElectrum, X = capacitorHardened, Y = diamond (Items.field_151045_i). Resonant (upgrade) I = ingotEnderium, X = capacitorReinforced, Y = dustPyrotheum.

Satchel recipes: basic = `_Y_ / I X I / Y _ Y`; I = ingotTin, X = blockCloth, Y = string (Items.field_151116_aA) or blockClothRock. Hardened (upgrade) I = ingotInvar, X = satchelBasic, Y = nuggetTin. Reinforced (upgrade) I = blockGlassHardened, X = satchelHardened, Y = nuggetInvar. Resonant (upgrade) I = ingotEnderium, X = satchelReinforced, Y = nuggetElectrum. All satchel tiers get `TECraftingHandler.addSecureRecipe`.

Upgrade recipes (`RecipeUpgrade`) take the lower tier as an ingredient; the output keeps its tier.

## Thermal Expansion simple blocks (`block/simple`, TE block registry `TEBlocks`)

Creative tab `ThermalExpansion.tabBlocks`.

### BlockFrame (`thermalexpansion.frame`, 13 metas)

| meta | name | hardness | resistance |
|---|---|---|---|
| 0 | machineBasic | 5.0 | 15 |
| 1 | machineHardened | 15.0 | 90 |
| 2 | machineReinforced | 20.0 | 120 |
| 3 | machineResonant | 20.0 | 120 |
| 4 | cellBasic | 5.0 | 15 |
| 5 | cellHardened | 15.0 | 90 |
| 6 | cellReinforcedEmpty | 20.0 | 120 |
| 7 | cellReinforcedFull | 20.0 | 120 |
| 8 | cellResonantEmpty | 20.0 | 120 |
| 9 | cellResonantFull | 20.0 | 120 |
| 10 | tesseractEmpty | 15.0 | 2000 |
| 11 | tesseractFull | 15.0 | 2000 |
| 12 | illuminator | 3.0 | 150 |

Frame recipes and textures: NOT READ YET. Item class `ItemBlockFrame`. Per-meta enable/recipe flags in `BlockFrame#enable` and `#recipe` (config).

### BlockGlass (hardened glass, `thermalexpansion.glass`, 2 metas)

Hardness 3.0, resistance 200.0 (`BlockGlass()`), sound glass (`Block.field_149778_k`). Meta 0 = hardened glass; meta 1 = illuminated hardened glass (`getLightValue` 15 when meta 1, else 0). Two textures (`BlockGlass#TEXTURE`). Recipes: NOT READ (named `blockGlassHardened` in satchel recipe).

### BlockRockwool (`thermalexpansion.rockwool`, 16 metas)

Hardness 0.8, resistance 10.0, sound `Block.field_149775_l` (cloth), material map colour `MapColor.field_151659_e`. 16 metas, one per dye colour (`func_149666_a` lists 0-15); `func_149691_a` uses the vanilla wool icon (`Blocks.field_150325_L`). Default meta `BlockRockwool.DEFAULT_META = 8`. Recipe: NOT READ.

### Air blocks (`BlockAir*`, invisible)

NOT READ YET.

## Thermal Expansion tools (`item/tool`)

Energy tools extend `ItemEnergyContainerBase` (IEnergyContainerItem); wrench and multimeter extend `ItemToolBase` / `ItemBase`.

- Wrench: `ItemWrench extends ItemToolBase implements IToolHammer`. Behaviour not read yet.
- Battle wrench: `ItemWrenchBattle extends ItemSwordAdv implements IToolHammer`: a sword with the Invar tool material. Behaviour not read yet.
- Multimeter: `ItemMultimeter extends ItemBase`, 2 metas (multimeter, debugger). Behaviour not read yet.
- Igniter, Chiller, Pump, Miner, Transfuser: all energy tools; energy use and modes NOT READ YET.

## Thermal Expansion machine recipes (`util/crafting`, newer 4.1.5)

Notation: `Ex` = vanilla item or block by its obfuscated field code (names marked "?" are not verified against a mapping). Energy is RF. A recipe's `chance` is the percent chance for the secondary output. Config keys are under `RecipeManagers.<Machine>.Recipes`; every default-on toggle is `true` unless stated.

### Pulverizer (`PulverizerManager#addDefaultRecipes`, 54-229)

Signature: energy, input, output, secondary, chance (`addRecipe`). Default toggles: Sandstone, Netherrack, Wool, Reed, Bone, BlazeRod, BlizzRod, BlitzRod, BasalzRod, HorseArmor, RedstoneLamp, GlassBottle (all true).

| energy | input | output | secondary (chance) | note |
|---|---|---|---|---|
| 3200 | glass block (`Blocks.field_150359_w`) | sand (`field_150354_m`) | none | |
| 3200 | stained glass (meta 0-15) | sand | none | |
| 3200 | redstone lamp (`field_150379_bu`) | 4 glowstone dust (`field_151114_aO`) + 4 redstone (`field_151137_ax`) | none | toggle RedstoneLamp |
| 1800 | `field_150336_V` (block) | 4 bone meal? (`field_151118_aC`, UNSURE name) | none | |
| 1800 | `field_150385_bj` | 4 `field_151130_bT` (UNSURE) | none | |
| 1800 | 3 variants of `field_150371_ca` (meta 0-2) | 4 `field_151128_bU` (UNSURE) | none | |
| 2400 | `field_150389_bf` | 6 `field_151118_aC` | none | |
| 2400 | `field_150387_bl` | 6 `field_151130_bT` | none | |
| 2400 | `field_150370_cb` | 6 `field_151128_bU` | none | |
| 1200 | `field_150333_U` meta 4 / 6 / 7 | 2 each of `field_151118_aC` / `field_151130_bT` / `field_151128_bU` | none | |
| 3200 | sandstone (`field_150322_A` meta 0-2) x1 | 2 sand + Niter (`TFItems.dustNiter`) at 50% | toggle Sandstone |
| 4800 | netherrack (`field_150385_bj`? UNSURE) | 2 sand + dustNiter at 75% | toggle Sandstone |
| 2400 | `field_150333_U` meta 1 | 1 sand + dustNiter at 25% | toggle Sandstone |
| 800 | `field_151162_bE` | 3 `field_151118_aC` | none | |
| 800 | glass bottle (`field_151069_bo`) | 1 sand | toggle GlassBottle |
| 4800 | `field_151138_bX` (horse armor, iron) | 5 `TFItems.dustIron` | toggle HorseArmor |
| 4800 | `field_151136_bY` (horse armor, gold) | 5 `TFItems.dustGold` | toggle HorseArmor |
| 4800 | `field_151125_bZ` (horse armor, diamond) | 5 diamond (`field_151045_i`) | toggle HorseArmor |
| 1500 | `field_151048_u` (vanilla armor/tool, diamond-class) | 2 diamond | none |
| 2400 | `field_151046_w` | 3 diamond | none |
| 2400 | `field_151056_x` | 3 diamond | none |
| 1200 | `field_151047_v` | 1 diamond | none |
| 1800 | `field_151012_L` | 2 diamond | none |
| 3000 | `field_151161_ac` | 5 diamond | none |
| 4800 | `field_151163_ad` | 8 diamond | none |
| 4200 | `field_151173_ae` | 7 diamond | none |
| 2400 | `field_151175_af` | 4 diamond | none |
| 2400 | `VanillaEquipment.Diamond.toolBow` | 2 diamond | none |
| 2100 | `VanillaEquipment.Diamond.toolFishingRod` | 2 diamond | none |
| 1200 | `VanillaEquipment.Diamond.toolShears` | 2 diamond | none |
| 2100 | `VanillaEquipment.Diamond.toolSickle` | 3 diamond | none |
| 3200 | stone (`field_150348_b`) | cobble? (`field_150351_n`) + sand, 15% | none |
| 3200 | cobblestone (`field_150347_e`) | sand + gravel (`field_150351_n`), 15% | none |
| 3200 | gravel (`field_150351_n`) | flint (`field_151145_ak`? UNSURE) + sand, 15% | none |
| 800 | `field_150417_aV` meta 0 | `field_150417_aV` meta 2 | none |
| 2400 | coal (`field_151044_h` meta 0) | `TFItems.dustCoal` + dustSulfur, 15% | none |
| 2400 | charcoal (meta 1) | `TFItems.dustCharcoal` | none |
| 4000 | obsidian (`field_150343_Z`) | 4 `TFItems.dustObsidian` | none |
| 3200 | netherrack (`field_150424_aL`) | gravel + dustSulfur, 15% | toggle Netherrack (uses TE `addTERecipe`) |
| 2400 | `field_150365_q` (block) | 3 coal + dustCoal, 25% | none |
| 2400 | `field_150482_ag` (block) | 2 diamond-ish (`field_151045_i` meta 0) | none |
| 2400 | `field_150412_bA` | 2 `field_151166_bC` | none |
| 2400 | `field_150426_aN` (glowstone block) | 4 glowstone dust | none |
| 2400 | `field_150369_x` | 12 `field_151100_aR` meta 4 + dustSulfur, 20% | none |
| 3200 | `field_150450_ax` | 6 `field_151137_ax` + `TFItems.crystalCinnabar`, 25% | none |
| 2400 | `field_150449_bY` | 3 `field_151128_bU` + dustSulfur, 15% | none |
| 1600 | wood log (`field_150364_r`) | 8 `TEItems.sawdust` | none |
| 1600 | plant block family (`field_150327_N`, `field_150328_O` metas 0-8, `field_150398_cm`) | 4 or 8 of `field_151100_aR` (meta-dependent) | none |
| 800 | `field_150440_ba` | 9 `field_151127_ba` | none |
| 800 | `field_150442_at` | `field_150347_e` + sawdust, 12% | none |
| 800 | `field_150429_aA` | `field_151137_ax` + sawdust, 12% | none |
| 800 | `field_151159_an` | 1 `field_150325_L` (wool) + 2 sawdust | none |
| 800 | `field_151160_bD` | 1 `field_151116_aA` (string) + 2 sawdust | none |
| 1600 | `field_151024_Q` | 3 string + 1 string, 10% | none |
| 2400 | `field_151027_R` | 6 string + 1 string, 25% | none |
| 2000 | `field_151026_S` | 5 string + 1 string, 15% | none |
| 1600 | `field_151021_T` | 3 string + 1 string, 5% | none |
| 3200 | (wool, meta 0-15) | string x`RecipeManagers.Pulverizer.Wool String` (default 4) + dye (`field_151100_aR` meta 15-n) at a per-colour chance (default 5; 0 for white, brown?, lime?, black; see config) | toggle Wool |
| 800 | `field_151120_aE` (reed) | 2 `field_151102_aT` (sugar?) | toggle Reed (TE recipe) |
| 1600 | bone (`field_151103_aS`) | 6 bone meal (`field_151100_aR` meta 15) | toggle Bone |
| 1600 | blaze rod (`field_151072_bj`) | 4 blaze powder (`field_151065_br`) + dustSulfur, 50% | toggle BlazeRod |
| 1600 | `TFItems.rodBlizz` | 4 `TFItems.dustBlizz` + snowball (`field_151126_ay`), 50% | toggle BlizzRod |
| 1600 | `TFItems.rodBlitz` | 4 `TFItems.dustBlitz` + dustNiter, 50% | toggle BlitzRod |
| 1600 | `TFItems.rodBasalz` | 4 `TFItems.dustBasalz` + dustObsidian, 50% | toggle BasalzRod |

Ore-dictionary recipes (energy 4000): `oreIron` -> dustIron + dustNickel 10%; `oreGold` -> dustGold + crystalCinnabar 5%; `oreCopper` -> dustCopper + dustGold 10%; `oreTin` -> dustTin + dustIron 10%; `oreSilver` -> dustSilver + dustLead 10%; `oreLead` -> dustLead + dustSilver 10%; `oreNickel` -> dustNickel + dustPlatinum 10%; `orePlatinum` -> dustPlatinum only.
Ingot-to-dust (energy 2400, `addIngotNameToDustRecipe`): ingotIron, ingotGold, ingotCopper, ingotTin, ingotSilver, ingotLead, ingotNickel, ingotPlatinum, ingotElectrum, ingotInvar, ingotBronze -> matching dust.

The pulverizer's `addRecipe` overload with secondary is `(energy, input, output, secondary, chance)`. `addTERecipe` is the TE-named overload used for recipes that a config toggle can turn off.

### Crucible (`CrucibleManager#addDefaultRecipes`, 37-80)

Crucible: energy (RF) + one fluid. Config: `RecipeManagers.Crucible.Recipes.Netherrack` (energy default 120000, valid 2000-200000), `BlazeRod.Energy` (default 20000, valid 10000-200000); both use 1000 mB and 250 mB lava.

| energy | input | fluid |
|---|---|---|
| 120000 (config) | netherrack (`field_150424_aL`) | lava 1000 mB |
| 20000 (config) | blaze rod (`field_151072_bj`) | lava 250 mB |
| 320000 | cobblestone (`field_150347_e`) | lava 1000 |
| 320000 | stone (`field_150348_b`) | lava 1000 |
| 320000 | obsidian (`field_150343_Z`) | lava 1000 |
| 200 | snowball (`field_151126_ay`) | water 125 |
| 800 | `field_150433_aE` | water 500 |
| 1600 | `field_150432_aD` | water 1000 |
| 8000 | redstone dust (`field_151137_ax`) | redstone 100 mB |
| 72000 | redstone block (`field_150451_bX`) | redstone 900 |
| 20000 | glowstone dust (`field_151114_aO`) | glowstone 250 |
| 80000 | glowstone block (`field_150426_aN`) | glowstone 1000 |
| 20000 | ender pearl (`field_151079_bi`) | ender 250 |
| 8000 | dustPyrotheum | pyrotheum 250 |
| 8000 | dustCryotheum | cryotheum 250 |
| 8000 | dustAerotheum | aerotheum 250 |
| 8000 | dustPetrotheum | petrotheum 250 |
| 8000 | dustCoal | coal 100 |

### Insolator (`InsolatorManager#addDefaultRecipes`, 76-117)

Insolator takes a plant + a fertilizer-style catalyst in two slots. `addFertilizer(fertilizer)` and `addFertilizer(fertilizerRich)` register the two TE fertilizers. Default toggles: CocoaBean, Reeds, Cactus, Vine, LilyPad, Pumpkin, Melon (all true). Entries (`addDefaultRecipe(input, output, secondary, chance)`):

| input | output | secondary | chance | toggle |
|---|---|---|---|---|
| `field_151014_N` (wheat seeds) | `field_151015_O` (wheat) | `field_151014_N` | 150 (energy) | always |
| `field_151174_bG` (potato) | 3 potato | `field_151170_bI` (carrot) | 2 | always |
| `field_151172_bF` | 3 of same | none | 0 | always |
| `field_151100_aR` meta 3 (cocoa beans) | 3 cocoa | none | 0 | CocoaBean |
| `field_151120_aE` (reed) | 2 reed | none | 0 | Reeds |
| `field_150434_aF` (cactus) | 2 cactus | none | 0 | Cactus |
| `field_150395_bd` (vine) | 2 vine | none | 0 | Vine |
| `field_150392_bi` (lily pad) | 2 lily pad | none | 0 | LilyPad |
| `field_151080_bb` (pumpkin seeds) | `field_150423_aK` (pumpkin) | none | 0 | Pumpkin |
| `field_151081_bc` (melon seeds) | `field_150440_ba` (melon) | none | 0 | Melon |

Argument meaning of `addDefaultRecipe` beyond the first two is UNSURE (the fourth argument is the energy or chance; read `addDefaultRecipe#227-239` before relying on it).

### Sawmill (`SawmillManager#addDefaultRecipes`, 52-87)

Signature `addRecipe(energy, input, output, [secondary, chance])`. Logs (`field_150364_r`) are not here; wood to planks: oak-type planks (`field_150344_f`) yields: 8 (energy 2400 `field_150486_ae` chest), 4 (`field_150462_ai`), 2 (`field_151155_ap` sign/item), 6 (`field_151135_aq`), 2 (`field_150452_aw`), 3 (`field_150415_aT`), 2 planks + sawdust (`field_150396_be`). Sawdust is output by sawdust-producing recipes in the same list (rows at 1200-1600 energy, chance 12 or 25). Full table is in the file; read `SawmillManager#addDefaultRecipes` 52-87 for values not transcribed here. UNSURE: exact per-row names (vanilla codes only).

### Charger (`ChargerManager#addDefaultRecipes`, 43-44)

Empty in this class; recipes come from `addTERecipe(energy, input, output)` calls elsewhere (not read).

### Smelter, Transposer

NOT READ YET (`SmelterManager` 30-578 is in the same folder).

## Not read yet

- Smelter (induction smelter) default recipes (`util/crafting/SmelterManager`), Transposer (not yet found), Insolator `addDefaultRecipe#227-239` argument meaning, Sawmill rows (values read only partially).
- ItemBase (not in these dumps): stack size, addOreDictItem's third argument, icon names.
- TFFluids `BlockFluid*` effect on touch; fluid textures.
- Ore gen (count per chunk, y range, vein size).
- TFItems recipes for TE; TE items, simple blocks, tools, machines (next).
- ThermalFoundation `Equipment` icon texture details beyond the above.
- ThermalExpansion items/tools/simple blocks/recipe handlers and machine lists (ItemCapacitor, ItemSatchel, ItemDiagram, ItemFlorb, ItemAugment, BlockFrame, BlockGlass, BlockRockwool, BlockAir*, crafting handlers, fuels).
- Old `thermalexpansion` tree: not read.
