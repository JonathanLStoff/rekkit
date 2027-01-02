# Thaumcraft 4.2.3.5 - Part D2: crucible and arcane recipes (behaviour spec, continuation of thaumrust_4.partD.md)

Vanilla names in backticks are the exact 1.7.10 names (from the public 1.7.10 name table). Where words beside a name disagree with it, the name in backticks wins.

Source: `thaumcraft\common\config\ConfigRecipes.java`. Read in this part: alchemy 265-746 (crucible recipes, `initializeAlchemyRecipes`), arcane 1200-2338 (arcane worktable recipes). Each row lists the research key, the output with count, the grid (arcane) or catalyst (crucible), and the vis or aspects per craft. Keys are the `ConfigResearch.recipes` keys. A crucible row's catalyst is the item dropped into the crucible with the aspects, and the output is the item the crucible makes.

Metadata legend: `ItemResource` (`thaumcraft:resource`), `ItemShard` (`thaumcraft:shard`), `ItemNugget` (`thaumcraft:nugget`). Meta 32767 means any damage value.

## Meta-to-name table

ItemResource (`thaumcraft:resource`): 0 Alumentum, 1 Nitor, 2 Thaumium Ingot, 3 Quicksilver, 4 Magic Tallow, 5 Zombie Brain (defunct), 6 Amber, 7 Enchanted Fabric, 8 Vis Filter, 9 Knowledge Fragment, 10 Mirrored Glass, 11 Tainted Goo, 12 Taint Tendril, 13 Jar Label, 14 Salis Mundus, 15 Primal Charm, 16 Void metal Ingot, 17 Void Seed, 18 Gold Coin.

ItemShard (`thaumcraft:shard`): 0 Air Shard, 1 Fire Shard, 2 Water Shard, 3 Earth Shard, 4 Order Shard, 5 Entropy Shard, 6 Balanced Shard.

ItemNugget (`thaumcraft:nugget`): 0 Iron Nugget, 1 Copper Nugget, 2 Tin Nugget, 3 Silver Nugget, 4 Lead Nugget, 5 Quicksilver Drop, 6 Thaumium Nugget, 7 Void metal Nugget, 16 Native Iron Cluster, 17 Native Copper Cluster, 18 Native Tin Cluster, 19 Native Silver Cluster, 20 Native Lead Cluster, 21 Native Cinnabar Cluster, 31 Native Gold Cluster.

Vanilla items named from the obfuscated fields: `coal` coal (likely, unverified); `iron_ingot` iron ingot (sure); `wheat_seeds` seeds (unverified, likely wheat seeds); `rotten_flesh` rotten flesh (unverified); `slime_ball` slimeball (likely); `clay_ball` clay ball (likely); `glowstone_dust` glowstone dust (likely); `dye` dye (sure: meta 0 ink sac, meta 15 bone meal); `gunpowder` gunpowder (likely); `bone` bone (likely); blocks `web` web (likely); `string` string (likely); `mossy_cobblestone` mossy cobblestone (likely); `cobblestone` cobblestone (likely); `ice` and `snow` ice / packed ice (unverified which); `stonebrick` stone brick (likely, meta 0 stone brick, meta 2 cracked).

## Alchemy: crucible recipes (`initializeAlchemyRecipes`, lines 265-464 read)

Columns: key | research | kind | output x count | catalyst | aspects

| key | research | kind | output x count | catalyst | aspects |
|---|---|---|---|---|---|
| BalancedShard_0 | CRUCIBLE | crucible | Balanced Shard (shard 6) x1 | Air Shard (shard 0) | Fire 2, Water 2, Earth 2, Order 2, Entropy 2 |
| BalancedShard_1 | CRUCIBLE | crucible | Balanced Shard x1 | Fire Shard (shard 1) | Air 2, Water 2, Earth 2, Order 2, Entropy 2 |
| BalancedShard_2 | CRUCIBLE | crucible | Balanced Shard x1 | Water Shard (shard 2) | Air 2, Fire 2, Earth 2, Order 2, Entropy 2 |
| BalancedShard_3 | CRUCIBLE | crucible | Balanced Shard x1 | Earth Shard (shard 3) | Air 2, Fire 2, Water 2, Order 2, Entropy 2 |
| BalancedShard_4 | CRUCIBLE | crucible | Balanced Shard x1 | Order Shard (shard 4) | Air 2, Fire 2, Water 2, Earth 2, Entropy 2 |
| BalancedShard_5 | CRUCIBLE | crucible | Balanced Shard x1 | Entropy Shard (shard 5) | Air 2, Fire 2, Water 2, Earth 2, Order 2 |
| Alumentum | ALUMENTUM | crucible | Alumentum (resource 0) x1 | coal (coal, meta any) | Energy 3, Fire 3, Entropy 3 |
| Nitor | NITOR | crucible | Nitor (resource 1) x1 | ore dict `dustGlowstone` | Energy 3, Fire 3, Light 3 |
| Thaumium | THAUMIUM | crucible | Thaumium Ingot (resource 2) x1 | iron ingot | Magic 4 |
| VoidMetal | VOIDMETAL | crucible | Void metal Ingot (resource 16) x1 | Void Seed (resource 17) | Metal 8 |
| VoidSeed | VOIDMETAL | crucible | Void Seed (resource 17) x1 | seeds (wheat_seeds, unverified) | Darkness 8, Void 8, Eldritch 2 |
| Tallow | TALLOW | crucible | Magic Tallow (resource 4) x1 | rotten flesh (rotten_flesh, unverified) | Magic 2 |
| AltGunpowder | ALCHEMICALDUPLICATION | crucible | gunpowder x2 | gunpowder x1 | Fire 4, Entropy 4 |
| AltSlime | ALCHEMICALDUPLICATION | crucible | slimeball x2 | slimeball x1 | Water 2, Life 2 |
| AltClay | ALCHEMICALDUPLICATION | crucible | clay ball x2 | clay ball x1 | Water 1, Earth 2 |
| AltGlowstone | ALCHEMICALDUPLICATION | crucible | glowstone dust x2 | ore dict `dustGlowstone` | Light 3, Senses 1 |
| AltInk | ALCHEMICALDUPLICATION | crucible | ink sac (dye meta 0) x2 | ink sac (dye meta 0) x1 | Water 2, Senses 2 |
| AltWeb | ALCHEMICALMANUFACTURE | crucible | web x1 | string (string, likely) | Trap 2, Cloth 2 |
| AltMossyCobble | ALCHEMICALMANUFACTURE | crucible | mossy cobblestone x1 | cobblestone | Plant 2, Magic 1 |
| AltIce | ALCHEMICALMANUFACTURE | crucible | ice block x1 (ice or packed ice, unverified) | snow block (unverified) | Order 1, Cold 1 |
| AltCrackedBrick | ENTROPICPROCESSING | crucible | stone brick meta 2 (cracked) x1 | stone brick meta 0 | Entropy 2 |
| AltBonemeal | ENTROPICPROCESSING | crucible | bone meal (dye meta 15) x4 | bone (bone, likely) x1 | Entropy 1 |
| PureIron | PUREIRON | crucible | Native Iron Cluster (nugget 16) x1 | ore dict `oreIron` | Metal 1, Order 1 |
| PureGold | PUREGOLD | crucible | nugget 31 x1 (name below) | ore dict `oreGold` | Metal 1, Order 1 |
| PureCopper | PURECOPPER | crucible | Native Copper Cluster (nugget 17) x1 | ore dict `oreCopper` | Metal 1, Order 1. Only when `Config.foundCopperIngot` is set |

Notes for the alchemy block: `AltWeb` and the alchemical-duplication rows use the shared research keys listed. The duplication rows return two of the catalyst, so the net gain is one item per craft. Rows with `Config.foundCopperIngot` and the tin row (line 462 onward) are gated on config flags. The tin row is read in the next piece.


## Alchemy: crucible recipes, continued (lines 465-664 read)

Gated rows: the Pure/Trans rows marked with a flag only register when that flag is set (`Config.foundTinIngot`, `Config.foundSilverIngot`, `Config.foundLeadIngot`, `Config.foundCopperIngot`).

| key | research | kind | output x count | catalyst | aspects |
|---|---|---|---|---|---|
| PureTin | PURETIN | crucible | Native Tin Cluster (nugget 18) x1 | ore dict `oreTin` | Metal 1, Order 1. Gated `foundTinIngot` |
| PureSilver | PURESILVER | crucible | Native Silver Cluster (nugget 19) x1 | ore dict `oreSilver` | Metal 1, Order 1. Gated `foundSilverIngot` |
| PureLead | PURELEAD | crucible | Native Lead Cluster (nugget 20) x1 | ore dict `oreLead` | Metal 1, Order 1. Gated `foundLeadIngot` |
| TransIron | TRANSIRON | crucible | Iron Nugget (nugget 0) x3 | ore dict `nuggetIron` | Metal 2 |
| TransGold | TRANSGOLD | crucible | gold nugget (gold_nugget, likely) x3 | gold nugget x1 | Metal 2, Greed 1 |
| TransCopper | TRANSCOPPER | crucible | Copper Nugget (nugget 1) x3 | ore dict `nuggetCopper` | Metal 2, Exchange 1. Gated `foundCopperIngot` |
| TransTin | TRANSTIN | crucible | Tin Nugget (nugget 2) x3 | ore dict `nuggetTin` | Metal 2, Crystal 1. Gated `foundTinIngot` |
| TransSilver | TRANSSILVER | crucible | Silver Nugget (nugget 3) x3 | ore dict `nuggetSilver` | Metal 2, Greed 1. Gated `foundSilverIngot` |
| TransLead | TRANSLEAD | crucible | Lead Nugget (nugget 4) x3 | ore dict `nuggetLead` | Metal 2, Order 1. Gated `foundLeadIngot` |
| EtherealBloom | ETHEREALBLOOM | crucible | Ethereal Bloom (plant block meta 4) x1 | Shimmerleaf (plant block meta 2) x1 | Magic 16, Plant 16, Heal 16, Taint 8 |
| LiquidDeath | LIQUIDDEATH | crucible | Liquid Death bucket (`itemBucketDeath`, name unverified) x1 | bucket (bucket, unverified) | Death 32, Poison 32, Entropy 32 |
| BottleTaint | BOTTLETAINT | crucible | Taint bottle (`itemBottleTaint`, name unverified) x1 | essentia container (`itemEssence` meta 1, holds Taint 8) | Taint 8, Magic 8 |
| GolemStraw | GOLEMSTRAW | crucible | golem placer meta 0 (straw) x1 | hay block (hay_block, likely) | Man 4, Motion 4, Soul 4 |
| GolemWood | GOLEMWOOD | crucible | golem placer meta 1 (wood) x1 | Greatwood Log (magical log meta 0) | Man 4, Motion 4, Soul 4 |
| GolemTallow | GOLEMTALLOW | crucible | golem placer meta 2 (tallow) x1 | Tallow Block (cosmetic solid meta 5) | Man 8, Motion 8, Soul 8 |
| GolemClay | GOLEMCLAY | crucible | golem placer meta 3 (clay) x1 | clay block (brick_block, likely) | Man 4, Motion 4, Soul 4 |
| GolemFlesh | GOLEMFLESH | crucible | golem placer meta 4 (flesh) x1 | Block of Flesh (taint meta 2) | Man 8, Motion 8, Soul 8 |
| GolemStone | GOLEMSTONE | crucible | golem placer meta 5 (stone) x1 | stone brick (stonebrick, likely) | Man 4, Motion 4, Soul 4 |
| GolemIron | GOLEMIRON | crucible | golem placer meta 6 (iron) x1 | iron block (iron_block, likely) | Man 4, Motion 4, Soul 4 |
| GolemThaumium | GOLEMTHAUMIUM | crucible | golem placer meta 7 (thaumium) x1 | Thaumium Block (cosmetic solid meta 4) | Man 8, Motion 8, Soul 8 |
| CoreGather | COREGATHER | crucible | golem core meta 2 (name unverified) x1 | golem core meta 100 (name unverified) x1 | Greed 5, Earth 5 |

The golem placer names are the material word in each row's catalyst; the placer item's own lang name is not in the en_US item keys read here (unverified).

## Alchemy: crucible recipes, last piece (lines 665-746 read)

| key | research | kind | output x count | catalyst | aspects |
|---|---|---|---|---|---|
| CoreFill | COREFILL | crucible | golem core meta 0 x1 | golem core meta 100 x1 | Hunger 5, Void 5 |
| CoreEmpty | COREEMPTY | crucible | golem core meta 1 x1 | golem core meta 100 x1 | Greed 5, Void 5 |
| CoreHarvest | COREHARVEST | crucible | golem core meta 3 x1 | golem core meta 100 x1 | Harvest 5, Crop 5 |
| CoreGuard | COREGUARD | crucible | golem core meta 4 x1 | golem core meta 100 x1 | Weapon 5, Trap 5 |
| CoreButcher | COREBUTCHER | crucible | golem core meta 9 x1 | golem core meta 4 x1 | Flesh 5, Beast 5 |
| CoreLiquid | CORELIQUID | crucible | golem core meta 5 x1 | golem core meta 100 x1 | Water 5, Void 5 |
| BathSalts | BATHSALTS | crucible | Bath Salts (`itemBathSalts`, name unverified) x1 | Salis Mundus (resource 14) x1 | Mind 6, Aura 6, Order 6, Heal 6 |
| SaneSoap | SANESOAP | crucible | Sanity Soap (`itemSanitySoap`, name unverified) x1 | Tallow Block (cosmetic solid meta 5) x1 | Mind 16, Eldritch 16, Order 16, Heal 16 |

Golem core metas (0, 1, 3, 4, 5, 9) are the core variants named by the golem core item class (names unverified in this part). Meta 100 is the core's blank form used as catalyst.

## Arcane worktable recipes (lines 1200-1398 read)

Grid legend is given per row. `addArcaneCraftingRecipe` rows are 3x3 grids (a row of spaces is an empty cell). Vis is what one craft costs.

| key | research | kind | output x count | grid (legend) | vis |
|---|---|---|---|---|---|
| MirrorGlass | BASICARTIFACE | shapeless arcane | Mirrored Glass (resource 10) x1 | ingredients: Quicksilver (resource 3) + glass pane (glass_pane, likely) | Fire 10, Earth 10 |
| BoneBow | BONEBOW | shaped arcane | Bone Bow (`itemBowBone`) x1 | `SB ` / `SEB` / `SB ` (S = string string, B = bone bone, E = Entropy Shard meta 5) | Air 16, Entropy 32 |
| PrimalArrow_0 | PRIMALARROW | shaped arcane | Air Arrow (primal arrow meta 0) x8 | `AAA` / `ASA` / `AAA` (A = feather arrow, likely; S = Air Shard meta 0) | Air 8 |
| PrimalArrow_1 | PRIMALARROW | shaped arcane | Fire Arrow (primal arrow meta 1) x8 | same grid, S = Fire Shard meta 1 | Fire 8 |
| PrimalArrow_2 | PRIMALARROW | shaped arcane | Water Arrow (primal arrow meta 2) x8 | same grid, S = Water Shard meta 2 | Water 8 |
| PrimalArrow_3 | PRIMALARROW | shaped arcane | Earth Arrow (primal arrow meta 3) x8 | same grid, S = Earth Shard meta 3 | Earth 8 |
| PrimalArrow_4 | PRIMALARROW | shaped arcane | Order Arrow (primal arrow meta 4) x8 | same grid, S = Order Shard meta 4 | Order 8 |
| PrimalArrow_5 | PRIMALARROW | shaped arcane | Entropy Arrow (primal arrow meta 5) x8 | same grid, S = Entropy Shard meta 5 | Entropy 8 |
| InfusionMatrix | INFUSION | shaped arcane | Runic Matrix (stone device meta 2) x1 | `SBS` / `BEB` / `SBS` (S = Arcane Stone Block cosmetic solid meta 6, E = ender pearl ender_pearl, likely, B = any shard meta 32767) | Order 40 |
| ArcanePedestal | INFUSION | shaped arcane | Arcane Pedestal (stone device meta 1) x2 | `SSS` / ` S ` / `SSS` (S = Arcane Stone Block meta 6) | Air 5 |
| WardedJar | DISTILESSENTIA | shaped arcane | Warded Jar (jar meta 0) x1 | `GWG` / `G G` / `GGG` (G = glass pane glass_pane, likely; W = ore dict `slabWood`) | Water 1 |
| JarVoid | JARVOID | shaped arcane | Void Jar (jar meta 3) x1 | `O` / `J` / `P` (O = obsidian obsidian, likely; J = Warded Jar meta 0; P = blaze_powder, unverified) | Water 5, Entropy 15 |
| WandCapGold | CAP_gold | shaped arcane | Gold Cap (`itemWandCap` meta 1) x1 | `NNN` / `N N` (N = gold nugget gold_nugget, likely) | Order, Fire, Air each = gold cap craft cost |
| WandCapCopper | CAP_copper | shaped arcane | Copper Cap (`itemWandCap` meta 3) x1 | `NNN` / `N N` (N = ore dict `nuggetCopper`) | Order, Fire, Air each = copper cap craft cost. Gated `foundCopperIngot` |
| WandCapSilverInert | CAP_silver | shaped arcane | Inert Silver Cap (`itemWandCap` meta 5) x1 | `NNN` / `N N` (N = ore dict `nuggetSilver`) | Order, Fire, Air each = silver cap craft cost. Gated `foundSilverIngot` |
| WandCapThaumiumInert | CAP_thaumium | shaped arcane | Inert Thaumium Cap (`itemWandCap` meta 6) x1 | `NNN` / `N N` (N = ore dict `nuggetThaumium`) | Order, Fire, Air each = thaumium cap craft cost |
| WandCapVoidInert | CAP_void | shaped arcane | Inert Void metal Cap (`itemWandCap` meta 8) x1 | `NNN` / `N N` (see the rest of this row in the next piece) | Entropy and Order each = void cap craft cost x3 (see next piece) |

Not keyed: `ArcaneWandRecipe` and `ArcaneSceptreRecipe` (lines 1317-1320) are special recipes registered directly with the crafting list. They are not `ConfigResearch` rows and are excluded from the counts below.

## Arcane worktable recipes, continued (lines 1400-1599 read)

| key | research | kind | output x count | grid (legend) | vis |
|---|---|---|---|---|---|
| WandCapVoidInert (completed) | CAP_void | shaped arcane | Inert Void metal Cap (`itemWandCap` meta 8) x1 | `NNN` / `N N` (N = ore dict `nuggetVoid`) | Entropy = void cap cost x3, Order = void cap cost x3, Fire = void cap cost x2, Air = void cap cost x2 |
| WandRodGreatwood | ROD_greatwood | shaped arcane | Greatwood Rod (`itemWandRod` meta 0) x1 | ` G` / `G ` (G = Greatwood Log, magical log meta 0) | Entropy = greatwood rod craft cost |
| WandRodGreatwoodStaff | ROD_greatwood_staff | shaped arcane | Greatwood Staff Core (rod meta 50) x1 | `  S` / ` G ` / `G  ` (S = Primal Charm resource 15, G = Greatwood Rod meta 0) | Order = greatwood staff core craft cost |
| WandRodObsidianStaff | ROD_obsidian_staff | shaped arcane | Obsidian Staff Core (rod meta 51) x1 | `  S` / ` G ` / `G  ` (S = Primal Charm, G = Obsidian Rod meta 1) | Order = obsidian staff craft cost |
| WandRodSilverwoodStaff | ROD_silverwood_staff | shaped arcane | Silverwood Staff Core (rod meta 52) x1 | `  S` / ` G ` / `G  ` (S = Primal Charm, G = Silverwood Rod meta 2) | Order = silverwood staff craft cost |
| WandRodIceStaff | ROD_ice_staff | shaped arcane | Icy Staff Core (rod meta 53) x1 | `  S` / ` G ` / `G  ` (S = Primal Charm, G = Icy Rod meta 3) | Order = ice staff craft cost |
| WandRodQuartzStaff | ROD_quartz_staff | shaped arcane | Quartz Staff Core (rod meta 54) x1 | `  S` / ` G ` / `G  ` (S = Primal Charm, G = Quartz Rod meta 4) | Order = quartz staff craft cost |
| WandRodReedStaff | ROD_reed_staff | shaped arcane | Reed Staff Core (rod meta 55) x1 | `  S` / ` G ` / `G  ` (S = Primal Charm, G = Reed Rod meta 5) | Order = reed staff craft cost |
| WandRodBlazeStaff | ROD_blaze_staff | shaped arcane | Blazing Staff Core (rod meta 56) x1 | `  S` / ` G ` / `G  ` (S = Primal Charm, G = Blazing Rod meta 6) | Order = blaze staff craft cost |
| WandRodBoneStaff | ROD_bone_staff | shaped arcane | Bone Staff Core (rod meta 57) x1 | `  S` / ` G ` / `G  ` (S = Primal Charm, G = Bone Rod meta 7) | Order = bone staff craft cost |
| FocusFire | FOCUSFIRE | shaped arcane | Wand Focus: Fire (`itemFocusFire`) x1 | `CQC` / `Q#Q` / `CQC` (C = Fire Shard meta 1, Q = quartz quartz, likely, # = fire_charge, unverified) | Fire 20, Entropy 10 |
| FocusFrost | FOCUSFROST | shaped arcane | Wand Focus: Frost (`itemFocusFrost`) x1 | `CQC` / `Q#Q` / `CQC` (C = Water Shard meta 2, Q = quartz quartz, likely, # = diamond, likely diamond) | Water 10, Order 10, Entropy 10 |
| FocusShock | FOCUSSHOCK | shaped arcane | Wand Focus: Shock (`itemFocusShock`) x1 | `CQC` / `Q#Q` / `CQC` (Q = quartz quartz, likely, # = potato, unverified; C continues in the next piece) | Air 10, Order 10, Entropy 10 |

Rod-staff rows share one grid; their only differences are the output meta, the rod in G, and the vis aspect. The staff-core rods use the Primal Charm and need the plain rod first.

## Arcane worktable recipes, continued (lines 1600-1799 read)

| key | research | kind | output x count | grid (legend) | vis |
|---|---|---|---|---|---|
| FocusShock (completed) | FOCUSSHOCK | shaped arcane | Wand Focus: Shock (`itemFocusShock`) x1 | `CQC` / `Q#Q` / `CQC` (C = Air Shard meta 0) | Air 10, Order 10, Entropy 10 |
| FocusTrade | FOCUSTRADE | shaped arcane | Wand Focus: Equal Trade (`itemFocusTrade`) x1 | `CQE` / `Q#Q` / `CQE` (C = Balanced Shard meta 6, E = Balanced Shard meta 6, Q = quartz quartz, likely, # = Quicksilver resource 3) | Order 15, Entropy 15, Earth 10 |
| FocusExcavation | FOCUSEXCAVATION | shaped arcane | Wand Focus: Excavation (`itemFocusExcavation`) x1 | `CQC` / `Q#Q` / `CQC` (C = Earth Shard meta 3, Q = quartz likely, # = ore dict `gemEmerald`) | Earth 20, Entropy 5, Order 5 |
| FocusPrimal | FOCUSPRIMAL | shaped arcane | Wand Focus: Primal (`itemFocusPrimal`) x1 | `CQC` / `Q#Q` / `CQC` (C = diamond diamond, likely, Q = quartz likely, # = Primal Charm resource 15) | Earth 25, Entropy 25, Order 25, Air 25, Fire 25, Water 25 |
| FocusPouch | FOCUSPOUCH | shaped arcane | Focus Pouch (`itemFocusPouch`) x1 | `LGL` / `LBL` / `LLL` (L = leather leather, likely, G = gold ingot gold_ingot, likely, B = bauble blank meta 2) | Earth 10, Order 10, Entropy 10 |
| Deconstructor | DECONSTRUCTOR | shaped arcane | Deconstruction Table (table meta 14) x1 | ` S ` / `ATP` (S = Thaumometer, T = Table meta 0, P = golden_pickaxe, unverified, A = golden_axe, unverified) | Entropy 20 |
| ArcaneBoreBase | ARCANEBORE | shaped arcane | Arcane Bore Base (wooden device meta 4) x1 | `WIW` / `IDI` / `WIW` (W = Greatwood Planks, wooden device meta 6, I = iron ingot iron_ingot, D = dispenser, unverified) | Air 10, Order 10 |
| EnchantedFabric | ENCHFABRIC | shaped arcane | Enchanted Fabric (resource 7) x1 | ` S ` / `SCS` / ` S ` (S = string string any meta, C = wool any meta, likely wool) | Air 1, Earth 1, Fire 1, Water 1, Order 1, Entropy 1 |
| RobeChest | ENCHFABRIC | shaped arcane | Robe Chest (`itemChestRobe`) x1 | `I I` / `III` / `III` (I = Enchanted Fabric resource 7) | Air 5 |
| RobeLegs | ENCHFABRIC | shaped arcane | Robe Legs (`itemLegsRobe`) x1 | `III` / `I I` / `I I` (I = Enchanted Fabric resource 7) | Water 5 |
| RobeBoots | ENCHFABRIC | shaped arcane | Robe Boots (`itemBootsRobe`) x1 | `I I` / `I I` (I = Enchanted Fabric resource 7) | Earth 3 |
| Goggles | GOGGLES | shaped arcane | Goggles (`itemGoggles`, name unverified) x1 | `LGL` / `L L` / `TGT` (L = leather leather, likely, G = gold ingot gold_ingot, likely, T = Thaumometer) | Air 5, Fire 5, Water 5, Earth 5, Entropy 3, Order 3 |

Not keyed: `GameRegistry.addRecipe(new RecipesRobeArmorDyes())` (line 1777) is a special dye recipe, excluded from the counts. The robe item names are unverified (the lang keys for the robe items were not in the read range).

## Arcane worktable recipes, continued (lines 1800-1999 read)

| key | research | kind | output x count | grid (legend) | vis |
|---|---|---|---|---|---|
| HungryChest | HUNGRYCHEST | shaped arcane | Hungry Chest (`blockChestHungry`) x1 | `WTW` / `W W` / `WWW` (W = any plank, ore dict `plankWood`, T = trapdoor, unverified) | Air 5, Order 3, Entropy 3 |
| GolemBell | GOLEMBELL | shaped arcane | Golemancer's Bell (`itemGolemBell`) x1 | ` QQ` / ` QQ` / `S  ` (Q = quartz quartz, likely, S = ore dict `stickWood`) | Order 5 |
| CoreBlank | COREGATHER | shaped arcane | golem core meta 100 x1 (blank core) | ` C ` / `CNC` / ` C ` (C = brick, unverified, N = Nitor resource 1) | Order 5, Fire 5 |
| UpgradeAir | UPGRADEAIR | shaped arcane | golem upgrade (`itemGolemUpgrade` meta 0, Air) x1 | `NNN` / `NCN` / `NNN` (N = gold nugget gold_nugget, likely, C = Air Shard meta 0) | Air 10 |
| UpgradeEarth | UPGRADEEARTH | shaped arcane | golem upgrade meta 1 (Earth) x1 | same grid, C = Earth Shard meta 3 | Earth 10 |
| UpgradeFire | UPGRADEFIRE | shaped arcane | golem upgrade meta 2 (Fire) x1 | same grid, C = Fire Shard meta 1 | Fire 10 |
| UpgradeWater | UPGRADEWATER | shaped arcane | golem upgrade meta 3 (Water) x1 | same grid, C = Water Shard meta 2 | Water 10 |
| UpgradeOrder | UPGRADEORDER | shaped arcane | golem upgrade meta 4 (Order) x1 | same grid, C = Order Shard meta 4 | Order 10 |
| UpgradeEntropy | UPGRADEENTROPY | shaped arcane | golem upgrade meta 5 (Entropy) x1 | same grid, C = Entropy Shard meta 5 | Entropy 10 |
| TinyHat | TINYHAT | shaped arcane | golem decoration (`itemGolemDecoration` meta 0, hat) x1 | ` C ` / ` G ` / `CCC` (C = wool wool meta 15, likely, G = gold ingot gold_ingot) | Order 8, Fire 8 |
| TinyFez | TINYFEZ | shaped arcane | golem decoration meta 3 (fez) x1 | `CCS` / `CCS` / `  S` (C = wool meta 14, S = string string) | Water 4, Earth 4 |
| TinyBowtie | TINYBOWTIE | shaped arcane | golem decoration meta 2 (bowtie) x1 | `CSC` / `C C` (C = wool meta 15, S = string string) | Air 4, Order 4 |
| TinyGlasses | TINYGLASSES | shaped arcane | golem decoration meta 1 (glasses) x1 | `GIG` (1 row; G = glass glass, likely, I = iron ingot iron_ingot) | Air 4, Water 4 |

Golem decoration metas 0-3 are named here by the piece each row makes (hat, glasses, bowtie, fez). Their lang names are not in the read range (unverified).

## Arcane worktable recipes, continued (lines 2000-2199 read)

| key | research | kind | output x count | grid (legend) | vis |
|---|---|---|---|---|---|
| TinyDart | TINYDART | shaped arcane | golem decoration meta 4 (dart) x1 | `AIA` / `ADA` / `AIA` (A = feather arrow, likely, I = iron ingot, D = dispenser, unverified) | Air 4, Fire 4 |
| TinyVisor | TINYVISOR | shaped arcane | golem decoration meta 5 (visor) x1 | `IHI` (1 row; I = iron ingot, H = iron_helmet any meta, unverified) | Earth 4, Water 4 |
| TinyArmor | TINYARMOR | shaped arcane | golem decoration meta 6 (armour) x1 | `I I` / `IAI` (I = iron ingot, A = iron_chestplate any meta, unverified) | Earth 8 |
| TinyHammer | TINYHAMMER | shaped arcane | golem decoration meta 7 (hammer) x1 | `III` / `III` / ` I ` (I = iron ingot) | Earth 4, Fire 4 |
| Filter | DISTILESSENTIA | shaped arcane | Vis Filter (resource 8) x2 | `GWG` (1 row; G = gold ingot gold_ingot, W = Silverwood Planks, wooden device meta 7) | Order 5, Water 5 |
| AlchemyFurnace | DISTILESSENTIA | shaped arcane | Alchemical Furnace (stone device meta 0) x1 | `SCS` / `SFS` / `SSS` (S = Arcane Stone Block meta 6, C = Crucible, metal device meta 0, F = furnace, likely furnace) | Fire 5, Water 5 |
| Alembic | DISTILESSENTIA | shaped arcane | Arcane Alembic (metal device meta 1) x1 | `FIG` / `IBI` / `I I` (F = Vis Filter resource 8, I = iron ingot, G = gold ingot, B = bucket, unverified) | Air 5, Water 5 |
| Bellows | BELLOWS | shaped arcane | Arcane Bellows (wooden device meta 0) x1 | `WW ` / `LCI` / `WW ` (W = any plank, L = leather leather, likely, C = Air Shard meta 0, I = iron ingot) | Air 10, Order 5 |
| Tube | TUBES | shaped arcane | Essentia Tube (tube meta 0) x8 | ` Q ` / `IGI` / ` B ` (I = iron ingot, G = glass glass, likely, B = gold nugget gold_nugget, likely, Q = Quicksilver Drop nugget 5) | Water 5, Order 5 |
| Resonator | TUBES | shaped arcane | Resonator (`itemResonator`) x1 | `I I` / `INI` / ` S ` (I = iron ingot, N = quartz quartz, likely, S = ore dict `stickWood`) | Water 5, Air 5 |
| TubeValve | TUBES | shapeless arcane | Essentia Valve (tube meta 1) x1 | ingredients: Essentia Tube (tube meta 0) + lever (unverified) | Water 5, Order 5 |
| TubeFilter | TUBEFILTER | shapeless arcane | Filtered Essentia Tube (tube meta 3) x1 | ingredients: Essentia Tube (tube meta 0) + Vis Filter (resource 8) | Water 5, Order 16 |



## Arcane worktable recipes, last piece (lines 2200-2338 read)

| key | research | kind | output x count | grid or ingredients (legend) | vis |
|---|---|---|---|---|---|
| TubeRestrict | TUBEFILTER | shapeless arcane | Restricted Essentia Tube (tube meta 5) x1 | Essentia Tube (tube meta 0) + ore dict `stone` | Water 5, Earth 16 |
| TubeOneway | TUBEFILTER | shapeless arcane | Directional Essentia Tube (tube meta 6) x1 | Essentia Tube (tube meta 0) + ore dict `dyeBlue` | Water 5, Order 8, Entropy 8 |
| TubeBuffer | CENTRIFUGE | shaped arcane | Essentia Buffer (tube meta 4) x1 | `PVP` / `T T` / `PRP` (T = Essentia Tube meta 0, V = Essentia Valve meta 1, R = Restricted Tube meta 5, P = essentia item `itemEssence` meta 0, name unverified) | Water 5, Order 5 |
| AlchemicalConstruct | DISTILESSENTIA | shaped arcane | Alchemical Construct (metal device meta 9) x1 | `VTF` / `TWT` / `FTV` (W = Greatwood Planks, wooden device meta 6, V = Essentia Valve meta 1, T = Essentia Tube meta 0, F = Vis Filter resource 8) | Water 5, Order 5 |
| AdvAlchemyConstruct | ADVALCHEMYFURNACE | shaped arcane | Advanced Alchemical Construct (metal device meta 3) x4 | `VAV` / `APA` / `VAV` (A = Alchemical Construct meta 9, V = Void metal Ingot resource 16, P = eldritch object `itemEldritchObject` meta 3, name unverified) | Water 10, Order 30, Earth 10 |
| Centrifuge | CENTRIFUGE | shaped arcane | Alchemical Centrifuge (tube meta 2) x1 | ` T ` / `ACP` / ` T ` (T = Essentia Tube meta 0, A = Arcane Alembic meta 1, C = Alchemical Construct meta 9, P = piston, unverified) | Water 5, Order 5, Entropy 5 |
| EssentiaCrystalizer | ESSENTIACRYSTAL | shaped arcane | Essentia Crystallizer (tube meta 7) x1 | `IDI` / `QCQ` / `WTW` (I = ore dict `ingotIron`, D = dispenser, unverified, Q = Balanced Shard meta 6, C = Alchemical Construct meta 9, W = ore dict `plankWood`, T = Essentia Tube meta 0) | Water 5, Earth 15, Order 5 |
| MnemonicMatrix | THAUMATORIUM | shaped arcane | Mnemonic Matrix (metal device meta 12) x1 | `IAI` / `ABA` / `IAI` (I = iron ingot, A = Amber resource 6, B = Zombie Brain `itemZombieBrain`) | Fire 5, Water 5, Order 5 |

## Final counts

Registrations in the read ranges (alchemy 265-746, arcane 1200-2338), counted from the reads above. Rows in this file match the same numbers.

| kind | rows in this file | registrations in range | of which config-gated |
|---|---|---|---|
| crucible (alchemy 265-746) | 54 | 54 (BalancedShard loop counted as 6) | 8 (PureCopper, PureTin, PureSilver, PureLead, TransCopper, TransTin, TransSilver, TransLead) |
| shaped arcane (1200-2338) | 68 | 68 | 2 (WandCapCopper, WandCapSilverInert) |
| shapeless arcane (1200-2338) | 5 | 5 | 0 |
| special, not keyed (arcane, `getCraftingRecipes().add`) | 2 (listed, not counted) | 2 (ArcaneWandRecipe, ArcaneSceptreRecipe) | 0 |
| special, not keyed (robe armour dyes, `GameRegistry.addRecipe`) | 0 (not counted) | 1 | 0 |

Arcane total: 73 keyed registrations (68 shaped + 5 shapeless), of which 2 are config-gated (WandCapCopper, WandCapSilverInert).

Grand total of keyed rows written in this part: 54 crucible + 73 arcane = 127 rows.

## Unclear, for the port

- The golem placer and golem core names, the golem decoration names and the robe item names come from the item classes and were not in the en_US lines read; they are unverified.
- Several obfuscated vanilla fields (the `field_*` values listed above) are named "likely" or "unverified"; the port must confirm them against the vanilla registry before using the meta.
- `AltIce` outputs and catalysts `ice`/`snow`: ice or packed ice is unverified, so the direction of that transform is unknown.
- `LiquidDeath`, `BottleTaint`, `Alembic` and `Centrifuge` use unverified bucket, container and piston-like items.
- The void wand cap uses a multiplier (x3, x3, x2, x2) on its craft cost, while the other caps use x1 each. The meaning is unverified; port as written.
- Research keys reused across rows: `VOIDMETAL` (VoidMetal, VoidSeed), `COREGATHER` (CoreGather, CoreBlank), `TUBES`, `TUBEFILTER`, `CENTRIFUGE`, `ENCHFABRIC`, `INFUSION`, `DISTILESSENTIA`, `ALCHEMICALDUPLICATION`, `ALCHEMICALMANUFACTURE`. A research key is only a lock; the port keeps each row's own key.
- The wand cap and rod craft costs are read from the wand part tables (`getCraftCost()`), so the numeric vis is unverified here.
- The Thaumatorium, Infusion and Compound research keys in this part are only listed by name; their gating is unverified.
