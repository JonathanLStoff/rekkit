# IC2 items (map pass, 158 entries)

Source: assets/decompiled/IC2 (IC2 1.115.231-lf, Minecraft 1.4.7). Items are registered in `ic2/core/IC2.java` `load` (lines 516-815). Sprite sheet for every item: `ic2/sprites/item_0.png` (ItemIC2.getTextureFile), index from the constructor. English names: `ic2/core/init/Localization.java` `initItems` (lines 95-271); no lang file is in IC2.jar. Block-placing items are kept only where they are real items (dynamite, cables); barrel, machines, luminators and other block-items are left out.

### Ingots and dusts
- `ItemIC2` (sprite 0-14, 53, 240; stack 64, no durability): 14 dusts and ingots, uranium ore drop (13), tin ingot shared with rustpower_2.
- Copper ingot skipped (Minecraft 26 has it). Silver ingot is RedPower's, not in this family.

### Rubber and resin
- `ItemResin` sticky resin (64) and `ItemIC2` rubber (65); stack 64.

### Cells, cans and coolant
- `ItemCell` empty cell (32) and `ItemIC2` cells: lava 33, H. coal 34, coalfuel 34 (same sprite), bio 35, biofuel 35, water 37, electrolyzed water 43, compressed air 231, re-enriched uranium 41, near-depleted uranium 42; stack 64.
- `ItemGradual` hydration cell (39): durability 10000 from the ItemGradual constructor; stack 1.
- Filled fuel can (52, `ItemFuelCanFilled`) and empty fuel can (51, `ItemFuelCanEmpty`) are one entry; filled stacks 1, empty stacks 64. Coolant (202) is an ItemIC2, stack 64.

### Batteries
- RE-Battery: `ItemBattery` charged (16, 10000 charge, tier 1, 100 transfer) and `ItemBatteryDischarged` (uncharged, stack 16) are one entry, stack 1, durability 27 (ElectricItem).
- Single-Use Battery `ItemBatterySU` (31): capacity 1000, tier 1, no transfer limit.
- Energy Crystal `ItemBattery` (21): 100000 / tier 2 / 250. Lapotron Crystal (26): 1000000 / tier 3 / 600.

### Reactor components
- `ItemReactorUranium` cells (38: 1 cell, 208: 2, 209: 4); `ItemReactorHeatStorage` coolant cells 10k/30k/60k (39, 210, 211); `ItemReactorDepletedUranium` (40). All `ItemGradual`, stack 1, durability 10000 (base ctor).
- `ItemReactorPlating` (71, 212, 213): max heat +1000 / +2000 / +500, effect 0.95 / 0.99 / 0.9; stack 64.
- `ItemReactorHeatSwitch` (214-217; heat 2500 / 5000 / 5000 / 10000) and `ItemReactorVent` (218-220, 72; heat 1000); `ItemReactorVentSpread` (221, side vent 4, stack 1). Heat switches and vents extend `ItemReactorHeatStorage`.
- `ItemReactorHeatpack` (222, max 1000, 1 heat per tick); `ItemReactorReflector` (223: 10000, 224: 40000); `ItemReactorCondensator` (225: 20000, 227: 100000, ctor adds 1, so durability 20001 / 100001).

### Terraformer blueprints
- Empty TFBP (144, `ItemIC2`, stack 64). Six `ItemTFBP` subclasses (145 cultivation, 146 irrigation, 147 chilling, 148 desertification, 149 flatification, 161 mushroom), stack 1 from the ItemTFBP constructor.

### Electric tools
- `ItemElectricTool` subclasses, stack 1, durability 27: mining drill (48: 10000 / tier 1 / 100), diamond drill (49: 10000 / 1 / 100), chainsaw (50), electric hoe (154), electric treetap (165), mining laser (70: 200000 / 2 / 120).
- Nano Saber (77 off, 78 on) is one entry: 40000 / tier 2 / 128. Electric wrench (94, `ItemToolWrenchElectric`): 12000 / 1 / 250, durability 27.
- OD scanner (59, `ItemScanner`): 10000 / 1 / 50. OV scanner (60, `ItemScannerAdv`): 10000 / 2 / 50. Both ElectricItem, durability 27.
- EU-Reader (90, `ItemToolMeter`): not electric, durability none.

### Hand tools and utilities
- `ItemToolWrench` (89, durability 160), `ItemToolCutter` (92, 512), `ItemSprayer` CF sprayer (45, 1602), `ItemTreetap` (66, 16). Stack 1.
- Painter: `ItemToolPainter`, 16 colour instances at sprite 128 (durability 32, stack 1) plus base painter `ItemIC2` (91). One entry; the English name is the same for all.
- Toolbox (162), cropnalyzer (153), dynamite-o-mote `ItemRemote` (61): stack 1. Fertilizer `ItemFertilizer` (160): stack 64. Weed-EX (199): stack 1, durability 64.
- Frequency transmitter (95): stack 1, durability none. Debug item (47, `ItemDebug`): dev item, stack 64.

### Dynamite
- `ItemDynamite` dynamite (62) and sticky dynamite (63): stack 16, no durability; both are block-placing items kept as real items.

### Bronze tools
- `ItemIC2Pickaxe`, `ItemIC2Axe`, `ItemIC2Sword`, `ItemIC2Spade`, `ItemIC2Hoe` (80-84): stack 1, durability 350 (IC2_BRONZE tool material added in IC2.load line 449; mapping to `uq.c` is not in the IC2 jar).

### Bronze and composite armor
- `ItemArmorIC2` bronze helmet (85), chestplate (86), leggings (87), boots (88): durability 165 / 240 / 225 / 195 (material 15 times vanilla slot factors; the slot factors are not in the IC2 jar).
- Composite Vest (103, alloy material 50): durability 800 (chest slot, same factor note).

### Electric armor
- `ItemArmorNanoSuit` (104-107): 100000 / tier 2 / 160 transfer; durability 27, stack 1. Quantum suit `ItemArmorQuantumSuit` (108-111): 1000000 / 3 / 1000.
- BatPack `ItemArmorBatpack` (73): 60000 / 1 / 100. Lappack `ItemArmorLappack` (150): 300000 / 2 / 250.
- Electric jetpack `ItemArmorJetpackElectric` (69): 30000 / 1 / 60, durability 27 (overrides the jetpack's 18002).
- Nightvision goggles (232, `ItemArmorNightvisionGoggles`): 20000 / 1 / 200; durability unconfirmed (utility base, no e() call).

### Utility armor
- Jetpack `ItemArmorJetpack` (68): durability 18002. CF backpack `ItemArmorCFPack` (46): durability 260.
- Hazmat `ItemArmorHazmat`: scuba helmet (228), hazmat suit (229), hazmat leggings (230), rubber boots (67), durability 64 each.
- Solar helmet (164): e(0), durability none. Static boots (67, `ItemArmorStaticBoots`): durability unconfirmed. Static boots and rubber boots share sprite index 67.

### Upgrades
- `ItemUpgradeModule` (sprite 176, meta 0 overclocker, 1 transformer, 2 energy storage): three entries, stack 64.

### Circuits, alloys and parts
- `ItemIC2` (stack 64): electronic circuit (96), advanced circuit (97), advanced alloy (100), raw carbon fibre (74), raw carbon mesh (75), carbon plate (76), UU-Matter (99), iridium ore (151), iridium plate (93), dense copper plate (226), CF pellet (44), grin powder (198), scrap (98), coal ball (158), compressed coal ball (157), coal chunk (156), industrial diamond (155).
- Scrap box `ItemScrapbox` (159): stack 64. Industrial credit coin (101, `ItemIC2`): stack 64.
- Reinforced door `ItemIC2Door` (102): stack 1 is unconfirmed (its base is vanilla `ItemDoor`).

### Fuel items and crop seeds
- H. coal (54), plantball (55), compressed plants (56): `ItemIC2`, stack 64.
- Unknown seeds (152, `ItemCropSeed`): stack 1. Per-crop seed names come from NBT, not from this list.

### Food and drink
- Stone mug `ItemMug` (169, stack 1). Coffee `ItemMugCoffee` (170, stack 1; cold, dark and plain coffee are metadata 0-2 of one item).
- Booze `ItemBooze` (192, stack 1): no English name in Localization (unconfirmed).
- Coffee beans (167), coffee powder (168), hops (174): `ItemIC2`, stack 64. Terra wart `ItemTerraWart` (166): stack 64.
- Tin can (57, `ItemIC2`) and filled tin can (58, `ItemTinCan`): one entry, stack 64.

### Cables
- `ItemCable` (sprite 112): one class holds the cable metadata variants (copper, insulated and double insulated gold, HV variants, glass fibre, ultra-low-current, EU detector, EU splitter; 13 names in Localization). One entry, stack 64. Its placed form is a block.
