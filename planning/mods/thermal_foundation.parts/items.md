### TFItems, Equipment, VanillaEquipment

Source: `assets/decompiled/ThermalFoundation-[1.7.10]1.2.6-118`, classes `TFItems` (preInit/initialize/postInit), `Equipment` (enum, 9 metals), `VanillaEquipment` (enum, 5 vanilla tool sets). Read: the three classes in full. Not read: `ItemLexicon`, `ItemBase`, `ItemBucket`, the `*Adv` tool and armour classes (CoFHCore, not in this decompile), `ItemHelper` recipe shapes, `TFProps` values.

Rekkit id pattern: `thermal_foundation:<snake_name>`. Java has no item metadata for equipment; the registry name is given instead.

#### Counts

- Buckets: 9. Lexicon: 1. ItemBase materials: 74 (dusts 28, crystal 1, ingots 13, nuggets 14, gears 15, rods 3). `TFItems` addItem/addOreDictItem calls: 83 (9 bucket + 74 material; counted by script over `preInit`, 83 call lines).
- Equipment: 9 metals x 13 = 117. Vanilla-set items registered by TF: 17 (Wood 2, Stone 4, Iron 3, Diamond 4, Gold 4).
- Total registered TF items: 218 (83 TFItems calls, lexicon 1, equipment 117, vanilla-set 17).
- No coins, hammers, shields, wrench or fluid cells in this version. Hammer check: `find` for `Hammer` in the ThermalFoundation decompile returns nothing; Equipment registers none.

#### ItemBase materials (`itemMaterial`, tab `tabCommon`, one row per `addItem` / `addOreDictItem` call on `itemMaterial` in `TFItems.preInit`)

Rows: 74 (= 74 calls counted in `TFItems.preInit`; buckets are separate). Meta is the first argument. Rarity is the third argument as passed (0 common, 1 uncommon, 2 rare, 3 epic; `ItemBase` mapping not read). Display names: `en_US.lang` key `item.thermalfoundation.material.<ore name>.name`. Textures: `items/material/<ore name capitalised>.png` (`DustBlaze.png` is in the jar but no call registers it). Stack size: TFItems sets none, so 64 (`ItemBase` not read). Rekkit id: `<metal>_<kind>`. Ore dictionary: the call name plus any `OreDictionary.registerOre` in `preInit`. Vanilla owns `minecraft:iron_ingot`, `minecraft:gold_ingot`, `minecraft:gold_nugget`, so TF registers none of those; `ingotCopper` (meta 64) is a TF call but the vanilla copper ingot is used, so it is skipped in features.json.

| Rekkit id | Java field | Meta | Display name | Rarity | Ore dictionary | Texture | Stack | features.json |
|---|---|---|---|---|---|---|---|---|
| `thermal_foundation:coal_dust` | dustCoal | 2 | Pulverized Coal | common | dustCoal, dyeBlack | material/DustCoal.png | 64 | yes |
| `thermal_foundation:charcoal_dust` | dustCharcoal | 3 | Pulverized Charcoal | common | dustCharcoal, dyeBlack | material/DustCharcoal.png | 64 | yes |
| `thermal_foundation:obsidian_dust` | dustObsidian | 4 | Pulverized Obsidian | common | dustObsidian | material/DustObsidian.png | 64 | yes |
| `thermal_foundation:sulfur_dust` | dustSulfur | 16 | Sulfur | common | dustSulfur, dyeYellow | material/DustSulfur.png | 64 | yes |
| `thermal_foundation:niter_dust` | dustNiter | 17 | Niter | common | dustNiter, dustSaltpeter | material/DustNiter.png | 64 | yes |
| `thermal_foundation:cinnabar_crystal` | crystalCinnabar | 20 | Cinnabar | common | crystalCinnabar | material/CrystalCinnabar.png | 64 | yes |
| `thermal_foundation:iron_dust` | dustIron | 0 | Pulverized Iron | common | dustIron | material/DustIron.png | 64 | yes |
| `thermal_foundation:gold_dust` | dustGold | 1 | Pulverized Gold | common | dustGold | material/DustGold.png | 64 | yes |
| `thermal_foundation:copper_dust` | dustCopper | 32 | Pulverized Copper | common | dustCopper | material/DustCopper.png | 64 | yes |
| `thermal_foundation:tin_dust` | dustTin | 33 | Pulverized Tin | common | dustTin | material/DustTin.png | 64 | yes |
| `thermal_foundation:silver_dust` | dustSilver | 34 | Pulverized Silver | common | dustSilver | material/DustSilver.png | 64 | yes |
| `thermal_foundation:lead_dust` | dustLead | 35 | Pulverized Lead | common | dustLead | material/DustLead.png | 64 | yes |
| `thermal_foundation:nickel_dust` | dustNickel | 36 | Pulverized Ferrous Metal | common | dustNickel | material/DustNickel.png | 64 | yes |
| `thermal_foundation:platinum_dust` | dustPlatinum | 37 | Pulverized Shiny Metal | uncommon | dustPlatinum | material/DustPlatinum.png | 64 | yes |
| `thermal_foundation:mithril_dust` | dustMithril | 38 | Pulverized Mana Infused Metal | rare | dustMithril | material/DustMithril.png | 64 | yes |
| `thermal_foundation:electrum_dust` | dustElectrum | 39 | Electrum Blend | common | dustElectrum | material/DustElectrum.png | 64 | yes |
| `thermal_foundation:invar_dust` | dustInvar | 40 | Invar Blend | common | dustInvar | material/DustInvar.png | 64 | yes |
| `thermal_foundation:bronze_dust` | dustBronze | 41 | Bronze Blend | common | dustBronze | material/DustBronze.png | 64 | yes |
| `thermal_foundation:signalum_dust` | dustSignalum | 42 | Signalum Blend | uncommon | dustSignalum | material/DustSignalum.png | 64 | yes |
| `thermal_foundation:lumium_dust` | dustLumium | 43 | Lumium Blend | uncommon | dustLumium | material/DustLumium.png | 64 | yes |
| `thermal_foundation:enderium_dust` | dustEnderium | 44 | Enderium Blend | rare | dustEnderium | material/DustEnderium.png | 64 | yes |
| `thermal_foundation:copper_ingot` | ingotCopper | 64 | Copper Ingot | common | ingotCopper | material/IngotCopper.png | 64 | skip (vanilla copper ingot) |
| `thermal_foundation:tin_ingot` | ingotTin | 65 | Tin Ingot | common | ingotTin | material/IngotTin.png | 64 | yes |
| `thermal_foundation:silver_ingot` | ingotSilver | 66 | Silver Ingot | common | ingotSilver | material/IngotSilver.png | 64 | yes |
| `thermal_foundation:lead_ingot` | ingotLead | 67 | Lead Ingot | common | ingotLead | material/IngotLead.png | 64 | yes |
| `thermal_foundation:nickel_ingot` | ingotNickel | 68 | Ferrous Ingot | common | ingotNickel | material/IngotNickel.png | 64 | yes |
| `thermal_foundation:platinum_ingot` | ingotPlatinum | 69 | Shiny Ingot | uncommon | ingotPlatinum | material/IngotPlatinum.png | 64 | yes |
| `thermal_foundation:mithril_ingot` | ingotMithril | 70 | Mana Infused Ingot | rare | ingotMithril | material/IngotMithril.png | 64 | yes |
| `thermal_foundation:electrum_ingot` | ingotElectrum | 71 | Electrum Ingot | common | ingotElectrum | material/IngotElectrum.png | 64 | yes |
| `thermal_foundation:invar_ingot` | ingotInvar | 72 | Invar Ingot | common | ingotInvar | material/IngotInvar.png | 64 | yes |
| `thermal_foundation:bronze_ingot` | ingotBronze | 73 | Bronze Ingot | common | ingotBronze | material/IngotBronze.png | 64 | yes |
| `thermal_foundation:signalum_ingot` | ingotSignalum | 74 | Signalum Ingot | uncommon | ingotSignalum | material/IngotSignalum.png | 64 | yes |
| `thermal_foundation:lumium_ingot` | ingotLumium | 75 | Lumium Ingot | uncommon | ingotLumium | material/IngotLumium.png | 64 | yes |
| `thermal_foundation:enderium_ingot` | ingotEnderium | 76 | Enderium Ingot | rare | ingotEnderium | material/IngotEnderium.png | 64 | yes |
| `thermal_foundation:iron_nugget` | nuggetIron | 8 | Iron Nugget | common | nuggetIron | material/NuggetIron.png | 64 | yes |
| `thermal_foundation:copper_nugget` | nuggetCopper | 96 | Copper Nugget | common | nuggetCopper | material/NuggetCopper.png | 64 | yes |
| `thermal_foundation:tin_nugget` | nuggetTin | 97 | Tin Nugget | common | nuggetTin | material/NuggetTin.png | 64 | yes |
| `thermal_foundation:silver_nugget` | nuggetSilver | 98 | Silver Nugget | common | nuggetSilver | material/NuggetSilver.png | 64 | yes |
| `thermal_foundation:lead_nugget` | nuggetLead | 99 | Lead Nugget | common | nuggetLead | material/NuggetLead.png | 64 | yes |
| `thermal_foundation:nickel_nugget` | nuggetNickel | 100 | Ferrous Nugget | common | nuggetNickel | material/NuggetNickel.png | 64 | yes |
| `thermal_foundation:platinum_nugget` | nuggetPlatinum | 101 | Shiny Nugget | uncommon | nuggetPlatinum | material/NuggetPlatinum.png | 64 | yes |
| `thermal_foundation:mithril_nugget` | nuggetMithril | 102 | Mana Infused Nugget | rare | nuggetMithril | material/NuggetMithril.png | 64 | yes |
| `thermal_foundation:electrum_nugget` | nuggetElectrum | 103 | Electrum Nugget | common | nuggetElectrum | material/NuggetElectrum.png | 64 | yes |
| `thermal_foundation:invar_nugget` | nuggetInvar | 104 | Invar Nugget | common | nuggetInvar | material/NuggetInvar.png | 64 | yes |
| `thermal_foundation:bronze_nugget` | nuggetBronze | 105 | Bronze Nugget | common | nuggetBronze | material/NuggetBronze.png | 64 | yes |
| `thermal_foundation:signalum_nugget` | nuggetSignalum | 106 | Signalum Nugget | uncommon | nuggetSignalum | material/NuggetSignalum.png | 64 | yes |
| `thermal_foundation:lumium_nugget` | nuggetLumium | 107 | Lumium Nugget | uncommon | nuggetLumium | material/NuggetLumium.png | 64 | yes |
| `thermal_foundation:enderium_nugget` | nuggetEnderium | 108 | Enderium Nugget | rare | nuggetEnderium | material/NuggetEnderium.png | 64 | yes |
| `thermal_foundation:iron_gear` | gearIron | 12 | Iron Gear | common | gearIron | material/GearIron.png | 64 | yes |
| `thermal_foundation:gold_gear` | gearGold | 13 | Gold Gear | common | gearGold | material/GearGold.png | 64 | yes |
| `thermal_foundation:copper_gear` | gearCopper | 128 | Copper Gear | common | gearCopper | material/GearCopper.png | 64 | yes |
| `thermal_foundation:tin_gear` | gearTin | 129 | Tin Gear | common | gearTin | material/GearTin.png | 64 | yes |
| `thermal_foundation:silver_gear` | gearSilver | 130 | Silver Gear | common | gearSilver | material/GearSilver.png | 64 | yes |
| `thermal_foundation:lead_gear` | gearLead | 131 | Lead Gear | common | gearLead | material/GearLead.png | 64 | yes |
| `thermal_foundation:nickel_gear` | gearNickel | 132 | Ferrous Gear | common | gearNickel | material/GearNickel.png | 64 | yes |
| `thermal_foundation:platinum_gear` | gearPlatinum | 133 | Shiny Gear | uncommon | gearPlatinum | material/GearPlatinum.png | 64 | yes |
| `thermal_foundation:mithril_gear` | gearMithril | 134 | Mana Infused Gear | rare | gearMithril | material/GearMithril.png | 64 | yes |
| `thermal_foundation:electrum_gear` | gearElectrum | 135 | Electrum Gear | common | gearElectrum | material/GearElectrum.png | 64 | yes |
| `thermal_foundation:invar_gear` | gearInvar | 136 | Invar Gear | common | gearInvar | material/GearInvar.png | 64 | yes |
| `thermal_foundation:bronze_gear` | gearBronze | 137 | Bronze Gear | common | gearBronze | material/GearBronze.png | 64 | yes |
| `thermal_foundation:signalum_gear` | gearSignalum | 138 | Signalum Gear | uncommon | gearSignalum | material/GearSignalum.png | 64 | yes |
| `thermal_foundation:lumium_gear` | gearLumium | 139 | Lumium Gear | uncommon | gearLumium | material/GearLumium.png | 64 | yes |
| `thermal_foundation:enderium_gear` | gearEnderium | 140 | Enderium Gear | rare | gearEnderium | material/GearEnderium.png | 64 | yes |
| `thermal_foundation:pyrotheum_dust` | dustPyrotheum | 512 | Pyrotheum Dust | rare | dustPyrotheum | material/DustPyrotheum.png | 64 | yes |
| `thermal_foundation:cryotheum_dust` | dustCryotheum | 513 | Cryotheum Dust | rare | dustCryotheum | material/DustCryotheum.png | 64 | yes |
| `thermal_foundation:aerotheum_dust` | dustAerotheum | 514 | Aerotheum Dust | rare | dustAerotheum | material/DustAerotheum.png | 64 | yes |
| `thermal_foundation:petrotheum_dust` | dustPetrotheum | 515 | Petrotheum Dust | rare | dustPetrotheum | material/DustPetrotheum.png | 64 | yes |
| `thermal_foundation:mana_dust` | dustMana | 516 | Mana Dust | epic | dustMana | material/DustMana.png | 64 | yes |
| `thermal_foundation:blizz_rod` | rodBlizz | 1024 | Blizz Rod | common | rodBlizz | material/RodBlizz.png | 64 | yes |
| `thermal_foundation:blizz_dust` | dustBlizz | 1025 | Blizz Powder | common | dustBlizz | material/DustBlizz.png | 64 | yes |
| `thermal_foundation:blitz_rod` | rodBlitz | 1026 | Blitz Rod | common | rodBlitz | material/RodBlitz.png | 64 | yes |
| `thermal_foundation:blitz_dust` | dustBlitz | 1027 | Blitz Powder | common | dustBlitz | material/DustBlitz.png | 64 | yes |
| `thermal_foundation:basalz_rod` | rodBasalz | 1028 | Basalz Rod | common | rodBasalz | material/RodBasalz.png | 64 | yes |
| `thermal_foundation:basalz_dust` | dustBasalz | 1029 | Basalz Powder | common | dustBasalz | material/DustBasalz.png | 64 | yes |

#### Buckets (`itemBucket`, meta, rarity from the third argument; coal has none)

| Name | Meta | Rekkit id | Fluid | Rarity |
|---|---|---|---|---|
| bucketRedstone | 0 | `bucket_redstone` | redstone | 1 |
| bucketGlowstone | 1 | `bucket_glowstone` | glowstone | 1 |
| bucketEnder | 2 | `bucket_ender` | ender | 2 |
| bucketPyrotheum | 3 | `bucket_pyrotheum` | pyrotheum | 2 |
| bucketCryotheum | 4 | `bucket_cryotheum` | cryotheum | 2 |
| bucketMana | 5 | `bucket_mana` | mana | 3 |
| bucketCoal | 6 | `bucket_coal` | coal | 0 |
| bucketAerotheum | 7 | `bucket_aerotheum` | aerotheum | 2 |
| bucketPetrotheum | 8 | `bucket_petrotheum` | petrotheum | 2 |

Ore dict is the `bucket<Name>` name. Textures: `items/bucket/Bucket<Name>.png` (some have `.mcmeta`). Stack size: not set in `TFItems`; default 1 for a bucket (confirm in `ItemBucket`).

Fluid buckets are registered with `BucketHandler` and `FluidContainerRegistry` (fluids in `TFFluids`, not this part).

#### Lexicon

`thermal_foundation:lexicon`, from `ItemLexicon` registered as `lexicon`, unlocalized `tome` / `lexicon`. No metadata, stack 1 (its empowered state is NBT). Texture `items/tome/Lexicon.png`. Opens the study and transmute GUIs (classes outside this part). Recipe below.

#### Equipment (9 metals, `Equipment` enum)

Constructor order: `(harvest, uses, speed, damage, enchant, armour factor, armour reduction[helmet, chest, legs, boots])`.

| Metal | Harvest | Uses | Speed | Damage | Enchant | Armour factor | Reduction h/c/l/b | Repair ingot |
|---|---|---|---|---|---|---|---|---|
| Copper | 1 | 175 | 4.0 | 0.75 | 6 | 6 | 1/3/3/1 | ingotCopper |
| Tin | 1 | 200 | 4.5 | 1.0 | 7 | 8 | 1/4/3/1 | ingotTin |
| Silver | 2 | 200 | 6.0 | 1.5 | 20 | 11 | 2/4/4/1 | ingotSilver |
| Lead | 1 | 150 | 5.0 | 1.0 | 9 | 15 | 2/5/4/3 | ingotLead |
| Nickel | 2 | 300 | 6.5 | 2.5 | 18 | 15 | 2/5/5/2 | ingotNickel |
| Electrum | 0 | 100 | 14.0 | 0.5 | 30 | 8 | 2/4/4/2 | ingotElectrum |
| Invar | 2 | 450 | 7.0 | 3.0 | 16 | 21 | 2/7/5/2 | ingotInvar |
| Bronze | 2 | 500 | 6.0 | 2.0 | 15 | 18 | 3/6/6/2 | ingotBronze |
| Platinum | 4 | 1700 | 9.0 | 4.0 | 9 | 40 | 3/8/6/3 | ingotPlatinum |

Derived per metal (from the constructor): luck bonus = harvest / 2 (int). Speed bonus on the fishing rod = (int)(speed / 5). Bow arrow damage = 1 + damage / 8; bow arrow speed fixed at 2.0.

Armour durability per piece = factor x (11, 16, 15, 13) for helmet, chest, legs, boots (the usual armour formula, not read here).
- Copper 66/96/90/78; Tin 88/128/120/104; Silver 121/176/165/143; Lead 165/240/225/195; Nickel 165/240/225/195; Electrum 88/128/120/104; Invar 231/336/315/273; Bronze 198/288/270/234; Platinum 440/640/600/520.
- Toughness 0. Armour pieces stack 1, tools stack 1.

Weight attributes (Lead and Platinum only), applied to each armour piece as `AttributeModifier`:
- Lead ("lead weight bonus"): knockback resistance +0.25 on every piece; movement speed -0.15 (multiply total) on every piece.
- Platinum ("platinum weight bonus"): knockback resistance +0.2 helmet, +0.25 chest, +0.25 legs, +0.2 boots; movement speed -0.08 (multiply total) on every piece.

Items per metal (`<metal>_` prefix; registry name in brackets):
- Armour: `helmet` [armor.helmet<Name>], `chestplate` [armor.plate<Name>], `leggings` [armor.legs<Name>], `boots` [armor.boots<Name>]. Armour textures `armor/<Name>_1.png` and `_2.png`; item sprites `items/armor/<lower>/<Name><Piece>.png`.
- Tools: `sword`, `shovel`, `pickaxe`, `axe`, `hoe`, `shears`, `fishing_rod` [tool.fishingRod<Name>], `sickle`, `bow` [tool.bow<Name>]. Durability = uses above. Sprites `items/tool/<lower>/<Name><Tool>.png`. Bows have `_0`, `_1`, `_2` pull frames; fishing rods have `_Uncast` and `_Cast`.
- Repair: the metal's ingot (`setRepairIngot`). Tool classes `ItemSwordAdv`, `ItemShovelAdv`, `ItemPickaxeAdv`, `ItemAxeAdv`, `ItemHoeAdv`, `ItemShearsAdv`, `ItemFishingRodAdv`, `ItemSickleAdv`, `ItemBowAdv`, `ItemArmorAdv`. Their behaviour (what a sickle breaks, bow draw speed, rod speed) is in CoFHCore, not read: open question.

Creative tabs: armour `tabArmor`, tools `tabTools`.

#### VanillaEquipment (vanilla material sets, `VanillaEquipment` enum)

Tool material values come from vanilla's `ToolMaterial` (not in this decompile; vanilla 1.7.10 values, verify): Wood 0/59/2.0/0/15, Stone 1/131/4.0/1.0/5, Iron 2/250/6.0/2.0/14, Diamond (EMERALD) 3/1561/8.0/3.0/10, Gold 0/32/12.0/0.0/22.

| Set | Repair | TF items registered | Vanilla item used |
|---|---|---|---|
| Wood | `plankWood` | shears, sickle | fishing rod, bow (no TF item, no recipe) |
| Stone | `cobblestone` | shears, fishing rod, sickle, bow | none |
| Iron | `ingotIron` | fishing rod, sickle, bow | shears (`Items.shears`) |
| Diamond | `gemDiamond` | shears, fishing rod, sickle, bow | none |
| Gold | `ingotGold` | shears, fishing rod, sickle, bow | none |

Names: `wood_shears`, `wood_sickle`, `stone_shears`, `stone_fishing_rod`, `stone_sickle`, `stone_bow`, and so on. Derived bow arrow damage = 1 + damage/8 with arrow speed 1.0. Luck and speed bonuses from the same formulas.

#### Config (`Equipment.<Name>...`, default true unless stated)

- `Equipment.<Metal>.Armor` gates the four armour recipes and creative visibility.
- `Equipment.<Metal>.Tools.{Sword,Shovel,Pickaxe,Axe,Hoe,Shears,FishingRod,Sickle,Bow}` gate each tool's recipe and creative visibility. Items are always registered.
- `Equipment.<Wood|Stone|Iron|Diamond|Gold>.Tools.{Shears,FishingRod,Sickle,Bow}` gate those; Iron has no shears key, Wood has no fishing rod or bow key (both recipes never register).
- Global switches: `TFProps.disableAllArmor`, `TFProps.disableAllTools` (both off the armour or tool recipes), `TFProps.showDisabledEquipment` (show disabled items in creative). Defaults read from `TFProps`: `showDisabledEquipment` **true** (corrected from false), `disableAllArmor` and `disableAllTools` false.

#### Recipes (all `ItemHelper`, shapes from `TFItems.postInit` and `Equipment.postInitv`)

Lexicon, shaped: row1 ` D `, row2 `GBI`, row3 ` R `. D diamond, G `ingotGold`, B book (vanilla `Items` field `field_151122_aG`, confirm the item), I `ingotIron`, R `dustRedstone`.

Dust mixes, shapeless (output x2 unless noted):
- Pyrotheum x2: `dustCoal`, `dustSulfur`, `dustRedstone`, blaze powder (vanilla).
- Cryotheum x2: snowball (vanilla), `dustSaltpeter`, `dustRedstone`, `dustBlizz`.
- Aerotheum x2: sand, `dustSaltpeter`, `dustRedstone`, `dustBlitz`.
- Petrotheum x2: a vanilla item (`field_151119_aD`, identify before coding), `dustObsidian`, `dustRedstone`, `dustBasalz`.
- Blizz dust x2 from `rodBlizz`; Blitz dust x2 from `rodBlitz`; Basalz dust x2 from `rodBasalz`.
- Electrum x2: `dustGold` + `dustSilver`.
- Invar x3: `dustIron`, `dustIron`, `dustNickel`.
- Bronze x4: `dustCopper` x3 + `dustTin`.
- Signalum x4: `dustCopper` x3, `dustSilver`, `bucketRedstone`.
- Lumium x4: `dustTin` x3, `dustSilver`, `bucketGlowstone`.
- Enderium x4: `dustTin` x2, `dustSilver`, `dustPlatinum`, `bucketEnder`.
- The bucket is consumed and no empty bucket is returned (no container handler in the registration).

Smelting, all xp 0.0: ingot to dust for iron, gold, copper, tin, silver, lead, nickel, platinum, mithril, electrum, invar, bronze, signalum, lumium (14). Enderium has no smelting recipe.

Furnace fuel: `dustPyrotheum` burns for `TFProps.dustPyrotheumFuel` (value not read).

Storage, two-way (ingot to 9 nuggets and back), 14 metals: iron, copper, tin, silver, lead, nickel, platinum, mithril, electrum, invar, bronze, signalum, lumium, enderium.
Reverse storage, block to 9 ingots, 13 metals (`blockCopper` to `blockEnderium`; the block items are in `BlockStorage`, not this part).

Gear recipes, `addGearRecipe(gear, ingot)`, 15 gears: iron, gold, and the 13 metals. Shape lives in `ItemHelper` (CoFHCore), not read.

Equipment per enabled metal and tool (`I` = repair ingot, `S` = `stickWood`, `#` = string):
- Helmet `III` / `I I`; chestplate `I I` / `III` / `III`; leggings `III` / `I I` / `I I`; boots `I I` / `I I`.
- Sword `I`,`I`,`S`; shovel `I`,`S`,`S`; pickaxe `III`, ` S `, ` S `; axe `II`, `IS`, ` S`; hoe `II`, ` S`, ` S`.
- Shears ` I` / `I `.
- Fishing rod `  I`, ` I#`, `S #` (string `#`).
- Sickle ` I `, `  I`, `SI `.
- Bow ` I#`, `S #`, ` I#` (string `#`).
- Wood, Stone, Diamond, Gold, Iron: the same tool shapes with the set's repair item (Wood shears and sickle, Stone/Diamond/Gold/Iron as the table above).

#### Open questions (default chosen)

- Copper nugget and copper ingot: `minecraft:copper_ingot` is vanilla, so TF's copper ingot is `shared_with` vanilla and its dust, gear and nugget stay TF. Default: keep copper nugget as TF, use the vanilla copper ingot.
- The thermal_rustpansion mod already has its own copies (`bronze_ingot`, `copper_dust`, `bronze_sword`, `copper_bow`, `bronze_gear`, etc.) under its own namespace, with `c:ingots/*`, `c:dusts/*`, `c:gears/*` and `c:ores/*` tags. Default: TF keeps its own `thermal_foundation:` items and does not use `shared_with`; both mods use the same `c:` tags as the bridge. Rekkit core has no materials module (only `eu` and `pipe`), so nothing shared exists there.
- Bucket rarity and stack size, gear shape, tool and armour behaviour (`ItemSickleAdv`, `ItemBowAdv` draw speed, fishing rod speed, `ItemLexicon`): not read; need CoFHCore classes.
- Vanilla book and petrotheum ingredient field IDs: identify in the decompile before coding.
