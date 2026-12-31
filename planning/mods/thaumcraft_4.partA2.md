# Thaumcraft 4.2.3.5 - base aspect table (slice A2)

Source: `thaumcraft/common/config/ConfigAspects.java` (registerEntityAspects, registerItemAspects). Each line is one registration, in source order. Format: `key: aspect n, aspect n`. Aspect tags are the short names from partA (`aer`, `terra`, ...). `REMOVE` = `remove()` on the list. `MERGE` = `merge()` (max per aspect, see partA). Keys in quotes are ore dictionary names; `new ItemStack(...)` keys are given as `Items/Blocks.field_<id>` (obfuscated field id, meta after comma) or `ConfigItems/ConfigBlocks.<name>`; the vanilla name for a field id is unverified in this pass. Duplicate registrations kept as written.

## Entity tags (registerEntityAspects)
Zombie: undead 2, man 1, earth 1
Giant: undead 4, man 3, earth 3
Skeleton: undead 3, man 1, earth 1
Skeleton (NBT SkeletonType=1): undead 4, man 1, fire 2
Creeper: plant 2, fire 2
Creeper (NBT powered=1): plant 3, fire 3, energy 3
EntityHorse: beast 4, earth 1, air 1
Pig: beast 2, earth 2
XPOrb: mind 5
Sheep: beast 2, earth 2
Cow: beast 3, earth 3
MushroomCow: beast 3, plant 1, earth 2
SnowMan: cold 3, water 1
Ozelot: beast 3, entropy 3
Chicken: beast 2, flight 2, air 1
Squid: beast 2, water 2
Wolf: beast 3, earth 3
Bat: beast 1, flight 1, air 1
Boat: mechanism 2, water 2
Spider: beast 3, entropy 2
Slime: slime 2, water 2
Ghast: undead 3, fire 2
PigZombie: undead 4, fire 2
Enderman: eldritch 4, travel 2, air 2
CaveSpider: beast 2, poison 2, earth 1
Silverfish: beast 1, earth 1
Blaze: eldritch 4, fire 1
LavaSlime: slime 3, fire 2
EnderDragon: eldritch 20, beast 20, entropy 20
WitherBoss: undead 20, entropy 20, fire 15
Witch: man 3, magic 2, fire 1
Villager: man 3, air 2
VillagerGolem: metal 4, earth 3
MinecartRideable: mechanism 3, air 2
MinecartChest: mechanism 3, air 1, void 1
MinecartFurnace: mechanism 3, air 1, fire 1
MinecartTNT: mechanism 3, air 1, fire 1
MinecartHopper: mechanism 3, air 1, exchange 1
MinecartSpawner: mechanism 3, air 1, magic 1
EnderCrystal: eldritch 3, magic 3, heal 3
ItemFrame: senses 3, cloth 1
Painting: senses 5, cloth 3
Thaumcraft.PrimalOrb: air 5, entropy 10, magic 10, energy 10
Thaumcraft.Firebat: beast 2, flight 1, fire 2
Thaumcraft.Pech (PechType=0): man 2, magic 2, exchange 2, greed 2
Thaumcraft.Pech (PechType=1): man 2, magic 2, exchange 2, weapon 2
Thaumcraft.Pech (PechType=2): man 2, magic 4, exchange 2
Thaumcraft.ThaumSlime: slime 2, magic 1, water 1
Thaumcraft.BrainyZombie: undead 3, man 1, mind 1, earth 1
Thaumcraft.GiantBrainyZombie: undead 4, man 2, mind 1, earth 2
Thaumcraft.Taintacle: taint 3, water 2
Thaumcraft.TaintacleTiny: taint 1, water 1
Thaumcraft.TaintSpider: taint 1, earth 1
Thaumcraft.TaintSpore: taint 2, air 2
Thaumcraft.TaintSwarmer: taint 2, air 2
Thaumcraft.TaintSwarm: taint 3, air 3
Thaumcraft.TaintedPig: taint 2, earth 2
Thaumcraft.TaintedSheep: taint 2, earth 2
Thaumcraft.TaintedCow: taint 3, earth 3
Thaumcraft.TaintedChicken: taint 2, flight 2, air 1
Thaumcraft.TaintedVillager: taint 3, air 2
Thaumcraft.TaintedCreeper: taint 2, fire 2
Thaumcraft.MindSpider: taint 2, fire 2
Thaumcraft.EldritchGuardian: eldritch 4, death 2, undead 4
Thaumcraft.EldritchOrb: eldritch 2, death 2
Thaumcraft.CultistKnight: eldritch 1, man 2, entropy 1
Thaumcraft.CultistCleric: eldritch 1, man 2, entropy 1
Thaumcraft.Wisp (NBT Type=<each aspect tag>, loop over all aspects): <that aspect> 2, magic 1, air 1
Thaumcraft.Golem: air 2, earth 2, magic 2

## Item and block tags (registerItemAspects)
"stone": earth 2
"cobblestone": earth 1, entropy 1
"logWood": tree 4
"plankWood": tree 1
"slabWood": tree 1
"stairWood": tree 1
"stickWood": tree 1
"treeSapling": tree 1, plant 2
"treeLeaves": plant 1
"dye*" (all 16 dyes, dyeBlack..dyeWhite): senses 1
"oreLapis": earth 1, senses 3
"oreDiamond": earth 1, greed 3, crystal 3
"gemDiamond": crystal 4, greed 4
"oreRedstone": earth 1, energy 2, mechanism 2
Blocks.lit_redstone_ore (lit redstone ore): earth 1, energy 3, mechanism 2
"oreEmerald": earth 1, greed 4, crystal 3
"gemEmerald": crystal 4, greed 5
"oreQuartz": earth 1, crystal 3
Items.quartz (quartz): crystal 1, energy 1
Items.gold_nugget (iron nugget item): metal 1
"nuggetIron": metal 1
"oreIron": earth 1, metal 3
"dustIron": metal 3, entropy 1
Items.iron_ingot (iron ingot): metal 4
"oreGold": earth 1, metal 2, greed 1
"dustGold": metal 2, entropy 1, greed 1
Items.gold_ingot (gold ingot): metal 3, greed 2
Blocks.coal_ore (redstone ore-like block): earth 1, energy 2, fire 1
Items.coal (any meta, 32767): energy 2, fire 2
"dustRedstone": energy 2, mechanism 1
"dustGlowstone": senses 1, light 2
"glowstone": senses 3, light 10
If Config.foundCopperIngot: "nuggetCopper": metal 1; "ingotCopper": metal 3, exchange 1; "dustCopper": metal 2, entropy 1, exchange 1; "oreCopper": metal 2, earth 1, exchange 1; ConfigItems.itemNugget meta 17: order 1, metal 5, earth 1, exchange 2
If Config.foundTinIngot: "nuggetTin": metal 1; "ingotTin": metal 3, crystal 1; "dustTin": metal 2, entropy 1, crystal 1; "oreTin": metal 3, entropy 1, crystal 1; itemNugget meta 18: order 1, metal 5, earth 1, crystal 2
If Config.foundSilverIngot: "nuggetSilver": metal 1; "ingotSilver": metal 3, greed 1; "dustSilver": metal 2, entropy 1, greed 1; "oreSilver": metal 3, entropy 1, greed 1; itemNugget meta 19: order 1, metal 5, earth 1, greed 2
If Config.foundLeadIngot: "nuggetLead": metal 1; "ingotLead": metal 3, order 1; "dustLead": metal 2, entropy 1, order 1; "oreLead": metal 3, entropy 1, order 1; itemNugget meta 20: order 1, metal 5, earth 1, order 2 (as written; the duplicate order key is kept, so the list ends up order 3 unless merged)
Blocks.bedrock (bedrock): void 16, entropy 16, earth 16, darkness 16
Blocks.dirt (dirt, any meta): earth 2
Blocks.dirt meta 2 (podzol-like): earth 1, plant 1
Blocks.farmland (farmland): earth 1, harvest 2
Blocks.sand (sand): earth 1, entropy 1
Blocks.grass (grass): earth 1, plant 1
Items.clay_ball (any meta): water 1, earth 1
Blocks.end_stone: earth 1, darkness 1
Blocks.gravel: earth 1, earth 1 (written twice, so earth 2 in effect)
Blocks.mycelium: earth 1, plant 1
Blocks.clay (any meta): earth 3, water 3
Blocks.hardened_clay (any meta): earth 4, fire 1
Blocks.stained_hardened_clay (any meta): earth 3, fire 1, senses 1
Items.brick (any meta): earth 1, fire 1
Items.netherbrick (any meta): fire 1
Blocks.soul_sand (any meta): earth 1, trap 1, soul 1
Blocks.netherrack (any meta): earth 1, earth 1, fire 1 (earth 2 in effect)
Blocks.nether_brick: earth 2, fire 1
Blocks.glass (glass, any meta): crystal 1
Blocks.stained_glass (any meta): crystal 1
Blocks.mossy_cobblestone (any meta): earth 1, plant 1, magic 1
Blocks.obsidian (any meta): earth 2, fire 2, darkness 1
Blocks.monster_egg (any meta): earth 2, beast 1, trap 1
Blocks.stonebrick meta 0 (any): earth 2
Blocks.stonebrick meta 1: (copy of meta 0) remove earth 1, add plant 1
Blocks.stonebrick meta 2: (copy) remove earth 1, add entropy 1
Blocks.stonebrick meta 3: (copy) remove earth 1, add order 1
Blocks.sandstone (any meta, complex): earth 1 remove earth 1 (empty)
Blocks.sandstone meta 1: (copy of stone) remove earth 1, add magic 1
Blocks.sandstone meta 2: (copy of stone) remove earth 1, add order 1
Blocks.tallgrass (any meta): plant 1, air 1
Blocks.double_plant (any meta): plant 1, air 1
Blocks.waterlily (any meta): plant 2, water 1
Blocks.deadbush (any meta): plant 1, entropy 1
Blocks.vine (any meta): plant 1
Items.wheat_seeds (any meta): plant 1
Items.melon_seeds (any meta): plant 1
Items.pumpkin_seeds (any meta): plant 1
Items.melon (any meta): hunger 1
Items.nether_wart: plant 1, magic 1
Blocks.red_flower (any meta): plant 1, life 1, senses 1
Blocks.yellow_flower (any meta): plant 1, life 1, senses 1
Blocks.cactus: plant 3, water 1, entropy 1
Blocks.brown_mushroom: plant 1, darkness 1, earth 1
Blocks.red_mushroom: plant 1, darkness 1, fire 1
Blocks.brown_mushroom_block (any meta): plant 2, darkness 1, earth 1
Blocks.red_mushroom_block (any meta): plant 2, darkness 1, fire 1
Items.reeds: plant 1, water 1, air 1
Items.wheat (wheat seeds): crop 2, hunger 1
Items.apple (apple-like): crop 2, hunger 1
Items.carrot: crop 1, hunger 1, senses 1
Items.potato: crop 1, hunger 1, earth 1
Items.baked_potato: crop 1, hunger 2
Items.poisonous_potato: crop 1, poison 2
Blocks.pumpkin (any meta): crop 2
Blocks.melon_block (complex, any meta): crop 2 remove hunger 4
Items.name_tag (any meta): mind 2, beast 2
Items.iron_horse_armor (any meta): armor 2, beast 2
Items.golden_horse_armor (any meta): armor 4, beast 2
Items.diamond_horse_armor (any meta): armor 6, beast 2
Blocks.fire (any meta): fire 4
Blocks.water (water, any meta): water 4
Blocks.lava (lava, any meta): fire 3, earth 1
Blocks.ice (any meta): cold 4
Blocks.packed_ice (any meta): cold 3, earth 1
Items.snowball (any meta): cold 1
Items.cookie (any meta): hunger 1
Items.potionitem: water 1, crystal 1
Blocks.torch (any meta): light 1
Blocks.web (any meta): trap 2, cloth 1
Items.flint (any meta): earth 1, tool 1
Items.string (any meta): beast 1, cloth 1
Items.slime_ball: slime 2
Items.leather (any meta): cloth 2, beast 1, armor 1
Items.rotten_flesh (any meta): man 1, flesh 2
Items.feather (any meta): flight 2, air 1
Items.bone (any meta): death 2, flesh 1
Items.egg (any meta): slime 1, life 1, beast 1
Items.spider_eye (any meta): senses 2, beast 2, poison 2
Items.gunpowder (any meta): fire 4, entropy 4
Blocks.wool (any meta): cloth 4, craft 1
Items.fish (any meta): flesh 3, life 1, water 1
Items.cooked_fished (any meta): craft 1, flesh 4, hunger 3
Items.chicken (any meta): flesh 3, life 2, beast 1
Items.cooked_chicken (any meta): craft 1, flesh 4, hunger 3
Items.porkchop (any meta): flesh 3, life 1, beast 1
Items.cooked_porkchop (any meta): craft 1, flesh 3, hunger 3
Items.beef (any meta): flesh 4, life 2, beast 1
Items.cooked_beef (any meta): craft 1, flesh 4, hunger 4
Items.blaze_rod (any meta): fire 4, magic 2
Items.saddle (any meta): beast 2, cloth 3, travel 3
Items.ender_pearl (any meta): eldritch 4, magic 2, travel 4
Items.ghast_tear (any meta): water 1, undead 4, soul 4
Items.skull meta 0: death 4, soul 4, undead 4
Items.skull meta 1: death 4, soul 4, undead 4, poison 4
Items.skull meta 2: death 4, soul 4, flesh 4
Items.skull meta 3: death 4, soul 4, man 4
Items.skull meta 4: death 4, soul 4, entropy 2, fire 2
Items.record_11 (any meta): senses 4, air 4, greed 4
Items.record_13 (any meta): senses 4, air 4, water 4, greed 4
Items.record_cat (any meta): senses 4, air 4, beast 4, greed 4
Items.record_chirp (any meta): senses 4, air 4, earth 4, greed 4
Items.record_far (any meta): senses 4, air 4, eldritch 4, greed 4
Items.record_mellohi (any meta): senses 4, air 4, craft 4, greed 4
Items.record_stal (any meta): senses 4, air 4, darkness 4, greed 4
Items.record_strad (any meta): senses 4, air 4, mechanism 4, greed 4
Items.record_ward (any meta): senses 4, air 4, magic 4, greed 4
Items.record_blocks (any meta): senses 4, air 4, tool 4, greed 4
Items.record_wait (any meta): senses 4, air 4, trap 4, greed 4
Items.nether_star (any meta): eldritch 8, magic 8, order 8, light 8
Items.chainmail_helmet (any meta): metal 8
Items.chainmail_chestplate (any meta): metal 12
Items.chainmail_leggings (any meta): metal 11
Items.chainmail_boots (any meta): metal 7
Items.paper: mind 1
Items.book: mind 3
Items.enchanted_book (complex, empty list)
Blocks.bookshelf: mind 8
Blocks.dragon_egg: eldritch 8, beast 8, magic 8
Blocks.portal (any meta): fire 4, travel 4
Blocks.end_portal (any meta): eldritch 4, travel 4
Blocks.end_portal_frame (any meta): eldritch 4, mechanism 4, travel 4
Blocks.mob_spawner (any meta): beast 4, travel 4, undead 4, magic 4
Items.ender_eye: senses 4
Items.arrow: weapon 1
Items.glass_bottle: void 1
Blocks.chest (any meta): void 4
Items.golden_apple meta 0: magic 2, heal 4
Items.golden_apple meta 1: magic 4, heal 8
Items.bowl: void 1
Items.mushroom_stew: hunger 4
Items.minecart: mechanism 2, travel 4
Items.iron_door: mechanism 2, motion 1
Items.wooden_door: mechanism 1, motion 1
Items.boat: water 4, travel 4
Items.flint_and_steel (any meta): fire 4
Items.fishing_rod (any meta): water 1, tool 1
Items.bucket: metal 8, void 1
Items.water_bucket: water 4
Items.lava_bucket: fire 4, earth 1, hunger 2, heal 2, water 2
Items.brewing_stand: craft 2, water 2 (ConfigAspects line 468)
Items.milk_bucket: hunger 2, heal 2, water 2
Items.cake (any meta): water 4, hunger 4, life 4
Blocks.stone_button: mechanism 1
Blocks.rail (any meta): metal 1, travel 1
Blocks.detector_rail (any meta): mechanism 1, senses 1
Blocks.golden_rail (any meta): mechanism 1, energy 1
Blocks.activator_rail (any meta): mechanism 2
Blocks.fence_gate (any meta): mechanism 1, travel 1
Blocks.wooden_pressure_plate (any meta): mechanism 1, senses 1
Blocks.stone_pressure_plate (any meta): mechanism 1, senses 1
Blocks.light_weighted_pressure_plate (any meta): mechanism 1, senses 1
Blocks.heavy_weighted_pressure_plate (any meta): mechanism 1, senses 1
Blocks.lever (any meta): mechanism 1
Blocks.redstone_torch (any meta): mechanism 2
Blocks.piston (any meta): mechanism 2, motion 4
Blocks.sticky_piston (any meta): mechanism 2, motion 4
Blocks.jukebox: senses 4, mechanism 2, air 4
Blocks.noteblock: senses 4, mechanism 1, air 4
Blocks.trapdoor (any meta): motion 1
Blocks.lit_furnace (any meta): fire 4
Blocks.furnace (any meta): fire 2
Blocks.enchanting_table: magic 8, craft 4
Blocks.crafting_table: craft 4
Items.clock: mechanism 2
Blocks.anvil (int[] meta 0,1,2, copy): metal 64, craft 2, tool 2, aura 2, magic 2, exchange 2, mechanism 1
Blocks.beacon: aura 2, magic 2, exchange 2
Blocks.wooden_button (any meta): mechanism 1
Items.carrot_on_a_stick (any meta): travel 4
Items.flower_pot: void 1, plant 1
Items.golden_carrot: senses 2
Blocks.ender_chest (any meta): exchange 2, travel 2, void 4
Blocks.hopper (any meta): mechanism 1, exchange 1, void 1
Blocks.dropper (any meta): mechanism 1, exchange 1, void 1
Blocks.dispenser (any meta): mechanism 1, exchange 1, void 1
Blocks.tripwire_hook (any meta): senses 1, mechanism 1, trap 1
Blocks.daylight_detector (any meta): senses 2, light 3, mechanism 3
Items.potionitem (potion, one entry per PotionHelper recipe, meta 1..32767): the potion's aspects are derived from its ingredient list (loop over PotionHelper.func_77917_b), no fixed table
ConfigBlocks.blockTable: tool 1
ConfigBlocks.blockTable meta 15: craft 4
ConfigBlocks.blockTable meta 2: mind 4
ConfigItems.itemNugget meta 16: order 1, metal 6, earth 1
ConfigItems.itemNugget meta 31: order 1, metal 4, earth 1, greed 2
ConfigItems.itemNugget meta 21: order 1, metal 4, earth 1, exchange 4, poison 2
ConfigItems.itemNugget meta 5: metal 1
ConfigItems.itemNugget meta 6: metal 1
ConfigBlocks.blockCustomOre meta 0: earth 1, metal 2, exchange 2, poison 1
ConfigBlocks.blockCustomOre meta 7: earth 1, trap 3, crystal 2
ConfigBlocks.blockCustomOre meta 1: earth 1, air 3, crystal 2
ConfigBlocks.blockCustomOre meta 2: earth 1, fire 3, crystal 2
ConfigBlocks.blockCustomOre meta 3: earth 1, water 3, crystal 2
ConfigBlocks.blockCustomOre meta 4: earth 1, earth 3, crystal 2 (earth 4 in effect)
ConfigBlocks.blockCustomOre meta 5: earth 1, order 3, crystal 2
ConfigBlocks.blockCustomOre meta 6: earth 1, entropy 3, crystal 2
ConfigBlocks.blockTaint meta 0: tree 1, taint 3
ConfigBlocks.blockTaint meta 1: earth 1, taint 3
ConfigBlocks.blockTaintFibres meta 0: life 1, taint 2
ConfigBlocks.blockTaintFibres meta 1: plant 1, taint 1
ConfigBlocks.blockTaintFibres meta 2: plant 1, taint 1
ConfigBlocks.blockTaintFibres meta 3: beast 1, plant 1, taint 2
ConfigBlocks.blockTaintFibres meta 4: beast 1, plant 1, taint 2
ConfigBlocks.blockCosmeticSolid (meta 0): earth 4, darkness 2, eldritch 2
ConfigBlocks.blockMagicalLog meta 0: tree 3, magic 1
ConfigBlocks.blockMagicalLog meta 1: tree 3, magic 1, order 1
ConfigBlocks.blockMagicalLeaves meta 0: plant 1
ConfigBlocks.blockMagicalLeaves meta 1: plant 1
ConfigBlocks.blockCustomPlant meta 0: plant 2, tree 1, magic 1
ConfigBlocks.blockCustomPlant meta 1: plant 2, tree 1, magic 1
ConfigBlocks.blockCustomPlant meta 2: plant 2, exchange 2, magic 2
ConfigBlocks.blockCustomPlant meta 3: plant 2, fire 2, magic 2
ConfigBlocks.blockCustomPlant meta 5: plant 2, poison 1, magic 2
ConfigBlocks.blockCosmeticSolid meta 6: earth 1, magic 1
ConfigBlocks.blockCosmeticSolid meta 7: earth 1, magic 1
ConfigItems.itemResource meta 3: metal 3, poison 1, exchange 2
ConfigItems.itemZombieBrain: flesh 2, mind 4, undead 2
ConfigItems.itemResource meta 6: trap 2, crystal 2
ConfigItems.itemResource meta 9: mind 8
ConfigItems.itemResource meta 11: taint 3, slime 1
ConfigItems.itemResource meta 12: taint 2, greed 1, hunger 1
ConfigItems.itemResource meta 18: greed 1
ConfigItems.itemLootbag meta 0: greed 8
ConfigItems.itemLootbag meta 1: greed 16
ConfigItems.itemLootbag meta 2: greed 32
ConfigItems.itemNuggetBeef (any meta): hunger 1
ConfigItems.itemNuggetChicken (any meta): hunger 1
ConfigItems.itemNuggetPork (any meta): hunger 1
ConfigItems.itemNuggetFish (any meta): hunger 1
ConfigItems.itemTripleMeatTreat (any meta): heal 1, remove hunger 1
ConfigItems.itemShard meta 0: magic 1, air 2, crystal 1
ConfigItems.itemShard meta 1: magic 1, fire 2, crystal 1
ConfigItems.itemShard meta 2: magic 1, water 2, crystal 1
ConfigItems.itemShard meta 3: magic 1, earth 2, crystal 1
ConfigItems.itemShard meta 4: magic 1, order 2, crystal 1
ConfigItems.itemShard meta 5: magic 1, entropy 2, crystal 1
ConfigItems.itemResource meta 14: magic 2, remove crystal (complex, copy of shard meta 6 list)
ConfigBlocks.blockMetalDevice (copy of Items.chainmail_helmet list, see above): craft 4, magic 4
ConfigBlocks.blockCandle: light 2, flesh 1, magic 1
ConfigBlocks.blockAiry meta 2: light 1
ConfigBlocks.blockAiry meta 3: light 1
ConfigItems.itemThaumonomicon (complex, copy of a book item): magic 2, merge mind 2
ConfigBlocks.blockAlchemyFurnace (any meta): magic 8, water 8, craft 8
ConfigItems.itemEssence meta 0: void 1
ConfigItems.itemEssence meta 1: empty
ConfigItems.itemWispEssence meta 0: aura 2
ConfigItems.itemCrystalEssence meta 0: empty
ConfigItems.itemPrimalArrow: weapon 1
ConfigItems.itemGoggles (any meta): senses 4
ConfigBlocks.blockWoodenDevice meta 1: senses 4
ConfigItems.itemBaubleBlanks meta 3: magic 5
ConfigItems.itemFocusPech: magic 5, poison 5, entropy 5, eldritch 5, weapon 5
ConfigItems.itemChestCultistPlate (any meta): metal 5, eldritch 1
ConfigItems.itemChestCultistRobe (any meta): metal 3, cloth 2, eldritch 1
ConfigItems.itemChestCultistLeaderPlate (any meta): metal 5, eldritch 2
ConfigItems.itemLegsCultistPlate (any meta): metal 5, eldritch 1
ConfigItems.itemLegsCultistLeaderPlate (any meta): metal 5, eldritch 2
ConfigItems.itemLegsCultistRobe (any meta): metal 3, cloth 2, eldritch 1
ConfigItems.itemHelmetCultistPlate (any meta): metal 5, eldritch 1
ConfigItems.itemHelmetCultistLeaderPlate (any meta): metal 5, eldritch 2
ConfigItems.itemHelmetCultistRobe (any meta): metal 3, cloth 2, eldritch 1
ConfigItems.itemBootsCultist (any meta): metal 4, eldritch 1
ConfigBlocks.blockWoodenDevice meta 8: eldritch 1, tree 2, cloth 3
ConfigItems.itemEldritchObject meta 0: eldritch 5, aura 3, magic 3, senses 3, soul 3
ConfigItems.itemEldritchObject meta 1: mind 5, magic 3, eldritch 3, soul 3
ConfigItems.itemEldritchObject meta 2: trap 4, mind 4, mechanism 4
ConfigItems.itemEldritchObject meta 3: air 16, earth 16, fire 16, water 16, order 16, entropy 16
ConfigBlocks.blockEldritch (any meta): void 8, eldritch 8, senses 4
ConfigBlocks.blockEldritchPortal: void 8, eldritch 8, travel 8
ConfigBlocks.blockEldritch meta 3: void 4, eldritch 4
ConfigBlocks.blockEldritch meta 4: light 1, earth 1, eldritch 1
ConfigBlocks.blockEldritch meta 5: mind 2, earth 1, eldritch 1
ConfigBlocks.blockEldritch meta 6: metal 2, mechanism 2, eldritch 1
ConfigBlocks.blockCosmeticSolid meta 11: earth 1, eldritch 1
ConfigBlocks.blockCosmeticSolid meta 12: earth 1, eldritch 1

## Unverified or oddities
- Field ids (Items.field_*, Blocks.field_*) are obfuscated; the vanilla item for each is not resolved here. Map by field id through the decompiled source, not by name guess.
- Several entries register the same aspect twice (e.g. `earth 1` + `earth 1`, duplicate `order` in the lead nugget). The port must decide whether to sum or keep max (the source uses add, so sum).
- Entries marked "(copy)" reuse the base list of another stack and then remove or add one aspect; they depend on the base list being built first.
- The potion loop (ConfigAspects 521-532) derives aspects per PotionHelper recipe at init; not a fixed table.
