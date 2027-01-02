# Thaumcraft 4.2.3.5 - Part D3: enchantments, infusion recipes, compound (multiblock) entries, wand cap and rod costs (continuation of thaumrust_4.partD.md and partD2.md)

Vanilla names in backticks are the exact 1.7.10 names (from the public 1.7.10 name table). Where words beside a name disagree with it, the name in backticks wins.

Source: `thaumcraft\common\config\ConfigRecipes.java` (compound 53-263, infusion 2760-3779), `ConfigRecipes` infusion enchantments 2340-2607, `ConfigItems` wand caps and rods via make java-find.

Metadata legend as in partD2.md. `empty` = `ConfigBlocks.blockHole` meta 15 (a placeholder that must be empty space). `null` = no requirement (air slot, not checked). Size triples are written as the Java passes them (see "Unclear" below for the axis order).

## Compound entries (`initializeCompoundRecipes`, lines 53-263 read)

Columns: key | research | size as written | aspects (vis) | layers, in the order the Java lists them | notes

| key | research | size as written | aspects | ingredient list in order | notes |
|---|---|---|---|---|---|
| Thaumonomicon | Thaumonomicon | 1, 2, 1 | none (empty AspectList) | basic wand (`basicWand`), Thaumonomicon block (`Blocks.bookshelf`, lectern, unverified) | wand-trigger on lectern meta 0 |
| ArcTable | ArcTable | 1, 2, 1 | none | basic wand, `ConfigBlocks.blockTable` (arcane worktable) | |
| ResTable | ResTable | 1, 2, 2 | none | null, inkwell (`ConfigItems.itemInkwell`), worktable, worktable | the first slot is no requirement |
| Crucible | Crucible | 1, 2, 1 | none | basic wand, cauldron (`Items.cauldron`, cauldron item, unverified) | wand trigger on `Blocks.cauldron` (cauldron block) meta -1 |
| InfernalFurnace | InfernalFurnace | 3, 3, 3 | Fire 50, Earth 50 | 27 entries in order: brick (`nether_brick`, nether brick block, likely), nether brick fence / iron bars-like (`obsidian`, likely netherrack / nether brick, unverified), with `empty` at index 4 (centre of layer 1), `lava` at index 13 (layer 2 centre, likely lava / furnace-like, unverified), `iron_bars` at index 14 (likely nether brick slab or furnace, unverified) | trigger keys: `obsidian`, `nether_brick`, `iron_bars` meta -1 (wand class 2) |
| InfusionAltar | InfusionAltar | 3, 3, 3 | Fire 25, Earth 25, Order 25, Air 25, Entropy 25, Water 25 (total 150 across six) | 27 entries: `empty` at corners and edges; `ConfigBlocks.blockStoneDevice` meta 2 (centre of layer 1 at index 4); `blockCosmeticSolid` meta 6 at indices 9, 11, 15, 17 and meta 7 at 18, 20, 24, 26; `blockStoneDevice` meta 1 at index 22 (layer 3 centre); exact order below | trigger `blockStoneDevice` meta 2, wand class 3 |

  InfusionAltar exact layout as read (index: entry): 0 empty, 1 null, 2 empty, 3 null, 4 stone device m2, 5 null, 6 empty, 7 null, 8 empty; 9 cosmetic solid m6, 10 null, 11 cosmetic solid m6, 12 null, 13 null, 14 null, 15 cosmetic solid m6, 16 null, 17 cosmetic solid m6, 18 cosmetic solid m7, 19 null, 20 cosmetic solid m7, 21 null, 22 stone device m1, 23 null, 24 cosmetic solid m7, 25 null, 26 cosmetic solid m7.

| NodeJar | NodeJar | 3, 4, 3 | Fire 70, Earth 70, Air 70, Water 70, Order 70, Entropy 70 (total 420) | 36 entries: layer 1 (indices 0-8) `slabWood` (ore dict, wooden slab), layers 2 and 3 (indices 9-35) glass (`glass`, unverified: glass) with `ConfigBlocks.blockAiry` meta 5 at index 25 (the centre of the middle layer) | trigger `glass` meta -1, wand class 4 |
| Thaumatorium | Thaumatorium | 1, 3, 1 | Fire 15, Order 30, Water 30 | three entries: `blockMetalDevice` meta 9, meta 9, meta 0 | trigger `blockMetalDevice` meta 9, wand class 5 |
| (trigger only) | - | - | - | `blockEldritch` meta 0 registered as wand class 6 | no recipe |
| AdvAlchemyFurnace | AdvAlchemyFurnace | 3, 2, 3 | Fire 50, Water 50, Order 50 | 18 entries: layer 1 (0-8) metal device m1, m9, m1, m9, `empty`, m9, m1, m9, m1; layer 2 (9-17) metal device m3 at 9-12 and 14-17, `blockStoneDevice` meta 0 at index 13 | trigger metal device m3 wand class 7, also `blockMetalDevice` meta 9 under the key `Thaumcraft_2` |

## Infusion enchantments (`initializeInfusionEnchantmentRecipes`, lines 2340-2607 read)

Each row calls `ThaumcraftApi.addInfusionEnchantmentRecipe` with: research `INFUSIONENCHANTMENT` for all rows, enchantment (the vanilla enchantment is looked up by field or by the `ThaumcraftApi.enchant*` index), max level, aspects, and components (the item list the infusion consumes). Every row carries the same catalyst: `ConfigItems.itemResource` meta 14 (the infusion-enchant catalyst, resource 14 = Salis Mundus per partD2.md's table, unverified against that table's meta 14 entry, which partD2 lists as Salis Mundus).

Columns: key | enchantment (name or field, see Unclear) | max level | aspects | components in order (catalyst last in every row)

| key | enchantment | max level | aspects | components |
|---|---|---|---|---|
| InfEnchRepair | `ThaumcraftApi.enchantRepair` index (Mending-like) | 4 | Magic 8, Craft 10, Order 10 | Blocks `anvil`, catalyst |
| InfEnchHaste | `ThaumcraftApi.enchantHaste` index (Efficiency-like) | 3 | Magic 4, Travel 8, Flight 8 | resource 1 (Nitor), catalyst |
| InfEnch0 | `protection` | 1 | Magic 4, Armor 8 | iron ingot, catalyst |
| InfEnch1 | `fireProtection` | 1 | Magic 4, Armor 4, Fire 4 | iron ingot, `magma_cream`, catalyst |
| InfEnch2 | `blastProtection` | 1 | Magic 4, Armor 4, Entropy 4 | iron ingot, gunpowder (`gunpowder`, likely), catalyst |
| InfEnch3 | `projectileProtection` | 1 | Magic 4, Armor 4, Flight 4 | iron ingot, `arrow`, catalyst |
| InfEnch4 | `featherFalling` | 1 | Magic 4, Air 4, Flight 4 | `feather`, catalyst |
| InfEnch5 | `respiration` | 2 | Magic 4, Air 8, Water 8 | `reeds`, catalyst |
| InfEnch6 | `aquaAffinity` | 2 | Magic 4, Motion 8, Water 8 | `reeds`, slimeball (`slime_ball`, likely), catalyst |
| InfEnch7 | `thorns` | 2 | Magic 4, Weapon 8, Plant 8 | `deadbush`, `quartz`, catalyst |
| InfEnch8 | `sharpness` | 2 | Magic 4, Weapon 8 | `iron_sword`, catalyst |
| InfEnch9 | `smite` | 2 | Magic 4, Weapon 4, Undead 4 | `iron_sword`, `glowstone_dust` (glowstone dust, likely), catalyst |
| InfEnch10 | `baneOfArthropods` | 2 | Magic 4, Weapon 4, Beast 4 | `iron_sword`, resource 6 (Amber), catalyst |
| InfEnch11 | `knockback` | 1 | Magic 4, Weapon 3, Motion 3 | `piston`, catalyst |
| InfEnch12 | `fireAspect` | 3 | Magic 4, Weapon 4, Fire 8 | `iron_sword`, `blaze_powder`, catalyst |
| InfEnch13 | `looting` | 3 | Magic 4, Weapon 4, Greed 8 | `iron_sword`, `diamond`, catalyst |
| InfEnch14 | `efficiency` | 2 | Magic 4, Tool 4, Order 4 | `iron_pickaxe`, catalyst |
| InfEnch15 | `silkTouch` | 5 | Magic 16, Tool 16, Order 16, Harvest 16, Mine 16 | `iron_pickaxe`, `web` (web, likely), catalyst |
| InfEnch16 | `unbreaking` | 2 | Magic 4, Tool 4, Order 8 | `iron_pickaxe`, `obsidian`, catalyst |
| InfEnch17 | `fortune` | 3 | Magic 4, Tool 4, Greed 8 | `iron_pickaxe`, `diamond`, catalyst |
| InfEnch18 | `power` | 2 | Magic 4, Weapon 8 | `bow`, catalyst |
| InfEnch19 | `punch` | 2 | Magic 4, Weapon 3, Motion 3 | `piston`, catalyst |
| InfEnch20 | `flame` | 3 | Magic 4, Weapon 4, Fire 8 | `bow`, `blaze_powder`, catalyst |
| InfEnch21 | `infinity` | 5 | Magic 8, Weapon 16, Void 16, Exchange 16 | `bow`, `arrow`, catalyst |

Instability: none is set in these 22 calls (the Java passes no instability value; the instability for an enchantment infusion is therefore the API default, unverified). Cost growth with level: the Java gives one aspect list per enchantment, not per level; no per-level scaling is visible in lines 2340-2607. Max level is the third argument of each call and is the highest level the infusion accepts.

## Infusion recipes (`ThaumcraftApi.addInfusionCraftingRecipe`, lines 2760-3159 read)

Argument order per call: research key | output | instability | aspects | centre (the item on the altar's centre) | components in order (the altar's surrounding items). Output and centre are stacks. Items in components marked `X` are `quartz`. Rod craft costs are shown as `C(rod)` and are filled in from the wand rod section below.

| put key | research | output | instability | aspects | centre | components in order |
|---|---|---|---|---|---|---|
| WandRodBone | ROD_bone | wand rod meta 7 | 3 | Entropy 12, Magic 6, Undead 6 (Undead uses the blaze rod's cost, as written) | bone (bone, likely) | shard 6, shard 5 |
| WandRodSilverwood | ROD_silverwood | wand rod meta 2 | 5 | Air 9, Fire 9, Water 9, Earth 9, Order 9, Entropy 9, Magic 9 (cost 9) | blockMagicalLog meta 1 | shard 6, shard 0, shard 1, shard 2, shard 3, shard 4, shard 5 |
| WandRodPrimalStaff | ROD_primal_staff | wand rod meta 100 | 8 | Air, Fire, Water, Earth, Order, Entropy = C(primal_staff) each; Magic = 2 x C(primal_staff) | wand rod meta 2 | resource 15, rod meta 1, rod meta 3, rod meta 4, resource 15, rod meta 5, rod meta 6, rod meta 7 |
| FocusHellbat | FOCUSHELLBAT | focus hellbat | 3 | Fire 25, Air 15, Beast 15, Entropy 25 | magma_cream (blaze powder, likely) | X, shard 1, X, shard 0, X, shard 5 |
| FocusPortableHole | FOCUSPORTABLEHOLE | focus portable hole | 3 | Travel 25, Eldritch 10, Exchange 10, Entropy 25 | ender_pearl (ender pearl, likely) | X, shard 3, X, shard 0, X, shard 5 |
| FocusWarding | FOCUSWARDING | focus warding | 4 | Earth 25, Armor 25, Order 25, Mind 10 | nether_star (unverified) | resource 3, shard 3, X, shard 4, resource 3, shard 3, X, shard 4 |
| WandPed | WANDPED | stone device meta 5 | 3 | Aura 10, Magic 15, Exchange 15 | stone device meta 1 | gold_ingot (gold ingot, likely), diamond (diamond, likely), resource 15, diamond |
| WandPedFocus | WANDPEDFOC | stone device meta 8 | 4 | Order 10, Magic 15, Exchange 10 | comparator (unverified) | (shard 3, resource 8) x4, in that order |
| NodeStabilizerAdv | NODESTABILIZERADV | stone device meta 10 | 10 | Aura 32, Magic 16, Order 16, Energy 16 | stone device meta 9 | resource 1, redstone_block (unverified), resource 0, redstone_block, resource 1, redstone_block, resource 0, redstone_block |
| JarBrain | JARBRAIN | jar meta 1 | 4 | Mind 10, Senses 10, Undead 20 | jar meta 0 | zombie brain item, spider_eye (unverified), water_bucket (unverified), spider_eye |
| AdvancedGolem | ADVANCEDGOLEM | golem placer meta 32767 with NBT advanced=1 (the Object[] output) | 3 | Mind 8, Senses 8, Life 8 | redstone (unverified) | glowstone_dust (glowstone dust), gunpowder (gunpowder), jar meta 0, zombie brain item |
| HoverHarness | HOVERHARNESS | hover harness item | 6 | Flight 32, Energy 32, Mechanism 32, Travel 16 | leather_chestplate (unverified) | shard 0, shard 0, wooden device meta 6, wooden device meta 6, comparator, gold_ingot, gold_ingot, iron_ingot, iron_ingot |
| HoverGirdle | HOVERGIRDLE | girdle hover | 8 | Flight 16, Energy 32, Air 32, Travel 16 | bauble blank meta 2 | shard 0, feather (arrow, likely), gold_ingot, shard 3, feather, gold_ingot |
| VisAmulet | VISAMULET | amulet vis meta 1 | 6 | Aura 24, Energy 64, Magic 64, Void 24 | bauble blank meta 0 | resource 15, crystal meta 6, crystal meta 6, resource 15, crystal meta 6, crystal meta 6 |
| RunicAmulet | RUNICARMOR | amulet runic meta 0 | 4 | Armor 20, Magic 35, Energy 35 | bauble blank meta 0 | resource 15, resource 6, resource 7, resource 1, resource 1, inkwell |
| RunicAmuletEmergency | RUNICEMERGENCY | amulet runic meta 1 | 7 | Armor 20, Magic 35, Earth 32, Void 32 | amulet runic meta 0 | shard 6, shard 3, shard 3, potionitem meta 8233 (potion, unverified), shard 3, shard 3 |
| RunicRing | RUNICARMOR | ring runic meta 1 | 3 | Armor 10, Magic 25, Energy 25 | bauble blank meta 1 | resource 15, resource 6, resource 7, resource 1, inkwell |
| RunicRingCharged | RUNICCHARGED | ring runic meta 2 | 6 | Armor 16, Magic 16, Energy 64 | ring runic meta 1 | shard 6, shard 1, shard 1, potionitem meta 8226, shard 1, shard 1 |
| RunicRingHealing | RUNICHEALING | ring runic meta 3 | 6 | Armor 16, Magic 16, Water 32, Heal 32 | ring runic meta 1 | shard 6, shard 2, shard 2, potionitem meta 8257, shard 2, shard 2 |
| RunicGirdle | RUNICARMOR | girdle runic meta 0 | 4 | Armor 30, Magic 50, Energy 50 | bauble blank meta 2 | resource 15, resource 6, resource 7, resource 1, resource 1, resource 1, inkwell |
| RunicGirdleKinetic | RUNICKINETIC | girdle runic meta 1 | 7 | Armor 33, Magic 55, Air 64 | girdle runic meta 0 | shard 6, shard 0, shard 0, potionitem meta 16428, shard 0, shard 0 |

| RunicGirdleKinetic_2 | RUNICKINETIC | girdle runic meta 1 | 7 | Armor 33, Magic 55, Air 64 | girdle runic meta 0 | shard 6, shard 0, shard 0, potionitem meta 24620 (potion, unverified), shard 0, shard 0 |

`InfusionRunicAugmentRecipe` is registered at line 3176-3177 as a crafting recipe (not a put row); it is a behaviour, not a row.

Gated by `Config.allowMirrors` (lines 3178-3224):

| put key | research | output | instability | aspects | centre | components in order |
|---|---|---|---|---|---|---|
| Mirror | MIRROR | mirror meta 0 | 1 | Travel 8, Darkness 8, Exchange 8 | resource 10 | gold_ingot, gold_ingot, gold_ingot, ender_pearl (ender pearl, likely) |
| MirrorHand | MIRRORHAND | hand mirror item | 5 | Tool 16, Travel 16 | mirror meta 0 | stick (unverified), compass (unverified), map (unverified) |
| MirrorEssentia | MIRRORESSENTIA | mirror meta 6 | 2 | Travel 8, Water 8, Exchange 8 | resource 10 | iron_ingot, iron_ingot, iron_ingot, ender_pearl |

Ungated rows (lines 3227-3347 read so far):

| put key | research | output | instability | aspects | centre | components in order |
|---|---|---|---|---|---|---|
| ElementalAxe | ELEMENTALAXE | elemental axe item | 1 | Water 16, Tree 8 | thaumium axe item | shard 2, shard 2, diamond (diamond, likely), magical log meta 0 |
| ElementalPick | ELEMENTALPICK | elemental pick item | 1 | Fire 8, Mine 8, Senses 8 | thaumium pick item | shard 1, shard 1, diamond, magical log meta 0 |
| ElementalSword | ELEMENTALSWORD | elemental sword item | 1 | Air 8, Motion 8, Energy 8 | thaumium sword item | shard 0, shard 0, diamond, magical log meta 0 |
| ElementalShovel | ELEMENTALSHOVEL | elemental shovel item | 1 | Earth 16, Craft 8 | thaumium shovel item | shard 3, shard 3, diamond, magical log meta 0 |
| ElementalHoe | ELEMENTALHOE | elemental hoe item | 1 | Harvest 8, Plant 8, Earth 8 | thaumium hoe item | shard 4, shard 5, diamond, magical log meta 0 |
| BootsTraveller | BOOTSTRAVELLER | traveller boots item | 1 | Flight 25, Travel 25 | leather_boots (likely leather boots, unverified) | shard 0, shard 0, resource 7, resource 7, feather, fish meta 32767 (unverified) |
| CoreAlchemy | COREALCHEMY | golem core meta 6 | 2 | Magic 15, Water 15, Motion 15 | golem core meta 5 | jar meta 0, potionitem, potionitem, potionitem |
| CoreSorting | CORESORTING | golem core meta 10 | 3 | Void 16, Exchange 16, Hunger 16, Greed 16 | zombie brain item | golem core meta 0, comparator, golem core meta 1, paper |
| CoreLumber | CORELUMBER | golem core meta 7 | 2 | Tool 16, Tree 16, Harvest 16 | golem core meta 3 | elemental axe item, iron_axe x3 (unverified) |
| CoreFishing | COREFISHING | golem core meta 11 | 3 | Water 16, Harvest 16, Beast 16 | golem core meta 3 | fishing_rod (fishing rod, likely), fish meta 0, fish meta 3, fish meta 1 |
| CoreUse | COREUSE | golem core meta 8 | 3 | Tool 20, Mechanism 20, Man 20 | golem core meta 1 | comparator, flint_and_steel (unverified), shears (unverified), lever (unverified) |
| ArcaneBore | ARCANEBORE | wooden device meta 5 | 4 | Energy 16, Mine 32, Mechanism 32, Void 16, Motion 16 | piston (piston, likely) | wooden device meta 6, wooden device meta 6, gold_ingot, gold_ingot, diamond_pickaxe (unverified), diamond_shovel (unverified), shard 0, shard 3 |
| TravelTrunk | TRAVELTRUNK | trunk spawner item | 3 | Motion 4, Soul 4, Travel 4, Void 16 | hungry chest block | iron_ingot, wooden device meta 6, golem placer meta 1, wooden device meta 6 |
| LampGrowth | LAMPGROWTH | metal device meta 8 | 4 | Plant 16, Light 8, Life 16 | metal device meta 7 | gold_ingot, dye meta 15, shard 3, gold_ingot, dye meta 15, shard 3 |
| LampFertility | LAMPFERTILITY | metal device meta 13 | 4 | Beast 16, Life 16, Light 8 | metal device meta 7 | gold_ingot, wheat (unverified), shard 1, gold_ingot, carrot (unverified), shard 1 |
| ThaumiumFortressHelm | ARMORFORTRESS | fortress helm item | 3 | Metal 24, Armor 16, Magic 16 | thaumium helm item | resource 2, resource 2, gold_ingot, gold_ingot, emerald (unverified) |
| ThaumiumFortressChest | ARMORFORTRESS | fortress chest item | 3 | Metal 24, Armor 24, Magic 16 | thaumium chest item | resource 2 x4, gold_ingot, leather (leather, likely) |
| ThaumiumFortressLegs | ARMORFORTRESS | fortress legs item | 3 | Metal 24, Armor 20, Magic 16 | thaumium legs item | resource 2 x3, gold_ingot, leather |
| VoidRobeHelm | ARMORVOIDFORTRESS | void robe helm item | 6 | Metal 16, Senses 16, Armor 16, Cloth 16, Magic 16, Eldritch 16, Void 16 | void helm item | goggles item, resource 7, resource 7, resource 14, resource 7, resource 7 |
| VoidRobeChest | ARMORVOIDFORTRESS | void robe chest item | 6 | Metal 24, Armor 24, Cloth 24, Magic 16, Eldritch 16, Void 24 | void chest item | robe chest item, resource 16, resource 2, resource 14, resource 7, leather |
| VoidRobeLegs | ARMORVOIDFORTRESS | void robe legs item | 6 | Metal 20, Armor 20, Cloth 20, Magic 16, Eldritch 16, Void 20 | void legs item | robe legs item, resource 16, resource 2, resource 14, resource 7, leather |
| HelmGoggles | HELMGOGGLES | data `goggles` = byte 1 set on the centre | 5 | Senses 32, Aura 16, Armor 16 | fortress helm item, any meta | slime_ball (slimeball, likely), goggles item any meta |
| MaskGrinningDevil | MASKGRINNINGDEVIL | data `mask` = int 0 set on the centre | 8 | Mind 64, Heal 64, Armor 16 | fortress helm item, any meta | dye meta 0, iron_ingot, leather, blockCustomPlant meta 2, zombie brain item, iron_ingot |
| MaskAngryGhost | MASKANGRYGHOST | data `mask` = int 1 set on the centre | 8 | Entropy 64, Death 64, Armor 16 | fortress helm item, any meta | dye meta 15, iron_ingot, leather, poisonous_potato (unverified), skull meta 1 (unverified), iron_ingot |
| MaskSippingFiend | MASKSIPPINGFIEND | data `mask` = int 2 set on the centre | 8 | Undead 64, Life 64, Armor 16 | fortress helm item, any meta | dye meta 1, iron_ingot, leather, ghast_tear (unverified), milk_bucket (unverified), iron_ingot |
| SanityCheck | SANITYCHECK | sanity checker item | 4 | Mind 24, Senses 24, Eldritch 8 | thaumometer item | resource 10, zombie brain item, diamond |
| EssentiaReservoir | ESSENTIARESERVOIR | essentia reservoir block | 6 | Water 8, Void 8, Magic 8, Exchange 8 | tube meta 4 | resource 16, jar meta 0, jar meta 0, resource 16, jar meta 0, jar meta 0 |
| SinStone | SINSTONE | compass stone item | 5 | Senses 8, Darkness 8, Eldritch 8, Aura 8 | flint (unverified) | resource 1, shard 4, resource 9, shard 5 |
| PrimalCrusher | PRIMALCRUSHER | primal crusher item | 6 | Mine 24, Tool 24, Entropy 16, Void 16, Weapon 16, Eldritch 16, Greed 16 | eldritch object meta 3 | resource 15, void pick any meta, void shovel any meta, resource 15, elemental pick any meta, elemental shovel any meta |
| EldritchEye | OCULUS | eldritch object item | 5 | Eldritch 64, Void 16, Darkness 16, Travel 16 | ender_eye (unverified) | resource 17, gold_ingot |

Mask and helm rows set data on the centre item (the fortress helm), they do not craft a new item; the output column is that data.

All infusion crafting rows (2760-3779) are read.

## Wand caps and rods (`ConfigItems` `WandCap(` and `WandRod(`)

Found with `python scripts/java_outline.py find` (`make java-find` cannot take a parenthesis). Caps are `WAND_CAP_*` in `ConfigItems`; the cost is the last argument of `new WandCap(...)`.

| cap tag | discount | item (`itemWandCap`) | craft cost | special aspects |
|---|---|---|---|---|
| iron | 1.1 | meta 0 | 1 | none |
| gold | 1.0 | meta 1 | 3 | none |
| thaumium | 0.9 | meta 2 | 6 | none |
| void | 0.8 | meta 7 | 9 | none |
| copper | 1.1 | meta 3 | 2 | Order, Entropy (special discount 1.0) |
| silver | 1.0 | meta 4 | 4 | Air, Earth, Fire, Water (special discount 0.95); registered only if `Config.foundSilverIngot` |

Rods are `WAND_ROD_*` in `ConfigItems`; the craft cost is the fourth argument of `new WandRod(...)`.

| rod tag | capacity | item (`itemWandRod` unless noted) | craft cost | on-update aspect |
|---|---|---|---|---|
| wood | 25 | `Items.stick` (stick) | 1 | none |
| greatwood | 50 | meta 0 | 3 | none |
| obsidian | 75 | meta 1 | 6 | Earth |
| blaze | 75 | meta 6 | 6 | Fire |
| ice | 75 | meta 3 | 6 | Water |
| quartz | 75 | meta 4 | 6 | Order |
| bone | 75 | meta 7 | 6 | Entropy |
| reed | 75 | meta 5 | 6 | Air |
| silverwood | 100 | meta 2 | 9 | none |
| primal_staff | not found | meta 100 (in ROD_primal_staff row) | not found | not found |

## Row count per kind against registrations

- Compound entries: 9 recipe keys (Thaumonomicon, ArcTable, ResTable, Crucible, InfernalFurnace, InfusionAltar, NodeJar, Thaumatorium, AdvAlchemyFurnace), plus 1 trigger-only block (`blockEldritch`).
- Compound entries from `initializeCompoundRecipes`: 9 recipe keys (Thaumonomicon, ArcTable, ResTable, Crucible, InfernalFurnace, InfusionAltar, NodeJar, Thaumatorium, AdvAlchemyFurnace) plus trigger-only blocks.
- Infusion enchantments: 22 rows (InfEnchRepair, InfEnchHaste, InfEnch0-InfEnch21), all with research `INFUSIONENCHANTMENT`.
- Infusion crafting recipes: 55 rows, 3 of them (Mirror, MirrorHand, MirrorEssentia) gated by `Config.allowMirrors`; plus the `InfusionRunicAugmentRecipe` registration.
- Wand caps: 6 (iron, gold, thaumium, void, copper, silver). Wand rods: 9 (wood, greatwood, obsidian, blaze, ice, quartz, bone, reed, silverwood), plus primal_staff with no registration found.

## Unclear

- The size triple: for every compound entry the first integer is 1 or 3 and the last is 1 to 3. The Java order is width, height, depth or width, depth, height; the layer order is not stated in the Java, so the ingredient list is recorded as written and the axis mapping is unverified.
- The vanilla `field_` identifiers in this part are named from the 1.7.10 mappings only by guess; the entries marked "unverified" need a block name check before the port.
- WandRodPrimalStaff uses `WandRod.rods.get("primal_staff")`, but no `new WandRod(` with that tag was found in `ConfigItems`; its craft cost and therefore its aspects are unresolved.
- ROD_bone's Undead amount uses the blaze rod's cost (`rods.get("blaze")`), as written in the Java.
- Enchantment instability and per-level cost growth are not in lines 2340-2607; the API default applies (unverified).
- Item names in the enchantment table are guesses from the field IDs unless marked otherwise; `diamond` is diamond in 1.7.10 (likely), not gold.
