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
| Igniter | ItemIgniter | `tool.igniter` | single | `_R_ / I X I / _G_`; I = ingotIron, R = dustRedstone, X = capacitorBasic, G = Items.field_151145_ak (flint, per the Pulverizer's flint comment at `BlockMachine#postInit` 301; `TEItems#postInit` 167) |
| Chiller | ItemChiller | `tool.chiller` | single | same shape; G = Items.field_151126_ay (name UNSURE, `TEItems#postInit` 175) |
| Pump | ItemPump | `tool.pump` | single | `R R _ / R G I / _ X Y`; I = ingotInvar, R = dustRedstone, X = capacitorBasic, Y = Items.field_151133_ar (name UNSURE), G = gearBronze |
| Transfuser | ItemTransfuser | `tool.transfuser` | single | `R R _ / R G I / _ I Y`; I = ingotInvar, R = dustRedstone, Y = powerCoilElectrum, G = gearElectrum (key X = ingotSignalum is declared but unused in the pattern) |
| Miner | ItemMiner | unlocalized `miningBeam` (ctor, `ItemMiner` line 20), but `itemMiner` is never built in `TEItems#preInit` or `initialize` | single | no recipe in `TEItems#postInit` (UNSURE if registered and craftable elsewhere) |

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

Capacitor behaviour (read: `ItemCapacitor#func_77663_a`, `#func_77659_a`, `#receiveEnergy`, `#extractEnergy`):
- Right-click (`#func_77659_a`, 123-138): fake players ignored. Sneak + right-click toggles the active state (`setActiveState`); sound `random.orb` pitch 0.8 when turned on, 0.5 when off, volume 0.2. Arm swing always.
- Charging (`#func_77663_a`, 111-121, the inventory tick): if active, in hotbar slot 0-8, and not the held item, it pushes `min(stored, SEND)` RF into the held item when that item is an RF container (`receiveEnergy` of the held item).
- Receive (`#receiveEnergy`, 170-188): potato (meta 0-1, `Types.POTATO`) returns 0. Otherwise accepts `min(offer, CAPACITY - stored, RECEIVE)`. Creative does not store (simulate returns the accepted amount only).
- Extract (`#extractEnergy`, 190-206): gives `min(offer, stored, SEND)`. Creative does not store. A potato that reaches 0 stored is replaced by `Ex field_151168_bH` (`func_150996_a`; the vanilla name is UNSURE).
- Creative tab list (`#func_150895_a`, 35-48) and the tooltip (`#func_77624_a`, 54-109) not read.
- Stack size 1 (`func_77625_d(1)`), no enchant glint (`func_77616_k` false). Potato receive = 0.

Satchel behaviour (read: `ItemSatchel#configure`, `#getSizeInventory`, `#func_77659_a`, `#canPlayerAccess`, `#getStorageIndex`):
- Right-click (`#func_77659_a`, 87-111): fake players ignored. A satchel with no NBT gets the default inventory tag first (`needsTag`, `setDefaultInventoryTag`). On the server: if it is secured to the default UUID, the player claims it (chat `chat.cofh.secureItem`) and no GUI opens. Otherwise, if `canPlayerAccess`, it opens GUI id 1 (`ThermalExpansion.instance`). Otherwise, if secured, chat `chat.cofh.secure` with the owner's name.
- Access (`#canPlayerAccess`, 148-167): unsecured = open. Default-UUID owner = open. Public access, or a player who is an op when `CoFHProps.enableOpSecureAccess`, = open. Owner = open. Otherwise open only if the access mode is restricted and `RegistrySocial.playerHasAccess` says so.
- Config: `ItemSatchel#configure` (48-51), `Security.Satchel.All.Securable`, default true (`enableSecurity`).
- Inventory size (`#getSizeInventory`, 183-185): `CoFHProps.STORAGE_SIZE[getStorageIndex(stack)]`. `#getStorageIndex(meta, enchant)` (173-175): `min(meta + holding enchant level, STORAGE_SIZE.length - 1)` when meta > 0, else 0; the enchant is `CoFHEnchantment.holding`. The `STORAGE_SIZE` values are in CoFHProps (not in this decompile): UNSURE.
- No repair; enchant glint on (`func_77616_k` true, `isEnchanted`).

Florb behaviour (read: `ItemFlorb#func_150895_a`, `#func_77659_a`):
- Creative list (`#func_150895_a`, 49-56): meta 0 (florb), meta 1 (magmatic), then every `TEFlorbs.florbList` entry (one stack per fluid, carrying the NBT `Fluid`).
- Right-click (`#func_77659_a`, 117-135): with no NBT, nothing happens. Otherwise consumes one (unless creative) and, if the fluid named in `Fluid` is registered, plays `random.bow` and (server) spawns `EntityFlorb(world, player, fluid)`.
- Stack size 16 (`func_77625_d(16)`). Tooltip, `setTag`, `dropFlorb` (24-41) not read; how florbs are made (`TEFlorbs`) not read.
- Textures `thermalexpansion:florb/Florb`, `FlorbMagmatic`, `FlorbMask`, `FlorbOutline`.

Diagram behaviour (read: `ItemDiagram#onItemUseFirst`, `#func_77659_a`):
- Sneak + right-click in air (`#func_77659_a`, 56-67): if it has NBT, plays `random.orb` (0.5, 0.3) and clears the NBT. Arm swing.
- Sneak + use on a block (`#onItemUseFirst`, 73-106): clears the NBT the same way (sound when it had any). Then only the redprint (`Types.REDPRINT`) acts further: on the server, a target `IPortableData` tile entity is copied into an empty redprint (`writePortableData`; if the data is empty, the NBT is cleared, else the `Type` tag is set to the data type and `random.orb` 0.5/0.7 plays). A redprint with a matching `Type` pastes into the tile (`readPortableData`). Other meta: returns false (no action).
- The schematic is not handled in `onItemUseFirst`; its block use is UNSURE (not read).
- Stack size and rarity defaults (`func_77613_e` 34-42, `func_77653_i` 25-32) not read. Meta order of `Types`: UNSURE (enum at line 108 not read).

Augment (`ItemAugment`, read: `#addAugmentData`, `#getRarity`, `#getAugmentLevel`, `#func_77662_d`, ctor 20-23):
- Constructed with `super("thermalexpansion")` and the `tabItems` tab. Item meta is the augment id; `augmentMap` (keyed by meta) holds the primary type, primary level, numInfo and a map of type to level.
- `addAugmentData(meta, primaryType, primaryLevel[, numInfo = 1])` (137-151): creates the entry on first call (sets the three primary fields), then adds `augmentTypeInfo[type] = primaryLevel`. Later calls for the same meta only add types.
- `getAugmentLevel(stack, type)` (179-182): the level for a type on this meta, 0 when absent.
- `getRarity(level)` (168-177): tooltip colour: level 2 gold (colour code `e`), level 3 aqua (`b`), else white (`f`).
- `func_77662_d` (29-31) returns true (vanilla name UNSURE). Tooltip `func_77624_a` (33-123), `addMachineInfo` (125-135), `getPrimaryType`/`getPrimaryLevel`/`getNumInfo`/`getAugmentTypes` (153-186) not read. Stack size: not set in the ctor (default 64 UNSURE).
- The augment data is registered in `TEAugments` (see the augments section below).

Augment numbers (`TEAugments` constants, read from the outline): 3 augment levels per category: `DYNAMO_EFFICIENCY_MOD` {0, 10, 25, 50}, `DYNAMO_EFFICIENCY_MOD_SUM` {0, 10, 35, 85}, `DYNAMO_OUTPUT_MOD` {1, 2, 4, 8}, `DYNAMO_OUTPUT_EFFICIENCY_MOD` {0, 15, 10, 5}, `DYNAMO_OUTPUT_EFFICIENCY_SUM` {0, 15, 25, 30}, `ENERGY_STORAGE_MOD` {1, 2, 4, 8}, `MACHINE_SPEED_PROCESS_MOD` {1, 2, 4, 8}, `MACHINE_SPEED_ENERGY_MOD` {1, 3, 8, 20}, `MACHINE_SPEED_ENERGY_MOD_TOOLTIP` {1, 50, 100, 150}, `MACHINE_SECONDARY_MOD` {0, 10, 15, 20}, `MACHINE_SECONDARY_MOD_TOOLTIP` {0, 11, 33, 81}, `MACHINE_EXTRUDER_PROCESS_MOD` {{1,16,32,64},{1,8,16,32},{1,4,8,16}}, `MACHINE_EXTRUDER_WATER_MOD` {1000, 500, 250, 125}. Level index 0 is "none" in each array. Which level each modifier applies to: UNSURE (see `TEAugments#postInit`, not read yet).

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

### Augments (`ItemAugment`, meta = augment id; registered in `TEAugments#initialize` 74-117, recipes `TEAugments#postInit` 119-218)

Stack size not set in the constructor (`ItemAugment` 20-23): default UNSURE. Item `thermalexpansion` material, tab `tabItems`. Augment level is the `addAugmentData` value (see `ItemAugment` behaviour above). `numInfo` 0 for the modifier families (the tier is the level).

| meta | augment (`TEAugments` name) | level | recipe (shape, key) |
|---|---|---|---|
| 0 | generalAutoOutput | 1 | `_I_ / IXI / _I_`; I = nuggetTin, X = pneumaticServo (TEItems) |
| 1 | generalAutoInput | 1 | same; I = nuggetIron, X = pneumaticServo |
| 16 | generalReconfigSides | 1 | same; I = nuggetTin, X = ingotGold |
| 32 | generalRedstoneControl | 1 | same; I = nuggetTin, X = dustRedstone |
| 48 | dynamoCoilDuct | 1 | same; I = nuggetLead, X = ingotCopper |
| 49 | dynamoThrottle | 2 | `_I_ / IXI / YIY`; I = nuggetLead, X = ingotElectrum, Y = dustRedstone |
| 64 | dynamoEfficiency 1 | 1 | `_N_ / NXN / YNY`; N = ingotLead, X = powerCoilSilver, Y = ingotTin then dustRedstone (the key is given twice; UNSURE which the map keeps) |
| 65 | dynamoEfficiency 2 | 2 | `ZIZ / NXN / YIY`; N = ingotLead, I = ingotElectrum, X = powerCoilSilver, Y = dustGlowstone, Z = dustRedstone |
| 66 | dynamoEfficiency 3 | 3 | `ZIZ / IXI / YIY`; I = ingotElectrum, X = powerCoilSilver, Y = dustCryotheum, Z = dustGlowstone |
| 80 | dynamoOutput 1 | 1 | `_N_ / NXN / YNY`; N = ingotCopper, X = powerCoilSilver, Y = dustRedstone |
| 81 | dynamoOutput 2 | 2 | `ZIZ / NXN / YIY`; N = ingotCopper, I = ingotSilver, X = powerCoilSilver, Y = dustGlowstone, Z = dustRedstone |
| 82 | dynamoOutput 3 | 3 | `ZIZ / IXI / YIY`; I = ingotSilver, X = powerCoilSilver, Y = dustCryotheum, Z = dustGlowstone |
| 112 | machineSecondary 1 | 1 | `_N_ / NXN / YNY`; N = ingotBronze, X = blockCloth, Y = blockCloth |
| 113 | machineSecondary 2 | 2 | `ZIZ / NXN / YIY`; N = ingotBronze, I = blockGlassHardened, X = blockClothRock, Y = dustGlowstone, Z = blockCloth |
| 114 | machineSecondary 3 | 3 | `ZIZ / IXI / YIY`; I = blockGlassHardened, X = pneumaticServo, Y = dustCryotheum, Z = dustGlowstone |
| 128 | machineSpeed 1 | 1 | `_N_ / NXN / YNY`; N = ingotBronze, X = powerCoilGold, Y = dustRedstone |
| 129 | machineSpeed 2 | 2 | `ZIZ / NXN / YIY`; N = ingotBronze, I = ingotGold, X = powerCoilGold, Y = dustPyrotheum, Z = dustRedstone |
| 130 | machineSpeed 3 | 3 | `ZIZ / IXI / YIY`; I = ingotGold, X = powerCoilGold, Y = Ex field_151079_bi (UNSURE name), Z = dustPyrotheum |
| 144 | machineNull | 1 | `_I_ / NXN / YIY`; N = ingotInvar, I = ingotSilver, X = Ex field_151129_at (UNSURE name), Y = dustRedstone |
| 256 | machineFurnaceFood | 1 | `_I_ / NXN / YIY`; N = dustRedstone, I = ingotSilver, X = powerCoilGold, Y = Ex field_150336_V (UNSURE name) |
| 312 | machineExtruderBoost 1 | 1 | `_N_ / NXN / YNY`; N = ingotBronze, X = pneumaticServo, Y = Ex field_150347_e (cobblestone) |
| 313 | machineExtruderBoost 2 | 2 | `ZIZ / NXN / YIY`; N = ingotBronze, I = ingotGold, X = pneumaticServo, Y = Ex field_150348_b (stone), Z = cobblestone |
| 314 | machineExtruderBoost 3 | 3 | `ZIZ / IXI / YIY`; I = ingotGold, X = pneumaticServo, Y = Ex field_150343_Z (UNSURE name), Z = stone |

Augment modifier tables (`TEAugments` constants, see the augment numbers under `ItemAugment` above) are indexed by level; which machine code reads each table is UNSURE (not read).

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

Item class `ItemBlockFrame` (name by meta, rarity `func_77613_e`, not read). Frame items are registered as custom stacks `frameMachineBasic` ... `frameIlluminator` (`BlockFrame#initialize`, 260-292). The four machine frames (meta 0-3) are in the ore dictionary `thermalexpansion:machineFrame`. Creative list (`#func_149666_a`, 90-96): only metas where `enable[meta]` is true. Tesseract recipes are gated by `recipe[meta]` (config); all others are always added (`#postInit`).

Frame recipes (`BlockFrame#postInit`, 294-342; `ShapedRecipe`, rows separated by `/`, `_` = space):

| meta | output | shape | key |
|---|---|---|---|
| 0 machineBasic | 1 | `IGI / GXG / IGI` | I = ingotIron, G = blockGlass, X = gearTin |
| 1 machineHardened | 1 | `IGI / _X_ / I_I` | I = ingotInvar, G = gearElectrum, X = frame meta 0 |
| 2 machineReinforced | 1 | `IGI / _X_ / I_I` | I = blockGlassHardened, G = gearSignalum, X = frame meta 1 |
| 3 machineResonant | 1 | `IGI / _X_ / I_I` | I = ingotSilver, G = gearEnderium, X = frame meta 2 |
| 4 cellBasic | 1 | `IGI / GXG / IGI` | I = ingotLead, G = blockGlass, X = Ex field_150451_bX (see note) |
| 5 cellHardened | 1 | `_I_ / IXI / _I_` | I = ingotInvar, X = frame meta 4 |
| 6 cellReinforcedEmpty | 1 | `IGI / GXG / IGI` | I = ingotElectrum, G = blockGlassHardened, X = gemDiamond |
| 7 cellReinforcedFull | none | filled from meta 6 (below) | |
| 8 cellResonantEmpty | 1 | `_I_ / IXI / _I_` | I = ingotEnderium, X = frame meta 6 |
| 9 cellResonantFull | 1 | `_I_ / IXI / _I_` | I = ingotEnderium, X = frame meta 7 |
| 10 tesseractEmpty | 1 | `IGI / GXG / IGI` | I = ingotEnderium, G = blockGlassHardened, X = gemDiamond; only if `recipe[10]` |
| 11 tesseractFull | none | filled from meta 10 (below); only if `recipe[11]` | |
| 12 illuminator | 2 | `_Q_ / G_G / _S_` | G = blockGlassHardened, Q = gemQuartz, S = ingotSignalum |

Note on cellBasic X: the code is `Blocks.field_150451_bX` (vanilla name UNSURE; the same code is the out1 of the Smelter's field_150450_ax recipe).

Pulverizer recycle (`PulverizerManager.addRecipe`, `#postInit` 310, 312): cellBasic (meta 4) at 4000 RF gives Ex field_151137_ax x8 + ingotLead x3; cellHardened (meta 5) at 8000 RF gives Ex field_151137_ax x8 + ingotInvar x3.

Transposer fill (`TransposerManager.addTEFillRecipe`, energy, redstone or ender fluid, not reversible): meta 6 to meta 7 at 16000 RF with TFFluids.fluidRedstone 4000 mB (`#318`); meta 8 to meta 9 at 16000 RF, redstone 4000 mB (`#325`); meta 10 to meta 11 at 16000 RF, TFFluids.fluidEnder 1000 mB, gated by `recipe[11]` (`#333`).

Textures (`#func_149651_a` 200-230; `#func_149691_a` 139-145): side code 6 returns the inner icon and 7 the centre icon (`getInnerIcon`, `getCenterIcon`, 173-197, not read: the per-meta mapping is UNSURE); other sides use `getFrameIcon` (147-171). Machine metas 0-3 use `Machine_Frame_Bottom` (side 0), `Machine_Frame_Top` (side 1), `Machine_Frame_Side` (others). Cells: `thermalexpansion:cell/Cell_Basic`, `Cell_Hardened`, `Cell_Reinforced` (metas 6-7), `Cell_Resonant` (8-9). Tesseract (10-11): `thermalexpansion:tesseract/Tesseract`. Illuminator (12): `thermalexpansion:light/Illuminator_Frame`. Centres: `FrameCenter0`-`12` names (tin, electrum, signalum, enderium storage textures for 0-3; cell solid 4-5; redstone fluid 7, 9; ender fluid 11). `BlockFrame#dismantleBlock` (232-250) and `canDismantle` not read.

### BlockGlass (hardened glass, `thermalexpansion.glass`, 2 metas)

Hardness 3.0, resistance 200.0 (`BlockGlass()`), sound glass (`Block.field_149778_k`). Meta 0 = hardened glass; meta 1 = illuminated hardened glass (`getLightValue` 15 when meta 1, else 0). Two textures (`BlockGlass#TEXTURE`): `thermalexpansion:glass/Glass_Hardened` (meta 0), `Glass_Hardened_Lumium` (meta 1), same texture on every side (`#func_149691_a` 103-105, `#func_149651_a` 108-111). Creative list `#func_149666_a` (47-51), `dismantleBlock` (113-131) not read.

`BlockGlass#initialize` (141-148): meta 0 `glassHardened`, meta 1 `glassHardenedIlluminated` (both via `ItemHelper.registerWithHandlers`), ore dictionary `blockGlassHardened`. Note: line 146 registers the illuminated stack (meta 1) under `blockGlassHardened`, not meta 0; this is what the code says. `BlockGlass#postInit` (150-152) is empty.

Recipes: none in `BlockGlass`. Hardened glass comes from the induction smelter (`#addAlloyRecipe`, see Smelter section): 1 dustLead or ingotLead + 4 dustObsidian gives 2 glassHardened; 1 dustLumium or ingotLumium + 4 dustObsidian gives 2 glassHardenedIlluminated, all at 4000 RF.

### BlockRockwool (`thermalexpansion.rockwool`, 16 metas)

Hardness 0.8, resistance 10.0, sound `Block.field_149775_l` (cloth), material map colour `MapColor.field_151659_e`. 16 metas, one per dye colour (`func_149666_a` lists 0-15); `func_149691_a` uses the vanilla wool icon (`Blocks.field_150325_L`). Default meta `BlockRockwool.DEFAULT_META = 8`. `func_149651_a` (52-53) loads no textures. `recolourBlock` (55-58) changes the colour (meta), not read in full.

Recipes (`BlockRockwool#postInit`, 75-85):
- Furnace: TEItems.slag smelts to rockwool meta 8 (DEFAULT_META), 0.0 xp (`GameRegistry.addSmelting`, `#76`).
- Recolour, for each meta 0-15 (`#78-82`): 8 rockwool (`#` = this block, any meta: UNSURE if the meta is checked) + 1 dye (`Items.field_151100_aR`, meta `15 - colour`) in a ring (`###` / `#D#` / `###`) gives 8 rockwool of meta = colour.

### Air blocks (`BlockAir*`, invisible)

Base `BlockAirBase(Material)` (20-25): zero bounds (`setBlockBounds` 0), calls `func_149649_H` (UNSURE what) and `func_149658_d("glowstone")` (UNSURE: probably the texture name). Properties: `isAir` true (35-37); not opaque (`func_149662_c` false, 39-41), not a normal cube (`func_149721_r` false, 43-45), no full opaque cube (`func_149686_d` false, 51-53); `isReplaceable` true (47-49); collision box null (`func_149668_a` 27-29, so the player walks through); drops `NO_DROP` (62-64); no icons (59-60); random tick empty (55-56).

- `BlockAirBarrier` (7-9, material `BlockAirBase.materialBarrier`): random tick empty (12-13). Nothing else read.
- `BlockAirLight` (12-14): light level = metadata (`getLightValue` returns `getMetadata`, 16-18). Random tick (22-39) not read.
- `BlockAirSignal` (15-20, implements `IRedNetOutputNode`): weak redstone power = metadata (`func_149709_b` 22-24). RedNet connection and output (`getConnectionType` 50-52, `getOutputValues` 55-57, `getOutputValue` 60-62) and random tick (32-47) not read.
- `BlockAirForce` (15-18): on entity contact (`func_149670_a` 20-30): an `EntityFX` on the client, or a player on the server, gets fall damage absorbed on the server (`absorbFallDamage`, 32-38, not read). Any other entity on the server is pushed out along `ForgeDirection.getOrientation(meta ^ 1)` by 0.1 (`repositionEntity` 40-97, not read; `clampOffset` 99-104, not read).

Not read: who places these blocks (their source is not in the TE block registry lines read so far), their hardness and drops in `TEBlocks`.

## Thermal Expansion tools (`item/tool`)

Energy tools extend `ItemEnergyContainerBase` (IEnergyContainerItem); wrench and multimeter extend `ItemToolBase` / `ItemBase`.

Energy tools (`ItemEnergyContainerBase` 14-119): class defaults `maxEnergy` 80000 RF, `maxTransfer` 160, `energyPerUse` 400 (15-17). `setEnergyParameters` (23-28) is never called in the TE dump, so the defaults hold for the tools that do not shadow the field. The bar's max damage is `1 + maxEnergy` (`getMaxDamage` 58-60). Extract takes `min(request, stored)` (`extractEnergy` 77-90).

Registration: `TEItems#preInit` 81-91 builds wrench, battle wrench (Invar material, 82), multimeter, igniter, chiller, pump, transfuser; the recipes in `TEItems#postInit` 158-196 are gated by `enableBattleWrench`, `enableIgniter`, `enableChiller`, `enablePump`, `enableTransfuser` (static flags, TEItems 25-29); the items exist even when their recipe is off.

#### Wrench (`ItemWrench` 29-33 ctor, `onItemUseFirst` 50-85)

- No energy. The ctor sets no max stack or damage; the durability comes from `ItemToolBase` (not read): UNSURE.
- Right-click a block, on the server: sneak on an `IDismantleable` that `canDismantle` → `dismantleBlock(..., false)`, returns true. A vanilla-rotatable block (`BlockHelper.canRotate`) → rotated (sneak: alternate rotation `rotateVanillaBlockAlt`), sound pitch 0.6 when sneaking, 0.8 otherwise. Else, not sneaking and `block.rotateBlock(side)` → arm swing.
- Implements `IToolHammer`; `canWrench`/`wrenchUsed` (`ItemWrench` 104-109) not read.

#### Battle wrench (`ItemWrenchBattle` 26-32, 38-43, 45-80)

- Registered `tool.battleWrenchInvar` (`preInit` 82-83, Invar tool material `Equipment.Invar.TOOL_MATERIAL`, repair ingotInvar) and as `toolBattleWrench` (`initialize` 102). Durability: from the material (its value not read: UNSURE).
- Hit an entity: 1 durability (`func_77972_a(1, attacker)`, line 39), and the attacker's yaw turns +90 degrees (40-41).
- Block right-click: same as the wrench (45-80). No energy.

#### Multimeter (`ItemMultimeter` 24-28, 55-137)

- Items: `tool.meter` meta 0 "multimeter" (`toolMultimeter`), meta 1 "debugger" (`toolDebugger`, `initialize` 103-104). Max stack 1 (`func_77625_d(1)`, line 26). No energy.
- Meta 0, server, right-click: sneak on `IBlockConfigGui` → opens its config GUI; `IBlockInfo` → info lines to chat; `ITileInfo` tile → tile info lines to chat (not verbose). The client returns true for config/info blocks and for `ITileInfo` tiles.
- Meta 1 (debugger; no recipe in `TEItems#postInit`): sneak + `IBlockDebug` → `debugBlock`; `IBlockInfo` → verbose info lines, first line `-Client-` or `-Server-`; `ITileInfo` → tile info, verbose when sneaking.

#### Igniter (`ItemIgniter` 19-72)

- Range 32 (`range`, line 19); sneak uses the reach ray (its overload not read). Sound `fire.ignite`. Energy: `super.energyPerUse` = 400 RF, taken only when something changed, and not in creative. With less than 400 RF it does nothing.
- Effects, server: a TNT block is removed and lit by `BlockTNT#func_150114_a` (igniter = the player); creepers in the adjacent box are ignited (`EntityCreeper#func_146079_cb`, name UNSURE); otherwise, if the adjacent block is air or replaceable, the fire block `field_150480_ab` is placed.

#### Chiller (`ItemChiller` 20-75)

- Range 32; sneak uses the reach ray. Energy: 400 RF per change (`super.energyPerUse`), creative exempt; below 400 RF it does nothing.
- Living entities in the adjacent box: extinguished with `func_70066_B` (name UNSURE).
- Otherwise the hit block: water at meta 0 → ice (`field_150432_aD`, name UNSURE); lava at meta 0 → obsidian (`field_150343_Z`); anything else, including flowing liquid → snow layer `field_150431_aC` on the adjacent block if it can be placed there (not when the hit block is already a snow layer).

#### Miner (`ItemMiner` 16-143)

- Not built by `TEItems#preInit` or `initialize`: whether it is registered anywhere else is UNSURE. The class has its own `energyPerUse = 1` (line 16, shadows the base 400) and `range = 128` (line 17).
- Hold right-click (use action `bow`, max 72000 ticks, 34-40). After 20 ticks held (`onUsingTick` 23-32), each server tick runs `doBeam` and takes 1 RF (not creative). With no energy, `doBeam` stops the use (70-75).
- `doBeam` ray: 128 blocks. It breaks a 3x3 patch perpendicular to the hit face: faces 0/1 (bottom/top): x-1..x+1 by z-1..z+1 at the hit y; faces 2/3: x-1..x+1 by y-1..y+1 at the hit z; faces 4/5: y-1..y+1 by z-1..z+1 at the hit x. A block is broken only if its hardness is above -1 (`func_149737_a` > -1, so unbreakables are skipped), with `BlockHelper.breakBlock(..., 0, true, false)` (argument meaning UNSURE). Drops spawn as item entities at the hit position with pickup delay 10 (`field_145804_b` = 10, line 137).
- A single click only starts the use (`doItemUse` 61-68, returns false).

#### Transfuser (`ItemTransfuser` 29-41, 48-96)

- No energy of its own (no `extractEnergy` in its code). `tool.transfuser` (preInit 88, initialize 108). Two modes (`ItemToolBase` `getMode`, UNSURE names for the mode constants beyond 0 and 1).
- Mode 0 (extract): an `IEnergyProvider` on the clicked side gives up to 100000 RF (the UNKNOWN side if the clicked side gives 0), which charges the energy items in the player's inventory (`chargeEnergyContainerItems` 115-127, not read).
- Mode 1 (transfer): the first energy container item in the inventory (`findTransferContainerItem` 98-113, not read) gives up to 100000 RF to an `IEnergyReceiver` on the clicked side.
- The ray uses `mode == 0` as its boolean (meaning UNSURE).

#### Pump

- `ItemPump` (`tool.pump`, preInit 87, initialize 107). Its use (`doItemUse` 58-191) is not read: UNSURE.

Not read: `ItemToolBase` (durability, modes, tooltips), `ItemMultimeter#func_77624_a`, `ItemWrench#canWrench`, `BlockHelper` helpers, `ItemEnergyContainerBase#receiveEnergy` (62-75), `ItemPump`, `ItemMiner` registration, `Equipment.Invar.TOOL_MATERIAL` values.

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

### Smelter (induction smelter, `SmelterManager#addDefaultRecipes`, 88-183)

Recipe = (in1, in2) to (out1, out2) with a chance (percent, for out2) and energy (RF). Call order (`addTERecipe#251`, `addRecipe#263`): `addRecipe(energy, in1, in2, out1, out2, chance, overwrite)`. Overloads without a chance use 100 (`addRecipe#435`) or 0 when there is no out2 (`addRecipe#427`, `addAlloyRecipe#389`). Overwrite is off, so the first recipe for a pair wins (`recipeExists`, `allowOverwrite` false). Energy default `DEFAULT_ENERGY` 3200 (field). Reverse lookup: `isRecipeReversed#42`.

Flux (`addFlux#279`, `isItemFlux#80`): `blockSand` (Ex field_150354_m), `blockSoulSand` (Ex field_150425_aM), `TEItems.slagRich`, `TFItems.crystalCinnabar`, `TFItems.dustPyrotheum`. Only these fill the flux slot.

Hand-written defaults (lines 94-103):

| energy | in1 | in2 | out1 | out2 | chance % |
|---|---|---|---|---|---|
| 4000 | Ex field_150347_e x2 (cobble) | blockSand | Ex field_150417_aV x1 | slag | 100 |
| 4000 | Ex field_150450_ax | blockSand | Ex field_150451_bX | slagRich | 50 |
| 4000 | Ex field_150424_aL x4 | blockSoulSand | Ex field_150385_bj x2 | dustSulfur | 25 |
| 4000 | Ex field_150449_bY | blockSoulSand | Ex field_150371_ca | slagRich | 25 |
| 4000 | dustLead x1 | dustObsidian x4 | glassHardened x2 | none | 0 (alloy) |
| 4000 | ingotLead x1 | dustObsidian x4 | glassHardened x2 | none | 0 (alloy) |
| 4000 | dustLumium x1 | dustObsidian x4 | glassHardenedIlluminated x2 | none | 0 (alloy) |
| 4000 | ingotLumium x1 | dustObsidian x4 | glassHardenedIlluminated x2 | none | 0 (alloy) |

Ore names in the default list are the OreDictionary names of the ore; `glassHardened` is `BlockGlass.glassHardened` meta 0, `glassHardenedIlluminated` the meta 1 block (see BlockGlass). Vanilla codes are `Ex` per the notation above.

Alloys (`addAlloyRecipe#381`, no out2, chance 0, energy as given; first name listed is the first input):

| energy | in1 | in2 | out |
|---|---|---|---|
| 1600 | dustSilver x1 | dustGold x1 | TFItems.ingotElectrum x2 |
| 2400 | ingotSilver x1 | ingotGold x1 | TFItems.ingotElectrum x2 |
| 1600 | dustNickel x1 | dustIron x2 | TFItems.ingotInvar x3 |
| 2400 | ingotNickel x1 | ingotIron x2 | TFItems.ingotInvar x3 |
| 1600 | dustTin x1 | dustCopper x3 | TFItems.ingotBronze x4 |
| 2400 | ingotTin x1 | ingotCopper x3 | TFItems.ingotBronze x4 |

Ore and dust rule (`addDefaultOreDictionaryRecipe#283`, args ore, dust, ingot, secondary, c1, c2, c3; the 4-arg form uses c1 5, c2 75, c3 25; gold uses c1 20, nickel c1 15, `#105`, `#110`). Each ore gives four recipes (`addOreToIngotRecipe#359`):

| recipe | energy | in1 | in2 | out1 | out2 | chance |
|---|---|---|---|---|---|---|
| 1 | 3200 | ore x1 | blockSand | ingot x2 | slagRich | c1 (5; gold 20; nickel 15) |
| 2 | 4000 | ore x1 | slagRich | ingot x3 | slag | c2 (75) |
| 3 | 4000 | ore x1 | dustPyrotheum | ingot x2 | slagRich | min(60, 3 x c1) (15; gold 60; nickel 45) |
| 4 | 4000 | ore x1 | crystalCinnabar | ingot x3 | secondary ingot x1 (if one) | 100; without a secondary: out2 slagRich, chance 75 |

Dust rule (`addDustToIngotRecipe#374`, energy 800): dust x2 + blockSand gives ingot x2 + slag, chance c3 (25).

Ores and dusts (`#104-114`): iron (secondary TFItems.ingotNickel), gold (no secondary, c1 20, c3 25 and c2 75), copper (secondary ingotGold), tin (secondary ingotIron), silver (secondary ingotLead), lead (secondary ingotSilver), nickel (secondary ingotPlatinum, c1 15), platinum (ore only, default 5/75/25). Electrum, invar and bronze have a dust recipe only (`#112-114`, `addDustToIngot`, ingot x2 from dust x2).

Recycle rule (`addRecycleRecipe#443`, energy as given): sand + item gives ingot x count + slag, chance `count x 5 + 5` (as coded; values over 100 are not clamped here, UNSURE how the machine treats them). Energy 5000 unless noted.

| recycled item | ingot | count |
|---|---|---|
| Ex field_151139_aw | iron ingot (Ex field_151042_j) | 6 |
| Ex field_151133_ar (bucket) | iron ingot | 3 |
| Ex field_151066_bu | iron ingot | 7 |
| Ex field_150438_bZ | iron ingot | 5 |
| Ex field_150411_aY x8 | iron ingot | 3 |
| Ex field_150443_bT | iron ingot | 2 |
| Ex field_151040_l | iron ingot | 2 |
| Ex field_151035_b | iron ingot | 3 |
| Ex field_151036_c | iron ingot | 3 |
| Ex field_151037_a | iron ingot | 1 |
| Ex field_151019_K | iron ingot | 2 |
| Ex field_151028_Y | iron ingot | 5 |
| Ex field_151030_Z | iron ingot | 8 |
| Ex field_151165_aa | iron ingot | 7 |
| Ex field_151167_ab | iron ingot | 4 |
| Ex field_150467_bQ meta 0 | iron ingot | 31 at energy 7400 (chance 160 as coded) |
| Ex field_150467_bQ meta 1 | iron ingot | 22 at energy 6200 (chance 115 as coded) |
| Ex field_150467_bQ meta 2 | iron ingot | 13 at energy 5000 (chance 70 as coded) |
| Ex field_150445_bS | gold ingot | 2 |
| Ex field_151010_B | gold ingot | 2 |
| Ex field_151005_D | gold ingot | 3 |
| Ex field_151006_E | gold ingot | 3 |
| Ex field_151011_C | gold ingot | 1 |
| Ex field_151013_M | gold ingot | 2 |
| Ex field_151169_ag | gold ingot | 5 |
| Ex field_151171_ah | gold ingot | 8 |
| Ex field_151149_ai | gold ingot | 7 |
| Ex field_151151_aj | gold ingot | 4 |

Gold hand recipe (`#148`, energy 5000): sand + Ex field_151113_aN gives gold ingot x4 + slagRich, chance 10.

Tools (`#160-166`, `#168-183`): for vanilla iron and gold equipment (ingot `ingotIron` / `ingotGold`): bow 2, fishing rod 2, shears 2, sickle 3. For each ThermalFoundation `Equipment` (ingot `ingot<Name>`): sword 2, pickaxe 3, axe 3, shovel 1, hoe 2, helmet 5, plate 8, legs 7, boots 4, bow 2, fishing rod 2, shears 2, sickle 3 (all energy 5000).

Not read: `SmelterManager#addTERecipe` defaults beyond these lines; the `blastList` (line 40) and the rest of the class (lines 184-578) are not read.

### Transposer (`TransposerManager#addDefaultRecipes`, 64-121)

Two maps: fill (item + fluid to item, `recipeMapFill`) and extraction (item to fluid + item, `recipeMapExtraction`). Energy default `DEFAULT_ENERGY` 1600 (field). Fill chance is always 100 (`addFillRecipe#210`, `addTEFillRecipe#167`). Calls: `addFillRecipe(energy, in, out, fluid, reversible)` (`#255`) and `addTEFillRecipe(energy, in, out, fluid, reversible)` (`#165`). Reversible adds the extraction (out to in + fluid) at the same energy (`#213`, `#171`). Config keys: `RecipeManagers.Transposer.Recipes.<name>` (`#65-70`).

Config-gated recipes (fluid mB):

| config (default) | energy | in | fluid | out | reversible |
|---|---|---|---|---|---|
| MossyCobblestone (true) | 8000 | Ex field_150347_e | water 250 | Ex field_150341_Y | no |
| MossyStoneBrick (true) | 8000 | Ex field_150417_aV meta 0 | water 250 | Ex field_150417_aV meta 1 | no |
| EndStone (true) | 8000 | Ex field_150322_A | TFFluids.fluidEnder 250 | Ex field_150377_bs | no |
| PackedIce (true) | 8000 | Ex field_150432_aD | TFFluids.fluidCryotheum 250 | Ex field_150403_cj | no |
| NetherBrick (false) | 4000 | Ex field_151118_aC | lava 250 | Ex field_151130_bT | no |

Always on (`#93-97`):

| energy | in | fluid | out | reversible |
|---|---|---|---|---|
| 4000 | Ex field_151114_aO | TFFluids.fluidRedstone 200 | Ex field_151065_br | no |
| 4000 | Ex field_151126_ay (snowball) | redstone 200 | TFItems.dustBlizz x1 | no |
| 4000 | Ex field_150354_m (sand) | redstone 200 | TFItems.dustBlitz | no |
| 4000 | TFItems.dustObsidian x1 | redstone 200 | TFItems.dustBasalz x1 | no |

Buckets (`#101-120`): empty bucket (Ex field_151133_ar) in, filled bucket out, fluid 1000 mB, energy 800, reversible yes (so the filled bucket also gives its fluid back as an extraction): redstone (TFItems.bucketRedstone), glowstone, ender, pyrotheum, cryotheum, aerotheum, petrotheum, coal (TFItems.bucket*).

Not read: `TransposerManager` lines 122-362 (the other add methods, `addDefaultRecipes` does not call them).

### Dynamo fuels and coolants (`FuelManager#parseFuels`, 60-114)

Config file `1.7.10R4.1.5` (`configFuels`), categories `Fuels.Magmatic`, `Fuels.Compression`, `Fuels.Reactant`, `Coolants`. Each entry is a fluid name and a number (the number is the fuel's value, unit UNSURE: its meaning is in `TileDynamo*.addFuel`, not read). Any extra key in a category is added too (`getCategoryKeys`, lowercased). Fluid names not registered are skipped (`addMagmaticFuel#20` etc. return false).

| dynamo | fluid (default value) |
|---|---|
| Magmatic (`Fuels.Magmatic`) | lava (180000), pyrotheum (2000000) |
| Compression (`Fuels.Compression`) | coal (1000000), biofuel (500000), bioethanol (500000), fuel (1500000), oil (150000) |
| Reactant (`Fuels.Reactant`) | redstone (600000), glowstone (750000), mobessence (500000), sewage (12000), sludge (12000), seedoil (250000), biomass (450000), creosote (200000) |
| Coolant (`Coolants`, used by the Compression Dynamo only) | water (400000), cryotheum (4000000), ice (2000000) |

Reactant dynamo also takes items as reactants (`FuelManager#addReactant#52`, `TileDynamoReactant.addReactant`, value not read). Config is written by `cleanUp(true, false)` (`#113`).

Not read: the `TileDynamo*` classes (fuel rates, output RF per tick, coolant effect on the Compression Dynamo), and the reactant item list.

## Ore generation (ThermalFoundation, a JSON resource in the jar, not Java)

Source: `assets/thermalfoundation/world/ThermalFoundation-Ores.json` in `ThermalFoundation-[1.7.10]1.2.6-118.jar` (read from the jar, nothing extracted). Ore block `ThermalFoundation:Ore`, metas from `BlockOre#NAMES` (line 22): copper 0, tin 1, silver 2, lead 3, nickel 4, platinum 5, mithril 6 (`BlockOre#preInit:80` for mithril).

Every entry uses `"template": "uniform"`, `"biomeRestriction": "none"`, `"biomes": ["all"]`, `"retrogen": "true"`, `"dimensionRestriction": "blacklist"` with dimensions -1 and 1 (no Nether, no End). The keys are read as: `numClusters` = veins per chunk, `clusterSize` = blocks per vein, `minHeight`/`maxHeight` = y range. The loader that reads these keys is not in these dumps: the meaning of `uniform` and `sparse-cluster` is UNSURE.

| entry | block (meta, weight) | veins per chunk (`numClusters`) | vein size (`clusterSize`) | y range |
|---|---|---|---|---|
| copper | Ore meta 0 | 10 | 8 | 40-75 |
| copperHigh | Ore meta 0 | 8 | 8 | 48-96 (second copper layer) |
| tin | Ore meta 1 | 8 | 8 | 20-55 |
| silver | Ore meta 2 (80), meta 3 (20) | 6 | 8 | 5-30 |
| lead | Ore meta 3 (90), meta 2 (10) | 8 | 8 | 10-35 |
| nickel | Ore meta 4 | 3 | 4 | 5-20 |
| platinum | Ore meta 5 (80), meta 4 (20); generator `sparse-cluster` | 1 | 3 | 5-30 |
| mithril | none | none | none | none: no entry, so no natural mithril ore (JSON read; the loader is UNSURE) |

Note: the silver and lead entries each list the other's ore at a minority weight, as written in the JSON. Platinum's and nickel's weights are as written; the reason is not read.

## Crafting recipes (ThermalExpansion, `TEItems#postInit` 151-325)

Shapes are rows of the 3x3 grid, space = empty. `ingotIron` etc. are ore-dictionary names. Vanilla items are shown by their obfuscated field (`Items.field_...`); their name is inferred from the role in the recipe and marked UNSURE where not certain.

### Tools (`TEItems#postInit`)

| item | shape | ingredients | line | notes |
|---|---|---|---|---|
| toolWrench | `I I` / ` T ` / ` I ` | I ingotIron, T ingotTin | 152 | always |
| toolMultimeter | `C C` / `LPL` / ` G ` | C ingotCopper, L ingotLead, P powerCoilElectrum, G gearElectrum | 155 | always |
| toolBattleWrench | `I I` / ` G ` / ` W ` | I ingotInvar, G gearInvar, W toolWrench | 160 | only if `enableBattleWrench` |
| toolIgniter | ` R ` / `IXI` / ` G ` | I ingotIron, R dustRedstone, X capacitorBasic, G vanilla `field_151145_ak` (flint, per the Pulverizer comment at `BlockMachine#postInit` 301) | 167 | only if `enableIgniter` |
| toolChiller | ` R ` / `IXI` / ` G ` | I ingotIron, R dustRedstone, X capacitorBasic, G vanilla `field_151126_ay` (UNSURE) | 175 | only if `enableChiller` |
| toolPump | `RR ` / `RGI` / ` XY` | I ingotInvar, R dustRedstone, X capacitorBasic, Y vanilla `field_151133_ar` (UNSURE, bucket?), G gearBronze | 184 | only if `enablePump` |
| toolTransfuser | `RR ` / `RGI` / ` IY` | I ingotInvar, R dustRedstone, X ingotSignalum, Y powerCoilElectrum, G gearElectrum | 193 | only if `enableTransfuser` |

### Capacitors (`TEItems#postInit`)

| item | shape / type | ingredients | line |
|---|---|---|---|
| capacitorPotato | shapeless, 2 alternatives | vanilla `field_151174_bG` or vanilla `field_151170_bI` (potato types, inferred), dustRedstone, nuggetLead | 199-200 |
| capacitorBasic | `" R "` / `IXI` / `RYR` | I ingotLead, R dustRedstone, X ingotCopper, Y dustSulfur | 206 |
| capacitorHardened | upgrade (`RecipeUpgrade`) `" R "` / `IXI` / `RYR` | I ingotInvar, R dustRedstone, X capacitorBasic, Y ingotTin | 214 |
| capacitorReinforced | upgrade, same shape | I ingotElectrum, R dustRedstone, X capacitorHardened, Y diamond (`field_151045_i`, per the Pulverizer's diamond option at `BlockMachine#postInit` 302) | 223 |
| capacitorResonant | upgrade, same shape | I ingotEnderium, R dustRedstone, X capacitorReinforced, Y dustPyrotheum | 231 |

Each capacitor recipe is registered only if `ItemCapacitor.ENABLE[<type>]`. Upgrades take the previous tier as X and are `RecipeUpgrade` (the machine/tool keeps its contents; the code is not read).

### Satchels (`TEItems#postInit`)

| item | shape | ingredients | line |
|---|---|---|---|
| satchelBasic | ` Y ` / `IXI` / `Y Y` | I ingotTin, X blockCloth, Y vanilla `field_151116_aA` (string, inferred) OR blockClothRock (two recipes) | 238-241 |
| satchelHardened | upgrade, ` Y ` / `IXI` / `Y Y` | I ingotInvar, X satchelBasic, Y nuggetTin | 246 |
| satchelReinforced | upgrade, same shape | I blockGlassHardened, X satchelHardened, Y nuggetInvar | 251 |
| satchelResonant | upgrade, same shape | I ingotEnderium, X satchelReinforced, Y nuggetElectrum | 257 |
| satchelCreative | no shaped recipe | secure recipe only: `TECraftingHandler.addSecureRecipe` at 261 (`TECraftingHandler#addSecureRecipe` 63-65, not read) | 261 |

Each satchel tier is registered only if `ItemSatchel.enable[<tier>]`. Satchel sizes are not in this section (see the satchel item notes).

### Diagrams, servo, coils, misc (`TEItems#postInit`)

| item | shape / type | ingredients | line |
|---|---|---|---|
| diagramSchematic | shapeless | 2 vanilla `field_151121_aF` (paper, inferred), dyeBlue | 266 |
| diagramRedprint | shapeless | 2 vanilla `field_151121_aF`, dustRedstone | 267 |
| pneumaticServo | ` I ` / `GRG` / ` I ` | R dustRedstone, G blockGlass, I ingotIron | 274 |
| pneumaticServo, alt 1-4 | same shape, I swapped | I ingotSilver / ingotInvar / ingotBronze / ingotSteel, each only if config `General.PneumaticServo.AllowSilver` / `AllowInvar` / `AllowBronze` / `AllowSteel` is true (default false) | 276-298 |
| powerCoilGold | `  R` / ` G ` / `R  ` | R dustRedstone, G ingotGold | 300 |
| powerCoilSilver | `  R` / ` G ` / `R  ` | R dustRedstone, G ingotSilver | 301 |
| powerCoilElectrum | `R  ` / ` G ` / `  R` | R dustRedstone, G ingotElectrum | 302 |
| lock | ` S ` / `SBS` / `SSS` | B ingotBronze, S nuggetSignalum | 303 |
| gunpowder-type item (`field_151016_H`, 2 out) | shapeless, 2 alternatives | 2 dustSaltpeter, dustSulfur, dustCoal or dustCharcoal (name inferred from ingredients) | 305-308 |
| sawdustCompressed | `###` / `# #` / `###` | # dustWood | 311 |
| (unnamed, `field_151119_aD`, 4 out) | shapeless | 2 slag, vanilla `field_150346_d` (dirt, inferred), vanilla `field_151131_as` (UNSURE) | 313 |
| fertilizer (8 out) | shapeless | 2 dustWood, dustSaltpeter, slag | 316 |
| fertilizer (32 out) | shapeless | dustCharcoal, dustSaltpeter, slag | 317 |
| fertilizerRich (8 out) | shapeless | 2 dustWood, dustSaltpeter, slagRich | 319 |
| fertilizerRich (32 out) | shapeless | dustCharcoal, dustSaltpeter, slagRich | 321 |

Smelting: sawdustCompressed smelts to vanilla `field_151044_h` meta 1 (charcoal, inferred), 0.15 XP (`TEItems#postInit` 315).

Gear: `ItemHelper.addGearRecipe` (line 310) makes 2 of vanilla `field_151121_aF` from dustWood around vanilla `field_151131_as` (ItemHelper not read: UNSURE which shape it uses).

Augments, equipment and florbs are registered by calls at 322-324 (`TEAugments#postInit`, `TEEquipment#postInit`, `TEFlorbs#postInit`); their recipes are in the Augments section above and `TEFlorbs#postInit` is not read.

### Machines (`BlockMachine#postInit` 285-439, `TECraftingHandler` 39-65)

Each machine's recipe is a `RecipeMachine` passed to `NEIRecipeWrapper.addMachineRecipe` (whether it is also an in-game crafting recipe is UNSURE: `NEIRecipeWrapper` not read). Only the types with `enable[<type>]` are added. Common shape for all 12 (`BlockMachine#postInit` 294 etc.), with `defaultAugments` as the augment set:

    row 1: " X "    X = top centre
    row 2: "YCY"    C = thermalexpansion:machineFrame (a name string, the frame item), Y = sides
    row 3: "IPI"    I = casing, P = powerCoilGold (or pneumaticServo where stated)

Casing I: `thermalexpansion:machineCopper` (var2) or `thermalexpansion:machineInvar` (var3), as listed.

| machine (`enable[...]`) | I casing | P | X | Y | line |
|---|---|---|---|---|---|
| Furnace | copper | powerCoilGold | dustRedstone | vanilla `field_150336_V` (UNSURE, brick block?) | 294 |
| Pulverizer | copper | powerCoilGold | vanilla `field_150331_J` (UNSURE) | diamond (`field_151045_i`) if config `Machine.Pulverizer.RequireDiamonds` is true, else flint (`field_151145_ak`); default false | 302-307 |
| Sawmill | copper | powerCoilGold | vanilla `field_151036_c` (UNSURE) | plankWood | 317 |
| Smelter | invar | powerCoilGold | vanilla `field_151133_ar` (UNSURE) | ingotInvar | 327 |
| Crucible | invar | powerCoilGold | BlockFrame.frameCellBasic | vanilla `field_150385_bj` (UNSURE) | 337 |
| Transposer | copper | powerCoilGold | vanilla `field_151133_ar` (UNSURE) | blockGlass | 347 |
| Precipitator | copper | powerCoilGold | vanilla `field_150331_J` (UNSURE) | ingotInvar | 357 |
| Extruder | copper | pneumaticServo | vanilla `field_150331_J` (UNSURE) | blockGlass | 367 |
| Accumulator | copper | pneumaticServo | vanilla `field_151133_ar` (UNSURE) | blockGlass | 377 |
| Assembler | copper | powerCoilGold | vanilla `field_150486_ae` (UNSURE) | gearTin | 387 |
| Charger | copper | powerCoilGold | BlockFrame.frameCellBasic | powerCoilSilver | 398 |
| Insolator | copper | powerCoilGold | gearLumium | vanilla `field_150346_d` (dirt, inferred) | 409 |

Machine upgrades (`TECraftingHandler#addMachineUpgradeRecipes` 39-61): three `RecipeMachineUpgrade` levels, each `"IGI"` / `" X "` / `"I I"`, X = the previous level of the machine (`RecipeMachineUpgrade.getMachineLevel(block, n)`, level 0 is the base machine):

| to level | I | G | X |
|---|---|---|---|
| 1 | ingotInvar | gearElectrum | level 0 |
| 2 | blockGlassHardened | gearSignalum | level 1 |
| 3 | ingotSilver | gearEnderium | level 2 |

Secure recipe (`TECraftingHandler#addSecureRecipe` 63-65), used for every machine (line 426-437) and for the satchels: `" L "` / `"SXS"` / `" S "`, L = `TEItems.lock`, S = nuggetSignalum, X = the block or item being secured.

Not read: `ItemHelper` shape helpers (`addGearRecipe`, `ShapedRecipe`), `NEIRecipeWrapper` (whether machine recipes also register as crafting), `RecipeMachine` and `RecipeUpgrade` (how the upgrade keeps contents), `RecipeMachineUpgrade.getMachineLevel`, `TEEquipment#postInit`, `TEFlorbs#postInit`, the `BlockFrame` constants.

## Satchels, florbs and diagrams (ThermalExpansion `item`)

### Satchel (`ItemSatchel`)

- Five tiers, `ItemSatchel.Types` (`ItemSatchel:196-202`): CREATIVE 0, BASIC 1, HARDENED 2, REINFORCED 3, RESONANT 4. `NAMES` (line 32) matches.
- Enabled per tier by config (`ItemSatchel` static block 187-194): creative by `Item.Satchel.Creative.Enable`, the others by `Item.Satchel.<Name>.Recipe` (default true). A disabled tier gets no recipe (`TEItems#postInit` 236-259).
- Securable: `Security`/`Satchel.All.Securable` (`ItemSatchel#configure` 48-51), default true (`enableSecurity = true`, line 30).
- Size: `getSizeInventory(stack)` (183-185) returns `CoFHProps.STORAGE_SIZE[getStorageIndex(stack)]`. `getStorageIndex(meta, holdingLevel)` (173-175) is `meta > 0 ? min(meta + holdingLevel, STORAGE_SIZE.length - 1) : 0`, and `getStorageIndex(stack)` (177-181) reads the meta and the enchantment `CoFHEnchantment.holding` level on the stack.
- So the tier is the meta, the holding enchantment adds slots (one index per level, capped), and creative is always index 0.
- The actual slot counts are in `CoFHProps.STORAGE_SIZE`. That class is not in `CoFHLib-[1.7.10]1.2.1-185` (`find` returns nothing) nor in the ThermalExpansion dump: the per-tier counts are UNSURE. The strongbox uses a different index (`TileStrongbox` line 115, `2 * type + enchant`) and is not the satchel.

### Florbs (`ItemFlorb`, `TEFlorbs`)

- Two metas (`ItemFlorb#dropFlorb` 33-41): fluid temperature < 1000 gives meta 0 (`TEFlorbs.florb`), >= 1000 gives meta 1 (`TEFlorbs.florbMagmatic`, the magmatic florb).
- `ItemFlorb#setTag` (24-31): writes the fluid's name into the stack NBT key `Fluid` only if the fluid `canBePlacedInWorld()`. A florb with no fluid is empty.
- `dropFlorb(fluid, world, x, y, z)` (33-41): when a fluid is given, drops the florb as an item with velocity (`CoreUtils.dropItemStackIntoWorldWithVelocity`); a null fluid drops nothing. The caller that breaks or ejects the florb is UNSURE (not read).
- `TEFlorbs#parseFlorbs` (47-74), run from `TEFlorbs#postInit` (42-45): for every registered fluid that can be placed in the world, it adds one florb (meta by temperature, NBT fluid set) to `florbList`. If `enable` and the config `Whitelist.<fluid>` (default true) allow it, it also adds a Transposer fill recipe: energy 1600, fluid 1000 mB, empty florb in, filled florb out (`TransposerManager.addFillRecipe(1600, ...)` 61 and 63).
- Crafting (`parseFlorbs` 69-73): florb x4 = shapeless `dustWood`, `TEItems.slag`, `slimeball`. Magmatic florb x4 = shapeless `dustWood`, slag, slimeball, vanilla `field_151065_br` (UNSURE); or `dustWood`, slag, vanilla `field_151064_bs` (UNSURE).
- The creative listing (`ItemFlorb#func_150895_a`) and the tooltip (`func_77624_a`, 58-94) are not read.

### Diagrams (`ItemDiagram`, `ItemDiagram.Types` 108-112)

- Three types: SCHEMATIC 0, REDPRINT 1, PATTERN 2. Recipes (`TEItems#postInit` 266-267): schematic = shapeless 2 vanilla `field_151121_aF` (paper, inferred) + dyeBlue; redprint = 2 of the same + dustRedstone.
- Right-click in air (`ItemDiagram#func_77659_a` 56-67): sneaking clears the NBT (plays the orb sound if there was data); otherwise it only swings the arm. Nothing else is done there.
- Use on a block (`onItemUseFirst` 73-106): sneaking clears the NBT as above. Only the REDPRINT type does anything (`onItemUseFirst` returns false for other types). On the server, a redprint used on a tile that implements `IPortableData`: the first use with no data copies the tile's data into the stack (`writePortableData`, stored with the tile's `getDataType()` under `Type`; empty data clears the stack); a later use on a tile of the same `Type` pastes the stored data (`readPortableData`). A redprint with data that meets a different type does nothing.
- What the schematic does on a block: nothing in `onItemUseFirst` (it returns false, so the block is used normally). Its use in air is covered above. A schematic is not a copy of a block's data; that is the redprint.
- PATTERN has no branch in `onItemUseFirst` or in right-click: UNSURE what it is for.

Not read: `ItemFlorb#func_77659_a` (right-click), `ItemFlorb#func_77624_a` tooltip, `ItemDiagram#func_77624_a` tooltip, the `IPortableData` implementers (which tiles use it), `CoreUtils`, `CoFHProps.STORAGE_SIZE` values (not in these dumps; the CoFHCore jar in `assets/agrarian/mods` would hold it, not read).

## Not read yet

- Smelter: `SmelterManager` lines 184-578 beyond the defaults (`blastList`, lookups, other add methods); `addOreToIngotRecipe`/`addDustToIngotRecipe` are read. Transposer: `TransposerManager` 122-362 (other add methods). Insolator `addDefaultRecipe#227-239` argument meaning, Sawmill rows (values read only partially).
- Dynamo fuel rates and coolant effects (`TileDynamoMagmatic`, `TileDynamoCompression`, `TileDynamoReactant`, not read); reactant item list.
- ItemBase (not in these dumps): stack size, addOreDictItem's third argument, icon names.
- TFFluids `BlockFluid*` effect on touch; fluid textures.
- ThermalFoundation `Equipment` icon texture details beyond the above.
- Still open: ItemSatchel slot counts (`CoFHProps.STORAGE_SIZE` is in no dump read); ItemCapacitor tooltip and creative list; ItemAugment tooltip and stack size; BlockFrame `getInnerIcon`, `getCenterIcon`, `dismantleBlock`; BlockAirSignal RedNet; BlockAirForce helpers; the machines that read the augment tables; `TECraftingHandler#addMachineRecipes`, `NEIRecipeWrapper` (whether machine recipes are also in-game crafting); `ItemFlorb#func_77659_a` and tooltips; the magmatic florb's second and third ingredients (`field_151065_br`, `field_151064_bs`); `ItemPump` use; `ItemToolBase` durability and modes; whether `ItemMiner` is registered at all.
- Old `thermalexpansion` tree: not read.
