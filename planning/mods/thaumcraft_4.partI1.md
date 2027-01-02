# Thaumcraft 4.2.3.5 (1.7.10) outline, part I1: items, materials, equipment, armour, baubles, enchantments

Source: `assets/decompiled/Thaumcraft-1.7.10-4.2.3.5`. Jar: `assets/agrarian/mods/Thaumcraft-1.7.10-4.2.3.5.jar`.
Scope: this part covers sections 1-6 of the slice brief. Stack size, durability and rarity are listed only where the read code showed them; everything else is marked unverified.

## 1. Item list (common/config/ConfigItems)

ConfigItems registers each item in `initializeItems()` with `GameRegistry.registerItem(item, name, "Thaumcraft")`. The field list (lines 131-241) names 111 item fields. Shown names come from `assets/thaumcraft/lang/en_US.lang` (`item.*.name`).

Item fields and the class each is built from (fields 131-241, class from the import list):

| Field | Class | Subtypes / shown names (en_US) |
|---|---|---|
| itemWandCasting | ItemWandCasting | Wand (name built from cap, rod and object word) |
| itemWandCap | ItemWandCap | Iron Cap, Gold Cap, Charged Thaumium Cap, Copper Cap, Charged Silver Cap, Inert Silver Cap, Inert Thaumium Cap, Charged Void metal Cap, Inert Void metal Cap (meta 0-8) |
| itemWandRod | ItemWandRod | Greatwood, Obsidian, Silverwood, Icy, Quartz, Reed, Blazing, Bone rods (meta 0-7); matching Staff Cores (meta 50-57); Staff Core of the Primal (meta 100) |
| itemFocusPouch | ItemFocusPouchBauble | Focus Pouch |
| itemFocusFire | ItemFocusFire | Wand Focus: Fire |
| itemFocusFrost | ItemFocusFrost | Wand Focus: Frost |
| itemFocusShock | ItemFocusShock | Wand Focus: Shock |
| itemFocusTrade | ItemFocusTrade | Wand Focus: Equal Trade |
| itemFocusExcavation | ItemFocusExcavation | Wand Focus: Excavation |
| itemFocusHellbat | ItemFocusHellbat | Wand Focus: Nine Hells |
| itemFocusWarding | ItemFocusWarding | Wand Focus: Warding |
| itemFocusPrimal | ItemFocusPrimal | Wand Focus: Primal |
| itemFocusPortableHole | ItemFocusPortableHole | Wand Focus: Portable Hole |
| itemFocusPech | ItemFocusPech | Wand Focus: Pech's Curse |
| itemEssence | ItemEssence | Glass Phial (meta 0), Phial of Essentia (meta 1) |
| itemWispEssence | ItemWispEssence | Ethereal Essence |
| itemCrystalEssence | ItemCrystalEssence | Crystallized Essence |
| itemResource | ItemResource | 0 Alumentum, 1 Nitor, 2 Thaumium Ingot, 3 Quicksilver, 4 Magic Tallow, 5 Zombie Brain (defunct), 6 Amber, 7 Enchanted Fabric, 8 Vis Filter, 9 Knowledge Fragment, 10 Mirrored Glass, 11 Tainted Goo, 12 Taint Tendril, 13 Jar Label, 14 Salis Mundus, 15 Primal Charm, 16 Void metal Ingot, 17 Void Seed, 18 Gold Coin |
| itemShard | ItemShard | 0 Air, 1 Fire, 2 Water, 3 Earth, 4 Order, 5 Entropy, 6 Balanced Shard |
| itemNugget | ItemNugget | 0 Iron, 1 Copper, 2 Tin, 3 Silver, 4 Lead, 5 Quicksilver Drop, 6 Thaumium, 7 Void metal Nugget; clusters 16 Iron, 17 Copper, 18 Tin, 19 Silver, 20 Lead, 21 Cinnabar, 31 Gold |
| itemNuggetChicken / Beef / Pork / Fish | ItemNuggetEdible | Chicken, Beef, Pork, Fish Nugget |
| itemTripleMeatTreat | ItemTripleMeatTreat | Triple Meat Treat |
| itemPhotoPlate | (not in lang) | unverified |
| itemManaBean | ItemManaBean | Mana Bean |
| itemZombieBrain | ItemZombieBrain | Zombie Brain |
| itemResearchNotes | ItemResearchNotes | Research Notes; "Unknown Knowledge"; "<Right click to reveal>" |
| itemInkwell | ItemInkwell | Scribing Tools |
| itemThaumonomicon | ItemThaumonomicon | Thaumonomicon |
| itemSpawnerEgg | ItemSpawnerEgg | (no lang name in list; unverified) |
| itemThaumometer | ItemThaumometer | Thaumometer |
| itemFlyingCarpet | (not in lang) | unverified |
| itemGolemPlacer | ItemGolemPlacer | Straw, Wood, Tallow, Clay, Flesh, Stone, Iron, Thaumium Golem (meta 0-7) |
| itemGolemBell | ItemGolemBell | Golemancer's Bell |
| itemGolemDecoration | ItemGolemDecoration | Accessory; 0 Top Hat, 1 Spectacles, 2 Bowtie, 3 Fez, 4 Dart Launcher, 5 Visor, 6 Iron Plating, 7 Mace Arm |
| itemGolemCore | ItemGolemCore | Golem Animation Core; subtypes 0 Fill, 1 Empty, 2 Gather, 3 Harvest, 4 Guard, 5 Decanting, 6 Alchemy, 7 Chop, 8 Use, 9 Butcher, 10 Sorting, 11 Fishing, 100 Blank |
| itemGolemUpgrade | ItemGolemUpgrade | Air, Earth, Fire, Water, Order, Entropy upgrades (meta 0-5) |
| itemArcaneDoor | ItemArcaneDoor | Arcane Door |
| itemJarFilled | ItemJarFilled | Jar of Essentia; Void Jar of Essentia |
| itemJarNode | ItemJarNode | Node in a Jar |
| itemKey | ItemKey | Iron Arcane Key (0), Gold Arcane Key (1) |
| itemHandMirror | ItemHandMirror | Magic Hand Mirror |
| itemTrunkSpawner | ItemTrunkSpawner | Traveling Trunk |
| itemResonator | ItemResonator | Essentia Resonator |
| itemBathSalts | ItemBathSalts | Purifying Bath Salts |
| itemBucketDeath | ItemBucketDeath | Bucket of Liquid Death |
| itemBucketPure | ItemBucketPure | Bucket of Purifying Fluid |
| itemEldritchObject | ItemEldritchObject | Eldritch Eye (0), Crimson Rites (1), Runed Tablet (2), Primordial Pearl (3), Eldritch Obelisk Placer (4) |
| itemSanitySoap | ItemSanitySoap | Sanitizing Soap |
| itemSanityChecker | ItemSanityChecker | Sanity Checker |
| itemBottleTaint | ItemBottleTaint | Bottled Taint |
| itemGoggles | ItemGoggles | Goggles of Revealing |
| itemBootsTraveller | ItemBootsTraveller | Boots of the Traveler |
| itemHelmetThaumium / itemChestThaumium / itemLegsThaumium / itemBootsThaumium | ItemThaumiumArmor | Thaumium Helm, Chestplate, Leggings, Boots |
| itemShovelThaumium / itemPickThaumium / itemAxeThaumium / itemHoeThaumium / itemSwordThaumium | ItemThaumiumShovel / Pickaxe / Axe / Hoe / Sword | Thaumium Shovel, Pickaxe, Axe, Hoe, Sword |
| itemShovelElemental / itemPickElemental / itemAxeElemental / itemHoeElemental / itemSwordElemental | ItemElementalShovel / Pickaxe / Axe / Hoe / Sword | Shovel of the Earthmover, Pickaxe of the Core, Axe of the Stream, Hoe of Growth, Sword of the Zephyr |
| itemHelmetFortress / itemChestFortress / itemLegsFortress / itemBootsFortress | ItemFortressArmor | Thaumium Fortress Helm, Cuirass, Thigh Guards; boots: unverified in lang |
| itemHelmetVoid / itemChestVoid / itemLegsVoid / itemBootsVoid | ItemVoidArmor | Void Helm, Chestplate, Leggings, Boots |
| itemShovelVoid / itemPickVoid / itemAxeVoid / itemHoeVoid / itemSwordVoid | ItemVoidShovel / Pickaxe / Axe / Hoe / Sword | Void Shovel, Pickaxe, Axe, Hoe, Sword |
| itemSwordCrimson | ItemCrimsonSword | Crimson Blade |
| itemHelmetVoidRobe / itemChestVoidRobe / itemLegsVoidRobe | ItemVoidRobeArmor | Void Thaumaturge Hood, Robe, Leggings |
| itemHelmetCultistRobe / itemChestCultistRobe / itemLegsCultistRobe | ItemCultistRobeArmor | Crimson Cult Hood, Robe, Leggings |
| itemBootsCultist | ItemCultistBoots | Crimson Cult Boots |
| itemHelmetCultistPlate / itemChestCultistPlate / itemLegsCultistPlate | ItemCultistPlateArmor | Crimson Cult Helm, Chestplate, Greaves |
| itemHelmetCultistLeaderPlate / itemChestCultistLeaderPlate / itemLegsCultistLeaderPlate | ItemCultistLeaderArmor | Crimson Praetor Helm, Chestplate, Greaves |
| itemLootbag | ItemLootBag | Common, Uncommon, Rare Treasure (meta 0-2) |
| itemBaubleBlanks | ItemBaubleBlanks | Mundane Amulet (0), Mundane Ring (1), Mundane Belt (2), Apprentices Ring of %TYPE (3) |
| itemAmuletRunic | ItemAmuletRunic | Amulet of Runic Shielding (0), Amulet of Emergency Shielding (1) |
| itemRingRunic | ItemRingRunic | Ring of Protection (0), Ring of Runic Shielding (1), Charged Ring of Shielding (2), Revitalizing Ring of Shielding (3) |
| itemGirdleRunic | ItemGirdleRunic | Girdle of Runic Shielding (0), Kinetic Girdle of Shielding (1) |
| itemGirdleHover | ItemGirdleHover | Thaumostatic Girdle |
| itemAmuletVis | ItemAmuletVis | Vis Stone (0), Amulet of Vis Storage (1) |
| itemLegsRobe / itemChestRobe / itemBootsRobe | ItemRobeArmor | Thaumaturge's Leggings, Robe, Boots |
| itemHoverHarness | ItemHoverHarness | Thaumostatic Harness |
| itemBowBone | ItemBowBone | Bow of Bone |
| itemPrimalArrow | ItemPrimalArrow | Air, Fire, Water, Earth, Order, Entropy Arrow (meta 0-5) |
| itemCompassStone | ItemCompassStone | Sinister Lodestone |
| itemPrimalCrusher | ItemPrimalCrusher | Primal Crusher |

Stack size, max durability and rarity per item: not extracted in this pass; unverified. Only the tool and armour materials (section 2) and the crimson blade's rarity hook (ItemCrimsonSword: `func_77613_e` returns a rarity) are known. Remaining item classes need one more read each.

## 2. Tool and armour materials (ThaumcraftApi, static fields 34-41)

Tool materials (`EnumHelper.addToolMaterial(name, harvestLevel, maxUses, efficiency, damage, enchantability)`):

| Name | Harvest level | Uses | Efficiency | Damage | Enchantability |
|---|---|---|---|---|---|
| THAUMIUM | 3 | 400 | 7.0 | 2.0 | 22 |
| VOID | 4 | 150 | 8.0 | 3.0 | 10 |
| THAUMIUM_ELEMENTAL | 3 | 1500 | 10.0 | 3.0 | 18 |
| CVOID (crimson blade, ItemCrimsonSword) | 4 | 200 | 8.0 | 3.5 | 20 |

Armour materials (`EnumHelper.addArmorMaterial(name, durabilityMultiplier, int[4] damageReduction {boots, legs, chest, helm}, enchantability)`):

| Name | Durability multiplier | Reduction {boots, legs, chest, helm} | Enchantability |
|---|---|---|---|
| THAUMIUM | 25 | {2, 6, 5, 2} | 25 |
| SPECIAL (goggles, robes, traveller boots, girdles) | 25 | {1, 3, 2, 1} | 25 |
| FORTRESS | 40 | {3, 7, 6, 3} | 25 |
| VOID | 10 | {3, 7, 6, 3} | 10 |
| VOIDFORTRESS | 18 | {4, 8, 7, 4} | 10 |

Vanilla durability per slot = base slot value times the multiplier; the vanilla base values are not in this source and are unverified here.

Enchantment ids held by ThaumcraftApi (fields 42-46, values set at init): enchantFrugal, enchantPotency, enchantWandFortune, enchantHaste, enchantRepair. Their levels are in section 6.

## 3. Equipment (common/items/equipment)

Read so far: ItemElementalAxe, ItemPrimalCrusher, ItemBowBone, ItemPrimalArrow. Not yet read: ItemThaumium* and ItemVoid* tools (plain tool classes, same base as vanilla).

- Elemental Sword (ItemElementalSword, THAUMIUM_ELEMENTAL): rarity rare, repaired by Thaumium Ingot. Holding use (72000 ticks) gives flight-like hover: falling velocity halved each tick (/1.2), upward lift +0.08 per tick, vertical speed capped to reset to 0.2 above 0.5. Every 20 ticks of use costs 1 durability. Every tick it pushes non-player entities within 2.5 blocks outward (strength 1/2.5 over distance). Plays a wind sound and smoke spiral on the client.
- Elemental Pickaxe (ItemElementalPickaxe): rarity rare, Thaumium Ingot repair. Tool class pickaxe. Left-click on a non-player mob sets it on fire for 2 seconds. Right-click on a block costs 5 durability and starts a 5-second scan (radius 8) on the client, with the wand-fail sound on the server side.
- Elemental Hoe (ItemElementalHoe): harvest level 5 (func_77619_b returns 5), rarity rare, Thaumium Ingot repair. Acts as bonemeal in a 3x3 area around the clicked block. If no bonemeal effect, a custom plant at meta 0 grows a great tree for 5 durability (if durability allows 20 more), or a silver tree for 25 durability; otherwise 1 durability is spent with a sparkle. Shift-click uses the vanilla hoe.
- Elemental Shovel (ItemElementalShovel, implements IArchitect): tool class shovel, rarity rare, Thaumium Ingot repair. Right-click on a block flattens a 3x3 area (orientation set by a stored mode byte, face-dependent offsets). Full logic beyond the first 120 lines is unverified.
- Crimson Blade (ItemCrimsonSword, CVOID): rarity rare, repaired by Enchanted Fabric (resource meta 15). On hit: target gets Weakness for 3 seconds and Slowness (potion 2) for 6 seconds (player-on-player only on a server with PvP). Holding in inventory drains 1 durability every 20 ticks while the stack is damaged (unless it is undamaged). Warp value 2. Tooltip line "sapgreat" (Greater Sap-gold tooltip).

- Elemental Axe (ItemElementalAxe, material THAUMIUM_ELEMENTAL): rarity rare. Repaired by a Thaumium Ingot (item resource meta 2). Right-click starts use with a 72000-tick use duration (bow-style hold). While held, every dropped item entity within 10 blocks is pulled toward the player at 0.3 per tick, each velocity axis clamped to +/-0.35. Tool classes: axe.
- Primal Crusher (ItemPrimalCrusher, material PRIMALVOID): harvest level 5, 500 uses, efficiency 8.0, damage 4.0, enchantability 20. Attack damage base 3.5. Tool classes: shovel, pickaxe. Effective on a fixed block set (stone, ores, glass, dirt-type, netherrack and similar, plus taint blocks and taint fibres). Can harvest any block except materials of Material.ice, glass-like and plant-like kinds (the three excluded materials in func_150897_b). Implements IRepairable and IWarpingGear.
- Bone Bow (ItemBowBone): 1 stack, 512 durability, bow pull keeps the vanilla 3-frame pull icons. Holding past 18 ticks stops use (player.stopUsingItem). Release: draw f = charge/10, f = (f*f + 2f)/3, minimum 0.1 (under 0.1 no arrow), capped at 1.0; arrow velocity f*2.5; base damage +0.5; Power adds k*0.5+0.5 damage per level; Punch level adds knockback; Flame sets fire 100 ticks. Each shot costs 1 durability. Arrow is consumed from the inventory unless creative or Infinity. Fires with vanilla random.bow sound. Implements IRepairable.
- Primal Arrow (ItemPrimalArrow): stack 64, no durability, 6 aspect subtypes meta 0-5 (Air, Fire, Water, Earth, Order, Entropy), icons el_arrow_* per aspect. Creative tab tabTC; all 6 listed in the creative tab. Materials from section 2: thaumium tools use THAUMIUM, void tools VOID, elemental tools THAUMIUM_ELEMENTAL, crimson blade CVOID.

## 4. Armour (common/items/armor)

Slot index used below is the vanilla armour type: 0 helm, 1 chest, 2 legs, 3 boots.

- Goggles of Revealing (ItemGoggles, SPECIAL): durability 350, runic charge 0. Implements vis discount, reveal and goggles behaviour. Vis discount shown in the tooltip (value per aspect not read; unverified). Icon gogglesrevealing.
- Robes (ItemRobeArmor, SPECIAL material, rarity uncommon, runic charge 0): chest, legs and boots pieces, each with a base robe layer and an overlay layer. Robe colour is stored in the stack NBT "color"; default colour 6961280. Robe textures robes_1 and robes_2 (plus overlay). Repaired by Enchanted Fabric (resource meta 7). Vis discount: 1 on boots (slot 3), 2 on every other slot. Icons clothchest, clothlegs, clothboots and their over variants.
- Traveller Boots (ItemBootsTraveller, SPECIAL): read pending; numbers unverified.
- Thaumium armour (ItemThaumiumArmor, THAUMIUM): vanilla armour behaviour with thaumium damage reduction {helm 2, chest 5, legs 6, boots 2} from section 2 (order by slot: boots 2, legs 6, chest 5, helm 2). Repaired by Thaumium Ingot. Read pending for extra behaviour.
- Void armour (ItemVoidArmor, VOID): material reduction {boots 3, legs 7, chest 6, helm 3}, durability multiplier 10. Read pending for extra behaviour.
- Void robes (ItemVoidRobeArmor, VOIDFORTRESS): read pending; material values from section 2.
- Cultist robes, cultist boots, cultist plate and Praetor plate: read pending.
- Thaumium Fortress armour (ItemFortressArmor, FORTRESS, durability multiplier 40, reduction {boots 3, legs 7, chest 6, helm 3}): sets exist for helm, chest and legs only (no fortress boots icon). Icons thaumiumfortresshelm, thaumiumfortresschest, thaumiumfortresslegs. Model: helm and boots use half-size model (scale 0.5), chest and legs use full (scale 1.0); each slot shows only its own body parts. Masks (Grinning Devil, Angry Ghost, Sipping Fiend) and the set bonus are unverified; read pending.
- Hover Harness (ItemHoverHarness, ArmorMaterial from ItemArmor base, durability 400, rarity epic, repaired by the vanilla item in field Items.field_151043_k, unverified name): it is a chest-slot item. Vis discount: 5 for Air, 2 for every other aspect. Runic charge 0. Right-click opens GUI id 17 (container with an inventory of stored fuel jar items). Each armour tick for non-creative players it calls the Hover handler (flight numbers unverified; the Hover class is not in the outline search and is not read). Tooltip shows the stored jar's aspects, known ones by name, unknown ones as "unknown". Icons hoverharness and lightningring. Texture hoverharness.png.

Still unread: Traveller Boots numbers, Void armour extras, Void Robes, Cultist sets, masks and fortress set bonus, hover flight/vis numbers.

## 5. Baubles and runic shielding (common/items/baubles)

Runic shielding base (api ItemRunic): holds a fixed charge value, returned by getRunicCharge.

- Amulet of Runic Shielding and Emergency Shielding (ItemAmuletRunic, subtypes 0-1): runic charge 8, stack 1, durability 0 (no damage), not repairable, creative tab tabTC, glint. Bauble amulet slot.
- Ring of Protection, Runic Shielding, Charged Ring of Shielding, Revitalizing Ring of Shielding (ItemRingRunic, subtypes 0-3): runic charge 5, stack 1, durability 0, not repairable, glint. Bauble ring slot (two ring slots).
- Girdle of Runic Shielding and Kinetic Girdle of Shielding (ItemGirdleRunic, subtypes 0-1): runic charge 10, stack 1, durability 0, not repairable, glint. Bauble belt slot.
- Runic charge recharge delay, the per-hit vis cost, and what each subtype does on tick: unverified; the ItemRunic base only stores the charge, the behaviour sits in the event handler and is not read.
- Vis Stone and Amulet of Vis Storage (ItemAmuletVis, subtypes 0-1, implements IBauble and IRunicArmor): lang text "Slowly recharges held wands". Class has 22 methods, 28-236; vis numbers unverified, read pending.
- Thaumostatic Girdle (ItemGirdleHover): read pending; numbers unverified.
- Mundane Amulet, Mundane Ring, Mundane Belt, Apprentice's Ring of %TYPE (ItemBaubleBlanks, meta 0-3): blank bauble shells, stack 1 each; no numbers read.

## 6. Enchantments (common/lib/enchantment)

Enchantment ids are the five fields in ThaumcraftApi lines 42-46. Each class sets its name and its cost curve (min cost by level; max cost = min + 50 where noted). Effects are read only for the cost lines; effect strength is unverified.

- Frugal (EnchantmentFrugal, applies to all items): min cost 5 + 11*(level-1), max cost min + 50. Effect (wand/tool crafting cost reduction): unverified.
- Potency (EnchantmentPotency, all items): min cost 10 + 11*(level-1). Max cost and effect: unverified.
- Repair (EnchantmentRepair, all items): min cost 20 + 10*(level-1). Effect: unverified.
- Wand Fortune (EnchantmentWandFortune, all items): min cost 15 + 9*(level-1). Effect: unverified.
- Haste (EnchantmentHaste, armour type): min cost 15 + 9*(level-1), max cost min + 50. Effect: unverified.
- Max level for each: unverified (the vanilla default of 1 applies unless the constructor sets it; not read).

## Oddities and bugs

- ConfigItems registers `item.ItemLootBag` and `item.ItemNugget.21` with trailing spaces in lang text (Cinnabar Cluster, Research Notes line 2). Recommendation: trim in the port.
- Lang has `item.ItemZombieBrain` and `item.ItemResource.5` both named Zombie Brain (defunct). Recommendation: one item only, the defunct subtype is dropped.
- WandRod gold cap entry `item.Wand.gold.cap` vs `item.WandCap.1.name` differ in naming. Recommendation: use the WandCap lang names.
- Unverified: itemPhotoPlate, itemFlyingCarpet and the fortress boots have no lang name in this pass.
