# Thaumcraft 4.2.3.5 - Part D: recipes (behaviour spec, partial)

Source: `thaumcraft\common\config\ConfigRecipes.java` (4102 lines). Read so far: `init` (38-51), compound (53-263 in part), arcane (748-1200 in part), infusion wand section (2609-2760 in part), normal (3781-4054), smelting (4056-4083), helpers (4085-4101). Not yet read: alchemy (265-746), arcane 1200-2338, infusion enchantments (2340-2607), infusion 2760-3779. Those are unverified in this part.

## Rules

- `init()` order: wand cap and rod set on the basic wand, then smelting, normal, arcane, infusion, infusion enchantment, alchemy, compound. Three custom shapeless/shaped recipe classes are registered with the recipe sorter: shapeless-NBT-ore (after shapeless-ore), robe armour dye (after it), void robe armour dye (after robe dye).
- Shaped: `GameRegistry.addShapedRecipe`, or ore-dictionary `oreDictRecipe` (`ShapedOreRecipe`, any stack of the ore name). Shapeless: `addShapelessRecipe`, `shapelessOreDictRecipe`, or `shapelessNBTOreRecipe` (matches the ore name and keeps the item's NBT; used for essentia jar labels).
- Keyed recipes are stored in `ConfigResearch.recipes` under a research key (the key lists below). A key with no research entry is a plain game recipe.
- Arcane worktable recipe: `ThaumcraftApi.addArcaneCraftingRecipe(research, output, vis AspectList, rows..., char/stack pairs...)`. The vis list is what one craft costs. The recipe is locked behind its research key (unverified that the table refuses it without research; the key mechanism implies it).
- Crucible: `ConfigResearch` entry "Crucible" holds the catalyst (a Bucket-class vanilla item, unverified name) and the crucible block's research rule (see the crucible section, not yet read).
- Infusion: `ThaumcraftApi.addInfusionCraftingRecipe(research, output, instability, AspectList, centre, components[])`. Instability is the number after the output. The AspectList is the essentia that the altar draws. Components are the items placed around the centre.
- Special recipes (wand assembling by research keys "WandBasic", "WandCapIron", the Thaumonomicon/ArcTable/ResTable/Crucible/InfernalFurnace/InfusionAltar/NodeJar entries built as lists of `(vis, w, h, d, parts)` for the research-table preview) are not craft recipes; they are multiblock or item preview entries.
- Wand cap and rod costs: infusion cost of the wand caps and rods comes from `WandCap.caps.get(name).getCraftCost()` and `WandRod.rods.get(name).getCraftCost()` (the cost value of each cap/rod, read from the wand part tables; the numeric costs are in the wand part, not in this file). Aspect amounts are the cost times 2 for the primary, times 1 for the secondary, and a fixed aspect for the third. Unverified: exact numbers per cap/rod.

## Item subtype names used

ItemResource (`thaumcraft:resource`, meta: name): 0 Alumentum, 1 Nitor, 2 Thaumium ingot, 3 Quicksilver, 4 Tallow, 5 Brain, 6 Amber, 7 Cloth, 8 Filter, 9 Knowledge fragment, 10 Mirror glass, 11 Taint slime, 12 Taint tendril, 13 Label (essentia jar label; aspect in NBT), 14 Dust, 15 Charm, 16 Void ingot, 17 Void seed, 18 Coin.

ItemShard (`thaumcraft:shard`): meta 0-5 are the six primal aspect shards (order as in the aspect table; the exact aspect per meta is unverified here), meta 6 is the balanced shard, meta 32767 means any shard.

ItemNugget meta names: unverified in this part (used as: 0 Iron, 1 Copper, 2 Tin, 3 Silver, 4 Lead, 5 Cinnabar, 6 Thaumium, 7 Void, 16 Gold-type (unverified), 17-21 other metal nuggets, 31 Gold-type (unverified)).

## Smelting (`initializeSmelting`), 8 recipes plus 17 bonuses

| input | output | xp |
|---|---|---|
| ore block meta 0 | Quicksilver x1 (resource 3) | 1.0 |
| ore block meta 7 | Amber x1 (resource 6) | 1.0 |
| magical log meta 0 (block, see log subtypes) | coal-class x1 meta 1 (charcoal-class, unverified) | 0.5 |
| nugget 16 | iron ingot x2 | 1.0 |
| nugget 21 | Quicksilver x2 (resource 3) | 1.0 |
| nugget 31 | gold ingot x2 | 1.0 |
| shard meta 6 | Dust x1 (resource 14) | 1.0 |
| Coin (resource 18) | gold nugget x1 | 0.0 |

Note: line 4064 smelts resource 18 (Coin) into a vanilla item with xp 0; read as "coin to gold nugget" (unverified).

Smelting bonuses (`addSmeltingBonus`, extra output when the input is smelted):
- Ore dictionary: oreGold -> gold nugget; oreIron -> iron nugget (nugget 0); oreCinnabar -> nugget 5; oreCopper -> nugget 1; oreTin -> nugget 2; oreSilver -> nugget 3; oreLead -> nugget 4.
- Nugget bonuses: nugget 31 -> gold nugget; nugget 16 -> iron nugget; nugget 21 -> nugget 5; nugget 17 -> nugget 1; nugget 18 -> nugget 2; nugget 19 -> nugget 3; nugget 20 -> nugget 4.
- Raw chicken -> chicken nugget; raw beef -> beef nugget; raw porkchop -> pork nugget; raw fish (any damage) -> fish nugget.

## Normal crafting (`initializeNormalRecipes`), 58 rows

Keys shown in quotes; a blank key is a plain game recipe.

| key | kind | output x count | grid or ingredients | notes |
|---|---|---|---|---|
| (none) | shaped | iron nugget x9 | `#` = iron ingot | block-to-nugget |
| (none) | shaped | Thaumium nugget x9 (nugget 6) | `#` = Thaumium ingot (resource 2) | |
| (none) | shaped | void nugget x9 (nugget 7) | `#` = Void ingot (resource 16) | |
| (none) | ore-dict 3x3 | iron ingot x1 | `###/###/###` = iron nugget | |
| (none) | ore-dict 3x3 | Thaumium ingot x1 (resource 2) | `###/###/###` = nugget 6 | |
| (none) | ore-dict 3x3 | Void ingot x1 (resource 16) | `###/###/###` = nugget 7 | |
| (none) | shaped | nugget 5 x9 (Cinnabar) | `#` = Quicksilver (resource 3) | |
| (none) | ore-dict 3x3 | Void ingot x1 | `###/###/###` = nugget 5 | duplicate-looking row; see oddities |
| MundaneAmulet | ore-dict | bauble blank meta 0 (amulet) x1 | ` S `/`S S`/` I ` (S string, I iron ingot) | |
| MundaneRing | ore-dict | bauble blank meta 1 (ring) x1 | ` N `/`N N`/` N ` (N gold nugget) | |
| MundaneBelt | ore-dict | bauble blank meta 2 (belt) x1 | ` L `/`L L`/` I ` (L leather, I iron ingot) | |
| (none) x4 variants | shapeless | triple meat treat x1 | vanilla base food item + any 3 of beef/chicken/pork/fish nugget | 4 variants |
| (none) | shaped | resource 3 x1 (Quicksilver) | `#` = custom plant meta 2 | |
| (none) | shaped | vanilla item x1 | `#` = custom plant meta 3 | |
| JarLabel | shapeless | label (resource 13) x4 | black dye + 1 vanilla item + 4 of another vanilla item | |
| JarLabel0..N | shapeless NBT | label (resource 13) with aspect NBT | label + phial (essence 1) with 8 of that aspect; one recipe per aspect in the aspect table | the loop |
| JarLabelNull | shapeless | label (resource 13) x1 | label with water-1 NBT | clears aspect |
| WandBasic | ore-dict | basic casting wand | `  I`/` S `/`I  ` (I iron wand cap meta 0, S stick) | cap iron, rod wood |
| WandCapIron | ore-dict | iron wand cap (wand cap meta 0) x1 | `NNN`/`N N` (nugget iron) | |
| KnowFrag | shaped | research notes meta 42 x1 | 3x3 of knowledge fragment (resource 9) | |
| PlankGreatwood | shaped | greatwood planks (wooden device meta 6) x4 | `W` = greatwood log (magical log meta 0) | |
| PlankSilverwood | shaped | silverwood planks (wooden device meta 7) x4 | `W` = silverwood log (magical log meta 1) | |
| (none) | shaped | greatwood stairs (meta 0) x4 | `K  /KK /KKK` = greatwood planks | |
| (none) | shaped | silverwood stairs (meta 0) x4 | same shape, silverwood planks | |
| (none) | shaped | greatwood slab (wood slab meta 0) x6 | `KKK` | |
| (none) | shaped | silverwood slab (wood slab meta 1) x6 | `KKK` | |
| BlockFlesh | shaped | taint block meta 2 x1 | 3x3 rotten flesh | |
| BlockThaumium | ore-dict | cosmetic solid meta 4 (thaumium block) x1 | 3x3 ingotThaumium | |
| (none) | shaped | Thaumium ingot x9 (resource 2) | `K` = thaumium block | |
| BlockTallow | shaped | cosmetic solid meta 5 (tallow block) x1 | 3x3 tallow (resource 4) | |
| (none) | shaped | tallow x9 (resource 4) | `K` = tallow block | |
| Clusters0..5 | shapeless ore-dict | crystal block meta a x1 | 6 shards of meta a | one per aspect shard |
| Clusters6 | shapeless ore-dict | crystal block meta 6 x1 | shards meta 0,1,2,3,4,5 (one each) | balanced crystal |
| (none) | shaped | opaque cosmetic meta 0 x1 | `##/##` = amber (resource 6) | |
| (none) | shaped | opaque cosmetic meta 1 x4 | `##/##` = opaque meta 0 | |
| (none) | shaped | solid cosmetic meta 1 x4 | `##/##` = vanilla block | |
| (none) | shaped | amber x4 | `#` = opaque meta 0 | |
| (none) | shaped | amber x4 | `#` = opaque meta 1 | |
| Grate | shaped | metal device meta 5 x1 | `#` over `T` (vanilla bars / fence-type blocks) | |
| Phial | shaped | essence meta 0 (phial) x8 | ` C `/`G G`/` G ` (G glass pane, C vanilla item) | |
| Table | ore-dict | arcane table meta 0 x1 | `SSS`/`W W` (S wood slab, W planks) | |
| Scribe1 | shapeless | inkwell x1 | essence meta 0 + vanilla item + black dye | |
| Scribe2 | shapeless | inkwell x1 | vanilla bottle-class + vanilla item + black dye | |
| Scribe3 | shapeless | inkwell x1 | any-damage inkwell + black dye | refill |
| Thaumometer | ore-dict | thaumometer x1 | ` 1 `/`IGI`/` 1 ` (I iron ingot, G glass pane, 1 any shard) | |
| ThaumiumHelm | ore-dict | helmet (Thaumium) | `III/I I` | |
| ThaumiumChest | ore-dict | chestplate (Thaumium) | `I I/III/III` | |
| ThaumiumLegs | ore-dict | leggings (Thaumium) | `III/I I/I I` | |
| ThaumiumBoots | ore-dict | boots (Thaumium) | `I I/I I` | |
| ThaumiumShovel | ore-dict | shovel (Thaumium) | `I/S/S` | |
| ThaumiumPick | ore-dict | pickaxe (Thaumium) | `III/ S / S ` | |
| ThaumiumAxe | ore-dict | axe (Thaumium) | `II/SI/S ` | |
| ThaumiumHoe | ore-dict | hoe (Thaumium) | `II/S /S ` | |
| ThaumiumSword | ore-dict | sword (Thaumium) | `I/I/S` | |
| VoidHelm..VoidSword | ore-dict | void set (9 items, same shapes) | same shapes, ingotVoid | |
| TallowCandle | shaped | candle meta 0 x3 | ` S `/` T `/` T ` (S string, T tallow) | |
| (none) x15 | shapeless | candle meta a x1 (a = 1..15) | candle meta 0 + dye `ConfigAspects.dyes[15 - a]` | colour loop |
| (none) | shapeless | candle meta 0 x1 | vanilla bone-meal-class item meta 15 + any candle | |

Counts: 58 rows above. The first line is the count of the list in the source. Rows with a loop (Clusters, JarLabel per aspect, candle colours) stand for several recipes each.

## Arcane worktable recipes (read: 748-1200 of 2338)

Registered with `addArcaneCraftingRecipe(research, output, vis, shape rows...)`. Vis is the AspectList as written.

| key | research | output x count | grid | vis |
|---|---|---|---|---|
| Banner_0..15 | BANNERS | banner (wooden device meta 8) with colour NBT 0..15 | `WS/WS/WB` (W wool meta a, S stick, B wood slab) | water 5, earth 5 |
| PrimalCharm | BASICARTIFACE | primal charm (resource 15) x1 | `123/ISI/456` (S shard 6, I iron ingot, 1-6 shards 0..5) | earth 25, fire 25, air 25, water 25, order 25, entropy 25 |
| ArcaneDoor | WARDEDARCANA | arcane door item x1 | `TDT/DBD/TDT` (T thaumium ingot, B zombie brain, D greatwood planks) | water 20, order 10, earth 10, fire 5 |
| WardedGlass | WARDEDARCANA | opaque cosmetic meta 2 x8 | `GGG/WBW/GGG` (G glass, B zombie brain, W greatwood planks) | water 5, order 10, earth 5, fire 5 |
| IronKey | WARDEDARCANA | key meta 0 x2 | `NNI/N  ` (I iron ingot, N nugget iron) | water 5, order 5 |
| FluxScrubber | FLUXSCRUB | stone device meta 14 x1 | ` B `/`GOG`/`STS` | water 16, order 16, air 8 |
| GoldKey (only if Config.wardedStone) | WARDEDARCANA | key meta 1 x2 | `NNI/N  ` gold | water 5, order 5 |
| ArcanePressurePlate (only if Config.wardedStone) | WARDEDARCANA | wooden device meta 2 x1 | ` B `/`TDT` | water 20, order 10, fire 5, earth 10 |
| NodeStabilizer | NODESTABILIZER | stone device meta 9 x1 | ` G `/`QPQ`/`SNS` | water 32, earth 32, order 32 |
| NodeTransducer | VISPOWER | stone device meta 11 x1 | `RCR/ISI/RAR` | fire 32, air 32, entropy 32 |
| NodeRelay | VISPOWER | metal device meta 14 x2 | ` I `/`ISI`/` I ` | fire 8, order 8 |
| NodeChargeRelay | VISCHARGERELAY | metal device meta 2 x1 | ` R `/`W W`/`I I` | fire 16, order 16, air 16 |
| FocalManipulator | FOCALMANIPULATION | (multi-line, read to 1040+) | `IQI/SPS/GTG` | fire, air, entropy, earth, water, order 32 each |
| GolemFetter | GOLEMFETTER | cosmetic solid meta 9 x1 | `SSS/IRI/BBB` | earth 5, order 5 |
| ArcaneStone1 | ARCANESTONE | cosmetic solid meta 6 x9 | `SSS/SCS/SSS` (S stone, C shard any) | earth 1, fire 1 |
| ArcaneStone2 | (plain shaped) | cosmetic solid meta 7 x4 | `SS/SS` | (none) |
| ArcaneStone3 | (plain shaped) | arcane stone stairs x4 | `K  /KK /KKK` | (none) |
| ArcaneStone4 | (plain shaped) | stone slab x6 | `KKK` | (none) |
| PaveTravel | PAVETRAVEL | cosmetic solid meta 2 x4 | `SAS/SBS` | earth 10, air 10 |
| ArcaneLamp | ARCANELAMP | metal device meta 7 x1 | ` S `/`IAI`/` N ` | fire 8, air 8, water 4, entropy 4 |
| ArcaneSpa | ARCANESPA | stone device meta 12 x1 | `QIQ/SJS/SPS` | water 16, order 8, earth 4 |
| PaveWard | PAVEWARD | cosmetic solid meta 3 x4 | `SAS/SBS` | fire 10, order 10 |
| Levitator | LEVITATOR | lifter block x1 | `WEW/BNB/WAW` | air 10, earth 5 |
| ArcaneEar | ARCANEEAR | wooden device meta 1 x1 | `GIG/GBG/WRW` | air 10, order 10 |

Coverage: arcane recipes after line 1200 (ArcaneEar onwards, including the remaining ArcaneEar lines and everything to 2338) are not read.

## Infusion altar recipes (read: 2609-2760 of 3779; enchantments 2340-2607 not read)

Format: `addInfusionCraftingRecipe(research, output, instability, AspectList, centre, components)`.

| key | research | output x count | instability | aspects | centre | components |
|---|---|---|---|---|---|---|
| WandCapSilver (only if Config.foundSilverIngot) | CAP_silver | silver wand cap (meta 4) x1 | 4 | energy 2x silver cap cost, aura 1x silver cap cost | wand cap meta 5 | 2 dust |
| WandCapThaumium | CAP_thaumium | thaumium wand cap (meta 2) x1 | 5 | energy 2x, aura 1x (thaumium cost) | wand cap meta 6 | 3 dust |
| WandCapVoid | CAP_void | void wand cap (meta 7) x1 | 8 | energy 2x, void 2x, eldritch 2x, aura 2x (void cost) | wand cap meta 8 | 4 dust |
| WandRodObsidian | ROD_obsidian | obsidian rod (wand rod meta 1) x1 | 3 | earth 2x, magic 1x (obsidian cost), darkness 1x (blaze cost) | obsidian block | shard 6 + shard 3 |
| WandRodIce | ROD_ice | ice rod (meta 3) x1 | 3 | water 2x, magic 1x (ice cost), cold 1x (blaze cost) | ice block | shard 6 + shard 2 |
| WandRodQuartz | ROD_quartz | quartz rod (meta 4) x1 | 3 | order 2x, magic 1x (quartz cost), crystal 1x (blaze cost) | quartz block | shard 6 + shard 4 |
| WandRodReed | ROD_reed | reed rod (meta 5) x1 | 3 | air 2x, magic 1x (reed cost), motion 1x (blaze cost) | sugar cane item | shard 6 + shard 0 |
| WandRodBlaze | ROD_blaze | blaze rod (meta 6) x1 | 3 | fire 2x, magic 1x (blaze cost), beast 1x (blaze cost) | blaze rod item | shard 6 + shard 1 |
| WandRodBone | ROD_bone | bone rod (meta 7) x1 | 3 | entropy 2x, magic 1x (bone cost), undead 1x (blaze cost) | bone item | shard 6 + shard 5 |

Note: the wand cap and rod aspect costs read the cap/rod table at runtime (`getCraftCost()`); the numbers live in the wand part and are unverified here. The rod rows use the blaze cost for the third aspect, not their own cost (as written in source; likely intended, unverified).

Coverage: the infusion recipes from 2760 to 3779 (silverwood rod onward and all other infusion items) are not read.

## Crafting rules still unread

Alchemy (265-746), infusion enchantments (2340-2607), most of arcane (1200-2338), infusion (2760-3779). Compound (53-263) only partly read: Thaumonomicon, ArcTable, ResTable, Crucible and InfernalFurnace preview entries and the start of InfusionAltar multiblock list.

## Oddities and bugs

- Normal section row "Void ingot x1 from nugget 5" looks like a copy error; the 3x3 recipe at the line for resource 16 uses nugget 7. Unverified which is intended; port the nugget 7 version.
- Some metadata names here are unverified: nugget table beyond 0-7, shard aspect order, the vanilla items behind obfuscated constants (e.g. the string, bone meal, bottle and bucket-class constants).
- `ConfigRecipes` uses `Config.wardedStone` and `Config.foundSilverIngot` to add optional recipes; the port must decide these flags (default: wardedStone on, silver off unless the silver ingot exists in another mod; unverified).
- Rod infusion third aspect uses the blaze rod's cost for every rod (see note above).
- Smelting of Coin to gold nugget is a 0-xp single entry; the port should keep xp 0 (no decision needed).
