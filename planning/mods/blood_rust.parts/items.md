# Blood Magic: item registry (slice: items)

Source: planning/mods/blood_magic.parts/items.json (166 entries; generated from it). Ids are snake_case of the registry name; `reg` is the original registry name (`:N` = meta of a group item). Sprites checked against the original textures/items folder; the corrected ones are in items.json.

| id | name | reg | Java class | max stack | sprite |
|---|---|---|---|---|---|
| weak_blood_orb | Weak Blood Orb | weakBloodOrb | EnergyBattery(5000) | 1 | AlchemicalWizardry:EnergyBattery |
| apprentice_blood_orb | Apprentice Blood Orb | apprenticeBloodOrb | ApprenticeBloodOrb(25000) | 1 | AlchemicalWizardry:ApprenticeBloodOrb |
| magicians_blood_orb | Magician's Blood Orb | magicianBloodOrb | MagicianBloodOrb(150000) | 1 | AlchemicalWizardry:MagicianBloodOrb |
| master_blood_orb | Master Blood Orb | masterBloodOrb | MasterBloodOrb(1000000) | 1 | AlchemicalWizardry:MasterBloodOrb |
| archmages_blood_orb | Archmage's Blood Orb | archmageBloodOrb | ArchmageBloodOrb(10000000) | 1 | AlchemicalWizardry:ArchmageBloodOrb |
| transcendent_blood_orb | Transcendent Blood Orb | transcendentBloodOrb | TranscendentBloodOrb(30000000) | 1 | AlchemicalWizardry:TranscendentBloodOrb |
| energy_blaster | Energy Blaster | energyBlaster | EnergyBlast | 1 | AlchemicalWizardry:EnergyBlaster_activated (passive AlchemicalWizardry:SheathedItem) |
| bound_blade | Bound Blade | energySword | EnergySword | 1 | AlchemicalWizardry:BoundSword_activated (passive AlchemicalWizardry:SheathedItem) |
| lava_crystal | Lava Crystal | lavaCrystal | LavaCrystal | 1 | AlchemicalWizardry:LavaCrystal |
| water_sigil | Water Sigil | waterSigil | SigilWater (extends ItemBucket) | 1 | AlchemicalWizardry:WaterSigil |
| lava_sigil | Lava Sigil | lavaSigil | SigilLava (extends ItemBucket) | 1 | AlchemicalWizardry:LavaSigil |
| void_sigil | Void Sigil | voidSigil | SigilVoid (extends ItemBucket) | 1 | AlchemicalWizardry:VoidSigil |
| blank_slate | Blank Slate | blankSlate | AWBaseItems | 64 | AlchemicalWizardry:BlankSlate |
| reinforced_slate | Reinforced Slate | reinforcedSlate | AWBaseItems | 64 | AlchemicalWizardry:ReinforcedSlate |
| imbued_slate | Imbued Slate | imbuedSlate | AWBaseItems | 64 | AlchemicalWizardry:InfusedSlate |
| demonic_slate | Demonic Slate | demonicSlate | AWBaseItems | 64 | AlchemicalWizardry:DemonSlate |
| sacrificial_knife | Sacrificial Knife | sacrificialKnife (field sacrificialDagger) | SacrificialDagger | 1 | AlchemicalWizardry:SacrificialDagger (passive AlchemicalWizardry:SheathedItem) |
| dagger_of_sacrifice | Dagger of Sacrifice | daggerOfSacrifice | DaggerOfSacrifice | 1 | AlchemicalWizardry:DaggerOfSacrifice |
| creative_sacrificial_knife | Creative Sacrificial Knife | creativeDagger | CreativeDagger | 1 | AlchemicalWizardry:SacrificialDagger (reused) |
| air_sigil | Air Sigil | airSigil | SigilAir (ArmourUpgrade, ISigil) | 1 | AlchemicalWizardry:AirSigil |
| sigil_of_the_fast_miner | Sigil of the Fast Miner | sigilOfTheFastMiner | SigilOfTheFastMiner | 1 | AlchemicalWizardry:MiningSigil_deactivated / MiningSigil_activated |
| sigil_of_elemental_affinity | Sigil of Elemental Affinity | sigilOfElementalAffinity | SigilOfElementalAffinity | 1 | AlchemicalWizardry:ElementalSigil_activated (passive AlchemicalWizardry:ElementalSigil_deactivated) |
| sigil_of_haste | Sigil of Haste | sigilOfHaste | SigilOfHaste | 1 | AlchemicalWizardry:HasteSigil_deactivated / HasteSigil_activated |
| sigil_of_holding | Sigil of Holding | sigilOfHolding | holding.SigilOfHolding (EnergyItems) | 1 | AlchemicalWizardry:SigilOfHolding |
| divination_sigil | Divination Sigil | divinationSigil | SigilDivination (IReagentManipulator, IBindable, ISigil) | 1 | AlchemicalWizardry:DivinationSigil |
| elemental_inscription_tool_water | Elemental Inscription Tool: Water | waterScribeTool | WaterScribeTool (ScribeTool(1)) | 1 | AlchemicalWizardry:WaterScribeTool |
| elemental_inscription_tool_fire | Elemental Inscription Tool: Fire | fireScribeTool | FireScribeTool (ScribeTool(2)) | 1 | AlchemicalWizardry:FireScribeTool |
| elemental_inscription_tool_earth | Elemental Inscription Tool: Earth | earthScribeTool | EarthScribeTool (ScribeTool(3)) | 1 | AlchemicalWizardry:EarthScribeTool |
| elemental_inscription_tool_air | Elemental Inscription Tool: Air | airScribeTool | AirScribeTool (ScribeTool, ctor arg not read) | 1 | AlchemicalWizardry:AirScribeTool |
| elemental_inscription_tool_dusk | Elemental Inscription Tool: Dusk | duskScribeTool | DuskScribeTool (ScribeTool(5)) | 1 | AlchemicalWizardry:DuskScribeTool |
| elemental_inscription_tool_dawn | Elemental Inscription Tool: Dawn | dawnScribeTool | DawnScribeTool (ScribeTool(6)) | 1 | AlchemicalWizardry:DawnScribeTool |
| bound_pickaxe | Bound Pickaxe | boundPickaxe | BoundPickaxe | 1 | AlchemicalWizardry:BoundPickaxe_activated / SheathedItem (passive) |
| bound_axe | Bound Axe | boundAxe | BoundAxe | 1 | AlchemicalWizardry:BoundAxe_activated / SheathedItem |
| bound_shovel | Bound Shovel | boundShovel | BoundShovel | 1 | AlchemicalWizardry:BoundShovel_activated / SheathedItem |
| bound_helmet | Bound Helmet | boundHelmet | BoundArmour(0) | 1 | AlchemicalWizardry:BoundHelmet (passive SheathedItem) |
| bound_plate | Bound Plate | boundPlate | BoundArmour(1) | 1 | AlchemicalWizardry:BoundPlate |
| bound_leggings | Bound Leggings | boundLeggings | BoundArmour(2) | 1 | AlchemicalWizardry:BoundLeggings |
| bound_boots | Bound Boots | boundBoots | BoundArmour(3) | 1 | AlchemicalWizardry:BoundBoots |
| water_omega_helmet | Water Omega Helmet | boundHelmetWater | OmegaArmourWater(0) | 1 | AlchemicalWizardry:OmegaHelmet_water (passive SheathedItem) |
| water_omega_plate | Water Omega Plate | boundPlateWater | OmegaArmourWater(1) | 1 | AlchemicalWizardry:OmegaPlate_water |
| water_omega_leggings | Water Omega Leggings | boundLeggingsWater | OmegaArmourWater(2) | 1 | AlchemicalWizardry:OmegaLeggings_water |
| water_omega_boots | Water Omega Boots | boundBootsWater | OmegaArmourWater(3) | 1 | AlchemicalWizardry:OmegaBoots_water |
| earth_omega_helmet | Earth Omega Helmet | boundHelmetEarth | OmegaArmourEarth(0) | 1 | AlchemicalWizardry:OmegaHelmet_earth (passive AlchemicalWizardry:SheathedItem) |
| earth_omega_plate | Earth Omega Plate | boundPlateEarth | OmegaArmourEarth(1) | 1 | AlchemicalWizardry:OmegaPlate_earth (passive AlchemicalWizardry:SheathedItem) |
| earth_omega_leggings | Earth Omega Leggings | boundLeggingsEarth | OmegaArmourEarth(2) | 1 | AlchemicalWizardry:OmegaLeggings_earth (passive AlchemicalWizardry:SheathedItem) |
| earth_omega_boots | Earth Omega Boots | boundBootsEarth | OmegaArmourEarth(3) | 1 | AlchemicalWizardry:OmegaBoots_earth (passive AlchemicalWizardry:SheathedItem) |
| wind_omega_helmet | Wind Omega Helmet | boundHelmetWind | OmegaArmourWind(0) | 1 | AlchemicalWizardry:OmegaHelmet_wind (passive AlchemicalWizardry:SheathedItem) |
| wind_omega_plate | Wind Omega Plate | boundPlateWind | OmegaArmourWind(1) | 1 | AlchemicalWizardry:OmegaPlate_wind (passive AlchemicalWizardry:SheathedItem) |
| wind_omega_leggings | Wind Omega Leggings | boundLeggingsWind | OmegaArmourWind(2) | 1 | AlchemicalWizardry:OmegaLeggings_wind (passive AlchemicalWizardry:SheathedItem) |
| wind_omega_boots | Wind Omega Boots | boundBootsWind | OmegaArmourWind(3) | 1 | AlchemicalWizardry:OmegaBoots_wind (passive AlchemicalWizardry:SheathedItem) |
| fire_omega_helmet | Fire Omega Helmet | boundHelmetFire | OmegaArmourFire(0) | 1 | AlchemicalWizardry:OmegaHelmet_fire (passive AlchemicalWizardry:SheathedItem) |
| fire_omega_plate | Fire Omega Plate | boundPlateFire | OmegaArmourFire(1) | 1 | AlchemicalWizardry:OmegaPlate_fire (passive AlchemicalWizardry:SheathedItem) |
| fire_omega_leggings | Fire Omega Leggings | boundLeggingsFire | OmegaArmourFire(2) | 1 | AlchemicalWizardry:OmegaLeggings_fire (passive AlchemicalWizardry:SheathedItem) |
| fire_omega_boots | Fire Omega Boots | boundBootsFire | OmegaArmourFire(3) | 1 | AlchemicalWizardry:OmegaBoots_fire (passive AlchemicalWizardry:SheathedItem) |
| weak_blood_shard | Weak Blood Shard | weakBloodShard | BloodShard | 64 | AlchemicalWizardry:WeakBloodShard |
| demon_blood_shard | Demon Blood Shard | demonBloodShard | BloodShard | 64 | AlchemicalWizardry:DemonBloodShard |
| sigil_of_the_green_grove | Sigil of the Green Grove | growthSigil | SigilOfGrowth | 1 | AlchemicalWizardry:GrowthSigil_deactivated / GrowthSigil_activated |
| unbound_crystal | Unbound Crystal | blankSpell | BlankSpell | 1 | AlchemicalWizardry:BlankSpell |
| potion_flask | Potion Flask | alchemyFlask | potion.AlchemyFlask | 1 | AlchemicalWizardry:PotionFlask |
| standard_binding_agent | Standard Binding Agent | standardBindingAgent | potion.StandardBindingAgent | 64 | AlchemicalWizardry:StandardBindingAgent |
| mundane_power_catalyst | Mundane Power Catalyst | mundanePowerCatalyst | potion.MundanePowerCatalyst (super(1)) | none | AlchemicalWizardry:MundanePowerCatalyst |
| average_power_catalyst | Average Power Catalyst | averagePowerCatalyst | potion.AveragePowerCatalyst (super(2)) | none | AlchemicalWizardry:AveragePowerCatalyst |
| greater_power_catalyst | Greater Power Catalyst | greaterPowerCatalyst | potion.GreaterPowerCatalyst (super(3)) | none | AlchemicalWizardry:GreaterPowerCatalyst |
| mundane_lengthening_catalyst | Mundane Lengthening Catalyst | mundaneLengtheningCatalyst | potion.MundaneLengtheningCatalyst (super(1)) | none | AlchemicalWizardry:MundaneLengtheningCatalyst |
| average_lengthening_catalyst | Average Lengthening Catalyst | averageLengtheningCatalyst | potion.AverageLengtheningCatalyst | none | AlchemicalWizardry:AverageLengtheningCatalyst |
| greater_lengthening_catalyst | Greater Lengthening Catalyst | greaterLengtheningCatalyst | potion.GreaterLengtheningCatalyst | none | AlchemicalWizardry:GreaterLengtheningCatalyst |
| incendium | Incendium | incendium | potion.AlchemyReagent | 64 | AlchemicalWizardry:Incendium |
| magicales | Magicales | magicales | potion.AlchemyReagent | 64 | AlchemicalWizardry:Magicales |
| sanctus | Sanctus | sanctus | potion.AlchemyReagent | 64 | AlchemicalWizardry:Sanctus |
| aether | Aether | aether | potion.AlchemyReagent | 64 | AlchemicalWizardry:Aether |
| simple_catalyst | Simple Catalyst | simpleCatalyst | potion.AlchemyReagent | 64 | AlchemicalWizardry:SimpleCatalyst |
| crepitous | Crepitous | crepitous | potion.AlchemyReagent | 64 | AlchemicalWizardry:Crepitous |
| crystallos | Crystallos | crystallos | potion.AlchemyReagent | 64 | AlchemicalWizardry:Crystallos |
| terrae | Terrae | terrae | potion.AlchemyReagent | 64 | AlchemicalWizardry:Terrae |
| aquasalus | Aquasalus | aquasalus | potion.AlchemyReagent | 64 | AlchemicalWizardry:Aquasalus |
| tenebrae | Tenebrae | tennebrae | potion.AlchemyReagent | 64 | AlchemicalWizardry:Tennebrae |
| sigil_of_the_whirlwind | Sigil of the Whirlwind | sigilOfWind | SigilOfWind | 1 | AlchemicalWizardry:WindSigil_deactivated / WindSigil_activated |
| teleposition_focus | Teleposition Focus | telepositionFocus | TelepositionFocus(1) | 1 | AlchemicalWizardry:TeleposerFocus |
| enhanced_teleposition_focus | Enhanced Teleposition Focus | enhancedTelepositionFocus | EnhancedTelepositionFocus (focus level 2) | 1 | AlchemicalWizardry:EnhancedTeleposerFocus |
| reinforced_teleposition_focus | Reinforced Teleposition Focus | reinforcedTelepositionFocus | ReinforcedTelepositionFocus (focus level 3) | 1 | AlchemicalWizardry:ReinforcedTeleposerFocus |
| demonic_teleposition_focus | Demonic Teleposition Focus | demonicTelepositionFocus | DemonicTelepositionFocus (focus level 4) | 1 | AlchemicalWizardry:DemonicTeleposerFocus |
| sigil_of_the_phantom_bridge | Sigil of the Phantom Bridge | sigilOfTheBridge | SigilOfTheBridge | 1 | AlchemicalWizardry:BridgeSigil_deactivated / BridgeSigil_activated |
| armour_inhibitor | Armour Inhibitor | armourInhibitor | ArmourInhibitor | 1 | AlchemicalWizardry:ArmourInhibitor_deactivated / ArmourInhibitor_activated |
| orb_of_testing | Orb of Testing | creativeFiller (unlocalized cheatyItem) | CheatyItem | 1 | AlchemicalWizardry:EnergyBattery (shared) |
| demon_crystal | Demon Crystal | demonPlacer | DemonPlacer | 1 | AlchemicalWizardry:DemonPlacer |
| weak_filling_agent | Weak Filling Agent | weakFillingAgent | potion.WeakFillingAgent | none | AlchemicalWizardry:WeakFillingAgent |
| standard_filling_agent | Standard Filling Agent | standardFillingAgent | potion.StandardFillingAgent | none | AlchemicalWizardry:StandardFillingAgent |
| enhanced_filling_agent | Enhanced Filling Agent | enhancedFillingAgent | potion.EnhancedFillingAgent | none | AlchemicalWizardry:EnhancedFillingAgent |
| weak_binding_agent | Weak Binding Agent | weakBindingAgent | WeakBindingAgent (class not read) | none | AlchemicalWizardry:WeakBindingAgent |
| ritual_diviner | Ritual Diviner | itemRitualDiviner (unlocalized ritualDiviner) | ItemRitualDiviner | 1 | AlchemicalWizardry:RitualDiviner |
| sigil_of_magnetism | Sigil of Magnetism | sigilOfMagnetism | SigilOfMagnetism (IHolding) | 1 | AlchemicalWizardry:SigilOfMagnetism_deactivated / SigilOfMagnetism_activated |
| key_of_binding | Key of Binding | itemKeyOfDiablo | ItemDiabloKey | 1 | AlchemicalWizardry:DiabloKey |
| energy_bazooka | Energy Bazooka | energyBazooka | EnergyBazooka | 1 | AlchemicalWizardry:EnergyBazooka_activated (passive AlchemicalWizardry:SheathedItem) |
| sigil_of_the_blood_lamp | Sigil of the Blood Lamp | itemBloodLightSigil (unlocalized bloodLightSigil) | SigilBloodLight | 1 | AlchemicalWizardry:BloodLightSigil |
| complex_spell_crystal | Complex Spell Crystal | itemComplexSpellCrystal | ItemComplexSpellCrystal | 1 | AlchemicalWizardry:ComplexCrystal |
| sigil_of_supression | Sigil of Supression | sigilOfSupression | SigilOfSupression | 1 | AlchemicalWizardry:SigilOfSupression_deactivated / SigilOfSupression_activated |
| sigil_of_ender_severance | Sigil of Ender Severance | sigilOfEnderSeverance | SigilOfEnderSeverance (IHolding) | 1 | AlchemicalWizardry:SigilOfSeverance_deactivated / SigilOfSeverance_activated |
| itemfluidsigil | (blank: lang en_US empty) | itemFluidSigil | SigilFluid (IFluidContainerItem) | 1 | AlchemicalWizardry:WaterSigil |
| sigil_of_sight | Sigil of Sight | itemSeerSigil | SigilSeer (IHolding, ArmourUpgrade) | 1 | AlchemicalWizardry:SeerSigil |
| dynamic_mace | Dynamic Mace | customTool (unlocalized multiTool) | ItemSpellMultiTool | none | AlchemicalWizardry:BoundTool |
| bucket_of_life | Bucket of Life | bucketLife | LifeBucket(ModBlocks.blockLifeEssence) | 1 | AlchemicalWizardry:LifeBucket |
| combinational_catalyst | Combinational Catalyst | itemCombinationalCatalyst | potion.CombinationalCatalyst | none | AlchemicalWizardry:CombinationalCatalyst |
| alchemic_router | Alchemic Router | itemAttunedCrystal | ItemAttunedCrystal | 1 | AlchemicalWizardry:AttunedCrystal1 (body) / AttunedCrystal2 (label) |
| alchemic_segmenter | Alchemic Segmenter | itemTankSegmenter | ItemTankSegmenter | 1 | AlchemicalWizardry:TankSegmenter1 (body) / TankSegmenter2 (label) |
| alchemic_cleanser | Alchemic Cleanser | itemDestinationClearer (unlocalized destinationClearer) | ItemDestinationClearer | 1 | AlchemicalWizardry:TankClearer |
| blood_letters_pack | Blood Letter's Pack | itemBloodPack | ItemBloodLetterPack (ArmorMaterial.CHAIN, armour type 0) | 1 | AlchemicalWizardry:BloodPack (plateIcon) |
| harvest_goddess_sigil | Harvest Goddess Sigil | itemHarvestSigil | SigilHarvest | 1 | AlchemicalWizardry:HarvestGoddessSigil_deactivated (active HarvestGoddessSigil_activated) |
| sigil_of_compression | Sigil of Compression | itemCompressionSigil | SigilPackRat | 1 | AlchemicalWizardry:CompressionSigil_deactivated / CompressionSigil_activated |
| sigil_of_the_assassin | Sigil of the Assassin | itemAssassinSigil | SigilOfTheAssassin | 1 | AlchemicalWizardry:WaterSigil |
| ritual_dismantler | Ritual Dismantler | ritualDismantler | ItemRitualDismantler | 1 | AlchemicalWizardry:ritual_dismantler |
| input_routing_focus | Input Routing Focus | inputRoutingFocus | InputRoutingFocus (class not read) | none | AlchemicalWizardry:InputRoutingFocus |
| weak_activation_crystal | Weak Activation Crystal | activationCrystal:0 | not read | 1 | AlchemicalWizardry:activationCrystalWeak |
| awakened_activation_crystal | Awakened Activation Crystal | activationCrystal:1 | not read | 1 | AlchemicalWizardry:activationCrystalAwakened |
| creative_activation_crystal | Creative Activation Crystal | activationCrystal:2 | not read | 1 | AlchemicalWizardry:activationCrystalCreative |
| default_output_routing_focus | Default Output Routing Focus | outputRoutingFocus:0 | not read | 1 | AlchemicalWizardry:OutputRoutingFocus |
| output_routing_focus_moditem | Output Routing Focus (ModItem) | outputRoutingFocus:1 | not read | 1 | AlchemicalWizardry:OutputRoutingFocusModItems |
| output_routing_focus_ignore_meta | Output Routing Focus (Ignore Meta) | outputRoutingFocus:2 | not read | 1 | AlchemicalWizardry:OutputRoutingFocusIgnMeta |
| output_routing_focus_matchnbt | Output Routing Focus (MatchNBT) | outputRoutingFocus:3 | not read | 1 | AlchemicalWizardry:OutputRoutingFocusMatchNBT |
| output_routing_focus_global | Output Routing Focus (Global) | outputRoutingFocus:4 | not read | 1 | AlchemicalWizardry:OutputRoutingFocusGlobal |
| quartz_rod | Quartz Rod | bloodMagicBaseItems:0 | not read | 64 | AlchemicalWizardry:baseItemQuartzRod |
| empty_core | Empty Core | bloodMagicBaseItems:1 | not read | 64 | AlchemicalWizardry:baseItemEmptyCore |
| magicales_cable | Magicales Cable | bloodMagicBaseItems:2 | not read | 64 | AlchemicalWizardry:baseItemMagicalesCable |
| wooden_brace | Wooden Brace | bloodMagicBaseItems:3 | not read | 64 | AlchemicalWizardry:baseItemWoodBrace |
| stone_brace | Stone Brace | bloodMagicBaseItems:4 | not read | 64 | AlchemicalWizardry:baseItemStoneBrace |
| projectile_core | Projectile Core | bloodMagicBaseItems:5 | not read | 64 | AlchemicalWizardry:baseItemProjectileCore |
| self_core | Self Core | bloodMagicBaseItems:6 | not read | 64 | AlchemicalWizardry:baseItemSelfCore |
| melee_core | Melee Core | bloodMagicBaseItems:7 | not read | 64 | AlchemicalWizardry:baseItemMeleeCore |
| tool_core | Tool Core | bloodMagicBaseItems:8 | not read | 64 | AlchemicalWizardry:baseItemToolCore |
| paradigm_plate | Paradigm Plate | bloodMagicBaseItems:9 | not read | 64 | AlchemicalWizardry:baseItemParadigmBackPlate |
| output_spell_cable | Output Spell Cable | bloodMagicBaseItems:10 | not read | 64 | AlchemicalWizardry:baseItemOutputCable |
| input_spell_cable | Input Spell Cable | bloodMagicBaseItems:11 | not read | 64 | AlchemicalWizardry:baseItemInputCable |
| fire_core | Fire Core | bloodMagicBaseItems:12 | not read | 64 | AlchemicalWizardry:baseItemFlameCore |
| icy_core | Icy Core | bloodMagicBaseItems:13 | not read | 64 | AlchemicalWizardry:baseItemIcyCore |
| gusty_core | Gusty Core | bloodMagicBaseItems:14 | not read | 64 | AlchemicalWizardry:baseItemGustCore |
| earthen_core | Earthen Core | bloodMagicBaseItems:15 | not read | 64 | AlchemicalWizardry:baseItemEarthenCore |
| cracked_runic_plate | Cracked Runic Plate | bloodMagicBaseItems:16 | not read | 64 | AlchemicalWizardry:baseItemCrackedRunicPlate |
| runic_plate | Runic Plate | bloodMagicBaseItems:17 | not read | 64 | AlchemicalWizardry:baseItemRunicPlate |
| imbued_runic_plate | Imbued Runic Plate | bloodMagicBaseItems:18 | not read | 64 | AlchemicalWizardry:baseItemScribedRunicPlate |
| unattuned_core | Unattuned Core | bloodMagicBaseItems:19 | not read | 64 | AlchemicalWizardry:baseItemDefaultCore |
| offensive_core | Offensive Core | bloodMagicBaseItems:20 | not read | 64 | AlchemicalWizardry:baseItemOffensiveCore |
| defensive_core | Defensive Core | bloodMagicBaseItems:21 | not read | 64 | AlchemicalWizardry:baseItemDefensiveCore |
| environmental_core | Environmental Core | bloodMagicBaseItems:22 | not read | 64 | AlchemicalWizardry:baseItemEnvironmentalCore |
| power_core | Power Core | bloodMagicBaseItems:23 | not read | 64 | AlchemicalWizardry:baseItemPowerCore |
| reduction_core | Reduction Core | bloodMagicBaseItems:24 | not read | 64 | AlchemicalWizardry:baseItemCostCore |
| potency_core | Potency Core | bloodMagicBaseItems:25 | not read | 64 | AlchemicalWizardry:baseItemPotencyCore |
| obsidian_brace | Obsidian Brace | bloodMagicBaseItems:26 | not read | 64 | AlchemicalWizardry:baseItemObsidianBrace |
| ethereal_slate | Ethereal Slate | bloodMagicBaseItems:27 | not read | 64 | AlchemicalWizardry:baseItemEtherealSlate |
| life_shard | Life Shard | bloodMagicBaseItems:28 | not read | 64 | AlchemicalWizardry:baseItemLifeShard |
| soul_shard | Soul Shard | bloodMagicBaseItems:29 | not read | 64 | AlchemicalWizardry:baseItemSoulShard |
| living_brace | Living Brace | bloodMagicBaseItems:30 | not read | 64 | AlchemicalWizardry:baseItemLifeBrace |
| soul_runic_plate | Soul Runic Plate | bloodMagicBaseItems:31 | not read | 64 | AlchemicalWizardry:baseItemSoulRunicPlate |
| ender_shard | Ender Shard | bloodMagicBaseItems:32 | not read | 64 | AlchemicalWizardry:baseItemEnderShard |
| offensa | Offensa | bloodMagicBaseAlchemyItems:0 | not read | 64 | AlchemicalWizardry:baseAlchemyItemOffensa |
| praesidium | Praesidium | bloodMagicBaseAlchemyItems:1 | not read | 64 | AlchemicalWizardry:baseAlchemyItemPraesidium |
| orbis_terrae | Orbis Terrae | bloodMagicBaseAlchemyItems:2 | not read | 64 | AlchemicalWizardry:baseAlchemyItemOrbisTerrae |
| strengthened_catalyst | Strengthened Catalyst | bloodMagicBaseAlchemyItems:3 | not read | 64 | AlchemicalWizardry:baseAlchemyItemStrengthenedCatalyst |
| concentrated_catalyst | Concentrated Catalyst | bloodMagicBaseAlchemyItems:4 | not read | 64 | AlchemicalWizardry:baseAlchemyItemConcentratedCatalyst |
| fractured_bone | Fractured Bone | bloodMagicBaseAlchemyItems:5 | not read | 64 | AlchemicalWizardry:baseAlchemyItemFracturedBone |
| virtus | Virtus | bloodMagicBaseAlchemyItems:6 | not read | 64 | AlchemicalWizardry:baseAlchemyItemVirtus |
| reductus | Reductus | bloodMagicBaseAlchemyItems:7 | not read | 64 | AlchemicalWizardry:baseAlchemyItemReductus |
| potentia | Potentia | bloodMagicBaseAlchemyItems:8 | not read | 64 | AlchemicalWizardry:baseAlchemyItemPotentia |
| wood_ash | Wood Ash | bloodMagicIncenseItem:0 | not read | 64 | AlchemicalWizardry:baseIncenseItemWoodash |
| byrrus | Byrrus | bloodMagicIncenseItem:1 | not read | 64 | AlchemicalWizardry:baseIncenseItem (base icon; no baseIncenseItemByrrus file) |
| livens | Livens | bloodMagicIncenseItem:2 | not read | 64 | AlchemicalWizardry:baseIncenseItem (base icon; no baseIncenseItemLivens file) |
| viridis | Viridis | bloodMagicIncenseItem:3 | not read | 64 | AlchemicalWizardry:baseIncenseItem (base icon; no baseIncenseItemViridis file) |
| purpura | Purpura | bloodMagicIncenseItem:4 | not read | 64 | AlchemicalWizardry:baseIncenseItem (base icon; no baseIncenseItemPurpura file) |

## Notes
- Group entries bloodMagicBaseItems, bloodMagicBaseAlchemyItems: already absent from items.json; every meta (base 0-32, alchemy 0-8, incense 0-4) is its own item.
- itemfluidsigil: en_US.lang and de_DE.lang both have `item.itemFluidSigil.name=` empty; the class name was not read. Name left blank.
- Sprites corrected: sigil_of_elemental_affinity uses ElementalSigil_activated/deactivated (SigilOfElementalAffinity.java:49-50); the four incense items other than Woodash use baseIncenseItem (ItemIncense.java:36-42, only baseIncenseItemWoodash exists).
- Runic plate (baseItems meta 16 in the alchemy recipe, AlchemicalWizardry.java:1966): recipe output stack count 1.
- Alchemic router, segmenter, cleanser: IReagentManipulator; see items.json attributes. Orbs: EnergyBattery.getContainerItem returns the same stack and hasContainerItem is true (EnergyBattery.java:158-164), so an orb is kept as a remainder.
