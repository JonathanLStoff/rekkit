# Forustry - Technical Specification & Recreation Guide

## 1. Overview & Version Target
* **Target Version:** Forustry v2.2.8.4 for Minecraft 1.5.2 / 1.4.7 (and v1.4.8.7 for Minecraft 1.2.5).
* **Author:** SirSengir.
* **Core Philosophy:** Biological simulation, Mendelian genetics, apiculture (bee breeding), arboriculture (tree cross-pollination), ecological agriculture, biofuel production chains, and specialized automated backpacks.

---

## 2. Apiculture (The Bee Genetics System)

### 2.1 The Caste System & Life Cycle
* **Castes:**
  * **Princess:** Single female bee carrying genetic code.
  * **Drone:** Male fertilizing bee; stacks up to 64.
  * **Queen:** Formed when a Princess mates with a Drone in an Apiary/Bee House.
* **Life Cycle:**
  * A Queen lives for a fixed number of life ticks (determined by its Lifespan chromosome).
  * Periodically produces Honey Combs and specialty drops into the apiary inventory.
  * On death, the Queen disintegrates and produces:
    * **Exactly 1 Princess** (inheriting combined alleles).
    * **1 to 4 Drones** (inheriting combined alleles).
    * Specialty comb drops.

### 2.2 Chromosomes & Mendelian Inheritance
Each bee carries two alleles for every trait: **Active (Phenotype)** and **Inactive (Recessive/Genotype)**.
1. **Species:** (e.g. Forest, Meadows, Common, Cultivated, Noble, Majestic, Imperial, Diligent, Unweary, Industrious, Tropical, Wintry, Marshy, Demonic, Ender).
2. **Lifespan:** Shortest (10 min), Short (20 min), Normal (30 min), Long (40 min), Longest (70 min).
3. **Production Speed:** Slowest, Slower, Normal, Fast, Faster, Fastest.
4. **Pollination (Flowering):** Rate at which neighboring flowers or leaves mutate.
5. **Flower Provider:** Vanilla Flowers, Wheat, Vines, Netherwart, Jungle, Cacti.
6. **Climate Tolerance:**
  * **Temperature:** Neutral, Up 1-3, Down 1-3, Both 1-3.
  * **Humidity:** Neutral, Up 1-2, Down 1-2, Both 1-2.
7. **Diurnal:** Can fly during daylight.
8. **Nocturnal:** Can fly at night.
9. **Cave / Tolerant Flyer:** Can fly underground without direct sky access; can fly in rain.
10. **Special Effects:** Aggressive (damages players), Heroic (damages hostile mobs), Poisonous (poisons players), Radioactive, Creeper (explodes), Glacial (freezes area).

### 2.3 Housing & The Alveary Multiblock
* **Bee House:** Cheap wooden box. Queen produces combs 3x faster, but bees **cannot mutate** and always produce identical offspring.
* **Apiary:** Standard breeding structure. Holds 3 Frame slots:
  * Untreated Frame (increases production, shortens lifespan).
  * Impregnated Frame.
  * Proven Frame.
* **Alveary:**
  * 3x3x3 multiblock composed of 27 **Alveary Blocks**.
  * Extreme breeding speed and high mutation rates.
  * Modular upgrades replace exterior blocks:
    * **Alveary Heater:** Raises temperature to breed tropical bees in cold biomes.
    * **Alveary Fan:** Cools temperature to breed wintry bees.
    * **Alveary Hygroregulator:** Adjusts humidity.
    * **Alveary Swarmer:** Spawns extra princesses.
    * **Alveary Rain Shield:** Shields bees from rain.

---

## 3. Arboriculture & Tree Breeding
* Bees visiting leaf blocks cross-pollinate trees, mutating leaves into hybrid varieties.
* Grafting with a **Grafter** guarantees sapling drops from mutated leaves.
* Produces exotic wood species (Teak, Balsa, Mahogany, Kapok, Chestnut, Cherry, Ebony, Baobab, Sequoia) and harvestable fruits (Plums, Walnuts, Papayas, Dates).

---

## 4. Automated Agriculture & Farming Systems

### 4.1 Automated Farm Multiblocks
* Powered by BuildRust MJ or Forustry engines.
* Requires continuous supplies of **Water**, **Fertilizer** (Apatite-based), and soil substrates (Humus, Bog Earth, Sand, Dirt).
* Farm Types:
  * **Arboretum / Tree Farm:** Clears land, places Humus, plants saplings, cuts mature trees, harvests wood and apples.
  * **Peat Bog:** Places Bog Earth; harvests Bog Earth once it matures into harvestable **Peat** (high-density solid fuel).
  * **Crop Farm:** Auto-farms Wheat, Potatoes, Carrots, Melons, Pumpkins.
  * **Infernal Farm:** Auto-farms Netherwart and Soul Sand.
  * **Succulent Farm:** Auto-farms Cactus and Sugarcane.

---

## 5. Industrial Machinery & Biofuel Production

### 5.1 Biofuel Pipeline
1. **Squeezer:**
   * Squeezes Seeds $\rightarrow$ **Seed Oil** (used for Impregnated Casings).
   * Squeezes Apples / Fruits $\rightarrow$ **Fruit Juice**.
2. **Fermenter:**
   * Combines organic biomass (Saplings, Wheat, Sugarcane) with Water, Fruit Juice, or Honey.
   * Produces **Biomass** (green liquid).
3. **Still:**
   * Distills Biomass using MJ power into **Biofuel / Ethanol** at a 10:3 ratio.
   * High-energy combustible fuel for Combustion and Biogas engines.

### 5.2 Processing & Energy Machines
* **Centrifuge:**
  * Spins Honey Combs into Honey Drops, Beeswax, Pollen Clusters, Propolis, and specialty drops.
* **Carpenter:**
  * Combines crafting materials with liquids (Water, Seed Oil, Creosote, Honey).
  * Crafts Impregnated Casing, Impregnated Sticks, Woven Backpacks, and Crates.
* **Thermionic Fabricator:**
  * Melts Sand / Glass with MJ into Molten Glass.
  * Crafts **Electron Tubes** (Copper, Tin, Bronze, Iron, Gold, Diamond) used for farm circuit boards.
* **Engines:**
  * **Clockwork Engine:** Hand-wound engine for early-game kinetic power.
  * **Peat-Fired Engine:** Burns Peat to generate 1–2 MJ/t; produces **Ash** byproduct.
  * **Biogas Engine:** Burns Biomass or Liquid Honey with a lava kickstart; outputs up to 5 MJ/t.

---

## 6. Logistics: Specialized Backpacks
Backpacks automatically scoop up matching item drops directly into their dedicated internal inventories:
* **Miner's Backpack:** Ores, ingots, gems, dusts, coal, redstone.
* **Digger's Backpack:** Dirt, cobblestone, stone, sand, gravel, flint.
* **Forester's Backpack:** Logs, planks, saplings, leaves, flowers, seeds.
* **Hunter's Backpack:** Mob drops (bones, arrows, gunpowder, rotten flesh, leather, ender pearls).
* **Builder's Backpack:** Bricks, stairs, slabs, glass, torches, building materials.
* **Adventurer's Backpack:** Tools, weapons, specialty items.
* **Capacity:** Standard Backpack (15 slots) $\rightarrow$ Woven Backpack (45 slots, upgraded via Carpenter).

---

## 7. World Generation & Resources
* **Apatite Ore:** Spawns in giant, expansive seams at high elevations (Y=40 to Y=80). Yields Apatite gems, the core ingredient in Fertilizer.
* **Copper & Tin Ores:** Standard world gen veins.
* **Wild Beehives:**
  * Forest Hive (Forest biomes).
  * Meadows Hive (Plains biomes).
  * Modest Hive (Desert biomes).
  * Tropical Hive (Jungle biomes).
  * Wintry Hive (Taiga/Tundra biomes).
  * Marshy Hive (Swamp biomes).
  * Resonant / Ender Hive (The End).

---

## 8. Complete Registry (superseded: the registries of the slices below hold the real ids)

### Blocks
1. `forustry:bee_house`
2. `forustry:apiary`
3. `forustry:alveary_plain`
4. `forustry:alveary_heater`
5. `forustry:alveary_fan`
6. `forustry:alveary_hygroregulator`
7. `forustry:alveary_swarmer`
8. `forustry:engine_clockwork`
9. `forustry:engine_peat`
10. `forustry:engine_biogas`
11. `forustry:machine_centrifuge`
12. `forustry:machine_squeezer`
13. `forustry:machine_carpenter`
14. `forustry:machine_fermenter`
15. `forustry:machine_still`
16. `forustry:machine_fabricator`
17. `forustry:farm_plain`, `forustry:farm_gearbox`, `forustry:farm_hatch`, `forustry:farm_valve`
18. `forustry:ore_apatite`
19. `forustry:ore_copper`, `forustry:ore_tin`
20. `forustry:beehive_*` (Forest, Meadows, Modest, Tropical, Wintry, Marshy, Ender)

### Items
1. `forustry:bee_queen`, `forustry:bee_princess`, `forustry:bee_drone`
2. `forustry:scoop` (Tool to safely harvest wild beehives)
3. `forustry:grafter` (Tool to guarantee sapling drops)
4. `forustry:honey_comb_*` (Honey, Cocoa, Simmering, Frozen, Dripping, Silky, etc.)
5. `forustry:honey_drop`
6. `forustry:beeswax`
7. `forustry:royal_jelly`
8. `forustry:pollen_cluster`
9. `forustry:propolis`
10. `forustry:fertilizer`
11. `forustry:humus`
12. `forustry:bog_earth`
13. `forustry:peat`
14. `forustry:ash`
15. `forustry:apatite`
16. `forustry:impregnated_casing`
17. `forustry:impregnated_stick`
18. `forustry:electron_tube_*` (Copper, Tin, Bronze, Iron, Gold, Diamond)
19. `forustry:backpack_miner`, `forustry:backpack_digger`, `forustry:backpack_forester`, `forustry:backpack_hunter`, `forustry:backpack_builder`, `forustry:backpack_adventurer` (and woven T2 upgrades)

---

## 9. Recreation Implementation Notes for Rekkit (Rust)
1. **Genetics Engine:**
   * Represent individual bees as bit-packed or struct records containing pairs of alleles: `struct Chromosome<T> { active: T, inactive: T }`.
   * On Queen death, evaluate a 2x2 Punnett square crossing the Queen's alleles with the Drone's alleles. Apply species mutation probability matrices (e.g. `Forest` + `Meadows` $\rightarrow 15\%$ `Common`).
2. **Backpack Pickup Interceptor:**
   * In the server item pickup event hook, check player inventory for backpacks before placing items in standard inventory slots. If an item matches a backpack's inclusion filter, route the stack directly into the backpack's serialized inventory.
3. **Alveary Multiblock Formation:**
   * Validate 3x3x3 bounds: verify 27 valid alveary blocks, detect special upgrade blocks, and aggregate climate modification offsets into a single tick controller.

<!-- parts:begin (make spec-merge writes this; edit the part files) -->
## Part details

### alveary

# Forustry slice: alveary (1.7.10 Java, NEW 4.2.16.64 wins)

Source: forustry/apiculture/multiblock (AlvearyController, TileAlveary*, AlvearyMultiblockSizeLimits, MultiblockLogicAlveary), forustry/apiculture/blocks/BlockAlveary, forustry/apiculture/AlvearyBeeModifier, forustry/apiculture/inventory (InventorySwarmer, InventoryAlvearySieve, InventoryHygroregulator), gui (ContainerAlveary*, GuiAlveary*), forustry/energy/EnergyManager (consumeEnergyToDoWork, setReceiveOnly), forustry/core/multiblock (RectangularMultiblockControllerBase.isMachineWhole).

Other slices: the controller's bee logic is `bee_housing-beekeeping-logic`; the RF parts (fan, heater) use `engines-powered-base`.

Not read (named in notes, the tickets read them where they need them): TileAlveary.getGui/getContainer body, the allowsAutomation bodies of the plain, sieve and fan/heater tiles, the BlockStructure base, the liquid-tank GUI widget size, the EnumTemperature and EnumHumidity thresholds, the bee logic's multiplication of modifiers, BeeManager.inducers values, HiveDecorator.genHive.

### Alveary: structure
- One block type, 8 metas (BlockAlveary.Type): 0 plain, 1 entrance, 2 swarmer, 3 fan, 4 heater, 5 hygroregulator, 6 stabiliser, 7 sieve. Each meta has its own tile (createTileEntity): plain and entrance use TileAlvearyPlain, the rest their own class. Fan and heater both extend TileAlvearyClimatiser.
- Multiblock controller: AlvearyController (RectangularMultiblockControllerBase). Size limits (AlvearyMultiblockSizeLimits): min 27 connected parts, min 3x3x3, max 3x3x3. So the only shape is a solid 3x3x3 cube of alveary parts (27 of 27 cells).
- Layers of the cube (y=0 bottom, y=2 top; local x,z 0..2):
  - Centre cell (1,1,1): must be a Plain tile (plain or entrance). Interior rule (isGoodForInterior).
  - Top layer y=2, all 9 cells: exterior at level 2, must be a Plain tile (plain or entrance); anything else fails (isGoodForExteriorLevel).
  - Bottom layer y=0 (9 cells) and middle ring y=1 (8 cells): any alveary part, any of the 8 metas.
- Above the cube, the layer y=3 over the 3x3 footprint: all 9 cells must be wood slabs (BlockUtil.isWoodSlabBlock) in the bottom half (meta & 8 == 0). Ordered check, after the cube checks.
- Air ring: the 16 cells around the top footprint at height y=2 (the 5x5 ring, outside the 3x3) must not be opaque cubes (block.func_149662_c() false). Air, glass and the like pass.
- Build order of checks (isMachineWhole): (1) base: connected parts < 27 gives "small"; (2) base: bounding box above 3 on any axis gives "large.x/y/z", below 3 gives "small.x/y/z"; (3) base: each cell in the box: a part of another controller type gives "invalid.part" with the cell and the class name; exterior cells call isGoodForExteriorLevel, interior cells isGoodForInterior; (4) alveary: slab layer; (5) alveary: air ring.
- Messages (lang keys, the English text is in the lang file): needPlainOnTop (top layer non-plain), needPlainInterior (centre non-plain), needSlabs (slab layer missing a wood bottom slab), needSpace (air ring opaque), error.small (count) with 3 3 3, error.large.x/y/z and error.small.x/y/z with 3, error.invalid.part with the cell and "AlvearyController".
- Forms (TileAlveary.onMachineAssembled, TileAlvearyPlain.onMachineAssembled): every part re-renders and is re-set in the world. Plain tiles on the top layer that sit on an edge-middle or the top centre (x==1 or z==1 in the cube, so 5 cells: the four edge-middles and the top centre) change meta to ENTRANCE (1). Top corners stay plain. The 5 cells are still TileAlvearyPlain, so the cube stays valid.
- Breaks (TileAlveary.onMachineBroken, TileAlvearyPlain.onMachineBroken): every part re-renders; an entrance goes back to PLAIN (0). The controller's onBlockRemoved removes the part from its modifier, listener, climatiser and active sets.
- Trigger: any neighbour update on an alveary block (BlockAlveary.func_149695_a) calls getController().reassemble(). Removing one part breaks the machine; a half-removed cube is not formed (the check fails and every part is released).
- Faces when formed (block texture, BlockAlveary.func_149691_a and func_149673_e): icons 0 plain, 1 entrance, 2 bottom (used for top and bottom faces of plain, entrance, swarmer, stabiliser and sieve), 3 left and 4 right (side walls of a plain next to an entrance on the X axis, chosen by the Z neighbour), 5 swarmer off and 6 swarmer on (sides), 7 heater off and 8 heater on, 9 fan off and 10 fan on, 11 valve (hygroregulator, all sides), 12 stabiliser (sides), 13 sieve (sides). Fan, heater and hygroregulator use their icon on every face, top and bottom included. Meta 0 and 1 use the func_149691_a rule; metas 2 and up use the tile's getIcon(side).
- Multiblock entry: see features.json (multiblocks.alveary).

### Alveary: plain and entrance
- Plain (meta 0) and entrance (meta 1): no RF, no fluid, no items, no tick work (no updateServer). Each is a structure part. Their getGui/getContainer come from TileAlveary (not read; expected to open the bee housing GUI, see controller GUI).
- Automation: plain and entrance blocks let pipes and hoppers reach the alveary's bee inventory.
- Trigger for the entrance: only the meta changes; the tile is the same TileAlvearyPlain.

### Alveary: swarmer (meta 2)
- Tile TileAlvearySwarmer (ISidedInventory, IActivatable). Inventory InventorySwarmer: 4 slots (0..3), canSlotAccept only when the stack is a key of BeeManager.inducers. Gui slots (ContainerAlvearySwarmer, player inventory at 8,87): slot 0 at (79,52), slot 1 at (100,39), slot 2 at (58,39), slot 3 at (79,26), all SlotFiltered (inducers). No gauge. Automation allowed (allowsAutomation true); sides via the inventory adapter (default, not read).
- Queen source: getPrincessStack = the controller's bee inventory queen (getBeeInventory().getQueen()), only if BeeManager.beeRoot.isMated(queen). The queen is not consumed.
- updateServer(tickCount), run by the controller every tick:
  1. If pendingSpawns is non-empty: active = true; if tickCount % 1000 == 0, trySpawnSwarm(). Else active = false.
  2. If tickCount % 500 == 0 and a mated queen exists: consumeInducerAndGetChance() takes one inducer from the first slot holding a BeeManager.inducers key (decrements the slot by 1) and returns its chance value (per 1000); no inducer means chance 0 and nothing happens. The inducer is used even when the roll fails. If nextInt(1000) < chance: copy the queen's bee (getMember), setIsNatural(false) (an ignoble princess), and push its princess stack onto pendingSpawns.
  3. trySpawnSwarm: peek the top of pendingSpawns, build a HiveDescriptionSwarmer and a Hive, pick a random chunk within 40 blocks of the swarmer in x and z, and call HiveDecorator.genHive. On success pop the stack; on failure it stays queued and the next attempt is 1000 ticks later.
- Output of the process: an ignoble princess (natural=false) goes into the world as a hive/swarm, never into an item slot. Nothing is stored in the swarmer's own slots except the inducers.
- No RF, no fluid. Active texture: sides 6 while active, 5 while idle; top and bottom 2.
- Save (func_145841_b): "Active" flag and "PendingSpawns" list (entries with "Slot" byte and the stack).

### Alveary: fan and heater (meta 3 and 4)
- Both extend TileAlvearyClimatiser; they differ only in their definition (below). Energy: buffer 2000 RF, at most 1000 RF a transfer, receive-only (setReceiveOnly), from any side (side rules in the energy manager, not read). No items, no fluids, no gui of their own (inherit TileAlveary's).
- Per controller tick (changeClimate): if workingTime < 20 and the buffer has 50 RF (consumeEnergyToDoWork(1, 50): 50 RF per call), workingTime += 5. Then if workingTime > 0: workingTime--, and the climate changes by the definition's amount for this tick. setActive(workingTime > 0).
- Steady state: 50 RF every 5 ticks, 10 RF per tick average; the first 4 ticks after start use 50 RF each tick (the counter builds up to 24 ticks banked, 20 to 24 range).
- Fan definition: change -0.01 per tick on temperature, bounds: floor 0.05 (boundaryDown), ceiling 2.5 (boundaryUp). Icons off 9, on 10.
- Heater definition: change +0.01 per tick, bounds: floor 0.0, ceiling 2.5. Icons off 7, on 8.
- Bounds: the controller clamps each change so biome temperature plus the total change stays between the floor and the ceiling (addTemperatureChange, below).
- Save: EnergyManager NBT and "Heating" (workingTime).

### Alveary: hygroregulator (meta 5)
- Tile TileAlvearyHygroregulator (IFluidHandler, IInventory). Tank FilteredTank 10000 mB, accepts water, lava and liquid ice only (TankManager). Input slot 0 (InventoryHygroregulator: accepts a container only when the tank accepts its fluid); gui slot 0 at (56,38), SlotFiltered; the gauge is a TankWidget at (104,17) on tank 0 (widget size not read). Player inventory at 8,84. Automation allowed; fill goes through the tank manager.
- Recipes (in order water, lava, ice; matched by isFluidEqual): water: transferTime 1 tick per mB, humidity +0.01, temperature -0.005 per tick; lava: 10 ticks per mB, humidity -0.01, temperature +0.005; liquid ice: 10 ticks per mB, humidity +0.02, temperature -0.01.
- changeClimate, per controller tick: if transferTime <= 0 and the tank holds fluid: currentRecipe = recipe for the tank's fluid; if a recipe exists, drain its 1 mB and set transferTime = recipe.transferTime. If transferTime > 0: transferTime--, and with a current recipe add its humidity change (bounds 0 and 1) and its temperature change (bounds 0 and 2); with no recipe set transferTime = 0. Every 20 ticks FluidHelper.drainContainers on the container slot.
- Consumption: water 1 mB per tick (full speed); lava and ice 0.1 mB per tick each.
- Gauge: the tank gauge (TankWidget at 104,17 for tank 0). No progress gauge.
- Save: tank NBT, "TransferTime", "CurrentLiquid" (the recipe's liquid when a recipe is current).

### Alveary: stabiliser (meta 6)
- Tile TileAlvearyStabiliser: a bee modifier (AlvearyStabiliserBeeModifier): getMutationModifier returns 0.0 for every mutation chance in this alveary. The bee logic (bee_housing slice) multiplies the housing's modifiers into the mutation chance, so 0.0 stops mutation in a formed alveary (confirm the multiplication in that slice).
- No RF, fluid, items, gui of its own, no tick work. Icons: 12 on sides, 2 on top and bottom.

### Alveary: sieve (meta 7)
- Tile TileAlvearySieve, inventory InventoryAlvearySieve (5 slots). Slots 0..3 hold the pollen (SlotOutput in ContainerAlvearySieve at (94,52), (115,39), (73,39), (94,26)); slot 4 is the woven silk (SlotFiltered at (43,39); canSlotAccept only woven silk). Player inventory at 8,87. Gui texture sieve.png. No gauge.
- Bee listener (AlvearySieveBeeListener.onPollenRetrieved): if canStorePollen (silk in slot 4 and at least one empty slot in 0..3), the pollen stack goes into the first empty pollen slot and the listener returns true; otherwise it returns false and the pollen is not stored.
- Pickup rules (onPickupFromSlot): taking a pollen (slots 0..3) clears the silk in slot 4 (the silk is used up); taking the silk clears all four pollen slots.
- No RF, fluid, tick work. Icon: 13 on sides, 2 on top and bottom.

### Alveary: climate sums
- Each controller tick, in order: (1) active components update (swarmers); (2) beekeeping logic canWork and doWork (bee slice); (3) every climatiser's changeClimate, in set order (fans, heaters, hygroregulators), each adding its change; (4) tempChange and humidChange are equalised: each is multiplied by 0.95, and set to 0 when within plus or minus 0.001.
- addTemperatureChange(change, floor, ceiling): tempChange += change; tempChange = max(floor - T, tempChange); tempChange = min(ceiling - T, tempChange), where T is the biome temperature at the controller's coordinates. So biome temperature plus tempChange stays within [floor, ceiling] after each add.
- addHumidityChange(change, floor, ceiling): the same with humidity (biome rainfall, field_76751_G) and humidChange.
- Exact values: temperature = biome temperature at the reference coordinate + tempChange; humidity = biome rainfall + humidChange. getTemperature returns HELLISH if the bee modifier is hellish or the biome is hellish and tempChange >= 0; otherwise EnumTemperature.getFromValue (thresholds not read). getHumidity uses EnumHumidity.getFromValue (thresholds not read).
- Fade: with no source, each tick multiplies the change by 0.95 (about 13 ticks to halve). From 0.01 to 0.001 takes about 45 ticks.
- Limits in one line: temperature change is kept between floor and ceiling of each source (fan 0.05 to 2.5, heater 0 to 2.5, hygroregulator 0 to 2 by its own bounds); humidity between 0 and 1 for hygroregulator changes.
- Hygroregulator water drives humidity up and cools; lava warms and dries; ice humidifies strongly and cools.

### Alveary: bee changes
- AlvearyBeeModifier, added in the controller's constructor: getTerritoryModifier returns 2.0 for every bee housed in a formed alveary (territory doubled).
- Stabiliser: mutation modifier 0.0 (see stabiliser).
- Hellish and temperature/humidity: through the controller's getTemperature/getHumidity (above).
- Bees' production and breeding run through the bee logic (bee_housing slice). The alveary's bee inventory is InventoryBeeHousing with 9 slots (queen, drones, frames) and the controller's beekeepingLogic (bee slice).
- Swarmer effect: ignoble princess (natural=false) into a swarm; see the swarmer section.

### Alveary: controller GUI
- GuiAlveary (controller UI, ContainerAlveary: bee slots through ContainerBeeHelper.addSlots at player inventory 8,108). Only the health meter is drawn here: at (guiLeft+20, guiTop+37), 4 px wide, height getHealthScaled(46) out of 46, drawn from the bottom up (y+46-height), texture x = 176 + tank-level-scaled 16 (EnumTankLevel.rateTankLevel of getHealthScaled(100)), y 0. Its value is the controller's getHealthScaled (the bee logic, not read).

### Alveary: persistence
- Controller: "TempChange", "HumidChange" floats, the bee logic and bee inventory (bee slice).
- Fan and heater: EnergyManager NBT, "Heating". Hygroregulator: tank, "TransferTime", "CurrentLiquid". Swarmer: "Active", "PendingSpawns". Plain, entrance, stabiliser, sieve: TileAlveary base only (the sieve's inventory through its adapter).

### bee_effects

# Forustry slice: bee_effects (NEW = forestry_1.7.10-4.2.16.64)

Java: `forustry\apiculture\genetics\alleles\` (AlleleEffect, AlleleEffectThrottled, 17 effect classes, AlleleEffectNone).
Species that carry each effect: the species table in map_bees.md (column "effect"); not repeated here.

## Slice notes
- Ported as RF-free, block-and-entity rules. Each effect is an allele of the EFFECT chromosome; the housing calls
  `doEffect` once per tick and `doFX` for particles. No effect has a block entity or GUI of its own.
- Armour: `BeeManager.armorApiaristHelper.wearsItems(entity, uid, true)` returns the number of apiarist armour pieces
  (0 to 4) the entity wears. Every rule below that reads armour uses that count. Horizon needs the armour hook (see
  map_bees.md, "Apiarist armour"). Where the count is 4 or more, the effect does nothing to that entity.
- Miasmic exists in NEW (`AlleleEffect.createAlleles`, a Potion effect). map_bees.md says it is OLD-only: that note is wrong
  (follow-up for the map_bees owner). The 1.4.7 class is a different rule (last section).

### bee_effects: throttle, area and armour
Base class `AlleleEffect`, throttled subclass `AlleleEffectThrottled` (51 lines).
- Constructor args: (name, isDominant, throttle, requiresWorking, isCombinable). Dominant and combinable come from these.
- `validateStorage`: the throttled base wants an `EffectData(1, 0)` (one int, the counter). Creeper uses 3 ints,
  Fungification 2 ints; their own `validateStorage` overrides.
- `doEffect` (final in the throttled base), in order:
  1. If `requiresWorking` and `housing.getErrorLogic().hasErrors()`: return the storage. The counter does NOT advance.
  2. Counter `time = storage[0]`, then `time += 1` and stored. If `time < throttle`: return.
  3. Otherwise counter set to 0 and `doEffectThrottled` runs. Net: the effect runs on every `throttle`-th call that
     is not blocked by errors.
- Area `getModifiedArea(genome, housing)`: `territoryModifier = housingModifier.getTerritoryModifier(genome, 1.0F)`,
  area = genome territory * modifier, each axis raised to at least 1.
- Bounding box `getBounding`: same modified area, min = housing coordinates + (-0.5 * area), max = min + area.
  `getEntitiesInRange` returns the entities of the class whose box overlaps that box.
- Random point `Vect.getRandomPositionInArea(rand, area)`: a random point in [0, area) per axis.
- Glacial and Radioactive's block scan do NOT use the modified area: see their sections (raw territory).

### bee_effects: hurts
Entities hit or set alight. Armour counts are the apiarist pieces worn.

#### aggressive (AlleleEffectAggressive)
- Throttle 40, not requires working, not combinable, dominant.
- Every EntityLivingBase in the modified area: damage = 4 - armour count; if > 0, attackEntityFrom(damage type
  "bee.aggressive", damage). Table: 0 pieces 4, 1: 3, 2: 2, 3: 1, 4: none.

#### heroic (AlleleEffectHeroic)
- Throttle 40, requires working, not combinable, not dominant.
- Every EntityMob in the modified area takes 2.0 damage, type "bee.heroic". No armour.

#### misanthrope (AlleleEffectMisanthrope)
- Throttle 20, not requires working, not combinable, dominant.
- Every EntityPlayer in the modified area: damage = 4 - armour count, if > 0, type "bee.end". Same table as aggressive.

#### ignition (AlleleEffectIgnition)
- Throttle 20, not requires working, combinable, not dominant.
- Every EntityLivingBase in the modified area: chance (out of 1000) and fire seconds from the armour count:
  0 pieces: 50 (5%), 500 s; 1: 35 (3.5%), 350 s; 2: 20 (2%), 200 s; 3: 5 (0.5%), 50 s; 4 or more: no roll.
  A roll `nextInt(1000) < chance` sets fire with `setFire(seconds)` (MC: cannot lower an existing fire).
- Particles (own `doFX`): one call in two draws the base swarm particle; the other draws an ignition particle at the
  FX coordinates with y + 0.5.

#### creeper (AlleleEffectCreeper)
- Throttle 20, not requires working, combinable, dominant. Storage 3 ints: [0] throttle counter, [1] fuse ticks,
  [2] explosion force. `validateStorage` gives `EffectData(3, 0)` when the stored data is not 3 ints.
- Each throttled run:
  1. If fuse [1] > 0: fuse = fuse - 1; if fuse <= 0, `createExplosion(null, housing x, y, z, force [2], false)`. The
     fuse is set to 2 when triggered, so the blast is on the second throttled run after the trigger. Return.
  2. Else for each EntityPlayer in the modified area, in order: force [2] = 12 (set first, every player);
     count = armour pieces; if count <= 3: chance = 50 for 0, 35 for 1, 20 for 2, 5 for 3 (out of 1000), and force is
     set to 12, 10, 8, 6 for 0, 1, 2, 3 pieces. Roll `nextInt(1000) < chance`: play "mob.creeper" (volume 4.0) at the
     housing block and set the fuse to 2.
  Quirk: force is overwritten by each player in the loop, so the last player decides the force even if an earlier one
  triggered. 4 or more pieces: no roll and force 12 (set anyway).
- Explosion centre is the housing block coordinates (not + 0.5).

### bee_effects: helps
Potion effects on living entities (beatific, drunkard, miasmic) and mob control (repulsion).

#### beatific (AlleleEffectPotion, Potion.regeneration)
- Potion regeneration, duration 100 ticks, amplifier 0; throttle 200, chance 1.0 (every entity), requires working,
  not combinable, not dominant.
- Every EntityLivingBase in the modified area that is not an IMob gets it (good potion: no armour). Mobs are skipped.
- Particles: one call in two the swarm base; the other a potion-coloured effect particle (colour from the potion) at the
  FX coordinates, y + 0.5.

#### drunkard (AlleleEffectPotion, Potion.confusion)
- Confusion, duration 100, throttle 200, chance 1.0, requires working, not combinable, not dominant. A bad potion.
- Every EntityLivingBase in the modified area: armour count 4 or more: skipped; 3: 25 ticks; 2: 50; 1: 75; 0: 100.

#### miasmic (AlleleEffectPotion, Potion.poison) (NEW)
- Poison, duration 600, throttle 100, chance 0.1 (per entity, rolled `nextFloat() < 0.1` before anything else), requires
  working, not combinable, not dominant. A bad potion.
- Each EntityLivingBase in the modified area, rolled first, then armour: 4 or more: skipped; 3: 150 ticks; 2: 300;
  1: 450; 0: 600.

#### repulsion (AlleleEffectRepulsion)
- Throttle 100, requires working, combinable, not dominant.
- Every EntityMob in the modified area that has no `AIAvoidPlayers` task gets one at task priority 3:
  `AIAvoidPlayers(mob, 6.0, 0.25, 0.3)`. Never removed. No armour.

### bee_effects: changes blocks
Blocks in the housing's area change. Glacial and radioactive scan a box that is not the modified one.

#### glacial (AlleleEffectGlacial)
- Throttle 200, requires working, not combinable, not dominant.
- Housing temperature HELLISH, HOT or WARM: nothing. Any other temperature: 10 times, a random point in the RAW genome
  territory (no housing modifier, no minimum), at the housing origin with offset -0.5 * territory. If that block is
  `water` (Blocks.water, field_150355_j) and the block above is air, set it to `ice` (field_150432_aD).

#### snowing (AlleleEffectSnowing)
- Throttle 20, requires working, combinable, not dominant.
- Same temperature test as glacial (HELLISH, HOT, WARM: nothing).
- Once: a random point in the modified area (offset -0.5 * area). If the block below it is solid on top: if the block there
  is `snow_layer` with meta < 7, meta + 1 (flags 3); else if it is replaceable, place `snow_layer` meta 0 (flags 3).
- Particles (own `doFX`): one call in three a snow particle at a random point in the modified area (no temperature test),
  else the base swarm particle.

#### radioactive (AlleleEffectRadioactive)
- Throttle 40, not requires working, combinable, dominant. Two steps, both in the throttled run:
  1. harm: every EntityLivingBase in the modified area: damage = 8 - 2 * armour count; if > 0, attackEntityFrom(type
     "bee.radioactive"). Table: 0 pieces 8, 1: 6, 2: 4, 3: 2, 4: none.
  2. destroy: area = RAW genome territory * 2 (no housing modifier, no minimum); offset -0.5 * area around the housing.
     Up to 20 random points. Skip a point if y <= 1, y >= world height (256), the point is in the housing's column at or
     below the housing's y, or the block is air. Skip if the block is BlockAlveary, or its tile is an IBeeHousing, or its
     hardness is below 0 (unbreakable). Otherwise set air and STOP: at most one block per run.

#### fertile (AlleleEffectFertile)
- Throttle 6, requires working, not combinable, not dominant. Columns: x and z = housing centre + random in the modified
  area (`centre + nextInt(area) - area / 2`); y runs from housing y - area.y / 2 - 1 (min) to y + area.y / 2 + 1 (max).
- Up to 5 tries: scan the column top to bottom; the first block that ticks randomly and is IGrowable or IPlantable gets
  `scheduleBlockUpdate(x, y, z, block, 5)` (a block tick 5 ticks later, not growth now). A try with no such block re-rolls x and z.

### bee_effects: makes things
Items become mobs (reanimation, resurrection), experience (exploration), mushroom and cow changes (mycophilic).

#### reanimation (AlleleEffectResurrection, list "reanimation")
- Throttle 40, requires working, combinable, dominant. Reads EntityItems in the modified area; the list is shuffled each
  run (in place), then the first entity whose item matches an entry wins (one spawn per run). Entries:
  bone -> Skeleton, arrow -> Skeleton, rotten_flesh -> Zombie, blaze_rod -> Blaze.
- Match is `ItemStackUtil.isIdenticalItem`. Spawn at the item's position; stack size - 1; if 0 left, the item is set dead.
  An item already dead is skipped.

#### resurrection (AlleleEffectResurrection, list "resurrection")
- Throttle 40, requires working, combinable, dominant. Same procedure as reanimation with entries:
  gunpowder -> Creeper; ender_pearl -> Enderman; string -> Spider; spider_eye -> Spider; string -> CaveSpider;
  spider_eye -> CaveSpider; ghast_tear -> Ghast; dragon_egg -> EnderDragon (the dragon_egg block item).

#### mycophilic (AlleleEffectFungification)
- Throttle 10, not requires working, not combinable, dominant. Storage 2 ints: [1] cow counter.
- Each run, block part: a random point in the modified area, up to 10 tries: grass -> mycelium (setBlock); dirt that can
  see the sky -> mycelium; red or brown mushroom -> the mushroom block is removed and a giant mushroom grows there
  (WorldGenBigMushroom type 0 for brown, 1 for red). A try with none re-rolls the point.
- Cow part: the counter is 0..5 incremented each run; at 6 (every seventh run) reset to 0 and every EntityCow in the modified
  area becomes an EntityMooshroom at the same position, rotation and health (unless already a mooshroom), with a
  "largeexplode" particle.

#### exploration (AlleleEffectExploration)
- Throttle 80, requires working, not combinable, not dominant.
- Every EntityPlayer in the modified area: `addExperience(2)`. No armour.

### bee_effects: particles
- Base `doFX` (AlleleEffect): the FX point is `housing.getBeeFXCoordinates()`, or if that throws, the housing block centre
  (x + 0.5, y + 0.5, z + 0.5). Draws "particles/swarm_bee" with the genome's primary species icon colour (index 0).
  Every effect uses it unless it overrides `doFX`.
- Overrides: snowing (1 in 3 snow, else swarm); ignition (1 in 2 swarm, else ignition at y + 0.5); potion effects
  (beatific, drunkard, miasmic: 1 in 2 swarm, else potion-coloured particle at y + 0.5).
- Misanthrope, aggressive, heroic, creeper, radioactive, glacial, fertile, mycophilic, exploration, reanimation,
  resurrection, repulsion: base swarm particle only.

### bee_effects: none and festive easter
- `none` (AlleleEffectNone, dominant): no effect; base particle only.
- `festiveEaster` (AlleleEffectNone, dominant): no effect; base particle only. Placeholder in the Java; no behaviour.

### bee_effects: 1.4.7 miasmic (OLD only, not in NEW's effect list)
Class `forustry\apiculture\genetics\AlleleEffectMiasmic` (OLD, 90 lines). Constructor throttle 50, not combinable.
- Overrides `doEffect` (not the throttled base). Every 50th run (isThrottled), a box `getBounding(genome, housing, 1.0F)`.
  Each EntityPlayer in the box: roll `nextInt(1000) < 50` (5%); armour count 4 or more: skipped; 3: 200 ticks; 2: 400;
  1: 600; 0: 800. Potion: the obfuscated 1.4.7 Potion constant `ll.u.H`, which is poison in 1.4.7 (not confirmed in OLD).
- Particles: one call in two "swarm_bee" with the primary colour, else "poison.png" white (16777215), area as size.
- Version tag on the feature: "1.4.7" only if NEW never gained it; NEW has effectMiasmic (Potion), so the feature is shared
  and this class is a 1.4.7-only variant of it. Reported.

## Species (from map_bees.md, do not repeat the table)
aggressive: sinister, fiendish. heroic: heroic. ignition: demonic. creeper: austere. exploration: edenic.
reanimation: spectral. resurrection: phantasmal. snowing: merry. drunkard: tipsy. fertile: agrarian. mycophilic: boggy.
repulsion: hermitic. beatific: imperial. festiveEaster: leporine. No species in map_bees carries misanthrope, glacial,
radioactive or miasmic (open question for the map_bees owner).

### bee_genetics

# bee_genetics: the shared genome model and the bee rules

Source: NEW = forestry_1.7.10-4.2.16.64 only. Read: core/genetics (Chromosome, Genome, Individual,
IndividualLiving, BreedingTracker, SpeciesRoot.getCombinations, mutations/ Mutation and its conditions);
apiculture/genetics (Bee, BeeGenome, BeeHelper, BeeFactory, BeeMutation, BeeMutationFactory, BeekeepingMode,
Jubilance* (4), BeeVariation, ApiaristTracker by outline); api EnumBeeChromosome, IBeeGenome, IClimateHelper.
Not read (other slices or rendering): BeeBranchDefinition, BranchBees, HiveDrop, DefaultBeeIcon*, the
ClimateHelper implementation (no class with that name under forustry/), MutationConditionRequiresResourceOreDict
getChance (lines 30-52), Genome#checkChromosomes, Config values (research boost multiplier, cap, clearInvalidChromosomes).
The 44 species and 58 mutations are in map_bees.md (## Bee species, ## Bee mutations): not repeated here.

Keys: the genome model is generic: trees and butterflies reuse Chromosome, Genome, Individual and
Mutation with their own karyotype (IChromosomeType) and alleles. Only the bee karyotype is written here.

### bee_genetics: Allele values and dominance

Alleles are the values a chromosome holds. Each allele has a dominant flag. The numbers are from
EnumAllele (NEW). Enum constants in declaration order; "dom" = dominant, "rec" = recessive.

- Speed (float, `Speed`): SLOWEST 0.3 dom, SLOWER 0.6 dom, SLOW 0.8 dom, NORMAL 1.0 rec, FAST 1.2 dom,
  FASTER 1.4 rec, FASTEST 1.7 rec.
- Lifespan (int, `Lifespan`): SHORTEST 10 rec, SHORTER 20 dom, SHORT 30 dom, SHORTENED 35 dom, NORMAL 40 rec,
  ELONGATED 45 dom, LONG 50 rec, LONGER 60 rec, LONGEST 70 rec.
- Fertility (int, `Fertility`): LOW 1 dom, NORMAL 2 dom, HIGH 3 rec, MAXIMUM 4 rec.
- Flowering (int, `Flowering`): SLOWEST 5 dom, SLOWER 10 rec, SLOW 15 rec, AVERAGE 20 rec, FAST 25 rec,
  FASTER 30 rec, FASTEST 35 rec, MAXIMUM 99 dom.
- Territory (area, `Territory`, x y z): AVERAGE 9,6,9 rec, LARGE 11,8,11 rec, LARGER 13,12,13 rec,
  LARGEST 15,13,15 rec. No territory allele is dominant.
- Tolerance (`Tolerance`, maps to EnumTolerance by the same ordinal): NONE rec, BOTH_1 dom, BOTH_2..BOTH_5 rec,
  UP_1 dom, UP_2..UP_5 rec, DOWN_1 dom, DOWN_2..DOWN_5 rec. Names read as: BOTH_n tolerates n steps either
  way, UP_n n steps up, DOWN_n n steps down (inferred from the names; the ClimateHelper that uses them was not read).
- Other bee alleles (bool, species, flower provider, effect) are declared per species or per template; their
  dominance is in the species data (map_bees), not here.

The Java allele classes: AlleleFloat, AlleleInteger, AlleleBoolean, AlleleArea, AlleleTolerance,
AlleleFlowers, AlleleSpecies (binomial, authority, branch, climate, humidity, hasEffect, isSecret,
isCounted); AlleleFactory creates them; AlleleRegistry holds them by UID and by chromosome type.

### bee_genetics: Bee chromosome slots

EnumBeeChromosome (api/apiculture), ordinal = slot index in the genome array:

0 SPECIES (IAlleleBeeSpecies) - the karyotype key; template lookup uses this slot's active species
1 SPEED (float) - BeeGenome.getSpeed
2 LIFESPAN (int) - getLifespan; also the bee's starting health
3 FERTILITY (int) - getFertility
4 TEMPERATURE_TOLERANCE (tolerance) - getToleranceTemp
5 NOCTURNAL (bool) - getNocturnal
6 HUMIDITY (deprecated, kept so the slot indices do not move)
7 HUMIDITY_TOLERANCE (tolerance) - getToleranceHumid (BeeGenome 98-100, body not read; by name)
8 TOLERANT_FLYER (bool) - getTolerantFlyer
9 CAVE_DWELLING (bool) - getCaveDwelling
10 FLOWER_PROVIDER (flowers) - getFlowerProvider
11 FLOWERING (int) - getFlowering
12 TERRITORY (area) - getTerritory (x, y, z)
13 EFFECT (bee effect) - getEffect

BeeGenome reads every getter as the active allele of its slot. A slot with a null chromosome throws in
the getter only if it has no template; the NBT loader fills missing slots from the species template.

### bee_genetics: Chromosome and inheritance

A Chromosome holds two alleles: primary and secondary (stored UID0 and UID1).

Active and inactive (Chromosome.getActiveAllele, getInactiveAllele), with P = primary, S = secondary:
- active: if P is dominant, P. Else if S is dominant, S. Else P.
- inactive: if S is not dominant, S. Else if P is not dominant, P. Else S.
So the active allele is the dominant one of the pair (primary wins a tie); the inactive is always the other.
Table: (P dom, S dom) active P inactive S; (P dom, S rec) P / S; (P rec, S dom) S / P; (P rec, S rec) P / S.

Inheritance (Chromosome.inheritChromosome(rand, parent1, parent2)), one slot, in this RNG order:
1. choice1 = parent1 primary if rand.nextBoolean() else parent1 secondary.
2. choice2 = parent2 primary if rand.nextBoolean() else parent2 secondary.
3. the child is (choice1, choice2) if rand.nextBoolean() else (choice2, choice1).
So the child's primary and secondary are random; dominance then decides what shows.

Random pick without inheritance: getRandomAllele = primary if nextBoolean else secondary.

Offspring slots are only made where both parents have a chromosome; otherwise the slot stays null.

### bee_genetics: Genome and NBT layout

Genome: an array of chromosomes, one per slot, of the karyotype length (14 for bees).

NBT (Genome.writeToNBT): compound key "Chromosomes" = list of compounds. Each entry has byte "Slot" (the
slot index, only non-null slots written) plus the chromosome's "UID0" (primary) and "UID1" (secondary)
strings in the same compound.

Reading (Genome.getChromosomes NBT loader, private static): the list is read by "Slot"; slots outside the
array are ignored; with Config.clearInvalidChromosomes an invalid allele is replaced by the template allele
and rewritten; a chromosome with an invalid allele for its slot's class throws. Then the species slot
(karyotype key) active species is looked up; every null slot gets a new Chromosome(template allele) from
speciesRoot.getTemplate(species UID).

Genome.isGeneticEqual: same slot count; for each slot both null or both present with equal primary UIDs and
equal secondary UIDs. Active/inactive order is not compared.

Genome.getActiveAllele(type) = chromosomes[type.ordinal()].getActiveAllele(). getChromosomes() returns a copy.

### bee_genetics: Individual and ageing

Individual: isAnalyzed flag (false at start). analyze() sets it and returns true only the first time.
NBT: read "IsAnalyzed" (boolean). Identity: getIdent/getDisplayName come from the species (other slice).
isPureBred(type) and isGeneticEqual(other) delegate to the genome.

IndividualLiving extends Individual: int health and maxHealth. NBT write: "Health", "MaxH", and
"Genome" (compound with the genome list) and "Mate" (compound) when present. Read the same keys.
A bee is alive while health > 0.

Starting health: the Bee constructor passes genome.getLifespan() to IndividualLiving(int). So a NORMAL
lifespan bee (40) starts at 40.

Ageing (IndividualLiving.age(world, lifespanModifier)):
- if lifespanModifier < 0.001: health = 0 (instant death).
- else ageModifier = 1 / lifespanModifier. While ageModifier > 1: decrease health by 1, ageModifier -= 1.
  Then with probability (remaining ageModifier) (world random nextFloat < ageModifier) decrease by 1 once more.
- decreaseHealth never goes below 0.
So each call removes 1/modifier health on average. Higher modifier = slower ageing (longer life).

Bee.age(world, housingLifespanModifier): finalModifier = housingLifespanModifier times the mode's
bee modifier lifespan (BeekeepingMode lifespan value, see Beekeeping modes), then IndividualLiving.age.
The genome's lifespan gene only sets the starting health; the modifiers set the rate.

### bee_genetics: Breeding tracker

BreedingTracker is a world-saved data (per player and per species root, via getBreedingTracker):
- Sets: discoveredSpecies (strings), discoveredMutations, researchedMutations.
- NBT keys: "SpeciesCount", "MutationsCount", "ResearchedCount" (ints) with lists "SD" (species),
  "MD" (mutations), "RD" (researched); mode name key "BMS". Values are written with writeValuesToNBT
  (count then the list). Mutation strings use MUTATION_FORMAT "%s-%s=%s"; the argument order of
  getMutationString was not read.
- registerMutation(mutation) adds to discoveredMutations; registerSpecies adds to discoveredSpecies;
  researchMutation adds to researched; isResearched/isDiscovered query them. registerBirth(individual) counts births.
- Player-owned mode name stored as "BMS".

ApiaristTracker (bees, outline only): adds counts queensTotal, dronesTotal, princessesTotal with
registerQueen, registerDrone, registerPrincess (and registerPickup that routes by type). Its read/write
overrides use the same tracker keys plus these counts (key names not read).

### bee_genetics: Mutation roll

Mutation (core, species pair to result): fields chance (int, percent), species0, species1, template (the
result genome's allele array), a list of conditions, special condition strings, isSecret.

Roll (Mutation.getChance, then the breeding roll in Bee.mutateSpecies):
1. processed = chance (a percent, 0 to 100 scale).
2. for each condition in order: processed *= condition.getChance(world, x, y, z, allele0, allele1, genome0,
   genome1); if processed == 0 return 0 at once.
3. A mutation fires when chance > nextFloat * 100 (the roll is only drawn when chance > 0).

SpeciesRoot.getCombinations(p0, p1, shuffle): the mutations whose species pair matches p0/p1 in either order,
shuffled when asked. Bee.mutateSpecies walks them in that order and the first success wins.

Bee mutation chance (BeeMutation.getChance(housing, a0, a1, g0, g1)):
1. processed = Mutation.getChance (base chance times the condition gates above). If <= 0 return 0.
2. processed *= housing.getMutationModifier(g0, g1, processed).
3. return processed * mode.getMutationModifier(g0, g1, processed) (mode values: EASY 2.0, NORMAL 1.0, HARD 0.75,
   HARDCORE 0.5, INSANE 0.2).
The research boost (Mutation path in mutateSpecies): if the tracker has researched the mutation,
boost = chance * (Config.researchMutationBoostMultiplier - 1), capped at Config.maxResearchMutationBoostPercent,
and chance += boost. Config values not read: the port needs them from the config file in the Forustry source.

EnumMutateChance.rateChance(percent) is only the display colour: >= 20 HIGHEST, >= 15 HIGHER, >= 12 HIGH,
>= 10 NORMAL, >= 5 LOW, else LOWEST.

### bee_genetics: Mutation conditions

All conditions return 1.0 or 0.0 (gates), except as noted; they multiply the chance.
- Temperature (min, max): biome temperature (EnumTemperature.getFromBiome of the world biome at x, z) ordinal
  between min and max inclusive -> 1 else 0.
- Humidity (min, max): EnumHumidity.getFromValue(biome rainfall) ordinal between min and max -> 1 else 0.
- Biome (types): BiomeDictionary.isBiomeOfType for any listed type -> 1 else 0.
- Daytime (flag): world.isDaytime() == flag -> 1 else 0.
- Time limited (start, end, DayMonth): today equals the start or the end day and month -> 1; else between start
  and end -> 1; else 0.
- Requires resource (block, meta): walking down from y-1 at x, z, skip tiles that are IBeeHousing; the first
  other block must equal block+meta (ItemStackUtil.equals) -> 1 else 0.
- Requires resource ore dictionary (name): match by ore dictionary; body not read.
Mutation builder helpers (restrictTemperature, restrictHumidity, restrictBiomeType, requireDay, requireNight,
restrictDateRange, requireResource, addMutationCondition) map one-to-one to these conditions.

### bee_genetics: Bee mating and offspring

Bee holds genome (IBeeGenome), mate (IBeeGenome, the drone's genome, null until mated), isNatural (true),
generation (0). Bee.mate(individual): mate = that individual's genome (only for bees).

createOffspring(housing, generation), in this order (RNG order matters):
1. parent1 = queen's chromosomes; parent2 = mate's chromosomes.
2. mutated1 = mutateSpecies(housing, queen genome, mate genome). If not null, parent1 = mutated1.
3. mutated2 = mutateSpecies(housing, mate genome, queen genome). If not null, parent2 = mutated2.
4. for each slot i where both parents have a chromosome: chromosomes[i] = Chromosome.inheritChromosome(rand, p1[i], p2[i]).
5. return Bee(BeeGenome(chromosomes), isNatural = mode.isNaturalOffspring(queen) = queen.isNatural(), generation).

Bee.spawnDrones(housing): none if no mate. count = mode.getFinalFertility(queen) (see Drones); count <= 0 -> 1.
Each drone is createOffspring(housing, 0), and is forced natural (setIsNatural(true)). Returns the list or null when empty.

Bee.spawnPrincess(housing): none if no mate; none if mode.isFatigued(queen, housing); else
createOffspring(housing, queen generation + 1).

Bee.canSpawn() = mate != null.

Item stacks (BeeHelper.getMemberStack(individual, type)): type QUEEN, PRINCESS, DRONE, LARVAE map to the four
item ids (ItemBeeGE). For a queen with no mate, mate is set to the queen itself first. The stack's NBT is the
bee's writeToNBT compound. BeeHelper.getType(stack) reads the item back (NONE for other items).
isMated(stack) and isDrone(stack) read the same NBT. BeeHelper.getBee(world, genome[, mate]) makes a new bee.

Bee NBT (Bee.writeToNBT): IndividualLiving keys (Health, MaxH, Genome, Mate) plus "NA" = false only when not
natural, and "GEN" = generation only when > 0. Bee.readFromNBT: with no compound, the genome is the FOREST
template; otherwise reads NA, GEN, Genome (BeeGenome.fromNBT) and Mate; without Genome the FOREST template.

### bee_genetics: Species mutation in breeding

Bee.mutateSpecies(housing, genomeOne, genomeTwo), called for each parent (so once per child):
1. A coin flip (world random nextBoolean) picks the species pair:
   true: allele0 = genomeOne species primary, allele1 = genomeTwo species secondary, genome0 = one, genome1 = two.
   false: allele0 = genomeTwo species primary, allele1 = genomeOne species secondary, genome0 = two, genome1 = one.
2. The owner's tracker (housing owner profile) gives the candidates: getCombinations(allele0, allele1, shuffle = true).
3. For each candidate (a BeeMutation): chance = beeMutation.getChance(housing, allele0, allele1, genome0, genome1).
   If chance > 0: apply the research boost if researched; then if chance > nextFloat * 100:
   tracker.registerMutation(mutation) and return templateAsChromosomes(mutation.getTemplate()) (the
   whole genome of the result species replaces the parent).
4. No success: return null (parent unchanged).
A candidate with chance <= 0 draws no random number.

### bee_genetics: Drones, princesses and fertility

Fertility of the queen: genome.getFertility() (the active Fertility value, 1 to 4).
BeekeepingMode.getFinalFertility(queen): toCreate = fertility; if the mode reduces fertility (HARDCORE, INSANE),
toCreate = new Random().nextInt(toCreate) (0 to fertility-1, a fresh random, not the world's).
Then the drone count is at least 1 (see spawnDrones).

BeekeepingMode.isFatigued(queen, housing): false if the mode cannot fatigue (EASY); false if the queen is
natural; else true when queen.generation > 96 + rand.nextInt(6) + rand.nextInt(6) AND
rand.nextFloat() < 0.02 * housing.getGeneticDecay(queen genome, 1.0). Two int draws come before the float.

mayMultiplyPrincess(queen) = true for every mode.

### bee_genetics: Beekeeping modes

BeekeepingMode (name, mutation modifier, lifespan modifier, production (speed) modifier, reducesFertility, canFatigue):
- EASY: 2.0, 1.0, 1.0, no reduce, no fatigue.
- NORMAL: 1.0, 1.0, 1.0, no reduce, fatigue.
- HARD: 0.75, 1.5, 1.0, no reduce, fatigue.
- HARDCORE: 0.5, 5.0, 0.8, reduce, fatigue.
- INSANE: 0.2, 10.0, 0.6, reduce, fatigue.
Each mode's bee modifier (BeekeepingModeBeeModifier, a DefaultBeeModifier) returns these constants for
mutation, lifespan and production, ignoring the housing's value (the housing multiplies around them).

Overworked (isOverworked(queen, housing)): p = housing production modifier (genome, 1.0). True when p > 16 and
nextFloat * 100 < 0.01 * (p*p - 100). Called at the start of produceStacks: a true result sets the bee to not natural.

Ignoble decay (isDegenerating(queen, offspring, housing)): m = housing mutation modifier (queen genome, queen mate,
1.0). True when m > 10 and nextFloat * 100 < 0.4 * (m*m - 100). The offspring argument is unused. The call site
is the apiary logic (not in this slice).

isNaturalOffspring(queen) = queen.isNatural().

### bee_genetics: Produce per cycle

Bee.produceStacks(housing), in order:
1. housing null or mode null: log a warning and return null.
2. primary = genome.getPrimary(), secondary = genome.getSecondary().
3. if mode.isOverworked(this, housing): setIsNatural(false).
4. housingMod = housing.createBeeHousingModifier's production modifier (genome, 1.0); modeMod = mode bee modifier production (genome, 1.0).
5. speed = genome.getSpeed() * housingMod * modeMod.
6. primary products: for each (item, p): drop when nextFloat < p * speed.
7. secondary products: for each (item, p): drop when nextFloat < Math.round(p / 2.0) * speed. Math.round
   rounds half up, so p < 1.0 never drops (round(p/2) = 0); p = 1.0 gives 1; the drop chance is then 1 * speed.
8. specialties only if primary.isJubilant(genome, housing) AND secondary.isJubilant(genome, housing): each
   specialty (item, q): drop when nextFloat < q * speed.
9. return genome.getFlowerProvider().affectProducts(world, bee, x, y, z, products) (flower provider not read).

getProduceList: primary product items, then secondary items not already in the list (ItemStack equal). getSpecialtyList:
primary specialty items only.

Speed with the cycle is one multiply; there is no other gain or loss.

### bee_genetics: Climate, tolerance and work checks

Bee.getCanWork(housing) returns the set of error states (empty = can work). With W = world, B = biome:
- IS_RAINING: W raining and B can rain or snow and not canFlyInRain (= genome tolerant flyer OR housing sealed).
- Daytime (W is day): NOT_NIGHT if not canWorkDuringDay (= species not nocturnal OR genome NOCTURNAL).
- Night: NOT_DAY if not canWorkAtNight (= species nocturnal OR genome NOCTURNAL OR housing self-lighted).
- Light (housing block light value): above 11: NOT_GLOOMY if not canWorkDuringDay; at or below 11: NOT_BRIGHT if
  not canWorkAtNight.
- NO_SKY: the dimension has sky, the housing cannot see the sky, and not canWorkUnderground (= genome CAVE_DWELLING
  OR housing sunlight simulated). (Tested as: not hasNoSky and not canBlockSeeTheSky and not underground-ok.)
- Temperature: isWithinLimits(actual temperature, primary species temperature, genome TEMPERATURE_TOLERANCE).
  Outside: TOO_COLD if species temperature ordinal > actual ordinal, else TOO_HOT.
- Humidity: isWithinLimits(actual humidity, primary species humidity, genome HUMIDITY_TOLERANCE). Outside:
  TOO_ARID if species humidity ordinal > actual, else TOO_HUMID.
isWithinLimits is IClimateHelper (AlleleManager.climateHelper); the implementation was not found. Its band is
the tolerance per the EnumTolerance names (see Allele values); confirm before relying on it.

isSuitableClimate(temperature, humidity) (tooltip biome list): isWithinLimits(temp, humid, species temp,
tolerance temp, species humidity, tolerance humidity). isSuitableBiome(biome) = null false; else the biome's
temperature (EnumTemperature.getFromBiome) and humidity (getFromValue of its rainfall) through isSuitableClimate.

Work checks run as a set: any error state stops the housing's cycle and is shown to the player.

### bee_genetics: Jubilance

Species jubilance is a provider (IJubilanceProvider) chosen per species; the factory makes it.
- Default (JubilanceDefault): housing temperature == species temperature AND housing humidity == species humidity.
- Hermit (JubilanceProviderHermit, extends default's type): jubilant when no EntityLiving is in the genome's
  territory range (AlleleEffect.getEntitiesInRange(genome, housing, EntityLiving)). The range helper is not read.
- Requires resource (JubilanceRequiresResource(block, meta)): walking down from housing y-1, skipping tiles that
  are IBeeHousing, the first other block must equal block+meta (ItemStackUtil.equals).
Specialty products need both primary and secondary to be jubilant (see Produce per cycle, step 8).

### bee_genetics: Bee variation

BeeVariation (abstract, wraps an IBeeDefinition): copies the template, runs initializeTemplate, then builds the
genome from it (templateAsGenome). getIndividual() = new Bee(genome). getMemberStack(type) = the BeeHelper stack.
RainResist (a variation) sets TOLERANT_FLYER = true in the template (AlleleHelper.set, bool). So the rain-resistant
variant is a bee whose genome has the tolerant flyer gene; its other genes are the base species template.

### bee_genetics: Species data (refer to map_bees)

Species come from BeeDefinition (map_bees ## Bee species; 44 rows). Factory: BeeFactory.createSpecies(uid,
dominant, authority, unlocalizedName, unlocalizedDescription, branch, binomial, primaryColor, secondaryColor)
creates an AlleleBeeSpecies with the dominance flag and registers it in the SPECIES chromosome type.
BeeHelper.registerTemplate(identifier, template) stores a species template (the default genome per species).
BeeHelper.registerMutation(mutation) adds to the mutation list. Branch definitions (BeeBranchDefinition) were not read.

### bee_genetics: Mutation table (refer to map_bees)

The 58 mutations (map_bees ## Bee mutations) are BeeMutation objects: parent species pair, chance (percent),
conditions as above, and a result template. Registration is via BeeMutationFactory.createMutation(parent0,
parent1, result template, chance) and BeeHelper.registerMutation. The template gives the child's whole genome.

### bee_housing

# bee_housing: Forustry beekeeping housing, candles, swarm and naturalist chest

Source (NEW = assets/decompiled/forestry_1.7.10-4.2.16.64, 1.7.10 Forustry 4.2.16.64):
apiculture/BeekeepingLogic.java (39-437), apiculture/tiles/{TileBeeHousingBase, TileApiary, TileBeehouse, TileApiaristChest,
TileCandle, TileSwarm}.java, apiculture/inventory/InventoryApiary.java, apiculture/InventoryBeeHousing.java,
apiculture/{BeeHousingModifier, BeehouseBeeModifier, ApiaryBeeModifier, BeeHousingListener, ApiaryBeeListener, HasFlowersCache}.java,
apiculture/gui/{ContainerBeeHousing, ContainerBeeHelper, GuiBeeHousing}.java, apiculture/blocks/{BlockCandle, BlockStump, BlockApicultureType,
BlockRegistryApiculture}.java, apiculture/items/ItemHiveFrame.java (HiveFrameBeeModifier only), apiculture/flowers/FlowerRegistry.java
(getAcceptedFlowerCoordinates, isAcceptedFlower, getArea), core/tiles/TileNaturalistChest.java, core/gui/{ContainerNaturalistInventory,
GuiNaturalistInventory}.java.
Not in this slice: Bee, BeeGenome, BeeHelper and the breeding, produce and effect rules (bee_genetics); BlockBeehives (where the swarm
block is placed and dropped); ItemHiveFrame's frame item registration; EntityMinecartApiary and EntityMinecartBeehouse; BlockAlveary;
EnumTankLevel and its colour thresholds; InventoryUtil.tryAddStack; the access handler (IAccessHandler).

Registration (BlockRegistryApiculture 10-14): `apiculture` block (BlockApiculture, meta from BlockApicultureType: APIARY 0,
APIARIST_CHEST_LEGACY 1, BEEHOUSE 2), `apicultureChest` (BlockBase(true), the apiarist's chest), `beehives`, `candle`, `stump`.

Machines: TileBeeHousingBase is the shared base of TileApiary and TileBeehouse; its constructor sets
`beeLogic = BeeManager.beeRoot.createBeekeepingLogic(this)`. TileApiaristChest extends TileNaturalistChest.

### bee_housing: beekeeping logic
One BeekeepingLogic per housing. State: beeProgress, beeProgressMax, queenWorkCycleThrottle, effectData[2], spawn (a stack of
pending offspring), hasFlowersCache, queenCanWorkCache, pollenHandler, active, queen (IBee), queenStack. Its beeModifier is the
housing's combined modifier (BeeHousingModifier over getBeeModifiers) and its beeListener is BeeHousingListener; both are set in the
constructor (56-60, not opened: inferred from their use in lines 198, 213, 297).

Tick. TileBeeHousingBase.updateServerSide (100-104): `if canWork() { doWork() }`, every server tick. updateClientSide (76-83): if
`active` and every 4 ticks, doBeeFX (queen.doFX); every 50 ticks inside that, doPollenFX.

canWork() (129-175), in this order:
1. errorLogic.clearErrors().
2. hasSpace = addPendingProducts(inv, spawn) (222-236): pops pending offspring into product slots with all=true, stops at the first
   that does not fit. `!hasSpace` sets NO_SPACE_INVENTORY.
3. queenStack = inventory slot 0; type = beeRoot.getType.
4. PRINCESS (137-142): NO_DRONE unless slot 1 is a drone; setActive(false); return !hasErrors. Returns here: no queen, no flower check,
   beeProgress is NOT reset (breeding progress survives a missing drone).
5. QUEEN (144-150): if !isQueenAlive (NBT "Health" <= 0), killQueen(...) (see below) and queenStack = null.
   Any other type: queenStack = null.
6. If the stack differs from this.queenStack (ItemStack equality): queen = beeRoot.getMember(queenStack) (null when empty); store it.
7. NO_QUEEN if queen == null (160): setActive(false), beeProgress = 0, return false.
8. For each error state from queenCanWorkCache.queenCanWork(queen, housing) set the condition. That cache calls queen.getCanWork(housing)
   once every 10 calls (QueenCanWorkCache 418-436), the rest reuse the last set.
9. hasFlowers = hasFlowersCache.hasFlowers(queen, housing); NO_FLOWER if false (171).
10. canWork = !hasErrors; setActive(canWork); return canWork.
Only pending offspring (the spawn queue) set NO_SPACE_INVENTORY; a full product output sets no error and never stops the queen cycle
(products are dropped, see doProduction). A non-empty spawn queue stops the work: canWork returns false, so no breeding and no cycle.
killQueen still runs in step 5 when the queen is dead, before the error check, so its offspring can join spawn while the hive is blocked.
Error states are only shown through the error logic.

doWork() (178-187): PRINCESS -> tickBreed(); otherwise queenWorkTick(queen).

tickBreed() (252-286), the breeding time is 100 ticks (5 s):
- beeProgressMax = 100. Drone slot must be DRONE and princess slot PRINCESS (true whenever canWork passed).
- While beeProgress < 100: beeProgress++ once per tick.
- At >= 100: princess.mate(drone); queenStack = new beeQueenGE item carrying the princess NBT; setQueen(queenStack); breeding
  tracker registerQueen(princess); drone count -1 (setDrone(null) at 0); queen = princess; beeProgress = princess.getHealth();
  beeProgressMax = princess.getMaxHealth(). The princess becomes the queen at once.
- Else branch (284): beeProgress = 0. Unreachable once canWork passed.

queenWorkTick(queen) (189-208), each tick while canWork passed and a queen is present:
- effectData = queen.doEffect(effectData, housing) (every tick).
- queenWorkCycleThrottle++. When it reaches 550 (the queen cycle):
  1. throttle = 0.
  2. doProduction(queen, housing, listener) (210-220): products = queen.produceStacks(housing); if not null,
     listener.wearOutEquipment(1) and each product goes to addProduct(stack, all=false). The return value is ignored, so what does
     not fit is dropped. Checked: InventoryBeeHousing.addProduct (58-60) = InventoryUtil.tryAddStack(this, product, 2, 7, all, true);
     tryAddStack (376-384) returns added>0 for all=false and places what fits; InventoryUtil.addStack (390-436) never reduces
     stack.field_77994_a, it only fills inventory slots (existing stacks to max, then one empty slot). Nothing returns the remainder.
     So a product with no room is lost, with no queue and no error. Quirk to keep: products are not queued; only offspring are.
  3. queen.plantFlowerRandom(housing).
  4. pollenHandler.doPollination(queen, housing, listener) (400-415), once per cycle.
  5. queen.age(world, beeModifier.getLifespanModifier(genome, mate, 1.0)).
  6. queen NBT written back onto the queen item (func_77982_d).
- Every tick: beeProgress = queen.getHealth(); beeProgressMax = queen.getMaxHealth(). The housing's progress meter therefore shows
  queen health, not work time, while a queen works.
One product cycle = 550 ticks (27.5 s).

killQueen(queen, housing, listener) (288-311), called only when the queen is dead (Health <= 0):
- queen.canSpawn(): spawned = spawnOffspring(queen, housing); listener.onQueenDeath(); the queen stack count is set to 0 and the
  slot is set to null. The offspring are returned to spawn.
- Else (unmated): a beePrincessGE item with the queen NBT is returned to spawn (a devolved princess), slot cleared.

spawnOffspring(queen, housing) (313-349): secondPrincess = rng.nextInt(10000) < PluginApiculture.getSecondPrincessChance() * 100.0
(the chance, a config value not read); count = 2 when true, else 1. Each count calls queen.spawnPrincess(housing) (non-null ones are
registered with the breeding tracker and pushed); then each queen.spawnDrones(housing) entry is registered and pushed. The stack is
popped (last pushed first) into product slots with addProduct(all=true); what does not fit is returned for spawn.

HasFlowersCache.hasFlowers(queen, housing) (HasFlowersCache 24-56, called every tick from canWork):
- flowerType = queen genome's flower provider type.
- If a cached flower coordinate exists: while `worldTime % 128 != flowerCheckTime` it returns true with no check (flowerCheckTime is
  random 0..127, set when the cache is made). On the check tick: area = genome territory * beeModifier.getTerritoryModifier(genome,
  1.0) * 3 per axis; the box is the area centred on the housing (min = housing - 0.5*area, max = housing + 0.5*area). Valid if the
  cached coordinate is in the box and FlowerRegistry.isAcceptedFlower still holds; else the cache is cleared and the cooldown set to 0.
- No cached coordinate: if cooldown <= 0, search FlowerRegistry.getAcceptedFlowerCoordinates(housing, queen, flowerType) now and set
  cooldown = 550; otherwise cooldown-- (so at most one search per 551 ticks while no flower is found).
- Returns cached != null.
Search (FlowerRegistry 123-152): area = getArea (territory * housing modifier * 3, same formula); the box starts at housing minus
area/2 (integer) and is walked in order; at each block the flower rules (acceptable rules of the flower type) are asked first, then
isAcceptedFlower: a flower pot's item and meta, or the block and meta in the type's accepted blocks and flowers; AgriCraft crops
special-cased (wheat, nether). The first hit is returned.

PollenHandler.doPollination (400-415), once per queen cycle: if no pollen is held, attemptedPollinations = 0 and pollen =
queen.retrievePollen(housing); if pollen was got and the listener's onPollenRetrieved returns true (none of the two housings
override it, so false), the pollen is dropped. If pollen is held: attemptedPollinations++, and when queen.pollinateRandom succeeds or
attemptedPollinations >= 20, the pollen is cleared. Pollen therefore carries over across cycles and is tried for at most 20 cycles.

Save (BeekeepingLogic 63-101; TileBeeHousingBase 38-47 calls it): "BreedingTime" = beeProgress, "Throttle", "queen" = queen item NBT
(only when present), "Active", the flower cache (key "hasFlowerCache"), "Offspring" = list of the pending spawn stacks. Read back in
the same order (queen member rebuilt from the item; setActive). beeProgressMax is not saved. The spawn queue is used only at
lines 48 (declared), 74 (read), 90-98 (written), 133 (addPendingProducts in canWork) and 148 (killQueen results added); writeData and
readData (103-119) do not send it, so it is saved to NBT only and not synced. Client: writeGuiData writes
getBeeProgressPercent as a VarInt; readGuiData stores it as breedingProgressPercent (the gauge). setActive syncs to the client on change.

### bee_housing: bee house
TileBeehouse (14-50), block BlockApicultureType.BEEHOUSE, meta 2. Inventory: InventoryBeeHousing(12). Modifiers (TileBeehouse 31-33):
only BeehouseBeeModifier. Listener: DefaultBeeListener (no wear, no frames).
BeehouseBeeModifier (6-36): territory x1.0, production x0.25, mutation x0.0, lifespan x3.0, flowering x3.0, genetic decay x0.0.
Container: ContainerBeeHousing(player, tile, hasFrames=false); GuiBeeHousing with Icon.BEE_HOUSE (TileBeehouse 41-44).
Slots (ContainerBeeHelper.addSlots, hasFrames false): queen slot 0 at (29, 39), drone slot 1 at (29, 65); products slots 2-8 at
(116, 52), (137, 39), (137, 65), (116, 78), (95, 65), (95, 39), (116, 26). Slots 9-11 exist in the inventory but have no slot widget
and no frames. Player inventory at (8, 108) (ContainerBeeHousing 12-15).
Energy: none. Fluids: none.
Work: as the logic above with the bee house's modifier. With no frames there is no wear.

### bee_housing: apiary
TileApiary (26-82), block BlockApicultureType.APIARY, meta 0. Inventory: InventoryApiary (12 slots, 0 queen, 1 drone, 2-8 products,
9-11 hive frames). Modifiers (TileApiary 46-55): ApiaryBeeModifier (production x0.1) plus, for each frame in slots 9-11, that frame's
bee modifier. ItemHiveFrame's HiveFrameBeeModifier (ItemHiveFrame 34-50): production x2.0 while currentModifier < 10, else x1.0;
genetic decay = the frame's constructor value (its numbers are in the item's registration, not read). Listener: ApiaryBeeListener:
wearOutEquipment(amount) -> apiaryInventory.wearOutFrames(apiary, amount); onQueenDeath and onPollenRetrieved stay default.
wearOutFrames (InventoryApiary 53-70): wear = Math.round(amount * beekeepingMode.getWearModifier()); for each frame slot 9-11 holding
an IHiveFrame, usedFrame = frame.frameUsed(housing, stack, queen, wear) (ItemHiveFrame 24-27: damage += wear; the stack becomes null
when damage >= max damage), written back into the slot. doProduction calls wearOutEquipment(1), so a cycle that yields products
wears each installed frame by round(1 * wearModifier); a wear modifier under 0.5 rounds to 0 (BeekeepingMode not read).
Slots (ContainerBeeHelper with hasFrames=true): same as the bee house plus frames: slot 9 at (66, 23), slot 10 at (66, 52),
slot 11 at (66, 81). Container: ContainerBeeHousing(player, tile, true); GuiBeeHousing with Icon.APIARY (TileApiary 73-81).
Sided access (InventoryApiary and InventoryBeeHousing):
- Insert (canSlotAccept): slot 0 takes QUEEN or PRINCESS items; slot 1 takes DRONE items; slots 2-8 take nothing from a side (only
  addProduct); frame slots 9-11 take an IHiveFrame only when the slot is empty.
- Extract (func_102008_b, canExtractItem): only product slots 2-8 (SlotUtil.isSlotInRange(slot, 2, 7) and the base check).
- InventoryApiary.func_94041_b (isItemValidForSlot): frame slots always false.
Energy: none.

### bee_housing: GUI of the apiary and bee house
GuiBeeHousing (apiculture/gui/GuiBeeHousing.java 14-28): the one gauge is the breeding or queen-health meter.
- Position: x = guiLeft + 20, y = guiTop + 37 (the origin of the 46-px well); width 4.
- Value: height h = inventory.getHealthScaled(46) = breedingProgressPercent * 46 / 100 (integer).
- Colour: rated = EnumTankLevel.rateTankLevel(getHealthScaled(100)) (the percent); the texture column is 176 + rated.getLevelScaled(16).
- Draw: drawTexturedModalRect(x, y + 46 - h, u = 176 + level, v = 46 - h, 4, h). It fills from the bottom of the well upward.
- Meaning: progress (breeding percent while a princess is being bred; queen health percent while a queen works). Not a store.
- The percent arrives through ContainerBeeHousing.func_75142_b (18-26): it sends the logic's getBeeProgressPercent when it changes.
- Icon textures (GuiBeeHousing.Icon APIARY, BEE_HOUSE) and the GUI size are not read (path strings are empty in the outline).
Other drawing: none. Container slots are listed above.

### bee_housing: apiarist's chest
TileApiaristChest (12-51) extends TileNaturalistChest (the same screen; see naturalist chest). Block: BlockBase(true) registered as
`apicultureChest` (BlockRegistryApiculture 11). Legacy: BlockApicultureType.APIARIST_CHEST_LEGACY (meta 1, tile TileApiaristChest).
updateServerSide (20-31): on the first server tick with a world, if the block at its position is the old apiculture block
(PluginApiculture.blocks.apiculture), migrateFromLegacyBlock() (33-50, not read); checkedForLegacyBlock is then set. It then runs the
naturalist chest tick.
The chest's speciesRoot is the bee root (its constructor is not opened: the chest is the bee-root instance of TileNaturalistChest).

### bee_housing: candle
TileCandle (8-67): fields colour (int, RGB packed) and lit (boolean). NBT: "colour" (int), "lit" (boolean) (26-36). Client packet
onPacketUpdate(colour, isLit) (21-24) sets both. setLit, getColour, setColour, isLit are plain accessors.
addColour(c2) (54-58): mixes two colours: red = (c2.r + my.r) / 2, green = (c2.r + my.r) / 2 (the Java averages red into green: a
quirk to keep), blue = (c2.b + my.b) / 2. fromIntColour (60-62) splits (value >> 16, >> 8, value) ; toIntColour (64-66, not read)
packs.
BlockCandle (38-291), a BlockTorch: hasTileEntity true, createTileEntity -> TileCandle. Light value 14 when lit, 0 when unlit
(99-102). Random tick (251-256): the torch particle tick only when lit.
Right click (126-175), in order:
1. No TileCandle at the position: return false.
2. toggleLitState = true. If unlit and the held item is not in lightingItems (flint_and_steel, flint, torch, 151033_d, 151145_ak,
   150478_aa) or nothing is held, toggleLitState = false.
3. If holding a candle item: if the held candle is unplaced-unlit (isLit(held) false), setColour(held's NBT colour or white 16777215);
   if the held candle is lit, toggleLitState = true instead; flag = true either way.
4. Else (any other item): tryDye(held, isLit, tile) (177-198): the ore-dictionary dye names dyeWhite..dyeBlack (colours map 39-56,
   RGB values as in the Java) are matched; when lit, setColour(rgb), when unlit addColour(rgb). A dye hit sets toggleLitState = false.
5. If toggleLitState: setLit(!isLit). Any change marks the block for update.
Break (getCandleDrop 223-240): ItemStack(candle, 1, meta = lit ? 1 : 0); NBT "colour" only when colour != 16777215. Stored in a
thread-local for the drop (func_149681_a 200-205).
Place (func_149689_a 242-248): colour from the item NBT (default 16777215), lit from the item meta (isLit 270-272, not read).
Persistence: TileCandle NBT as above; placed candles and dropped candles keep colour and light.
Dyed unlit candle: addColour averages (see quirk above).
### bee_housing: candle stump
Candle stump (BlockStump 23-60): a BlockTorch. Right click (39-51): with flint_and_steel, flint or torch in hand, replace the block
with the candle (meta | 8) and set a TileCandle of colour 0 (black, not white). Otherwise false. Random tick empty (58-59). Map colour
returned by func_149741_i is 15597568 (0xEE0000) (54-56). Icons register (31-33, textures not read).

### bee_housing: swarm
TileSwarm (10-52): InventoryAdapter(2, "Contained") holds up to two bee items. setContained(ItemStack[]) (25-31) adds each bee with
InventoryUtil.addStack(..., true). containsBees() (33-41): any slot non-null. NBT: the contained inventory (writeToNBT / readFromNBT
on the adapter, 43-51). No server logic. Client tick (18-23): every 20 world ticks until updatedLight, the block light is refreshed
(checkLight for EnumSkyBlock.Block). The swarm block itself (BlockBeehives meta 8) is outside this slice: where a swarm is placed,
and how its bees are dropped, is not read.

### bee_housing: naturalist chest
TileNaturalistChest (core/tiles 14-111), the paged screen shared with the apiarist's chest and the tree and butterfly chests. Fields:
speciesRoot (ISpeciesRoot), lidAngle, prevLidAngle, numPlayersUsing. Players counted by the container (increase when a player
starts it, decrease when it closes; 27-39).
Lid (update(), 51-70; called every tick on both sides): prevLidAngle = lidAngle; when players > 0 and lid == 0 play "random.chestopen";
the lid moves by 0.1 per tick up while players > 0 (to 1.0), down otherwise (to 0.0), clamped to [0, 1]; when it falls below 0.5 from
>= 0.5, play "random.chestclosed". No gauges.
Pages: flipPage(player, page) (85-87) opens the GUI with GuiHandler.openGui(player, this, page). getGui(player, page) (102-105):
ContainerNaturalistInventory(player inventory, this, page) and GuiNaturalistInventory(speciesRoot, player, container, this, page,
pageMax = 5). getContainer (108-110) gives the container alone.
Container (ContainerNaturalistInventory 13-48): player inventory at (18, 120). addInventory: 5 pages x 25 slots. Slot index for page
p, outer x (0..4), inner y (0..4) is y + p*25 + x*5. Only the selected page's slots are placed: at pixel (100 + y*18, 21 + x*18); other
pages are placed at (-10000, -10000) (hidden). Selection requests call tile.flipPage with the packet index.
Screen (GuiNaturalistInventory 24-214): texture "textures/gui/apiaristinventory.png", size 196 x 202.
- Header text: "gui.page" + " " + (pageCurrent + 1) + "/" + pageMax at (guiLeft + 95 + centred offset in 98, guiTop + 10), in the
  "gui.title" colour (47-71).
- Hover: the individual under the mouse (getIndividualAtPosition 93-104: a slot with an item that is a member of speciesRoot) shows
  its primary species at x = 10 and, when not pure-bred in SPECIES, its secondary species below it (displaySpeciesInformation with the
  icon from iconStacks, built in the constructor 39-41 from speciesRoot.getIndividualTemplates()). With nothing hovered:
  displayBreedingStatistics(10) (106-123, not read in full).
- Buttons (func_73866_w_ 74-78): id 1 "LEFT_BUTTON_SMALL" at (guiLeft + 99, guiTop + 7); id 2 "RIGHT_BUTTON_SMALL" at
  (guiLeft + 180, guiTop + 7). Clicks (84-91): 1 flips to page - 1 when page > 0; 2 flips to page + 1 when page < pageMax - 1.
- The breeding tracker used by the screen: speciesRoot.getBreedingTracker(world, owner) (constructor 43).
No gauges. No energy, fluids or sides (the chest is a plain inventory with a lid).

## Hazards and open questions
- Products that do not fit are lost (doProduction 210-220 ignores addProduct's return; tryAddStack 376-384, addStack 390-436). Confirmed
  from the lines; keep it, the port is the original.
- TileCandle.addColour averages red into green (TileCandle 57). Keep it (the port is the original).
- The bee house's progress meter and queen health share one gauge; the apiary and bee house GUIs are the same screen with two icons.
- The Apiary and bee house GUI icon textures are not read; the GUI size is not read.
- BeekeepingLogic ctor (56-60) and writeData/readData (104-119), TileBeeHousingBase.doPollenFX (85-97), BlockCandle getTextureFromPassAndLit
  (105-120), getDrops (207-217), getPickBlock, TileCandle.toIntColour, EnumTankLevel thresholds, the migrateFromLegacyBlock body,
  naturalist breedingStatistics body: not opened.
- The naturalist chest tile's slot inventory: TileNaturalistChest shows no inventory field; its IInventory comes from IPagedInventory
  or its TileBase (not opened). The 125 slots (5 x 25) are from addInventory.
- Frame items (ItemHiveFrame registrations, frame maxDamage, geneticDecay values) are not in this slice's Java list: the apiary depends on
  them (owner to be named, see the report).
- Other mods' compat: none in these classes.

### bee_items

# Forustry slice: bee_items

Sources: NEW = forestry_1.7.10-4.2.16.64 (wins). Read this pass: ItemBeeGE, ItemRegistryApiculture, ItemHiveFrame, ItemArmorApiarist, ArmorApiaristHelper, ItemScoop, ItemHoneycomb, EnumHoneyComb, EnumHoneyDrop, EnumPollenCluster, EnumPropolis (outline colours), ItemBeealyzer, ItemInventoryAlyzer (analysis), ItemInventoryBeealyzer, GuiBeealyzer (whole), GuiAlyzer (only grep), ItemHabitatLocator, HabitatLocatorLogic, GuiHabitatLocator, ItemImprinter, GuiImprinter (outline + show), BlockBeehives, MaterialBeehive, TileSwarm, HiveDecorator, Hive, HiveDescription, HiveGen, HiveGenGround, HiveGenTree, HiveDescriptionSwarmer (method), ComponentVillageBeeHouse, VillageHandlerApiculture, ItemMinecartBeehouse, EntityMinecartBeehouse, EntityMinecartApiary, EntityBee (outline), ItemForustry (base). Not read: HiveDrop and IHiveDrop (genetics, drop numbers come from the map), ItemImprinter's inventory logic (ItemInventoryImprinter), GuiAlyzer pages 4 and 6 and overview, EntityMinecartBeeHousingBase, ItemBeealyzer's inventory slots beyond ItemInventoryAlyzer, ItemRegistry/ItemGE in core.

## Systems

### bee_items: bee gene items (queen, drone, princess, larvae)
`ItemBeeGE` (27-151), registered in `ItemRegistryApiculture` 12-15 as `beeQueenGE`, `beeDroneGE`, `beePrincessGE`, `beeLarvaeGE`. Ids: bee_queen_ge, bee_drone_ge, bee_princess_ge, bee_larvae_ge. One class, `EnumBeeType` selects the type.
- Stack size: queen, princess and larvae `setMaxStackSize(1)` (ctor 33-35). Drone keeps the default (64).
- Glint: `func_77623_v` returns true, always (115-117).
- Render: 3 render passes (`getRenderPasses` 3, 119-121). Pass colour = `species.getIconColour(pass)` when the stack has NBT (106-113); with no NBT the default primary colour is 16777215 (48-55). Icons per pass come from the species (`getIconFromSpecies`, 144-150); the item icon is the species icon for the type.
- Name (func_77653_i 57-72): no NBT gives the item's vanilla-style name. With NBT: first `bees.custom.<type>.<species>` if the lang has it; else the grammar `bees.grammar.<type>` with `%SPECIES` (species display name) and `%TYPE` (`bees.grammar.<type>.type`). Lang for larvae: `bees.grammar.larvae.type=Larvae`.
- Tooltip (75-88): for everything except drones, with NBT: yellow italic "pristine" when `individual.isNatural()`, else yellow "ignoble". Then the base ItemGE tooltip (not read). Analysed or not is not shown here; the genome's analysed state is in the species/genetics slice.
- Creative (90-103): `addCreativeItems(list, hideSecrets)` adds one stack per `getIndividualTemplates()` bee of this type, skipping secret species unless `Config.isDebug`. The creative tab uses hideSecrets = true. Count = one stack per species template (44 species, minus secret ones).
- `getIndividual` / `getSpecies` read the genome from the stack (BeeManager.beeRoot.getMember).

### bee_items: honey combs (17 metas)
`ItemHoneycomb` (13-68), registered as `beeComb` ("beeCombs"), OreDictionary `beeComb` wildcard. Id per meta in `EnumHoneyComb` (6-44). Ids: honey_comb (0), cocoa_comb (1), simmering_comb (2), stringy_comb (3), frozen_comb (4), dripping_comb (5), silky_comb (6), parched_comb (7), mysterious_comb (8), irradiated_comb (9), powdery_comb (10), reddened_comb (11), darkened_comb (12), omega_comb (13), wheaten_comb (14), mossy_comb (15), mellow_comb (16).
- Stack size: 64 (Item default). Max damage 0, not repairable, no durability (`func_77645_m` false, `isRepairable` false), so the meta is the only variant.
- Colours (primary / secondary, decimal, pass 0 / pass 1): honey 15258986 / 16752939; cocoa 6766614 / 16758315 (secret); simmering 9967897 / 16758315; stringy 13155943 / 12429630; frozen 16383999 / 10551295; dripping 14448147 / 16776960; silky 5277959 / 14548736; parched 14466579 / 16776960; mysterious 1447446 / 14719487 (secret); irradiated 15400947 / 15662848 (secret); powdery 15000804 / 16777215 (secret); reddened 4915200 / 6422759 (secret); darkened 3487029 / 3402699 (secret); omega 1644825 / 7196662 (secret); wheaten 16711567 / 16777215 (secret); mossy 2765587 / 8296761; mellow 8937472 / 16775520.
- Two render passes (`func_82790_a`, pass 0 primary, else secondary; `getRenderPasses` 2 from ItemForustryMultiPass).
- Name: unlocalized name + "." + enum name (`func_77667_c` 28-31).
- Creative (38-45): every meta, except secret ones unless `Config.isDebug`.
- Secret combs are not in the creative tab; the random comb picker (`getRandomComb`) skips them unless asked to include secrets (used by the village trade, which passes false).

### bee_items: honey drop, pollen, propolis, honeydew, royal jelly, wax cast
- Honey drop: `ItemOverlay` with `EnumHoneyDrop.VALUES` (`honeyDrop`, OreDictionary `dropHoney`). Metas: honey_drop (0, colours 15512621 / 15255572), charged_drop (1, 8389893 / 10225415, secret), omega_drop (2, 1644825 / 4885671, secret). Stack 64.
- Pollen cluster: `ItemPollenCluster` (`pollenCluster`, OreDictionary `itemPollen`, registered as "pollen"). Metas: pollen_cluster (0, 10652197 both passes), crystalline_pollen_cluster (1, 16777215 / 12975871). No secret. Stack 64.
- Propolis: `ItemPropolis` (`propolis`). Metas: propolis (0, primary 12956238), sticky_propolis (1, 13012567), pulsating_propolis (2, 2936241, secret), silky_propolis (3, 14548736). Stack 64.
- Honeydew (`honeydew`, `ItemForustry`, OreDictionary `dropHoneydew`), royal_jelly (`royalJelly`, `dropRoyalJelly`), wax_cast (`waxCast`, `ItemWaxCast`, an ICraftingPlan). All stack 64 with no variants.

### bee_items: apiarist armour (hat, shirt, pants, shoes)
`ItemArmorApiarist` (20-69) ×4, registered as apiaristHelmet (slot 0), apiaristChest (1), apiaristLegs (2), apiaristBoots (3). Ids: apiarist_hat, apiarist_chest_armour, apiarist_legs, apiarist_boots.
- Material `ArmorMaterial.CLOTH`, render index 0 (ctor 21-25). Max damage (durability) 100 (`func_77656_e(100)`). Armour points: the CLOTH material's reduction per slot (not read; the values are the vanilla material's and not restated here). Stack 1 (ItemArmor default). Not repairable (`func_82816_b_` false). Tab: apiculture.
- Tint: `func_82790_a` returns 16777215 (white), no glint (`func_77623_v` false).
- Texture: legs use `forustry:textures/items/apiarist_armor_2.png`, the other three use `apiarist_armor_1.png` (27-31).
- Protection (what it protects from): `protectEntity` and `protectPlayer` return true for any cause; `ArmorApiaristHelper` (10-54) asks each worn piece in order and counts the ones that answer true. The helper checks armour slots 1-4 (`wearsItems`, 35-40). This is the bee-hazard protection hook: any bee-related hazard the cause string names is blocked by an apiarist piece. The per-cause list is in the bee effects and housing slices.
- Pollination visibility: `canSeePollination` returns true only for the helmet (slot 0, 66-68).

### bee_items: scoop
`ItemScoop` (core/items, 6-14), registered in `ItemRegistryApiculture` 59-60 as `scoop`, `setHarvestLevel("scoop", 3)`.
- Durability 10 (`func_77656_e(10)`), stack 1, efficiency 4.0 on the proper material, tab apiculture, tool class none (ItemForustryTool base).
- Blocks it can harvest: any block whose "scoop" harvest level is at most 3. Beehives are harvestable at level 0 (BlockBeehives 38). The list of other blocks with a "scoop" level is not read.

### bee_items: beealyzer (analyser)
`ItemBeealyzer` (11-27, a ItemWithGui), `ItemInventoryBeealyzer` (11-20, extends ItemInventoryAlyzer with honey hints), `GuiBeealyzer` (23-240, extends GuiAlyzer), `GuiAlyzer` (core, 31-370).
- Slots (ItemInventoryAlyzer 20-27): 0 specimen; 1-4 and 6 analysed-result / analyse slots (SLOT_ANALYZE_1..4, SLOT_ANALYZE_5 = 6); 5 energy (the honey slot).
- Honey cost: analysing one unanalysed bee takes 1 honey drop or 1 honeydew from slot 5 (`isEnergy` 100-110), only while the apiculture module is enabled. With no honey the error NO_HONEY shows and nothing happens (`getErrorStates` 93-95). On success: `individual.analyze()`, the genome is written to the stack's NBT, the breeding tracker registers the primary and secondary species, one honey is removed from slot 5 (`func_70298_a(5,1)`), the specimen moves to slot 1 and slot 0 empties (`onSlotClick` 57-84).
- Pages (GuiBeealyzer.func_146976_a 38-75): the page is the slot index k of the first analysed bee found in slots 0-6 except 5 (k = 1, 2, 3, 4, 6 are page indices; 0 or none falls to the overview). Page 1 = species, life and flower stats; page 2 = climate and humidity; page 3 = produce and specialty; page 4 = mutations (in GuiAlyzer, not read); page 6 = classification (in GuiAlyzer, not read); default = overview (GuiAlyzer, not read).
- Page layout (TextLayout, columns): text starts at x 12; two data columns at x 90 (active / primary) and x 155 (inactive / secondary).
  - Page 1 (drawAnalyticsPage1, 77-114): row "species" (drawSpeciesRow, with custom names from `bees.custom.beealyzer.<type>.<species>`); lifespan; speed; pollination (FLOWERING); flowers (FLOWER_PROVIDER); fertility (both columns, with dominance colour); area (TERRITORY); effect (EFFECT).
  - Page 2 (116-204): climate (temperature row); tolerance (temperature, both columns); humidity row; tolerance (humidity, both columns); diurnal row (yes/no per column); nocturnal row; flyer (TOLERANT_FLYER); cave dwelling (CAVE_DWELLING); for princess and queen, a centred line "pristine" or "ignoble" at y 8 in the 8-208 band; then generation count when >= 0.
  - Page 3 (206-239): "produce" label at x 12, then an item-stack grid from x 12 in steps of 18 (wraps to 12 once x passes 148), then "specialty" label and grid the same way.
- Pages (the slot that holds the analysed specimen picks the page): I general, II environment, III produce, IV evolution, and the last slot is the classification.
  - IV: every mutation with the active or the inactive species as a parent, four a row, 50 px apart: partner, an arrow for the chance (tiers from 20, 15, 12, 10 and 5 percent), result. A mutation this player has not discovered shows question marks; an undiscovered secret one is left out. "+" on the arrow marks a researched one.
  - Classification: Animalia, Insecta, Hymnoptera, Apidae, the branch (genus) and "G. binomial", each rank indented 12 px and in its own colour, then the authority and the species' description.
  - No analysed specimen: the title, one line of help and the index of pages I to IV.
- While any specimen is in the alyzer, no second one goes into an empty slot.

### bee_items: habitat locator
`ItemHabitatLocator` (25-74), `HabitatLocatorLogic` (20-156), `GuiHabitatLocator` (95 lines), `ContainerHabitatLocator`, icon "forustry:biomefinder".
- Item (ItemWithGui): stack 1, no durability. Right-click opens the GUI. Held in a world (server) it ticks `HabitatLocatorLogic.onUpdate` (39-43).
- Tooltip (55-63): current biome name, temperature and humidity at the player's position (`EnumTemperature.getFromValue`, `EnumHumidity.getFromValue`, `AlleleManager.climateHelper.toDisplay`).
- Search (`HabitatLocatorLogic`): `startBiomeSearch(bee, player)` (42-51) takes the bee's suitable biomes into the target set, resets the radius and angle counters, and drops the biome classes that do not fit the player's current biome (`removeInvalidBiomes`, 134-147): water biomes (beach, ocean, river) are always removed; nether biomes are kept only when the player is in a nether biome; end biomes are kept only when the player is in an end biome.
- `onUpdate` (53-65): on the server, while the target set is not empty, it runs the search when no biome has been found yet or every 20 world ticks; when a hit is found it sends `PacketHabitatBiomePointer(target)` to the player once and sets biomeFound.
- `findNearestBiome` (67-107): first tests the player's own chunk spot (`getChunkCoordinates`); then rings around the search centre: radius = 20 × (radius iteration + 1), angle step = 2·asin(20 / (2·radius)) rounded so the circle divides evenly, up to 100 points per call; the radius iteration runs up to 500, then the search restarts at the player.
- `getChunkCoordinates` (109-132): a point is a hit only if its biome and the biomes 8 blocks away on the four cardinal sides are all in the target set.
- Constants: maxChecksPerTick 100, maxSearchRadiusIterations 500, spacing 20, minBiomeRadius 8.
- Screen (`GuiHabitatLocator`, 176 × 184, texture `textures/gui/biomefinder.png`): title "item.for.habitatLocator.name" upper case, centred in 138 px at startX+8, startY+16. Twelve habitat slots, in the order of the LinkedListMultimap (Ocean, Plains, Desert, Forest, Jungle, Taiga, Hills, Swamp, Snow, Mushroom, Nether, End): slots 0-5 at x = 18 + slot × 20, y 32; slots 6-11 at x = 18 + (slot − 6) × 20, y 50. A slot lights up when any biome type of the locator's search set matches its biome types (`HabitatSlot.setActive`). Ocean covers ocean+beach; Forest covers forest+river.
- The needle: not in GuiHabitatLocator. The pointer is drawn by the client render proxy (`setHabitatLocatorTexture`, not read).

### bee_items: imprinter
`ItemImprinter` (11-25, ItemWithGui), `GuiImprinter` (105 lines), `ContainerImprinter`, `ItemInventoryImprinter` (not read).
- Stack 1. Opens a GUI (176 × 185, `textures/gui/imprinter.png`).
- Screen: title "gui.imprinter.name" centred in 138 px at startX+8, startY+16. Two species slots: primary icon at (12, 32) with name at (32, 36); secondary icon at (12, 52) with name at (32, 56). Each 16 px square. A line "gui.imprinter.cheater" centred at y 76.
- Clicks: left click on a species slot advances its selection, right click regresses (`func_73864_a` 73-85, sent to the server by PacketGuiSelectRequest).
- Not read: the imprinter's stored logic (ItemInventoryImprinter) and whether it has any fixed cost.

### bee_items: hive frames (untreated, impregnated, proven)
`ItemHiveFrame` (13-51) ×3 (`ItemRegistryApiculture` 40-42): frame_untreated (durability 80, geneticDecay 0.9), frame_impregnated (240, 0.4), frame_proven (720, 0.3). Stack 1 (ctor `func_77625_d(1)`), tab apiculture. Repairable: no.
- `frameUsed(housing, frame, queen, wear)` (24-27): adds wear to the frame's damage; returns null (frame gone) once damage reaches max, else the frame.
- `HiveFrameBeeModifier` (34-50), the same for all three: production modifier 2.0 while the current production modifier is below 10, else 1.0 (42-44); genetic decay = the frame's geneticDecay value (47-49). No lifespan change in this class (lifespan factor: none).
- Village frames come from `ComponentVillageBeeHouse.getRandomFrame` (see village): untreated 20%, impregnated 20%, proven 20%, none 40% (roll < 0.2, < 0.4, < 0.6, else null).

### bee_items: minecarts (beehouse and apiary)
`ItemMinecartBeehouse` (21-92), one item with two metas: minecart_beehouse (meta 0, lang "item.for.cart.beehouse") and minecart_apiary (meta 1, "item.for.cart.apiary"). Registered as `minecartBeehouse`, "cart.beehouse". Stack 1 (ItemMinecart base), durability 0 (no durability), tab apiculture (creative list both metas, 79-83). Placed only on a rail block (`BlockRailBase.func_150051_a`); placing spawns `EntityMinecartBeehouse` (meta 0) or `EntityMinecartApiary` (meta 1) at the block centre, sets the owner to the player, applies the stack's custom name, and consumes one item.
- Beehouse cart (`EntityMinecartBeehouse`, 22-92): one bee-house inventory of 9 slots (`InventoryBeeHousing(9)`), automation disabled. Bee modifier: BeehouseBeeModifier; listener: DefaultBeeListener. Block id apiculture, meta BEEHOUSE. Gui: `GuiBeeHousing` with the BEE_HOUSE icon through `ContainerMinecartBeehouse(…, false)`.
- Apiary cart (`EntityMinecartApiary`, 27-106): an apiary inventory (InventoryApiary, with frames and queen/drone slots); bee modifiers are ApiaryBeeModifier plus the modifier of each frame in the inventory; listener ApiaryBeeListener(this). Block id apiculture, meta APIARY. Gui: `GuiBeeHousing` with the APIARY icon through `ContainerMinecartBeehouse(…, true)`.
- Both carts extend `EntityMinecartBeeHousingBase`: the placer owns the cart, nothing can ride it, it works every tick at its present block, moving or not. Hoppers reach only the apiary cart: they put in bees and frames and take out products alone.

### bee_items: wild hives (the eight beehive blocks)
`BlockBeehives` (29-177), one class, metas 0 to 8 (see the table). Blocks: beehive_forest (1), beehive_meadows (2), beehive_desert (3, "Modest Hive"), beehive_jungle (4, "Tropical Hive"), beehive_end (5, "Ender Hive", debug-only in creative), beehive_snow (6, "Wintry Hive"), beehive_swamp (7, "Marshy Hive"), beehive_swarm (8, "Swarm Hive", holds bees) is owned by bee_housing (its own swarm file and contract); this slice writes the shared class only for metas 1-7.
- Material `MaterialBeehive(true)` (noHarvest: the flag sets `func_76221_f`, setRequiresTool in 1.7.10 mapping; `func_76225_o` sets no push mobility). Hardness 1.0 (`func_149711_c`), light level 0.8 (`func_149715_a`, 0-1 scale). Harvest level "scoop" 0. Tab apiculture. Creative list (138-149): metas 1-4, 6, 7 always, 5 in debug only; meta 8 is not in the creative list.
- Textures: top and bottom faces use `beehives/beehive.<n>.top`, the four sides use `beehives/beehive.<n>.side` (148-170). Shape: cube (block default; no custom shape in this class). Facing: none (no rotation in this class). Gui: none (no GUI).
- Attack on whoever breaks one: not found in BlockBeehives or TileSwarm. The closest code: `canEntityDestroy` returns false (mobs cannot destroy a hive, 45-47) and the noHarvest material (above). Breaking a hive without a scoop removes the block and drops nothing (`removedByPlayer` 49-65 only drops bees when `canHarvestBlock` is true). The swarm hive (meta 8) releases its contained bees as item stacks (`TileSwarm.contained`, 2 slots) only when harvested with the scoop.
- Drops (`getDrops` 67-106): metadata 0 drops the block itself (legacy). Otherwise: up to 10 rolls for a princess over the hive's drop list (shuffled), each drop with its chance (percent of nextInt(100)), stopping at the first hit; then one drone roll, then one additional roll; each roll adds the drop's stacks (`getPrincess`, `getDrones`, `getAdditional`, with fortune). Hive drop weights and products: see the table below.
- TileSwarm (10-52): 2 inventory slots (`contained`), `setContained(bees)` adds the bees, saved to NBT. `containsBees()` decides whether a harvest drops anything.
- Hive drop table (from registerBeehiveDrops, see map_bees): forest 80 (ignoble share 0.7, honey comb), forest rain-resist 8 (honey comb), valiant 3 (honey comb); meadows 80 (0.7, honey comb), valiant 3; desert 80 (MODEST, parched comb, 0.7), valiant 3; jungle 80 (TROPICAL, silky comb, 0.7), valiant 3; end 90 (ENDED, mysterious comb); snow 80 (WINTRY, frozen comb, 0.5), valiant 3; swamp 80 (MARSHY, mossy comb, 0.4), valiant 3.

### bee_items: hive placement (worldgen)
Classes: `HiveDecorator` (18-122), `Hive` (13-72), `HiveDescription` (21-98), `HiveGen`, `HiveGenGround`, `HiveGenTree`, `HiveGenHelper`, `HiveRegistry` (12-52), `HiveDescriptionSwarmer` (16-65).
- Each chunk (`decorateHives`, 27-40): the registry's hives are shuffled; for each hive `genHive` is tried in turn and the first success ends the chunk.
- Chance per chunk (`genHive` 42-64): the hive is skipped unless `genChance × Config.getBeehivesAmount() ≥ rand × 100`. (Config.getBeehivesAmount default not read.) Then, at the chunk's corner block, the biome must fit (`isGoodBiome`: not hellish, except END which needs an end biome) and the humidity must fit the bee's humidity with its tolerance (`isGoodHumidity`, `climateHelper.isWithinLimits`). Then four random positions inside the chunk are tried.
- Per position (`tryGenHive` 85-100): `getYForHive` (must be >= 0), `canReplace` at that spot, then the biome temperature at the spot must fit the bee's temperature and tolerance (`isGoodTemperature`), then `isValidLocation` on the ground, then `setHive` (sets the block with the hive's meta, flag 2, calls `onBlockAdded`, then `postGen`).
- Generation chance (genChance, `HiveDescription` ctor): FOREST 3.0, MEADOWS 1.0, DESERT 1.0, JUNGLE 4.0, END 4.0, SNOW 2.0, SWAMP 2.0. Swarm hive: genChance 0 in the registry? Not read (HiveDescriptionSwarmer.getGenChance returns a constant, not checked here).
- Bee template per hive (`HiveDescription` ctor, the bee's genome decides temperature and humidity): FOREST → BeeDefinition.FOREST; MEADOWS → MEADOWS; DESERT → MODEST; JUNGLE → TROPICAL; END → ENDED; SNOW → WINTRY; SWAMP → MARSHY.
- Ground (`HiveGenGround`, 9-34): valid when the block below has a material in the set. Y = the first air-like column top from the surface, going down through leaves and replaceable blocks. Ground sets: FOREST and JUNGLE use the tree generator; MEADOWS dirt and grass; DESERT dirt, grass, sand, sandstone; END end_stone (and only END biomes); SNOW dirt, grass, snow (postGen places snow_layer at y+1 when air); SWAMP dirt and grass.
- Tree (`HiveGenTree`, 6-26): Y is the surface minus one; the block there must be leaves; then down through leaves to the first non-leaf. Valid when the block above is leaves and the block below is replaceable.
- `canReplace` (`HiveGen`, 10-14): the spot is replaceable if the material is replaceable and not solid, or is air, or is the material of plants (`func_76224_d` and friends not read by name).
- Swarm hive (`HiveDescriptionSwarmer`): its `postGen` puts its bee stacks into the placed TileSwarm (59-64). Its biome, humidity and temperature rules are the defaults above (not read).
- Flower search: none. Hive placement does not search for flowers. The bee's flower search is in the apiary logic (bee_housing slice).

### bee_items: village bee house
`ComponentVillageBeeHouse` (44-328, extends House1), registered by `VillageHandlerApiculture.registerVillageComponents` as "Forustry:BeeHouse". Piece weight 15, size from `MathHelper` in [size, 1+size] (`getVillagePieceWeight`).
- Blocks: floor of planks (the house's plank type; desert house uses sand under the garden), logs at the four corners (wood logs), cobblestone walls and steps (`Blocks.cobblestone`), wooden door (`wooden_door`) on the front at (2,1,0), stone stairs (`stone_stairs`) below the door when air is in front, glass panes (`glass_pane`) in the wall at (0,2,2), (0,2,3), (8,2,2), (8,2,3), torches (`torch`) at (2,3,4), (6,3,4), (2,3,1), (6,3,1), fences at the front and garden edges, a roof (`buildRoof`), cobblestone base, dirt garden 8 × 5 blocks (`buildGarden` 179-190; sand in the desert variant).
- Flower garden (`plantFlowerGarden` 192-212): in a normal biome, each block in the garden gets a random plantable flower from the "flowersVanilla" flower set with 50% chance (if the flower can be planted on grass). In the desert variant, a single cactus at (4,1,7).
- Escritoire (core block BlockCoreType.ESCRITOIRE, owned by core): placed at (1,1,3) with 50% chance, facing east (rotated).
- Apiaries (`buildApiaries` 214-217; `populateApiary` 219-242): two apiary blocks (TileApiary, meta APIARY) at (3,1,8) and (6,1,8) when the block below is solid. Each gets a princess (`getRandomVillageBeeStack`, PRINCESS) and a drone (DRONE) set as queen and drone, and three frames at inventory slots 9, 10, 11 from `getRandomFrame` (untreated 20%, impregnated 20%, proven 20%, none 40%).
- Village bee choice (`getRandomVillageBee` 260-282): from `BeeManager.villageBees` list 0; with 20% chance list 1 when it has entries. Only bees whose climate tolerance fits the biome (`checkBiomeHazard` 284-290) are kept; if none fit, a random bee from list 0 is used.
- Chest: the naturalist chest loot table (`ChestGenHooks` "naturalistChest") at (7,1,4), with count = nextInt(4) + nextInt(4) + 5 (5 to 11 rolls).
- A villager is placed at (7,1,1) with a call to `func_74893_a` (the 1.7.10 name is not identified in this pass; it places 2 villagers, per the call arguments; see open questions).

### bee_items: village trades
`manipulateTradesForVillager` (33-60). Trades are added to the villager's recipe list. The villager is the Forustry bee-house villager (the trade handler is registered with the village creation handler; the profession name is not read).
- Princess (any species, wildcard) → 1 emerald.
- 2 wheat → 1 random non-secret honey comb type (`getRandomComb(1, random, false)`).
- 24 logs (any meta) → 1 apiary.
- 1 emerald → 6 proven frames.
- 12 emerald + 1 princess (wildcard) → 1 monastic drone.
- 16 ender eye + 1 princess (wildcard) → 1 ended drone.
- 1 propolis + 4 wildcard drones → 1 drone of each of forest, meadows, modest, tropical, wintry, marshy (six trades).

## Complete registry (this slice)
Blocks: 7 in this slice (beehive_forest, beehive_meadows, beehive_desert, beehive_jungle, beehive_end, beehive_snow, beehive_swamp), one BlockBeehives class, metas 1-7. beehive_swarm (meta 8) is bee_housing's.
Items: 46 in this slice, as ids:
- bee gene items: bee_queen_ge, bee_drone_ge, bee_princess_ge, bee_larvae_ge (4)
- tools and machines: scoop, beealyzer, habitat_locator, imprinter (4)
- frames: frame_untreated, frame_impregnated, frame_proven (3)
- minecarts: minecart_beehouse, minecart_apiary (2)
- honey drops: honey_drop, charged_drop, omega_drop (3)
- pollen: pollen_cluster, crystalline_pollen_cluster (2)
- propolis: propolis, sticky_propolis, pulsating_propolis, silky_propolis (4)
- honeydew, royal_jelly, wax_cast (3)
- combs: honey_comb, cocoa_comb, simmering_comb, stringy_comb, frozen_comb, dripping_comb, silky_comb, parched_comb, mysterious_comb, irradiated_comb, powdery_comb, reddened_comb, darkened_comb, omega_comb, wheaten_comb, mossy_comb, mellow_comb (17)
- apiarist armour: apiarist_hat, apiarist_chest_armour, apiarist_legs, apiarist_boots (4)
GUIs in this slice: beealyzer, habitat_locator, imprinter (3), plus the minecart beehouse and apiary GUIs (through GuiBeeHousing, owned by bee_housing).

## Recipes, hazards and hooks
Recipes: in the map (map_bees.md, "Bee recipes" section). Not repeated here.
Hooks needed: item use (right click for the locator, beealyzer, imprinter, minecarts); server tick for the locator search; armour protection (an apiarist armour hook, used by the bee hazard checks); worldgen chunk hook for the hives (after the village and before features, FORESTRY_HIVES event); village creation and trade handlers; packets PacketHabitatBiomePointer and PacketGuiSelectRequest.

## Open questions
- The attack on whoever breaks a hive: not found in BlockBeehives, TileSwarm or MaterialBeehive. Settled as "no attack in this slice's code"; the bee AI or the hive's other class may hold it (not read).
- Villager call `func_74893_a(...,7,1,1,2)`: the 1.7.10 name and what its last argument means are not identified; read it before the village ticket.
- Profession of the trade villager: not read.
- Beealyzer GuiAlyzer overview and classification pages (base class): not read.
- Imprinter stored logic (ItemInventoryImprinter): not read.
- Armour points of ArmorMaterial.CLOTH per slot: not read.
- Config.getBeehivesAmount default and Config.isDebug behaviour: not read.
- Swarm hive genChance and biome rules: not read.
- Stack size of the beealyzer, habitat locator and ItemWithGui items: 1.
- The scoop's list of harvestable non-hive blocks: not read.

### butterflies

# Forustry part: butterflies (lepidopterology)

Source: forestry_1.7.10-4.2.16.64 (NEW). Package `forustry/lepidopterology/`. 42 classes; this pass read the entity, AI, genetics, items, spawner, mating recipe, tracker and flutterlyzer GUI. Not read (other slices or other passes): see the last section. Species table: planning/mods/forustry.parts/map_bees.md "Butterfly species" (31 butterflies, uid `lepi<Name>`, and 3 moths, uid `moth<Name>`).

### butterflies: genetics
`genetics/Butterfly.java:37-279`, `ButterflyGenome.java:22-116`, `api/lepidopterology/EnumButterflyChromosome.java:14-50`, `ButterflyHelper.java:31-218` (root "rootButterflies", karyotype = EnumButterflyChromosome.values()).
Chromosomes in order (14): SPECIES (species allele), SIZE (float), SPEED (float), LIFESPAN (int), METABOLISM (int), FERTILITY (int), TEMPERATURE_TOLERANCE, HUMIDITY_TOLERANCE (tolerance), NOCTURNAL, TOLERANT_FLYER, FIRE_RESIST (bool), FLOWER_PROVIDER (flowers), EFFECT (effect), TERRITORY (area; not read by any butterfly code here).
Allele values used (EnumAllele, `core/genetics/alleles/EnumAllele.java`):
- Size (float): SMALLEST 0.3, SMALLER 0.4, SMALL 0.5, AVERAGE 0.6, LARGE 0.75, LARGER 0.9, LARGEST 1.0.
- Speed (float): SLOWEST 0.3 (dominant), SLOWER 0.6 (dom), SLOW 0.8 (dom), NORMAL 1.0, FAST 1.2 (dom), FASTER 1.4, FASTEST 1.7.
- Lifespan (int): SHORTEST 10, SHORTER 20 (dom), SHORT 30 (dom), SHORTENED 35 (dom), NORMAL 40, ELONGATED 45 (dom), LONG 50, LONGER 60, LONGEST 70.
- Metabolism and fertility: plain ints set by species (template default METABOLISM 3, FERTILITY 3; species set 5, 8, 10, 2).
- Tolerance: NONE (template default), BOTH_1 (dom at 380), UP_1 (dom), DOWN_1 (dom), UP_2..UP_5, DOWN_2..DOWN_5, BOTH_2..BOTH_5 not read.
- Booleans default false (NOCTURNAL, TOLERANT_FLYER, FIRE_RESIST). FLOWER_PROVIDER default Flowers.VANILLA.
- EFFECT default `AlleleButterflyEffect.butterflyNone`; its doEffect returns the stored data unchanged. No butterfly effect does anything.
Template: `ButterflyBranchDefinition.getTemplate` (40-61) sets SIZE SMALL, SPEED SLOWEST, LIFESPAN SHORTER, METABOLISM 3, FERTILITY 3, both tolerances NONE, booleans false, FLOWER VANILLA, EFFECT none. `ButterflyDefinition.init` (309-316) then sets the species allele, runs `setSpeciesProperties` (climate) and `setAlleles` (per-species overrides), and calls `registerTemplate`. Default individual (no NBT, or a null setIndividual) is `MothDefinition.Brimstone.getTemplate()` (ButterflyHelper 165-167).
Genome getters (ButterflyGenome): getSize, getLifespan, getSpeed, getMetabolism, getFertility, getToleranceTemp/Humid, getNocturnal, getTolerantFlyer, getFireResist, getFlowerProvider, getEffect, getPrimary (active SPECIES), getSecondary (inactive SPECIES).
Individual (Butterfly): constructor from genome calls `IndividualLiving(genome.getLifespan())`. `mate(individual)` stores the mate's genome (Butterfly 245-249). Mutations: `ButterflyHelper.registerMutation` (176-184) has no caller in the read tree and no mutation class is registered in NEW: butterfly mutations are none.
Climate: `isAcceptedEnvironment(world,x,y,z)` (Butterfly 159-176) takes the biome's temperature (EnumTemperature.getFromBiome), humidity (EnumHumidity.getFromValue on biome rainfall), and calls `AlleleManager.climateHelper.isWithinLimits` with the primary species temperature and humidity and the genome's two tolerances.
Flight rule `canFly(world)` (154-156): false when raining and not TOLERANT_FLYER; otherwise `isActiveThisTime(isDay)` (235-237): true if NOCTURNAL, else `isDay != primary.isNocturnal()`. `canTakeFlight` (150-152) = canFly and the climate check. `canSpawn` (119-147) = canFly, then biome: if the species has spawn biomes, any one `BiomeDictionary` type must match (strictSpawnMatch is false for every species, AlleleButterflySpecies 96-98), then the climate check.
Caterpillar (`spawnCaterpillar`, 179-204): null unless a mate is set. Species mutation (`mutateSpecies` 206-233): with a coin flip one parent's SPECIES primary and the other's secondary are taken; each registered butterfly mutation rolls `chance > rand*100`; none are registered, so the result is null. Every chromosome is then `Chromosome.inheritChromosome(rand, p1, p2)` (only when both parents have the chromosome). The child is `new Butterfly(new ButterflyGenome(chromosomes))`, with no mate.
Loot: `getLootDrop` (251-264) rolls each primary butterflyLoot entry at `value * metabolism/10` where metabolism is genome METABOLISM divided by 10 (float). `getCaterpillarDrop` (266-278) does the same with caterpillarLoot, with no nursery argument used. Who calls getCaterpillarDrop is not read (tree_blocks, leaves).
Species fields (AlleleButterflySpecies 23-169): texture path (`getEntityTexture`), serum colour, rarity (default 0.1; set by ButterflyDefinition), flightDistance (default 5.0; setFlightDistance), isActualNocturnal (setNocturnal), spawnBiomes (EnumSet of BiomeDictionary types, addSpawnBiome/addSpawnBiomes), butterflyLoot and caterpillarLoot maps (filled outside the read methods). isSecret is rarity < 0.8. getComplexity = (int)(1.35/rarity*1.5). Research bounty: a serum. Icon colour pass 0 = serum colour, pass 1 = white.
Lepidopterist tracker: see its own section.

### butterflies: species
`genetics/ButterflyDefinition.java:20-344` (31 butterflies, enum constants with rarity, dominant flag, serum colour, branch), `genetics/MothDefinition.java:18-97` (3 moths: Brimstone (default template, uid mothBrimstone), LatticedHeath (SIZE SMALLEST, rarity 0.5), Atlas (SIZE LARGEST, not dominant, rarity 0.1)), `genetics/ButterflyBranchDefinition.java:13-117` (24 branches, each a BranchButterflies with uid `moth.<name>`), `genetics/ButterflyFactory.java:10-29` (createSpecies registers the allele on the SPECIES chromosome).
Constructor (ButterflyDefinition 286-300): uid `forustry.lepi<Name>`, unlocalised name `for.butterflies.species.<branch>.<speciesName>`, texture `forustry:textures/entity/butterflies/lepi<Name>.png`, authority "Sengir", rarity from the constant (`setRarity`). Moths use the same pattern with uid `moth<Name>`.
Species count: 31 + 3 = 34. Dominance, rarity, serum colour and per-species allele values are in map_bees.md (the table). Climate overrides (setSpeciesProperties): CitrusSwallow, EmeraldPeacock, ThoasSwallow, MBlueMorpho, PBlueMorpho, RBlueMorpho, Batesia and Malachite set WARM+DAMP (Malachite WARM+DAMP per map), BlueDuke COLD, Glasswing WARM.

### butterflies: entity
`entities/EntityButterfly.java:44-441` (extends EntityCreature). Constants: COOLDOWNS 1500, EXHAUSTION_REST 1000, EXHAUSTION_CONSUMPTION 100000, MAX_LIFESPAN 168000 (ticks). Default size 0.75, default state FLYING.
- Datawatcher (func_70088_a 77-82): 16 species uid (string), 17 size*100 (int, default 75), 18 state ordinal (byte).
- Ctors: (world) runs setDefaults (AI, below); (world, butterfly) also calls setIndividual.
- setIndividual (247-264): null becomes the default individual; contained = butterfly; fire immunity from FIRE_RESIST; `size = genome.getSize()`; hitbox `setSize(size, 0.4)`; species = genome primary. Server writes datawatcher 17 = (int)(size*100) and 16 = species uid. Client sets the texture from `species.getEntityTexture()`.
- Client update (352-369): if species null, reads uid from dw16 and size from dw17/100; state from dw18 (setState if different).
- Server and client update (371-386): vertical velocity *= 0.6 every tick. If exhaustion > 100000, 1 in 20 chance per tick of 1 damage (DamageSource field_76377_j). If age > 168000, 1 damage every tick. Cooldowns cooldownEgg and cooldownPollination count down to 0.
- Movement steering (updateAITasks, 389-402): only when the state moves (FLYING, GLIDING, RISING) and a flightTarget is set. Velocity eases toward signum(diff) * (0.5, 0.7, 0.5) at 0.1 per tick; yaw follows atan2 of the horizontal velocity; move speed = genome speed each tick.
- Drops on death (func_70628_a 339-350): contained.getLootDrop, then the pollen stack (POLLEN type of the pollen's tree root) if any.
- Interaction (func_70085_c 311-337): dead returns false; empty hand returns false; held item must be IToolScoop, else false. Server: the catch counts as the tracker's registerCatch (primary and secondary species), drops a BUTTERFLY stack of contained at the entity, then removes the entity. Client: player swing.
- Pick block (getPickedResult 431-440): a BUTTERFLY stack built from the species' template (not the individual).
- Save (func_70014_b 98-111, func_70037_a 113-128): NBT "BTFLY" (genome), "PLN" (pollen, optional), "STATE" (byte), "EXH" (int). Not saved: cooldowns, flightTarget, destination. Load uses TreeManager.treeRoot.getMember for PLN.
- Render: `RenderButterflyEntity` (9-34): model scale = getSize(); draws only when isRenderable (species set); texture = species texture; wing flap = state.getWingFlap. RESTING and HOVER use an irregular wing yaw (RenderButterflyItem.getIrregularWingYaw) seeded from the system time and the species uid hashCode; other states use age + partial tick. getSwingProgress (418-425) is the flap interpolation.
- Fixed behaviour: canBePushed false (296), collideWithEntity none (300), no fall damage or fall state (404-412, empty), canTriggerWalking false (404), not a pressure-plate trigger (414, true), isAIEnabled true (303), portal time 1000 (287), sound volume 0.1 (427), canDespawn (307-309) = age > 168000, canSpawn (283) = true (natural spawn is only from the spawner, see spawner), getName = species name when set.
- Health: no setMaxHealth in this class; the health is the EntityCreature default (not set here; the 1.7.10 default is not in the read code).
- Exhaustion: changeExhaustion clamps at 0. Movement and Rise add 1 per update tick; Rest subtracts 1 per update tick. canFly = contained.canTakeFlight at the entity's position.
- EnumButterflyState: FLYING (moves), GLIDING (moves; never set in the read code), RISING (moves), RESTING (no movement), HOVER (no movement; set when no target is found). Wing flap per state as above.

AI tasks (setDefaults 84-91; priority: lower runs first; mutex bits from the base class):
| priority | class | role |
| 8 | AIButterflyFlee | flee a player |
| 9 | AIButterflyMate | mate at a nursery |
| 10 | AIButterflyPollinate | pollinate a flower |
| 11 | AIButterflyRest | land on a block |
| 12 | AIButterflyRise | climb |
| 12 | AIButterflyWander | wander (added after Rise, so Rise is tried first) |
Mate and Pollinate extend AIButterflyInteract with mutex bits 3 (move and look); the others set no mutex.

### butterflies: flight goals
`entities/AIButterflyBase.java:8-51`, `AIButterflyMovement.java:5-52`, `AIButterflyFlee.java:5-35`, `AIButterflyRise.java:3-65`, `AIButterflyWander.java:3-27`, `AIButterflyRest.java:11-87`, `EnumButterflyState.java:5-29`.
- Base targets: getRandomDestination: in water, the upward target; else RandomPositionGenerator within 16 horizontal and 7 vertical of the butterfly. validateDestination: y >= 1; the block is not liquid unless allowed (upward allows liquid); the block is replaceable; the species accepts the environment there. getRandomDestinationUpwards: y + (rand 0..9) + 2.
- Flee (priority 8, 11-34): a player within the primary species flightDistance (`world.getClosestPlayerToEntity`) who is not sneaking and that the butterfly can see. A random target is picked; rejected if the player is nearer to the target than to the butterfly. On success: destination set, state FLYING.
- Movement (the base of Flee, Rise and Wander): continues while state is FLYING, the target is set, the destination equals it, and the distance to it is more than 2.0 (else destination null). Update: in water picks an upward target; if the butterfly collided with a block (field_70132_H) a random 50/50 choice of new random target or null; else a 1 in 300 chance of a new random target. Sets the destination and adds 1 exhaustion per tick. Reset clears the target.
- Rise (priority 12, 9-64): starts only with no destination, and then with a 1 in 64 chance unless blocked horizontally. Target is upward; null sets HOVER (if the state moves) and fails; else sets state RISING. Continues while RISING and the distance is more than 2.0. Update: in water upward; a 1 in 62 chance to drop the target when collided vertically; sets destination; +1 exhaustion.
- Wander (priority 12, 9-26): starts with no destination; random target (null sets HOVER); else FLYING. Uses Movement's continue and update.
- Rest (priority 11, 17-86): does not start when exhaustion < 1000 and canFly. Else at (x, floor y, z): canLand needs the block at the position replaceable and either a plant (flower, IPlantable, IGrowable, plant material) or a fence, wall or leaves below; the block one below must not be air or liquid, and the species must accept it. Start: destination null, state RESTING. Continues while not (exhaustion <= 0 and canFly) and not in water. Update: -1 exhaustion per tick. The state stays RESTING after Rest ends until another goal sets it.

### butterflies: mating and pollination
`entities/AIButterflyInteract.java:5-47`, `AIButterflyMate.java:8-47`, `AIButterflyPollinate.java:9-59`.
Base: starts only in state RESTING, with the block under the butterfly not air (the "rest" block), and canInteract(); continues while canInteract and not hasInteracted. Reset clears the flags.
- Mate (priority 9): canInteract = cooldownEgg <= 0 and the genome has a mate and the world has at most spawnConstraint (100) EntityButterfly and `GeneticsUtil.canNurse(butterfly, world, rest)`. Update (once): if the rest block is an IButterflyNursery (a leaf, tree_blocks) that canNurse: `setCaterpillar(butterfly.spawnCaterpillar(nursery))`; with chance 1/fertility the butterfly dies (health set to 0). Then hasInteracted and cooldownEgg = 1500.
- Pollinate (priority 10): canInteract = cooldownPollination <= 0 and `PluginLepidopterology.isPollinationAllowed` (config allowPollination true), a check-pollinatable at the rest block that the genome's flower provider accepts, and (no pollen held or canMateWith(pollen)). Update: if no pollen held, take the block's pollen; else if the block canMateWith the held pollen, mateWith it and drop the held pollen. Then hasInteracted and cooldownPollination = 1500.
- A caterpillar put in a nursery is the ItemButterflyGE caterpillar path (items section); the leaf's own maturing is tree_blocks.

### butterflies: spawner
`ButterflySpawner.java:12-52` (ILeafTickHandler; registered by PluginLepidopterology, config spawnConstraint 100, entityConstraint 1000).
On a random leaf tick (onRandomLeafTick): fail unless rand < tree sappiness * tree yield. Pick a uniform random template from the 34 butterfly templates. Fail unless rand < species rarity * 0.5. Fail if the world has more than spawnConstraint (100) EntityButterfly. Fail unless `spawn.canSpawn(world,x,y,z)` (canFly and biome and climate). Then the first free block of (x-1,y,z), (x+1,y,z), (x,y,z-1), (x,y,z+1) gets a copy of the butterfly at y + 0.1 (`spawnButterflyInWorld`, `EntityUtil.spawnEntity`). Always returns false (the leaf is not destroyed).
Tree sappiness and yield are the tree genome's (tree_blocks / tree_growth).

### butterflies: mating recipe
`recipes/MatingRecipe.java:11-62` (IRecipe, 2-slot crafting; `getRecipeSize` 2).
Matches (func_77569_a): exactly one BUTTERFLY-type item that is not mated (isMated false) and exactly one SERUM-type item; other items are ignored. Output (func_77572_b): copy of the butterfly, `mate(serum genome)`, as a BUTTERFLY stack. Result preview (func_77571_b): last matched butterfly, else a BUTTERFLY stack of the default template (unknown). Registered in PluginLepidopterology.registerRecipes (105-137).

### butterflies: lepidopterist tracker
`genetics/LepidopteristTracker.java:11-35` (extends BreedingTracker, speciesRootUID "rootButterflies"). Per player file "LepidopteristTracker.<player id or common>" in the world (ButterflyHelper.getBreedingTracker 196-207). registerCatch(butterfly) registers the primary and secondary species with the player's tracker; registerPickup does nothing. Used by the scoop catch.

### butterflies: items
`items/ItemButterflyGE.java:34-206` (one class, 3 registrations: butterflyGE = BUTTERFLY, serumGE = SERUM, caterpillarGE = CATERPILLAR; `items/ItemRegistryLepidopterology.java:6-11`). Creative tab lepidopterology. Metadata is the NBT genome. Name: "???" with no NBT, else the individual's display name. Creative list: all 34 templates; hidden secrets (rarity < 0.8) unless debug. Passes 2 (pass 0 species colour, pass 1 white). Icons: BUTTERFLY and SERUM "liquids/jar.contents" and "liquids/jar.bottle"; CATERPILLAR "caterpillar.body" and "caterpillar.body2".
- butterfly_ge (BUTTERFLY): on the ground (onEntityItemUpdate 85-129): only after age >= 80 ticks, server only, a 1 in 24 chance per tick, the butterfly canTakeFlight at the item, and the world has at most entityConstraint (1000) EntityButterfly; then spawns an EntityButterfly and shrinks the stack by 1 (or removes the item). Use on blocks: none (returns false).
- serum_ge (SERUM): no ground release, no block use. Its only use is the mating recipe.
- caterpillar_ge (CATERPILLAR): block use (func_77648_a 171-205), server only: the target tile must be an IButterflyNursery (a leaf, tree_blocks) that canNurse(butterfly); then setCaterpillar(butterfly), a leaf-destroy FX (BLOCK_DESTROY, LEAF sound), and 1 item used unless creative. Otherwise false.
- Stacks produced by the entity and the recipe are BUTTERFLY or SERUM stacks through `butterflyRoot.getMemberStack`.

### butterflies: flutterlyzer
`items/ItemFlutterlyzer.java:11-25` (ItemWithGui; getGui = GuiFlutterlyzer, getContainer = ContainerAlyzer over ItemInventoryFlutterlyzer(butterflyRoot); hints key "flutterlyzer"). `gui/GuiFlutterlyzer.java:23-261` (extends GuiAlyzer, key "gui.flutterlyzer"). Creative icon map: one BUTTERFLY stack per species (hideSecrets false).
- Page choice (func_146976_a 38-73): loop inventory slots k = 1..6 skipping 5; the first slot holding an analysed butterfly sets page = k. Pages: 1 genetics, 2 climate and behaviour, 3 loot, 4 mutations (GuiAlyzer), 6 classification (GuiAlyzer); 0 and 5 show the overview (GuiAlyzer). Slot 5 never selects a page.
- Page 1 (75-146): text layout columns "active" at x 90 and "inactive" at x 155; rows: species, size, lifespan, speed (the size row takes its tooltip key from SPEED), metabolism (GenericRatings.rateMetabolism of both alleles), fertility (drawFertilityInfo at 90 and 155, colour by dominance), flowers (descriptions), effect (names).
- Page 2 (148-223): climate and humidity rows show the primary species value in both columns (lines 156-157 and 170-171 use getPrimary for both); tolerance rows (active 90, inactive 155) for temperature then humidity; diurnal and nocturnal yes/no per column (active: genome nocturnal or primary; inactive: the inactive NOCTURNAL allele or secondary); tolerant flyer and fire resist rows.
- Page 3 (225-260): "loot.butterfly" heading, then icons of the primary butterflyLoot keys from x 12 in steps of 18, a new line past x 148; then "loot.caterpillar" with caterpillarLoot icons the same way.
- Gauges: none. The class draws only text and item icons (no drawTexturedModalRect). Inventory slot layout is in ItemInventoryAlyzer and ContainerAlyzer (not read here).

### butterflies: lepidopterist chest
`blocks/BlockLepidopterology.java:6-11` (BlockBase<BlockLepidopterologyType>, creative tab lepidopterology, `super(true)`), `blocks/BlockLepidopterologyType.java:9-40` (LEPICHEST, meta 0, tile ident "forustry.LepiChest", renderer `Proxies.render.getRenderChest("lepichest")`), `tiles/TileLepidopteristChest.java:6-10` (extends TileNaturalistChest with butterflyRoot). `blocks/BlockRegistryLepidopterology.java:6-8` registers it.
- Shape: chest renderer. Facing: not found in these classes.
- Contents and GUI: the naturalist chest (TileNaturalistChest, owned by bee_housing-naturalist-chest). Its screen is not part of this slice.

## Not read in this part
- `AlleleButterflyEffectNone` (12 lines, the no-effect allele, trivial), `ItemRegistryLepidopterology` and `BlockRegistryLepidopterology` (registrations, covered by map_bees.md).
- `ProxyLepidopterology`, `ProxyLepidopterologyClient`, `ModelButterfly`, `RenderButterflyItem` (getIrregularWingYaw is used here but not read), `CommandButterfly`, `CommandButterflyKill` (the "other" pass).
- `GuiAlyzer` (overview, mutations and classification pages), `ItemInventoryAlyzer`, `ContainerAlyzer` (bee_housing or core).
- `TileLeaves` (the nursery: canNurse, setCaterpillar, the caterpillar's maturing and getCaterpillarDrop callers; tree_blocks).
- `IndividualLiving` (how the lifespan integer ages the individual in NBT; core).
- `PluginLepidopterology` (config spawnConstraint 100, entityConstraint 1000, allowPollination true; registerRecipes 105-137; registered entity and spawner).
- Where butterflyLoot and caterpillarLoot maps are filled (not in the read classes).

### core_blocks

# Core blocks slice (forustry, 1.7.10 NEW = forestry_1.7.10-4.2.16.64)

Read: BlockSoil, BlockResourceOre, BlockResourceStorage, BlockRegistryCore, BlockCoreType, BlockBase, BlockForustry, BlockRegistry, BlockForustryFluid, Fluids (enum and constants), LiquidRegistryHelper, PipetteContents (addTooltip only), TileForustry (core methods), MachineDefinition (core methods), WorldGenerator, WorldGenMinableMeta, ItemLiquidContainer, ItemPipette, ItemRegistryFluids, EnumContainerType, PluginFluids (createFluid, createBlock, doInit), PluginFood (mead containers), ItemForustry, Config (generateApatiteOre only).
Not read: FluidHelper, TankManager, FakeTankManager, AccessHandler, WorldGenBase, BlockType*, BlockCore, BlockStructure, IMachineProperties*, the analyzer and escritoire tile entities, Config defaults.

### Core blocks: Soil

- Class `BlockSoil` (BlockSoil.java:26-206). Three metas: 0 humus, 1 bog earth, 2 peat (map ids soil_humus, soil_bog_earth, soil_peat). Hardness 0.5 (ctor), tickRandomly true, creative tab forustry.
- Type and stage come from meta: `type = meta & 3`, `maturity = meta >> 2`. `getTypeFromMeta`: type 1 gives BOG_EARTH while maturity < 3, PEAT once maturity is 3; every other type (including 2) reads as HUMUS. So a placed soil_peat (meta 2) behaves as humus in NEW; the peat stage is meta 1 with maturity 3. Peat as a placed block: not found in NEW.
- Tick: `tickRate` returns 500 (func_149738_a). `updateTick` acts only on the server, by type.
- Humus wear: `updateTickHumus`: if `isEnrooted` (scan the 3x3 at y+1 for a log, sapling or IGrowable, stopping at the centre block) then `degradeSoil`: 1 chance in 140 per tick to add one grade (meta grade = meta >> 2, up to 3). At grade 3 the block becomes sand (Blocks.sand meta 0; a broken humus still drops dirt), otherwise the meta is written and neighbours are notified.
- Bog earth matures: `updateTickBogEarth`: if `isMoistened` (water or flowing water anywhere in the 5x5 at the same y) then `matureBog`: 1 chance in 13 per tick to add one maturity stage, stops at 3 (which reads as PEAT).
- Growth: `canSustainPlant` is true only for Crop and Plains plant types on HUMUS (meta type != 1); bog earth and peat sustain nothing.
- Drops (`getDrops`): humus gives dirt; bog earth gives itself (meta 1, the same meta as stored); peat gives the peat item plus dirt.
- Harvest levels (BlockRegistryCore): shovel level 0 for metas 0 and 1; peat has no level set (not found).
- Meta is the saved value (`getDamageValue` = meta & 3).

### Core blocks: Ores and generation

- Class `BlockResourceOre` (BlockResourceOre.java:20-94). Metas: 0 apatite, 2 tin (ResourceType ordinal; copper meta 1 is vanilla copper, not ported). Hardness 3.0, resistance 5.0, pickaxe harvest level 1 (BlockRegistryCore), creative tab forustry. Ore dict names oreApatite, oreTin.
- Apatite drops (`getDrops`, meta 0): fortuneModifier = nextInt(fortune + 2) - 1, clamped at 0; amount = (2 + nextInt(5)) * (fortuneModifier + 1); the apatite item in that amount (none if amount 0). Fortune 0 gives 2 to 6 items.
- Tin ore drops itself (meta 2), no fortune.
- Experience (`func_149690_a`): after the normal drop, meta 0 (apatite) drops 1 to 4 xp (nextInt in [1,4]); tin drops no xp.
- Generation (`WorldGenerator.generateWorld`, per chunk, on world generate): apatite only when `Config.generateApatiteOre` and nextFloat < 0.8; one vein attempt: x and z uniform in the chunk, y = nextInt(worldHeight - 72) + 56, vein size 36 (WorldGenMinableMeta). Tin: 18 attempts, y = nextInt(76) + 16, vein size 6, if `Config.generateTinOre`. Copper (meta 1) is also generated here but is out of this slice.
- Vein shape (`WorldGenMinableMeta.func_76484_a`): a capsule of `numberOfBlocks` steps along a random angle, each step a sphere of radius from nextDouble * size / 16; replaces only blocks equal to stone (Blocks.stone), meta set to the ore meta, flags 2. No biome test (not found); the apatite rule is the 80% chance and the y band only.

### Core blocks: Resource storage

- Class `BlockResourceStorage` (BlockResourceStorage.java:16-62). Metas: 0 apatite, 2 tin, 3 bronze (map ids block_apatite, block_tin, block_bronze). The enum also has copper (meta 1, vanilla copper block, not ported).
- Hardness 3.0, resistance 5.0, pickaxe harvest level 0. Drops itself, meta kept (`damageDropped` = meta). Ore dict names blockApatite, blockTin, blockBronze.
- Tin and bronze are shared: `rekkit_core::materials` (shared_with rekkit_core::materials on block_tin and block_bronze).

### Core blocks: Fluids

- Class `BlockForustryFluid` (BlockForustryFluid.java:29-190), one block per fluid from `Fluids.makeBlock()`. Registered in PluginFluids.createBlock as `forustry.fluid.<tag>`; the block exists only when the constant returns one (LEGACY_HONEY returns null: no block).
- Fluid objects (PluginFluids.createFluid): name = tag, density, viscosity, temperature from `Fluids`. Fluid density/viscosity default to 1000 for the ctor with only a colour (JUICE, LEGACY_HONEY).
- Table (NEW, Fluids.java): tag | density | viscosity | colour (RGB) | temperature K | flammable (flammability) | containers
  - ethanol | 790 | 1000 | 255,111,0 | 295 | yes (300) | bucket, can, capsule, refractory
  - biomass | 400 | 6560 | 100,132,41 | 295 | yes (100) | bucket, can, capsule, refractory
  - glass ("glass") | 2400 | 10000 | 164,164,164 | 1200 | flammable with 0 (a fire source) | bucket only
  - honey ("for.honey") | 1420 | 73600 | 255,196,35 | 295 | no | bucket, can, capsule, refractory
  - ice | 920 | 1000 | 175,242,255 | 265 | no | bucket, can, capsule, refractory
  - juice | 1000 | 1000 | 168,201,114 | 295 | no | bucket, can, capsule, refractory
  - milk | 1030 | 3000 | 255,255,255 | 295 | no | none (other container: vanilla milk bucket)
  - seedoil ("SeedOil") | 885 | 5000 | 255,255,168 | 295 | yes (2) | bucket, can, capsule, refractory
  - short mead ("short.mead") | 1000 | 1200 | 239,154,56 | 295 | no | bucket, can, capsule, refractory
  - mead ("mead") | 1000 | 1200 | 202,102,0 | 295 | no | bucket, can, capsule, refractory
  - legacy honey ("honey") | 1000 | 1000 | 255,196,35 | 295 | no | no block, no containers (feature only)
- Material: a fluid with temperature above 505 K (glass) uses the lava material (`getMaterial`); others use the water material.
- Fire (`updateTick`): a lava-material fluid spreads fire: up to 2 random steps up, a neighbouring flammable block lets a fire block be set. Any fluid with flammability > 0 near a fire source (isNearFire) and explosion size 4 * flammability / 300 > 1 places fire and explodes at that size: ethanol 4.0, biomass 1.33, seed oil (2) none.
- Displacement: `canDisplace` and `displaceIfPossible` refuse when the target material is a liquid (func_76224_d).
- Client: `randomDisplayTick` 1 in 10 drips a particle of the fluid colour below the block (client only).
- Entities: no entity code in this class (not found); the material and fire rules are the only effects.
- Stored state: none beyond the block meta of the fluid block (flow level); the fluid amount is the Forge fluid model.

### Core blocks: Containers

- Class `ItemLiquidContainer` (extends ItemForustry). Types `EnumContainerType`: GLASS, JAR, CAN, CAPSULE (name "waxCapsule"), REFRACTORY, BUCKET. Created by ItemRegistryFluids for each fluid and each type of `getContainerTypes()`, named type key + fluid key (can_ethanol, wax_capsule_ethanol, refractory_ethanol, bucket_ethanol). Each container holds 1000 mb (LiquidRegistryHelper default).
- Empties: `can_empty` (CAN), `wax_capsule_empty` (CAPSULE), `refractory_empty` (REFRACTORY), each an ItemLiquidContainer with no contents. Buckets empty to the vanilla bucket (setContainerItem). Registered with FluidContainerRegistry via LiquidRegistryHelper.
- Stack size: buckets 1 (ctor sets maxStack 1 on the bucket type); cans, capsules and refractory 64 (ItemForustry default).
- Right-click on a fluid block (func_77659_a, non-drink): the block's fluid is taken into a filled container of the same type (fluid of 1000 mb, or any amount for non-bucket types); the empty item is removed one, the filled one goes to the matching slot. Water and lava source blocks are read as 1000 mb of vanilla water and lava.
- Right-click with a filled BUCKET (contents not air) on a space: `tryPlaceLiquid` places the block at the face-adjacent position (only for BUCKET), replaces a liquid there (breakBlock with drop unless the material is a liquid of the same kind), returns the vanilla bucket. Non-bucket filled containers place nothing.
- Placement in the Nether (`hasNoSky` world, `field_76575_d`) for a fluid that is not lava: a flammable fluid (flammability > 0) explodes at 4 * flammability / 300 and the bucket is used; a non-flammable one fizzes and makes smoke and places nothing. Lava in the Nether places normally.
- Drinking: only containers with `setDrink`: honey and juice on CAN, CAPSULE and REFRACTORY (heal 2 food units, saturation 0.2, use 32 ticks, eaten when the player can eat). On finish the stack loses one item and gives nothing back (no empty container). Buckets never drink.
- Milk: no container of its own; the milk bucket is the vanilla one.
- Mead and short mead also get containers from PluginFood (beverage items with a vanilla glass bottle as the empty), so their beverage items are the food slice's, not ours.
- Colour: `getColor` tints layer 1 of the container by the fluid colour (value 0 gives white).
- Water and lava containers (can_water, can_lava, wax_capsule_water, refractory_water, refractory_lava, refractory_lava): WATER and LAVA constants have no container types in NEW (empty set), so these ids are 1.4.7 only (not found in NEW).

### Core blocks: Pipette

Owned by core_items (its contract ticket covers pipette); not in this slice's features or tickets. Described here because PipetteContents is in this slice's files.

- Class `ItemPipette` (ItemPipette.java:17-129). Max stack 1. `PipetteContents` keeps the fluid in the item NBT. Capacity 1000 mb (`getCapacity`).
- `fill`: an empty pipette takes min(amount, 1000); a filled one takes only the same fluid up to the capacity; returns the amount moved; writes NBT only when doFill.
- `drain`: takes up to maxDrain of the contents; when the amount reaches 0 the NBT is cleared and the damage reset.
- Tooltip: fluid localized name and "amount mb" (PipetteContents.addTooltip).

### Core blocks: Machine base

- `BlockBase<T>` (BlockBase.java:37-232) and `MachineDefinition` (MachineDefinition.java:28-191) are the base of every Forustry machine block (other slices give the machine logic). `BlockForustry` sets hardness 1.5 and the forustry creative tab.
- Facing: `TileForustry.orientation` (default WEST when the NBT has none, else the saved ordinal). `rotate(axis)` changes it only for UP or DOWN (`getRotation(axis)`), any other axis returns false. The wrench calls `BlockBase.rotateBlock` which hands to the definition's `rotateBlock`, which hands to the tile. `rotateAfterPlacement`: yaw * 4 / 360 + 0.5, & 3: 0 NORTH, 1 EAST, 2 SOUTH, 3 WEST (the player faces the machine).
- Setting a new orientation marks a network update, and neighbour and light updates at the block (setOrientation).
- Textures per side: `MachineDefinition.getIcon` remaps the side by orientation: WEST swaps 2<->4, 3<->5 and maps 0 to face 6 and 1 to face 7; EAST swaps 2<->5, 3<->4 (sides 0 and 1 map to 6 and 7); NORTH swaps 2<->3, 4<->5; SOUTH is the identity. `faceMap` from `setFaces`.
- Bounding box per definition (setBoundingBox); the block with a TESR is not opaque and does not render as a normal block (isOpaqueCube and renderAsNormalBlock are both !hasTESR); `getUseNeighborBrightness` is hasTESR.
- Activation (`onBlockActivated`): shift-click returns false (the block places normally). The access check: a usable player (TileUtil.isUsableByPlayer) only; a filled fluid item in hand (not an empty bucket) is handled by FluidHelper.handleRightClick when the tile is a fluid handler and the player may alter; else on the server the GUI opens when `allowsViewing`, otherwise the chat message "for.chat.accesslocked" with the owner name.
- Breaking (`breakBlock`, server only): an IInventory tile drops its inventory (InventoryUtil.dropInventory), TileForustry.onRemoval, and ISocketable sockets are dropped.
- Tick offset: `TileForustry.tickCount` starts at nextInt(256) and is incremented each tick; `updateOnInterval(n)` is tickCount % n == 0 (so each machine's interval fires at its own offset). Server ticks `updateServerSide`, client `updateClientSide`; a pending network update is sent after each tick.
- Access: `AccessHandler` (owner and shared rights) is on the tile; `onSwitchAccess` re-notifies neighbours when the mode changes to or from SHARED.
- Saved NBT (TileForustry.writeToNBT and readFromNBT): inventory, access handler, Orientation.
- Inventory sides: TileForustry forwards slot rules to the internal inventory adapter (canSlotAccept, isLocked, getAccessibleSlotsFromSide, canInsertItem, canExtractItem). Which sides give or take is the adapter's job (not read; each machine slice).
- Comparator: not found in these classes (BlockBase and TileForustry do not override getComparatorInputOverride); keep it out of the base.
- Energy and fluid sides: none in the base; each machine slice gives them.

### Core blocks: Analyzer and escritoire

Claimed by the workbenches slice (its contract ticket covers both ids); not built or contracted here.

- `BlockCoreType` enum (BlockCoreType.java:11-50): ANALYZER (meta 0, TileAnalyzer) and ESCRITOIRE (meta 1, TileEscritoire); both implement IMachinePropertiesTESR (the machine base, TESR path). The tile entities and GUIs are other slices.
- Block id `core` is registered by BlockRegistryCore (BlockCore, 7 lines, not read beyond the class).

### core_items

# Forustry part: core_items (items of the core registry, and their recipes)

Source: assets/decompiled/forestry_1.7.10-4.2.16.64 (NEW). Read: ItemRegistryCore, ItemForustry, ItemForustryTool, ItemAssemblyKit, ItemWrench, ItemScoop (not ours), ItemCraftingMaterial, ItemPipette, ItemArmorNaturalist, ItemElectronTube and EnumElectronTube, ItemOverlay, ItemFruit, ItemForustryFood, ItemForustryBonemeal, ItemCrated (not ours), PluginCore.FuelHandler. Not read: ItemResearchNote (outside the core items list) and the vial catalyst's use (no registration found in ItemRegistryCore). Numbers are from the Java read; the stack size default is the vanilla Item default of 64 where no setter is called.

Excluded here (other slices): circuit boards, soldering iron (core_blocks / workbenches), fluid containers (cans, buckets, wax capsules, refractory capsules), and the bee, butterfly and tree items.

Shared: tin and bronze ingots and the gears are the rekkit_core materials (`c:` tags); the fruits are also in the trees part (tree grafting and fruit drops live there).

### core_items: plain items

Plain items: content comes from gen_core_items.py, contracts from gen_contracts_core_items.py and _b. Stack 64, no durability, no use of their own in the Java read (ItemForustry is a bare Item with a creative tab):

- Compost (fertilizer_bio), apatite, tin ingot, bronze ingot, carton, broken bronze pickaxe and shovel (remnants), sturdy, hardened and impregnated casings, bronze, copper and tin gears, ash, mulch, iodine capsule, phosphor, impregnated stick, wood pulp, beeswax, refractory wax, mouldy wheat, decaying wheat.
- Registry names differ from ids: sturdyMachine, hardenedMachine, oakStick (impregnated stick), chipsets not here, craftingMaterial, thermionicTubes, fruits.
- Research note (ItemResearchNote) and catalyst vial: not read; follow-up.

### core_items: electron tubes

ItemElectronTube extends ItemOverlay: 13 metas (EnumElectronTube, in order copper, tin, bronze, iron, gold, diamond, obsidian, blaze, rubber, emerald, apatite, lapis, ender; blaze and ender have a secondary colour). Stack 64, not damageable (ItemOverlay isDamageable false). Tooltip (func_77624_a): lists the circuit layouts the tube solders (shift for detail) or the no-effect text. Creative list hides overlays marked secret. Solder effects: emerald is machine.upgrade speed 1, blaze speed 2, gold efficiency 1 (the solder table in core_items: recipes solder).

### core_items: crafting materials

ItemCraftingMaterial, 7 metas, not damageable, no repair, stack 64, subtypes: 0 pulsating dust, 1 pulsating mesh, 2 silk wisp, 3 woven silk, 4 dissipation charge, 5 ice shard, 6 scented paneling. Use is ingredient only (see recipes). Carpenter mesh row (100 time, pulsating dust x5) outputs an ender pearl as read; the mesh item id is 1. Mismatch noted in follow-ups.

### core_items: wrench

ItemWrench (harvest level "wrench" 0). Right-click (onItemUseFirst) calls the clicked block's rotateBlock with the clicked side; on success the player swings and the result is the server side only. canWrench returns true; wrenchUsed is empty. Stack 64.

### core_items: pipette

ItemPipette: stack 1 (setMaxStackSize 1), full 3D, shares NBT (getShareTag). Capacity 1000 mB (getCapacity). fill: an empty pipette takes up to 1000 mB of any fluid; a filled one refuses a different fluid and takes up to the space left; with doFill the NBT is written and damage set to 1. drain: gives up to maxDrain of the stored fluid; at 0 remaining, NBT cleared and damage set to 0. Tooltip shows the contents (PipetteContents.addTooltip). canPipette: true while not full.

### core_items: survivalist tools

- Bronze pickaxe and bronze shovel (ItemForustryTool): max durability 200, stack 1, dig speed 6.0 on tool-effective blocks (ForgeHooks.isToolEffective), else the vanilla speed; harvest level pickaxe 3 and shovel 3. Each block broken with hardness above 0 costs 1 durability (func_150894_a). Canharvest by ForgeHooks.canToolHarvestBlock. On break (PlayerDestroyItemEvent) the remnant (broken bronze pickaxe or shovel) drops at the player.
- Pickaxe kit and shovel kit (ItemAssemblyKit): stack 24, no durability. Right-click consumes one kit and drops a bronze pickaxe or shovel as an item entity at the player (server side). Recipes in core_items: recipes crafting and carpenter.
- Broken forms: plain items (see plain items).
- ItemScoop (apiculture tab, durability 10, dig speed 4.0) is the bees part's, not here.

### core_items: spectacles

ItemArmorNaturalist (registry naturalistHelmet): ArmorMaterial CLOTH, armour value 0, helmet slot (slot 0), max durability 100, stack 1, not repairable (func_82816_b_ false), colour render fixed white texture naturalist_armor_1. canSeePollination returns true only in the helmet slot (slot 0): the bees part reads it for pollination visibility.

### core_items: fertilizer compound

ItemForustryBonemeal (registry fertilizerCompound): on use (func_77648_a) calls ItemDye.applyBonemeal on the block; on success, on the server side plays effect 2005 at the block; consumes one (the vanilla bonemeal path). Otherwise falls back to the super use. Stack 64. Compost (fertilizer_bio) is not a bonemeal item: it is a fermenter fuel and a humus recipe ingredient.

### core_items: peat fuel

PluginCore.FuelHandler (furnace fuel, NEW): peat burns 2000 ticks; bituminous peat burns 4200 ticks; other items 0. Peat smelts to ash (core recipes). Bituminous peat is a crafting output (bees recipes, dust ash, peat, propolis, shaped). Both stack 64.

### core_items: fruits

ItemFruit extends ItemForustryFood (food heal 1, saturation 0.2, eat action): 7 metas (EnumFruit: cherry, walnut, chestnut, lemon, plum, dates, papaya), not damageable, stack 64, subtypes. Ore dictionary: cropCherry, cropWalnut, cropChestnut, cropLemon, cropPlum, cropDate, cropPapaya (EnumFruit.oreDict). Icons fruits/<name>.

### core_items: recipes crafting

Source map_core.md "Core recipes" (casings, gears, tools, kits, spectacles, wrench, compost, fertilizer, humus, bog earth, pipette, storage blocks, silk wisp string, engines, factory machine crafting), map_bees.md "Bee recipes" (shaped and shapeless), map_trees.md "Tree and farm recipes" NEW (planks, slabs, fences, stairs, fireproof planks, grafter, analyzer, arboreal chest), map_goods.md "Goods recipes" NEW (bags, letters, stamps, catalogue, mailbox, trade station, infuser). Folder: mods/forustry/content/data/forustry/horizon/recipe/. Farm recipes stay in the farm parts.

### core_items: recipes smelting

Furnace: apatite ore, tin ore, peat to ash (xp 0) (map_core.md); all logs to charcoal, xp 0.15 (map_trees.md). Copper ore and vanilla storage blocks noted only. Folder: horizon/recipe/.

### core_items: recipes squeezer

Folder mods/forustry/content/data/forustry/squeezer/. Core: apple and carrot to juice and mulch (mode settings), wheat seeds and potatoes to seed oil, phosphor x2 with cobblestone to 1600 mB lava, cactus to 500 mB water, snowball with ice shard x4 to 4000 mB ice. Trees: cherry, walnut, chestnut, lemon, plum, papaya, dates (time 10 to 70). Bees: honey from honeydew and honey drop, lava from phosphor with sand, red sand, dirt. Multipliers are mode settings: keep the keys.

### core_items: recipes carpenter

Folder mods/forustry/content/data/forustry/carpenter/. Core rows (map_core.md carpenter list: casings, wood pulp, paper, humus, bog earth, hardened casing, circuit boards, soldering iron, iodine and dissipation charges, carton, woven silk, kits, pulsating mesh), bees rows (beealyzer, scented paneling, candles, flutterlyzer), trees treealyzer row, goods rows (stamps, letters, crate packing and unpacking, wood crate, T2 backpacks).

### core_items: recipes fabricator

Folder mods/forustry/content/data/forustry/fabricator/ (fluid mB molten glass): 13 electron tubes (500 mB), stained glass 16 colours (4000 mB), clear glass from propolis (4000 mB), fireproof logs and planks (map_trees.md, 58 rows). Melting table in fabricator_smelting/: glass block 1000 mB at 1000, glass pane 375 at 1000, sand and red sand 1000 at 3000, sandstone 4000 at 4800.

### core_items: recipes moistener

Folder mods/forustry/content/data/forustry/moistener/: wheat to mouldy wheat (300 time), mouldy to decaying (600), decaying to mulch (900) from the factory preInit; seeds to mycelium (5000), cobblestone to mossy cobblestone (20000), stone brick to mossy stone brick (20000).

### core_items: recipes fermenter

Folder mods/forustry/content/data/forustry/fermenter/: saplings (6 metas), cactus, wheat, potato (2 x wheat yield), sugar cane, mushrooms to biomass (yield settings); bees honeydew row; map_trees sapling row. Fuels from preInit: compost value 48 cycles 250, fertilizer compound value 56 cycles 200 (mode settings).

### core_items: recipes still

Folder mods/forustry/content/data/forustry/still/: 10 mB biomass to 3 mB ethanol, 100 cycles (map_core.md); 10 mB short mead to 5 mB mead, 100 (map_bees.md). Legacy honey row only if the legacy fluid exists.

### core_items: recipes centrifuge

Folder mods/forustry/content/data/forustry/centrifuge/: the 15 comb rows of map_bees.md "Bee recipes" (time 20, propolis silky row time 5). Irradiated comb has no products.

### core_items: recipes solder

Folder mods/forustry/content/data/forustry/solder/: electron tube emerald to machine.upgrade speed 1, blaze to speed 2, gold to efficiency 1 (map_core.md). Farm solder rows stay in the farm parts.

## Open questions

- Carpenter pulsating mesh row outputs an ender pearl (map_core.md). Check the Java before the recipe ticket is built.
- Research note and catalyst vial: not read.
- Centrifuge: no row in map_core.md or the trees and goods maps; the comb table is map_bees.md only.

### engines

# Forustry engines slice (NEW = forestry_1.7.10-4.2.16.64)

Covers: the powered base (TilePowered), the engine base (TileEngine), the shared EnergyManager rules,
the Peat, Biogas, Clockwork and Electric engines, the Bio Generator (TileGenerator), the Electric engine's
circuits (CircuitElectric*), and the fuel tables they read. Registration is BlockEngineType (meta = ordinal).
All energy here is RF (Java numbers are RF unless marked EU). "Per tick" means per updateServerSide tick.
Read not read: the base TileBase/TileForustry tick and redstone helpers, mayBurn in TileEngine (64-66),
EnergyStorage clamping, GuiForustryTitled, TankManager, Circuit base class, ChipsetManager lookup, setSocket.

### Engines: BlockEngineType
- Enum of five, meta = ordinal, tile ident "forustry.<name>":
  - 0 ELECTRIC -> TileEngineElectric, "EngineTin", texture engine_tin_ (the Electrical Engine).
  - 1 PEAT -> TileEnginePeat, "EngineCopper", engine_copper_ (the Peat-fired Engine).
  - 2 BIOGAS -> TileEngineBiogas, "EngineBronze", engine_bronze_ (the Biogas Engine).
  - 3 GENERATOR -> TileGenerator, "Generator", generator_ (the Bio Generator). Its renderer is the default
    machine renderer; the other four use the default engine renderer.
  - 4 CLOCKWORK -> TileEngineClockwork, "EngineClockwork", engine_clock_ (the Clockwork Engine).

### Engines: TilePowered (powered base, shared with other powered machines)
- ctor(hintKey, maxTransfer, capacity): energyManager = EnergyManager(maxTransfer, capacity), then setReceiveOnly()
  (mode RECEIVE: the store takes RF from outside and other machines cannot pull it). ticksPerWorkCycle = 4.
  Hints: "powered.machine".
- Fields: WORK_TICK_INTERVAL = 5, workCounter, ticksPerWorkCycle, energyPerWorkCycle, speedMultiplier = 1.0,
  powerMultiplier = 1.0, noPowerTime.
- updateServerSide (runs on updateOnInterval(5), i.e. every 5 ticks), in order:
  1. disabled = isRedstoneActivated(); DISABLED_BY_REDSTONE error = disabled.
  2. If not disabled and hasWork():
     a. If workCounter < ticksPerWorkCycle: energyPerCycle = ceil(energyPerWorkCycle / ticksPerWorkCycle);
        consumed = store.consume (fails if stored < energyPerCycle). If consumed: NO_POWER cleared, workCounter++,
        noPowerTime = 0. Else noPowerTime++, and when noPowerTime > 4 NO_POWER error is set.
     b. If workCounter >= ticksPerWorkCycle and workCycle() returns true: workCounter = 0.
  Result: one work cycle = ticksPerWorkCycle intervals = 5 * ticksPerWorkCycle ticks (default 20 ticks). Energy per
  cycle is spread over those steps; the final step performs workCycle() in the same interval.
- hasWork() and workCycle() are abstract (the machine supplies them).
- applySpeedUpgrade(speedChange, powerChange): speedMultiplier += speedChange; powerMultiplier += powerChange;
  workCounter = 0.
- receiveEnergy(from, max, sim) -> store.receiveEnergy (RECEIVE mode accepts). canConnectEnergy -> store.canConnectEnergy (true).
- Not read: extractEnergy (delegates to the store, which refuses in RECEIVE mode), save/load NBT of the base.

### Engines: EnergyManager (shared rules for every engine and powered machine)

- Capacity and transfer written in this slice are the base numbers. Both are scaled by the mode's `energy.demand.modifier` (normal 1.5): 300000 / 450000 / 15000 / 150000 RF and 3000 RF a transfer in normal mode.

- setReceiveOnly(): mode = RECEIVE. canReceive() is true for RECEIVE and BOTH; canExtract is false in RECEIVE.
- consumeEnergyToDoWork(ticks, energy): perCycle = ceil(energy / ticks); fails if stored < perCycle; else subtracts it.
- sendEnergy(orientation, tile, amount, simulate): only if BlockUtil.isEnergyReceiverOrEngine(orientation.opposite, tile).
  extractable = store.extract(amount, simulate=true). If > 0: a tile implementing IEnergyReceiver gets
  receiveEnergy(opposite, extractable, simulate); a TileEngine gets its own manager's receiveEnergy(opposite, ...).
  Then store.extract(sent, simulate). Returns sent.
- sendEnergy(orientation, tile) = sendEnergy(orientation, tile, Integer.MAX_VALUE, false).
  canSendEnergy(orientation, tile) = sendEnergy(..., MAX, simulate=true) > 0.
- generateEnergy(n): store += n (clamped by the storage). drainEnergy(n): store -= n.

### Engines: TileEngine (engine base: Peat, Biogas, Clockwork, Electric)
- ctor(hintKey, maxHeat, maxEnergy): maxHeat set; energyManager = EnergyManager(2000, maxEnergy) receive-only, so the
  transfer limit is 2000 RF/t. Hints: "engine".
- Heat stage (TemperatureState.getState(heat, maxHeat)), with s = heat / maxHeat:
  s < 0.20 COOL; < 0.45 WARMED_UP; < 0.65 OPERATING_TEMPERATURE; < 0.85 RUNNING_HOT; < 1.0 OVERHEATING; else MELTING.
- Piston speed per stage (getPistonSpeed): COOL 0.03, WARMED_UP 0.04, OPERATING 0.05, RUNNING_HOT 0.06,
  OVERHEATING 0.07, MELTING 0.08, default 0.
- addHeat(i): heat += i, clamped to maxHeat. getHeatLevel = heat / maxHeat (double).
- updateServerSide, in this order:
  1. state = getTemperatureState(). If MELTING and heat > 0: forceCooldown = true. Else if forceCooldown and heat <= 0:
     forceCooldown = false. FORCED_COOLDOWN error = forceCooldown.
  2. enabledRedstone = isRedstoneActivated(); NO_REDSTONE error = not enabled.
  3. tile = neighbour at the facing offset (the engine's output face).
  4. newPiston = getPistonSpeed(); if changed, stored and a network update is sent.
  5. If stagePiston != 0 (a stroke is running): progress += pistonSpeedServer; sendEnergy(facing, tile) (RF pushed
     every stroke tick); if progress > 0.25 and stagePiston == 1: stagePiston = 2; else if progress >= 0.5:
     progress = 0, stagePiston = 0.
  6. Else if enabledRedstone and the facing tile is an energy receiver or engine: if canSendEnergy(facing, tile):
     stagePiston = 1, setActive(true), cantSendEnergyCountdown = 20. Else if active: countdown--; at <= 0 setActive(false).
  7. Else setActive(false).
  8. dissipateHeat(); generateHeat(); then burn() if mayBurn(), else store.drainEnergy(20).
- Abstract per subclass: dissipateHeat, generateHeat, mayBurn (base default not read; the Clockwork override is true),
  burn, isBurning, getGUINetworkData, sendGUINetworkData.
- Facing (rotation): rotateAfterPlacement(player, side): orientation = opposite of the side placed against. If the tile
  on that face is an energy receiver or engine, it becomes the facing; else the base rotation runs and rotate() picks
  the first of the next six directions (cyclic from the current facing) that holds a receiver or engine (facing kept
  if none). Right-click rotate(axis) calls rotate() and returns true. RF is pushed only out of the facing side.
- Sides that take: receiveEnergy from any side (canConnectEnergy true); the store is in RECEIVE mode, so no side can
  pull RF out. Sides that give: only the facing side, and only into an energy receiver or another engine.
- Fluids and items: none on the base; subclasses add them.
- Save (func_145841_b): energy store, "EngineHeat" (int heat), "EngineProgress" (float progress), "ForceCooldown" (bool).
- setActive(a) changes active and sends PacketActiveUpdate on the server only when it changes.

### Engines: Peat-fired Engine (TileEnginePeat, engine.copper)
- ctor: TileEngine("engine.copper", maxHeat 10000, maxEnergy 200000). ashForItem = 7500. Inventory 5 slots (InventoryEnginePeat).
- Slots (ContainerEnginePeat): 0 fuel input (SlotFiltered) at (44,46); 1 waste output (SlotOutput) at (98,35);
  2 at (98,53); 3 at (116,35); 4 at (116,53). Player inventory at (8,84).
- Fuel table (FuelManager.copperEngineFuel, PluginFactory 143-145):
  - peat: powerPerCycle 10 RF/t, burnDuration 5000 ticks.
  - bituminous peat: powerPerCycle 20 RF/t, burnDuration 6000 ticks.
  - Anything else: value 0 and duration 0 (not fuel).
- burn() each tick: currentOutput = 0.
  - If burnTime > 0: burnTime--; addAsh(1) (regardless of redstone). If redstone: currentOutput = fuel value of fuelItem
    (10 or 20), store += currentOutput. So RF/t is the table value, only while burning and redstone-on.
  - Else if redstone: fuelSlot = slot 0 if it holds a fuel, wasteSlot = first of slots 1..4 that is empty or holds ash
    under 64. If both exist: burnTime = totalBurnTime = burnDuration; if > 0: fuelItem = that item, one taken from slot 0.
    No free waste slot or no fuel: no burn starts.
- isBurning = mayBurn() and burnTime > 0.
- dissipateHeat: if heat <= 0 return 0. loss = 0; +1 if not burning; +1 if state is OVERHEATING or OPERATING_TEMPERATURE.
  heat -= loss.
- generateHeat: if burning: +1, and +1 more if store / maxStore > 0.5 (so 1 or 2 per tick). addHeat(that).
- addAsh(1): ashProduction += 1. When ashProduction >= 7500: put one ash (PluginCore ash) into the first free waste slot
  (empty: set; else count++) if one exists, then ashProduction = 0 and dumpStash(). If no free waste slot exists the
  ash is discarded but ashProduction still resets.
- dumpStash: moves one item into an adjacent pipe if one accepts it, else moves the stack into adjacent inventories.
- updateServerSide: super, then every 40 ticks dumpStash() and NO_FUEL = slot 0 has no fuel value.
- Gauge (GuiEnginePeat, drawn while isBurning): progress = burnTime * 12 / totalBurnTime (0 if total is 0). Draws
  drawTexturedModalRect(left + 45, top + 27 + 12 - progress, u 176, v 12 - progress, w 14, h progress + 2). This is a
  remaining-burn gauge: it shrinks from the top as the fuel burns out (a progress), not a store.
- Empty input: no burn, no RF, NO_FUEL error. Output full (all waste slots full with stacks): the next burn does not
  start; an ash that cannot be placed is lost. Store full: generateEnergy clamps (storage not read), burning continues and
  the RF is lost; heat still rises with the >50% rule.
- Save: "EngineFuelItem" (item registry name), "EngineFuelMeta", "EngineBurnTime", "EngineTotalTime", "AshProduction", plus the
  engine base save.

### Engines: Biogas Engine (TileEngineBiogas, engine.bronze)
- ctor: TileEngine("engine.bronze", maxHeat 10000, maxEnergy 300000). Inventory 1 slot (InventoryEngineBiogas), slot 0 at (143,40).
- Tanks (TankManager): fuelTank FilteredTank 10000 mB, accepts only bronzeEngineFuel fluids, mode DEFAULT (input and
  output); heatingTank FilteredTank 10000 mB, lava only, mode INPUT (accepts only from outside); burnTank StandardTank
  1000 mB, mode INTERNAL (no outside side). fill/canFill/drain/canDrain go through the TankManager by side.
- Fuel table (FuelManager.bronzeEngineFuel, PluginFactory 146-155): powerPerCycle RF/t, burnDuration ticks, dissipationMultiplier:
  - biomass: 50 RF/t, 2500 * setting("fuel.biomass.biogas") ticks (normal mode 0.75: 1875), 1.
  - water: 10 RF/t, 1000 ticks, 3.
  - milk: 10 RF/t, 10000 ticks, 3.
  - seed oil: 30 RF/t, 2500 ticks, 1.
  - honey: 20 RF/t, 2500 ticks, 1.
  - juice: 10 RF/t, 2500 ticks, 1.
- updateServerSide: super, then every 20 ticks: FluidHelper.drainContainers(tankManager). NO_HEAT = heat level <= 0.2 and
  heating tank empty. NO_FUEL = burnTank and fuelTank both empty.
- burn() each tick: currentOutput = 0. Runs only if redstone and (fuelTank >= 1000 mB or burnTank > 0). heatStage = heat / maxHeat.
  1. If heatStage > 0.25 and shutdown: shutdown(false). Else if shutdown and heatingTank has lava: addHeat(20) and drain 1 mB lava.
  2. If heatStage > 0.2: if burnTank has fluid: drained = burnTank.drain(1 mB); currentOutput = that fluid's powerPerCycle;
     store += currentOutput. Else: fuel = fuelTank.drain(1000 mB); burnTime = burnDuration of the fluid; fuel.amount = burnTime;
     burnTank.setCapacity(burnTime); burnTank.setFluid(fuel). So 1000 mB of fuel becomes burnDuration units of burn fluid.
  3. Else (heatStage <= 0.2): shutdown(true).
- isBurning = mayBurn() and burnTank has fluid.
- generateHeat (only if redstone and burnTank has fluid): heatStage >= 0.75: +3; > 0.24: +2; > 0.2: +1; else 0.
  heat += generate, NOT clamped to maxHeat (unlike addHeat; note the base addHeat clamp does not apply here).
- dissipateHeat: if heat <= 0 return 0. loss = 1; +1 if not burning; +1 if heatStage > 0.55. If fuelTank has fluid and it is in
  bronzeEngineFuel: loss *= dissipationMultiplier (water and milk 3, the rest 1). heat -= loss.
- Gauge (GuiEngineBiogas): temperature = getOperatingTemperatureScaled(16) = round(heat * 16 / (maxHeat * 0.2)), clamped to 16.
  If > 0: drawTexturedModalRect(left + 53, top + 47 + 16 - temperature, u 176, v 76 - temperature, w 4, h temperature).
  Grows up from the bottom; it is a heat gauge (a state, not a store). The fluid tanks are drawn by the base GUI (not read).
- Empty input: no fuel: NO_FUEL and no RF; heat dissipates with no generation. Output: none (no item output). Store full:
  generateEnergy clamps, burning continues.
- Save: "shutdown" (bool), tankManager (the three tanks), plus the engine base save.

### Engines: Clockwork Engine (TileEngineClockwork, no inventory, no GUI)
- ctor: TileEngine(null, maxHeat 300000, maxEnergy 10000). hintKey null. Store 10000 RF. getGui and getContainer return null.
- Constants: WIND_EXHAUSTION 0.05 (hunger), WIND_TENSION_BASE 0.5, WIND_DELAY 10 ticks, ENGINE_CLOCKWORK_HEAT_MAX 300000,
  ENGINE_CLOCKWORK_ENERGY_PER_CYCLE 2 (unused in code), ENGINE_CLOCKWORK_WIND_MAX 8.0 (declared; the code uses 8.5 for the cap
  and 8.05 for the hurt check).
- Winding: a right-click by a real player who is not sneaking, with an empty hand or with any item that does not fill or drain a tank.
  - If tension <= 0: tension = 0.5. Else if tension >= 8.5: no-op (return). Else tension += (8.5 - tension) / 8.5 * 0.5.
  - player hunger exhaustion += 0.05.
  - If tension > 8.05 (after the increase): player takes 6.0 damage (3 hearts) from damageSourceEngineClockwork "engine.clockwork".
  - tension = min(tension, 8.5). delay = 10 ticks. Network update.
- burn() each tick: heat = (int)(tension * 10000). If delay > 0: delay--. Else if isBurning (tension > 0): if tension > 0.01:
  tension *= 0.9995; else tension = 0. store += 2 * (int)tension. So RF/t = 2 * floor(tension): 16 RF/t at full wind (8.0 to 8.5),
  0 below 0.5. Full wind (8.5) runs down to 0.01 in about 13,500 ticks (~11 min); half-life about 1,390 ticks.
- isBurning = tension > 0. mayBurn = true. isRedstoneActivated = true (no redstone control).
- dissipateHeat = 0; generateHeat = 0 (heat is set from tension, not generated).
- getTemperatureState: state = getState((int)heat / 10000, 8.0); MELTING is reported as OVERHEATING, so forceCooldown never sets.
  Stage thresholds therefore run on tension / 8.
- getPistonSpeed: 0 while delay > 0; else round(tension / 8 * 0.08, 2 decimals). Max 0.08 at tension 8.
- Empty input: none; an unwound engine (tension 0) makes no RF and has no fuel error (no NO_FUEL code).
- Save: "Wound" (float tension) plus the engine base save. delay is not saved.

### Engines: Electrical Engine (TileEngineElectric, engine.tin)
- ctor: TileEngine("engine.tin", maxHeat 3000, maxEnergy 100000). Inventory 1 slot (InventoryEngineElectric, battery, slot 0 at (84,53)).
  Sockets: InventoryAdapter(1, "sockets") holds one electric circuit chip. If IC2 is present: ic2EnergySink = BasicSink(this,
  euStorage = 10 EU, tier 3). Without IC2 the sink is null and the engine does nothing (NO_ENERGY_NET).
- EuConfig defaults: euForCycle = 5 (EU drawn per burning tick), rfPerCycle = 20 (RF produced per burning tick), euStorage = 10 (EU sink capacity).
- Conversion: EU -> RF only. burn() each tick: currentOutput = 0. If redstone and sink.useEnergy(5 EU): currentOutput = 20 RF;
  store += 20. So 20 RF per 5 EU, 4 RF per EU. If the sink has less than 5 EU, nothing. No RF -> EU path exists in the Java.
- isBurning = mayBurn() and sink != null and sink.canUseEnergy(euForCycle).
- updateServerSide: if the sink is null: NO_ENERGY_NET and stop. Else: sink tick, then super (heat, piston, burn). If not
  forceCooldown: if slot 0 has an item, replenishFromBattery(0): if redstone, sink.discharge(slot 0, euForCycle * 3 = 15 EU).
  Every 80 ticks: NO_FUEL = not sink.canUseEnergy(euForCycle).
- dissipateHeat: if heat <= 0 return 0. loss = 0; +1 if not burning or redstone off; +1 if state is OVERHEATING or
  OPERATING_TEMPERATURE. heat -= loss.
- generateHeat: if redstone and burning: gain 1, and +1 more if store / maxStore > 0.5. addHeat(gain) (clamped to 3000).
- Circuits (changeEnergyConfig(eu, rf, storage)): euForCycle += eu; rfPerCycle += rf; euStorage += storage; sink.setCapacity(euStorage).
- Gauge (GuiEngineElectric): storageHeight = getStorageScaled(46) = min(46, (int)(sinkStored * 46) / sinkCapacity). Storage
  max = getStorageScaled(100). rated = EnumTankLevel.rateTankLevel(storageMax). drawHealthMeter(left + 74, top + 25, storageHeight, rated):
  u = 176 + rated.getLevelScaled(16), v = 46 - height, w 4, h = height, drawn from the bottom of a 46 px column. It is an EU
  store gauge (a store). The rating and getLevelScaled are not read.
- Empty input: no EU -> no burn, no RF, NO_FUEL (checked every 80 ticks). Output: none. Store full: generateEnergy clamps
  and the EU is still used, so the RF is lost; burning continues.
- Sides: EU in from any side via the sink (IC2 sink, side rules not read); RF out only from the facing side (base rule).
- Save: the sink's NBT (if IC2), the socket inventory, plus the engine base save. EuConfig is not saved: on load the socket
  circuit's onLoad re-applies its change.

### Engines: Bio Generator (TileGenerator, generator, BlockEngineType GENERATOR)
- ctor: resourceTank FilteredTank 10000 mB accepting only generatorFuel fluids (ethanol, biomass). Inventory 1 slot (slot 0 at (22,38), the
  container). If IC2 is present: ic2EnergySource = BasicSource(this, 30000 EU, tier 1). No RF at all.
- Fuel table (FuelManager.generatorFuel, PluginFluids 117-122): GeneratorFuel(fuelConsumed, eu per tick, rate ticks per mB):
  - ethanol: fuelConsumed 1 mB, eu = (int)(32 * setting("fuel.ethanol.generator")) EU/t (normal mode 0.75: 24), rate 4 (1 mB per 4 ticks).
  - biomass: fuelConsumed 1 mB, eu = (int)(8 * setting("fuel.biomass.generator")) EU/t (normal mode 0.75: 6), rate 1 (1 mB per tick).
  - The settings multipliers are not read.
- updateServerSide: every 20 ticks drainContainers. If the source is null: NO_ENERGY_NET and stop. Else: source tick; if the tank has
  fluid: fuel = generatorFuel[fluid]; if tank.canDrain(fuelConsumed) and source.freeCapacity >= fuel.eu: source.addEnergy(fuel.eu);
  tickCount++; if tickCount >= rate: tickCount = 0 and drain fuelConsumed.amount (1 mB). NO_FUEL = tank empty (checked every tick).
- isWorking = tank has fluid.
- Gauge (GuiGenerator): progress = getStoredScaled(49) = (int)(sourceStored * 49) / 30000. If > 0: drawTexturedModalRect(left + 108,
  top + 38, u 176, v 91, w progress, h 18). Grows left to right; it is an EU store gauge. The fluid bar is drawn by the base GUI (not read).
- Sides: EU out through the BasicSource (side rules not read); fluid in from outside through the tank (input only).
- Empty input: no fluid: no EU, NO_FUEL. Store full (free capacity below eu per tick): output stops, nothing is drained.
- Save: the source NBT (if IC2) and tankManager.

### Engines: Engine circuits (energy/circuits)
- CircuitElectricChange (base): fields euChange = 7, rfChange = 20. configureChange(eu, rf) sets them. isCircuitable(tile) is
  true only for TileEngineElectric. onInsertion(slot, tile): engine.changeEnergyConfig(euChange, rfChange, 2 * euChange).
  onLoad -> onInsertion. onRemoval: the negated change. onTick: nothing.
- Four Electric circuits, registered in PluginIC2 (158-161), all with circuit uid and limit set by setLimit (Circuit base not read):
  - electric.choke.1 = CircuitElectricChoke: eu -2, rf -10, limit 1.
  - electric.efficiency.1 = CircuitElectricEfficiency: eu -1, rf 0, limit 1.
  - electric.boost.1 = CircuitElectricBoost(limit 2, eu +7, rf +20).
  - electric.boost.2 = CircuitElectricBoost(limit 2, eu +15, rf +40).
- Effect on the Electrical Engine (base 5 EU, 20 RF, storage 10): boost.1 -> 12 EU, 40 RF/t, storage 24;
  boost.2 -> 20 EU, 60 RF/t, storage 40; choke -> 3 EU, 10 RF/t, storage 6; efficiency -> 4 EU, 20 RF/t, storage 8.
- Only the Electrical Engine accepts them. Which item carries each circuit in the socket (ChipsetManager) is not read.

### Engines: Fuel items (peat, bituminous peat)
- peat: fuel for the Peat-fired Engine (10 RF/t for 5000 ticks). bituminous_peat: 20 RF/t for 6000 ticks.
  Registered in PluginCore/coreItems (the Peat block and Bog are the trees slice).

### Engines: Open reads (not read by this slice)
- TileBase tick and redstone helper, mayBurn in TileEngine (64-66), EnergyStorage clamp, BasicSink/BasicSource
  IC2 side rules, TankManager/FluidHelper, GuiForustryTitled size and base fluid bars, EnumTankLevel,
  the Circuit base class and setLimit, ChipsetManager lookup, the settings in ForustryAPI.activeMode, save/load of TilePowered.

### farm_block

# farm_block: Forustry farm housing, gearbox, hatch, valve, control and controller

Sources (NEW = forestry_1.7.10-4.2.16.64, the only farm code read; line refs are NEW):
`forustry/farming/multiblock/` (FarmController, FarmHydrationManager, FarmFertilizerManager, FarmMultiblockSizeLimits, InventoryFarm, MultiblockLogicFarm), `forustry/farming/tiles/` (TileFarm, TileFarmPlain, TileFarmGearbox, TileFarmHatch, TileFarmValve, TileFarmControl), `forustry/farming/blocks/` (BlockFarm, BlockFarmType, BlockRegistryFarming), `forustry/farming/render/EnumFarmBlockTexture.java:15-108`, `forustry/farming/gui/` (ContainerFarm, GuiFarm, FarmLedger), `forustry/farming/FarmTarget.java:10-57`, `FarmHelper.java:14-40`, `forustry/api/farming/` (IFarmLogic, IFarmListener, IFarmInventory, ICrop, FarmDirection), `forustry/core/config/Config.java:50-51`.
Not read: `FakeFarmController` (proxy only), RectangularMultiblockControllerBase (base validation, half-unloaded handling), EnergyManager, TankManager, InventoryAdapter, FarmLogicArboreal (default logic body), `IFarmLogic` implementations (farm_logic-base), circuit boards (workbenches-circuit-boards), RenderFarmBlock/RenderFarmItem, the lang file.

Registry: one block class, BlockFarm, registered as `ffarm` (BlockRegistryFarming.java:9), six metadata values (BlockFarmType: BASIC 0, BAND 1, GEARBOX 2, HATCH 3, VALVE 4, CONTROL 5). The 11 surface textures are NBT, not ids (see the block textures heading). Hardness 1.0, pickaxe level 0 (BlockFarm.java:37-42).

Feature map (ids from map_trees.features.json): farm_basic, farm_band, farm_gearbox, farm_hatch, farm_valve, farm_control (blocks); farm_block_textures, farm_housing, farm_control_system, farm_gui (features); farm_multiblock (multiblocks, not features). Not this slice: farm_circuit_layouts (CircuitFarmLogic), farmables, farm_logic_* (farm_logic-base), planters and mushroom (other slices).

### farm_block: structure rules
Size and shape (FarmMultiblockSizeLimits.java:12-44): minimum 36 blocks; X 3..5; Z 3..5; Y exactly 4 (min 4, max 4). Layers from the bottom: y0, y1, y2 (the band layer), y3. The band layer is maxY - 1 (TileFarmPlain.java:10, which is y2 of a 4-high farm).

Block types allowed where (FarmController.java:169-204, plus the base class's own validity, not read):
- Gearbox: at least one TileFarmGearbox anywhere in the structure (isMachineWhole, line 181).
- Band layer (exterior level 2, y2 on the shell): only TileFarmPlain. Message `for.multiblock.farm.error.needPlainBand`.
- Interior (not on the shell): only TileFarmPlain. Interior is (X-2)*(Z-2)*2 blocks, so 2 for a 3x3 footprint, 18 for 5x5. Message `for.multiblock.farm.error.needPlainInterior`.
- Other exterior blocks (y0, y1, y3 on the shell): any TileFarm type: plain, gearbox, hatch, valve or control. No count limit is set in this code (the base class may add one, not read).
- Missing gearbox: message `for.multiblock.farm.error.needGearbox`, thrown after the base checks pass (super.isMachineWhole at line 171 runs first).
Messages are the lang keys above; their text is in the lang file (not read).

Forming (isMachineWhole succeeds): the base assembles the controller; each TileFarm gets onMachineAssembled (TileFarm.java:47-50, re-renders the block). TileFarmPlain also sets its own block metadata to 1 (band) when it sits on y2 (TileFarmPlain.java:8-14). Controller onBlockAdded (FarmController.java:146-155) adds any Listener's farm listener (the control block) and, for any Active component (gearbox, hatch), a random tick offset 0..255 for its update timing.

Breaking (onMachineDisassembled, FarmController.java:187-190): clears the cached targets. onBlockRemoved (158-167) removes the listener and the active component. TileFarmPlain.onMachineBroken sets its metadata back to 0 (TileFarmPlain.java:17-20). A farm block still holds its texture: BlockFarm.removedByPlayer drops one item per block (getDrops, BlockFarm.java:85-99), with metadata meta != 1 ? meta : 0 (so a band block drops farm_basic) and the tile's texture in the item NBT.

Placement: BlockFarm.func_149689_a (65-71) restores the texture from the placed stack's NBT when present; a stack with no NBT keeps BRICK_STONE.

Half unloaded: this farm adds no handling. onAssimilate and onAssimilated are empty (FarmController.java:207-212). The base class decides what happens when part of the structure unloads (not read).

Failed checks reach the player only as the validation messages above. While not assembled, the controller's internal inventory is FakeInventoryAdapter (FarmController.java:123-125) and the GUI reads nothing from it.

Redstone: BlockFarm.canConnectRedstone is true only for metadata 5, the control block (line 178-180).

### farm_block: block textures
EnumFarmBlockTexture (render/EnumFarmBlockTexture.java:15-108) has 11 values, ordinal = the value stored in NBT:

| ordinal | value | base item (block, meta) |
|---|---|---|
| 0 | BRICK_STONE (default) | stone brick (0) |
| 1 | BRICK_MOSSY | stone brick (1) |
| 2 | BRICK_CRACKED | stone brick (2) |
| 3 | BRICK | brick block |
| 4 | SANDSTONE_SMOOTH | sandstone (2) |
| 5 | SANDSTONE_CHISELED | sandstone (1) |
| 6 | BRICK_NETHER | nether brick block |
| 7 | BRICK_CHISELED | stone brick (3) |
| 8 | QUARTZ | quartz block (0) |
| 9 | QUARTZ_CHISELED | quartz block (1) |
| 10 | QUARTZ_LINES | quartz block (2) |

Storage: NBT int "FarmBlock" = ordinal, written to the item (BlockFarm.getDrops, creative list) and to the tile (TileFarm.java:75-78, read 69-72). Missing or out-of-range value reads as BRICK_STONE (getFromCompound, lines 98-107).

Faces shown. Base surface: the tile's base block's icon for the side (BlockFarm.func_149673_e, 157-166); the item shows the BRICK icon (func_149691_a 135-137). Overlay per type (getIcon, lines 59-83), drawn over the base:
- BASIC (plain housing): sides 0 and 1 (bottom, top) get `farm/top`; side 2 gets `farm/reverse`; sides 3, 4, 5 get `farm/plain`.
- BAND: `farm/band` on every side.
- GEARBOX: `farm/gears` on every side.
- HATCH: `farm/hatch` on every side.
- VALVE: `farm/valve` on every side.
- CONTROL: `farm/control` on every side.
Icon names are registered by registerIcons (lines 41-52).

Recipes (from map_trees.md, PluginFarming.registerRecipes 246-287, not read here): for each of the 11 textures, 5 registrations (55): basic "I#I","WCW" (# the texture's base item, W slabWood, C tin tube, I copper ingot); gearbox " # ","TTT" (# the basic farm block of that texture, T gearTin); hatch " # ","TDT" (T gearTin, D trapdoor); valve " # ","XTX" (T gearTin, X blockGlass); control " # ","XTX" (X gold tube, T redstone dust). Ingredients resolve through rekkit_core::materials and c: tags.

Creative list (BlockFarm.java:45-57): metadata 0, 2, 3, 4, 5 each with all 11 textures (55 stacks); metadata 1 is not listed.

Field rule (FarmHelper.bricks, lines 15-17): the farmland a farm works is one of stone brick, brick, sandstone, nether brick or quartz block (any meta). This is not the farm block's own texture.

### farm_block: controller work cycle
Who calls doWork: each TileFarmGearbox, once its work counter reaches 4 and its tick is a multiple of 5 (see gearbox energy). Each gearbox therefore runs its own clock; more gearboxes do more work.

FarmController.doWork (lines 396-458), in order:
1. farmWorkTicks++. If targets is empty or farmWorkTicks % 20 == 0, setUpFarmlandTargets (targets heading).
2. If pendingProduce is not empty: try to add the top stack to product slots 12..19 (tryAddPendingProduce: peek, add, pop on success). Error NO_SPACE_INVENTORY = not added. Return the result. Nothing else runs this call.
3. Fertilizer: maintainFertilizer (resources heading). If it returns false, error NO_FERTILIZER is set and doWork returns false.
4. If pendingCrops is not empty: cullCrop on the top crop with harvestProvider (the logic that found it). Return true and pop if culled, else false. Nothing else runs this call.
5. Otherwise, for each FarmDirection in order N, E, S, W:
   a. logic = farm logic on that side. Skip if null, or if any farm listener's cancelTask is true (the control block, redstone heading).
   b. collectWindfall(logic): logic.collect(); each stack goes to inventory.addProduce, then pendingProduce.push (even when addProduce reduced it to 0). didWork = true if any.
   c. If stage is HARVEST: harvested = harvestTargets(targets[side], logic) (first target that yields crops; one target per call). didWork = harvested non-empty (this overwrites b's flag). If non-empty: pendingCrops.addAll, harvestProvider = logic.
   d. If stage is CULTIVATE: cultivateTargets (cultivation heading).
   e. Stop the loop at the first side with didWork.
6. If stage is CULTIVATE, set errors: NO_FARMLAND if no target had extent > 0, NO_FERTILIZER if fertilizer for one step is short, NO_LIQUID_FARM if water for one step is short (values from the last cultivateTargets).
7. stage = stage.next() (CULTIVATE and HARVEST alternate on every call that reaches step 5, whether or not work was done). Return didWork.

Stage starts as CULTIVATE (FarmController.java:74). Stage enum lines 765-772.

Cull (cullCrop, lines 635-672), for the top pending crop:
1. Any listener's beforeCropHarvest returns true: return true (crop is dropped from the queue, nothing harvested).
2. Fertilizer for the provider's fertilizer consumption: if not available, NO_FERTILIZER set, return false.
3. Water: waterConsumption = provider.getWaterConsumption(hydrationModifier), as a water FluidStack. If the amount is above 0 and the resource tank cannot drain it, NO_LIQUID_FARM set, return false.
4. harvested = crop.harvest(). If null, log "Failed to harvest crop", return true (crop dropped, nothing used).
5. Remove fertilizer and water, afterCropHarvest to listeners, stowHarvest(harvested, pendingProduce). Return true.

### farm_block: targets and extents

Controller coords are the centre of the multiblock, (min + max) / 2 on each axis rounded down, so y is the lowest layer + 1: the ground is searched from 3 above to 2 below the lowest layer. The windfall box uses the same centre. In a harvest step a side's windfall does not count as work: only found crops end the turn.

setUpFarmlandTargets (FarmController.java:460-469):
- targetStart = controller coords (getCoords); min and max coords from the base.
- sizeNS = |maxZ - minZ| + 1; sizeEW = |maxX - minX| + 1.
- allowedExtent = max(sizeNS, sizeEW) * Config.farmSize + 1, with Config.farmSize = 2 (Config.java:50). A 3x3 farm gives 7; a 5x5 gives 11.
- createTargets, then setExtents.

createTargets (471-511), for each side:
- farmWidth = sizeNS for E and W, sizeEW for N and S.
- targetMaxLimit = allowedExtent + farmWidth.
- layoutDirection = getLayoutDirection(side): N to W, W to S, S to E, E to N (91-104).
- corner = FarmHelper.getFarmMultiblockCorner(world, targetStart, side, layout) (FarmHelper.java:25-39: walk from start along side while the tile is an IFarmComponent, step back once, then walk along the opposite of layout the same way, step back once).
- firstGround = getGroundPosition(corner + side): test y offsets +2, +1, 0, -1, -2, -3 (lines 514-520) for a block in FarmHelper.bricks; the first hit is the ground Y. None: the side gets no list (the map keeps any old list for that side; see notes).
- For i in 0..allowedExtent: corner = corner + side; the ground block at (x, groundY, z) must be a brick block, else stop. limit = targetMaxLimit, or targetMaxLimit - i - 1 when Config.squareFarms is false (squareFarms = false, Config.java:51, so the default is the shrinking, triangular layout). Add FarmTarget(corner, layout, limit).

setExtents (535-545): for each non-empty list, groundPosition = getGroundPosition(list[0].start). Each target's setExtentAndYOffset (FarmTarget.java:39-56): if groundPosition is null, extent 0. Else extent counts up from 0 while the platform block at position (step by side's direction) is a brick block, up to limit; yOffset = groundY + 1 - start.y.

Caching: targets (per side, FarmTarget list), allowedExtent, and the biome (cachedBiome, set once on first use, getBiome 131-138; never cleared in this code) are cached on the controller. Targets are rebuilt every 20 doWork calls and when empty; cleared on disassembly. Extents are only recomputed with the targets.

### farm_block: resources and hydration
Per step costs come from the farm logic: fertilizerConsumption = logic.getFertilizerConsumption(), waterConsumption = logic.getWaterConsumption(hydrationModifier) in mB (for the Watered base, 5 fertilizer and 20 x hydrationModifier water; map_trees.md, FarmLogicWatered.java:33-40). One cultivated target or one culled crop costs those amounts once. Crop harvests consume the same cost (cullCrop).

Fertilizer (FarmFertilizerManager, lines 11-63):
- storedFertilizer is a point store. fertilizerValue = the setting farms.fertilizer.value (default is FARM_FERTILIZER_VALUE = 2000; a negative setting means unlimited).
- maintainFertilizer, called at doWork step 3: if stored <= 200: if fertilizerValue < 0, stored += 2000; else if inventory.useFertilizer() (takes one item from slot 20; fails if it is not fertilizer), stored += fertilizerValue. Returns stored > 0.
- hasFertilizer(n): fertilizerValue < 0 or stored >= n. removeFertilizer(n): if fertilizerValue >= 0, stored -= n, floor 0.
- getStoredFertilizerScaled(scale) = 0 if stored is 0, else stored * scale / (fertilizerValue + 200) (lines 51-53). The GUI calls it with 16.
- Saved: "StoredFertilizer".

Hydration (FarmHydrationManager, lines 15-95), updated every controller tick by updateServer (FarmController.java:215-216), state "HydrationDelay" and "TicksSinceRainfall" saved:
- Each tick: if it is not raining, or the biome cannot rain or snow: hydrationDelay = 100 and ticksSinceRainfall += 1 (saturating at Integer.MAX_VALUE). Else if hydrationDelay > 0: hydrationDelay -= 1. Else: ticksSinceRainfall = 0.
- So ticksSinceRainfall resets only after 100 consecutive rain ticks, and grows while dry.
- tempMod = max(exact temperature, 0.8).
- humidMod = min(1 / exact humidity, 2.0).
- rainMod = ticksSinceRainfall / 24000, clamped to [0.5, 15.0].
- hydrationModifier = tempMod * humidMod * rainMod (line 41-43).
- drought (days, shown in the GUI) = round(ticksSinceRainfall / 24000 * 10) / 10.

Water: resourceTank is FilteredTank(10000 mB, WATER) (FarmController.java:108). hasLiquid(fluid) is resourceTank.canDrain(fluid); removeLiquid drains that amount (lines 680-687). Water enters only through a valve (valve heading) and the can slot (inventory heading).

### farm_block: gearbox energy
TileFarmGearbox (TileFarmGearbox.java:10-94): energyManager = EnergyManager(200, 10000) (constructor argument meaning not read; check in engines-powered-base). Constants: WORK_CYCLES = 4, ENERGY_PER_OPERATION = 50.
Each server tick (updateServer with its offset tick):
1. If stored energy is 0, nothing happens.
2. If activationDelay > 0: activationDelay -= 1. (Only counted down while energy is present.)
3. Else: if workCounter < 4 and consumeEnergyToDoWork(4, 200) succeeds: workCounter += 1. Each increment costs 200 / 4 = 50. Energy is taken once per increment, so a failed attempt does not refund or re-spend it.
4. If workCounter >= 4 and tick % 5 == 0: doWork. Success: workCounter = 0, previousDelays = 0. Failure: activationDelay = min(10 * previousDelays, 120), previousDelays += 1, workCounter stays 4.
So a successful farm step costs 200 energy per gearbox (4 x 50), and failed steps back off 0, 10, 20 ... 120 ticks.

Controller power check (FarmController.java:221-240): hasPower = any gearbox has stored energy > 0. If none: noPowerTime counts up; on the 6th consecutive controller tick without power, error NO_POWER is set. Any power clears it at once.

Energy interface: receiveEnergy, extractEnergy, getEnergyStored, getMaxEnergyStored, canConnectEnergy all delegate to the energyManager for any side (lines 72-94). Any side may connect.

### farm_block: inventory and sides
InventoryFarm (InventoryFarm.java:24-223), 22 slots, one per farm controller:
- 0..5 resources (6): accepted if any farm logic accepts it as a resource (isAcceptedResource). Shown as SlotFiltered.
- 6..11 germlings (6): accepted if any logic accepts it as a germling. SlotFiltered.
- 12..19 products (8): not accepted from outside (canSlotAccept false). Extract allowed from any side only for 12..19 (canExtractItem, lines 68-70). SlotOutput.
- 20 fertilizer (1): accepted only if it is PluginCore.items.fertilizerCompound (IC2 fertilizer is not used: other-mod compat is out of scope). SlotFiltered.
- 21 can (1): accepted if the fluid in the container is accepted by the controller's tank. Every 20 controller ticks, drainCan fills the tank from the can (FluidHelper.drainContainers).
Slot ranges are checked with SlotUtil.isSlotInRange in canSlotAccept (lines 52-65). The side argument is ignored.

Adding produce from a windfall (addProduce, 168-182): germlings first, then resources, then products; any remainder is lost (the return is not checked).
Adding harvest (stowHarvest, 184-197): germlings first, then products; remainder goes to pendingProduce (the queue doWork retries). So windfall also tries resources, harvests do not.
tryAddPendingProduce (199-208): InventoryUtil.tryAddStack into products, all-or-nothing, pop on success.
plantGermling (156-166): the first germling stack that the farmable accepts and plants; one item consumed.
useFertilizer (210-222): one fertilizer item from slot 20.

Sides of the tile types (inherit the controller's inventory through TileFarm.getInternalInventory, lines 59-61):
- Plain, gearbox, valve, control: allowsAutomation false (TileFarm.java:64-66). Pipes and automation cannot use them.
- Hatch: allowsAutomation true (TileFarmHatch.java:33-35). Insertion as the slot rules above; extraction from 12..19 on any side.

Tank (valve heading): the controller's tankManager holds the one water tank. The valve exposes fill, drain (by fluid or by amount), canFill, canDrain and tank info from every side (TileFarmValve.java:12-39).

### farm_block: hatch and valve
TileFarmHatch (TileFarmHatch.java:22-59): the block that moves products out. Every 40 server ticks (on its tick offset):
1. productInventory = controller's product slots 12..19.
2. moveOneItemToPipe(productInventory, tileCache, [DOWN]): one item to a pipe below.
3. If no pipe took one: moveItemStack to the adjacent inventories from AdjacentInventoryCache, filtered to tiles that are not TileFarm and sit lower than the hatch (line 28).
No product is moved when none of these accept it.
Hatch is an Active component (gearbox and hatch get the 0..255 offset).

TileFarmValve (TileFarmValve.java:11-40): the fluid connection. It has no logic of its own; every fill, drain and tank query goes to the controller's tankManager (the 10000 mB water tank, from any side).

### farm_block: control block and redstone
TileFarmControl (TileFarmControl.java:12-41): a TileFarm that is an IFarmComponent.Listener. Its ControlFarmListener.cancelTask (27-32) returns true for a side's cycle when redstone reaches the control block from the neighbour on that side, or from the neighbour above or below. Redstone at the top or bottom therefore cancels all four sides; redstone at the side cancels only that side.
Check (34-39): the neighbour position on that side; world.func_72878_l (strong power) or func_72879_k (weak power) from that neighbour > 0.
Cancelled sides are skipped in doWork step 5a, before windfall too.
canConnectRedstone is true only for the control block (BlockFarm.java:178-180).

### farm_block: circuit socket
One socket (sockets: InventoryAdapter(1, "sockets")), CircuitSocketType FARM (getSocketType). Accepts a circuit board or nothing (setSocket, FarmController.java:730-748): removal calls chipset.onRemoval(this) for the old one; the stack is stored; refreshFarmLogics runs; insertion calls chipset.onInsertion(this) for the new one.
refreshFarmLogics (326-338): every side is reset to FarmLogicArboreal (resetFarmLogic, 710-712), then the board in slot 0 gets onLoad(this). The logic each side ends up with is the circuit's (farm_logic-base and workbenches-circuit-boards own the layouts). setFarmLogic(direction, null) throws NullPointerException (701-707).
readFromNBT calls refreshFarmLogics too (line 272).

### farm_block: gauges and GUI
GuiFarm (GuiFarm.java:13-44): texture `textures/gui/mfarm.png`, xSize 216, ySize 220. Player inventory offset (28, 138) (ContainerFarm line 13).
Widgets, in the GUI's own coordinates:
- Water tank gauge: TankWidget at (15, 19), overlay origin (216, 18), reads the controller's tank 0.
- Circuit socket: SocketWidget at (69, 40), tile slot 0.
- Four logic icons: FarmLogicSlot N at (69, 22), S at (69, 58), W at (51, 40), E at (87, 40). Each shows the side's logic icon with its name in a tooltip.
Fertilizer gauge (func_146976_a, lines 36-44): drawn at x = guiLeft + 81, y = guiTop + 94 + 17 - f, 4 px wide, f px tall, f = getStoredFertilizerScaled(16) (0..16), grows upward. Source in the GUI texture: u = 216, v = 17 - f.
Ledgers: ClimateLedger (controller climate: temperature and humidity) and FarmLedger (FarmLedger.java:19-46): hydration header, then heat %, humidity %, rainfall % with drought days in brackets, and overall %, all from the hydration manager's getters (heat = tempMod, humidity = humidMod, rainfall = rainMod, overall = hydrationModifier). The ledger shows only when fully open.

Slots (ContainerFarm.java:12-41, slot x, y in the GUI):
- 0..5 resources: x 123 and 141, y 22, 40, 58 (2 columns, 3 rows).
- 6..11 germlings: x 164 and 182, y 22, 40, 58.
- 12..15 products: x 123 and 141, y 86, 104.
- 16..19 products: x 164 and 182, y 86, 104.
- 20 fertilizer: (63, 95).
- 21 can: (15, 95).
Container update sends the tile's state to the crafters (func_75142_b).

### farm_block: persistence
Controller NBT (writeToNBT, FarmController.java:255-273): sockets, hydration ("HydrationDelay", "TicksSinceRainfall"), tank, fertilizer ("StoredFertilizer"), inventory. On read, refreshFarmLogics runs.
Tile NBT: TileFarm.func_145841_b writes the texture ("FarmBlock"), func_145839_a reads it back. Gearbox state (energy, activationDelay, previousDelays, workCounter) is in TileFarmGearbox's own NBT (lines 23-36, not read here).
Not saved: farmWorkTicks, stage, pendingCrops, pendingProduce, harvestProvider, noPowerTime, cachedBiome, targets (rebuilt on demand), farmActiveComponents offsets.

### farm_block: errors
Error states (set on the controller's error logic):
- NO_POWER: 6 consecutive controller ticks with no gearbox energy.
- NO_SPACE_INVENTORY: a pending product cannot enter slots 12..19.
- NO_FERTILIZER: no fertilizer store and no fertilizer item (doWork 3), or fertilizer short for a crop cull, or short for a cultivation step in CULTIVATE.
- NO_FARMLAND: CULTIVATE finished with no target of extent > 0 on any side.
- NO_LIQUID_FARM: water short for a cultivation step (CULTIVATE) or for a cull.
Validation messages (structure heading) are not errors; they are assembly failures.

### farm_logic

# forustry: farm_logic slice

Source: forustry 1.7.10 4.2.16.64 (NEW): `forustry/farming/logic/*` (39 classes), `forustry/farming/circuits/CircuitFarmLogic.java`,
`forustry/plugins/PluginFarming.java` (preInit 78-116, doInit 124-146, registerRecipes 246-287), `forustry/plugins/compat/PluginIC2.java`
(preInit rubber circuit line 139, registerRecipes 254-285), `forustry/plugins/compat/PluginExtraUtilities.java` (doInit 43-51), `forustry/farming/FarmHelper.java`.
The controller (`farm_block`) owns the housing, the farm tile and the farm's circuit slots; this slice owns what each logic plants, harvests and collects.

Trait the logics implement (`farm_block-controller`, mods/forustry/src/farm/controller.rs): `name`, `icon`, `sprite_sheet`, `fertilizer_consumption`,
`water_consumption(hydration)`, `accepts_resource`, `accepts_germling`, `accepts_windfall`, `set_manual`, `cultivate(x,y,z,dir,extent) -> bool`,
`harvest(x,y,z,dir,extent) -> Option<Vec<Crop>>` (None = the logic does not harvest), `collect() -> Option<Vec<ItemStack>>`. Java names: IFarmLogic.

### farm_logic: base
FarmLogic (abstract, FarmLogic.java:21-107). Fields: `housing` (IFarmHousing), `isManual`. `setManual(flag)` returns self.
`translateWithOffset(x,y,z,dir,step)` = housing position + dir.forge_vector * step. `setBlock` = world set with flag 3 (notify and send).
`isAirBlock` = material air. `isWaterSourceBlock` = water block at meta 0 (source, not flowing).
`collectEntityItems(toWorldHeight)`: the box is housing coords + offset to coords + offset + area; the top is the housing area top, or the world
height when `toWorldHeight` is true. Every EntityItem in the box that is not dead and is an accepted germling or windfall is copied and killed.
Used by Crops (`collect`, false), Arboreal (true) and the soil logics via `collect`.
Circuit side (CircuitFarmLogic.java:8-68): a board slot `i` writes `FarmDirection.values()[i]`; the logic is built with `new(housing)`,
then `setManual(isManual)`. Removal resets that slot. Board limit 4 (`setLimit(4)`). Circuits are `isCircuitable` only on IFarmHousing tiles.
Per logic the code path is `cultivate` (plant and maintain soil, water, crops), `harvest` (returns crops to break) and `collect` (returns items).
Abstract `isAcceptedWindfall` is the only accept method every logic must have; the others default to false in the logics that do not use them.

### farm_logic: soil and water
FarmLogicWatered (abstract, FarmLogicWatered.java:20-176). Fields: `ground` (the soil item), `resource` (the item the soil is made from), `produce`.
Constants: fertilizer 5, water `(int)(20 * hydration)`. `isAcceptedGround(stack)` = identical item to `ground` (Crops and Peat override it).
`cultivate(x,y,z,dir,extent)` = `maintainSoil` ? true : (not manual and `maintainWater` ? true : `maintainCrops(x, y+1, z)`).
`maintainSoil` (per i in 0..extent, position p = translate(x,y,z,i)): if the soil at p is not accepted ground and the housing has 1 resource, and the block
under p is in `FarmHelper.bricks`: if the block at p is not air and not replaceable, its drops go to `produce`, p becomes air and `trySetSoil(p)` returns;
otherwise, when not manual and p is not a water source, `trySetWater(p)` succeeds or `trySetSoil(p)` returns. If the block under p is not a brick the loop breaks.
`maintainWater(extent)`: per i, stop when the block under p is not a brick; `trySetWater(p)` returns true on success.
`trySetSoil(p)`: needs 1 `resource` in the farm inventory; sets `ground` (block and meta) at p; removes the resource.
`trySetWater(p)`: fails if p is a water source or `canPlaceWater` is false, or the housing has no 1000 mB water. Else drops go to `produce`, p becomes water source (meta 0), 1000 mB removed.
`canPlaceWater(p)`: false if any water source lies in the 5x5 square around p at the same height, or if any of the 3 cross tiles along x or along z (p +-1) is air.
Brick platform list (FarmHelper.java:15-17): brick_block, stonebrick, sandstone, nether_brick, quartz_block.

FarmLogicHomogeneous (abstract, FarmLogicHomogeneous.java:17-103). Fields: `resource`, `soilBlock`, `germlings` (list of IFarmable, copied in the ctor), `produce`.
`isAcceptedSoil(stack)` = identical to `soilBlock` (Arboreal overrides it). `isAcceptedGermling` = any germling accepts it. `isAcceptedWindfall` = any germling accepts it as windfall.
`cultivate(x,y,z,dir,extent)` = `maintainSoil(x, y, z)` ? true : `maintainGermlings(x, y+1, z, dir, extent)` (abstract, per logic).
`maintainSoil(x, yGround, z, dir, extent)`: returns false unless the housing has 1 `resource`. Per i: if the block at p is a brick, stop. If the soil at p is not the accepted soil: if the block under p is a brick, `produce` gets p's drops, p becomes `soilBlock` (block and meta), 1 resource removed, return true; otherwise stop the loop. Accepted soil lets the loop move on.

FarmLogicCrops (abstract, FarmLogicCrops.java:18-108, extends Watered). Ctor: `resource` = dirt (block field_150346_d), `ground` = farmland (field_150458_ak, meta 0), `seeds` = the list.
`isAcceptedGround` = Watered's or farmland (any meta, wildcard 32767). `isAcceptedGermling` / `isAcceptedWindfall` = any seed accepts it.
`collect()`: returns `produce`, then `produce = collectEntityItems(false)` (box stops at the farm area top, not the world).
`maintainCrops(x, y, z, dir, extent)`: per i, p = translate; if p is air or replaceable and the block under p is the ground item with meta > 0 (moist farmland), return `trySetCrop(p)`. Otherwise false.
`trySetCrop(p)`: the first seed whose `housing.plantGermling` succeeds.
`harvest(x,y,z,dir,extent)`: a Stack of crops; per i, p = translate(x, y+1, z, i), for each seed, `getCropAt(p)` non-null is pushed. Returns the stack.

FarmLogicGourd and the non-watered logics are listed in their own headings below.

### farm_logic: crop and farmable types
Crop (abstract, Crop.java:10-39): fields `world`, `position`. `harvest()` = null if not `isCrop(position)`, else `harvestBlock(position)`.
CropBlock (CropBlock.java:10-37): `block` and `meta`. isCrop = block equals and meta equals. harvestBlock = the block's drops at meta, destroy effect, block set to air (flag 2 via removal).
CropRubber (CropRubber.java:12-25, extends CropBlock): harvestBlock returns one IC2 resin (copy), destroy effect, and sets the block to `meta + 6` (drained, flag 2). The block stays.
CropPeat (CropPeat.java:15-40): isCrop = block is BlockSoil and its type from meta is PEAT. harvestBlock returns one Forustry peat item and sets the block to dirt (meta 0, flag 2).
CropFruit (CropFruit.java:13-49): isCrop = tile is IFruitBearer, `hasFruit()` and ripeness >= 0.9. harvestBlock = `pickFruit(null)` from the tile, with a LEAF FX signal.
CropBasicFruit (CropBasicFruit.java:10-37): block and meta; isCrop = block equals and meta equals `matureMeta`. harvestBlock = drops of block at meta, destroy effect, then the block is re-placed at meta 0 (flag 2) — it replants, it does not vanish.

Farmable (IFarmable; the ones the logics use, all in forustry/farming/logic):
- FarmableGenericSapling(sapling block, saplingMeta or -1 for any, windfall...): isSaplingAt = block equals the sapling (meta equals unless -1; air is false).
  getCropAt = if the block at p is wood (`block.isWood`), CropBlock(block, meta). isGermling = sapling item (meta equals unless -1). plantSaplingAt = item use on (x, y-1, z) from the top face.
- FarmableVanillaSapling (ctor: sapling block, meta -1, windfall apple and cocoa beans meta 3). plantSaplingAt: if Arboriculture is enabled, `TreeManager.treeRoot.plantSapling` with the tree's genetic equivalent, else item use.
- FarmableGE: sapling_ge block (Arboriculture). isGermling = any tree species genome (`TreeGenome.getSpecies` non-null). getCropAt = wood as above. plantSaplingAt = item use on y-1.
- FarmableVanillaMushroom (extends GenericSapling): getCropAt = the big brown or red mushroom block (CropBlock at its meta). isGermling = the small mushroom item. plantSaplingAt = places Forustry's `mushroom` block (meta 1 for red, 0 for brown) at p (flag 3); it grows into the big block.
- FarmableGenericCrop(seed ItemStack, block, mature meta, windfall...): getCropAt = block at p equals and meta == mature → CropBlock. isGermling = seed item and meta (meta exact when seed meta >= 0). plantSaplingAt = item use on (x, y-1, z). isWindfall = listed items.
- FarmableStacked(block, matureHeight, matureMeta): getCropAt = the block at (x, y + matureHeight-1, z) is the block → CropBlock(meta matureMeta) at that top. isGermling = same block item. plantSaplingAt = block set at p (meta 0, flag 2).
- FarmableGourd(seed, stem, fruit): getCropAt = p is not air, p's block is the fruit block and its meta equals the fruit meta → CropBlock(fruit block). isGermling = seed (ItemStack equal). plantSaplingAt = stem block set at p (flag 2). No windfall.
- FarmableBasicFruit(block, matureMeta): getCropAt = block at p equals and meta == matureMeta → CropBasicFruit. isGermling = block item. plantSaplingAt = block set at p (meta 0). No windfall.
- FarmableCocoa: block = cocoa plant (field_150375_by). getCropAt = block is cocoa and `getMaturityPod(meta) >= 2` → CropBlock. isGermling = cocoa beans with meta 3. plantSaplingAt = BlockUtil.tryPlantPot (cocoa plant on a jungle log side).

The lists (PluginFarming.preInit 80-110; these are the registry `Farmables.farmables`, keyed by the farm name):
- farmArboreal: FarmableVanillaSapling, then FarmableGE if Arboriculture is enabled. IC2 adds the rubber sapling via IMC `add-farmable-sapling` (PluginIC2 registerRecipes 254-259) with resin as windfall.
- farmOrchard: FarmableBasicFruit(wheat, 7), FarmableBasicFruit(potatoes, 7), FarmableBasicFruit(carrots, 7). IC2 crop adds FarmableBasicIC2Crop (IC2 crops are out, see open questions).
- farmShroom: FarmableVanillaMushroom(red_mushroom, 0), FarmableVanillaMushroom(brown_mushroom, 0).
- farmWheat: FarmableGenericCrop(wheat_seeds, wheat, 7).
- farmGourd: FarmableGourd(pumpkin_seeds, pumpkin_stem, pumpkin), FarmableGourd(melon_seeds, melon_stem, melon_block).
- farmInfernal: FarmableGenericCrop(nether_wart item, nether_wart block, 3).
- farmPoales: FarmableStacked(reeds, 3, 0).
- farmSucculentes: FarmableStacked(cactus, 3, 0).
- farmVegetables: FarmableGenericCrop(potato item, potatoes, 7), FarmableGenericCrop(carrot item, carrots, 7).
- farmEnder: only ExtraUtilities adds FarmableGenericCrop(ender lily, ender lily block, 7) (PluginExtraUtilities.java:46-49).

### farm_logic: modern crop states
Replaces 1.7.10 metadata with 26.4.1 block states. "Ripe" is the Java's mature meta.
- wheat: `minecraft:wheat`, age 0-7, ripe = age 7. Seed item `wheat_seeds`.
- carrots: `minecraft:carrots`, age 0-7, ripe = age 7. Item `carrot`.
- potatoes: `minecraft:potatoes`, age 0-7, ripe = age 7. Item `potato`.
- nether_wart: `minecraft:nether_wart`, age 0-3, ripe = age 3. Item `nether_wart`.
- cocoa: `minecraft:cocoa`, age 0-2 and facing, ripe = age 2 (pod). Item `cocoa_beans` (the jungle log side is the support).
- pumpkin_stem / melon_stem: `minecraft:pumpkin_stem` / `minecraft:melon_stem`, age 0-7; the fruit is the separate `minecraft:pumpkin` / `minecraft:melon` block (ripe = the fruit block exists, meta 0 in Java).
- reeds: `minecraft:sugar_cane`, no age; ripe = a stack of 3 (the top block at +2 exists). Item `sugar_cane`.
- cactus: `minecraft:cactus`, no age; ripe = a stack of 3. Item `cactus`.
- vanilla sapling: the `#minecraft:saplings` tag, stage 0-1; the wood is the `#minecraft:logs` tag. Windfall: `apple` and `cocoa_beans`.
- red / brown mushroom: `minecraft:red_mushroom` / `minecraft:brown_mushroom` (small); the big `minecraft:red_mushroom_block` / `minecraft:brown_mushroom_block` (faces east/west/north/south/up/down, ripe = the block exists).
- Soil: `minecraft:farmland` with `moisture` 0-7 (moist = moisture > 0 in Java's meta > 0); `minecraft:dirt`, `minecraft:sand`, `minecraft:mycelium`, `minecraft:soul_sand`, `minecraft:end_stone`. Forustry soils (`soil_humus`, `soil_bog_earth`, `soil_peat`) are the Forustry blocks of `soil_*` ids in map_trees.
- Brick platform: `minecraft:bricks`, `minecraft:stone_bricks`, `minecraft:sandstone`, `minecraft:nether_bricks`, `minecraft:quartz_block`.
- Rubber: IC2 rubber wood and resin belong to industrialcraft_2 (shared_with industrialcraft_2); CropRubber needs its `meta 2..5` tapped state.

### farm_logic: tube bindings
A farm's circuit board holds an electron tube (ItemElectronTube meta: copper 0, tin 1, bronze 2, iron 3, gold 4, diamond 5, obsidian 6, blaze 7,
rubber 8, emerald 9, apatite 10, lapis 11, ender 12). The tube picks the layout (managed `farms.managed` or manual `farms.manual`) and the logic (PluginFarming.doInit 131-145, solder recipes 272-292).
Managed layout: copper = arboreal; tin = peat; bronze = cereal; iron = vegetable; blaze = infernal; apatite = shroom.
Manual layout: copper = orchard (not flagged manual); tin = peat (manual); bronze = cereal (manual); iron = vegetable (manual); gold = succulent (manual);
diamond = reeds (the `manualPoales` circuit uses FarmLogicReeds); obsidian = gourd (manual); apatite = shroom (manual); lapis = cocoa (manual); rubber = rubber (PluginIC2 line 139, 283-285; needs IC2).
No tube: ender (only the ExtraUtilities `managedEnder` circuit, and no tube recipe read for it), emerald, and the rest. Managed has no cocoa, orchard, gourd, reeds, succulent or rubber.
Manual `isManual` effect: only Watered-based logics read it (no water in `maintainSoil`/`cultivate`). Arboreal, Shroom, Homogeneous, Cocoa, Orchard, Rubber, Gourd, Reeds and Succulent never read it,
so a manual Shroom, Reeds or Succulent only changes the name (Shroom and Reeds accept nothing when manual; see their headings).

### farm_logic: arboreal
FarmLogicArboreal (extends Homogeneous, FarmLogicArboreal.java:29-196). Name "Managed Arboretum". Fertilizer 10, water `(int)(10 * h)`. Sprite sheet blocks. Icon sapling block meta 0.
Ctor: resource dirt, soil = humus (Forustry soil meta 0), germlings = farmArboreal. `isAcceptedSoil`: the humus item, or any BlockSoil whose type from meta is HUMUS.
`collect()`: `produce` returned, then `produce = collectEntityItems(true)` (box to world top).
`harvest(x,y,z,dir,extent)`: a per-start rotating index `lastExtentsHarvest` (reset to 0 when it exceeds extent). Probes p = translate(x, y+1, z, index); returns `getHarvestBlocks(p)`; index += 1.
`getHarvestBlocks(p)`: for each germling, `getCropAt(p)`; the first non-null is pushed and seeds the flood; no germling = empty.
Flood (`processHarvestBlock`): all 26 neighbours of the current block (not itself, not seen), with |dx| <= 20 and |dz| <= 20 from the start (BRANCH_RANGE 20; no y limit); each neighbour with a crop (wood) is pushed, added and marked seen. Repeat until no new candidates.
`maintainGermlings(x, ySaplings, z, dir, extent)`: per i, p = translate; if p is air and the block under p is accepted soil → `plantSapling(p)` returns. `plantSapling(p)`: shuffles the germlings, returns true on the first `housing.plantGermling`.
Circuit: managed copper only.
Rubber germlings (IC2, via IMC) are in this list too, so this logic harvests IC2 rubber trees with the resin windfall.

### farm_logic: shroom
FarmLogicShroom (extends Arboreal, FarmLogicShroom.java:13-45). Ctor: resource mycelium, soil mycelium, germlings farmShroom. Name "Manual Shroom Farm" if manual, else "Managed Shroom Farm".
Fertilizer 20, water `(int)(80 * h)`. Icon big brown mushroom block. `collect()` = `produce` returned, then reset (no entity collection, unlike Arboreal).
Harvest, flood and planting are Arboreal's (the cropped blocks are the big mushroom blocks). Planting places Forustry `mushroom` (meta 0 brown, 1 red) that grows into the big block.
The manual form has no extra behavior (see tube bindings).
Circuit: managed apatite and manual apatite (same logic, different layout).

### farm_logic: cereal
FarmLogicCereal (extends Crops, FarmLogicCereal.java:10-25). Ctor: seeds = farmWheat. Name "Managed Farm" or "Manual Farm". Icon wheat item.
Inherits Crops (soil, water, planting and harvest in "farm_logic: crops"). Circuit: managed bronze, manual bronze.

### farm_logic: vegetable
FarmLogicVegetable (extends Crops, FarmLogicVegetable.java:10-25). Ctor: seeds = farmVegetables (potato, then carrot). Name "Managed Vegetable Farm" or "Manual Vegetable Farm". Icon carrot item.
Circuit: managed iron, manual iron.

### farm_logic: crops
Shared base for cereal and vegetable: see "farm_logic: base" (Watered) plus Crops above (seeds, ground farmland, `maintainCrops`, `harvest`, `collect`). Planted crops use the farmable's `plantSaplingAt` (item use on the soil under p). Cultivate order: soil, water (managed only), then crops at y+1.

### farm_logic: gourd
FarmLogicGourd (extends FarmLogic, FarmLogicGourd.java:18-91). Name "Gourd Farm". Fertilizer 10, water `(int)(40 * h)`. Icon melon item.
Harvest only: `isAcceptedResource`, `isAcceptedGermling`, `isAcceptedWindfall` are false; `collect()` = null; `cultivate` = false (the player plants by hand; the logic never plants).
`harvest(x,y,z,dir,extent)`: per i, p = translate(x, y+1, z); for each of the 2 gourd farmables, `getCropAt(p)` non-null is pushed (the pumpkin or melon fruit block at meta 0). Returns the stack.
Circuit: manual obsidian only.

### farm_logic: reeds
FarmLogicReeds (extends FarmLogic, FarmLogicReeds.java:20-93). Name "Managed Reed Farm" or "Manual Reed Farm". Fertilizer 10, water `(int)(20 * h)`. Icon reeds item.
Accepts: resource = sand or dirt (managed only, false when manual); germling = the reeds (sugar cane) item (managed only); windfall false. `collect()` = null; `cultivate` = false.
`harvest`: per i, p = translate(x, y+1, z); for each farmPoales farmable, `getCropAt(p)` pushed (FarmableStacked reeds: the top block at +2, meta 0). Returns the stack.
Circuit: manual diamond ("manualPoales"). With manual set, the logic accepts nothing, so it only harvests.

### farm_logic: succulent
FarmLogicSucculent (extends FarmLogic, FarmLogicSucculent.java:20-93). Name "Managed Succulent Farm" or "Manual Succulent Farm". Fertilizer 10, water fixed 1. Icon dye item meta 2.
Same shape as Reeds: resource sand (managed only), germling cactus item (managed only), windfall false, `collect` null, `cultivate` false, `harvest` per i at y+1 over farmSucculentes (cactus stack of 3, top block).
Circuit: manual gold only.

### farm_logic: infernal
FarmLogicInfernal (extends Homogeneous, FarmLogicInfernal.java:21-99). Name "Managed Infernal Farm". Fertilizer 20, water 0. Icon nether_wart item.
Ctor: resource and soil = soul sand; germlings = farmInfernal (nether wart seed, meta 0).
`collect()` = null (no entity collection). `harvest`: per i, p = translate(x, y+1, z); the nether wart farmable's `getCropAt` (block at meta 3) pushed.
`maintainGermlings(x, y, z, dir, extent)`: per i, p = translate(x, y, z); if p is air or replaceable and the block under p is soul sand (accepted soil), `trySetCrop(p)` returns; `trySetCrop` tries germlings in order.
Circuit: managed blaze only.

### farm_logic: ender
FarmLogicEnder (extends Homogeneous, FarmLogicEnder.java:21-99). Name "Managed Ender Farm". Fertilizer 20, water 0. Resource and soil = end_stone; germlings = farmEnder.
Same shape as Infernal (harvest at y+1, `maintainGermlings` as Infernal with the accepted soil end_stone; collect null). The germling is the ExtraUtilities ender lily.
Not built in Rekkit: no tube is bound in this build and the crop comes from ExtraUtilities (not in planning/mod-names.json). Open question.

### farm_logic: peat
FarmLogicPeat (extends Watered, FarmLogicPeat.java:19-90). Name "Managed Peat Bog" or "Manual Peat Bog". Fertilizer 2 (overrides the 5 of Watered). Water `(int)(20 * h)` (Watered). Icon peat item.
Resource = bog earth soil item; ground = bog earth. `isAcceptedGround` = Watered's or any BlockSoil whose type is BOG_EARTH or PEAT.
Germling and windfall: false. `harvest(x,y,z,dir,extent)`: per i, p = translate(x, y, z) (not y+1); the block at p is BlockSoil of type PEAT → `CropPeat(p)` pushed. Returns the stack.
The peat crop is broken by `CropPeat.harvestBlock`: one peat, p becomes dirt. Soil and water are Watered's `cultivate`.
Circuit: managed tin and manual tin.

### farm_logic: orchard
FarmLogicOrchard (extends FarmLogic, FarmLogicOrchard.java:33-229). Name "Orchard". Fertilizer 10, water `(int)(40 * h)`. Icon fruit item (PluginCore.items.fruits meta 0).
Accepts nothing; `collect` = null; `cultivate` = false. Harvest only.
Traversal blocks (built in the ctor): farmland and dirt when IC2 is enabled (AgriCraft and IC2 add farmland, IC2 adds dirt); water when PlantMegaPack is enabled (out); a GrowthCraft grape vine (out).
`harvest`: a per-start rotating index as Arboreal (probe at y+1). `getHarvestBlocks(p)`: if p is not wood and not a traversal block and not a fruit bearer → empty.
Else the flood `processHarvestBlock(start, position)`: offsets x -2..2, y 0..1, z -1..1 (x and z within 5 of the start), not seen, not air. Wood or traversal blocks are candidates; a fruit bearer is a candidate and its `getCrop` is pushed.
The flood repeats while candidates exist and `crops.size() < 20` (checked between rounds only).
`isFruitBearer(p)`: tile is IFruitBearer, or a farmable's `isSaplingAt(p)` (wheat, potato and carrot blocks in farmOrchard).
`getCrop(p)`: IFruitBearer tile with fruit and ripeness >= 0.9 → CropFruit; a non-fruit tile → the first farmOrchard farmable with `getCropAt` non-null (CropBasicFruit at age 7).
Circuit: manual copper only (manual flag not set, so `isManual` is false here).

### farm_logic: cocoa
FarmLogicCocoa (extends FarmLogic, FarmLogicCocoa.java:26-192). Name "Cocoa Plantation". Fertilizer 120, water `(int)(20 * h)`. Icon cocoa beans meta 3.
Accepts: germling = cocoa beans with meta 3 (via FarmableCocoa); resource false; windfall false; `collect` = null.
`cultivate(x,y,z,dir,extent)`: a per-start rotating index (`lastExtentsCultivation`); probe p = translate(x, y+1, z, index). `tryPlantingCocoa(p)`: walks up from p while the block is a jungle log (log meta type 3); on each step it tries the 4 horizontal sides; the first air side gets `housing.plantGermling(cocoa)` and returns its result. The walk stops when more than 1 above p. Returns false otherwise.
`harvest(x,y,z,dir,extent)`: a per-start rotating index (`lastExtentsHarvest`); probe p = translate(x, y+1, z, index). `getHarvestBlocks(p)`: if p is not wood, `cocoa.getCropAt(p)` (age 2 pod) is the first crop, or the result is empty; else no first crop.
Flood (`processHarvestBlock`): offsets x -1..1, y 0..1, z -1..1 (x and z within 5 of the start), not seen, not the position: a cocoa crop is pushed and added; a wood block is added. Repeats while candidates exist and `crops.size() < 20`.
Circuit: manual lapis only.

### farm_logic: rubber
FarmLogicRubber (extends FarmLogic, FarmLogicRubber.java:25-157). Name "Rubber Plantation". Fertilizer 40, water `(int)(5 * h)`. Icon IC2 resin (or the vanilla fruit item when IC2 is off).
Init: if the IC2 rubber wood or resin is missing, the logic logs a warning and is inactive (`inActive`): `harvest` returns null.
Accepts nothing; `collect` = null; `cultivate` = false. Harvest only.
`harvest`: a per-start rotating index (`lastExtents`); probe p = translate(x, y+1, z, index). `getHarvestBlocks(p)`: the block at p must be IC2 rubber wood, else empty; the start block is pushed as CropRubber if its meta is in 2..5.
Flood (`processHarvestBlock`): only the column above (y+1, the block at p+1 for each step; the start itself is not added). Each rubber wood above with meta 2..5 is pushed as CropRubber, the block is added. Repeats while `crops.size() < 100`.
`CropRubber.harvestBlock`: one resin, the block becomes meta + 6 (drained, flag 2). The tapped state (meta 2..5) is the crop.
Circuit: manual rubber (tube 8) only, from PluginIC2 (IC2 must be on, and the farming module on).

### farm_logic: circuit gates
All circuit slots and tubes live in the controller and circuit slices. This slice only supplies the constructors used by `CircuitFarmLogic`: one per logic class with signature `new(housing)` and `setManual`.

### goods

# forustry slice goods: backpacks, crates, food

Sources: NEW = `assets/decompiled/forestry_1.7.10-4.2.16.64` (wins). Numbers from the Java as read (`java_outline show`). Vanilla names resolved with `target/fleet/mcp/fields.csv`. Modern ids: the port maps 1.7.10 names; the ones given here are the modern equivalents where the name changed (brick_block to bricks, stonebrick to stone_bricks, hardened_clay to terracotta, stained_hardened_clay to any terracotta colour, sign to oak_sign, dye meta 0 to ink_sac, redstone_lamp, melon_block to melon, lapis is lapis_lazuli). "not found" = not in the Java read.

Backpack and crate inventories are stacks, not blocks: no block entities, no multiblocks in this slice.

### goods: Backpack definitions and tiers
`storage/items/ItemRegistryStorage.java:14-69` registers `crate` (line 15) and 14 backpack items (lines 16-29, built 31-68): `apiaristBackpack`, `lepidopteristBackpack` (`ItemBackpackNaturalist`, type APIARIST), then miner, digger, forester, hunter, adventurer, builder, each `Backpack` and `BackpackT2`.
`PluginStorage.setupAPI` 85-118 creates the definitions (`BackpackDefinition(name, primary)`, secondary not found). Apiarist (`BackpackDefinitionApiarist`, colour 12882493) only when the APICULTURE module is on; lepidopterist (`BackpackDefinitionLepidopterist`, 10050353) only when LEPIDOPTEROLOGY is on.
Tier slots (`ItemBackpack.getSlotsForType` 231-241): APIARIST 125, T2 45, T1 (default) 15. `getBackpackSize` 164-166.

| item id | name (en) | definition | primary colour | type | slots |
|---|---|---|---|---|---|
| apiarist_bag | Apiarist's Backpack | apiarist, naturalist | 12882493 | APIARIST | 125 |
| lepidopterist_bag | Lepidopterist's Backpack | lepidopterist, naturalist | 10050353 | APIARIST | 125 |
| miner_bag / miner_bag_t2 | Miner's Backpack / Miner's Woven Backpack | miner | 3545213 | T1 / T2 | 15 / 45 |
| digger_bag / digger_bag_t2 | Digger's Backpack / Digger's Woven Backpack | digger | 3554501 | T1 / T2 | 15 / 45 |
| forester_bag / forester_bag_t2 | Forester's Backpack / Forester's Woven Backpack | forester | 3437607 | T1 / T2 | 15 / 45 |
| hunter_bag / hunter_bag_t2 | Hunter's Backpack / Hunter's Woven Backpack | hunter | 4268565 | T1 / T2 | 15 / 45 |
| adventurer_bag / adventurer_bag_t2 | Adventurer's Backpack / Adventurer's Woven Backpack | adventurer | 8370370 | T1 / T2 | 15 / 45 |
| builder_bag / builder_bag_t2 | Builder's Backpack / Builder's Woven Backpack | builder | 14498362 | T1 / T2 | 15 / 45 |

- T1 and T2 of one backpack share one definition, so accepts are identical; only the slot count and GUI differ.
- Colours: the port's render passes use the definition colours (see modes). Dyeing: not found (no dye recipe or dye handler in the Java read); the colour is fixed by the definition.
- Max stack size: `ItemBackpack` sets none in its constructor (42-45); `ItemRegistryStorage` 31-68 not read. Open question: confirm 1 (a pack that stacks would duplicate its contents).
- `BackpackDefinition` (`storage/BackpackDefinition.java:17-218`) keeps: name, primary and secondary colour, and the sets `validItemStacks` (strings "mod:name" or "mod:name:meta"), `validOreIds`, `validItemClasses`, `validBlockClasses`. `isValidItem` 145-195: exact stack (meta 32767 = any meta), then ore id (any of the item's oredict ids), then item class, then block class. A match is cached into `validItemStacks`.

### goods: Backpack accept lists
Defaults from `PluginStorage.setDefaultsForConfig` 179-334 and the list fields from `setupAPI`; the lists are config defaults (the port keeps them in the mod config, and a config change replaces a list). Modern ids below; "meta 32767" = any meta.
- **Naturalists** (`BackpackDefinitionApiarist.isValidItem` 203-205 = `BeeManager.beeRoot.isMember(stack)`; lepidopterist 214-216 = `ButterflyManager.butterflyRoot.isMember(stack)`). Any bee (apiary item) or any butterfly. Needs the bee and butterfly species roots from the bees slice. The apiary stump and candle blocks are accepted by the builder (below).
- **Miner** (`minerItems`, 6 stacks, lines 220-225): obsidian, coal_ore, coal (item), bronze pickaxe, kit pickaxe, broken bronze pickaxe (PluginCore items). Plus oredict patterns `(ore|dust|gem|ingot|nugget|crushed|cluster|denseore)[A-Z].*` and oredict names from the runtime list. The runtime `minerItems` list from config: not read beyond these six.
- **Digger** (10 stacks, lines 231-240): dirt (meta 32767: dirt, coarse dirt, podzol), gravel, flint, netherrack, sandstone (meta 0), clay_ball, soul_sand, bronze shovel, kit shovel, broken bronze shovel. Oredict names: cobblestone, stone, sand; pattern `(stone)[A-Z].*` except stoneRod.
- **Forester** (13 stacks, lines 246-258): red_mushroom, brown_mushroom, red_flower, yellow_flower, cactus, tallgrass (meta 32767), vine, pumpkin, melon_block, golden_apple, nether_wart, pumpkin_seeds, melon_seeds. Oredict names: logWood, stickWood, woodStick, saplingTree; pattern `(crop|seed|tree)[A-Z].*`.
- **Hunter** (37 stacks, lines 263-299): feather, gunpowder, blaze_powder, blaze_rod, bone, string, rotten_flesh, ghast_tear, gold_nugget, arrow, porkchop, cooked_porkchop, beef, cooked_beef, chicken, cooked_chicken, leather, egg, ender_pearl, spider_eye, fermented_spider_eye, slime_ball, dye meta 0 (ink_sac), hay_block, wool (meta 32767), ender_eye, magma_cream, speckled_melon, fish meta 0 (raw cod only), cooked_fish meta 0 (cooked cod only), lead, fishing_rod, name_tag, saddle, diamond_horse_armor, golden_horse_armor, iron_horse_armor. No oredict list.
- **Adventurer**: `adventurerItems` from config (not read); no oredict list, no fixed stacks in the Java read. OLD had none.
- **Builder** (22 stacks, lines 305-326): torch, redstone_torch, redstone_lamp, stone_bricks (meta 32767), sandstone meta 1 (chiseled), sandstone meta 2 (smooth), bricks, clay, terracotta (meta 32767), stained terracotta (meta 32767), packed_ice, nether_bricks, crafting_table, furnace, lever, dispenser, dropper, ladder, iron_bars, quartz_block (meta 32767), oak_sign (item sign), item_frame. Plus the apiary candle and stump (meta 32767, `PluginApiculture.blocks`, only when apiculture is on). Oredict names: stone, plankWood, stairWood, slabWood, fenceWood, glass, blockGlass, paneGlass; pattern `(block|paneGlass|slabWood|stainedClay|stainedGlass)[A-Z].*` except blockHopper.
- Accept checks run per stack in the list order of `isValidItem` (exact, then oredict, then class, then block class). The `c:` tag equivalents: the port matches a tag where the oredict name has one (ingot, nugget, dust, gem as `c:` tags).
- **Never accepted**: no backpack item is in any list or class set, so a backpack never goes into a backpack by list. The port also rejects `ItemBackpack` explicitly in both the pickup and the chest paths (a guard, not a quirk change).

### goods: Backpack screens and slots
Single backpacks, `gui/ContainerBackpack.java:9-41`. `Size` enum: DEFAULT (3 rows, 5 columns, startX 44, startY 19) = 15 slots; T2 (5 rows, 9 columns, startX 8, startY 8) = 45 slots.
- Pack slot `slot = col + row*columns`, at (startX + col*18, startY + row*18), each a `SlotFilteredInventory` (accept = `canSlotAccept` = `isValidItem`).
- Player inventory at (8, 11 + startY + rows*18): DEFAULT (8, 84); T2 (8, 109).
- GUI: `GuiBackpack` texture `textures/gui/backpack.png` (default size; not found in the Java read). `GuiBackpackT2` texture `textures/gui/backpackT2.png`, size 176 x 192.
- Naturalist paged: `ContainerNaturalistBackpack` (`gui/ContainerNaturalistBackpack.java:11-21`) puts the player inventory at (18, 120) and adds the pages by `ContainerNaturalistInventory.addInventory` (`core/gui/ContainerNaturalistInventory.java:19-32`), see the next system.

### goods: Naturalist backpack pages
125 slots = 5 pages of 25. `ItemBackpackNaturalist` (`items/ItemBackpackNaturalist.java:13-38`) opens `GuiNaturalistInventory` (texture `textures/gui/apiaristinventory.png`, size 196 x 202, `maxPages` 5) with `ContainerNaturalistBackpack`; both getGui and getContainer use `ItemInventoryBackpackPaged(player, 125, stack, this)`.
- Slot index for page p, column x, row y: `y + p*25 + x*5` (x 0-4, y 0-4).
- Visible page (the selected one) at (100 + y*18, 21 + x*18), a 5 x 5 grid from x 100 to 172 and y 21 to 93. Hidden pages at (-10000, -10000).
- Page buttons (`GuiNaturalistInventory` 73-78): left at (99, 7), right at (180, 7), relative to the GUI corner. Header "gui.page" + " n/5" at y 10, centred over 98 px from x 95.
- Left sends `PacketGuiSelectRequest(page-1)` when page > 0; right sends page+1 when page < 4. Server: `ContainerNaturalistBackpack.handleSelectionRequest` calls `ItemInventoryBackpackPaged.flipPage`, which reopens the GUI at that page (`GuiHandler.openGui`).
- Hover over a bee or butterfly slot shows its species info (the GUI's breeding and species text and mutation icons, 16 x 16 icons at 196/212/228 columns). Rendering only; the species data is the bees slice.

### goods: Backpack modes, icons and tooltips
The mode is the backpack's damage (meta): `ItemBackpack.getMode` 243-252: 0 NORMAL, 1 LOCKED, 2 RECEIVE, 3 or more RESUPPLY. Enum `BackpackMode` ordinal order NORMAL, LOCKED, RECEIVE, RESUPPLY.
- Switch: `switchMode` 107-116, on sneak + right-click in air (`func_77659_a` 61-71, server only; plain right-click opens the GUI, `openGui`). `next = ordinal + 1`; if the resupply config is off and next is RESUPPLY, next + 1; then `next mod 4`; meta = next. So with resupply off, RECEIVE goes to NORMAL.
- Icons: three layers. Layer 0 cloth, `backpacks/<tier>.cloth`, primary colour; layer 1 outline, `backpacks/<tier>.outline`, secondary colour; layer 2 mode icon: NORMAL `backpacks/neutral`, LOCKED `backpacks/locked`, RECEIVE `backpacks/receive`, RESUPPLY `backpacks/resupply`. Tier textures use "t1" or "t2" (APIARIST uses t1). Pass colours: pass 0 primary, pass 1 secondary, else white (`func_82790_a` 208-214). Three render passes (`getRenderPasses` 204-206 returns 3).
- Tooltip (`func_77624_a` 168-180): LOCKED adds "storage.backpack.mode.locked", RECEIVE "storage.backpack.mode.receiving", RESUPPLY "storage.backpack.mode.resupply"; NORMAL adds nothing. Every backpack adds "gui.slots" with %USED (occupied count, `ItemInventory.getOccupiedSlotCount`) and %SIZE (slots).
- Name: `definition.getName(stack)` (42-53, not read; the English names are in the table above).

### goods: Backpack pickup and stowing
`PickupHandlerStorage.onItemPickup` 14-43 (`IPickupHandler`). Skipped when the player's open container is `ContainerBackpack` or `ContainerNaturalistBackpack` (a backpack open is never stowed into, so it cannot move while open).
Order: (1) `topOffPlayerInventory` 45-63: fills the player's partly filled stacks of the same item first, in slot order (first stack that takes all wins). (2) Each player inventory slot holding an `ItemBackpack` whose definition accepts the item gets `tryStowing` until the stack is empty. Returns true when all is taken.
- `tryStowing` 85-105: a LOCKED pack (meta 1) returns the stack unchanged. Otherwise post `BackpackStowEvent` (cancelable hook; cancel returns the stack). If the event empties the stack, it returns null. Else `InventoryUtil.moveItemStack` into the pack's `ItemInventoryBackpack`; the stack keeps the remainder and returns null.
- Modes NORMAL, RECEIVE and RESUPPLY accept pickups (only LOCKED refuses).

### goods: Backpack use on inventory blocks
`ItemBackpack.onItemUseFirst` 77-83: on the server only; sneak + use on a block calls `evaluateTileHit` 123-142; without sneak it returns false (normal use).
- `getInventoryHit` 118-121 (not read): the IInventory at the hit block. None: returns false (the use goes on).
- The inventory has no slots (`getSizeInventory` <= 0): returns true (use consumed, nothing moved).
- RECEIVE: `tryChestReceive` 154-162: for each chest slot holding a stack the pack accepts (`definition.isValidItem`), `moveItemStack` into the pack; the chest slot keeps the remainder.
- Any other mode (NORMAL, LOCKED, RESUPPLY): `tryChestTransfer` 144-152: every pack stack moves into the chest (`moveItemStack`), the pack slot keeps the remainder. LOCKED does not stop this push (only pickup checks LOCKED); kept as is (no loss).

### goods: Backpack resupply
`ResupplyHandler.resupply` 31-57, called once per world tick per player (phase END, from the server tick handler), only when `Config.enableBackpackResupply`. It acts only when the player's open container is `ContainerPlayer`.
For each backpack in the player's main inventory in RESUPPLY mode:
1. The meta (counter) rises by 1 each tick, from 3, until 40 (37 ticks). Switching the mode replaces the meta, which restarts the count.
2. At 40 it acts every tick: post `BackpackResupplyEvent` (cancelable; cancel skips the tick). Then each pack slot holding a stack gives one item to one partly filled matching stack in the player's inventory (`topOffPlayerInventory` 59-73, same rule as pickup). The counter is never reset at 40.
Quirk kept: counter stays 40 and the action runs every tick while the pack has items to give.

### goods: Crates
`core/items/ItemCrated.java:15-62` (`extends ItemForustry`, creative tab forustry). Constructor `(contained stack or null, usesOreDict)`.
- Name: `item.for.crate.name` ("Crate") when empty; else `item.crated.grammar` with the contained stack's display name ("Crated %s").
- Texture: `crate` when empty, `crate-filled` when a contained stack exists.
- Use (`func_77659_a` 32-45, server only): when contained is null or the stack is 0, nothing. Else the crate stack loses 1, and a copy of the contained stack (meta kept) with stack size 9 drops at the player's position with a 40-tick pickup delay. Crate is one item, so one right-click unpacks one crate by hand.
- Stack size: `ItemForustry` sets none; vanilla default 64. Crates stack, the content does not change.
- Registry: `CrateRegistry.registerCrate(stack|item|block, uid[, oreDict])` 14-55. Oredict crates use the oredict name (tin, copper, bronze ingots).
- The base `crate` item (`ItemCrated(null, false)`) has no content and does nothing on use.

### goods: Crate recipes and contents
Crate count: 80 items = `crate` plus 79 crated items. Sources (NEW):
- PluginCore 100-154: 52 (Forustry: peat, apatite, fertilizer, mulch, phosphor, ash, tin, copper, bronze, humus, bog earth; vanilla: wheat, cookie, redstone, lapis_lazuli (dye meta 4), reeds (sugar_cane), clay_ball, glowstone_dust, apple, nether_wart, charcoal (coal meta 1), coal (meta 0), wheat_seeds, potato, carrot, oak_log, spruce_log, birch_log, jungle_log (log meta 0-3), acacia_log, dark_oak_log (log2 meta 0-1), cobblestone, dirt, podzol (dirt meta 2), stone, bricks, cactus, sand, red_sand (sand meta 1), obsidian, netherrack, soul_sand, sandstone, nether_bricks, mycelium, gravel, oak_sapling, spruce_sapling, birch_sapling, jungle_sapling, acacia_sapling, dark_oak_sapling (sapling meta 0-5)).
- PluginApiculture 344-366: 20 (beeswax, pollen, crystalline pollen, propolis, honeydew, royal jelly, refractory wax, and 13 honeycombs: honey, cocoa, simmering, stringy, frozen, dripping, silky, parched, mysterious, powdery, wheaten, mossy, mellow). Needs the bees slice for the items.
- PluginArboriculture 160-169: 7 fruits (cherry, walnut, chestnut, lemon, plum, papaya, dates).
- Out: PluginIC2 (6) and PluginNatura (36) compat crates: other mods, not in this slice (feature `compat_crates`).

Crate content per item: the contained stack is the registered stack above (meta as listed). The crated item id is `crated_<name>`; the crate of the pair is the same ItemCrated class.
Recipes (carpenter, per registered crate, `PluginStorage.createCrateRecipes` 372-389; `addCrating` 391-395, `addUncrating` 397-400):
- Pack: 9 of the uncrated item in a "###" x3 grid plus the empty crate (`items.crate`) makes 1 crate. Water 100 mB, 5 ticks.
- Unpack: 1 crate makes 9 of the item (meta kept). No fluid, 5 ticks.
- Wood to crates (FACTORY module on): " # ","# #"," # " with logWood gives 24 crates; water 1000 mB, 20 ticks.

### goods: Honeyed slice, honey pot, ambrosia and meads
`food/items/ItemRegistryFood.java:9-20`, ids honeyed_slice, honey_pot, ambrosia, beverage (ItemBeverage, meta 0-2), infuser.
- Honeyed slice: `ItemForustryFood(8, 0.6)`: eaten (default action), hunger 8, saturation modifier 0.6 (vanilla gives 2 x 8 x 0.6 = 9.6 saturation points). No effect. No container.
- Honey pot: `ItemForustryFood(2, 0.2)` set as drink (`EnumAction.drink`): hunger 2, saturation modifier 0.2. No effect, no container given back.
- Ambrosia: `ItemAmbrosia` 7-17 extends `ItemForustryFood(8, 0.6)`, drink, always edible; `hasEffect` true (glint). On every eat: regeneration (`Potion.regeneration`) for 40 ticks, amplifier 0, chance 1.0. No container.
- Mead short (beverage meta 0): hunger 1, saturation 0.2, drink, 32 ticks, always edible.
- Mead curative (meta 1): hunger 1, saturation 0.2, drink, 32 ticks, always edible.
- Mead (meta 2): hunger 10, saturation 0.1, drink, 32 ticks, always edible.
- Effects live in the stack's NBT only (`BeverageEffect.loadEffects`). The base stack gets weakAlcoholic on a template that is discarded; creative and `get()` stacks have none. So a beverage is effect-less until the infuser writes effects.
- `ItemBeverage.onFoodEaten` (`func_77654_b` 34-56): reads the effects list first; takes 1 beverage (stack size - 1); gives a glass bottle (`minecraft:glass_bottle`); then on the server only runs each effect's `doEffect(world, player)`.
- **Bug, fixed in the port**: the Java puts the bottle with `addItemStackToInventory`, and when that works it writes the bottle into the held slot (`setInventorySlotContents(currentItem, container)`). With two or more meads held, the rest of the held stack is overwritten and a second bottle is created (loss of mead, duplicate bottle). Port rule: decrement the held stack; if it is now empty, the bottle takes the held slot; else add the bottle to the inventory, and drop it when there is no room. Never overwrite the held slot with a non-empty stack.

Beverage effects (`food/BeverageEffect.java:13-89`, `BeverageEffectDrunk` 8-25, `BeverageEffectAntidote` 7-31):
- weakAlcoholic (id 10, chance 0.2): confusion for 500 ticks, level 0; rolled on each drink against chance 0.2.
- weakAntidote (id 20, chance 0.5): removes poison when the roll is below 0.5. Level "II".
- strongAntidote (id 21, chance 1.0): removes poison on every drink. Level "III".
- Effects run on the server only.

### goods: Infuser and beverage effects
`food/items/ItemInfuser` (ItemWithGui) opens `GuiInfuser` (`food/gui/GuiInfuser.java:8-39`, texture `textures/gui/infuser.png`, size 176 x 185) over `ContainerInfuser` (`food/gui/ContainerInfuser.java:9-19`) and `ItemInventoryInfuser` (`food/inventory/ItemInventoryInfuser.java:9-77`, 6 slots).
Slots: player inventory at (8, 103). Slot 0 input, `SlotFiltered`, accepts only a beverage (`PluginFood.items.beverage`), at (152, 12). Slot 1 output, `SlotOutput`, at (152, 72). Slots 2-5 ingredients, `SlotFiltered` (accept: `infuserManager.isIngredient`, i.e. pollen clusters), at (12, 12), (12, 32), (12, 52), (12, 72).
- GUI text (`GuiInfuser` 18-31): for each ingredient slot l = 2 to 5, text at (startX + 32, startY + 16 + (l - 2)*20) = `ingredientManager.getDescription(stack)`, or "(No effect)" when null; colour "gui.screen". startX = (width - 176)/2, startY = (height - 185)/2. No gauge, no progress bar.
- Infusing runs on click (`onSlotClick`, a GUI click, not a tick): input slot 0 is a beverage, output slot 1 is empty, and `infuserManager.hasMixtures(ingredients 2-5)`. Then `getSeasoned(input, ingredients)` (the base beverage's effects plus the effect of every matching mixture; output meta = the heaviest matching mixture's meta, 1 = curative mead). If not null: `getRequired(ingredients)` gives the templates; for each template, a "ghost" copy counts down the removals: scan ingredient slots 2-5, a match is meta >= 0 with `isItemEqual`, or meta < 0 with the same item; remove 1 from the slot and reduce the ghost by the removed count, until the ghost is 0 or the slots end. Then remove 1 from input slot 0, and set output slot 1 to the seasoned beverage.
- Mixtures (`PluginFood.preInit` 34-49): normal pollen cluster (meta 0) to strongAntidote, output meta 1 (Strong Curative); crystalline pollen cluster to weakAntidote, output meta 1 (Weak Curative).
- Recipe: "X", "#", "X" with '#' iron ingot and 'X' bronze ingot (`c:ingots/iron`, `c:ingots/bronze`), output 1 infuser.
- No timer: the infusion is instant on click.
- `InfuserMixture.matches` (not read): the ingredient match rule beyond the meta and item test above.

### goods: Goods bug fixes
- Beverage held-slot overwrite (food system above): fixed.
- Backpack moved while open: the open backpack is never a pickup target and resupply runs only with ContainerPlayer open; kept.
- Backpack into backpack: no list holds backpacks; the port adds the explicit guard (accept list rule above).
- LOCKED push out of a chest: quirk, no items lost; kept.
- Resupply counter kept at 40: quirk, no items lost; kept.
- Infuser: the output slot takes the seasoned beverage only when empty; no loss found.

### goods: Not read
`ItemBackpack` 25 methods beyond those above (`getRenderPasses` value 3 read; `func_77623_v` returns true, its 1.7.10 name not mapped); `BackpackDefinition.getName` 42-53; `InventoryUtil.moveItemStack`; `getInventoryHit` 118-121; `ItemInventory` persistence (saving the contents in the stack NBT; not read); `ResupplyHandler` topOffPlayerInventory body detail (read in the map); `InfuserMixture.matches`; `ItemInventory.getOccupiedSlotCount`; `GuiForustry` default size; `ContainerItemInventory` click path for `onSlotClick`; `PluginStorage` adventurer config list; lang strings for the tooltip keys.

### machines_a

# Forustry slice machines_a: bottler, carpenter, centrifuge, thermionic fabricator

Java (NEW, forestry_1.7.10-4.2.16.64): forustry/factory/tiles/TileBottler, TileCarpenter, TileCentrifuge, TileFabricator;
forustry/factory/inventory/Inventory{Bottler,Carpenter,Centrifuge,Fabricator}; forustry/factory/gui/{Gui,Container}{Bottler,Carpenter,Centrifuge,Fabricator};
forustry/factory/recipes/{Bottler,Carpenter,Centrifuge,Fabricator,FabricatorSmelting}Recipe(Manager); forustry/core/fluids/FluidHelper (fillContainers, drainContainers).
Recipe tables are in planning/mods/forustry.parts/map_core.md (section "Core recipes", sub-lists "Factory crafting"); not repeated here.
TilePowered (base class: energy buffer, work cycle timing, error codes) belongs to the slice `engines`, ticket key `engines-powered-base`.

Energy numbers below are the Java's units; the port reads them as RF 1:1 unless the engines slice says otherwise.
"Level" = a gauge that holds state (store) or a fraction of a cycle (progress); "target" = a marker, not a store.

### machines_a: Bottler

Block: BlockFactoryTesrType meta 0 (TESR). Tile: TileBottler extends TilePowered, ctor `TilePowered("bottler", 1100, 4000)`, no per-cycle energy in the ctor.

Tank: resourceTank StandardTank(10000), no fluid filter (any fluid). TankManager holds only this tank. fill/drain/canFill/canDrain/getTankInfo delegate to the TankManager; no side check in this class (any side).

Slots (InventoryBottler, 3 slots, "Items"):
- 0 empty can input, SlotFiltered at (116,19): accepts FluidHelper.isFillableContainer(stack). Insert only.
- 1 output, SlotOutput at (116,55): insert refused; extract only (canExtractItem true for slot 1 only, any side).
- 2 full can input, SlotFiltered at (26,38): accepts a container whose FluidHelper.getFluidStackInContainer is non-null and whose fluid is registered. Insert only.
- Player inventory at (8,84) (ContainerLiquidTanks).

Sides: insert slot 0 and slot 2 (rules above) from every side; extract slot 1 from every side. Fluid in/out on every side through the tank.

Gauges (GuiBottler, texture bottler.png):
- Tank: TankWidget at (53,17), tank index 0 (the resource tank). Level, stores fluid.
- Progress: drawn at GUI (80,39), texture (176,74), size 24 x 16 with width = progress = getProgressScaled(24). Grows left to right. Progress of the work cycle.

Process (updateServerSide, server only):
1. super.updateServerSide() (TilePowered: energy, cycles; see engines-powered-base).
2. Every 20 ticks (updateOnInterval(20)): FluidHelper.drainContainers(tank, this, 2): a full can in slot 2 is emptied into the tank in place (the empty can stays in slot 2; canEmpty / waxCapsuleEmpty / refractoryEmpty items are removed). Nothing happens if the tank takes none of it.

Recipe (checkRecipe, runs from hasWork and on NBT load): no recipe table. Recipe = BottlerRecipe.getRecipe(tank fluid, slot 0 can): FluidHelper.getFilledContainer(tank fluid, empty can) gives the filled item; input = the fluid inside it. Null if the tank is empty, slot 0 is empty or no filled item exists.
- Kept while it still matches: matches(emptyCan, resource) = slot 0 item equals recipe.empty (isItemEqual), and (the can is an IFluidContainerItem, or the tank contains recipe.input). Java quirk: for IFluidContainerItem cans the fluid is not rechecked, so a stale recipe can stay after the tank changes fluid.
- On a new recipe only (not each tick): fillAmount = min(recipe.input.amount, tank amount); fillTime = fillAmount/1000 x viscMult, viscMult = ((viscosity/1000) - 1)/20 + 1 (viscosity from the fluid in the tank); ticks per work cycle = round(fillTime x 5); energy per work cycle = round(fillTime x 1000). Fixed at the moment of the match (later tank level changes do not recompute).
- Constants TICKS_PER_RECIPE_TIME 5 and ENERGY_PER_RECIPE_TIME 1000 are the base of that formula; a full 1000 mB container of a viscosity-1000 fluid is 5 ticks, 1000 energy.

hasWork (each tick): checkRecipe; no recipe gives NO_FLUID; otherwise FluidHelper.fillContainers(tank, this, 0, 1, recipe fluid, doFill=false). Status NO_FLUID sets NO_RESOURCE_LIQUID; NO_SPACE sets NO_SPACE_INVENTORY; work only on SUCCESS. INVALID_INPUT (no can in slot 0) is not an error and not work.

workCycle: fillContainers(tank, this, 0, 1, recipe fluid, doFill=true), returns true on SUCCESS.
fillContainers body (FluidHelper:97-160): fillAmount = the container's capacity (IFluidContainerItem: min(1000, capacity)); canDrain = tank drain of that amount without doing it; nothing drained gives NO_FLUID; filled = the container with the drained fluid; if the container is now full (amount >= capacity) it moves to slot 1 (slot 1 full or a different item gives NO_SPACE), and one can leaves slot 0; if it is only partly full it replaces slot 0 in place (partial fill accepted), but a slot 0 stack larger than 1 gives NO_SPACE.

Input run-out: tank without the recipe fluid or with less than the full container: NO_RESOURCE_LIQUID (no fill) or a partial fill (see above). Slot 0 empty: no recipe, NO_RESOURCE_LIQUID.
Output full: slot 1 full or holds another item: NO_SPACE_INVENTORY, the full can waits in slot 0, nothing is drained.
Store full (tank 10000): the tank refuses more fluid from outside; the bottler itself sets no error and keeps working on its stock.

Saved: tankManager (tank contents). currentRecipe is not saved; rebuilt by checkRecipe on load (func_145839_a). Items saved by the base inventory.

### machines_a: Carpenter

Block: BlockFactoryTesrType meta 1 (TESR). Tile: TileCarpenter extends TilePowered, ctor `TilePowered("carpenter", 1100, 4000)`, setEnergyPerWorkCycle(2040) (default until a recipe matches).

Tank: resourceTank FilteredTank(10000, CarpenterRecipeManager.getRecipeFluids()): accepts only fluids used by some carpenter recipe (the set of recipe liquids). Any side through the TankManager.

Slots (InventoryCarpenter, 30 slots, "Items"):
- 9 box, SlotFiltered at (83,20): accepts CarpenterRecipeManager.isBox (identical to some recipe's box). Insert only from sides.
- 10 product, SlotOutput at (120,56): insert refused; extract only (canExtractItem slot 10, any side).
- 11 fluid can, SlotFiltered at (120,20): accepts a container whose fluid the tank accepts (tank.accepts(fluid)). Insert only.
- 12-29 storage, 2 rows of 9 at (8+k*18, 90+i*18) (player-style rows; k 0-8, i 0-1): accepts anything that is neither slot-11 nor slot-9 stock. Ingredients are kept here.
- Ghost crafting grid: 3x3 visible cells, SlotCraftMatrix at (10+k*18, 20+l*18), cells 0-8 (cell index k+3l). craftingInventory is InventoryGhostCrafting(this, 10); cell 9 is not shown in the container and not used by the Java here (not found what it is for). Ghost cells hold copies of what the player set, not real items: the real items come from slots 12-29.
- Craft preview: craftPreviewInventory slot 0, SlotLocked at (80,51): display only; sent to the client (PacketItemStackDisplay) when it changes.
- Player inventory at (8,136) (ContainerLiquidTanks).

Sides: insert slots 9, 11 and 12-29 (by the rules above) from every side; extract slot 10 from every side.

Gauges (GuiCarpenter, carpenter.png, GUI height 218):
- Tank: TankWidget at (150,17), tank index 0. Level, stores fluid.
- Progress: drawn at GUI (98, 51+16-p), texture (176, 76-p), size 4 x p, p = getProgressScaled(16). Grows upward, bottom at y 67. Progress of the cycle.

Recipe (checkRecipe, server only; runs from hasWork every 20 ticks and from the container when the grid changes):
- Kept while matches(recipe, tank fluid, slot 9 box, ghost grid) holds. matches: recipe non-null; recipe liquid null, or tank contains the recipe liquid (fluid type only, no amount); recipe box null, or the box slot is crafting-equivalent to the recipe box; and the ghost grid matches the recipe's shaped grid (RecipeUtil.matches).
- Otherwise findMatchingRecipe: first recipe in the set (HashSet order, not defined) that matches.
- On a new recipe: ticks per work cycle = packagingTime; energy per work cycle = packagingTime x 204. Preview slot 0 = the recipe's crafting result (copy of getCraftingGridRecipe result); no recipe clears it.

updateServerSide: super (TilePowered); every 20 ticks drainContainers(tank, this, 11): fluid can in slot 11 emptied into the tank in place.

hasWork (each tick): if updateOnInterval(20), checkRecipe. No recipe: NO_RECIPE, no work. Then: removeLiquidResources(false) false gives NO_RESOURCE_LIQUID; removeItemResources(false) false gives NO_RESOURCE_INVENTORY; tryAddStack(slot 10, 1 item, doAdd=false) false gives NO_SPACE_INVENTORY. Work only when all pass.

workCycle (one craft):
1. removeLiquidResources(true): if the recipe has a liquid: canDrain, then drain liquid.amount from the tank (false if not enough, no work).
2. removeItemResources(true): if the recipe has a box: slot 9 needs at least one, and one is removed. Then removeSets(storage 12-29, ghost cells 0-8, owner player, doRemove=true); false if any ingredient is missing.
3. Add the recipe's crafting result to slot 10 (tryAddStack, 1 item). The return value is not checked in workCycle: the room check is only in hasWork, so the port must check room before it consumes.

Input run-out: no liquid (NO_RESOURCE_LIQUID), no box or a missing ingredient (NO_RESOURCE_INVENTORY); no work, nothing taken.
Output full: slot 10 cannot take the product (NO_SPACE_INVENTORY); no work, nothing taken.
Store full (tank 10000): the tank refuses more; no error, keeps working on its stock.

Saved: tankManager (tank), craftingInventory (ghost grid, writeToNBT). Items by the base inventory. Preview and currentRecipe are not saved (rebuilt by checkRecipe).

### machines_a: Centrifuge

Block: BlockFactoryTesrType meta 2 (TESR). Tile: TileCentrifuge extends TilePowered, ctor `TilePowered("centrifuge", 800, 5000)`. Implements ISocketable and ISidedInventory. Constants TICKS_PER_RECIPE_TIME 1, ENERGY_PER_RECIPE_TIME 160; ENERGY_PER_WORK_CYCLE 3200 (default until a recipe matches).

No tank.

Slots (InventoryCentrifuge, 10 slots, "Items"):
- 0 input, SlotFiltered at (30,37): accepts a stack that CentrifugeRecipeManager.findMatchingRecipe matches (crafting-equivalent to a recipe input). Insert only.
- 1-9 outputs, SlotOutput at (98+k*18, 19+l*18), k 0-2, l 0-2 (x 98/116/134, y 19/37/55): extract only (canExtractItem slots 1-9, any side).
- Circuit socket: sockets = InventoryAdapter(1, "sockets"), separate from the 10 slots, not part of the sided rules. One socket, type CircuitSocketType.MACHINE. SocketWidget at (71,37), index 0.
- Player inventory at (8,84) (ContainerSocketed).

Sides: insert slot 0 from every side (recipe match rule); extract slots 1-9 from every side. Sockets not exposed to sides.

Circuit sockets (setSocket(slot, stack)): accepts null or a chipset only (ChipsetManager.circuitRegistry.isChipset). Replacing or removing a chipset calls its onRemoval(this) first; inserting calls onInsertion(this). getSocketCount = 1. Effects of the chipset itself are the circuits slice's, not read here.

Gauges (GuiCentrifuge, centrifugesocket.png):
- Progress: drawn at GUI (58, 36+17-p), texture (176, 17-p), size 4 x p, p = getProgressScaled(16). Grows upward, bottom at y 53.

Recipe (checkRecipe, from hasWork every tick): recipe = CentrifugeRecipeManager.findMatchingRecipe(slot 0). When it changes: ticks per work cycle = processingTime; energy per work cycle = processingTime x 160. The recipe is per item: one input item gives one cycle's products.

Products (CentrifugeRecipe.getProducts(world random)): for each (product, probability) in the recipe's outputs, in map order: probability >= 1 gives the product; otherwise one random.nextFloat() per entry, the product if the roll is below the probability. Each entry rolls once per cycle, independently. Copy of the product stack.

workCycle (returns true when an input was consumed):
1. tryAddPending(): if the pending list has a head product, it is placed into slots 1-9 (tryAddStack(1, 9), doAdd). If placed, workCycle returns false (this cycle only placed a product, no input used).
2. If pending products remain (no room), return false.
3. No recipe: return false.
4. Roll products, add them to the pending list (a Java Stack), remove one input from slot 0, tryAddPending again (may place the first one), return true.

hasWork: checkRecipe; true only when slot 0 is non-empty. Error NO_RESOURCE when empty. Pending products are placed only inside workCycle, so with an empty slot 0 they wait (Java behaviour; see open questions).
Output full: tryAddPending fails, NO_SPACE_INVENTORY, the pending list keeps the product, nothing is consumed.
Input run-out: slot 0 empty, NO_RESOURCE, no work.
No store: no tank; the energy store is the TilePowered buffer (engines slice).

Saved: sockets (writeToNBT), and PendingProducts list (each entry: byte Slot index, stack). currentRecipe not saved (rebuilt by checkRecipe). Items by the base inventory.

### machines_a: Thermionic fabricator

Block: BlockFactoryPlainType meta 0 (plain model, faces set in preInit). Tile: TileFabricator extends TilePowered, ctor `TilePowered("fabricator", 1100, 3300)`, setEnergyPerWorkCycle(200). Ticks per work cycle not set in this class (TilePowered default, engines slice). Implements ISidedInventory, ILiquidTankTile, IFluidHandler, ISlotPickupWatcher.

Constants: MAX_HEAT 5000.

Tank: moltenTank FilteredTank(8000, Fluids.GLASS) (molten glass, the fluid of fluid_glass in map_core), tankMode INTERNAL. Only the smelting step fills it. Whether pipes may fill/drain it depends on the StandardTank INTERNAL mode, not read here (open question).

Slots (InventoryFabricator, 30 slots):
- 0 metal input, SlotFiltered at (26,21): accepts an item that findMatchingSmelting matches. Insert only.
- 1 plan, SlotFiltered at (139,17): accepts FabricatorRecipeManager.isPlan (identical item to any recipe plan). Insert only.
- 2 result, SlotOutput at (139,53): insert refused; extract only (slot 2, any side).
- 12-29 storage, 2 rows of 9 at (8+k*18, 84+i*18): accepts any stack that is not a plan and not a smeltable metal. Ingredients kept here.
- Ghost crafting grid: 3x3 SlotCraftMatrix at (67+k*18, 17+l*18), InventoryGhostCrafting(this, 9), cells 0-8 (cell index k+3l). Ghost cells as in the carpenter.
- ReservoirWidget at (26,48), tank index 0 (the molten tank).
- Player inventory at (8,129) (ContainerLiquidTanks).

Sides: insert slot 0, slot 1 and slots 12-29 (rules above) from every side; extract slot 2 from every side.

Gauges (GuiFabricator, fabricator.png, GUI height 211):
- Heat (level, stores heat 0-5000): drawn when h > 0, at GUI (55, 17+52-h), texture (192, 52-h), size 4 x h, h = heat x 52 / 5000 (integer, getHeatScaled(52)). Grows upward, bottom at y 69.
- Melting point (target marker, not a store): drawn when m > 0, at GUI (52, 15+52-m), texture (196, 0), size 10 x 5, m = getMeltingPoint() x 52 / 5000 (getMeltingPointScaled(52)). Marks the melting point of the metal in slot 0 (or of the molten tank's last melt). Bottom at y 67.
- Reservoir: ReservoirWidget at (26,48), molten tank index 0.

getMeltingPoint(): if slot 0 is non-empty: the smelting recipe's melting point, or 0 if none; else if molten amount > 0: the stored meltingPoint field; else 0.

updateServerSide (each tick, server, after super):
1. If the molten tank is not full: trySmelting. Slot 0 item with a smelting recipe whose meltingPoint <= heat, and moltenTank.canFill(recipe product): remove one item from slot 0, fill the product (recipe product amount) into the tank, set the stored meltingPoint = recipe meltingPoint. Heat only gates it; no other check.
2. If the molten tank is not empty and heat < getMeltingPoint() - 100: drain 5 mB from the molten tank (lost; the molten glass cools away).
3. Heat cooling: heat > 2500 gives heat -= 2; else heat > 0 gives heat -= 1.

workCycle (returns true always, so a cycle is always counted):
1. heat += 100, capped at 5000.
2. craftResult().

Heat rises only through workCycle; cycles run while hasWork is true.

Recipe (FabricatorRecipeManager.findMatchingRecipe(plan, ghost grid)): first recipe whose plan is null or crafting-equivalent to slot 1, and whose ingredients match the 3x3 ghost grid by RecipeUtil.matches(ingredients, width, height, grid). HashSet order, first match wins. getRecipe() (used by craftResult and getResult): returns null when the molten tank has a different fluid than the recipe liquid (liquid non-null and not containsFluid(recipe liquid)). Java hazard: getRecipe calls recipe.getLiquid() even when the recipe is null, so a null recipe with molten glass in the tank throws; the port must guard this.

hasWork (each tick): recipe = findMatchingRecipe(slot 1, ghost grid). No recipe: NO_RECIPE, returns false. Recipe: NO_RESOURCE_INVENTORY if removeFromInventory(grid, null, doRemove=false) fails; NO_RESOURCE_LIQUID if moltenTank.canDrain(recipe liquid) fails. Returns true whenever a recipe matches, even when the items or the liquid are missing (the Java keeps working: it heats and spends energy). Open question.

craftResult (inside each work cycle):
1. myRecipe = getRecipe(); null stops.
2. result = getResult() (recipe output copy). Needs result non-null and slot 2 empty (no output = no craft; the slot 2 check does not stop hasWork).
3. removeFromInventory(grid 9 cells, doRemove=false) must pass (ingredients in 12-29) and moltenTank.canDrain(recipe liquid); then removeFromInventory(grid, doRemove=true) (ingredients taken from 12-29; removeSets with the owner player not used for the grid), moltenTank drains recipe liquid amount, plan slot 1: if the plan item is an ICraftingPlan, it becomes planUsed(plan, result) (may be null: the plan is consumed), slot 2 = result.

Metal run-out: slot 0 empty: no smelting, nothing melts; the molten tank drains only by cooling.
Molten run-out: canDrain fails: NO_RESOURCE_LIQUID; no craft; heat still rises.
Ingredients run-out: NO_RESOURCE_INVENTORY; no craft; heat still rises.
Output full: slot 2 holds a result: craft skipped (no error set); heat still rises.
Store full (8000 mB molten): no smelting (trySmelting skipped when full); the metal waits in slot 0.

Saved: Heat (int), tankManager (molten tank), ghost grid (craftingInventory). NOT saved: meltingPoint (after reload it reads 0 until the next smelt; getMeltingPoint then reports 0 for a non-empty tank). Items by the base inventory. The client gets heat (GUI net id 0) and meltingPoint (net id 1) through getGUINetworkData / sendGUINetworkData.

### machines_a: Recipe managers (matching rules only; tables in map_core)

- Carpenter (CarpenterRecipeManager, static set): addRecipe(time, liquid, box, product, materials) (liquid and box may be null). isBox(stack) = identical item to any recipe box. getRecipeFluids() = the liquids of all recipes (feeds the tank filter). Matching rule in "machines_a: Carpenter".
- Centrifuge (CentrifugeRecipeManager, static set): addRecipe(timePerItem, input, map product->probability). findMatchingRecipe(stack): first recipe whose input is ItemStackUtil.isCraftingEquivalent to the stack (wildcard rules of that helper not read). Recipe holds processingTime, input, outputs.
- Fabricator (FabricatorRecipeManager): recipes hold plan (may be null), liquid (FluidStack), ingredients 3x3 shaped with width/height, crafting output. isPlan = isIdenticalItem to any plan. findMatchingRecipe(plan, grid) as in the fabricator section.
- Fabricator smelting (FabricatorSmeltingRecipeManager): FabricatorSmeltingRecipe(resource, molten FluidStack, meltingPoint). findMatchingSmelting(stack) = first recipe with isCraftingEquivalent(resource, stack). Null for null input. Smelting table in map_core ("Fabricator smelting").
- Bottler: no table. Recipe derived from FluidHelper.getFilledContainer(tank fluid, empty can) as above.
- Recipe managers keep sets in HashSet order: where two recipes match, the first one iterated wins; not defined by the Java (port: keep the recipe list order from the content file).

### machines_b

# Forustry machines_b: fermenter, moistener, squeezer, still, rain tank, rainmaker

Source: forestry_1.7.10-4.2.16.64 (NEW). Classes: factory/tiles (TileFermenter, TileMoistener, TileSqueezer, TileStill, TileRaintank), core/tiles (TileMill), factory/tiles TileMillRainmaker, factory/inventory, factory/gui, factory/recipes managers. Recipes and mode defaults: planning/mods/forustry.parts/map_core.md (not repeated here). Energy numbers are the Java values in Forustry energy units; the RF conversion belongs to `engines-powered-base`.

Power: fermenter, squeezer and still extend TilePowered (`engines-powered-base`). Moistener, raintank and rainmaker extend TileBase: no energy.

### machines_b: Fermenter
- Class TileFermenter extends TilePowered (`super("fermenter", 2000, 8000)`), energy per work cycle 4200 (`setEnergyPerWorkCycle(4200)`).
- Tanks: resourceTank FilteredTank 10000, filter FermenterRecipeManager.recipeFluidInputs, mode INPUT. productTank FilteredTank 10000, filter recipeFluidOutputs, mode OUTPUT. tankManager(resource, product).
- Items (InventoryFermenter, 5 slots, name "Items"):
  - 0 resource (SlotFiltered 85,23): accepts FermenterRecipeManager.isResource (any recipe resource, crafting-equivalent). Taken into the recipe when a recipe starts.
  - 1 fuel (SlotFiltered 75,57): accepts FuelManager.fermenterFuel key (fertilizer compound, compost).
  - 2 can output (SlotOutput 150,58): extract only, every side.
  - 3 can input (SlotFiltered 150,22): accepts fillable containers; filled from product tank into slot 2.
  - 4 liquid input (SlotFiltered 10,40): accepts a container whose fluid the tank manager accepts; drained into resourceTank.
- Sides: canSlotAccept as above on every side; canExtract (func_102008_b) is slot 2 only, any side. Fluid: fill() goes into resourceTank only; canDrain/drain go through tankManager with the side (TankMode: resource INPUT, product OUTPUT; the side rule is rekkit_core::fluid's).
- updateServerSide: every 20 ticks, drainContainers(tankManager, this, 4) (slot 4 into resourceTank), then fillContainers(tankManager, this, 3, 2, product fluid) if product is non-empty (slot 3 empty into slot 2 filled).
- Matching: checkRecipe (only when currentRecipe == null) takes slot 0 and resourceTank fluid into FermenterRecipeManager.findMatchingRecipe(resource, fluid). Match = isCraftingEquivalent(recipe resource, slot 0) AND fluid non-null AND fluid.isFluidEqual(recipe fluid resource). Recipes added without a liquid use water 1000. On match: fermentationTime = fermentationTotalTime = recipe.getFermentationValue(); currentResourceModifier = item's IVariableFermentable modifier (1.0 otherwise); slot 0 loses 1.
- checkFuel (when fuelBurnTime <= 0): slot 1 item found in FuelManager.fermenterFuel: fuelBurnTime = fuelTotalTime = burnDuration; fuelCurrentFerment = fermentPerCycle; slot 1 loses 1.
- hasWork (order): checkRecipe, checkFuel; flags hasRecipe, hasFuel (fuelBurnTime > 0), hasResource (fermentationTime > 0 or slot 0 non-null), hasFluidResource (resourceTank.canDrain(fuelCurrentFerment)), hasFluidSpace (productTank.canFill(output, productAmount), with the productAmount formula below). Errors: NO_RECIPE, NO_FUEL, NO_RESOURCE, NO_RESOURCE_LIQUID, NO_SPACE_TANK. Returns all five.
- workCycle (one work cycle): fermented = min(fermentationTime, fuelCurrentFerment); productAmount = round(fermented * recipe.getModifier() * currentResourceModifier); productTank.fill(output, productAmount); fuelBurnTime--; resourceTank.drain(fuelCurrentFerment); fermentationTime -= fuelCurrentFerment. If fermentationTime > 0 return false (cycle done, recipe continues). Else currentRecipe = null and return true (recipe finished).
- When input runs out: no resource item and fermentationTime 0 gives NO_RESOURCE, no work. When fuel runs out: fuelBurnTime 0 gives NO_FUEL, no work; the recipe keeps its fermentationTime. When resource fluid runs out: NO_RESOURCE_LIQUID. When the product tank has no room for the cycle's amount: NO_SPACE_TANK, no work.
- Gauges (TileFermenter GUI, GuiFermenter): two TankWidgets, resource at (35,19) and product at (125,19). Fuel gauge: x = left+98, y = top+46+17-fuelRemain, texture (176, 95-fuelRemain), size 4 x fuelRemain, fuelRemain = getBurnTimeRemainingScaled(16); kind: a STORE burning down (fuel left), grows upward from its base. Fermentation gauge: x = left+74, y = top+32+17-bio, texture (176, 77-bio), size 4 x bio, bio = getFermentationProgressScaled(16); kind: PROGRESS, grows upward. (The formulas of getBurnTimeRemainingScaled and getFermentationProgressScaled, TileFermenter 195-201, were not read; the scale is by fuelBurnTime/fuelTotalTime and fermentationTime/fermentationTotalTime as their names say, unverified.)
- GUI network sync: getGUINetworkData ids 0 fuelBurnTime, 1 fuelTotalTime, 2 fermentationTime, 3 fermentationTotalTime.
- Saved: NBT (func_145841_b / func_145839_a) and writeData/readData for the client.
- Constructor slot wiring as above; fuel and recipe values are map_core's (fertilizer value 56 per cycle, 200 cycles; compost 48, 250).

### machines_b: Moistener
- Class TileMoistener extends TileBase (no energy). Tank: resourceTank FilteredTank for water (FluidRegistry.WATER), 10000 (map_core); tankManager.
- Items (InventoryMoistener, 12 slots):
  - 0-5 stash (SlotFiltered at x 39/57/75, y 16 and 34): accepts only FuelManager.moistenerResource keys (wheat, mouldy wheat, decaying wheat). Extract: any stack that is not a moistener resource (products).
  - 6-8 reservoir (SlotFiltered at 39/57/75, y 58): same filter as stash; holds aging stock (stages). Extract: not a moistener resource (products only).
  - 9 working (SlotWorking at 105,37): one item being aged. No canInsert via the filter, no extract.
  - 10 fluid container input (SlotFiltered at 143,55): accepts a container whose fluid the tank accepts (water). Drained by drainContainers(tank, slot 10, 10 mB) every 20 ticks. Extract: always.
  - 11 resource (SlotWatched at 143,19): accepts MoistenerRecipeManager.isResource (exact item match, isIdenticalItem). No extract.
- Sides: canExtract = slot 10 always; slots 0-8 extractable when the stack is not a moistener resource; others none. Insert follows canSlotAccept.
- updateServerSide, every server tick (order):
  1. Every 20 ticks drain slot 10 into the tank.
  2. lightvalue = world light at (x, y+1, z). gloomy = lightvalue <= 11. If not gloomy: error NOT_DARK and no work.
  3. speed from light: >= 9 gives 1; >= 7 gives 2; >= 5 gives 3; else 4 (ticks subtracted per tick).
  4. If burnTime > 0 and pendingProduct == null: if the tank is empty, error NO_RESOURCE_LIQUID and stop; checkRecipe (slot 11); no recipe stops. Else drain 1 mB water; burnTime -= speed; productionTime -= speed; when productionTime <= 0: pendingProduct = currentProduct, slot 11 loses 1, resetRecipe, tryAddPending.
  5. Else if pendingProduct != null: tryAddPending (InventoryUtil.tryAddStack of the product; failure sets NO_SPACE_INVENTORY and keeps the product pending).
  6. Else if rotateWorkingSlot() returns true: checkRecipe; if slot 9 holds a moistener resource: burnTime = totalTime = moistenerValue (this is the ageing time for the item).
  7. Else rotateReservoir().
  Error NO_RECIPE is set when there is no recipe.
- rotateWorkingSlot: if slot 9 holds an item, the deposit is its product (res.product for a moistener resource, else the item itself). Target = first reservoir slot (6-8) holding the same item with room, or empty (getFreeSlot with emptyOnly false). None: NO_SPACE_INVENTORY, return false. Else put or add one; slot 9 loses 1. If slot 9 still holds an item return true. Else take the reservoir resource with the lowest stage (getNextResourceSlot(6, 9)) into slot 9 (one item); none: NO_RESOURCE and return false.
- rotateReservoir (runs when nothing else does): moves non-resource items from reservoir (6-8) into empty stash slots (0-5). Then for each shifted slot (or 2 times when none shifted), moves the lowest-stage resource from the stash (0-5) into a reservoir slot (empty: move the stack; same item: merge). This is how stash stock reaches the reservoir.
- Matching: findMatchingRecipe(item): first recipe whose resource isCraftingEquivalent to the item. isResource (slot 11): isIdenticalItem to any recipe resource.
- Products and time: resetRecipe sets productionTime = timePerItem = recipe.getTimePerItem(). Product and times: map_core (wheat to mouldy wheat, 300; mouldy to decaying, 600; decaying to mulch, 900).
- Gauges (GuiMoistener): water TankWidget at (16,16). Production gauge (only while isProducing, productionTime > 0): x = left+124, y = top+36, texture (176,74), size (16 - i1) x 16, i1 = getProductionProgressScaled(16): kind PROGRESS. Working gauge (only while isWorking: burnTime > 0 and tank non-empty): x = left+93, y = top+18+i1, texture (176, 92+i1), size 29 x (54-i1), i1 = getConsumptionProgressScaled(54): kind STORE burning down (the ageing time left). The formulas of getProductionProgressScaled and getConsumptionProgressScaled (TileMoistener 367-373) were not read; direction as drawn.
- Light dependence is the only speed input: lightvalue decides both whether it works (dark) and speed (1 to 4 ticks per tick). Humidity: none in this class (the water is the only humidity input; the rain tank's water is fed by hand or pipe).
- GUI sync ids 0 burnTime, 1 totalTime, 2 productionTime, 3 timePerItem.
- Saved: NBT and writeData/readData (burnTime, totalTime, productionTime, timePerItem, currentProduct, pendingProduct, tank).

### machines_b: Squeezer
- Class TileSqueezer extends TilePowered; implements ISocketable (1 socket, InventoryAdapter "sockets" of 1), ISpeedUpgradable. Constants: TICKS_PER_RECIPE_TIME 1, ENERGY_PER_RECIPE_TIME 200, ENERGY_PER_WORK_CYCLE 2000 (the constructor sets the TilePowered values; map_core: squeezer ("squeezer", 1100, 5000)).
- Tank: productTank StandardTank, mode OUTPUT, 10000 (map_core). tankManager(productTank).
- Items (InventorySqueezer, 12 slots):
  - 0-8 resources (ContainerSqueezer SlotFiltered 3x3 at x 17/35/53, y 21/39/57): accepts non-empty containers where SqueezerRecipeManager.canUse(stack) is true (a recipe input, crafting-equivalent with flags true,false; or a filled container of a container recipe). Empty containers are refused. Extract: none.
  - 9 remnant (SlotOutput 97,60): extract only, every side. Remnants are added by addRemnant.
  - 10 can input (SlotFiltered 147,24): accepts empty containers (FluidHelper.isEmptyContainer). Filled from the product tank into slot 11 every 20 ticks (fillContainers(tank, slot 10, 11)).
  - 11 can output (SlotOutput 147,60): extract only, every side.
- Sides: canExtract slots 9 and 11 only, every side. Insert as canSlotAccept.
- updateServerSide: super (TilePowered), then every 20 ticks inventory.fillContainers(productTank fluid, tankManager).
- Matching (checkRecipe, run by hasWork): if slots 0-8 hold anything, a current recipe still matching (ItemStackUtil.containsSets(current inputs, slots, true, false) > 0) keeps itself; else SqueezerRecipeManager.findMatchingRecipe(slots). findMatchingRecipe: for each stack in slots 0-8 in order: findMatchingContainerRecipe(stack) (filled container to empty container via FluidHelper.getEmptyContainer, looked up in containerRecipes); if the container recipe yields a recipe for that stack, return it. Then the first recipe where containsSets(recipe inputs, slots, false, false) > 0 (a full set of inputs present, no partial sets).
- On recipe change: setTicksPerWorkCycle(recipe.getProcessingTime() * 1) and setEnergyPerWorkCycle(processingTime * 200). Time per recipe default 10 (map_core): 10 ticks and 2000 energy per cycle. Energy per cycle is therefore the processing time times 200 (ENERGY_PER_RECIPE_TIME).
- hasWork (order): checkRecipe; hasResources (slots 0-8 not empty); if hasResources: hasRecipe = currentRecipe != null; canFill = productTank.canFill(recipe fluid output); if the recipe has remnants, canAdd = inventory.addRemnant(remnants, false) (room in slot 9). Errors: NO_RESOURCE, NO_RECIPE, NO_SPACE_TANK, NO_SPACE_INVENTORY. Returns hasResources && hasRecipe && canFill && canAdd.
- workCycle: removeResources(recipe inputs) from slots 0-8 (InventoryUtil.removeSets, one set, from a mapper of slots 0-8, with player); if that fails, return false (cycle not done, no output). Else productTank.fill(fluid output); if the recipe has remnants and random < remnantsChance: addRemnant(copy, true) into slot 9. Return true. The remnant room is checked in hasWork even when the roll fails.
- When input runs out: NO_RESOURCE, no work. When the output tank has no room: NO_SPACE_TANK, no work (inputs stay). When remnant slot 9 is full and the recipe has remnants: NO_SPACE_INVENTORY, no work. Liquid output is only drained by the tank manager (side rule in rekkit_core::fluid).
- Gauges (GuiSqueezer): product TankWidget at (122,18); socket widget at (75,20) for socket 0 (ISocketable). Progress gauge: x 75, y 41, texture (176,60), size progress x 18, progress = getProgressScaled(43) (TilePowered base; formula not read here); kind PROGRESS, grows rightward.
- Circuit socket: one socket (getSocketCount), type via getSocketType (ICircuitSocketType; not read; circuits slice). Socket data is saved with setSocket/getSocket.
- GUI sync: writeGuiData/readGuiData (socket and progress data).

### machines_b: Still
- Class TileStill extends TilePowered; ENERGY_PER_RECIPE_TIME 200. Tanks: resourceTank FilteredTank (INPUT, 10000), productTank FilteredTank (OUTPUT, 10000), tankManager(resource, product), bufferedLiquid FluidStack (input held inside the machine), map_core: still ("still", 1100, 8000).
- Items (InventoryStill, 3 slots):
  - 0 product (SlotOutput 150,54): extract only, every side; receives filled containers from slot 1.
  - 1 empty container input (SlotFiltered 150,18): accepts isEmptyContainer; filled from the product tank into slot 0 by updateServerSide.
  - 2 liquid input (SlotFiltered 10,36): accepts a container whose fluid the tank accepts; drained into resourceTank every 20 ticks.
- Sides: canExtract slot 0 only, every side. Insert as canSlotAccept (slot 1 empty container, slot 2 accepted fluid container).
- updateServerSide: super, then every 20 ticks: drainContainers(tank, slot 2) and fillContainers(product, slot 1 to slot 0).
- Matching (checkRecipe, run by hasWork): recipeLiquid = bufferedLiquid if set, else resourceTank fluid. If not StillRecipeManager.matches(current recipe, recipeLiquid): currentRecipe = StillRecipeManager.findMatchingRecipe(recipeLiquid); energy per work cycle = 200 * cyclesPerUnit; ticks per work cycle = cyclesPerUnit (0 with no recipe). findMatchingRecipe: null fluid gives null; else first recipe with matches (fluid.containsFluid(recipe input)).
- hasWork (order): checkRecipe; hasRecipe; hasTankSpace = productTank.canFill(recipe output); if bufferedLiquid == null: drainAmount = cyclesPerUnit * input.amount; hasLiquidResource = resourceTank.canDrain(drainAmount); if so, bufferedLiquid = (input, drainAmount) and resourceTank drains it. The drain happens BEFORE the output room check: a full output still takes one unit of input into the buffer. Errors: NO_RECIPE, NO_SPACE_TANK, NO_RESOURCE_LIQUID. Returns hasRecipe && hasLiquidResource && hasTankSpace.
- workCycle: cycles = cyclesPerUnit; product = output with amount output.amount * cycles, productTank.fill(product, true); bufferedLiquid = null; return true.
- When input runs out: NO_RESOURCE_LIQUID (no drain); a buffered unit already taken keeps the machine going to the output. When output is full: NO_SPACE_TANK; the input is buffered but not used until room exists.
- Gauges (GuiStill): two TankWidgets, resource at (35,15), product at (125,15). Fixed icon: texture (176,60) 14 x 14 at (81,57), no value. Progress gauge drawn only while getWorkCounter() > 0: x 84, y top+17+m, texture (176, 74+m), size 4 x (17-m), m = getProgressScaled(16) (TilePowered base; formula not read here); kind PROGRESS, drawn as a column from the bottom.
- GUI sync: TilePowered data only.

### machines_b: Rain tank
- Class TileRaintank extends TileBase; no energy. Tank: resourceTank FilteredTank water 30000 (FluidRegistry.WATER), tankManager(resource).
- Items (InventoryRaintank, 3 slots): 0 input (SlotFiltered 116,19): accepts a container that water can fill (FluidHelper.getFilledContainer(water 1000, stack) != null). 1 output (SlotOutput 116,55): extract only, every side.
- Sides: canExtract slot 1 only. Fluid: fill into resourceTank (water only); drain and canDrain via tankManager with side.
- Biome check (func_145829_t, on load/validate): isValidBiome = BiomeHelper.canRainOrSnow(biome at x,z); not valid gives NO_RAIN_BIOME.
- updateServerSide, every 20 ticks (rain tank fill):
  - errors: NO_RAIN_BIOME (not isValidBiome); NO_SKY_RAIN_TANK (no sky at y+1: world canBlockSeeTheSky); NOT_RAINING (world not raining).
  - if no error (errorLogic.hasErrors() false): resourceTank.fill(water 10 mB, true). So one fill of 10 mB per 20 ticks while raining under sky in a rain biome: 30000 mB needs 60000 ticks (about 50 minutes) from empty.
  - Input slot check: if slot 0 item changed, fillingTime = 0 and usedEmpty reset.
  - If not isFilling: fillContainers(tank, slot 0 to 1, water, simulate): on SUCCESS, fillingTime = 12. If filling: fillingTime--; when <= 0, fill for real (slot 0 to slot 1); on SUCCESS fillingTime = 0. So one container takes 12 checks (240 ticks) to fill.
- Matching: none (fills water only).
- When not raining: NOT_RAINING, tank stops. When the biome is dry: NO_RAIN_BIOME. When the tank is full: fill is refused (no error code in Java; the tank refuses).
- Gauge (GuiRaintank): water TankWidget at (53,17). Fill gauge, drawn only while isFilling(): x 80, y 39, texture (176,74), size (24 - p) x 16, p = getFillProgressScaled(24) (TileRaintank 127-129, not read); kind PROGRESS.
- GUI sync id 0 fillingTime.
- Saved: NBT, writeData/readData, fillingTime, usedEmpty.

### machines_b: Rainmaker (TileMill)
- Base class TileMill extends TileBase (`super(hintKey)`, speed 0.01 by default). Fields: speed (float), stage (0, 1 or 2), charge (0 to 7), progress (float).
- TileMillRainmaker extends TileMill; fields duration (int), reverse (boolean). No energy.
- Item slot (InventoryRainmaker, 1 slot "items"): slot 0 accepts a rain substrate (FuelManager.rainSubstrate key) only when charge == 0 and progress == 0.0, and: if it is raining, only a reverse substrate (dissipation); if not raining, only a non-reverse substrate (iodine). Extract: none specified in the Java (no func_102008_b override: rekkit side rule, see Open questions).
- Setter of slot 0 with a substrate (func_70299_a): addCharge(substrate) if the substrate item matches (metadata).
- openGui (right-click with the held item): if the held item is a rain substrate with charge == 0 and matches: addCharge(substrate) and one is removed from the held stack. The weather check of the slot path is NOT applied here (Java quirk, kept as is in the spec: the port asks on open).
- addCharge: charge = 1; speed = substrate.speed; duration = substrate.duration; reverse = substrate.reverse; send update.
- update (TileMill.update, every server tick via updateServerSide):
  - If charge <= 0: if stage > 0 progress += speed. progress > 0.5: stage = 2. progress > 1.0: progress = 0, stage = 0.
  - Else (charged): progress += speed; if stage <= 0: stage = 1. If progress > 0.5 and stage == 1: stage = 2; if charge < 7: charge++ (one per half cycle). If progress > 1.0: progress = 0, stage = 0; if charge >= 7: activate().
  - Cycle length is 1 / speed ticks (100 ticks at 0.01, about 13 ticks at 0.075). Charging takes about 6 full cycles after addCharge (charge 1 to 7).
- activate (server side only changes the world; client only draws): if reverse: world.setRaining(false). Else world.setRaining(true) and world.setRainTime(duration). Then charge = 0, duration = 0, reverse = false, sendNetworkUpdate. Client: thunder sound and four explosion particles.
- Substance table (values from map_core, read here for the effect): iodine charge (non-reverse): sets rain on for its duration (10000 ticks) at speed 0.01. Dissipation charge (reverse): stops rain at speed 0.075; its duration is stored but not used by the reverse branch.
- Saved: NBT: Charge, Progress, Stage, Duration, Reverse (plus TileMill's own fields); writeData/readData.
- No GUI of its own beyond openGui; TileMill getGui/getContainer: the rainmaker's getGui and getContainer (TileMillRainmaker 105-112) open the inventory (not read; standard slot container).

### machines_b: Recipe managers (matching rules)
- Fermenter (FermenterRecipeManager): see Fermenter. Recipes and fluids as map_core.
- Moistener (MoistenerRecipeManager): findMatchingRecipe = isCraftingEquivalent(recipe resource, item). isResource (slot 11) = isIdenticalItem.
- Squeezer (SqueezerRecipeManager): canUse(stack) = isCraftingEquivalent(recipe input, stack, true, false) for any recipe input, or findMatchingContainerRecipe(stack) != null. findMatchingContainerRecipe(filled) = containerRecipes.get(FluidHelper.getEmptyContainer(filled)). findMatchingRecipe(items) = container recipe first (per stack), then the first recipe with containsSets(inputs, items, false, false) > 0. Recipes and container recipes: map_core.
- Still (StillRecipeManager): findMatchingRecipe(fluid) = null for null, else first recipe with matches; matches(recipe, fluid) = fluid.containsFluid(recipe input). Recipes: map_core.
- Raw matching flags of ItemStackUtil.containsSets and isCraftingEquivalent are rekkit_core::inventory's; the parameters' meanings here are "as the Java passes them".

## Not read
- TilePowered base (engines-powered-base): getProgressScaled, getWorkCounter, ticks and energy buffer rules, updateOnInterval.
- TileFermenter 195-201 and 127-129 of TileRaintank, TileMoistener 367-373, TileStill ctor, TileSqueezer ctor, TileMillRainmaker getGui/getContainer.
- Side rules inside TankManager and InventoryUtil.tryAddStack (its slot-range arguments on the moistener product: 10, 1, true).
- ContainerLiquidTanks, ContainerLiquidTanksSocketed base classes; GuiForustryTitled size.

## Open questions
1. Moistener product placement: tryAddPending calls InventoryUtil.tryAddStack(this, product, 10, 1, true); the target slot range is not read (stash 0-5 expected). Confirm in the ticket for the moistener.
2. Rainmaker slot 0 extraction: no canExtract override; default side rule applies. Confirm whether a substrate can be removed.
3. Still and fermenter fluid sides: the TankManager side rule decides which pipe may drain the input tank (INPUT mode). Left to rekkit_core::fluid.
4. Raintank hint text says it needs energy; the Java has no energy code (TileBase). Taken as no energy.

### mail

# forustry part mail: letters, postage, mailbox, trade station

Source: NEW = `assets/decompiled/forestry_1.7.10-4.2.16.64/forustry/mail/` (wins), with `forustry/plugins/PluginMail.java`. Numbers are the Java's line ranges as read. "not read" marks what this pass did not open. Goods numbers (stamp tiers, PostOffice, ids) also in `map_goods.md`.

### Mail: letter item and states
Classes: `items/ItemLetter.java:24-80` (ItemWithGui), `LetterProperties.java:15-136`, `Letter.java:15-279`, `inventory/ItemInventoryLetter.java:23-128`.
- Item meta = `size << 4 | state`. State: FRESH 0, STAMPED 1, OPENED 2, EMPTIED 3. Size: EMPTY 0, SMALL 1, BIG 2 (`LetterProperties.java:124-135`).
- Icons: `mail/letter.<size>.<state>`, 12 textures (`registerIcons` 62-71). Creative list: all 12 metas, state outer, size inner (`getSubItems` 73-81).
- Use (`ItemLetter` 30-40, server): a stack of 1 opens the letter GUI; more than 1 gives chat `for.chat.mail.wrongstacksize`. Tooltip (57-65): no NBT gives `<gui.blank>`, else `letter.addTooltip`.
- Size from attachment count (`getSize(ILetter)` 115-122): 0 or 1 gives EMPTY, 2 to 5 gives SMALL, 6 or more gives BIG.
- `closeLetter` (25-49), run when the GUI closes (`ContainerLetter.func_75134_a` 54-65 first sets the sender to the closing player if the letter is not processed): OPENED with 0 attachments becomes EMPTIED. FRESH or STAMPED becomes STAMPED when `isMailable && isPostPaid`, else FRESH; their size is recomputed. OPENED and EMPTIED keep their size. Then meta and NBT are rewritten.
- `openLetter` (51-59): FRESH or STAMPED becomes OPENED, size kept. Called on the server when a processed letter's screen opens (`ContainerLetter` 41-43).
- `createStampedLetterStack` (19-23): a STAMPED stack of the letter's size; used for every letter the trade station makes.
- Letter NBT (`Letter.java` 38-68): `PRC` processed flag, `SDR` sender (MailAddress NBT), `CRC` recipient count (short), `RC<i>` recipients, `TXT` text, inventory of 22 slots. Slots 0-17 are attachments, 18-21 are postage stamps.
- Rules: `isMailable` (123-125) = not processed and recipients non-empty. `requiredPostage` (141-151) = 1 plus each non-null attachment. `isPostPaid` (128-138) = sum over postage slots of (stamp value x count) >= requiredPostage. `invalidatePostage` (106-110) empties slots 18-21 (done on the stored copy only). `addStamps` (154-156) puts stamps into 18-21.
- Letter slots (`ItemInventoryLetter.canSlotAccept` 99-108): processed letters accept nothing; slots 18-21 accept only `ItemStamps`; slots 0-17 accept anything that is not an ItemWithGui (no letters or catalogues inside a letter).
- Error states (`getErrorStates` 111-122): NO_RECIPIENT if no recipient; NOT_POST_PAID if not processed and not postpaid.

### Mail: letter screen
Classes: `gui/ContainerLetter.java:24-176`, `gui/GuiLetter.java:21-213`, `gui/widgets/AddresseeSlot.java`.
- Container (ctor 28-52): postage slots 18-21 are SlotFiltered, stack limit 1, at (150, 14+19i). Attachment slots 0-17 are SlotFiltered at (17+18j, 98+18i), i < 2, j < 9. Player inventory at (17,145). Carrier type starts as the first recipient's type.
- Fields (`GuiLetter` 40-54): address GuiTextField at (+46,+13), 93 x 13. Text GuiTextBox at (+17,+31), 122 x 57, 128 characters. When the carrier is TRADER, `drawTradePreview(18,32)` replaces the text box.
- Processed letter (`func_146976_a` 114-118): recipient drawn at (+49,+16), text at (+20,+34) wrapped to 119 wide, read only.
- Carrier type: the AddresseeSlot cycles PLAYER and TRADER (`advanceCarrierType` 79-93).
- Recipient (address field changes, `GuiLetter` 99-105): sends PacketLetterInfoRequest(name, type). Server `handleRequestLetterInfo` 95-103 sets recipient from `getRecipient` (105-119): PLAYER looks the name up in the server user cache, an unknown name gets a zero-UUID profile with that name; TRADER gives `MailAddress(name)`. If the recipient is null or a trader, `updateTradeInfo` (139-152) sends the station's TradeStationInfo (or null) back in PacketLetterInfoResponse.
- Text (`setText` 208-212): sent as PacketLetterTextSet on text focus change.
- Session vars: `mail.letter.recipient` and `mail.letter.addressee` restore the recipient on open (`setFromSessionVars` 186-199). The catalogue's Use button sets them.

### Mail: postage and stamps
Classes: `items/ItemStamps.java:9-28` (ItemOverlay, IStamps), `items/EnumStampDefinition.java:10-72`, `forustry/api/mail/EnumPostage.java:3-23` (not read beyond map_goods).
- Tiers (EnumPostage ordinal, value): P_0 0, P_1 1, P_2 2, P_5 5, P_10 10, P_20 20, P_50 50, P_100 100, P_200 200. Only 1, 2, 5, 10, 20, 50 and 100 have stamp items.
- Stamp items (EnumStampDefinition, id `stamps_<n>n`): P_1 stamps_1n (primary colour 4885671), P_2 stamps_2n (15255572), P_5 stamps_5n (10225415), P_10 stamps_10n (8114616), P_20 stamps_20n (16748593), P_50 stamps_50n (6566359), P_100 stamps_100n (14102970). Secondary colours 16777215 for P_1 to P_10, 16775133 for P_20 to P_100. `isSecret` (59-61) not read.
- `getFromPostage` (63-65) maps tier to definition. `ItemStamps.getPostage` (15-23) gives the tier of a stack; `get(def, n)` (25-27) makes a stack.
- Stamps are value (count x tier) on a letter or in a station. `getAnyStamp` (see post office) draws from the post office's collected postage.
- Stack limit and overlay defaults: not read.

### Mail: post office, delivery and saved data
Classes: `PostOffice.java:21-158` (world save "ForustryMail"), `PostRegistry.java:25-188` (static caches), `PostalCarrier.java:23-75`, `POBox.java:14-131` (save "POBox_" + address), `MailAddress.java:13-134`, `SaveEventHandlerMail.java:6-21` (load, save, unload hooks).
- `lodgeLetter(world, stack, doLodge)` (114-147), in this order: processed gives ALREADY_MAILED; not postpaid gives NOT_POSTPAID; not mailable gives NOT_MAILABLE. Then each recipient's carrier (by type; a missing carrier skips) runs `deliverLetter`; the first non-OK state returns. On OK, `collectPostage` (150-157) adds each stamp's count to `collectedPostage[tier]`, saves, and returns OK. Nothing is charged on a failure.
- Carriers: PLAYER goes to `storeInPOBox` (58-74): no box gives NO_MAILBOX. Otherwise `POBox.storeLetter` (51-60) stores a copy (processed, postage cleared, letter NBT written to the stack) with `tryAddStack` into 84 slots; a full box gives MAILBOX_FULL; an online recipient gets PacketPOBoxInfoUpdate. TRADER goes to `handleTradeLetter` (53-56): no station gives NO_MAILBOX, else `TradeStation.handleLetter(..., doLodge)`.
- Note: `storeInPOBox` takes no doDeliver flag, so a player letter is stored even when doLodge is false (see bugs).
- Delivery interval: none. Lodging is immediate.
- `getAnyStamp(max)` (90-111): walks tiers in ordinal order, takes min(max, collected[tier]), decrements, returns a stack of that tier.
- `PostRegistry`: `getPOBox` (36-47) reads the cache, then the world save `POBox_` + address. `getOrCreatePOBox` (49-63) creates, saves, caches and sends PacketPOBoxInfoUpdate to an online player. `getTradeStation` (75-90): null name gives null; else cache, else world save `TradePO_` + address; valid only if not invalidated; registers with the post office. `getOrCreateTradeStation` (92-103). `deleteTradeStation` (106-115): invalidate, uncache, deregister, delete the save file. `isValidTradeAddress` (66-68): non-null, TRADER, name matches `^[a-zA-Z0-9]+$`. `isAvailableTradeAddress` (71-73): no station of that name yet.
- `PostOffice` keeps `activeTradeStations` (LinkedHashMap). `refreshActiveTradeStations` (56-75) rebuilds it from the world folder's `TradePO_*.dat` files. `registerTradeStation` (78-82) and `deregisterTradeStation` (85-87).
- PostOffice NBT: `CPS0` to `CPS8` ints, one per EnumPostage ordinal (9 values).
- POBox NBT: `address` (MailAddress NBT) and the 84-slot letters inventory (InventoryAdapter "Letters", automation disabled). `getPOBoxInfo` (62-78): each stored letter counts as a player letter when its sender is a player, else a trade letter.
- MailAddress: constructors: a GameProfile gives PLAYER; a name gives TRADER (profile with null id and the name). NBT (126-133): `TP` type name, `profile` GameProfile NBT. Reading (109-123): unknown or missing type gives PLAYER with the zero-UUID profile.
- Restart: POBox and TradeStation are world-saved (WorldSavedData) and load on demand; the post office reloads its CPS counts and rebuilds its station list from the files. Letters keep their NBT.

### Mail: mailbox
Classes: `tiles/TileMailbox.java:27-111`, block `BlockMailType.MAILBOX` (meta 0, `BlockMailType.java:11-40`), `gui/ContainerMailbox.java:16-47`, `gui/GuiMailbox.java` (no drawing of its own).
- Link (`updateServerSide` 53-58): once, creates the owner's POBox (`getOrCreateMailInventory`).
- Box (`getOrCreateMailInventory` 60-67; server gets the POBox): the container passes the OPENING player's profile (`ContainerMailbox` 21-35). Each player who opens a mailbox sees their own box, not the owner's.
- Right-click (`openGui` 36-50, server): a letter in hand goes to `tryDispatchLetter` (69-79: `lodgeLetter` with doLodge true; a non-letter gives NOT_MAILABLE). OK removes one from the held stack. Not OK sends chat `for.chat.mail.<identifier>` and keeps the letter. Anything else opens the GUI.
- GUI: 84 SlotOutput at (8+18j, 8+18i), j < 12 (columns), i < 7 (rows). Player inventory at (35,145). Players take letters out; the box has no automation.
- `hasMail` (82-92): any filled slot in the box.
- Hoppers: none (box automation disabled).
- Triggers: `getExternalTriggers` (BuildCraft statements) is outside this slice; named only.

### Mail: mail alert
Classes: `EventHandlerMailAlert.java:13-34`, `gui/GuiMailboxInfo.java:14-88`, `POBoxInfo.java:3-15`, `network/packets/PacketPOBoxInfoUpdate.java`.
- Login (server, `handlePlayerLoggedIn` 24-33): getOrCreatePOBox for the player, then PacketPOBoxInfoUpdate.
- Client render (END phase, 15-21): when a world is loaded and an info is held, `render()`.
- `render` (26-52): only when the info is non-null, `Config.mailAlertEnabled` and `hasMail`. x = 0, or screen width minus 98 when XPosition is RIGHT. y = 0, or screen height minus 17 when YPosition is BOTTOM. Draws `mailalert.png` (textures/gui) 98 x 17 at (x,y), uv (0,0). Player letter count at (x+27 + centred in 22 px, y+5), trade letter count at (x+75 + centred in 22 px, y+5), colour 16777215.
- `setPOBoxInfo` (62-77): plays `random.levelup` when the info has mail and is new or its counts changed.
- Config defaults (mailAlertEnabled, mailAlertXPosition, mailAlertYPosition): not read.

### Mail: catalogue
Classes: `items/ItemCatalogue.java:9-19` (ItemWithGui, GUI `GuiCatalogue`, container `ContainerCatalogue`), `gui/ContainerCatalogue.java:26-187`, `gui/GuiCatalogue.java:20-150`.
- Station list (`rebuildStationsList` 56-70): every active station with a trade good and a state in the current filter. Filters (static 178-186): index 0 all states, 1 online (state OK only, the default), 2 offline (every other state). Names `all`, `online`, `offline`.
- Paging and filter: `nextPage` 72-79, `previousPage` 81-88, `cycleFilter` 90-97. Selection packets from the GUI: 0 next, 1 previous, 2 cycle (`handleSelectionRequest` 163-176).
- `updateTradeInfo` (104-115): shows the selected station's TradeStationInfo, or null.
- Page label `%s / %s` at (width - 72, 12).
- Buttons (`func_146284_a` 124-149): 0 close, 2 next page, 3 previous page, 4 cycle filter (label `gui.mail.filter.<ident>`), 5 Use: sets session vars recipient = station name and addressee = TRADER, then closes. Use is enabled only when the station state is OK.
- No station shown: `drawNoTrade`.

### Mail: stamp collector
Classes: `tiles/TileStampCollector.java:15-50` (block `BlockMailType.PHILATELIST`, meta 2), `inventory/InventoryStampCollector.java:8-21`, `gui/ContainerStampCollector.java:9-20`, `gui/GuiStampCollector.java` (no drawing of its own).
- Tick (`updateServerSide` 22-39), every 20 ticks: if filter slot 0 is empty, `getAnyStamp(1)` (any tier). If it holds a stamp, `getAnyStamp(tier of filter, 1)`. If the stamp is not null, `stowInInventory(stamp, inventory, true, 1, 27)` into buffer slots 1 to 27. The stow's leftover is ignored (see bugs).
- Slots: filter slot 0 SlotFiltered at (80,19). Buffer 1-27 SlotOutput at (8+18j, 46+18i), i < 3, j < 9. Player inventory at (8,111).
- Accepts only stamps in every slot (`canSlotAccept` 18-20).
- Restart: the buffer is in the tile's inventory, saved with the tile (TileForustry NBT, not read).
- No recipe in `PluginMail.registerRecipes`.

### Mail: trade station
Classes: `TradeStation.java:29-504` (WorldSavedData "TradePO_" + address; 40-slot inventory `InventoryTradeStation`), `tiles/TileTrader.java:37-278` (block `BlockMailType.TRADESTATION`, meta 1), `gui/ContainerTrader.java:12-53`, `gui/GuiTrader.java:9-33`, `gui/ContainerTradeName.java`, `gui/GuiTradeName.java:11-73`, `commands/CommandMail.java` (`CommandMailVirtualize` 63-92).
- Slots (station inventory; the tile shows it when linked): 0 trade good; 1-4 offer (the price, a set of stacks); 5-10 paper (6 slots); 11-14 stamps (4); 15-29 receive buffer (15); 30-39 send buffer, the trade good's stock (10). SLOT_SIZE 40.
- Screen (`ContainerTrader` 13-48): trade good at (78,109), SlotForustry, blockShift. Offer 1-4 at (69,55), (87,55), (69,73), (87,73), blockShift. Stamps 11-14 at (15,37), (33,37), (15,55), (33,55), SlotFiltered. Paper 5-10 at (15,73), (33,73), (15,91), (33,91), (15,109), (33,109), SlotFiltered. Receive 15-29 SlotOutput, 5 columns x 3 rows at (123+18c, 19+18r). Send 30-39 SlotFiltered, 5 x 2 at (123+18c, 91+18r). Player inventory at (33,138).
- GUI draw (`GuiTrader` 28-32): the station address text at (+19,+22). No gauges in this slice's GUIs.
- Naming: `openGui` (46-49) sends data 1 when unlinked (name screen GuiTradeName), else 0 (trader screen). GuiTradeName's set (66-72) sends PacketTraderAddressRequest(name). Server `handleSetAddressRequest` (207-218) makes the MailAddress and `setAddress` (225-245) runs. A null address throws. On the server, a different or invalid name is tested: NOT_ALPHANUMERIC if not `isValidTradeAddress`, NOT_UNIQUE if a station of that name exists. If both pass, the address is stored and `getOrCreateTradeStation` makes the station with the access owner. The client only stores the address. A response goes to the client when the name matches.
- `isLinked` (123-130): address valid and no NOT_ALPHANUMERIC or NOT_UNIQUE error. Name case is kept as typed; equality is in MailAddress (not read).
- Internal inventory (248-252): on the server with a valid address, the TradeStation (`getOrCreate`: reading it after deletion re-creates an empty one). Otherwise the tile's own (none).
- Status (`updateServerSide` 101-121, every 10 ticks when linked): NO_STAMPS if stamps 11-14 give less than 3 postage (`hasPostageMin`); NO_PAPER if paper is under 2; NO_TRADE if slot 0 is empty or no offer item is in 1-4; NO_SUPPLIES if stock in 30-39 is under one trade good's count; every 200 ticks NO_SPACE_INVENTORY if the receive buffer has no room. These are error icons only. Trades check for themselves.
- Trade, step by step (`TradeStation.handleLetter` 144-244, `doLodge` = delivery flag):
  1. Notice = doLodge and an owner is set.
  2. Not virtual: paper >= 2 if notice, else >= 1; else INSUFFICIENT_PAPER.
  3. Orders = `containsSets(offer 1-4, letter attachments)`; 0 gives INSUFFICIENT_OFFER (all modes).
  4. Not virtual: fillable = orders the stock in 30-39 covers (`countFillableOrders` 246-263: sum of stock / trade good count, capped at orders); 0 gives INSUFFICIENT_TRADE_GOOD; orders = fillable.
  5. Not virtual: storable = how many times the offer fits the receive buffer (`countStorablePayment` 271-280, works on a copy); 0 gives INSUFFICIENT_BUFFER; orders = storable.
  6. Reply = Letter from the station to the letter's sender, text `gui.mail.order.attached`. Attachments: one copy of slot 0 per order, then the surplus (`getSurplusAttachments` 392-429: incoming attachments minus the offer sets consumed, per order).
  7. requiredPostage = reply.requiredPostage(). Not virtual: `canPayPostage(required + (notice ? 1 : 0))` over stamps 11-14 (325-338), else INSUFFICIENT_STAMPS.
  8. stampCount = `getPostage(required, virtual)` (340-362): greedy from P_100 down to P_1; each tier takes min(available, floor(remaining / value)). Virtual availability is 99.
  9. Reply gets those stamps (`PluginMail.items.stamps.get`), is built as a STAMPED stack with NBT and goes to `lodgeLetter(doLodge)`. Not OK gives RESPONSE_NOT_MAILABLE and nothing is consumed.
  10. For each order, each offer stack in 1-4 is copied into the receive buffer 15-29.
  11. `removePaper` (1), `removeStamps(stampCount)` (376-390), `removeTradegood(orders)` (282-297: takes orders x goods count out of stock 30-39).
  12. If notice: confirm letter from the station to the owner, text `gui.mail.order.filled.one` (1 order) or `.multiple` with %COUNT, %SENDER replaced by the buyer's name, one P_1 stamp. Its `lodgeLetter` result is ignored. Then `removePaper` and `removeStamps({0,1})`.
  13. Save. OK.
- Answers, all as chat `for.chat.mail.<identifier>` to the sender, the letter staying in the sender's hand. Station: insufficient_offer, insufficient_trade_good, insufficient_buffer, insufficient_paper, insufficient_stamps. Post office: no_mailbox, not_mailable, already_mailed, not_postpaid, mailbox_full, response_not_mailable. Success: a stamped reply letter to the buyer (goods plus surplus), and the optional confirm letter to the owner.
- Running out: paper, stamps or goods (or buffer room) refuse the letter with its state. Nothing changes and the sender keeps the letter. The station's error icons show NO_PAPER, NO_STAMPS, NO_SUPPLIES, NO_TRADE.
- Virtual: flag `VRT`, toggled by `/forustry mail virtualize <name>` (`CommandMailVirtualize` 71-91; green or red chat). Skips steps 2, 4, 5 and the stamp check in 7; stamps are counted at 99 each (free postage). `getTradeInfo` (123-141) reports OK for a virtual station. Steps 10-12 still run on what the station holds (quirk: real paper, stamps and goods are spent when present).
- Hoppers and sides (`InventoryTradeStation`): accessible slots 5-39 (`func_94128_d` 18-44). Insert (`canSlotAccept` 52-71): paper into 5-10 (Items paper only), stamps into 11-14 (IStamps only), goods into 30-39 (identical to slot 0 only). Slots 0 and 1-4 are never reachable from a side. Extract (`func_102008_b` 47-49): receive buffer 15-29 only. So a hopper fills paper, stamps and goods and drains only the received payment.
- Station NBT (`func_76187_b` 83-99): `owner` (GameProfile NBT), `address` (MailAddress NBT), `VRT`, `IVL` (invalid), inventory of 40 slots. Read (69-81) back the same.
- Tile NBT: `address` (MailAddress NBT, `func_145841_b` 59-66).
- Removal: `TileTrader.onRemoval` (52-56), when linked, calls `deleteTradeStation`: invalidate (IVL), uncache, deregister, delete the `TradePO_` file. `TileForustry.onRemoval` is empty (170-171). The block break's drop of contents is not read (`BlockBase.breakBlock` is not in the outline); see the bug.
- Restart: owner, address, virtual flag, invalid flag and the 40 slots survive; the tile re-links to its station.
- `getTradeInfo` (123-141) gives TradeStationInfo (address, owner, trade good, condensed offer, state). State is the first failing of paper (under 2), postage (`canPayPostage(3)`), goods (`countFillableOrders(1)`), unless virtual.

### Mail: recipes
`PluginMail.registerRecipes` (82-129):
- Letter: shapeless paper + glue gives letters. Glue is the propolis wildcard when apiculture is on, else vanilla `field_151123_aH` (not resolved).
- Paper: one row of three letters (wildcard) gives paper.
- Letters, carpenter: "###" over "###" of `woodPulp` (core), water 250 mB, 10 ticks.
- Stamps (only when `Config.craftingStampsEnabled`; each tier not in `Config.collectorStamps`): "XXX" "###" "ZZZ" with X the tier's crafting ingredient, # paper, Z the stamp glue (honeyDrop when apiculture is on, else `field_151123_aH`) gives 9 stamps. Carpenter alternative: 10 ticks, seed oil 300 mB, "XXX" "###" gives stamps.
- Catalogue: shapeless stamps wildcard + vanilla `field_151122_aG`.
- Mailbox: " # " "#Y#" "XXX", # ingotTin, X chestWood, Y sturdy casing (core).
- Trade station: "Z#Z" "#Y#" "XWX", # bronze tube, X chestWood, Y sturdy casing (core), Z iron tube, W refined circuit board (core).
- Commands: `/forustry mail` (CommandMail, added in preInit 50-63), with `trades` (`CommandMailTrades`, not read) and `virtualize`.

### Mail: bugs and quirks
Fixed in the tickets (duplicates or losses):
- F1 (duplicate): the owner notice's 1n stamp is minted when the station holds no 1n stamp. `removeStamps({0,1})` silently skips, but the confirm letter still gets a new P_1 stamp. Fix: take the notice's 1n inside the same stamp payment as the reply, or refuse with INSUFFICIENT_STAMPS.
- F2 (loss): the owner notice's `lodgeLetter` result is ignored, and paper and the 1n are spent even when the owner has no box (NO_MAILBOX) or it is full (MAILBOX_FULL). Fix: spend the notice's paper and stamp only when the notice is delivered; otherwise the trade completes without a notice or refuses.
- F3 (loss and duplicate): with doLodge false, `handleLetter` still spends paper, stamps and goods (217-219 are not gated) and `lodgeLetter` still collects postage; `storeInPOBox` ignores the flag and stores player letters. Fix: gate spending and postage collection on doLodge, and make `storeInPOBox` honour it. The caller that passes false was not found in the Java read; verify before the ticket is closed.
- F4 (loss): the stamp collector takes a stamp from the post office before knowing it fits; the stow's leftover is ignored. Fix: take the stamp only when buffer slots 1-27 can take it, or return the leftover to `collectedPostage`.
- F5 (loss): `TileTrader.onRemoval` deletes the station file, which holds the stock. Its contents are only kept if the block break drops them before the file goes; a read after deletion re-creates an empty station. Fix: drop the 40 slots first, then delete, and never re-create a deleted station on break.

Quirks left as they are (follow-ups):
- Q1: a virtual station with an empty slot 0 throws a null pointer (steps 6 and 11 read slot 0 without a check). Should be INSUFFICIENT_TRADE_GOOD.
- Q2: a virtual station still spends its real paper, stamps and goods when present (step 11).
- Q3: `getPostage` is greedy and can under-pay when the stamps total enough but the tiers do not fit (e.g. two 2n for 3 postage). The reply is then refused as RESPONSE_NOT_MAILABLE; nothing is lost.
- Q4: a letter with more than one recipient (not reachable from the letter screen) keeps the copies already delivered if a later one fails; the sender keeps the letter, so resending duplicates.
- Q5: an unknown player name gets a zero-UUID profile, so no box is found (NO_MAILBOX).

### map_bees

# Forustry map: apiculture and lepidopterology

Sources: NEW = forestry_1.7.10-4.2.16.64 (wins where both versions share a feature). OLD = forustry (Direwolf20 build, version not read from the archive; it has no butterflies). Read-only decompiles; every number below comes from Java read in these passes unless marked "not found".

## Systems

### BlockRegistryApiculture
`forustry\apiculture\blocks\BlockRegistryApiculture.java:9-25`. Registers apiculture (BlockApiculture, metas APIARY 0 and BEEHOUSE 2; APIARIST_CHEST_LEGACY 1 is legacy), apicultureChest (BlockBase), beehives (BlockBeehives, 8 hive metas), candle (BlockCandle), stump (BlockStump), alveary (BlockAlveary, 8 Type values).

### ItemRegistryApiculture
`forustry\apiculture\items\ItemRegistryApiculture.java:11-62`. 23 registrations: beeQueenGE, beeDroneGE, beePrincessGE, beeLarvaeGE (ItemBeeGE), habitatLocator, beealyzer, imprinter, minecartBeehouse, frameUntreated/Impregnated/Proven, honeyDrop, pollenCluster, propolis, honeydew, royalJelly, waxCast, beeComb (17 comb metas), apiaristHat/Chest/Legs/Boots, scoop.

### PluginApiculture
`forustry\plugins\PluginApiculture.java:115-815`. Owns items/blocks/hiveRegistry statics. registerRecipes 369-638; registerBeehiveDrops 640-669; registerDungeonLoot 671-695; createHives 697-705. Module gates: FACTORY (squeezer, carpenter, centrifuge, fermenter, still recipes), FOOD (honeyed slice, honey pot, ambrosia).

### BeeDefinition (species)
`forustry\apiculture\genetics\BeeDefinition.java:29-928`. Enum of 44 species. Each constant sets products, alleles and mutations; initBees() runs init() for all, then registerMutations() for all. Species uid is `forustry.species<Name>`, binomial from the constructor.

### BeeBranchDefinition, Bee, BeeGenome, BeeHelper, BeeFactory, BeeMutation, Mutation, BeeVariation / RainResist, BreedingManager
`forustry\apiculture\genetics\`. Genetics core. RainResist (BeeVariation) gives a rain-resistant copy used by the forest hive drops and the dungeon-free naturalist chest. Mutation classes: Mutation, MutationReqRes, MutationTimeLimited (date range), MutationEMC.

### HiveDescription, HiveDrop, HiveRegistry (hive generation)
`forustry\apiculture\worldgen\HiveDescription.java:21-98`, `genetics\HiveDrop.java:13-59`. Seven hive kinds (FOREST meta 1, MEADOWS 2, DESERT 3, JUNGLE 4, END 5, SNOW 6, SWAMP 7) with genChance FOREST 3.0, MEADOWS 1.0, DESERT 1.0, JUNGLE 4.0, END 4.0, SNOW 2.0, SWAMP 2.0. Bees: FOREST, MEADOWS, MODEST (DESERT), TROPICAL (JUNGLE), ENDED, WINTRY, MARSHY. Ground blocks: FOREST and JUNGLE tree (HiveGenHelper.tree()); MEADOWS dirt, grass; DESERT dirt, grass, sand, sandstone; END end_stone (END-type biomes only); SNOW dirt, grass, snow (postGen places snow_layer above); SWAMP dirt, grass. Non-hellish biomes for all. HiveGen (base, canReplace 10-14), HiveGenGround (isValidLocation 19-22, getYForHive 25-33) and HiveGenHelper implement placement; IHiveGen and IHiveGenHelper are the API. HiveDescriptionSwarmer (16-65) is the swarm hive (bees list; its meta not read). Drops (PluginApiculture.registerBeehiveDrops 640-669): see Bee recipes. NEW village: ComponentVillageBeeHouse (extends House1, 44-328); its internals not read. OLD has WorldGenHive and ComponentVillageBeeHut (OLD only, not read).

### Alveary (multiblock)
`forustry\apiculture\multiblock\`: AlvearyController (38 methods), AlvearyMultiblockSizeLimits, MultiblockLogicAlveary, TileAlveary base. Parts: TileAlvearyPlain, TileAlvearySwarmer, TileAlvearyFan and TileAlvearyHeater (both extend TileAlvearyClimatiser), TileAlvearyHygroregulator, TileAlvearyStabiliser (BeeModifier), TileAlvearySieve (BeeListener, AlvearySieveBeeListener). Inventories InventoryAlvearySieve, InventorySwarmer, InventoryHygroregulator. Gui: GuiAlveary, GuiAlvearySwarmer, GuiAlvearySieve, GuiAlvearyHygroregulator.

### TileApiary and TileBeehouse (apiary, bee house)
`forustry\apiculture\tiles\TileApiary.java:26-82`, `TileBeehouse.java:14-50`, base `TileBeeHousingBase.java:23-150`. Logic in BeekeepingLogic.java:39-437 (tick cycle PluginApiculture.ticksPerBeeWorkCycle = 550, PollenHandler, QueenCanWorkCache).

### BeekeepingLogic, BeekeepingMode, HasFlowersCache, FlowerRegistry
`forustry\apiculture\BeekeepingLogic.java:39-437`, `genetics\BeekeepingMode.java:15-131` (modes EASY 2.0 and NORMAL 1.0 speed in OLD; NEW mode list read from PluginApiculture config, beekeepingMode default NORMAL), `flowers\FlowerRegistry.java:42-291`.

### Bee effects
`forustry\apiculture\genetics\alleles\`: AlleleEffect base (IAlleleBeeEffect), AlleleEffectThrottled base, and 14 throttled effects: Aggressive, Creeper, Exploration, Fertile, Fungification, Glacial, Heroic, Ignition, Misanthrope, Potion, Radioactive, Repulsion, Resurrection, Snowing. OLD also has AlleleEffectMiasmic (not in NEW) and AlleleEffectNone.

### Beealyzer (analyzer)
`forustry\apiculture\items\ItemBeealyzer.java:11-27`, `inventory\ItemInventoryBeealyzer.java:11-20`, `gui\GuiBeealyzer.java:23-240`, OLD has ContainerBeealyzer and GuiBeealyzer (32-498). Recipe in the apiculture registry.

### Imprinter, HabitatLocatorLogic, ItemHiveFrame, ItemHoneycomb, EnumHoneyComb, EnumPropolis, EnumPollenCluster
`forustry\apiculture\items\`. ItemImprinter 31-192 (ItemInventoryImprinter), HabitatLocatorLogic 20-156, ItemHiveFrame 13-51 (HiveFrameBeeModifier), ItemHoneycomb 13-68, EnumHoneyComb 6-44 (17 values with colours and secret flag), EnumPropolis 7-46 (4 values, PULSATING secret), EnumPollenCluster 7-40 (2 values).

### ItemBeeGE, ItemMinecartBeehouse, ItemScoop
`forustry\apiculture\items\`. Gene-embedded bee items (queen, drone, princess, larvae), beehouse and apiary minecarts (EntityMinecartBeehouse, EntityMinecartApiary).

### Bee entity
`forustry\apiculture\entities\EntityBee.java:15-73`, RenderBeeEntity, ModelBee, EntityFXBee, RenderBeeItem.

### Apiarist armour
ItemArmorApiarist (registered in ItemRegistryApiculture). Set and recipes in PluginApiculture.registerRecipes.

### Commands and triggers
CommandBee, CommandBeeGive, BeeModeHelper, BeeStatsSaveHelper; ApicultureTriggers, TriggerNoFrames.

### Packets
PacketRegistryApiculture 14-22 (registerPackets); PacketBeeLogicActive, PacketBeeLogicActiveEntity, PacketBeeLogicEntityRequest, PacketCandleUpdate.

### Lepidopterology plugin
`forustry\plugins\PluginLepidopterology.java:42-142`. Config: spawnConstraint 100, entityConstraint 1000, allowPollination true. registerRecipes 105-137.

### BlockRegistryLepidopterology, BlockLepidopterology
`forustry\lepidopterology\blocks\`. One block (lepidopterology, LEPICHEST meta 0 "Lepidopterist's Chest", TileLepidopteristChest).

### ItemRegistryLepidopterology
`forustry\lepidopterology\items\ItemRegistryLepidopterology.java:6-11`. Four registrations: flutterlyzer (ItemFlutterlyzer), butterflyGE, serumGE, caterpillarGE (ItemButterflyGE for EnumFlutterType BUTTERFLY, SERUM, CATERPILLAR).

### ButterflyDefinition, MothDefinition, ButterflyBranchDefinition (species)
`forustry\lepidopterology\genetics\ButterflyDefinition.java:20-344` (31 butterflies, uid `lepi<Name>`), `MothDefinition.java:18-97` (3 moths, uid `moth<Name>`). Both build species with ButterflyManager.butterflyFactory and register templates with butterflyRoot.

### Butterfly genetics
Butterfly.java:37-279, ButterflyGenome.java:22-116, ButterflyHelper.java:31-218, AlleleButterflySpecies.java:23-169, AlleleButterflyEffect.java:10-36 (None subclass), EnumButterflyChromosome.java:14-50, LepidopteristTracker.java:11-35. Butterfly mutations: none registered in NEW (see Butterfly species).

### Butterfly entity and AI
`forustry\lepidopterology\entities\`: EntityButterfly.java:44-441 (44 methods), EnumButterflyState, AIButterflyBase, AIButterflyFlee, AIButterflyInteract, AIButterflyMate, AIButterflyMovement, AIButterflyPollinate, AIButterflyRest, AIButterflyRise, AIButterflyWander. Render: ModelButterfly, RenderButterflyEntity, RenderButterflyItem.

### Butterfly spawning, nursery, recipes, gui
ButterflySpawner.java:12-52 (ILeafTickHandler), TileLeaves (arboriculture, implements IButterflyNursery), MatingRecipe.java:11-62 (IRecipe, crafting), GuiFlutterlyzer.java:23-261, CommandButterfly, CommandButterflyKill.

### Proxies
ProxyApiculture (ClientProxyApiculture, ProxyApicultureClient), ProxyLepidopterology (client subclass). Gate: SidedProxy.

## Complete registry (apiculture and lepidopterology)

Blocks registered: 7 (6 in BlockRegistryApiculture + 1 in BlockRegistryLepidopterology). Block entries outlined: 22 (apiary, bee house, apiarist chest, 8 beehives, candle as one block with 4 states unlit/lit x plain/dyed, candle stump, lepidopterist chest, 8 alveary parts as blocks with BlockAlveary meta 0-7).

Items registered: 27 (23 apiculture + 4 lepidopterology). Item variants outlined: 50 (in items), counting 17 comb metas, 3 honey drop overlays, 4 propolis overlays, 2 pollen overlays, 2 minecarts, 3 frames, 4 bee GE types, 4 armour pieces.

Not in the NEW registry but in OLD: biomeFinder (renamed to habitatLocator), apiaristBag and lepidopteristBag are in lang only.

## Bee species

Source: BeeDefinition.java constants (NEW). Dominant and products from setSpeciesProperties; alleles from setAlleles.

| id | dominant | branch | binomial | products (chance) | key alleles |
|---|---|---|---|---|---|
| forest | yes | HONEY | nigrocincta | honey comb 0.3 | flowering slower, fertility high |
| meadows | yes | HONEY | florea | honey comb 0.3 | flowering slower |
| common | yes | HONEY | cerana | honey comb 0.35 | speed slower |
| cultivated | yes | HONEY | mellifera | honey comb 0.4 | speed fast, lifespan shortest |
| noble | no | NOBLE | nobilis | dripping comb 0.2 | speed slower, lifespan short, flowering slow |
| majestic | yes | NOBLE | regalis | dripping comb 0.3 | speed normal, lifespan shortened, fertility max |
| imperial | no | NOBLE | imperatorius | dripping comb 0.2, royal jelly 0.15, glint | speed slower, lifespan normal, effect beatific |
| diligent | no | INDUSTRIOUS | sedulus | stringy comb 0.2 | speed slower, lifespan short, flowering slow |
| unweary | yes | INDUSTRIOUS | assiduus | stringy comb 0.3 | speed normal, lifespan shortened |
| industrious | no | INDUSTRIOUS | industria | stringy comb 0.2, pollen normal 0.15, glint | speed slower, lifespan normal, flowering fast |
| steadfast | no | HEROIC | legio | cocoa comb 0.2, glint | speed slower, lifespan normal, nocturnal, cave dwelling |
| valiant | yes | HEROIC | centurio | cocoa comb 0.3, specialty minecraft:sugar 0.15 | speed slow, lifespan long, nocturnal, cave |
| heroic | no | HEROIC | kraphti | cocoa comb 0.4, glint | speed slow, lifespan long, nocturnal, cave, effect heroic |
| sinister | no | INFERNAL | caecus | simmering comb 0.45; hellish temp, arid | speed slower, lifespan normal, effect aggressive |
| fiendish | yes | INFERNAL | diabolus | simmering comb 0.55, ash 0.15; hellish, arid | speed normal, lifespan long, effect aggressive |
| demonic | no | INFERNAL | draco | simmering comb 0.45, minecraft:glowstone_dust 0.15, glint; hellish, arid | speed slower, lifespan longer, effect ignition |
| modest | no | AUSTERE | modicus | parched comb 0.2; hot, arid | speed slower, lifespan short |
| frugal | yes | AUSTERE | permodestus | parched comb 0.3; hot, arid | speed normal, lifespan long |
| austere | no | AUSTERE | correpere | parched comb 0.2, specialty powdery comb 0.5, glint; hot, arid | speed slowest, lifespan longer, tolerance down 2, effect creeper |
| tropical | no | TROPICAL | mendelia | silky comb 0.2; warm, damp | speed slower, lifespan short |
| exotic | yes | TROPICAL | darwini | silky comb 0.3; warm, damp | speed normal, lifespan long |
| edenic | no | TROPICAL | humboldti | silky comb 0.2, glint; warm, damp | speed slowest, lifespan longer, tolerance both 2, effect exploration |
| ended | no | END | notchi | mysterious comb 0.3; cold | none |
| spectral | yes | END | idolum | mysterious comb 0.5; cold | effect reanimation |
| phantasmal | no | END | lemur | mysterious comb 0.4, glint; cold | speed slowest, lifespan longest, effect resurrection |
| wintry | no | FROZEN | brumalis | frozen comb 0.3; icy | speed slower, lifespan short, fertility max |
| icy | yes | FROZEN | coagulis | frozen comb 0.2, ice shard 0.2; icy | speed slow, lifespan short |
| glacial | no | FROZEN | glacialis | frozen comb 0.2, ice shard 0.4, glint; icy | speed slower, lifespan short |
| vindictive | no | VENGEFUL | ultio | irradiated comb 0.25, not counted | speed slower, lifespan normal |
| vengeful | no | VENGEFUL | punire | irradiated comb 0.4, not counted | speed normal, lifespan longer |
| avenging | no | VENGEFUL | hostimentum | irradiated comb 0.4, glint, not counted | speed slowest, lifespan longest |
| leporine | no | FESTIVE | lepus | silky comb 0.3, minecraft:egg 0.1, glint, not counted | effect festive easter |
| merry | no | FESTIVE | feliciter | frozen comb 0.3, ice shard 0.2, glint, not counted; icy | nocturnal, effect snowing |
| tipsy | no | FESTIVE | ebrius | frozen comb 0.3, ice shard 0.2, glint, not counted; icy | nocturnal, effect drunkard |
| tricky | no | FESTIVE | libita | honey comb 0.4, minecraft:cookie 0.15, specialties minecraft:skeleton_skull (meta 0), minecraft:zombie_head (meta 2), minecraft:player_head (meta 3), minecraft:creeper_head (meta 4), 0.02 each, glint, not counted | nocturnal, tolerant flyer, flower gourd |
| rural | no | AGRARIAN | rustico | wheaten comb 0.2 | none |
| farmerly | yes | AGRARIAN | arator | wheaten comb 0.27 | speed slow, territory large |
| agrarian | yes | AGRARIAN | arator | wheaten comb 0.35, glint | speed slow, humidity tolerance both 2, effect fertile, territory large |
| marshy | yes | BOGGY | adorasti | mossy comb 0.3; damp | none |
| miry | yes | BOGGY | humidium | mossy comb 0.36; damp | fertility max, tolerant flyer, nocturnal |
| boggy | yes | BOGGY | paluster | mossy comb 0.39, peat 0.08; damp | tolerant flyer, nocturnal, effect mycophilic, territory larger |
| monastic | no | MONASTIC | monachus | wheaten comb 0.3, specialty mellow comb 0.1; jubilance hermit | none |
| secluded | yes | MONASTIC | contractus | specialty mellow comb 0.2; jubilance hermit | flowering fastest |
| hermitic | no | MONASTIC | anachoreta | specialty mellow comb 0.2, glint; jubilance hermit | flowering fastest, effect repulsion |

Notes: 44 species in NEW. Farmerly and agrarian share the binomial "arator" in the Java (duplicate, flagged). Products are from addProduct / addSpecialty; "glint" is setHasEffect; "not counted" is setIsNotCounted; secret species are those not in overworldHiveBees (set in init()).

OLD-only species (old BeeTemplates): reddened, darkened, omega (templates only; their species constants were not read). Ender is "ended" in NEW (same species, lang "Ender").

## Bee mutations

Source: BeeDefinition.registerMutations (NEW). Result is the enclosing species; parents are listed in the order the Java passes them. Chance is the last argument.

| result | parents | chance | condition |
|---|---|---|---|
| common | each pair of forest, meadows, modest, tropical, wintry, marshy (15 pairs) | 15 | none |
| cultivated | common + forest / meadows / modest / tropical / wintry / marshy (6) | 12 | none |
| noble | common + cultivated | 10 | none |
| majestic | noble + cultivated | 8 | none |
| imperial | noble + majestic | 8 | none |
| diligent | common + cultivated | 10 | none |
| unweary | diligent + cultivated | 8 | none |
| industrious | diligent + unweary | 8 | none |
| heroic | steadfast + valiant | 6 | biome type FOREST |
| sinister | cultivated + modest | 60 | biome NETHER |
| sinister | cultivated + tropical | 60 | biome NETHER |
| fiendish | sinister + cultivated | 40 | biome NETHER |
| fiendish | sinister + modest | 40 | biome NETHER |
| fiendish | sinister + tropical | 40 | biome NETHER |
| demonic | sinister + fiendish | 25 | biome NETHER |
| frugal | modest + sinister | 16 | temperature HOT to HELLISH, humidity ARID |
| frugal | modest + fiendish | 10 | temperature HOT to HELLISH, humidity ARID |
| austere | modest + frugal | 8 | temperature HOT to HELLISH, humidity ARID |
| exotic | austere + tropical | 12 | none |
| edenic | exotic + tropical | 8 | none |
| spectral | hermitic + ended | 4 | none |
| phantasmal | spectral + ended | 2 | none |
| icy | industrious + wintry | 12 | temperature ICY to COLD |
| glacial | icy + wintry | 8 | temperature ICY to COLD |
| vindictive | monastic + demonic | 4 | secret |
| vengeful | demonic + vindictive | 8 | secret |
| vengeful | monastic + vindictive | 8 | secret |
| avenging | vengeful + vindictive | 4 | none |
| leporine | meadows + forest | 10 | date 29 Mar to 15 Apr, secret |
| merry | wintry + forest | 10 | date 21 Dec to 27 Dec, secret |
| tipsy | wintry + meadows | 10 | date 27 Dec to 2 Jan, secret |
| tricky | sinister + common | 10 | date 15 Oct to 3 Nov, secret |
| rural | meadows + diligent | 12 | biome type PLAINS |
| farmerly | rural + unweary | 10 | biome type PLAINS |
| agrarian | farmerly + industrious | 6 | biome type PLAINS |
| miry | marshy + noble | 15 | temperature WARM, humidity DAMP |
| boggy | marshy + miry | 9 | temperature WARM, humidity DAMP |
| secluded | monastic + austere | 12 | none |
| hermitic | monastic + secluded | 8 | none |

Total: 58 mutations in NEW. Date ranges are the restrictDateRange arguments as written.

OLD-only mutation facts (createMutations, OLD): OLD has vindictive at chance 99 (five parent pairs, all secret) where NEW has chance 4; OLD's frugal, austere and sinister use other parent pairs (sinister also from tropical + cultivated 60). OLD createMutations has none; the Equivalent Exchange plugin (PluginEE 66-88) adds three EMC-priced mutations for them (see OLD-only bee species). OLD uses 1.9-2.0 temperature and 0-0.1 rainfall windows where NEW uses enum temperature/humidity.

## Butterfly species

Source: ButterflyDefinition.java (31 constants, uid `lepi<Name>`) and MothDefinition.java (3 constants, uid `moth<Name>`), both NEW. Dominant and rarity from the constructor, the branch in the first argument.

| id | kind | branch | binomial | dominant | rarity | key alleles |
|---|---|---|---|---|---|---|
| cabbage_white | butterfly | Pieris | rapae | yes | 1.0 | size average |
| brimstone | butterfly | Gonepteryx | rhamni | yes | 1.0 | none |
| aurora | butterfly | Anthocharis | cardamines | yes | 0.5 | size smaller |
| postillion | butterfly | Colias | croceus | yes | 0.5 | speed slow |
| palaeno_sulphur | butterfly | Colias | palaeno | yes | 0.4 | speed slower |
| reseda | butterfly | Pontia | edusa | yes | 0.3 | speed slower |
| spring_azure | butterfly | Celastrina | argiolus | yes | 0.3 | size smaller, lifespan short |
| gozora_azure | butterfly | Celastrina | gozora | yes | 0.2 | size smaller, lifespan short |
| citrus_swallow | butterfly | Papilio | demodocus | no | 1.0 | speed slower, size large, fertility 10, metabolism 8, lifespan shorter, tolerance down 1 (both) |
| emerald_peacock | butterfly | Papilio | palinurus | yes | 0.1 | size large, lifespan normal, fertility 5, tolerance down 1 (both) |
| thoas_swallow | butterfly | Papilio | thoas | no | 0.2 | speed slower, size large, lifespan shortest |
| spicebush | butterfly | Papilio | troilus | yes | 0.5 | size average |
| black_swallow | butterfly | Papilio | polyxenes | yes | 1.0 | speed slow, size large, lifespan shorter, tolerance down 1 (both) |
| zebra_swallow | butterfly | Protographium | marcellus | yes | 0.5 | speed slower, size average |
| glasswing | butterfly | Greta | oto | yes | 0.1 | size smaller, lifespan short, fertility 5, temperature tolerance down 1 |
| speckled_wood | butterfly | Pararge | aegeria | yes | 1.0 | fertility 2 |
| m_speckled_wood | butterfly | Pararge | xiphia | yes | 0.5 | fertility 2 |
| c_speckled_wood | butterfly | Pararge | xiphioides | yes | 0.5 | fertility 2 |
| m_blue_morpho | butterfly | Morpho | menelaus | yes | 0.5 | size larger, lifespan shortest, fertility 2 |
| p_blue_morpho | butterfly | Morpho | peleides | yes | 0.25 | size larger, lifespan shortest, fertility 2 |
| r_blue_morpho | butterfly | Morpho | rhetenor | yes | 0.1 | size larger, lifespan shortest, fertility 2 |
| comma | butterfly | Polygonia | c-album | yes | 0.3 | speed slower |
| batesia | butterfly | Batesia | hypochlora | yes | 0.3 | size large |
| blue_wing | butterfly | Myscelia | ethusa | yes | 0.3 | size average, metabolism 5 |
| monarch | butterfly | Danaus | plexippus | yes | 0.2 | size average |
| blue_duke | butterfly | Bassarona | durga | yes | 0.5 | tolerance both 1 (temperature) |
| glassy_tiger | butterfly | Parantica | aglea | yes | 0.3 | size average |
| postman | butterfly | Heliconius | melpomene | yes | 0.3 | none |
| malachite | butterfly | Siproeta | stelenes | yes | 0.5 | size average, tolerance down 1 (both) |
| leopard_lacewing | butterfly | Cethosia | cyane | yes | 0.7 | tolerance up 1 (both) |
| diana_fritillary | butterfly | Speyeria | diana | yes | 0.6 | speed slower, size smaller |
| brimstone_moth | moth | Opisthograptis | luteolata | yes | 1.0 | none (nocturnal) |
| latticed_heath | moth | Chiasmia | clathrata | yes | 0.5 | size smallest (nocturnal) |
| atlas | moth | Attacus | atlas | no | 0.1 | size largest (nocturnal) |

Species environment setters (temperature/humidity) are in setSpeciesProperties: CitrusSwallow WARM+DAMP, EmeraldPeacock WARM+DAMP, ThoasSwallow WARM+DAMP, Glasswing WARM, MBlueMorpho / PBlueMorpho / RBlueMorpho WARM+DAMP, BlueDuke COLD, Batesia WARM+DAMP, Malachite WARM+DAMP. Serum colours and branch names are in the constructor arguments.

Butterfly mutations: none in NEW. No class implements IButterflyMutation; ButterflyHelper.registerMutation (176-184) is the only sink and no caller in the lepidopterology tree was found. OLD has no butterflies, so no OLD butterfly mutations.

## Bee recipes

Source: PluginApiculture.registerRecipes 369-638 (NEW), registerBeehiveDrops and createHives; PluginLepidopterology.registerRecipes 105-137. Items marked (vanilla) are vanilla items, mapped from their 1.7.10 field names to modern minecraft:<id>. "time" is the first argument of the carpenter, centrifuge, fermenter and still calls. "mode output" means the output comes from the active beekeeping mode setting, not a literal.

Shaped crafting (RecipeUtil.addRecipe), output count 1 unless stated:

| output | shape | ingredients |
|---|---|---|
| apiarist hat | "###", "# #" | wovenSilk |
| apiarist shirt | "# #", "###", "###" | wovenSilk |
| apiarist pants | "###", "# #", "# #" | wovenSilk |
| apiarist shoes | "# #", "# #" | wovenSilk |
| habitat locator | " X ", "X#X", " X " | dustRedstone, ingotBronze |
| scoop | "#X#", "###", " # " | stickWood, wool (any colour) |
| minecraft:slime_ball | "#X#" x3 | propolis, pollen cluster NORMAL |
| minecraft:glistering_melon_slice | "#X#", "#Y#", "#X#" | honeyDrop, honeydew, minecraft:melon_slice |
| untreated frame | "###", "#S#", "###" | stickWood, minecraft:string |
| impregnated frame | "###", "#S#", "###" | stickImpregnated, minecraft:string |
| minecart with bee house | "B", "C" | apiculture BEEHOUSE, minecraft:minecart |
| minecart with apiary | "B", "C" | apiculture APIARY, minecraft:minecart |
| honeyed slice x4 (FOOD) | "###", "#X#", "###" | honeyDrop, minecraft:bread |
| honey pot (FOOD) | "# #", " X ", "# #" | honeyDrop, waxCapsuleEmpty |
| ambrosia (FOOD) | "#Y#", "XXX", "###" | honeydew, royalJelly, waxCapsuleEmpty |
| capsule x3 (normal mode) | "###" | beeswax |
| empty refractory capsule x3 (normal mode) | "###" | refractoryWax |
| bituminous peat | " # ", "XYX", " # " | dustAsh, peat, propolis |
| minecraft:torch x3 | " # ", " # ", " Y " | beeswax, stickWood |
| pulsating mesh | "# #", " # ", "# #" | propolis PULSATING |
| wax cast | "###", "# #", "###" | beeswax |
| alveary PLAIN | "###", "#X#", "###" | impregnatedCasing, scentedPaneling; X is the casing |
| alveary SWARMER | "#G#", " X ", "#G#" | electron tube DIAMOND, alveary, ingotGold |
| alveary FAN | "I I", " X ", "I#I" | electron tube GOLD, alveary, ingotIron |
| alveary HEATER | "#I#", " X ", "YYY" | electron tube GOLD, alveary, ingotIron, stone |
| alveary HYGROREGULATOR | "GIG", "GXG", "GIG" | alveary, ingotIron, blockGlass |
| alveary STABILIZER | "G G", "GXG", "G G" | alveary, gemQuartz |
| alveary SIEVE | "III", " X ", "WWW" | alveary, ingotIron, wovenSilk |
| beealyzer analyzer (core block, uses apiculture item) | "XTX", " Y ", "X X" | sturdyCasing, beealyzer, ingotBronze |
| apiary | "XXX", "#C#", "###" | slabWood, plankWood, impregnatedCasing |
| apiarist chest | " # ", "XYX", "XXX" | blockGlass, beeComb (any), chestWood |
| bee house | "XXX", "#C#", "###" | slabWood, plankWood, beeComb (any) |

Shapeless (RecipeUtil.addShapelessRecipe): unlit candle (1) from unlit candle (1); lit candle (1) from lit candle (1). Both are registered with equal input and output, as written.

Carpenter (RecipeManagers.carpenterManager):

| time | fluid in (mB) | output | pattern / ingredients |
|---|---|---|---|
| 100 | water 2000 | beealyzer | "X#X", "X#X", "RDR"; #=paneGlass, X=ingotTin, R=dustRedstone, D=gemDiamond |
| 50 | honey 500 | scented paneling | " J ", "###", "WPW"; #=plankWood, J=royalJelly, W=beeswax, P=pollen cluster NORMAL |
| 30 | water 600 | unlit candle x24 | " X ", "###", "###"; #=beeswax, X=minecraft:string |
| 10 | water 200 | unlit candle x6 | "#X#"; #=beeswax, X=silkWisp |

Centrifuge (RecipeManagers.centrifugeManager), time 20 unless stated, output comb then chance per product:

| comb | products (chance) |
|---|---|
| honey | beeswax 1.0, honeyDrop 0.9 |
| cocoa | beeswax 1.0, vanilla cocoa beans meta 3 0.5 |
| simmering | refractory wax 1.0, phosphor x2 0.7 |
| stringy | propolis 1.0, honeyDrop 0.4 |
| frozen | beeswax 0.8, honeyDrop 0.7, minecraft:snowball 0.4, pollen CRYSTALLINE 0.2 |
| dripping | honeydew 1.0, honeyDrop 0.4 |
| silky | honeyDrop 1.0, propolis SILKY 0.8 |
| parched | beeswax 1.0, honeyDrop 0.9 |
| mysterious | propolis PULSATING 1.0, honeyDrop 0.4 |
| irradiated | none (empty map) |
| powdery | honeyDrop 0.2, beeswax 0.2, minecraft:gunpowder 0.9 |
| wheaten | honeyDrop 0.2, beeswax 0.2, minecraft:wheat 0.8 |
| mossy | beeswax 1.0, honeyDrop 0.9 |
| mellow | honeydew 0.6, beeswax 0.2, minecraft:quartz 0.3 |
| propolis SILKY (time 5) | silkWisp 0.6, propolis 0.1 |

Fermenter (time 500, modifier 1.0): honeydew input, output 1 mB short mead, 1 mB honey.
Still (time 100): 10 mB short mead to 5 mB mead.
Squeezer (time 10): honeyDrop + 1 propolis (arg 5, unclear whether chance or count) gives 100 mB honey; honeydew gives 100 mB honey; phosphor x2 with minecraft:sand gives 2000 mB lava; phosphor x2 with minecraft:red_sand (sand meta 1) gives 2000 mB lava; phosphor x2 with minecraft:dirt gives 1600 mB lava.

Hive drops (registerBeehiveDrops, weight, ignoble share, product): forest 80 (share 0.7, honey comb), forest rain-resist 8 (honey comb), valiant 3 (honey comb); meadows 80 (0.7, honey comb), valiant 3; desert 80 (MODEST, parched comb, 0.7), valiant 3; jungle 80 (TROPICAL, silky comb, 0.7), valiant 3; end 90 (ENDED, mysterious comb); snow 80 (WINTRY, frozen comb, 0.5), valiant 3; swamp 80 (MARSHY, mossy comb, 0.4), valiant 3.

Dungeon loot: STEADFAST drone in dungeonChest (weight rarity 5 or 10); naturalistChest entries include candle, scoop, propolis, honey, frozen, silky combs, forest rain-resist princess, common drone, meadows princess.

Lepidopterology recipes (PluginLepidopterology.registerRecipes 105-137):
- MatingRecipe (IRecipe, crafting; mating two butterflies in a crafting grid; 4 methods, not a shape).
- Flutterlyzer (carpenter, time 100, water 2000 mB): "X#X", "X#X", "RDR"; #=paneGlass, X=ingotBronze, R=dustRedstone, D=gemDiamond.
- Lepidopterist's chest (shaped): " # ", "XYX", "XXX"; #=blockGlass, X=butterfly GE meta 32767 (any), Y=chestWood.

## Bee hazards and hooks

Needs an engine hook or a Horizon API check (none confirmed in the Java read; list for the planner):
- Multiblock alveary: AlvearyController (rectangular multiblock, size limits, IClimateControlled, energy), TileAlvearyClimatiser uses power (IEnergyHandler / IPowerReceptor), TileAlvearyHygroregulator holds fluid tanks (ILiquidTankTile); alveary parts need multiblock component registration.
- Bee entity: EntityBee (EntityCreature), flight AI, EntityFXBee particles, render classes; butterfly entity: EntityButterfly with 9 AI tasks (flee, interact, mate, movement, pollinate, rest, rise, wander) and ButterflySpawner (leaf tick).
- World generation: WorldGenHive subclasses (per-biome), ComponentVillageBeeHouse/Hut (village pieces), dungeon loot hooks (ChestGenHooks).
- Date-gated mutations (restrictDateRange): leporine, merry, tipsy, tricky need a calendar date check.
- Biome, temperature and humidity restrictions on mutations and species (restrictBiome, restrictTemperature, restrictHumidity) need the biome/climate API.
- Nether restriction (restrictBiomeType NETHER) and FOREST/PLAINS biome types.
- Flower registry: plants that bees and butterflies accept or plant on (FlowerRegistry, IFlowerRegistry).
- Leaf pollination: TileLeaves implements IPollinatable and IButterflyNursery (arboriculture owner); pollination config allowPollination.
- Packets: PacketBeeLogicActive, PacketBeeLogicActiveEntity, PacketBeeLogicEntityRequest, PacketCandleUpdate (client and server).
- Chat commands: /bee give (CommandBeeGive), /bee mode (CommandBeekeepingMode in OLD), /butterfly kill (CommandButterflyKill).
- Furnace-like machines: squeezer, carpenter, centrifuge, fermenter and still recipe managers (FACTORY module) and FOOD module gates for honeyed slice, honey pot, ambrosia. Fluids: honey, short mead, mead, lava, water.
- Shared core: PluginCore items (beeswax, refractoryWax, peat, phosphor, impregnatedCasing, sturdyCasing, craftingMaterial woven silk, silkWisp, scented paneling, pulsating mesh, ice shard, stickImpregnated, ash, bituminousPeat, tubes) and core blocks (analyzer ANALYZER).
- Apiarist armour: ItemArmorApiarist needs armour hooks (Horizon armour API level); effects triggered by ItemArmor with bee effects.
- Hive gen registry and hive drops: HiveRegistry (addDrops, registerHive) keyed by "Forustry:<biome>".
- Config values read: dungeonLootRare, beekeepingMode, secondPrincessChance, ticksPerBeeWorkCycle 550, fancyRenderedBees, apiarySideSensitive (OLD), butterfly spawn limit, butterfly maximum, butterfly pollination.

## Open questions

- Butterfly mutations: settled, none registered in NEW (see Butterfly species). ButterflyBranchDefinition not read.
- DESERT hive genChance: settled, 1.0 (HiveDescription line 24-26, meta 3).
- Beealyzer ContainerBeealyzer and GuiBeealyzer (NEW) not read; OLD GuiBeealyzer not read.
- Serum and caterpillar names: settled. The item name is the butterfly species display name (ItemButterflyGE getItemStackDisplayName, 64-71), with no type word; lang has no serum or caterpillar item key. Bee larvae: lang 'for.bees.grammar.larvae.type=Larvae'.
- OLD version (1.4.7 or 2.0.0.11): not read from the archive; OLD-only features are tagged with "version": "old forustry archive (version not read)".
- OLD species constants for reddened, darkened and omega: settled (PluginForustryApiculture 813-833; see OLD-only bee species). OLD minecart meta, OLD apiary and bee house recipes and OLD registerRecipes not read.
- Apiarist bag and lepidopterist bag: lang keys exist but the registration is outside these two registries (core or backpack), not read.
- Vanilla items: settled. Field names mapped with target/fleet/mcp/fields.csv (sugar, glowstone_dust, egg, cookie, skulls by meta 0/2/3/4, wool, slime_ball, glistering melon, melon slice, string, minecart, bread, torch, snowball, gunpowder, wheat, quartz, sand, red sand, dirt).
- Hive gen chances: FOREST 3.0, MEADOWS 1.0, DESERT 1.0, JUNGLE 4.0, END 4.0, SNOW 2.0, SWAMP 2.0 (all settled).

## OLD-only bee species (settled)

Source: PluginForustryApiculture.java 813-833 (OLD species), BeeTemplates.java 414-430 (templates: getDefaultTemplate with only the SPECIES allele changed), PluginForustryApiculture 1005-1007 (breedingManager.registerBeeTemplate, so they are in the breeding template list), PluginEE.java 61-88 (Equivalent Exchange plugin: EMC-priced mutations).
- darkened (speciesDarkened, binomial pahimas, colour 14139109, branch reddened, not dominant): product honey comb (beeComb meta 0) 100%; specialty darkened comb (meta 12) 100%; secret, not counted, jubilance none. Obtained: MutationEMC modest + wintry, chance 100, EMC 139264 (PluginEE 66-68).
- reddened (speciesReddened, xenophos, colour 16302529, not dominant): product honey comb 100%; specialty reddened comb (meta 11) 100%; secret, not counted, jubilance none. Obtained: MutationEMC darkened + tropical, chance 100, EMC 466944 (PluginEE 69-78).
- omega (speciesOmega, slopokis, colour 16711567, not dominant): product honey comb 100%; specialty omega comb (meta 13) 100%; jubilance none; secret and not-counted flags not read (lines 831-832 not shown). Obtained: MutationEMC darkened + reddened, chance 100, EMC 933888 (PluginEE 79-88).
- Alleles: default template with only the species allele set; the other alleles are the default template's (BeeTemplates.getDefaultTemplate, not read).
- Old-only effect Miasmic is listed under Bee effects.

## Butterfly mutations (settled)

NEW registers none. IButterflyMutation has no implementing class in the lepidopterology tree; ButterflyHelper.registerMutation (176-184) stores into butterflyMutations and getMutations (187-193) feeds Butterfly.java:225. No registration call was found. ButterflyDefinition and MothDefinition register templates only (ButterflyDefinition 314-315). OLD has no butterflies.

### map_core

# Forustry map: core, circuits, fluids, factory, energy

Sources: NEW = forestry_1.7.10-4.2.16.64 (wins where both versions share a feature). OLD = forustry (tagged "version": "1.4.7" where only OLD has it). Names from assets/forustry/lang/en_US.lang in the NEW jar. Java read: BlockRegistryCore, ItemRegistryCore, ItemRegistryFluids, BlockRegistryFactory, BlockRegistryEnergy, PluginCore, PluginFluids, PluginFactory, PluginEnergy, Fluids, Circuit, EnumElectronTube, EnumCircuitBoardType, ItemCraftingMaterial, ItemFruit, BlockCoreType, BlockEngineType, BlockFactoryTesrType, BlockFactoryPlainType, BlockResourceOre, BlockResourceStorage, BlockSoil, the factory and engine tiles' constructors, and OLD PluginForustryCore, PluginForustryEnergy, PluginForustryFactory, ForustryItem, ForustryBlock.

Left out: copper ingot, copper ore, copper block (Minecraft 26.4.1 has them); their recipes are listed below and marked. Tin and bronze are shared materials (shared_with rekkit_core).

Not read: PluginCore.FuelHandler (line 304), Bottler, Centrifuge, Worktable and Analyzer process bodies, TilePowered and TileMill base classes, the Circuit subclass constants' limits, OLD machine and engine block meta.

### Core blocks and items

- Registry: BlockRegistryCore (core, soil, resources, resourceStorage), ItemRegistryCore (40 item fields), ItemRegistryFluids (3 empty containers plus one per fluid and container type). Registration names differ from field names: sturdyMachine, hardenedMachine, chipsets, iodineCapsule, oakStick, naturalistHelmet, thermionicTubes.
- BlockCore (BlockCoreType): ANALYZER meta 0, ESCRITOIRE meta 1. Analyzer tile: honey tank 10000, TilePowered("analyzer", 800, 5000). Escritoire: TileBase, no tank.
- BlockSoil (SoilType): humus meta 0, bog earth meta 1, peat meta 2 (lang). Bog earth and peat are created by the carpenter and by natural growth (not read).
- BlockResourceOre (ResourceType APATITE, COPPER, TIN): apatite ore, copper ore (vanilla, left out), tin ore.
- BlockResourceStorage (ResourceType APATITE, COPPER, TIN, BRONZE): block of apatite, block of copper (left out), block of tin, block of bronze. Meta 0, 1, 2, 3 in lang order.
- ItemElectronTube (EnumElectronTube, 13 types, colour pairs in the enum): COPPER, TIN, BRONZE, IRON, GOLD, DIAMOND, OBSIDIAN, BLAZE, RUBBER, EMERALD, APATITE, LAPIS, ENDER (meta 0 to 12, lang ex-0 to ex-12).
- ItemCircuitBoard (EnumCircuitBoardType): BASIC 1 socket, ENHANCED 2, REFINED 3, INTRICATE 4. Colours 7196662, 13335602, 13224393, 14863211; base colour 1644825.
- ItemCraftingMaterial (7 variants, definition order): pulsatingDust 0, pulsatingMesh 1, silkWisp 2, wovenSilk 3, dissipationCharge 4, iceShard 5, scentedPaneling 6.
- ItemFruit (EnumFruit, 7 types): CHERRY 0, WALNUT 1, CHESTNUT 2, LEMON 3, PLUM 4, DATES 5, PAPAYA 6. Each registers an ore dictionary entry.
- ItemSolderingIron: setMaxDamage(5), not repairable (method name not confirmed). Used with ItemInventorySolderingIron for layouts.
- Bronze tools: ItemForustryTool bronze pickaxe and shovel, harvest level 3, each broken into a broken pickaxe or shovel. Kits: ItemAssemblyKit (kitPickaxe, kitShovel) hold the tool and a carton.
- ItemWrench, ItemPipette (pipette empties tanks, see hints), ItemArmorNaturalist (spectacles), ItemResearchNote, ItemForustryBonemeal (fertilizer compound). Their behaviour is not read.
- OLD only (version 1.4.7): vialCatalyst (ItemForustry, ForustryItem field, created in PluginForustryCore.registerItems line 129; no lang name). OLD liquid items (liquidBiomass, liquidBiofuel, liquidSeedOil, liquidJuice, liquidHoney, liquidMead, liquidGlass, liquidIce, bucket and can item fields) are replaced by NEW fluid containers.

### Circuits

- Circuit (abstract class, NEW): uid "forustry.<name>", requiresDiscovery flag, limit (default 1), registered in ChipsetManager.circuitRegistry from its constructor. Named constants: energyElectricChoke1, energyElectricEfficiency1, energyElectricBoost1, energyElectricBoost2, farm* (managed and manual, 20 constants), machineSpeedUpgrade1, machineSpeedUpgrade2, machineEfficiencyUpgrade1.
- Effects from lang text (not Java): Electric Choke -10 RF/t output, -2 EU/t intake; Electric Efficiency -1 EU/t; Electric Boost I +20 RF/t, +7 EU/t; Electric Boost II +40 RF/t, +15 EU/t; Speed Boost I +12.5% speed, +5% power; Speed Boost II +25%, +10%; Machine Efficiency -10% power.
- Layouts: "machine.upgrade" (CircuitSocketType.MACHINE, registered in PluginFactory.preInit) and "engine.tin" (electric engine, in lang). Solder recipes map tubes onto that layout (see Core recipes).
- OLD only (version 1.4.7): energyDampener1 (legacy id 2, "Fire Dampener" in lang, not a NEW Circuit constant). OLD legacy mappings: energyChoke1 (1), energyDampener1 (2), energyEfficiency1 (3), energyBoost1 (4), energyBoost2 (5).

### Fluids

- Fluids enum (NEW), 17 constants. Created as Forge fluids in PluginFluids.createFluid for the 11 forestryFluids: ETHANOL, BIOMASS, GLASS, HONEY, LEGACY_HONEY, ICE, JUICE, MILK, SEEDOIL, SHORT_MEAD, MEAD. Fluid block created (BlockForustryFluid) only where makeBlock is overridden: ETHANOL, BIOMASS, GLASS, HONEY, ICE, JUICE, MILK, SEEDOIL, SHORT_MEAD, MEAD (10 blocks; constructor numbers 300, 100, 0, 2 are the block's arguments, not read further). LEGACY_HONEY has no block.
- Fluid properties: colour, density, viscosity per constant (ETHANOL 790/1000, BIOMASS 400/6560, GLASS 2400/10000, HONEY 1420/73600, ICE 920/1000, MILK 1030/3000, SEEDOIL 885/5000, SHORT_MEAD 1000/1200, MEAD 1000/1200). Temperature 295 K default, GLASS 1200 K, ICE 265 K.
- Container types per fluid: BUCKET, CAN, CAPSULE, REFRACTORY. ETHANOL, BIOMASS, HONEY, ICE, JUICE, SEEDOIL, SHORT_MEAD, MEAD: all four. GLASS: BUCKET only. WATER: CAN, CAPSULE, REFRACTORY. LAVA: CAN, REFRACTORY. FUEL, OIL: CAN, CAPSULE, REFRACTORY. MILK: vanilla milk bucket as its bucket (not a Forustry item). CREOSOTE, STEAM, LEGACY_HONEY: no containers.
- Container item names: type key + fluid key (bucket, can, waxCapsule, refractory + Ethanol, Biomass...). Empties: canEmpty "Can", waxCapsuleEmpty "Wax Capsule", refractoryEmpty "Refractory Capsule".
- Fluid containers exist only when the fluid is registered; OIL and FUEL are not created by this mod (no fluid in forestryFluids), so their six containers are left out of the feature list.
- Squeezer container recipes (PluginFluids.doInit): empty can + tin ingot, empty wax capsule + beeswax, empty refractory capsule + refractory wax, each with a remnant chance.
- Generator fuels (PluginFluids.doInit): ethanol 32 * setting mode:fuel.ethanol.generator (normal 0.75), rate 4; biomass 8 * setting mode:fuel.biomass.generator (normal 0.75), rate 1.

### Factory machines

- BlockFactoryTesrType (TESR, 8 types, meta = ordinal): BOTTLER 0, CARPENTER 1, CENTRIFUGE 2, FERMENTER 3, MOISTENER 4, SQUEEZER 5, STILL 6, RAINMAKER 7.
- BlockFactoryPlainType (3 types): FABRICATOR 0 (Thermionic Fabricator), RAINTANK 1, WORKTABLE 2. Faces set in preInit.
- Bottler: TilePowered("bottler", 1100, 4000), resource tank 10000 (StandardTank). Process not read.
- Carpenter: TilePowered("carpenter", 1100, 4000), energy per work cycle 2040, FilteredTank 10000 (carpenter recipe fluids), 10-slot ghost crafting grid, craft preview. Recipes below.
- Centrifuge: TilePowered("centrifuge", 800, 5000), socket-able (ISocketable). Process not read.
- Fermenter: TilePowered("fermenter", 2000, 8000), energy per work cycle 4200, input tank 10000 (recipe inputs), product tank 10000 (output).
- Moistener: TileBase("moistener"), water tank 10000 (FluidRegistry.WATER filter). Recipes in the moistener manager (see Core recipes); process body not read.
- Squeezer: TilePowered("squeezer", 1100, 5000), output tank 10000 (OUTPUT mode).
- Still: TilePowered("still", 1100, 8000), input 10000 (INPUT), output 10000 (OUTPUT). Cycles per unit from the recipe.
- Rainmaker: TileMillRainmaker extends TileMill, speed 0.01, accepts a rain substrate item (iodine charge, dissipation charge) that the player inserts to set charge; rainSubstrate fuels: iodine charge 10000 duration, 0.01 charge rate; dissipation charge 0.075 charge rate.
- Raintank: TileBase("raintank"), water tank 30000, collects rain and needs energy to bottle it (hint text).
- Thermionic fabricator (FABRICATOR): TilePowered("fabricator", 1100, 3300), energy per work cycle 200, molten glass tank 8000 (INTERNAL), heat max 5000, ghost crafting 9.
- Worktable: TileBase("worktable") with RecipeMemory and a 10-slot ghost crafting display (ctor body not read in full).
- Escritoire and analyzer use BlockCoreType (see Circuits and Core blocks).
- OLD (version 1.4.7): PluginForustryFactory registers recipe managers in preInit (carpenter, moistener, centrifuge, still, bottler, squeezer, fermenter, fabricator). OLD machines were gadget blocks (BlockMachine, BlockMill) with meta; NEW replaces them with the 11 types above.

### Energy engines

- BlockEngineType (5 types): ELECTRIC 0 (Electrical Engine), PEAT 1 (Peat-fired Engine), BIOGAS 2 (Biogas Engine), GENERATOR 3 (Bio Generator), CLOCKWORK 4 (Clockwork Engine).
- PluginEnergy.preInit adds PEAT, BIOGAS and (if setting energy.engine.clockwork) CLOCKWORK. ELECTRIC and GENERATOR are not added in any method read; their registration is not found.
- TileEngine base: TileEngine(hintKey, maxHeat, maxEnergy). Heat, piston speed, energy output via EnergyManager, canConnectEnergy.
- Peat engine: TileEnginePeat("engine.copper", maxHeat 10000, maxEnergy 200000). Fuel: copper engine fuel map (peat args 10, 5000; bituminous peat args 20, 6000; meaning of the two numbers not read). Ash output: 7500 per item. Burn time and duration from fuel.
- Biogas engine: TileEngineBiogas("engine.bronze", 10000, 300000). Fuel tank 10000 (filtered to bronze engine fuels), heating tank 10000 (lava only, INPUT), burn tank 1000 (INTERNAL). Fuels: biomass (50, 2500*setting mode:fuel.biomass.biogas (normal 0.75), 1), water (10, 1000, 3), milk (10, 10000, 3), seed oil (30, 2500, 1), honey (20, 2500, 1), juice (10, 2500, 1).
- Clockwork engine: TileEngineClockwork(null, 300000 heat, 10000 energy). Constants: wind exhaustion 0.05, wind tension base 0.5, wind delay 10, heat max 300000, energy per cycle 2, wind max 8.0. Damage source "engine.clockwork".
- Electric engine: TileEngineElectric("engine.tin", 3000, 100000). Socket inventory (1 slot), energy config, IC2 energy sink (tier 3) when IC2 present, 'euConfig'.
- Bio generator: TileGenerator("generator"), maxEnergy 30000, resource tank 10000 (filtered to generatorFuel keys), IC2 source 30000 when IC2 present. Fuels: ethanol (rate 4), biomass (rate 1) from PluginFluids.doInit.
- OLD (version 1.4.7): PluginForustryEnergy.preInit creates ForustryBlock.engine (one block, meta per engine), registers five circuit legacy mappings, and registerItems is empty. Engine tiles are the same family.

### Mode defaults

Easy has no cfg file: its column is the GameMode constructor default (forustry/core/config/GameMode.java). Normal and hard are assets/extracted/forustry/agrarian/config/forustry/gamemodes/NORMAL.cfg and HARD.cfg. Values are the setting numbers (multipliers for fuel and energy, counts for recipe outputs, cycles and yields as stated).

| key | easy | normal | hard |
|---|---|---|---|
| energy.demand.modifier | 1.0 | 1.5 | 4.0 |
| energy.engine.clockwork | true | true | true |
| farms.fertilizer.value | 2000 | 1000 | 500 |
| fuel.ethanol.combustion | 1.0 | 0.75 | 0.5 |
| fuel.ethanol.generator | 1.0 | 0.75 | 0.5 |
| fuel.biomass.generator | 1.0 | 0.75 | 0.5 |
| fuel.biomass.biogas | 1.0 | 0.75 | 0.5 |
| recipe.output.can | 12 | 10 | 8 |
| recipe.output.capsule | 4 | 3 | 2 |
| recipe.output.refractory | 4 | 3 | 2 |
| recipe.output.fertilizer.apatite | 8 | 6 | 5 |
| recipe.output.fertilizer.ash | 16 | 10 | 0 |
| recipe.output.compost.wheat | 4 | 2 | 1 |
| recipe.output.compost.ash | 1 | 1 | 1 |
| recipe.output.humus.compost | 8 | 8 | 8 |
| recipe.output.humus.fertilizer | 8 | 8 | 8 |
| recipe.output.bogearth.bucket | 6 | 4 | 4 |
| recipe.output.bogearth.can | 8 | 6 | 5 |
| fermenter.cycles.fertilizer | 200 | 200 | 100 |
| fermenter.cycles.compost | 250 | 250 | 150 |
| fermenter.value.fertilizer | 56 | 56 | 56 |
| fermenter.value.compost | 48 | 48 | 48 |
| fermenter.yield.sapling | 250 | 250 | 50 |
| fermenter.yield.cactus | 50 | 50 | 10 |
| fermenter.yield.wheat | 50 | 50 | 10 |
| fermenter.yield.cane | 50 | 50 | 10 |
| fermenter.yield.mushroom | 50 | 50 | 10 |
| squeezer.liquid.apple | 200 | 100 | 60 |
| squeezer.liquid.seed | 10 | 5 | 3 |
| squeezer.mulch.apple | 20 | 10 | 8 |

### Core recipes

Shape strings are the Java patterns. "dict:<name>" is an ore dictionary entry. "mode:<key>" is an output count read from a mode setting whose default is not found in the Java read. Count is 1 unless stated. Time is the Java argument when given; "not set" when the Java gives none.

Crafting and smelting (PluginCore.registerRecipes and registerCrates):
- Smelting apatite ore -> apatite, xp 0.5 (furnace; time vanilla).
- Smelting tin ore -> tin ingot, xp 0.5.
- Smelting copper ore -> copper ingot, xp 0.5. Vanilla copper, noted only.
- Smelting peat -> ash, xp 0.
- Shapeless bronze ingot x4 from tin ingot + 3 copper ingots (only if Config craft bronze enabled).
- Sturdy casing (sturdyMachine): "###","# #","###", # = bronze ingot.
- Tin can: " # ","# #", # = tin ingot; output mode:recipe.output.can (normal 10).
- Bronze gear: " # ","#X#"," # ", # = bronze ingot, X = dict:gearStone if present else copper ingot.
- Copper gear: same, # = copper ingot. Tin gear: same, # = tin ingot.
- Bronze pickaxe: " X "," X ","###", # = bronze ingot, X = dict:stickWood.
- Bronze shovel: " X "," X "," # ", # = bronze ingot, X = dict:stickWood.
- Pickaxe kit: shapeless bronze pickaxe + carton. Shovel kit: shapeless bronze shovel + carton.
- Spectacles (naturalistHelmet): " X ","Y Y", X = bronze ingot, Y = dict:paneGlass.
- Wrench: "# #"," # "," # ", # = bronze ingot.
- Compost (fertilizerBio): " X ","X#X"," X ", # = dirt, X = dict:cropWheat; output mode:recipe.output.compost.wheat (normal 2).
- Compost from ash: same, X = dict:dustAsh; output mode:recipe.output.compost.ash (normal 1).
- Fertilizer (fertilizerCompound) from apatite: " # "," X "," # ", # = dict:sand, X = dict:gemApatite; output mode:recipe.output.fertilizer.apatite (normal 6).
- Fertilizer from ash: "###","#X#","###", # = dict:dustAsh, X = dict:gemApatite; output mode:recipe.output.fertilizer.ash (normal 10).
- Humus from compost: "###","#X#","###", # = dirt, X = fertilizerBio; output mode:recipe.output.humus.compost (normal 8) (soil, meta 0).
- Humus from fertilizer: same, X = fertilizerCompound; output mode:recipe.output.humus.fertilizer (normal 8).
- Bog earth from bucket: "#Y#","YXY","#Y#", # = dirt, X = bucket, Y = dict:sand; output mode:recipe.output.bogearth.bucket (normal 4).
- Bog earth from can (canWater), wax capsule (water), refractory (water), same pattern X = the water container; output mode:recipe.output.bogearth.can (normal 6). Three recipes.
- Silk wisp string: "#","#","#", # = craftingMaterial silkWisp, output minecraft:string.
- Pipette: "  #"," X ","X  ", X = dict:paneGlass, # = minecraft:wool (any damage).
- Apatite storage block: "###" x3, # = dict:gemApatite. Shapeless 9 apatite from block of apatite.
- Tin storage block: "###" x3, # = dict:ingotTin. Shapeless 9 tin ingots from block of tin.
- Bronze storage block: "###" x3, # = dict:ingotBronze. Shapeless 9 bronze ingots from block of bronze.
- Copper storage block and shapeless 9 copper ingots: vanilla copper, noted only.

Squeezer container recipe (PluginFluids.doInit): time 10 with each container: can -> tin ingot (chance 0.05), wax capsule -> beeswax (0.1), refractory capsule -> refractory wax (0.1).

Engine crafting (PluginEnergy.registerRecipes):
- Peat engine: "###"," X ","YVY", # = dict:ingotCopper (3), X = dict:blockGlass, Y = dict:gearCopper (2), V = minecraft:piston.
- Biogas engine: same pattern, # = dict:ingotBronze, Y = dict:gearBronze.
- Clockwork engine (if energy.engine.clockwork): "###"," X ","ZVY", # = dict:plankWood, X = dict:blockGlass, Y = minecraft:clock, Z = dict:gearCopper, V = piston.
- Electric engine and bio generator: no recipe in the code read.

Factory crafting (PluginFactory.registerRecipes), fabricator recipes use fluid mB:
- Copper electron tube x4: 500 mB molten glass, " X ","#X#","XXX", # = dict:dustRedstone, X = dict:ingotCopper (5). Tin tube x4: X = dict:ingotTin. Bronze tube x4: X = dict:ingotBronze. Iron tube x4: X = dict:ingotIron. Gold tube x4: X = dict:ingotGold. Diamond tube x4: X = dict:gemDiamond. Emerald tube x4: X = dict:gemEmerald. Apatite tube x4: X = dict:gemApatite. Lapis tube x4: X = lapis dye (meta 4). Obsidian tube x4: X = obsidian block. Blaze tube x4: X = blaze powder. Ender tube x4: # = minecraft:ender_pearl, X = minecraft:end_stone meta 0.
- Stained glass (16 dye colours, only with apiculture): 4000 mB molten glass, "#","X", # = dict:dyeX (colour i, meta 15 - i), X = propolis wildcard. Output 4 stained glass.
- Clear glass from propolis: 4000 mB, "#","X" with X = propolis wildcard; output 4 minecraft:glass.
- Carpenter, box and fluid per recipe below (time in ticks = Java argument).

Fabricator smelting (fabricatorSmeltingManager, melting point):
- Glass block -> 1000 mB glass, melting 1000. Glass pane -> 375 mB, 1000. Sand -> 1000 mB, 3000. Red sand -> 1000 mB, 3000. Sandstone (meta 0, 1, 2) -> 4000 mB, 4800.

Squeezer (squeezerManager, time 10 unless shown):
- Apple -> juice (setting mode:squeezer.liquid.apple (normal 100) mB) + mulch (setting mode:squeezer.mulch.apple (normal 10)).
- Carrot -> juice + mulch, same settings.
- Wheat seeds -> seed oil (setting mode:squeezer.liquid.seed (normal 5) mB). Potato -> seed oil. Poisonous potato -> seed oil.
- Phosphor x2 + cobblestone -> 1600 mB lava.
- Cactus -> 500 mB water.
- Snowball + ice shard x4 -> 4000 mB ice.

Still (stillManager, cycles per unit):
- 10 mB biomass -> 3 mB ethanol, 100 cycles.
- 1000 mB legacy honey -> 1000 mB honey, 1 cycle (only if legacy honey fluid registered).

Moistener (moistenerManager, time argument):
- Wheat seeds -> minecraft:mycelium, 5000.
- Cobblestone -> minecraft:mossy_cobblestone, 20000.
- Stone brick -> mossy stone brick (meta 1), 20000.
- Factory preInit moistener resources: wheat -> mouldy wheat (0, 300), mouldy wheat -> decaying wheat (1, 600), decaying wheat -> mulch (2, 900).

Fermenter (addFermenterRecipes, biomass fluid, yield setting):
- Saplings meta 0 to 5 -> biomass, yield mode:fermenter.yield.sapling (normal 250).
- Cactus -> biomass, yield mode:fermenter.yield.cactus (normal 50). Wheat -> biomass, yield mode:fermenter.yield.wheat (normal 50). Potato -> biomass, 2 * yield wheat (normal 2 x 50 = 100). Sugar cane -> biomass, yield mode:fermenter.yield.cane (normal 50). Brown and red mushroom -> biomass, yield mode:fermenter.yield.mushroom (normal 50).
- Preinit fermenter fuels: fertilizer compound (value and cycles from mode:fermenter.value.fertilizer (normal 56) and mode:fermenter.cycles.fertilizer (normal 200)), compost (fertilizerBio and mulch, mode:fermenter.value.compost (normal 48) and mode:fermenter.cycles.compost (normal 250)).

Carpenter (carpenterManager: time, fluid mB, box, output, shape):
- 50, seed oil 250, no box: impregnated casing, "###","# #","###", # = dict:logWood (8).
- 50, seed oil 500, no box: escritoire block (meta 1), "#  ","###","# #", # = dict:plankWood (6).
- 10, seed oil 100, no box: impregnated stick x2, "#","#", # = dict:logWood.
- 5, water 250, no box: wood pulp x4, "#", # = dict:logWood.
- 5, water 250, no box: paper x1, "#","#", # = dict:pulpWood.
- 5, water 1000, no box: humus x9, "###","#X#","###", # = dirt (8), X = mulch.
- 5, water 1000, no box: bog earth x8, "#X#","XYX","#X#", # = dirt (4), X = dict:sand (4), Y = mulch.
- 75, water 5000, no box: hardened casing, "# #"," Y ","# #", # = dict:gemDiamond (4), Y = sturdy casing.
- 20, water 1000, no box: basic circuit board, "R R","R#R","R R", # = dict:ingotTin, R = dict:dustRedstone (6).
- 40, water 1000, no box: enhanced circuit board, "R#R" x3, # = dict:ingotBronze (3), R = redstone (6).
- 80, water 1000, no box: refined circuit board, "R#R" x3, # = dict:ingotIron (3), R = redstone (6).
- 80, water 1000, no box: intricate circuit board, "R#R" x3, # = dict:ingotGold (3), R = redstone (6).
- 40, water 1000, no box: soldering iron, " # ","# #","  B", # = dict:ingotIron (3), B = dict:ingotBronze.
- 5, water 1000, no box: iodine charge (apiculture), "Z#Z","#Y#","X#X", # = pollen cluster (4), X = gunpowder (2), Y = canEmpty, Z = honey drop (2).
- 5, water 1000, no box: dissipation charge (apiculture), "Z#Z","#Y#","X#X", # = royal jelly (4), X = gunpowder (2), Y = canEmpty, Z = honeydew (2).
- 5, water 1000, no box: carton x2, " # ","# #"," # ", # = dict:pulpWood (5).
- 10, water 500, no box: woven silk, "###" x3, # = silk wisp (9).
- 20, no fluid, box carton: bronze pickaxe kit output kitPickaxe, "###"," X "," X ", # = dict:ingotBronze (3), X = dict:stickWood (2).
- 20, no fluid, box carton: kit shovel, " # "," X "," X ", # = bronze ingot (1), X = stickWood (2).
- No time set, no fluid, no box: bronze ingot x2 from broken pickaxe; bronze ingot x1 from broken shovel.
- Pulsating mesh: 100 time, no fluid, " # ","###"," # ", # = pulsating mesh (5), output minecraft:ender_pearl.
- Mode-driven recipes in preInit of PluginFactory: none besides the fuels above.

Factory machine crafting (RecipeUtil.addRecipe):
- Bottler (factoryTESR BOTTLER): "X#X","#Y#","X#X", # = dict:blockGlass (4), X = canEmpty (4), Y = sturdy casing.
- Carpenter: "X#X","XYX","X#X", # = blockGlass (2), X = dict:ingotBronze (6), Y = sturdy casing.
- Centrifuge: "X#X","XYX","X#X", # = blockGlass (2), X = dict:ingotCopper (6), Y = sturdy casing.
- Fermenter: "X#X","#Y#","X#X", # = blockGlass (4), X = dict:gearBronze (4), Y = sturdy casing.
- Moistener: "X#X","#Y#","X#X", # = blockGlass (4), X = dict:gearCopper (4), Y = sturdy casing.
- Squeezer: "X#X","XYX","X#X", # = blockGlass (2), X = dict:ingotTin (6), Y = sturdy casing.
- Still: "X#X","#Y#","X#X", # = blockGlass (4), X = dict:dustRedstone (4), Y = sturdy casing.
- Rainmaker: "X#X","#Y#","X#X", # = blockGlass (4), X = dict:gearTin (4), Y = hardened casing.
- Thermionic fabricator (factoryPlain FABRICATOR): "X#X","#Y#","XZX", # = blockGlass (3), X = dict:ingotGold (4), Y = sturdy casing, Z = dict:chestWood.
- Raintank: "X#X","XYX","X#X", # = blockGlass (2), X = dict:ingotIron (6), Y = sturdy casing.
- Worktable: "B","W","C", B = minecraft:book, W = dict:craftingTableWood, C = dict:chestWood.

Solder recipes (ChipsetManager.solderManager, layout machine.upgrade):
- Electron tube EMERALD (1) -> circuit machineSpeedUpgrade1.
- Electron tube BLAZE (1) -> machineSpeedUpgrade2.
- Electron tube GOLD (1) -> machineEfficiencyUpgrade1.

Crates (PluginCore.registerCrates, registered with StorageManager.crateRegistry, not recipes): 52 crate entries, owned by the storage module; not mapped here.

### Core hazards and hooks

- Forge fluid registration: FluidRegistry.registerFluid with density, viscosity, temperature per Fluids constant; in-world fluid blocks via GameRegistry.registerBlock (ItemBlock). Needs a fluid hook (fluid + block + bucket pickup).
- FillBucketHook and TextureHook (PluginFluids lines 142, 172): fill-bucket for Forustry fluids and a texture hook. Needs fluid bucket and texture hooks.
- Ore dictionary: names registered in ItemRegistryCore and fruits (gemApatite, ingotCopper, ingotTin, ingotBronze, dustAsh, brickPeat, gearBronze, gearCopper, gearTin, itemBeeswax, pulpWood, one per fruit). Recipes depend on dict:* names (sand, logWood, plankWood, dustRedstone, ingotIron, ingotGold, gemDiamond, gemEmerald, chestWood, blockGlass, paneGlass, stickWood, cropWheat, craftingTableWood, dyeX). Needs an ore-dictionary hook.
- Crafting shapes with ore dictionary and wildcard inputs (propolis wildcard, wool wildcard meta 32767 for the pipette). Needs shaped recipes with tag inputs and wildcard damage.
- Custom recipe managers (carpenter, fabricator, fabricator smelting, squeezer, still, moistener, fermenter, solder, container recipe). None are vanilla; each is a Rekkit-side machine recipe table. Needs machine-recipe hooks, not vanilla crafting.
- Fuel managers: FuelManager.generatorFuel, copperEngineFuel, bronzeEngineFuel, fermenterFuel, moistenerResource, rainSubstrate. Needs a fuel registry hook (fluid and item keys).
- GameRegistry.registerFuelHandler(this) in PluginForustryCore preInit (OLD); NEW PluginCore getFuelHandler returns FuelHandler (line 304, body not read). Needs a burn-time hook; NEW FuelHandler not read.
- Tools: bronze pickaxe and shovel harvest level 3; soldering iron durability 5. Needs tool harvest-level and durability fields.
- Clockwork engine: damage source "engine.clockwork" (death message keys in lang), redstone-gated (isRedstoneActivated). Needs a custom damage source hook and redstone input.
- Rainmaker and raintank: weather checks (isRaining, notRaining, noRainBiome, noSkyRainTank, lang errors). Needs world rain, biome rainfall and sky-visibility hooks.
- Electric engine and bio generator: IC2 energy sink (tier 3) and source (30000) only when IC2 is present. Optional hooks, gated by PluginIC2.
- Peat engine: BuildCraft statements trigger (@Method modid BuildCraftAPI|statements, getExternalTriggers). Optional hook; not needed for the port.
- Commands: RootCommand, CommandVersion, CommandPlugins (console). Not needed.
- Mode settings: every recipe output, fuel value, fermenter cycle and squeezer amount reads ForustryAPI.activeMode (GameMode; defaults in the Mode defaults table). Needs a Rekkit mode table carrying the normal numbers.
- Config flags read by the core: Config.isCraftingBronzeEnabled, isFluidEnabled, isBlockEnabled, energy.engine.clockwork, apiculture module gate (PluginManager.Module.APICULTURE) for stained glass and iodine and dissipation recipes.
- Hook for the apiculture-dependent recipes: propolis wildcard, pollen cluster, royal jelly, honeydew, honey drop. These need the apiculture port first.
- Multi-version: OLD has item ids in Config (ids 5000..13556), which NEW drops; no hook needed.

### map_goods

# forustry map_goods: storage, mail, food, pipes, compat

Sources. NEW = forestry_1.7.10-4.2.16.64 (wins where both share a feature). OLD = `assets/decompiled/forustry` (1.4.7 / 2.0.0.11 as given). Numbers are from the Java as read. Vanilla names are resolved from `target/fleet/mcp/fields.csv` and `methods.csv`. "not found" means not in the Java read.

### PluginStorage (NEW)
`forustry/plugins/PluginStorage.java:71-477`, 17 methods. `setupAPI` 85-118 creates `CrateRegistry` and `BackpackInterface`, sets 6 `backpackItems` lists and registers 8 `BackpackDefinition`s (apiarist and lepidopterist only if the module is on). `setDefaultsForConfig` 179-334 fills the accept lists. `registerRecipes` 435-462. `createCrateRecipes` 372-389 makes one crating and one uncrating recipe per registered crate (`addCrating` 391-395, `addUncrating` 397-400).

### ItemRegistryStorage (NEW)
`forustry/storage/items/ItemRegistryStorage.java:14-69`. Registers `crate` (ItemCrated, 15) and 14 backpack items (lines 31-68): apiaristBag and lepidopteristBag (`ItemBackpackNaturalist`), then miner, digger, forester, hunter, adventurer, builder, each T1 and T2 (`ItemBackpack`).

### ItemBackpack, BackpackDefinition, enums (NEW)
`forustry/storage/items/ItemBackpack.java:36-287` (25 methods). `getSlotsForType` 231-241: APIARIST 125, T2 45, T1 15 (default 15). `getBackpackSize` 164-166. Enums: `EnumBackpackType` {APIARIST, T1, T2}; `BackpackMode` {NORMAL 0, LOCKED 1, RECEIVE 2, RESUPPLY 3} (`BackpackMode.java:3-8`). `BackpackDefinition.java:17-218` (20 methods): fields name, primaryColor, secondaryColor, and sets of valid stacks, ore ids, item classes, block classes. Subclasses `BackpackDefinitionApiarist` and `BackpackDefinitionLepidopterist` (197-217) are naturalist definitions. Lepidopterist's backpack uses type APIARIST (paged inventory, `ItemRegistryStorage.java:43`).

### Backpack pickup, modes and resupply (NEW)
The mode is the backpack's meta (damage): `getMode` 243-252: meta 0 NORMAL, 1 LOCKED, 2 RECEIVE, 3 or more RESUPPLY.

- **Pickup** `PickupHandlerStorage.onItemPickup` 14-43. Skipped when the player's open container is `ContainerBackpack` or `ContainerNaturalistBackpack`. Order: (1) `topOffPlayerInventory` 45-63 fills the player's partly filled stacks of the same item first (slot order, first stack that takes all wins); (2) the player's inventory slots are walked in order and every `ItemBackpack` whose definition accepts the item gets `ItemBackpack.tryStowing`, until the stack is empty. Returns true when all of it is taken.
- **Stow** `tryStowing` 85-105: a LOCKED pack returns the stack unchanged. Otherwise `BackpackStowEvent` (cancelable), then `InventoryUtil.moveItemStack` into the pack.
- **Switching modes**: a plain right-click opens the GUI (`onItemRightClick` 61-71). Sneak + right-click in the air: `switchMode` 107-116 cycles NORMAL, LOCKED, RECEIVE, RESUPPLY, NORMAL; RESUPPLY is skipped when `Config.enableBackpackResupply` is off. Sneak + right-click on a block: `evaluateTileHit` 123-142. An inventory with no slots is consumed and does nothing. RECEIVE pulls every item the pack accepts out of the chest (`tryChestReceive` 154-162). Any other mode pushes all pack stacks into the chest (`tryChestTransfer` 144-152). LOCKED does not stop this push; only pickup checks LOCKED.
- **Resupply** `ResupplyHandler.resupply` 31-57, called from `TickHandlerCoreServer.onWorldTick` (phase END, each player, only when `Config.enableBackpackResupply`). It acts only when the player's open container is `ContainerPlayer`. For each backpack in the main inventory in RESUPPLY mode: the meta counts up by 1 per tick from 3 to 40 (37 ticks). At 40 it acts every tick: posts `BackpackResupplyEvent` (cancelable), then each backpack slot that holds a stack gives one item to one partly filled matching stack in the player's inventory (`topOffPlayerInventory` 59-73). The counter is never reset at 40; switching the mode replaces the meta, which restarts the count.
- Slots per tier: APIARIST 125, T2 45, T1 15 (above).

### Crates (NEW)
`forustry/core/items/ItemCrated.java:15-62`. Constructor `ItemCrated(ItemStack contained, boolean usesOreDict)`. `onItemRightClick` (`onItemRightClick` 32-45) takes 1 crate and drops 9 of the contained stack with a 40-tick pickup delay; with no contained stack it does nothing. Name: "Crate" when empty, else "Crated %s" (`for.item.crated.grammar`). `CrateRegistry.java:13-56` (`registerCrate(stack|item|block, uid[, oreDict])`).

Crate process:
- A crate holds 9 items.
- Packing (carpenter, `addCrating` 391-395): "###" "###" "###" of the uncrated item plus an empty crate (`items.crate`) makes the crate. Water 100 mB, 5 ticks.
- Unpacking (carpenter, `addUncrating` 397-400): 1 crate gives 9 of the item (its meta kept). No fluid, 5 ticks.
- `createCrateRecipes` makes one pair per registered crate.

Crate registrations. Every `registerCrates` in NEW (found with `make java-find`):

| source | crates | content |
|---|---|---|
| ForustryPlugin 48-49 (base) | 0 | empty |
| PluginCore 100-154 | 52 | Forustry's own: peat, apatite, fertilizer compound, mulch, phosphor, ash, tin, copper and bronze ingots (oredict), humus soil and bog earth soil (blocks.soil). Vanilla: wheat minecraft:wheat; cookies minecraft:cookie; redstone minecraft:redstone; lapis minecraft:lapis_lazuli (dye meta 4); reeds minecraft:sugar_cane; clay minecraft:clay_ball; glowstone minecraft:glowstone_dust; apples minecraft:apple; netherwart minecraft:nether_wart; charcoal minecraft:charcoal (coal meta 1); coal minecraft:coal (meta 0); seeds minecraft:wheat_seeds; potatoes minecraft:potato; carrots minecraft:carrot; wood minecraft:oak_log, spruce minecraft:spruce_log, birch minecraft:birch_log, jungle minecraft:jungle_log (log meta 0 to 3); acacia minecraft:acacia_log, dark oak minecraft:dark_oak_log (log2 meta 0 and 1); cobblestone minecraft:cobblestone; dirt minecraft:dirt; podzol minecraft:podzol (dirt meta 2); stone minecraft:stone; brick minecraft:bricks; cacti minecraft:cactus; sand minecraft:sand; red sand minecraft:red_sand (sand meta 1); obsidian minecraft:obsidian; netherrack minecraft:netherrack; soulsand minecraft:soul_sand; sandstone minecraft:sandstone; netherbrick minecraft:nether_bricks; mycelium minecraft:mycelium; gravel minecraft:gravel; saplings minecraft:oak_sapling, spruce_sapling, birch_sapling, jungle_sapling, acacia_sapling, dark_oak_sapling (sapling meta 0 to 5) |
| PluginApiculture 344-366 | 20 | Forustry's own: beeswax, pollen cluster (normal and crystalline), propolis, honeydew, royal jelly, refractory wax, 13 honeycomb types (honey, cocoa, simmering, stringy, frozen, dripping, silky, parched, mysterious, powdery, wheaten, mossy, mellow) |
| PluginArboriculture 160-169 | 7 | Forustry's own fruits: cherry, walnut, chestnut, lemon, plum, papaya, dates |
| PluginIC2 189-214 | 6 | IC2 items (needs IC2): resin, rubber, scrap, matter (UUM), silver ingot and bronze ingot (oredict) |
| PluginNatura 98-196 | 36 | Natura items (needs Natura): 8 berries, barley, 8 natura saplings, 5 rare saplings, potash apple, 3 glowshrooms, 5 logs (4 + willow), bloodwood, 2 darkwood/fusewood, heatsand, tainted soil |

`PluginManager.java:188` calls every plugin's `registerCrates`. No other plugin registers crates. Crated names are "Crated %s" with the contained name resolved at runtime. The 79 Forustry and vanilla crates are JSON items; the 42 IC2 and Natura crates are the feature `compat_crates`.

OLD: `PluginForustryStorage.registerCrates` 366-367 is empty; crates come from the IC2 plugin (`initCrates` 160-173).

### Storage (OLD)
`PluginForustryStorage.java:34-429` (18 methods). `registerItems` 135-184: apiarist (config 13048), and T1/T2 pairs: miner 13049/13088, digger 13050/13089, forester 13051/13090, hunter 13052/13091, adventurer 13096/13097, builder 13106/13107. No lepidopterist, no naturalist paging. `registerBackpackItems` 187-282: accept lists per backpack (miner 18 stacks, digger 12, forester 17, hunter 30, builder 17; adventurer none). `registerRecipes` 285-345.

### Mail: PluginMail, registry, enums (NEW)
`forustry/plugins/PluginMail.java:31-135` (8 methods). `preInit` 50-63 adds the `/forustry mail` command and the mail alert event handler when enabled, and sets 3 machine definitions on the mail block: MAILBOX faces (0,1,2,2,2,2,0,7), TRADESTATION (0,1,2,3,4,4,0,7), PHILATELIST (0,1,2,3,2,2,0,7). `registerRecipes` 82-129. `ItemRegistryMail.java:5-9`: stamps, letters, catalogue. `BlockRegistryMail.java:6-8`: one block `mail` (`BlockMail`, `ItemBlockForustry`). `BlockMailType.java:11-40`: MAILBOX (TileMailbox), TRADESTATION (TileTrader), PHILATELIST (TileStampCollector), meta = ordinal 0-2.

### Mail: letters, postage, delivery (NEW)
- **Postage owed**: `Letter.requiredPostage` 141-151: 1, plus one for each filled attachment slot. Each attachment adds 1n.
- **Paid**: `Letter.isPostPaid` 128-138: the sum of (stamp value x count) must reach the required postage. Stamp values come from `EnumPostage` (`forustry/api/mail/EnumPostage.java:3-23`: P_0 0, P_1 1, P_2 2, P_5 5, P_10 10, P_20 20, P_50 50, P_100 100, P_200 200). Only P_1 to P_100 have stamps.
- **Lodging** `PostOffice.lodgeLetter` 114-147, in this order: already processed gives ALREADY_MAILED; not postpaid gives NOT_POSTPAID; not mailable gives NOT_MAILABLE. Then each recipient's carrier `deliverLetter`; the first state that is not OK is returned. On OK, `collectPostage` 150-157 adds each stamp's count to `collectedPostage` by postage tier, and the post office saves.
- **Carriers**: `PostalCarrier.deliverLetter` 49-51. A TRADER recipient goes to the trade station's `handleLetter` (NO_MAILBOX if there is none). A player recipient goes to the POBox `storeLetter` 58-74: NO_MAILBOX if there is no box, MAILBOX_FULL if its 84 slots are full, else OK, and the player gets a POBox info packet.
- **Delivery interval**: not found; none in this code. Lodging is immediate, with no timer in `PostOffice` or `PostalCarrier`.
- **Mailbox send**: `TileMailbox.openGui` 36-50 with a letter in hand calls `tryDispatchLetter` 69-79 (lodge with doLodge true). On success one letter is taken from the held stack. On failure the player gets the chat "for.chat.mail.<state>" and keeps the letter. Without a letter in hand, the mailbox GUI opens (84 letter slots, `ContainerMailbox` SLOT_LETTERS_COUNT). `updateServerSide` 53-58 links the owner's POBox once.
- **Unpaid mail**: NOT_POSTPAID. Nothing is lodged and nothing is charged; the letter stays with the sender.

### Trade station (NEW)
`forustry/mail/TradeStation.java:144-244` (`handleLetter`, the per-trade logic). Virtual stations skip the paper, trade-good, buffer and stamp checks; the offer check always applies.
- Paper: 1 per trade, 2 when the owner gets a notice. Missing gives INSUFFICIENT_PAPER.
- Offer: the letter's attachments must match the offer in station slots 1-4 (`containsSets`). None gives INSUFFICIENT_OFFER.
- Trade goods: slot 0 must fill at least one order, else INSUFFICIENT_TRADE_GOOD. The buffer must have room, else INSUFFICIENT_BUFFER.
- Postage: the reply's required postage (1 plus its attachments, one trade good per order, plus surplus attachments) is paid from the station's stamps, else INSUFFICIENT_STAMPS.
- Per trade: the reply letter (one attachment per order) is lodged through the post office (RESPONSE_NOT_MAILABLE if that fails). Then the offer items go back into the station inventory, and one paper, the stamps and the trade goods are removed.
- Owner notice: a second letter goes to the owner with one P_1 stamp (1n), costing another paper and stamp.

### Stamp collector (NEW)
`forustry/mail/tiles/TileStampCollector.java:15-50`. Every 20 ticks (`updateOnInterval(20)`) it takes one stamp from the post office: any stamp when slot 0 (the filter) is empty, otherwise one of the filter stamp's postage tier. It stows that stamp into the 27 buffer slots (1-27). Its GUI is `GuiStampCollector`.

### Stamps (NEW)
`forustry/mail/items/EnumStampDefinition.java:10-72`: 7 values (table below). `ItemStamps` (ItemOverlay, `getPostage` 15-23) and `ItemLetter` (ItemWithGui; right-click opens the letter GUI only when the stack is 1, `onItemRightClick` 30-40): outlined only. `ItemCatalogue` (ItemWithGui): outlined only.

### Food: PluginFood, ItemRegistryFood, beverages (NEW)
`forustry/plugins/PluginFood.java:18-55`. `preInit` 34-49 registers the Short Mead and Mead liquid containers (1000 mB each, into an empty bottle), adds pollen-cluster ingredients ("Strong Curative" normal, "Weak Curative" crystalline) and infuser mixtures: `addMixture(meta, ingredient, effect)`: normal pollen cluster, meta 1, strongAntidote; crystalline pollen cluster, meta 1, weakAntidote. `registerRecipes` 52-54 (infuser).

Items (`ItemRegistryFood.java:9-20`):

| item | hunger | saturation | use | effects |
|---|---|---|---|---|
| honeyed slice | 8 | 0.6 | food | none |
| honey pot | 2 | 0.2 | drink | none |
| ambrosia (`ItemAmbrosia` 7-17) | 8 | 0.6 | drink, always edible | regeneration for 40 ticks, level 0, chance 1.0 (every eating) |
| mead short (meta 0) | 1 | 0.2 | beverage, 32 ticks, always edible | from the stack's NBT only |
| mead curative (meta 1) | 1 | 0.2 | beverage, 32 ticks, always edible | from the stack's NBT only |
| mead (meta 2) | 10 | 0.1 | beverage, 32 ticks, always edible | from the stack's NBT only |

Beverage detail: `EnumBeverage.java:10-89`, the meta is the ordinal (`ItemBeverage.get` 132-134 uses `beverage.ordinal()`). Liquid colours are in the enum. The beverage's effects are the list in its NBT (`BeverageEffect.loadEffects` 45-69). `ItemBeverage.onFoodEaten` (`onFoodEaten` 34-56) gives the bottle back and then, on the server only, runs each effect's `doEffect`.

Beverage effects (`BeverageEffect.java:13-89`, `BeverageEffectDrunk` 8-25, `BeverageEffectAntidote` 7-31):
- weakAlcoholic (id 10, chance 0.2): confusion (`confusion`) for 500 ticks, level 0, per chance roll on each drink.
- weakAntidote (id 20, chance 0.5): removes poison (`poison`) when a roll is below 0.5. Level "II".
- strongAntidote (id 21, chance 1.0): removes poison every time. Level "III".

The base stack in `ItemRegistryFood` 16-19 is given weakAlcoholic, but only on a template stack that is discarded. `get()` and the creative list (`getSubItems` 89-95) add no NBT. So a beverage has effects only when something writes them, which is the infuser.

Infuser (reachable): recipe "X","#","X" ('#' iron ingot, 'X' bronze ingot, NEW), as in the goods recipes. `ItemInfuser` (ItemWithGui 10-20) opens `GuiInfuser` and `ContainerInfuser` over `ItemInventoryInfuser`. Process: `InfuserMixtureManager.getSeasoned` 64-82 takes the base beverage's effects, appends the effect of every matching mixture (`getMatchingMixtures` 34-44), and sets the output meta to the heaviest matching mixture's meta (meta 1 = mead curative). Pollen is accepted when `isIngredient` 24-32 is true. Result: a curative mead carrying strongAntidote (normal pollen) or weakAntidote (crystalline pollen). The GUI slot layout and tick time are not read.

### Pipes: PluginPropolisPipe (OLD only)
`PluginPropolisPipe.java:27-109` (OLD). Config category "pipes", id `propolisPipe` default 14000. `postInit` 52-64 loads the BuildCraft Transport proxy and calls `initPropolisPipe` and `registerCraftingPropolis`. `forustry/pipes/proxy/ProxyPipes.java:14-26`: creates pipe item `PipeItemsPropolis` named "Apiarist's Pipe" (14-16); recipe "#X#" with '#' propolis (meta 0) and 'X' BuildCraft `pipeItemsDiamond` (24-26). NEW has no propolis pipe. The pipe body (PipeItemsPropolis) is not read.

### Backpacks
| id | name (lang) | primary colour (decimal) | accepts | slots |
|---|---|---|---|---|
| apiarist_bag | Apiarist's Backpack | 12882493 | apiary items (naturalist definition, `BackpackDefinitionApiarist`) | 125 (APIARIST) |
| lepidopterist_bag | Lepidopterist's Backpack | 10050353 | butterfly items (naturalist) | 125 (APIARIST) |
| miner_bag / miner_bag_t2 | Miner's Backpack / Miner's Woven Backpack | 3545213 | 6 stacks + ore dict patterns `(ore\|dust\|gem\|ingot\|nugget\|crushed\|cluster\|denseore)[A-Z].*` + runtime list | 15 / 45 |
| digger_bag / digger_bag_t2 | Digger's Backpack / Digger's Woven Backpack | 3554501 | 10 stacks + dict cobblestone, stone, sand, `(stone)[A-Z].*` except stoneRod | 15 / 45 |
| forester_bag / forester_bag_t2 | Forester's Backpack / Forester's Woven Backpack | 3437607 | 13 stacks + dict logWood, stickWood, woodStick, saplingTree, `(crop\|seed\|tree)[A-Z].*` | 15 / 45 |
| hunter_bag / hunter_bag_t2 | Hunter's Backpack / Hunter's Woven Backpack | 4268565 | 37 stacks | 15 / 45 |
| adventurer_bag / adventurer_bag_t2 | Adventurer's Backpack / Adventurer's Woven Backpack | 8370370 | runtime list only (not read) | 15 / 45 |
| builder_bag / builder_bag_t2 | Builder's Backpack / Builder's WovenBackpack | 14498362 | 22 stacks + 2 apiary blocks (candle, stump) + dict stone, plankWood, stairWood, slabWood, fenceWood, glass, blockGlass, paneGlass + `(block\|paneGlass\|slabWood\|stainedClay\|stainedGlass)[A-Z].*` | 15 / 45 |

Secondary colours: the 2-argument constructor is used for all six tiers; the secondary value is not read (not found). T1 and T2 of one backpack share a definition, so accepts are identical. OLD: same primary colours and T1/T2 pairs; OLD accept lists are the runtime lists in `registerBackpackItems` (counts above); OLD adventurer has none.

### Crate and backpack recipes (NEW)
Crate recipes are dynamic (above). Stamps, letters and the rest are in the goods recipes.

### Compat plugins
NEW: `forustry/plugins/compat/*`. OLD: `forustry/plugins/Plugin*.java`. "Adds" lists the Java's effect. Partially read methods are marked.

| plugin (NEW) | registration read | adds | needs |
|---|---|---|---|
| PluginAgriCraft | registerRecipes 39-90 | seed oil from 31 "seed*" items (squeezer, seed amount from setting); farm orchard crop (7) | AgriCraft |
| PluginBiomesOPlenty | doInit 55-71, registerRecipes 74-81, registerBackpackItems 193-212 | saplings, persimmon, flowers (apiary), farm crops and fermenter/squeezer (helpers 83-146 not read); backpack: miner 4 blocks, digger 8, forester petals | BiomesOPlenty |
| PluginBuildCraftFuels | doInit 34-45 | ethanol fuel (40 power, 15000 x combustion setting), ice coolant (6 x water cooling) | BuildCraft |
| PluginBuildCraftRecipes | registerRecipes 30-32 | refinery: biomass 4 mB to ethanol 1 mB, 100 ticks, energy 1 | BuildCraft |
| PluginBuildCraftStatements | doInit 38-40 | registers trigger provider (statements not read) | BuildCraft |
| PluginBuildCraftTransport | registerRecipes 34-42 | shapeless pipeWaterproof from beeswax | BuildCraft Transport |
| PluginChisel | registerRecipes 25-33 | digger backpack accepts granite, limestone, marble, andesite, diorite (IMC) | Chisel |
| PluginEnderIO | doInit 34-45 | ethanol fuel (40, same setting), ice coolant 6.0 (IMC fluidFuel:add, fluidCoolant:add) | EnderIO |
| PluginErebus | registerRecipes 31-44 | squeezer: erebus honey drip (meta 21) to 100 mB honey, 10 ticks, remnant propolis | Erebus |
| PluginExtraUtilities | doInit 43-51, registerRecipes 54-60 | farm ender lily (meta 0, growth 7), solder managed-farm circuit with ender tube | ExtraUtilities |
| PluginGrowthCraft | registerRecipes 43-142 | seed oil from apple, grape, hop, rice seeds; juice from grapes; fermenter hops, bamboo; centrifuge comb to beeswax, honey drop, honeydew; backpack forester entries | GrowthCraft (Apples, Grapes, Hops, Rice, Bamboo, Bees) |
| PluginHarvestCraft | registerRecipes 46-344 (read 46-100 only) | berries, fruits, tree fruits, trees, herbs, spices, vegetables: farm and squeezer entries | HarvestCraft |
| PluginIC2 | preInit 111-142, doInit 146-162, registerBackpackItems 166-185, registerCrates 189-214, registerRecipes 218-313 | BLOCKS: engine ELECTRIC and GENERATOR (EngineDefinition, `BlockRegistryEnergy.engine`); ITEM-LEVEL: circuit layout engine.tin, circuits choke 1, efficiency 1, boost 1 and 2; crates (above); rubber chain (fabricator, centrifuge propolis to resin, fuel can bottling, bronze biogas fuel); forester backpack resin, rubber, sapling, leaves; solder recipes | IC2 (IndustrialCraft2) |
| PluginImmersiveEngineering | postInit 36-45 | hemp seed to seed oil; farm wheat hemp crop | ImmersiveEngineering |
| PluginMagicalCrops | postInit 41-237 (read 41-100) | seed lists (magic, elements, mod metals, souls, potions, beta seeds) feeding farms and squeezer (helper 239-257 not read) | MagicalCrops |
| PluginMineFactoryReloaded | registerRecipes 43-59 | propolis from rubber raw (only when IC2 is off), rubber sapling fermenter, farmArboreal IMC | MineFactoryReloaded |
| PluginNatura | preInit 62-95, registerCrates 98-196, registerRecipes 199-276 | saplings (fermenter, farmArboreal IMC); berries, barley, netherfood, logs crates (36); moistener barley to mouldy wheat; seed oil; juice; compost | Natura |
| PluginPlantMegaPack | registerRecipes 45-432 (read 45-100 only) | bamboo, land crops, desert cacti and flowers, flower lists | PlantMegaPack |
| PluginRotaryCraft | registerRecipes 38-53 | canola seed to seed oil (amount / 16); farm wheat and orchard | RotaryCraft |
| PluginWitchery | registerRecipes 46-100 | witch sapling fermenter, acceptable flowers, garlic farm, seed oil from 6 seeds | Witchery |
| OLD PluginBuildCraft | doInit 65-85, initStoneGear 125-131, initWaterproof 133-142 (initLiquids 91-115 not read) | iron engine ice coolant, biofuel fuel (5 power, 40000 burn), biomass refinery, stone gear, pipeWaterproof recipe | BuildCraft |
| OLD PluginIC2 | doInit 72-99, initRubberChain 127-158, initCrates 160-173, registerBackpackItems 175-185 | crates, rubber chain, forester backpack entries; initFermentation 101-110 and initLiquidContainers 112-125 not read | IC2 |
| OLD PluginEE | postInit 48-91 | 3 bee mutations (darkened, reddened, omega) from EE blocks (eeStone meta 8, 9), jubilance providers; registers no item | EE (Equivalent Exchange) |
| OLD PluginFarmCraftory | doInit 74-129 | farm items for wheat and vegetable farms from FarmCraftory seeds and crops | FarmCraftory |

### Goods recipes
NEW (registered in this scope):
| recipe | shape / ingredients | output | fluid | time |
|---|---|---|---|---|
| apiarist_bag | "X#X","VYV","X#X": '#' minecraft:wool (block, no meta given), 'X' minecraft:string, 'V' stickWood, 'Y' apicultureChest | 1 | none | none |
| lepidopterist_bag (if module on) | as above, V stickWood, Y LEPICHEST | 1 | none | none |
| miner_bag T1 | as above, '#' wool, 'X' string, 'V' ingotIron, 'Y' chestWood | 1 | none | none |
| digger_bag T1 | as above, V stone | 1 | none | none |
| forester_bag T1 | as above, V logWood | 1 | none | none |
| hunter_bag T1 | as above, V minecraft:feather | 1 | none | none |
| adventurer_bag T1 | V minecraft:bone | 1 | none | none |
| builder_bag T1 | V minecraft:clay_ball | 1 | none | none |
| 6 T2 backpacks (if FACTORY on) | "WXW","WTW","WWW": 'X' gemDiamond, 'W' woven silk, 'T' the T1 backpack | 1 each | water 1000 | 200 |
| crate from wood (if FACTORY on) | " # ","# #"," # ": '#' logWood | 24 crates | water 1000 | 20 |
| crate packing, per registered crate | "###" x3 of the uncrated item, box = empty crate | 1 crate | water 100 | 5 |
| crate unpacking, per registered crate | 1 crate | 9 of the item | none | 5 |
| letters (shapeless) | paper + propolis wildcard (or honeyDrop fallback) | 1 | none | none |
| stamps (x7, if crafting stamps on, not in collector list) | "XXX","###","ZZZ": X ingredient, # paper, Z honey drop (fallback glue) | 9 | none | none |
| stamps carpenter (x7) | "XXX","###": X ingredient, # paper | 9 | seed oil 300 | 10 |
| paper from letters | "###", '#' letters wildcard | 1 paper | none | none |
| letters carpenter | "###","###": '#' woodPulp | 1 | water 250 | 10 |
| catalogue (shapeless) | stamps wildcard + minecraft:book | 1 | none | none |
| mailbox | " # ","#Y#","XXX": '#' ingotTin, 'X' chestWood, 'Y' sturdyCasing | 1 | none | none |
| trade station | "Z#Z","#Y#","XWX": '#' tube bronze, 'X' chestWood, 'Y' sturdyCasing, 'Z' tube iron, 'W' refined circuit board | 1 | none | none |
| infuser | "X","#","X": '#' ingotIron, 'X' ingotBronze | 1 | none | none |
| infuser mixtures (preInit) | normal pollen cluster to strongAntidote (meta 1); crystalline pollen cluster to weakAntidote (meta 1) | n/a | n/a | n/a |

Stamps (`EnumStampDefinition`, NEW):
| stamp | postage | crafting ingredient | primary | secondary | OLD |
|---|---|---|---|---|---|
| 1n | P_1 | gemApatite | 4885671 | 16777215 | 1p |
| 2n | P_2 | ingotCopper | 15255572 | 16777215 | 2p |
| 5n | P_5 | ingotTin | 10225415 | 16777215 | 5p |
| 10n | P_10 | ingotGold | 8114616 | 16777215 | 10p |
| 20n | P_20 | gemDiamond | 16748593 | 16775133 | not in OLD |
| 50n | P_50 | gemEmerald | 6566359 | 16775133 | not in OLD |
| 100n | P_100 | minecraft:nether_star | 14102970 | 16775133 | not in OLD |

OLD recipes (differences only): backpack T1 shape same pattern with '#' amq.ae, 'X' up.K (string), 'Y' amq.ax (chest), apiarist adds `ForustryBlock.mill` meta 3; T2 carpenter 200 ticks, 1000 mB water, 'W' craftingMaterial meta 3. Stamps: 4 crafting and 4 carpenter recipes (10 ticks, seed oil 300 mB). Letters carpenter matches NEW. Paper from letters: 3 recipes (letter meta 3, 19, 35) where NEW has 1. Infuser matches NEW. Old total: 27 static recipes (NEW in scope: 36 static plus the crate pairs).

### Goods hazards and hooks
- Backpack pickup (`IPickupHandler.onItemPickup`) and resupply (`IResupplyHandler.resupply`, once per world tick per player): the engine must call them for auto-stow and auto-refill; modes NORMAL, LOCKED, RECEIVE, RESUPPLY; config `enableBackpackResupply` gates resupply and the RESUPPLY mode.
- Backpack right-click GUI and the paged naturalist inventory (ContainerNaturalistBackpack, IGuiSelectable): needs a paged item GUI.
- Crate use (right-click drops 9 items) and oredict-based crates (tin, copper, bronze, silver, brass).
- Mail: world-saved post state (PostRegistry, PostOffice, POBox), a save hook (SaveEventHandlerMail), a periodic mail alert handler, the `/forustry mail` command tree (trades, virtualize), packets (letter info request and response, letter text set, trader address request and response, POBox info), and triggers (stamps, paper, postage, buffer).
- Trade station: named stations (must be unique, alphanumeric), virtual mode.
- Food: liquid containers (registerLiquidContainer), always-edible beverages with heal and saturation, beverage effects, the infuser GUI.
- Propolis pipe (OLD only): BuildCraft Transport pipe item created via the proxy; needs BuildCraft at runtime.
- Compat: IMC messages ("add-farmable-sapling", "add-backpack-items", "fluidFuel:add", "fluidCoolant:add") and runtime reflection on other mods' classes (OLD PluginBuildCraft, PluginEE, PluginFarmCraftory, PluginIC2): every such path needs its mod present and skips otherwise.
- API levels: not assessed (outside this read).

### Not read
PostalCarrier's trader path beyond handleTradeLetter, ItemStamps and ItemCatalogue bodies, Letter's other methods, the TradeStation helpers (containsSets use, countFillableOrders, countStorablePayment, getPostage, canPayPostage), ContainerInfuser and GuiInfuser slot layouts, InfuserMixture.matches, ItemForustryFood and ItemAmbrosia base classes beyond the constructors, PipeItemsPropolis, the OLD IC2 fermentation and container helpers, and the compat bodies noted above.

### map_trees

# Forustry map: arboriculture, farming, cultivation (map_trees)

Sources: NEW = forestry_1.7.10-4.2.16.64 (wins), OLD = forustry (1.4.7, read for planters, harvesters, farm logics, species and mutations NEW lacks). Read by method; nothing else opened. Names: NEW lang `assets/extracted/forustry/agrarian/assets/forustry/lang/en_US.lang` (grammar and woodType keys); OLD names are 1.4.7 lang. Vanilla ids: 1.7.10 SRG names resolved through `target/fleet/mcp/fields.csv`; 1.4.7 obfuscated names (`amq.*`, `up.*`, `ur`, `yc`) have no mapping in the repo and stay "unmapped".

### Arboriculture registry (BlockRegistryArboriculture, ItemRegistryArboriculture)
NEW, `forustry\arboriculture\blocks\BlockRegistryArboriculture.java:9-62`: 16 registrations. Wood-typed: logs, planks, slabs, slabsDouble, fences, stairs (BlockLog, BlockPlanks, BlockSlab, BlockArbFence, BlockArbStairs) and the fireproof set (logsFireproof, planksFireproof, slabsFireproof, slabsDoubleFireproof, fencesFireproof, stairsFireproof). Each takes its wood by meta (EnumWoodType ordinal). Other blocks: saplingGE (BlockSapling, the sapling block), leaves (BlockForustryLeaves, `BlockForustryLeaves.java:48-284`), pods (BlockFruitPod, `BlockFruitPod.java:22-119`), arboriculture (BlockArboriculture, meta 0 = ARBCHEST, TileArboristChest, `BlockArboricultureType.java:9-40`). Ore dict wildcards: logWood, plankWood, slabWood, fenceWood, stairWood, treeSapling, treeLeaves.
Items, `forustry\arboriculture\items\ItemRegistryArboriculture.java:7-21`: sapling (ItemGermlingGE SAPLING, item name not found in lang), pollenFertile (ItemGermlingGE POLLEN), treealyzer (ItemTreealyzer), grafter (ItemGrafter 4 uses), grafterProven (ItemGrafter 149 uses).
Shared: fruit items are ItemFruit (core) meta 0-6, `forustry\core\items\ItemFruit.java:53-93`.

### Wood types (EnumWoodType)
NEW, `forustry\api\arboriculture\EnumWoodType.java:7-79`: 29 types in order LARCH, TEAK, ACACIA, LIME, CHESTNUT, WENGE, BAOBAB, SEQUOIA, KAPOK, EBONY, MAHOGANY, BALSA, WILLOW, WALNUT, GREENHEART, CHERRY, MAHOE, POPLAR, PALM, PAPAYA, PINE, PLUM, MAPLE, CITRUS, GIGANTEUM, IPE, PADAUK, COCOBOLO, ZEBRAWOOD. Hardness: SEQUOIA 4.0, BALSA 1.0, GREENHEART 7.5, PINE 3.0, others default (2.0). Vanilla oak, birch, spruce, jungle and acacia logs are the vanilla blocks (TreeDefinition.vanillaWood, `acacia_vanilla` species), not wood types.
OLD, `forustry\arboriculture\WoodType.java:3-55`: 16 types (LARCH..CHERRY), all also in NEW.
Names (NEW lang): log "%TYPE Wood", planks "%TYPE Wood Planks", slab "%TYPE Wood Slab", stairs "%TYPE Stairs", fence "%TYPE Fence", fireproof "%s (Fireproof)" wrapped around the base name (e.g. "Larch Wood (Fireproof)"). Display names (`for.trees.woodType.*`): Larch, Teak, Desert Acacia, Lime, Chestnut, Wenge, Baobab, Sequoia, Kapok, Ebony, Mahogany, Balsa, Willow, Walnut, Greenheart, Cherry, Mahoe, Poplar, Palm, Papaya, Pine, Plum, Maple, Citrus, Giant Sequoia (GIGANTEUM), Ipe, Padauk, Cocobolo, Zebrawood.
Vanilla name clashes (26.4.1 has these names): ACACIA ("Desert Acacia") and CHERRY. Both are Forustry's own woods with their own textures (`textures/blocks/wood/bark.acacia.png`, `planks.acacia.png`, `bark.cherry.png`, `planks.cherry.png`, plus heart.* files), so their 10 entries each carry `not_vanilla` in the JSON. No other wood, species or item name clashes with a vanilla 26.4.1 name (oak, birch, spruce, jungle and dark oak are vanilla logs, not Forustry woods).

### Tree species
NEW, `forustry\arboriculture\genetics\TreeDefinition.java:77-1141`: one enum constant per species with a body (world generator, setAlleles, setSpeciesProperties, registerMutations). OLD, `forustry\plugins\PluginForustryArboriculture.java:318-559` (createAlleles): `Allele.tree*` constants (AlleleTreeSpecies, `forustry\arboriculture\genetics\AlleleTreeSpecies.java:14-102`, default generator WorldGenBalsa).
NEW has 35 species; OLD has 23 tree alleles. Every OLD species except Palm and Boojum is a NEW species (OLD "treeMahogony" is NEW's Mahogany). 1.4.7-only species: Palm (`treePalm`, "Palm", Cocos nucifera, no branch, no generator set, fruit fruitPalm = FruitProviderNone) and Boojum (`treeBoojum`, "Boojum", Fouquieria columnaris, no branch, no generator set). Both use the AlleleTreeSpecies default generator WorldGenBalsa. OLD also sets fruit alleles (fruitNone, fruitApple, fruitCocoa, fruitChestnut, fruitPalm, fruitWalnut, fruitCherry), growth alleles (growthLightlevel, growthAcacia, growthTropical) and leavesNone.

| id | wood | fruit | growth shape class |
|---|---|---|---|
| oak | vanilla oak log meta 0 | apple (fruitApple) | WorldGenOak |
| dark_oak | vanilla dark oak log meta 1 | none set | WorldGenDarkOak |
| birch | vanilla birch log meta 2 | none set | WorldGenBirch |
| lime | LIME | none set | WorldGenSilverLime |
| walnut | WALNUT | walnut | WorldGenWalnut |
| chestnut | CHESTNUT | chestnut | WorldGenChestnut |
| cherry | CHERRY | cherry | WorldGenCherry |
| lemon | CITRUS | lemon | WorldGenLemon |
| plum | PLUM | plum | WorldGenPlum |
| maple | MAPLE | none set | WorldGenMaple |
| spruce | vanilla spruce log meta 1 | none set | WorldGenSpruce |
| larch | LARCH | none set | WorldGenLarch |
| pine | PINE | none set | WorldGenPine |
| sequoia | SEQUOIA | none set | WorldGenSequoia |
| giant_sequoia | GIGANTEUM | none set | WorldGenGiganteum |
| jungle | vanilla jungle log meta 3 | cocoa (fruitCocoa) | WorldGenJungle |
| teak | TEAK | none set | WorldGenTeak |
| ipe | IPE | none set | WorldGenIpe |
| kapok | KAPOK | none set | WorldGenKapok |
| ebony | EBONY | none set | WorldGenEbony |
| zebrawood | ZEBRAWOOD | none set | WorldGenZebrawood |
| mahogany | MAHOGANY | none set | WorldGenMahogany |
| acacia_vanilla | vanilla acacia log meta 0 | none set | WorldGenAcaciaVanilla |
| acacia | ACACIA | none set | WorldGenAcacia |
| padauk | PADAUK | none set | WorldGenPadauk |
| balsa | BALSA | none set | WorldGenBalsa |
| cocobolo | COCOBOLO | none set | WorldGenCocobolo |
| wenge | WENGE | none set | WorldGenWenge |
| baobab | BAOBAB | none set | WorldGenBaobab |
| mahoe | MAHOE | none set | WorldGenMahoe |
| willow | WILLOW | none set | WorldGenWillow |
| sipiri | GREENHEART | none set | WorldGenGreenheart |
| papaya | PAPAYA | papaya | WorldGenPapaya |
| date | PALM | dates | WorldGenDate |
| poplar | POPLAR | none set | WorldGenPoplar |
| palm (1.4.7 only) | none (no wood) | palm (fruitPalm, none) | default WorldGenBalsa, no generator set |
| boojum (1.4.7 only) | none (no wood) | none | default WorldGenBalsa, no generator set |

Notes: "none set" means setAlleles does not set FRUITS. Fruit families are set per species in setSpeciesProperties (not in this table). Vanilla wood meta is `vanillaWood` in each constructor. Palm and Boojum are not in NEW: NEW's "date" species uses the PALM wood, and NEW has no Boojum.

### Tree mutations
NEW, registerMutations of each species in TreeDefinition.java:107-969 (`registerMutation(p1, p2, chance)`). OLD, `PluginForustryArboriculture.createMutations` (`PluginForustryArboriculture.java:596-623`): 22 mutations, every OLD result exists in NEW. The 1.4.7 column shows the differences.

| result | parent 1 + parent 2 | chance | condition | 1.4.7 |
|---|---|---|---|---|
| lime | birch + oak | 15 | none | same |
| walnut | lime + cherry | 10 | none | same |
| chestnut | walnut + lime | 10 | none | same |
| chestnut | walnut + cherry | 10 | none | same |
| cherry | lime + oak | 10 | none | same |
| cherry | lime + birch | 10 | none | same |
| lemon | lime + cherry | 5 | none | NEW only |
| plum | lemon + cherry | 5 | none | NEW only |
| maple | spruce + larch | 5 | none | NEW only |
| larch | spruce + birch | 10 | none | 1.4.7 chance 15 |
| larch | spruce + oak | 10 | none | 1.4.7 chance 15 |
| pine | spruce + larch | 10 | none | same |
| sequoia | larch + pine | 5 | none | same |
| teak | dark oak + jungle | 10 | none | 1.4.7 parents lime + jungle |
| ipe | teak + dark oak | 10 | none | NEW only |
| kapok | jungle + teak | 10 | none | same |
| ebony | dark oak + kapok | 10 | none | 1.4.7 parents kapok + teak |
| zebrawood | ebony + poplar | 5 | none | NEW only |
| mahogany | kapok + ebony | 10 | none | same |
| acacia | teak + balsa | 10 | none | same |
| padauk | acacia vanilla + jungle | 10 | none | NEW only |
| balsa | teak + acacia vanilla | 10 | none | 1.4.7 parents teak + lime |
| cocobolo | acacia + dark oak | 10 | none | NEW only |
| wenge | cocobolo + balsa | 10 | none | 1.4.7 parents acacia + balsa |
| baobab | balsa + wenge | 10 | none | same |
| mahoe | balsa + acacia | 5 | none | NEW only |
| willow | oak + birch | 10 | temperature WARM-HOT, humidity DAMP | 1.4.7 temperature 0.7-1.5, rainfall 0.9-2.0 |
| willow | oak + lime | 10 | temperature WARM-HOT, humidity DAMP | 1.4.7 same as above |
| willow | lime + birch | 10 | temperature WARM-HOT, humidity DAMP | 1.4.7 same as above |
| sipiri | kapok + mahogany | 10 | temperature WARM-HOT, humidity DAMP | 1.4.7 temperature 0.9-1.9, rainfall 0.9-2.0 |
| papaya | jungle + cherry | 5 | none | NEW only |
| date | jungle + papaya | 5 | none | NEW only |
| poplar | birch + willow | 5 | none | NEW only |
| poplar | oak + willow | 5 | none | NEW only |
| poplar | lime + willow | 5 | none | NEW only |

Totals: NEW 35 mutations; OLD 22. Parent species names in 1.4.7 are the same ids except mahogany (spelled "Mahogony" in NEW). Chance and condition are read; NEW gives mutations no chance change for Larch, Teak, Ebony, Balsa, Wenge (see column).

### Tree genetics and generation
- `forustry\arboriculture\genetics\TreeBranchDefinition.java:19-231`: 8 branch enums with templates (QUERCUS, BETULA, TILIA, JUGLANS, CASTANEA, PRUNUS, CITRUS, ...). Not read in detail.
- `forustry\arboriculture\genetics\TreeHelper.java`, `Tree.java`, `TreeGenome.java`, `TreeMutation.java`, `TreeFactory.java`, `TreekeepingMode.java`: genetics core (classes only; method bodies not found in this pass).
- `forustry\arboriculture\worldgen\WorldGenArboriculture.java:20-309`: abstract tree generator base: generate(), canGrow(), getLeaf(), getWood(); generateTreeTrunk with vines and lean; generatePods (minPodHeight 3); generateSupportStems; generateBranches; addWood/addLeaf/addVine. Per-species subclasses WorldGen<Species> (see Tree species).
- `forustry\arboriculture\tiles\TileLeaves.java:52-489`: tree container, pollination (IPollinatable), fruit bearer, butterfly nursery, ripening packets. `TileFruitPod.java:28-173`: fruit pod ripening. Block classes: `BlockFruitPod.java`, `BlockForustryLeaves`, `BlockSapling` (saplingGE). Method bodies of TileLeaves and TileFruitPod not read.
- Fruit providers, `forustry\arboriculture\FruitProviderNone.java:15-112` with FruitProviderPod, FruitProviderRandom, FruitProviderRipening (subclasses; bodies not read).
- `forustry\arboriculture\genetics\alleles\AlleleFruit.java:18-106`: fruit alleles (fruitApple, fruitWalnut, fruitChestnut, fruitCherry, fruitLemon, fruitPlum, fruitDates, fruitPapaya, fruitCocoa).
- `forustry\arboriculture\render\RenderLeavesBlock.java`, `RenderSaplingBlock.java`, `RenderFruitPodBlock.java`: client rendering only.
- `forustry\arboriculture\items\ItemGrafter.java:14-38`: grafter tool. `ItemGermlingGE.java:34-190`: saplings and pollen.
- `forustry\arboriculture\network\packets\PacketRipeningUpdate.java`: ripening packet.
- `forustry\arboriculture\VillageHandlerArboriculture.java:18-31`: village trade handler.

### Plugin: PluginArboriculture (NEW)
`forustry\plugins\PluginArboriculture.java:71-399`: preInit (104-133) registers wood items per type and fireproof, the ARBCHEST machine definition (bounding box 0.0625,0,0.0625 to 0.9375,0.875,0.9375), valid fences, and a tree command. registerRecipes (172-307): see Tree and farm recipes. createAlleles (309-315), registerErsatzGenomes (317-330), registerDungeonLoot (358-372), fuelBurnTimeEvent (375-388, FuelHandler).

### Farming registry (BlockRegistryFarming, BlockFarm, BlockMushroom)
NEW, `forustry\farming\blocks\BlockRegistryFarming.java:7-10`: mushroom (BlockMushroom, ItemBlockTyped, MushroomType RED only, `BlockMushroom.java:109-112`), farm (BlockFarm, ItemBlockFarm, `BlockFarm.java:34-185`). BlockFarmType (`BlockFarmType.java:3-12`): BASIC 0, BAND 1, GEARBOX 2, HATCH 3, VALVE 4, CONTROL 5: six farm block types, six ids (farm_basic, farm_band, farm_gearbox, farm_hatch, farm_valve, farm_control).
Brick texture variants: stored as NBT on the farm block, not as separate ids or block variants. The farm block's surface is EnumFarmBlockTexture (`forustry\farming\render\EnumFarmBlockTexture.java:15-108`): 11 textures (BRICK_STONE default, BRICK_MOSSY, BRICK_CRACKED, BRICK, SANDSTONE_SMOOTH, SANDSTONE_CHISELED, BRICK_NETHER, BRICK_CHISELED, QUARTZ, QUARTZ_CHISELED, QUARTZ_LINES), kept in the NBT of each farm block (TileFarm.farmBlock, default BRICK_STONE). So the JSON has one farm_basic id, not 11. OLD does the same: its recipe loop writes one farm item per TileFarm.EnumFarmBlock value as NBT (the OLD count is not read).

### Farm multiblock (NEW)
`forustry\farming\multiblock\MultiblockLogicFarm.java:7-19`, `forustry\farming\gadgets\TileFarmPlain.java:43-867` (60 methods, the farm housing; doWork 306-421, setExtents 265-298, createTargets 151-263), `TileControl.java:12-84` (control block, IFarmListener), `forustry\farming\tiles\TileFarm.java:31-168` (base: texture, sockets, GUI). `forustry\farming\gui\GuiFarm.java:15-141` with FarmLogicSlot (`GuiFarm.java:90-140`) and `forustry\farming\gui\widgets\FarmLogicSlot.java`. Farm interface: `forustry\api\farming\IFarmHousing`, `IFarmLogic` (getFertilizerConsumption, getWaterConsumption(hydrationModifier), collect, cultivate, harvest, isAcceptedResource, isAcceptedGermling).
Circuits: `forustry\farming\circuits\CircuitFarmLogic.java:8-68` (one circuit per logic, insertion/removal hooks, isManual flag).

### Farm logics (NEW and OLD)
Abstract bases (NEW): FarmLogic, FarmLogicHomogeneous (Ender), FarmLogicWatered, FarmLogicCrops (extends Watered), FarmLogicArboreal (base of Shroom). Bases' numbers: Watered fertilizer 5 and water 20 x hydrationModifier (`FarmLogicWatered.java:33-40`); OLD Watered fertilizer 10 and the same water (`FarmLogicWatered.java:25-32` in the OLD tree). Crops (NEW) sets resource dirt (minecraft:dirt, `field_150346_d`) and ground farmland (minecraft:farmland, any meta; `FarmLogicCrops.java:18-30`).

| logic | plants and harvests | soil | fertilizer | water (x hydration) | version |
|---|---|---|---|---|---|
| Arboreal | saplings (FarmableVanillaSapling, FarmableGE) planted, trees harvested via getHarvestBlocks | not read | 10 | 10 | NEW |
| Shroom | mushrooms (extends Arboreal), collect | not read | 20 | 80 | NEW |
| Cereal | wheat: minecraft:wheat_seeds planted on farmland, minecraft:wheat (meta 7) harvested at y+1 (farmWheat, `FarmLogicCereal.java:11-13`) | dirt resource, farmland ground (Crops) | 5 | 20 | NEW |
| Cocoa | cocoa pods on jungle logs (FarmableCocoa) | not read | 120 | 20 | NEW |
| Crops (base) | seeds passed in ctor; plants on ground, harvests at y+1 | dirt resource, farmland ground | 5 | 20 | NEW |
| Ender | harvests ender-type germlings at y+1 (getCropAt per farmable in `germlings`); maintainGermlings plants on air above accepted soil (`FarmLogicEnder.java:53-98`); collect returns null | end_stone (minecraft:end_stone, both resource and ground) | 20 | 0 | NEW only |
| Gourd | pumpkin and melon stems (FarmableGourd x2) | not read | 10 | 40 | NEW |
| Infernal | nether wart (FarmableGenericCrop, meta 3) | not read | 20 | 0 | NEW |
| Orchard | fruit blocks at meta 7 (FarmableBasicFruit x3) | not read | 10 | 40 | NEW |
| Peat | harvests PEAT soil blocks (CropPeat, scanning the extent: `FarmLogicPeat.java:63-83`); accepts no germlings, no windfall | bog earth (PluginCore soil BOG_EARTH meta 1); accepts bog earth or peat soil (`FarmLogicPeat.java:27-40`) | 2 | 20 (inherited) | NEW |
| Reeds | reeds (sugar cane) planted and harvested | not read | 10 | 20 | NEW only |
| Rubber | rubber tree sap (FarmLogicRubber) | not read | 40 | 5 | NEW |
| Succulent | cactus stacks (FarmableStacked, 3) | not read | 10 | 1 | NEW |
| Watered (base) | soil, water, crops | dirt resource, farmland ground | 5 | 20 | NEW |
| Poale (Reed) | reeds from farmPoales (FarmableStacked, 3); harvested | not read | 10 | 20 | 1.4.7 only |
| Crops (base, 1.4.7) | seeds passed in ctor; maintainCrops plants a seed on the ground below when the ground item matches (`FarmLogicCrops.java:73-85`), harvest at y+1 for each seed (`:98-114`) | ground amq.aD, resource amq.y (unmapped 1.4.7 names); waste amq.y, amq.x | 10 (Watered) | 20 (Watered) | 1.4.7 only |
| Vegetable | potato (potatoes, meta 7) and carrot (carrots, meta 7), from farmVegetables (`FarmLogicVegetable.java:9-11`); extends Crops | Crops ground (unmapped amq.aD) | 10 | 20 | 1.4.7 only |

Ender and Peat in detail: Ender's germling list is farmEnder; no `farmEnder` registration is in the NEW PluginFarming.preInit (`PluginFarming.java:78-116`), so its source is not found in this pass. Peat's icon is the PluginCore peat item; its names are "Managed Peat Bog" and "Manual Peat Bog". Cereal's icon is wheat (minecraft:wheat); its names are "Managed Farm" and "Manual Farm". Ender's icon is ender_eye (minecraft:ender_eye); its name is "Managed Ender Farm".
Homogeneous is named Homogenous in 1.4.7. NEW FarmLogicCrops outline was not read; its fertilizer and water are taken from Watered (NEW Crops overrides only isAcceptedGround in the read lines).

### Farmables and circuit layouts (NEW)
PluginFarming.preInit (`forustry\plugins\PluginFarming.java:78-116`): Farmables.farmables lists (blocks named from the 1.7.10 field csv): farmArboreal (FarmableVanillaSapling, FarmableGE), farmOrchard (FarmableBasicFruit x3 at meta 7: minecraft:wheat, minecraft:potatoes, minecraft:carrots), farmShroom (FarmableVanillaMushroom x2: minecraft:brown_mushroom, minecraft:red_mushroom, meta 0), farmWheat (FarmableGenericCrop: minecraft:wheat_seeds, minecraft:wheat, meta 7), farmGourd (FarmableGourd x2: pumpkin_seeds/pumpkin_stem/pumpkin; melon_seeds/melon_stem/melon_block), farmInfernal (FarmableGenericCrop: minecraft:nether_wart, meta 3), farmPoales (FarmableStacked minecraft:reeds, 3), farmSucculentes (FarmableStacked minecraft:cactus, 3), farmVegetables (FarmableGenericCrop x2: potato and carrot, meta 7). The farmEnder list is not in preInit (see the Ender row). Circuit layouts "farms.managed" and "farms.manual" (CircuitSocketType.FARM). registerRecipes (246-287): see Tree and farm recipes.

### Old planters and harvesters (1.4.7)
OLD, `forustry\cultivation\planters\Planter.java:21-653` (base: soil, ground, waste, germling slots 0/4/8; blueprints site, soil, plantation; requiresSoil, requiresGermling; cropProviders). `forustry\cultivation\harvesters\Harvester.java:18-465` (base: area 21x13x21, offset -10,-2,-10, 8 harvest slots, windfall slots, doWork). Blocks: BlockPlanter, BlockHarvester (`forustry\cultivation\gadgets\`), TilePlanter, TileHarvester, GUIs GuiPlanter and subclasses, GuiArboretum, ContainerArboretum, `forustry\cultivation\PackagesCultivation.java:33-363`.

| class | type | lang name (tile.planter.N / tile.harvester.N) | soil / ground | crop providers | notes |
|---|---|---|---|---|---|
| PlanterSaplings | planter | Arboretum (planter.0) | ForustryBlock.soil meta 0 / same | arborealCrops | blueprints saplingSoil, saplingPlantation 13x1x13 |
| PlanterSeeds | planter | Farm (planter.1) | amq.y (unmapped) / amq.aD (unmapped) | cerealCrops | wheatSoil, wheatPlantation 15x1x15 |
| PlanterRubber | planter | Rubber Farm (planter.2) | ForustryBlock.soil meta 0 | CropProviderRubber if IC2 | rubberSoil, rubberPlantation 13x1x13 |
| PlanterHerbaceous | planter | Pumpkin Farm (planter.3) | amq.y / amq.aD (unmapped) | herbaceousCrops | pumpkinArea 13x7x13 |
| PlanterBog | planter | Peat Bog (planter.4) | ForustryBlock.soil meta 1 | none (requiresGermling false) | bogEarth 15x1x15 |
| PlanterMushroom | planter | Mushroom Farm (planter.5) | amq.bB / amq.bB (unmapped) | fungalCrops | mushroomFarm 17x10x17 |
| PlanterNetherwarts | planter | Infernal Farm (planter.6) | amq.bf / amq.bf (unmapped) | infernalCrops | netherwartSoil 15x1x15 |
| HarvesterSapling | harvester | Logger (harvester.0, by class) | n/a | arborealCrops | default area 21x13x21 |
| HarvesterSeeds | harvester | Combine (harvester.1) | n/a | cerealCrops | not side sensitive |
| HarvesterRubber | harvester | Rubber Tree Harvester (harvester.2) | n/a | CropProviderRubber if IC2, windfall from provider | doWork overridden |
| HarvesterHerbaceous | harvester | Pumpkin Harvester (harvester.3) | n/a | herbaceousCrops | not side sensitive |
| HarvesterPeat | harvester | Turbary (harvester.4) | n/a | CropProviderPeat | area 21x6x21 |
| HarvesterCacti | harvester | Cacti Harvester (harvester.5) | n/a | succulentCrops | area 21x6x21 |
| HarvesterMushroom | harvester | Mushroom Picker (harvester.6) | n/a | fungalCrops | not side sensitive |
| HarvesterReeds | harvester | Sugar Cane Harvester (harvester.7) | n/a | poaleCrops | area 21x6x21 |
| HarvesterNetherwart | harvester | Infernal Harvester (harvester.8) | n/a | infernalCrops | not side sensitive |

Lang names are matched by the class's crop type and the tile.harvester/tile.planter key order; the getName() bodies of the harvesters were not read, so harvester names are the lang text by matching class, not by a read getName(). Soil "amq.y" etc. are 1.4.7 obfuscated Block fields, unmapped in the repo (not found in the 1.7.10 csv).

### Old farm (1.4.7)
OLD PluginForustryFarming (`forustry\plugins\PluginForustryFarming.java:68-354`): preInit 91-131: farm block id 1395 (BlockFarm, pickaxe level 0), mushroom id 1375, the same farmable lists as NEW plus farmVegetables; lowResource triggers (ids 621-627: liquid 50%/25%, soil 128/64/32, fertilizer 50%/25%). Farm logics OLD-only: FarmLogicPoale, FarmLogicVegetable (table). OLD-only planters/harvesters: all listed in the table. OLD farm recipes: Tree and farm recipes.

### Tree and farm recipes
NEW, PluginArboriculture.registerRecipes (`PluginArboriculture.java:172-307`):
- smelting: all logs (meta 32767) to charcoal (meta 1), xp 0.15, 1 output.
- per wood (29x), shapeless: 4 planks from 1 log; 4 fireproof planks from 1 fireproof log.
- per wood, priority: 6 slabs from "###" of planks (3 planks); 6 fireproof slabs from fireproof planks.
- per wood: 3 fences "#X#","#X#" (planks # , stickWood X); 3 fireproof fences.
- per wood: 4 stairs "#  ","## ","###" from planks; 4 fireproof stairs.
- when FACTORY and APICULTURE: fabricator (fluid glass 500), per wood: 1 fireproof log from logs + refractory wax ring; 5 fireproof planks "X#X","#X#","X#X" from planks + refractory wax. (58 recipes)
- when FACTORY: carpenter (100 ticks, water 2000) treealyzer "X#X","X#X","RDR" (pane glass, copper ingot, redstone dust, diamond).
- when FACTORY: squeezer (time 20 cherry: seed oil 5x, mulch 5 arg), (60 walnut: seed oil 18x, arg 5), (70 chestnut: seed oil 22x, arg 2), (10 lemon: juice 2x, arg floor 0.5x mulch), (10 plum: juice floor 0.5x, arg 3x mulch), (10 papaya: juice 3x, arg floor 0.5x mulch), (10 dates: juice floor 0.25x, arg 1x mulch). Multipliers come from game mode settings (squeezer.liquid.seed, squeezer.liquid.apple, squeezer.mulch.apple).
- when FACTORY: fermenter, sapling into biomass, yield setting fermenter.yield.sapling.
- grafter "  B"," # ","#  " (ingotBronze B, stickWood #).
- analyzer (core block) "XTX"," Y ","X X" (sturdyCasing Y, treealyzer T, bronze ingot X).
- ARBCHEST " # ","XYX","XXX" (blockGlass #, treeSapling X, chestWood Y).
Counts: 303 registered calls (236 unconditional, 9 FACTORY, 58 FACTORY and APICULTURE).

OLD, PluginForustryArboriculture.registerRecipes (`PluginForustryArboriculture.java:243-316`): 16 planks, 16 slabs, 16 fences, 16 stairs (shapeless or shaped as NEW), treealyzer, 3 squeezer (cherry, walnut, chestnut), fermenter sapling, grafter. 70 registrations.

NEW, PluginFarming.registerRecipes (`PluginFarming.java:246-287`): for each of the 11 farm textures (55 registrations): basic "I#I","WCW" (texture base #, slabWood W, tin tube C, copper ingot I); gearbox " # ","TTT" (gearTin); hatch " # ","TDT" (gearTin, trapdoor D); valve " # ","XTX" (gearTin, blockGlass); control " # ","XTX" (gold tube, redstone dust). Solder recipes (15): managed layout copper tube to farmArborealManaged, tin to farmPeatManaged, bronze to farmCerealManaged, iron to farmVegetableManaged, blaze to farmInfernalManaged, apatite to farmShroomManaged; manual layout copper to farmOrchardManual, tin to farmPeatManual, bronze to farmCerealManual, iron to farmVegetableManual, gold to farmSucculentManual, diamond to farmPoalesManual, obsidian to farmGourdManual, apatite to farmShroomManual, lapis to farmCocoaManual. 70 registrations in total.

OLD, PluginForustryFarming.registerRecipes (`PluginForustryFarming.java:299-353`):
- basic: for each TileFarm.EnumFarmBlock value, shaped "I#I","WCW" (# block's crafting ingredient, W "slabWood", C ForustryItem tubes meta 1, I "ingotCopper"), output farm meta 0 with that texture's NBT (count = number of EnumFarmBlock values, not read).
- gearbox " # ","TTT" (# basic, T "gearTin") = farm meta 2, keeps NBT.
- hatch " # ","TDT" (T "gearTin", D amq.bn unmapped) = farm meta 3, keeps NBT.
- valve " # ","XTX" (T "gearTin", X amq.P unmapped) = farm meta 4, keeps NBT.
- control " # ","XTX" (T tubes meta 4, X up.aC unmapped) = farm meta 5, keeps NBT.
- uncrafting: registerUncraftingRecipes only when crafting farms is off and uncrafting is on.
- solder, managed layout: tubes meta 0 farmArborealManaged, 1 farmPeatManaged, 2 farmCerealManaged, 3 farmVegetableManaged, 7 farmInfernalManaged, 10 farmShroomManaged.
- solder, manual layout: tubes meta 0 farmOrchardManual, 1 farmPeatManual, 2 farmCerealManual, 3 farmVegetableManual, 4 farmSucculentManual, 5 farmPoalesManual, 6 farmGourdManual, 10 farmShroomManual, 11 farmCocoaManual; meta 8 farmRubberManual only if PluginIC2.resin and rubberwood are non-null.
OLD farm recipe ingredients amq.bn, amq.P, up.aC are 1.4.7 obfuscated and unmapped.

### Tree and farm hazards and hooks
- World tree generation and leaves ticking: WorldGenArboriculture places trees in the world and TileLeaves/TileFruitPod tick (pollination, ripening). Needs a world-generation hook and a block tick hook (leaves, fruit pods, saplings growing into trees).
- Genetic growth: sapling growth decides a species from the genome; mutations with temperature and humidity restrictions (Willow, Sipiri) need biome temperature and humidity queries (EnumTemperature WARM/HOT, EnumHumidity DAMP; 1.4.7 used numeric ranges).
- Fireproof planks and logs: the fireproof flag is stored per block (state), not by item name.
- Farm multiblock: rectangular controller validation of the farm, farmland platform (smooth sandstone, brick, stone brick), water from valve blocks, fertilizer item consumption; needs multiblock and fluid hooks.
- Farm circuits: chipset (circuit) insertion into sockets, layouts per farm type, solder recipes; needs the socket/circuit hook from rekkit_core if present.
- Planter and harvester (OLD): scan and place/break in a 21x13x21 (or 21x6x21) area, owned by a GameProfile, with windfall and dump to pipes or inventories; needs block break/place with owner and item dump hooks.
- Dungeon loot (PluginArboriculture.registerDungeonLoot), village trades (VillageHandlerArboriculture), fuel burn time (fuelBurnTimeEvent, FuelHandler): loot, villager trade and fuel hooks.
- Ore dictionary registration (logWood, plankWood, slabWood, fenceWood, stairWood, treeSapling, treeLeaves) and sapling/leaves items: ore-dict hook.
- Commands: PluginArboriculture.preInit adds a tree command (CommandTree, OLD too): command hook.
- Packets: PacketRipeningUpdate (ripening sync): packet hook.
- Keys, config: not read (Config.java out of scope).
- Not found: no key bindings in these modules; the NEW farming module has no commands.

### Blocks and items outlined (feature files)
- Wood-typed, per wood (29): log, planks, slab, stairs, fence and each fireproof version (290 entries). Double slabs (slabsDouble, slabsDoubleFireproof) are the same wood meta, not listed.
- Arboriculture: sapling_ge, leaves, fruit_pod, arboriculture_chest.
- Farming: mushroom, farm_basic, farm_band, farm_gearbox, farm_hatch, farm_valve, farm_control (one id per farm type; brick texture variants are NBT).
- Items: sapling, pollen_fertile, treealyzer, grafter, grafter_proven, fruit_cherry/walnut/chestnut/lemon/plum/dates/papaya (ItemFruit meta 0-6, core class).
- 1.4.7 only: 7 planters, 9 harvesters.
- Features: tree species and mutations, leaves, fruit pods, farm logics, farm block, multiblock, GUI, circuit layouts, farmables; 1.4.7 species Palm and Boojum.

### Open items (not settled here)
- 1.4.7 obfuscated names (amq.y, amq.aD, amq.bB, amq.bf, amq.bn, amq.P, amq.x, up.j, up.aC, up.aW) have no mapping in the repo's csv files: Planter soils, Crops ground and resource, and farm recipe ingredients stay unmapped.
- NEW Ender germling list (farmEnder) is not registered in PluginFarming.preInit; source not found.
- NEW FarmLogicCrops and the NEW logic bases other than Watered were not outlined; their fertilizer and water are as stated above.

### old_farms

# Forustry 1.4.7 slice: old_farms (with old_crops)

Version 1.4.7 only (assets/decompiled/forustry). Obfuscated names are not translated here: `amq` = Block, `up` = Item, `ur` = ItemStack, `yc` = World, `la` = IInventory, `qx` = EntityPlayer. Where a meaning is worked out from use, it says so. Block and item ids come from the 26.4.1 port's `minecraft:` names only where the meaning is certain; otherwise "not pinned".

Covers: the planter machines (planters/, gadgets/BlockPlanter, TilePlanter), the harvester machines (harvesters/, gadgets/BlockHarvester, TileHarvester), the crop providers and crop entities (providers/), the planter and harvester GUIs and containers (gui/), PackagesCultivation (energy and recipes of the planter and harvester packages), and the Apiarist's propolis pipe (pipes/). Not covered (other slices own them or no map id exists): farming/ (farm multiblock, farm_logic_*), MillGrower/MillForester/MillTreetap as machines (no map id, see H11), the sapling blocks (BlockSaplings, BlockGermling, BlockFirSapling), WorldGenFirTrees, WorldGenRubberTrees, Overgrowth*, PackagesCultivation's forester and treetap packages, CropProviderRubber (IC2 plugin, not in this slice), CropProviders (the lists per machine, not in this slice).

## Shared facts

- Server only: every planter and harvester `doWork` returns false when `Proxies.common.isSimulating` is false.
- Each machine is a `TileMachine` (TilePlanter, TileHarvester) with a `MachinePackage` from `GadgetManager.getPlanterPackage(meta)` / `getHarvesterPackage(meta)`. Registration (PluginForustryCultivation.java:69-79): planter meta 0 Arboretum, 1 Farm, 2 Rubber plantation, 3 Pumpkin farm; harvester meta 0 Logger, 1 Combine, 2 Rubber harvester, 3 Pumpkin harvester. The rest of the meta list is in PluginForustryCultivation.java after line 79 (not read).
- Rubber planter and rubber harvester: `doWork` returns false unless IC2 is loaded (PluginIC2). Without IC2 they do nothing.
- Throttles come from Config (`planterThrottle`, `harvesterThrottle`, `planterSideSensitive`, `harvesterSideSensitive`, `applePickup`, `craftingFarmsEnabled`); the values are not in this slice.
- Items placed by the player are handled by the machine's `addItem`/`extractItem`/`getStartInventorySide` (see H1, H2).
- Sides: Forge direction 0 = DOWN, 1 = UP, 2 = NORTH, 3 = SOUTH, 4 = WEST, 5 = EAST.

### Old farms: planter rule

Shared by all seven planters (`old_farms-planter-base`, mods/forustry/src/farm/planter.rs). Planter.java:21-653, base class `Planter extends Machine`.

Inventory: 12 slots (`new TileInventoryAdapter(tile, 12, "Items")`):
- slots 0-3: soil (`SLOT_SOIL_1 = 0`, 4 slots). `addItem` puts a stack into 0-3 when `stack.a(validSoil)`.
- slots 4-7: germlings (`SLOT_GERMLING_1 = 4`, 4 slots). `addItem` puts a stack into 4-7 when `hasGermlingBySeed(stack)`.
- slots 8-11: disposal (`SLOT_WASTE_1 = 8`, 4 slots): waste and products. Only `extractItem` takes from these (one `validDisposal` item per call, and only when the slot holds one).
- Stack size 64 per slot in the fuel/resource sums (`hasFuelMin`/`hasResourcesMin` use `max += 64`).

Sides (`getStartInventorySide(side)`, `getSizeInventorySide` returns 4 for every side): DOWN starts at slot 0 (soil), UP starts at slot 4 (germlings), the four horizontal sides start at slot 8 (disposal). Each side exposes 4 slots.

Energy: the planter's `MachinePackage.energyConfig = energyConfigDefaultPlanter`: latency 500, min energy received 10, max energy received 30 (each times the game-mode energy demand modifier), min activation 30, buffer (maxEnergy) 500. Unit as written in Java: MJ. At 1 MJ = 10 RF: intake 100-300 RF per receive, activation at 300 RF, buffer 5000 RF. Latency is written as 500 without a unit in this file. The planter's `doWork` spends no energy itself; the energy gate sits in TileMachine and Machine.java (not in this slice). Its "fuel" is the soil stock (`hasFuelMin` counts slots 0-3) and its "resources" are the germling stock (`hasResourcesMin` counts slots 4-7). Machine's base returns false for both.

Work cycle, one `doWork` call (order is the Java order):
1. If not simulating, return false.
2. Create the construction templates once: arboretum site (from `site`, `siteOffset`), soil and water (from `soil`, `soilOffset`, the same template for both), plantation (from `plantation`, `plantationOffset`). Each is a `StructureConstruction` walked cell by cell.
3. If not `isCleared`: `clearArea()` walks the site template; each non-air block that is not in `GlobalManager.holyBlockIds` is set to air and its drops are spawned as items. It sets `isCleared` when the walk finishes. Return true (the cycle ends here).
4. `maintainWater()`: finds the first water-template cell (the water marker id `amq.E`) whose four horizontal neighbours are all ground or waste blocks. Sets it to water (`waterBlock`). One block per cycle.
5. `if (!maintainSoil() && maintainVegetation())`: `maintainSoil()` first. It walks the soil template (at most `planterThrottle` cells per cycle) for a cell whose template id is the ground id `validGround`, whose current block is not ground, and whose block above is air or `amq.aV`. If the current block is `validWaste` (or gravel when the waste is dirt), `collectSand` clears it and adds `validDisposal` to a disposal slot. Then `fillBlock` places `validGround` at that cell and takes one `validSoil` from the soil slots (`decrSoilStack`). If `fillBlock` succeeds, the cycle ends. If no soil was filled, `maintainVegetation()` walks the plantation template (throttled) for a cell marked with the vanilla sapling id `amq.B`; `plantSapling` then tries every germling slot in order with `provider.doPlant`, and takes one germling on success. One planting per cycle.
6. `dumpStash()`: if BuildCraft pipes touch the planter (`BlockUtil.getPipeDirections`), disposal slots 8-11 go to the pipes through `dumpToPipe`: items go to the horizontal pipe sides only when `planterSideSensitive` is on, otherwise to every pipe side. If no pipe touches, they go to adjacent inventories (`dumpToInventory`), which skips another TilePlanter and stacks into free or matching slots up to the target's max.

Full output: when every disposal slot holds a stack and no stack can be dumped, nothing else happens; `updateServerSide` (every 200 ticks: `getTotalWorldTime % 200 == 0`, it checks `G() % 20 * 10`) sets the error state to NORESOURCE when soil (or germlings, if `requiresGermling`) is empty, to NODISPOSAL when `getFreeDisposalSlot() < 0` (no free disposal slot), and OK otherwise. The planter stops when a full disposal row blocks `collectSand` (`slot < 0` skips the add).

Stops: no soil for the next cell (`fillBlock` returns false, no decrement), no free disposal slot (`collectSand` skips the item and the cell is still cleared), no germling for `maintainVegetation`, the whole template finished (`isUnbroken` set).

Saved (`writeToNBT`): `IsCleared`, `IsBuilt` (= isUnbroken), the inventory (12 slots), and the three construction templates (`TemplateArboretum`, `TemplateSoil`, `TemplatePlantation`), each one compound. `readFromNBT` restores them; the soil and water templates are both rebuilt from `TemplateSoil`.

Triggers (`getCustomTriggers`): `lowSoil25`, `lowSoil10`, `lowGermlings25`, `lowGermlings10`. PlanterBog overrides to `lowSoil25`, `lowSoil10` only.

GUI: each planter's `openGui` opens one of the GuiIds (ArboretumGUI, FarmGUI, PlantationGUI, PumpkinFarmGUI, PeatBogGUI, MushroomFarmGUI, NetherFarmGUI). The GuiHandler (GuiHandlerCultivation.java:21-76) maps them to the GUIs below. Player inventory: 3 rows at (8 + col*18, 84 + row*18), hotbar at (8 + col*18, 142). GUI title centred at y 6, "Inventory" at (8, ySize - 94). Size not read; use 176x166 as the port default.

### Old farms: crop providers

One table for `ICropProvider` (providers/CropProvider*.java, 10 classes) and `ICropEntity` (providers/Crop*.java, 10 entity classes). A provider knows the germling (`isGermling`), the crop (`isCrop`), windfall (`getWindfall`), planting (`doPlant`) and yields an entity (`getCrop`). An entity knows `isHarvestable`, `getNextPosition` (the next block up or down in a column) and `doHarvest` (drops and clears the block). Feature id: `crop_providers` (mods/forustry/src/farm/logic_crops.rs).

| Crop (class) | Germling planted (1.4.7 id) | Soil under it | Ripe (isHarvestable) | 26.4.1 block and state | Drops (doHarvest) |
|---|---|---|---|---|---|
| Wheat (CropSeeds / CropProviderSeeds) | wheat seeds (`up.S`) | farmland (`amq.aD`) | meta >= 7 | minecraft:wheat, age=7 | vanilla getBlockDropped (wheat, seeds); block set to air |
| Carrot (CropCarrot / CropProviderCarrots) | carrot (`up.bK`) | farmland (`amq.aD`) | meta >= 7 | minecraft:carrots, age=7 | vanilla getBlockDropped; block set to air |
| Potato (CropPotatoe / CropProviderPotatoes) | potato (`up.bL`) | farmland (`amq.aD`) | meta >= 7 | minecraft:potatoes, age=7 | vanilla getBlockDropped; block set to air |
| Nether wart (CropNetherwart / CropProviderNetherwart) | nether wart (`up.br`) | soul sand (`amq.bf`) | meta >= 3 | minecraft:nether_wart, age=3 | vanilla getBlockDropped; block set to air |
| Pumpkin or melon (CropHerbaceous / CropProviderHerbaceous) | pumpkin or melon seeds (`up.bh`, `up.bg`); the seed-to-stem pairing is not pinned: seed `bg` plants stem `amq.bv`, other seeds plant `amq.bw` | farmland (`amq.aD`) | any fruit block (`amq.bd` pumpkin or `amq.bu` melon) | minecraft:pumpkin or minecraft:melon block, no state | the pumpkin or melon block's vanilla drop; block set to air |
| Brown and red mushroom (CropMushroom / CropProviderMushroom) | brown mushroom (`amq.ai`, plants `ForustryBlock.mushroom` meta 0); red mushroom (`amq.aj`, plants meta 1) | mycelium (`amq.bB`) | a cap block (`amq.bq` brown or `amq.br` red); the column is walked up and down via `getNextPosition` | forustry:mushroom planted; ripe = minecraft:brown_mushroom_block or red_mushroom_block | vanilla getBlockDropped of the cap; block set to air |
| Tree from sapling (CropSapling / CropProviderSapling) | vanilla sapling (`amq.B`, meta = species); planted as `ForustryBlock.sapling` with the germling's damage value | `ForustryBlock.soil` meta & 3 == 0 (humus) | a leaves block (`amq.M`); climbs the column up, then down, via `getNextPosition` | forustry sapling planted; harvested block = the species' leaves (minecraft:<wood>_leaves) | vanilla getBlockDropped of the leaves; block set to air; windfall = vanilla saplings metas 0-3, apple and `ForustryAPI.loggerWindfall` (apple only when `applePickup`) |
| Cactus (CropCacti / CropProviderCacti) | none (`doPlant` returns false) | not planted | this cactus block and the two below are cactus (a 3-tall stalk; the top is cut) | minecraft:cactus, no state | vanilla getBlockDropped (cactus); block set to air |
| Sugar cane (CropReeds / CropProviderReeds) | none (`doPlant` returns false) | not planted | this reed block and the two below are reeds | minecraft:sugar_cane, no state | vanilla getBlockDropped (sugar cane); block set to air |
| Peat (CropPeat / CropProviderPeat) | none (`doPlant` returns false) | not planted | `ForustryBlock.soil` meta == 13 (the low two bits are 1, bog earth family) | forustry soil meta 13 (see note) | `ForustryItem.peat`; block becomes dirt (`amq.y`) |

Notes:
- The soil meta for peat: map_core names soil meta 0 Humus, 1 Bog Earth, 2 Peat. The crop reads meta 13. The two are not reconciled here (follow-up).
- Which provider list each machine uses comes from `CropProviders.arborealCrops`, `cerealCrops`, `herbaceousCrops`, `fungalCrops`, `infernalCrops`, `succulentCrops`, `poaleCrops`, which are not in this slice; the planters and harvesters below name the class they use explicitly where the Java does.
- Provider `isCrop` for cactus, sugar cane and peat checks the block at the position; `getCrop` builds an entity from the block and its meta at that moment.
- Seeds, carrot, potato, nether wart and pumpkin `doPlant` need the block at the position to be air and the block below to be their ground (farmland or soul sand). Mushroom needs mycelium. Sapling needs humus at meta & 3 == 0.

### Old farms: planters arboretum, mushroom, pumpkin

Group A (ticket `old_farms-planters-a`). Each planter follows H1 (planter rule). The configuration is set in each constructor; the plantation template is the planting cell set.

- **planter_saplings: Arboretum** (PlanterSaplings.java:14-86). Providers: `CropProviders.arborealCrops`. Soil and ground: `ForustryBlock.soil` meta 0 (humus), waste and disposal `amq.H`. Site `defaultArboretum` at offset (-7, 0, -7). Soil template `saplingSoil` 13x1x13 at (-6, 0, -6): a 9x9 interior of ground cells (the 0 cells) inside a ring of the ground block. Plantation `saplingPlantation` 13x1x13 at (-6, 1, -6): the sapling markers (`amq.B`) sit on the checkered border of the 13x13 (44 cells), with the interior empty. GUI ArboretumGUI, container ContainerArboretum, GuiArboretum. Recipe (craftingFarmsEnabled): `#X#` / `XYX` / `#Z#`, `#` = `amq.P` (not pinned), X = tubes meta 4, Y = sturdy casing, Z = circuit board meta 0. Energy: planter default. Java name "Arboretum" (localize tile.planter.0).
- **planter_mushroom: Mushroom Farm** (PlanterMushroom.java:13-116). Providers: `fungalCrops`. Soil and ground: `amq.bB` (mycelium), waste and disposal `amq.y` (dirt). Site `mushroomFarm` 17x10x17 at (-8, 0, -8); soil `mushroomSoil` 13x1x13 at (-6, 0, -6); plantation `mushroomPlantation` 13x1x13 at (-6, 1, -6). The site's height (10) is the only volume above the planter. GUI MushroomFarmGUI, container ContainerArboretum (the same slots as the Arboretum), GuiArboretum with `mushroomfarm.png`; Java name tile.planter.5. Recipe: `X#Z` / `#Y#` / `Z#X`, X = brown mushroom (`amq.ai`), Z = red mushroom (`amq.aj`), Y = planter meta 0, `#` = `amq.P`.
- **planter_herbaceous: Pumpkin Farm** (PlanterHerbaceous.java:13-126). Providers: `herbaceousCrops`. Soil `amq.y` (dirt), ground `amq.aD` (farmland), waste `amq.y`, disposal `amq.H`. Site `pumpkinArea` 13x7x13 at (-6, -1, -6): the planter lays into a 7-high volume. Soil `pumpkinSoil` 13x1x13 at (-6, -1, -6); plantation `pumpkinFarm` 13x1x13 at (-6, 0, -6). GUI PumpkinFarmGUI, container ContainerPumpkinFarm (same slots as Arboretum: soil 0-3 accepted, germlings 4-7 accepted, disposal 8-11 closed, so players cannot take them, but pipes and inventories can). Recipe: `Z#X` / `#Y#` / `X#Z`, X = pumpkin block (`amq.bd`), Z = melon block (`amq.bu`), Y = planter meta 0, `#` = `amq.P`. Java name "Pumpkin Farm".

Shared GUI layout for group A: soil slots 0-3 at (19,35), (19,53), (37,35), (37,53); germling slots 4-7 at (71,35), (71,53), (89,35), (89,53); disposal slots 8-11 at (123,35), (123,53), (141,35), (141,53) (closed).

### Old farms: planters farm, infernal, peat bog

Group B (ticket `old_farms-planters-b`).

- **planter_seeds: Farm** (PlanterSeeds.java:13-91). Providers: `cerealCrops`. Soil `amq.y` (dirt), ground `amq.aD` (farmland), waste `amq.y`, disposal `amq.H`. Site `defaultFarm` at (-7, 0, -7); soil `wheatSoil` 15x1x15 at (-7, 0, -7): a 9x9 farmland interior with water channels (`amq.E`) on the marked rows; plantation `wheatPlantation` 15x1x15 at (-7, 1, -7): wheat markers (`amq.B`) on the 9x9 interior. GUI FarmGUI, container ContainerFarm (slots 0-7 only; disposal 8-11 has no slot in this GUI, so the output goes only to pipes or inventories). GuiFarm (farm.png). Recipe: `#X#` / `XYX` / `#Z#`, X = tubes meta 2, Y = sturdy casing, Z = circuit board meta 0, `#` = `amq.P`. Java name "Farm".
- **planter_netherwarts: Infernal Farm** (PlanterNetherwarts.java:13-89). Providers: `infernalCrops`. Soil and ground `amq.bf` (soul sand), waste and disposal `amq.y`/`amq.H` (waste dirt, disposal `amq.H`). Site `defaultFarm`-sized 15x1x15 soil `netherwartSoil` at (-7, 0, -7); plantation `netherwartPlantation` 15x1x15 at (-7, 1, -7). GUI NetherFarmGUI, container ContainerPlanterSoilGermling (soil 0-3 and germlings 4-7 are shown; disposal 8-11 has no slot), GuiNetherFarm (texture not read). Recipe: `X#X` / `#Y#` / `X#X`, X = nether wart (`up.br`), Y = planter meta 0. Java name "Netherwart Farm" (map name "Infernal Farm").
- **planter_bog: Peat Bog** (PlanterBog.java:15-80). No providers in its constructor (`super(tile)`, so the list is empty and no germling is planted; `requiresGermling` false). Soil `ForustryBlock.soil` meta 1 (bog earth), ground the same, waste and disposal `amq.y` (dirt). Site `defaultFarm` at (-7, 0, -7); soil `bogEarth` 15x1x15 at (-7, 0, -7). Triggers lowSoil25 and lowSoil10 only. GUI PeatBogGUI, container ContainerPlanterSoilWaste (soil 0-3 normal; disposal 8-11 as SlotClosed: the GUI shows them at (107,35), (107,53), (125,35), (125,53), players cannot place into them, and they are readable but the SlotClosed `isItemValid` returns false). GuiPeatBog (peatbog.png). Recipe: `#X#` / `XYX` / `#Z#`, X = tubes meta 0, Y = sturdy casing, Z = circuit board meta 0. Java name "Peat Bog" (tile.planter.4).

Shared GUI layout for group B: soil slots 0-3 at (34,35), (34,53), (52,35), (52,53); germling slots 4-7 at (107,35), (107,53), (125,35), (125,53).

### Old farms: planter rubber

Group C (ticket `old_farms-planters-c`).

- **planter_rubber: Rubber Farm** (PlanterRubber.java:15-96). Providers: `CropProviderRubber` added only when IC2 is available (not in this slice). Soil and ground `ForustryBlock.soil` meta 0 (humus), waste and disposal `amq.H`. Site `defaultArboretum` at (-7, 0, -7); soil `rubberSoil` 13x1x13 at (-6, 0, -6); plantation `rubberPlantation` 13x1x13 at (-6, 1, -6) (the same checkered border as the Arboretum). `doWork` returns false unless IC2 is available. GUI PlantationGUI, container ContainerPlantation: all 12 planter slots are normal slots (disposal 8-11 at (123,35), (123,53), (141,35), (141,53) can be taken by the player), GuiPlantation (plantation.png). No recipe (the Java passes null). Java name "Rubber Farm" (tile.planter.2).

### Old farms: harvester rule

Shared by all nine harvesters (`old_farms-harvester-base`, mods/forustry/src/farm/harvester.rs). Harvester.java:18-465, `Harvester extends Machine`.

Storage: `harvestStacks` of length 8. Slots 0-3 are products (`productSlot1 = 0`), slots 4-7 are windfall (`windfallSlot1 = 4`). Products go to a free or matching product slot (`getFreeProductSlot`, stack limit = item max); windfall goes to a free or matching windfall slot (`getFreeWindfallSlot`, limit = `c()`).

Scan area: `area = 21 x 13 x 21` by default (21 x 6 x 21 for Cacti, Reeds and Turbary), `posOffset = (-10, -2, -10)`. The box is the machine position plus the offset, so it reaches 10 blocks out on X and Z, 2 below and 10 above (y -2 .. y +10 for the default area; the Turbary and the 6-high harvesters reach y -2 .. y +3).

Work cycle, one `doWork` call:
1. If not simulating, return false.
2. If `posNext` is set (a tree continuing up or down), take that one position: get its provider and entity; if the entity is harvestable, `hewTree(entity)`. Return true.
3. Otherwise walk up to `Config.harvesterThrottle` cells: `advanceAxe()` moves z, then x, then y, and sets `isFinished` at the end of the area. At each cell, get the provider for the block at `posCurrent + tile + posOffset`; if the entity is harvestable, `hewTree` on it and stop the walk for this cycle.
4. `collectWindfall()`: finds item entities in the box whose stack matches a windfall id (`hasWindfallById`) and stores them in a windfall slot, then removes the entity (only when the store succeeded).
5. `dumpStash()`: if pipes touch the harvester, `dumpToPipe`; otherwise `dumpToInventory` into adjacent inventories (`Utils.getChest`, `StackUtils.stowInInventory`), skipping TilePlanter.
6. If `isFinished`, `resetAxe()` (position back to 0, `isFinished` false).

`hewTree(entity)`: `doHarvest()` returns the drops, `storeProduct` puts them into product slots (a full product row returns early and loses the rest of the drops), then `getNextPosition()` sets `posNext` for a tree column. Harvesting clears the block.

Sides (`isSideSensitive`, default true; false for Seeds, Herbaceous, Mushroom, Netherwart, Cacti, Reeds, Turbary; and `harvesterSideSensitive` from Config):
- `extractItem`: a product comes out of the horizontal sides (N, S, E, W) when sensitive, and from any side otherwise. A windfall comes out of UP and DOWN when sensitive, from any side otherwise. One item per call; `doRemove` decrements the slot.
- `dumpToPipe`: windfall goes to the horizontal pipe sides when sensitive; products go to UP and DOWN pipes when sensitive; any pipe otherwise.
- `addItem` returns 0: a harvester accepts nothing.
- `getStartInventorySide`/`getSizeInventorySide` are not read for the harvester (the Planter's are in H1).
- `isWorking` returns true always.
- Energy: default harvester config, latency 500, min 20, max 40, min activation 40, buffer 500 (MJ units as written; RF = x10: receive 200-400 RF, activate at 400 RF, buffer 5000 RF). No per-action cost in these files: `doWork` spends none; the gate is in TileMachine and Machine.java (not in this slice).

GUI: none. `openGui` is empty for the harvester (Harvester.java:101-102), and GuiHandlerCultivation has no harvester id. The player cannot open a harvester.

Saved (`writeToNBT`): every non-null product or windfall stack as a compound with `Slot` (byte), plus `IsFinished`. `readFromNBT` restores them.

Tile: TileHarvester gives the package per meta (`GadgetManager.getHarvesterPackage`). BlockHarvester places the block facing the player's yaw (NORTH, EAST, SOUTH, WEST by `(yaw * 4 / 360 + 0.5) & 3`), not a cube, with textures from the package's `textures` (bottom, top, left, right, front, back).

Recipes are in H1's shape with the harvester block (`ForustryBlock.harvester` meta 0) as Y.

### Old farms: harvesters logger, combine, infernal

Group D (ticket `old_farms-harvesters-d`).

- **harvester_sapling: Logger** (HarvesterSapling.java:8-24). Providers: `arborealCrops`. Sideways sensitive (default). Area default 21x13x21. Texture array 48-53. Recipe: `#X#` / `XYX` / `#Z#`, X = tubes meta 5, Y = sturdy casing, Z = circuit board meta 0, `#` = `amq.P`. Java name "Logger". Energy: harvester default.
- **harvester_seeds: Combine** (HarvesterSeeds.java:8-25). Providers: `cerealCrops`. Side sensitive false. Area default 21x13x21. Texture 32-37. Recipe: `#X#` / `XYX` / `#Z#`, X = tubes meta 3, Y = sturdy casing, Z = circuit board meta 0. Java name "Combine".
- **harvester_netherwart: Infernal Combine** (HarvesterNetherwart.java:8-25). Providers: `infernalCrops`. Side sensitive false. Area default. Texture 160-165. Recipe: `X#X` / `#Y#` / `X#X`, X = nether wart (`up.br`), Y = harvester meta 0. Java name "Infernal Combine" (map name "Infernal Harvester").

### Old farms: harvesters rubber, pumpkin, mushroom

Group E (ticket `old_farms-harvesters-e`).

- **harvester_rubber: Rubber Tree Harvester** (HarvesterRubber.java:10-43). Provider: `CropProviderRubber` only when IC2 is available (not in this slice). `doWork` returns false without IC2. Side sensitive (default). Area default. Texture 64-69. No recipe (null). Java name "Rubber Tree Harvester".
- **harvester_herbaceous: Pumpkin Harvester** (HarvesterHerbaceous.java:8-25). Providers: `herbaceousCrops`. Side sensitive false. Area default. Texture 80-85. Recipe: `Z#X` / `#Y#` / `X#Z`, X = pumpkin (`amq.bd`), Z = melon (`amq.bu`), Y = harvester meta 0. Java name "Pumpkin Harvester".
- **harvester_mushroom: Mushroom Picker** (HarvesterMushroom.java:8-25). Providers: `fungalCrops`. Side sensitive false. Area default. Texture 128-133. Recipe: `X#Z` / `#Y#` / `Z#X`, X = brown mushroom (`amq.ai`), Z = red mushroom (`amq.aj`), Y = harvester meta 0. Java name "Mushroom Picker".

### Old farms: harvesters turbary, cacti, sugar cane

Group F (ticket `old_farms-harvesters-f`).

- **harvester_peat: Turbary** (HarvesterPeat.java:9-29). Provider `CropProviderPeat` explicitly. Area 21x6x21. Side sensitive false. Texture 16-21. Recipe: `#X#` / `XYX` / `#Z#`, X = tubes meta 1, Y = sturdy casing, Z = circuit board meta 0. Java name "Turbary". It cuts peat (soil meta 13) and gives peat items; the cut block becomes dirt.
- **harvester_cacti: Cacti Harvester** (HarvesterCacti.java:9-27). Providers: `succulentCrops`. Area 21x6x21. Side sensitive false. Texture 112-117. Recipe: `X#X` / `#Y#` / `X#X`, X = cactus (`amq.aY`), Y = harvester meta 0. Java name "Cacti Harvester".
- **harvester_reeds: Sugar Cane Harvester** (HarvesterReeds.java:9-27). Providers: `poaleCrops`. Area 21x6x21. Side sensitive false. Texture 144-149. Recipe: `X#X` / `#Y#` / `X#X`, X = `up.aJ` (sugar cane item, not pinned), Y = harvester meta 0. Java name "Sugar Cane Harvester".

### Old farms: apiarist's propolis pipe

Feature `propolis_pipe` ("Apiarist's Pipe", map_goods). Pipe item class PipeItemsPropolis.java:16-80 (`extends Pipe`, BuildCraft), logic PipeLogicPropolis.java:20-226 (`extends PipeLogic`), screen GuiPropolisPipe.java:25-209 and ContainerPropolisPipe.java:8-32, the GUI id `PropolisPipeGUI`, the GuiHandlerPipes.java:11-47, EnumFilterType.java:5-30. BuildCraft (pipe base, pipe transport) is Rekkit's buildrust, reached through `rekkit_hooks::conduit`; the pipe's own rules live in bees/propolis_pipe.rs.

Data: 6 side filters (`typeFilter`, one per Forge direction, default CLOSED) and 6 x 3 x 2 species filters (`genomeFilter[side][pattern][allele]`; allele 0 = primary species, 1 = secondary species; a null entry matches anything). NBT keys: `TypeFilter<i>` (byte, EnumFilterType ordinal) and `GenomeFilterS<i>-<j>-<k>` (species UID string, present only when set).

EnumFilterType (order matters, it is saved by ordinal): CLOSED, ANYTHING, ITEM, BEE, DRONE, PRINCESS, QUEEN, PURE_BREED, NOCTURNAL, PURE_NOCTURNAL, FLYER, PURE_FLYER, CAVE, PURE_CAVE. `getType(stack)`: drone item -> DRONE, princess -> PRINCESS, queen -> QUEEN, anything else -> ITEM.

Routing (`filterPossibleMovements`, PipeItemsPropolis.java:32-71), in this order:
1. Type from the stack. If it is not ITEM, the bee comes from `BeeManager.beeInterface.getBee`.
2. For each open side (not CLOSED; this is `isClosed`):
   - ANYTHING side (`isIndiscriminate`) goes to the default list.
   - ITEM stack: the side goes to the filtered list.
   - bee stack: the side's genome rows are read (`getGenomeFilters`: rows with a non-null entry). No rows: the side goes to the typed list. Rows present: the side goes to the filtered list when a row matches (`matchAllele(pattern[0], bee.getIdent())` and `matchAllele(pattern[1], secondary UID)`; a null allele matches any).
3. Result: the filtered list if not empty, else the typed list if not empty, else the default list.

Caveat: `matchType` (PipeLogicPropolis.java:91-128: BEE, PURE_BREED, NOCTURNAL, FLYER, CAVE and their PURE forms) is not called from this file. The type filter therefore reduces to CLOSED, ANYTHING, and "any bee passes a side with no species rows". The caller of `matchType` is outside this slice; treat the other filter types as unverified (follow-up).

`blockActivated` (PipeLogicPropolis.java:70-81): when the player holds a BuildCraft pipe block, the click does not open the GUI; otherwise it opens PropolisPipeGUI. Server: `isSimulating` check first.

Screen (GuiPropolisPipe, texture `analyzer.png`, xSize 175, ySize 225): title "Apiarist's Pipe" at (56, 6). Six TypeFilterSlots at (8, 18 + side*18), one per side (side order is Forge order). Thirty-six SpeciesFilterSlots at x = 44 + pattern*45 + allele*18, y = 18 + side*18 (pattern 0-2, allele 0-1). Player inventory: 3 rows at (8 + col*18, 140 + row*18), hotbar at (8 + col*18, 198). The container's own slot list is empty (`GenericInventoryAdapter(0, "Empty")`).

The screen opens a client request (`requestFilterSet`) and sends each change to the server (`sendTypeFilterChange`, `sendGenomeFilterChange`); the server applies them to its copy.

Saved: all 6 type filters and the 36 species filter entries (see NBT keys above).

Propolis pipe items (`propolis`, `sticky_propolis`, `pulsating_propolis`, `silky_propolis`) are not in this slice; the pipe only reads bees, drones, princesses and queens.

### Old farms: forester and treetap (no map id)

MillForester (gadgets/MillForester.java:16-72), MillTreetap (gadgets/MillTreetap.java:11-121), MillGrower (gadgets/MillGrower.java:13-224) are in this slice's Java but have no id in the map (map_core, map_trees, map_goods contain no forester, treetap or grower machine). Outline facts only: MillGrower default area 21x3x21 with offset (-10, -1, -10); energy default grower (latency 1000, min 10, max 200, min activation 200, buffer 500). MillTreetap area 21x13x21, offset (-10, -2, -10); its packages are `PackagesCultivation.getForesterPackage` and `getTreetapPackage` (lines 341-362, not read). Follow-up: give them ids or assign them to the mill slice.

### sweep

# Forustry sweep: registrations not written up by any slice

Compared: the registrations in assets/decompiled/forestry_1.7.10-4.2.16.64 (NEW) with the merged outline
planning/mods/forustry.features.json. Counts are registrations; "outlined" means the merged outline holds the family
(checked by family, not id by id, for the four slices core_blocks, core_items, old_farms and mail).

| kind | registered | outlined | missing |
| --- | --- | --- | --- |
| block registry fields (BlockRegistry* x8) | 33 | 33 | 0 |
| fluid blocks (PluginFluids) | 10 | 10 | 0 |
| item registry fields (ItemRegistry* x9, fluid containers generated) | 90 | 90 | 0 |
| tile entities (plugin registrations) | 18 | 18 | 0 (machine tiles via MachineDefinition: families covered, count unread) |
| entities | 1 | 1 | 0 |
| multiblocks | 1 | 1 | 0 |
| recipe handlers (NEI) | 4 classes | 0 | 1 (nei_integration, out of scope) |
| world generators | 1 registration plus tree and village classes | 3 features | 0 |
| villagers (ids 80, 81; trade and creation handlers) | 2 ids | 3 features | 0 |
| dungeon loot | 2 methods, 21 entries | 0 | 1 (dungeon_loot) |
| fuel handlers | 1 burn-time event and handler | 0 | 1 (fuel_burn_time) |
| commands | 13 classes in 12 files, plus RootCommand | 0 | 9 (command_*) |
| packets | 46 classes | 0 | 1 (network_packets) |
| key bindings | 0 | 0 | 0 |
| achievements and statistics | 0 | 0 | 0 |
| config options | Config flags (about 30) and plugin categories | 0 | 2 (config_common, config_plugins) |
| Forge event handlers | 10 EVENT_BUS.register sites | 0 | 1 (forge_event_handlers) |
| IMC message handlers | 2 | 0 | 1 (imc_messages) |
| plugins (ForustryPlugin) | 31 (11 core, 20 compat) | 11 | 0 (20 compat out of scope) |

Not read: the MachineDefinition tile list, the command bodies (their attributes come from class names), the IMC
message keys, the config defaults of the backpacks and treekeeping categories, and FuelManager's engine tables
(covered by the engine and process features already in the outline).

### Sweep: dungeon loot
- PluginApiculture.registerDungeonLoot: dungeonChest gets one steadfast drone, count 1 to 1, weight 5 when
  Config.dungeonLootRare else 10. naturalistChest gets 9 entries: lit white candle (7-12, w12), scoop (1, w8),
  propolis (2-4, w6), honey comb (4-12, w7), frozen comb (2-10, w7), silky comb (1-6, w7), forest princess (1, w5),
  common drone (1-2, w8), meadows princess (1, w5).
- PluginArboriculture.registerDungeonLoot: naturalistChest gets grafter (w8), 5 saplings (Oak, Spruce, Birch 2-3 w6;
  Larch, Lime 1-2 w4) and, when apiculture is enabled, 5 pollen (Oak, Spruce, Birch 2-3 w4; Larch, Lime 1-2 w3).

### Sweep: fuel burn time
- PluginArboriculture.fuelBurnTimeEvent: a fireproof wood block (IWoodTyped.isFireproof) gets burnTime 0 and the result
  DENY; a wood slab (blocks.slabs) gets burnTime 150 and DENY. Other fuels are untouched.

### Sweep: config options
- Config (forustry/core/config): public flags read at start-up, with defaults: dungeonLootRare false, generateApatiteOre
  true, generateCopperOre true, generateTinOre true, generateBeehivesAmount 1.0, enableVillagers true, doRetrogen false,
  forceRetrogen false, enableBackpackResupply true, craftingStampsEnabled true, farmSize 2, squareFarms false,
  mailAlertEnabled true (position LEFT, TOP), guiTabSpeed 8, enableHints true, enableEnergyStat true,
  pollinateVanillaTrees true, researchMutationBoostMultiplier 1.5, maxResearchMutationBoostPercent 5.0,
  clearInvalidChromosomes false, enablePermissions true, enableParticleFX true. Private: craftingBronzeEnabled true,
  enableExUtilEnderLily true, enableMagicalCropsSupport true.
- Disabled sets: structures, fluids (by tag), blocks (by tag). isStructureEnabled, isFluidEnabled, isBlockEnabled
  return false for a listed id.
- Plugin categories: apiculture (beekeepingMode NORMAL, secondPrincessChance 0.0, ticksPerBeeWorkCycle 550,
  fancyRenderedBees false), backpacks (PluginStorage.CONFIG_CATEGORY), arboriculture treekeepingMode NORMAL.

### Sweep: commands
- RootCommand "forustry", alias "for", children in a sorted set (addChildCommand), help via printHelp.
- Children: CommandPlugins (+ CommandPluginsInfo), CommandMode (+ CommandModeInfo, CommandModeSet),
  CommandSaveStats, CommandVersion, CommandBee (+ CommandBeeGive), CommandTree (+ CommandTreeSpawn),
  CommandButterfly, CommandMail. CommandHelpers is a helper, not a command.

### Sweep: network packets and events
- 46 packet classes in six registries: core 29 (3 dummies), apiculture 7, arboriculture 1, factory 3, mail 6. The
  engine syncs GUIs and tiles; no packet ids are ported.
- Forge events: PluginApiculture.textureHook; PluginFluids.getTextureHook and getFillBucketHook; PluginArboriculture.
  fuelBurnTimeEvent (ticket sweep-dungeon-fuel); ProxyCommon tick handler; Forustry's MultiblockEventHandler; the
  world-gen, particle and tool handlers.
- IMC: PluginApiculture.processIMCMessage and PluginArboriculture.processIMCMessage (species and trees from other mods).

### Sweep: NEI integration
- forustry/core/recipes/nei: NEIIntegrationConfig, RecipeHandlerBase, SetRecipeCommandHandler, IRecipeHandlerBase. A
  client-only recipe viewer, out of scope. The factory recipe managers are covered by their own features.

### Sweep: art woods
- Source: blocks/wood/bark.<w>.png, heart.<w>.png, planks.<w>.png. Covers each wood's log, planks, slab, stairs, fence
  and their fireproof variants. Zebrawood has a heart and planks picture but no bark: flagged. No layers, tint or animation.

### Sweep: art leaves and saplings
- Source: blocks/leaves (plain, fancy, changed per family; fruits.*), blocks/germlings (sapling.tree<X>, pollen.0/1),
  blocks/pods (dates, papaya), items/fruits. Germling names differ from the wood ids (treeGigant, treeSequioa,
  treeMahogony, treeSipiri, treeRubber): map by the Java name.

### Sweep: art hives and bee items
- Source: blocks/beehives (beehive.1..8 side and top), items/bees (gene items; folder listing needed), items/beealyzer,
  imprinter, scoop, frame* (untreated, impregnated, proven), cart.apiary, cart.beehouse, apiarist armour (items/apiarist_armor
  1 and 2, apiaristBoots, apiaristChest, apiaristHelmet, apiaristLegs), entity/bees for the models.

### Sweep: art combs and other bee products
- Source: items/beeCombs.0 and .1 (sheets, one cell per comb), propolis.0 (sticky, pulsating, silky by cell),
  pollen.0/1, honeyDrop.0/1 (two frames, no .mcmeta), honeydew, royalJelly, waxCast, beeswax, refractoryWax, honeyPot,
  honeyedSlice, ambrosia.

### Sweep: art machines
- Source: blocks/<machine>.0, <machine>_base, <machine>_tank_product_empty and _resource_empty, machine_tank_low/medium/high/
  maximum (tank fill on top), analyzer_*, rainmaker_* (columns 0-7, blades 1/2), apiary.N, beehouse.N, alveary.* (per part and
  on/off pairs), apiaristchest, arbchest, lepichest, escritoire, worktable.0-4. Layered: base under the face, tank over it.

### Sweep: art engines
- Source: blocks/engine_bronze, engine_copper, engine_tin (base, extension, piston), engine_clock (clockwork), engine_trunk
  low/medium/high/higher/highest, enginebronze.0, enginecopper.0, enginetin.0, engineclockwork.0, generator.0, generator_base,
  generator tank overlays. Layered: base + piston + extension.

### Sweep: art farm blocks and brick textures
- Source: blocks/farm/{band,control,gears,hatch,plain,reverse,top,valve}.png (8) and blocks/block_0_14, block_12_13, block_12_14,
  block_12_15, block_13_14, block_13_15 (6). The brief said 11 brick textures; NEW has 14 files. Band is layered over plain.

### Sweep: art soils
- Source: blocks/soil/humus.png, bog.png, peat.png. One file per soil.

### Sweep: art ores
- Source: blocks/ores/{apatite,tin,copper}.png and blocks/storage/{apatite,bronze,copper,tin}.png. Copper is vanilla in 26.4.1: not mapped.

### Sweep: art fluids and containers
- Source: blocks/liquid/*_still.png (bioethanol, biomass, for.honey, glass, ice, juice, mead, seedoil, short.mead have .mcmeta:
  animated; milk does not), items/liquids/{bucket,can,capsule,glass,jar,refractory}.{bottle,contents}.png (contents tinted
  over the bottle), items/bucketBiofuel.png, bucketBiomass.png, vialCatalyst.png.

### Sweep: art core items and tubes
- Source: items/ (see the id list: casings, gears, ingots, tools, dusts, wood pulp, sheets). thermionicTubes.0/1 and
  chipsets.0/1 are sheets. research_note has no picture: flagged. ingot_copper is vanilla: not mapped.

### Sweep: art crates
- Source: items/crate.png and crate-filled.png only. Each crated_<x> id has no picture of its own: flagged. The 1.4.7 sheet
  is direwolf20/gfx/forustry/items/crated.png.

### Sweep: art backpacks
- Source: items/backpacks/{t1,t2}.{cloth,outline}.png (cloth tinted, outline over it), locked, neutral, receive, resupply
  status icons; gui/backpack.png, backpackT2.png.

### Sweep: art mail
- Source: items/mail/carrier.player, carrier.trader, letter.0/1/2 x {fresh, opened, stamped, emptied}; items/stamps.0/1
  (one cell per stamp), catalogue.png; blocks/mailbox, philatelist, tradestation (meta sides 0-4, 7).

### Sweep: art butterflies and entities
- Source: entity/butterflies (lep* 31 species, moth* 3), entity/bees (5 models), entity/beekeeper.png, lumberjack.png;
  items/caterpillar.body.png and body2 (both with .mcmeta: animated), items/flutterlyzer.png.

### Sweep: art GUI pictures
- Source: gui/*.png (41 files). Map each texture to the GUI class that draws it. No NEW picture for the rainmaker, clockwork
  engine, lepidopterist chest or arboriculture chest GUI: the 1.4.7 gfx set is the fallback. atlas.png and buttons.png are sheets.

### Sweep: art 1.4.7 planters and harvesters
- Source: direwolf20/gfx/forustry/blocks (arboretum, plantation, farm, mushroomfarm, netherfarm, peatbog, pumpkinfarm,
  forester sheets; pipes.png for the propolis pipe), items/germlings.png, gui (farm, arboretum, forester, mushroomfarm,
  netherfarm, peatbog, plantation, pumpkinfarm). 1.4.7-only: NEW has no planter or harvester pictures.

### tree_blocks

# Forustry slice: tree blocks (tree_blocks)

Sources: NEW = forestry_1.7.10-4.2.16.64 (wins). Read by method: BlockForustryLeaves, TileLeaves, TileSapling, BlockSapling, TileTreeContainer and BlockTreeContainer (base), BlockFruitPod, TileFruitPod, BlockWood, TileWood, BlockLog, BlockPlanks, BlockSlab, BlockArbStairs, BlockArbFence, BlockArboriculture, LeafDecayHelper, VillageHandlerArboriculture. Not read: TileNaturalistChest (the chest's GUI and inventory, another slice), fruit provider bodies, WorldGenArboriculture, ItemGrafter, the plugin's fuel handler, IconProviderWood, the render classes, TileLeaves load (func_145839_a 71-106), TileWood load, and the bodies of BlockSapling.getPickBlock, BlockForustryLeaves.isShearable (read), BlockLog.canSustainLeaves and isWood.

Tree genetics (species, genome, getSaplings, produceStacks, getRequiredMaturity, getTreeGenerator, canStay, doEffect, mate) belong to `tree_growth-tree-genome` and `tree_shapes-base`; this part calls them and does not restate them.

## Systems

- Leaves: BlockForustryLeaves (`forustry\arboriculture\blocks\BlockForustryLeaves.java:48-284`), TileLeaves (`tiles\TileLeaves.java:52-489`), LeafDecayHelper (`arboriculture\LeafDecayHelper.java:13-95`).
- Saplings: BlockSapling (`blocks\BlockSapling.java:31-155`), TileSapling (`tiles\TileSapling.java:13-87`), base BlockTreeContainer (`blocks\BlockTreeContainer.java:10-28`) and TileTreeContainer (`tiles\TileTreeContainer.java:23-120`).
- Fruit pods: BlockFruitPod (`blocks\BlockFruitPod.java:22-119`), TileFruitPod (`tiles\TileFruitPod.java:28-173`).
- Wood: BlockWood (`blocks\BlockWood.java:25-106`), TileWood (`tiles\TileWood.java:23-104`), the wood table EnumWoodType (in map_trees).
- Logs: BlockLog (`blocks\BlockLog.java:19-102`).
- Planks: BlockPlanks (`blocks\BlockPlanks.java:15-44`).
- Slabs: BlockSlab (`blocks\BlockSlab.java:30-150`), single and double.
- Stairs: BlockArbStairs (`blocks\BlockArbStairs.java:29-112`).
- Fences: BlockArbFence (`blocks\BlockArbFence.java:33-149`).
- Arborist chest: BlockArboriculture and BlockArboricultureType (`blocks\BlockArboriculture.java:6-11`, `blocks\BlockArboricultureType.java:9-40`), TileArboristChest (`tiles\TileArboristChest.java:6-10`, extends TileNaturalistChest).
- Village trades: VillageHandlerArboriculture (`arboriculture\VillageHandlerArboriculture.java:18-31`).
- Registry: BlockRegistryArboriculture (`blocks\BlockRegistryArboriculture.java:9-62`): 16 registrations, the 12 wood-typed ones (logs, planks, slabs, slabsDouble, fences, stairs and their fireproof twins) and saplingGE, leaves, pods, arboriculture.

### tree_blocks: Leaves

BlockForustryLeaves extends the vanilla leaves, implements tile entity and IGrowable. TileLeaves is the block entity. There is no GUI, no energy, no items or fluids sides.

Saved (TileLeaves.func_145841_b, 116-147): id "forustry.Leaves", x, y, z. If decorative: species only (writeToNBTDecorative 108-113). Else: "ContainedTree" (the tree's NBT), "owner" (GameProfile), "RT" (ripeningTime int), "ENC" (damage int), and if a caterpillar is present "CATMAT" (maturationTime) and "CATER" (caterpillar NBT). Not written here: colours, ripeningPeriod, isFruitLeaf, textureIndexFruits, species, colourFruits, isPollinatedState; setTree (187-219) recomputes them on tree set. The load path (71-106) was not read, so whether setTree runs on load is unverified.

Tree set (setTree, 187-219): species = genome primary. If the tree can bear fruit: fruit provider; isFruitLeaf = provider.markAsFruitLeaf(...); if fruit leaf: textureIndexFruits = -1 when species is Oak and provider is apple, else provider.getIconIndex(..., ripeningTime, true); ripeningPeriod = provider.getRipeningPeriod(). Else isFruitLeaf false, textureIndexFruits -1. colourLeaves = species.getLeafColour(false); colourLeavesPollinated = species.getLeafColour(true). If destroyed (damage > tree resilience): colourLeaves += (92, 61, 0) per RGB component (addRGBComponents). Else if caterpillar present: colourLeaves *= 1.5 (multiplyRGBComponents). Then markDirty.

Colours: getFoliageColour(player) = colourLeavesPollinated when isPollinatedState and the player has the naturalist eye (GeneticsUtil.hasNaturalistEye), else colourLeaves. The block colour multiplier (func_149720_d, 200-212): no tile gives vanilla; else colour = getFoliageColour(client player); if that equals PluginArboriculture.proxy.getFoliageColorBasic() the vanilla foliage colour is used instead. Fruit colour (getFruitColour, 235-241): cached in colourFruits; computed once from provider.getColour(genome, world, x, y, z, ripeningTime) when colourFruits is 0 and the leaf has fruit. Not reset by setTree.

Random tick (func_149674_a, 179-189): if tile exists and not decorative: LeafDecayHelper.leafDecay (below); then if the tile is still valid and nextFloat <= 0.1 (about one tick in ten): TileLeaves.onBlockTick.

Decay (LeafDecayHelper.leafDecay, 13-95): only where the decay flag (meta bit 8) is set and bit 4 is clear. Scan a 9x9x9 box around the leaf (radius 4). Cells whose block cannot sustain leaves seed 0; leaf cells get -2; then up to 8 layers of breadth-first spread through leaf cells (values 1..8). If the centre value is 0 or more the flag bit 8 is cleared (meta & -9, flag 4: no re-render); else the leaf drops as an item (dropBlockAsItem, fortune 0) and is removed. Logs sustain leaves (canSustainLeaves; body not read). beginLeavesDecay (162-167): only non-decorative leaves get the vanilla decay marking.

onBlockTick (TileLeaves 150-184), in order, for a non-decorative leaf with a tree:
1. For each leaf tick handler of the primary species' root: if one returns true, stop. (Handlers belong to the species slice.)
2. If not destroyed: damage-- when damage > 0.
3. If hasFruit and ripeningTime < ripeningPeriod: sappiness = genome.getSappiness() * treekeeping.getSappinessModifier(genome, 1.0); with chance sappiness (nextFloat < sappiness): ripeningTime++ and sendNetworkUpdateRipening.
4. If a caterpillar is present: matureCaterpillar.
5. effectData = tree.doEffect(effectData, world, x, y, z) (effects belong to the tree slice).

Ripeness: getRipeness = ripeningTime / ripeningPeriod (1.0 if ripeningPeriod is 0, 0.0 with no tree). hasFruit = isFruitLeaf and not destroyed. addRipeness(add) (418-423): when tree, fruit leaf, ripeningTime < ripeningPeriod and not decorative: ripeningTime += (int)(ripeningPeriod * add).

Destroyed: damage > tree.getResilience(). Caterpillar metabolism adds to damage each tick (matureCaterpillar 429-452).

Pollination (IPollinatable): canMateWith(individual): false if no tree, decorative, or the tree already has a mate; else true only for an ITree that is not genetically equal. mateWith: tree.mate(individual) and markBlockForUpdate.

Picking fruit (pickFruit(tool), 383-395): with a tree, hasFruit and not decorative: produceStacks(world, x, y, z, ripeningTime) is returned, ripeningTime = 0 and sendNetworkUpdateRipening. The tool argument is not used. Otherwise an empty list. The caller of pickFruit (hand pick or tool pick) was not read; the bare-hand rule is unverified.

Right-click (func_149727_a, 255-267): a held IToolScoop with a caterpillar present drops the caterpillar's butterfly stack at the block and clears the caterpillar; otherwise the vanilla use.

Caterpillar (matureCaterpillar 429-452): maturationTime++; damage += caterpillar metabolism; mature when maturationTime >= round(lifespan / (fertility * 2)) and canTakeFlight. It then spawns the butterfly on the first air block of west (x-1), east (x+1), north (z-1), south (z+1), in that order (attemptButterflySpawn), and clears the caterpillar. Otherwise, if it just became destroyed, sendNetworkUpdate.

Drops (BlockForustryLeaves):
- Break (func_149681_a, 80-100): on a non-decorative leaf, fortune from the held enchantment; on the server, a held IToolGrafter gives saplingModifier = grafter.getSaplingModifier(held, ...), costs the grafter 1 durability, and if the stack empties the player's item is destroyed. Then the drop list is getLeafDrop(world, profile, x, y, z, saplingModifier, fortune) and is kept for getDrops.
- getDrops (102-110): the kept list if set, else getLeafDrop with saplingModifier 1.0 and no profile.
- getLeafDrop (112-132): for a non-decorative leaf with a tree: tree.getSaplings(world, profile, x, y, z, saplingModifier) gives sapling germlings (SAPLING stack per non-null entry); if hasFruit: produceStacks(world, x, y, z, ripeningTime) is added. Decorative leaves and leaves without a tree give nothing. The chance per sapling is the tree's (tree_growth-tree-genome).
- Shears (isShearable true; onSheared 147-160): the vanilla shear drops, and each ItemBlockLeaves stack gets the decorative NBT (species only), so a sheared leaf keeps its species and no fruit or tree.

Fire and light: flammability 60 on every face; isFlammable true; fire spread DOWN 20, UP 5, every side 10. Light/opacity is the vanilla leaves (func_149662_c and func_149646_a not read beyond the names).

Bonemeal (IGrowable): canGrow (func_149851_a, 269-272) true when the leaf has fruit and ripeness < 1.0; grow always succeeds (func_149852_a true); the growth (func_149853_b, 278-283) adds a full ripeness (addRipeness(1.0)), so bonemeal ripens the fruit at once.

Hitbox (func_149668_a 169-172) and the leaf's entity-collide hook (func_149670_a 174-177) were not read.

### tree_blocks: Saplings

BlockSapling extends BlockTreeContainer (which implements the random tick and the tile entity: `BlockTreeContainer.func_149674_a` calls TileTreeContainer.onBlockTick when nextFloat <= 0.1, about one tick in ten). TileSapling is the block entity.

Saved (TileSapling 23-26 and 17-20): the base tree container data, plus "TT" (timesTicked int).

Random tick: TileSapling.onBlockTick: timesTicked++, then tryGrow(false).

tryGrow(bonemealed) (61-86):
1. No tree: nothing.
2. maturity = getRequiredMaturity = round(tree.getRequiredMaturity() * treekeeping.getMaturationModifier(genome, 1.0)) (34-38).
3. If timesTicked < maturity: if bonemealed, timesTicked = maturity; otherwise nothing.
4. Else: generator = tree.getTreeGenerator(world, x, y, z, bonemealed). If it is a WorldGenBase: generate(world, x, y, z, bonemealed); otherwise the vanilla generate(world, rand, x, y, z). If generated: breedingTracker.registerBirth(tree).
The sapling is replaced by the generated tree; the tree size and height checks are in WorldGenArboriculture.canGrow and generate (`tree_shapes-base`). A failed attempt keeps timesTicked, so every later random tick tries again.

Bonemeal: canGrow (BlockSapling func_149851_a 140-143 -> TileSapling.canAcceptBoneMeal 40-59): no tree false; timesTicked < maturity true; otherwise the generator (when it is WorldGenArboriculture) runs preGenerate and then canGrow(world, x, y, z) decides; a non-arboriculture generator gives true. Success roll (func_149852_a 145-147): nextFloat < 0.45. Growth (func_149853_b 149-154): tryGrow(true).

Validity (func_149718_j, 96-103): no tile false; else tree.canStay(world, x, y, z). Neighbour update (func_149695_a, 105-111): when not valid, the sapling drops as a sapling item and is removed.

Breaking (removedByPlayer, 122-128): on the server, unless creative, if the player can harvest the block, dropAsSapling (the tree's SAPLING germling at the block, 130-138); then the block is removed. getDrops (113-115) returns nothing, so the sapling item comes only from removedByPlayer or the neighbour update.

Render: render class not read. Shape: not a full cube (func_149662_c false, func_149686_d false). Hitbox func_149668_a (50-52) not read.

### tree_blocks: Fruit pods

A detached pod in the original gives nothing (its drop list is empty). DECISION: the port drops the fruit of a ripe pod, so nothing is lost.

BlockFruitPod extends the vanilla cocoa block, so it sits on a side of a tree block (func_149718_j: BlockUtil.getDirectionalMetadata >= 0). TileFruitPod is the block entity. No GUI, no energy, no items or fluids sides.

Stages: maturity 0, 1, 2 (MAX_MATURITY 2). getRipeness = maturity / 2.0. Stage textures (getIcon 90-92) not read.

Set (setFruit 35-43): allele (IAlleleFruit), sappiness (float), indices (copied int array).

Saved (func_145841_b 59-68): "UID" (allele UID, if set), "MT" (maturity short), "SP" (sappiness float), "IN" (indices int array). The load path (45-57) was not read.

Random tick (BlockFruitPod 31-41): if the pod is no longer attached, it drops as an item (dropBlockAsItem with its meta) and is removed; else TileFruitPod.onBlockTick: if canMature (maturity < 2) and nextFloat <= sappiness: mature() (maturity++, sendNetworkUpdateRipening).

Bonemeal: canGrow (104-107) = canMature; success always (109-111); growth (113-118) = mature() (one stage).

Drops: removedByPlayer (43-54): on the server, every stack of getDrop() (the fruit provider's getFruits at the current maturity, 98-100) is dropped at the block, then the vanilla removal. getDrops (56-58) is empty. Picking fruit (pickFruit, 129-138): no allele gives an empty list; else the getDrop() stacks, maturity = 0 and sendNetworkUpdateRipening. The tool argument is not used. Hand-pick caller not read (as for leaves).

Fruit providers (FruitProviderPod, FruitProviderRandom, FruitProviderRipening, FruitProviderNone) belong to the tree_growth slice; their getFruits and getColour bodies were not read.

Fire: not set in the pod class (vanilla cocoa defaults; not read).

### tree_blocks: Wood

Every wood block (logs, planks, slabs, stairs, fences, fireproof and not) is a BlockWood or subclass with a TileWood block entity. TileWood holds woodType (EnumWoodType, default LARCH) and saves it as "WT" (ordinal). The block's meta is the registry's wood index, not used for the wood type once the tile is there. The item form carries the wood in NBT (ItemBlockWood.saveToItemStack, not read).

Wood type table (EnumWoodType, NEW 7-79): 29 types in order LARCH, TEAK, ACACIA, LIME, CHESTNUT, WENGE, BAOBAB, SEQUOIA, KAPOK, EBONY, MAHOGANY, BALSA, WILLOW, WALNUT, GREENHEART, CHERRY, MAHOE, POPLAR, PALM, PAPAYA, PINE, PLUM, MAPLE, CITRUS, GIGANTEUM, IPE, PADAUK, COCOBOLO, ZEBRAWOOD. Hardness: SEQUOIA 4.0, BALSA 1.0, GREENHEART 7.5, PINE 3.0, all others 2.0. Vanilla clashes (`not_vanilla`): ACACIA and CHERRY (see map_trees).

Hardness (BlockWood.func_149712_f, BlockSlab.func_149712_f, BlockArbFence.func_149712_f): the wood's hardness, or 2.0 with no tile. Stairs and the ctor-set hardness: BlockArbStairs and BlockArbFence ctors set hardness 2.0 (BlockArbStairs has no override, so stairs are always 2.0). Resistance: 5.0 for logs, planks, slabs, fences and stairs (setResistance 5.0). Harvest: axe, level 0. Material: wood; sound: wood; creative tab: arboriculture.

Fire, non-fireproof (BlockWood.isFlammable/getFlammability/getFireSpreadSpeed): flammable, flammability 20, fire spread 5 on every face. Fireproof: not flammable, flammability 0, spread 0.

Logs (BlockLog overrides spread only): non-fireproof spread DOWN 20, UP 5, sides 10; fireproof spread 0. Flammability 20 inherited.

Break drops (BlockWood.func_149681_a -> TileWood.getDrops): the same block with the wood's stack, one item. Double slab: two single slabs of the same wood.

Placement axis (logs only, func_149660_a 46-63): the clicked face sets the axis bit: top or bottom face keeps meta 0 (vertical), the x-faces (4, 5) set 4, the z-faces (2, 3) set 8.

Placing a log (func_149749_a 30-44): the vanilla placement, then every block within radius 4 gets beginLeavesDecay, so nearby leaves start their decay check.

Textures: planks use the plank icon of the tile's wood on every face (func_149673_e) and the item icon by meta (func_149691_a). Logs use IconProviderWood.getLogIcon(type, meta, side) on every face (func_149673_e) and the item icon for LARCH. Slabs use the plank icon of the tile's wood on every face (world) and LARCH plank (item). Stairs use the tile's plank icon (world) and LARCH plank (item). Fences use the tile's plank icon (world) and LARCH plank (item). The icon provider's internals were not read.

Fuel value: not in these classes. It belongs to the plugin's fuel handler (not read in this slice).

### tree_blocks: Logs

Logs are BlockLog (fireproof flag from the registry). Per wood: "log" and "log_fireproof". Behaviour as in Wood, plus: axis placement (func_149660_a), spread rules above, decay trigger on placement (func_149749_a). canSustainLeaves (95-97) and isWood (99-101) return values not read; treat logs as leaf-sustaining per the decay rule only if confirmed.

### tree_blocks: Planks

BlockPlanks (fireproof from the registry). Per wood: "planks" and "planks_fireproof". Uses the Wood rules unchanged (fire from BlockWood, hardness from the wood). Item icon from meta (func_149691_a), world icon from the tile.

### tree_blocks: Slabs

BlockSlab(doubleSlab, fireproof). Half slab and double slab are the same block class; the registry has four slab blocks per wood (slabs, slabsDouble, and their fireproof twins). For the port the double slab is a state of the slab (26.4.1 vanilla slab shape: top, bottom, double), so no separate id. Half slab placement: top or bottom half by the click (vanilla slab). getPickBlock returns the single slab; a double slab breaks into two single slabs of the same wood (TileWood.getPickBlock, amount 2). Hardness per wood (func_149712_f). Fire: non-fireproof flammable 20, spread 5 on every face; fireproof 0 and 0. Item block: func_149694_d returns the block item.

### tree_blocks: Stairs

BlockArbStairs(par2Block, fireproof) extends the vanilla stairs with the base block passed in the registry (the registry call was not read, so the base block's identity is unverified). Per wood: "stairs" and "stairs_fireproof". Facing and half from the vanilla stairs. Hardness 2.0 always, resistance 5.0, harvest axe 0. Drops the stairs of the wood (TileWood.getDrops). Fire: no override in BlockArbStairs, so the vanilla stairs flammability (not flammable) applies to both fireproof and not. Java oddity: the fireproof flag does nothing to fire on stairs; the port matches the Java unless decided otherwise (open question). Opaque: func_149710_n returns true (name not mapped).

### tree_blocks: Fences

BlockArbFence(fireproof) extends the vanilla fence. Per wood: "fence" and "fence_fireproof". Connects to other fences of the valid list (PluginArboriculture.validFences, isFence) and to blocks that are solid and not fence gates or leaves (func_149826_e 59-68). Hardness per wood (func_149712_f 113-116), resistance 5.0, harvest axe 0. Drops the fence of the wood. Fire: non-fireproof flammable 20, spread 5 on every face; fireproof 0 and 0.

### tree_blocks: Arborist chest

BlockArboriculture (one block, registry arboriculture) with BlockArboricultureType ARBCHEST at meta 0, block entity TileArboristChest extends TileNaturalistChest. The GUI, inventory and sides belong to the naturalist chest (another slice); this slice writes only the block's placement and the arboriculture recipe (`" # ","XYX","XXX"` in map_trees).

### tree_blocks: Village trades

VillageHandlerArboriculture.manipulateTradesForVillager (19-30) adds three trades per villager, in order:
1. 8 emeralds for a random tree's sapling (random template from the tree root, genome, tree in the villager's world, SAPLING germling).
2. 2 emeralds for PluginArboriculture.items.grafterProven.
3. 1 emerald for 32 planks of a random wood (EnumWoodType.getRandom, woodItemAccess.getPlanks(wood, false)).
Emerald is Items.field_151166_bC (vanilla emerald, in 26.4.1 the emerald item).

### tree_growth

# Forustry part: tree_growth (genome, growth, fruit, items, treealyzer)

Source: NEW (forestry_1.7.10-4.2.16.64) `forustry/arboriculture/` and `forustry/core/genetics/alleles/EnumAllele.java`. Read: Tree (genetics/Tree.java: 129-143, 158-187, 308-389), GrowthProvider (17-113), GrowthProviderTropical (12-32), TreeGenome (outline), TreeHelper (outline, plantSapling 161-182), TreeDefinition (outline, Oak 78-109, init 1094-1115), TreekeepingMode (8-64), TreeMutation (12-27), AlleleFruit (18-106), AlleleGrowth (12-41), EnumAllele value enums (Fertility, Height, Maturation, Saplings, Sappiness, Yield), EnumTreeChromosome (outline), FruitProviderRipening (15-87), FruitProviderRandom (15-63), ItemGermlingGE (123-185), ItemGrafter (14-38), TileLeaves (onBlockTick 150-219, canMateWith/mateWith 280-296, pickFruit/ripeness 383-423), GuiTreealyzer (outline, pages 1 and 3).
Not read: TreeGenome bodies (getters are one-line), Tree.getProduceList and produceStacks (405-407 delegate), Tree.isDestroyed (221-223 of TileLeaves), TileLeaves setTree beyond 187-219, FruitProviderNone (base ripening default, getFruits default), GuiTreealyzer page 2 (105 lines), TileFruitPod (fruit pods belong to the tree_shapes part), AlleleTreeSpecies bodies, Config mutation boost values, ItemRegistryArboriculture ctor arguments (durability per map_trees), TreeHelper getSpeciesCount/getTree bodies, the leaf effect alleles.

The species list (35 species, their wood, fruit and growth shapes) and the mutation table are in map_trees.md; this part refers to them and does not repeat them. Bee genetics (genome, mutation, breeding engine) are the slice bee_genetics and are reused, not written here.

## Overview of what this part holds
- A tree is an individual with a `TreeGenome` of 13 chromosomes (below). Species and fruit, growth and girth decide how it grows and what it yields.
- Saplings (ItemGermlingGE SAPLING) plant a TileSapling; pollen (ItemGermlingGE POLLEN) mates a leaf tile; the grafter boosts sapling drops.
- Leaves tick: sappiness drives ripening, the leaf effect runs, the caterpillar matures. Fruit leaves hold a ripening store that is picked into products.
- Treekeeping modes scale yield, sappiness, maturation and mutation.
- The treealyzer shows the genome (pages 1 and 3) and the produce and specialty of a tree.

## Genome: chromosomes and alleles
### tree_growth: Tree genome
`EnumTreeChromosome` (`api/arboriculture/EnumTreeChromosome.java:13-48`), in order: SPECIES (IAlleleTreeSpecies), GROWTH (IAlleleGrowth), HEIGHT (float), FERTILITY (float), FRUITS (IAlleleFruit), YIELD (float), PLANT (plant type), SAPPINESS (float), TERRITORY (area), EFFECT (IAlleleLeafEffect), MATURATION (int), GIRTH (int), FIREPROOF (bool). The genome is a `TreeGenome` of one `IChromosome` per type with a primary and a secondary (inactive) allele; getters return the primary allele value. `Tree.getGenome` and `Tree.mate` hold the genome and the mate (a second genome, set when pollinated).

Numeric alleles (`core/genetics/alleles/EnumAllele.java`). Value and dominance (dominant alleles win when both sides are inherited):
- Fertility: a tree's FERTILITY chromosome holds the Saplings floats below (the ints 1 to 4 are the bees' fertility).
- Height (float, scales the tree): SMALLEST 0.25, SMALLER 0.5, SMALL 0.75, AVERAGE 1.0, LARGE 1.25, LARGER 1.5, LARGEST 1.75, GIGANTIC 2.0; none dominant.
- Maturation (int, ticks to mature, `getMaturationTime`): SLOWEST 10 (dominant), SLOWER 7, SLOW 5 (dominant), AVERAGE 4, FAST 3, FASTER 2, FASTEST 1.
- Saplings (float, the sapling chance): LOWEST 0.01, LOWER 0.025, LOW 0.035, AVERAGE 0.05, HIGH 0.1, HIGHER 0.2, HIGHEST 0.3; all dominant.
- Sappiness (float, drives ripening): LOWEST 0.1 (dominant), LOWER 0.2 (dominant), LOW 0.3 (dominant), AVERAGE 0.4 (dominant), HIGH 0.6 (dominant), HIGHER 0.8, HIGHEST 1.0.
- Yield (float, drops per ripening): LOWEST 0.025 (dominant), LOWER 0.05 (dominant), LOW 0.1 (dominant), AVERAGE 0.2 (dominant), HIGH 0.3, HIGHER 0.35, HIGHEST 0.4.
- Girth (int, square side of the trunk): 1 unless set; 2 for dark oak, walnut, chestnut, ipe, zebrawood, mahogany and wenge; 3 for sequoia, ebony and baobab; 4 for giant sequoia.
- Territory, plant type, fireproof: not read here (Territory is an IVect area; Fireproof bool, shown on treealyzer page 1).

Derived values, `Tree.java`:
- `getResilience()` = max(1, (int)(fertility * sappiness * 100)) * 10.
- `getRequiredMaturity()` = maturation time; `getGirth()` = girth; `getHeightModifier()` = height.
- `canStay(world, x, y, z)`: the block under (y-1) must `canSustainPlant` for one of the tree's plant types (sets plantType while checking). Null block: false.

## Mating and offspring
### tree_growth: Mating and offspring
`Tree.getSaplings(world, profile, x, y, z, modifier)` (308-320): chance = fertility * modifier. If `nextFloat <= chance`: if no mate, one sapling of a copy of this genome (a clone, no mutation); if a mate is set, one `createOffspring`. Otherwise nothing.

`Tree.createOffspring` (322-342):
1. `mutateSpecies(genome, mate)`; if null, `mutateSpecies(mate, genome)`.
2. If a mutation fired, the offspring is a tree of the mutation's template chromosomes (the whole template, not a mix).
3. Otherwise each chromosome is inherited: `Chromosome.inheritChromosome(random, parent1[i], parent2[i])`, skipping a slot that is null in either parent.

`mutateSpecies` (344-387) is the species step: with 50% (`nextBoolean`) allele0 = parent1 primary species, allele1 = parent2 secondary species; otherwise the swap (parent2 primary, parent1 secondary). Then for each combination `getCombinations(allele0, allele1, true)`: chance (Mutation base, times the treekeeping mutation modifier); a player who researched the mutation (the arborist tracker) gets `chance += chance * (Config.researchMutationBoostMultiplier - 1)`, capped at `Config.maxResearchMutationBoostPercent`; then if `chance > nextFloat * 100` the first hit returns the template. Chance is in percent. Config values not read.

Pollination (leaf side) is in the Leaves section below.

## Saplings and planting
### tree_growth: Saplings and planting
Sapling item (ItemGermlingGE, type SAPLING, `ItemGermlingGE.java:123-185`), right click on a block:
- If the target is not replaceable, the sapling goes one block up (y+1), and that cell must be air; otherwise it goes in the target cell.
- `tree.canStay` at the place must hold (ground check above).
- `plantSapling` (`TreeHelper.java:161-182`): places the `saplingGE` block with meta 0 and flags 3, requires the tile to be a TileSapling (else removes the block and fails), stores a copy of the tree and the owner.
- One item is used, unless creative.

Pollen (ItemGermlingGE, type POLLEN, 157-180): the target leaf must pass `CheckPollinatable.canMateWith(tree)`; the player's pollinatable (`getOrCreatePollinatable`) must accept the tree; then `mateWith(tree)`, a leaf-destroy effect (LEAF sound) plays, one item is used unless creative.

Grafter (ItemGrafter, `ItemGrafter.java:14-38`): stack size 1; durability set from the registry (grafter 4 uses, grafter proven 149 uses, per map_trees); harvest level "grafter" 3; efficiency 4.0 on the proper material; canHarvestBlock is true for leaves and leaf material, else the tool default. `getSaplingModifier` = 100.0 for both grafters: fertility * 100 is at least 100%, so a grafted leaf always drops its saplings through getSaplings.

GrowthProvider sapling check uses the same ids (see Growth).

## Growth providers
### tree_growth: Growth providers
`GrowthProvider.canGrow(genome, world, x, y, z, girth, height)` (17-25): false if `hasRoom` fails; false if the growth conditions are HOSTILE; else `hasSufficientSaplings`.

Room (`hasRoom`, 66-71): offset = (girth - 1) / 2; start = (x - offset, y + 1, z + offset); area = (girth - offset, height + 1, girth - offset) as written in `Vect` (the x and z size are `-offset + girth`). `checkArea` (73-85): every cell in the box must be air or `BlockUtil.isReplaceableBlock`.

Saplings (`hasSufficientSaplings`, 87-113): girth 1 is always true. Otherwise each cell of the girth x girth square at height y (the trunk level, not y+1) must be non-air, must hold a TileSapling, and that sapling's tree must have the same primary species UID as the genome's.

Light (`getConditionFromLight`, 53-64): the light at (x, y+1, z): above 13 EXCELLENT; above 11 GOOD; above 8 NORMAL; above 6 PALTRY; else HOSTILE.

Growth alleles (`AlleleGrowth.java:12-41`): lightlevel (GrowthProvider), acacia (GrowthProvider, the same class), tropical (GrowthProviderTropical). The base `getGrowthConditions` is the light condition.

Tropical (`GrowthProviderTropical.java:12-32`): light, rainfall (jungle biome rainfall as minimum, maximum 2.0) and temperature (between the jungle temperature and the desert temperature minus 0.1) are each a condition; any HOSTILE gives HOSTILE; otherwise the highest condition (by enum order) is the result.

Description strings: "growth.normal" (base). The EnumGrowthConditions order is HOSTILE < PALTRY < NORMAL < GOOD < EXCELLENT (by use in the tropical max; exact enum order not read).

## Fruit providers
### tree_growth: Fruit providers
Fruit providers (`FruitProviderNone` base, bodies of the base not read: `getFruits`, `getProducts`, ripening default). Concrete classes:
- FruitProviderRandom (`FruitProviderRandom.java:15-63`): constant colour (default white 16777215); each product (stack, modifier) drops with `nextFloat <= yield * treekeeping yield modifier * modifier`; no ripening. Used by apple (POMES, `ItemStack(apple)`, modifier 1.0, colour 16723502, overlay "pomes").
- FruitProviderRipening (`FruitProviderRipening.java:15-87`): ripening stage = 1 if ripeningTime >= period, else ripeningTime / period. Nothing drops below stage 0.5. Each product drops with `nextFloat <= yield * modifier * treekeeping yield modifier * 5 * stage`. Colour: callow colour plus (ripe - callow) per channel times stage. Specialty list empty; markAsFruitLeaf true.
- FruitProviderPod (pods, JUNGLE family, cocoa and dates and papaya): read only as the allele constructor in AlleleFruit; body not read (see tree_shapes).

Fruit alleles (`AlleleFruit.java:18-106`), family, provider, notes:
- none: FruitProviderNone, family null.
- apple: Random, POMES, apple 1.0, colour 16723502, overlay pomes.
- cocoa: Pod, JUNGLE, COCOA pod type.
- chestnut: Ripening, NUX, chestnut 1.0, period 6, colours ripe 8336189 / callow 12898890, dominant, overlay nuts.
- walnut: Ripening, NUX, walnut 1.0, period 8, colours ripe 16491080 / callow 12898890, dominant, overlay nuts.
- cherry: Ripening, PRUNES, cherry 1.0, period default (base not read), colours ripe 16723502 / callow 12898890, dominant, overlay berries.
- dates: Pod, JUNGLE, DATES pod type, stack 4.
- papaya: Pod, JUNGLE, PAPAYA pod type.
- lemon: Ripening, PRUNES, lemon 1.0, period default, colours ripe 15658496 / callow 10092288, dominant, overlay citrus.
- plum: Ripening, PRUNES, plum 1.0, period default, colours ripe 6698054 / callow 15662874, dominant, overlay plums.
- coconut and jujube: fields declared, not in the registration list: not registered in NEW.

Family per species (from the map): the species table in map_trees.md gives each species' fruit allele; the family is the provider's family (NUX, PRUNES, POMES, JUNGLE). A species with no fruit set has fruit none.

## Leaves tick, pollination and fruit
### tree_growth: Leaves tick, pollination and fruit
TileLeaves (`TileLeaves.java:52-489`).

`setTree` (187-219): the species is the primary; a tree that can bear fruit gets `isFruitLeaf` from the provider's `markAsFruitLeaf`; for a fruit leaf the ripening period = provider `getRipeningPeriod()` (default 32766 for non-fruit leaves). Colours: leaf colour from the species, pollinated colour for the mated state; a destroyed tree (damage) is tinted brown, a caterpillar tile is brightened 1.5x.

`onBlockTick` (150-184), once per random tick: for each leaf tick handler of the primary species' root, the first that returns true ends the tick. If not destroyed: damage decrements by 1 when above 0; if the leaf has fruit and ripeningTime < ripeningPeriod, ripeningTime increments by 1 with chance `sappiness * treekeeping sappiness modifier`; a caterpillar matures; then the leaf effect runs (`tree.doEffect`).

Pollination (`canMateWith` 280-288, `mateWith` 291-296): a leaf accepts pollen only if it has a tree, is not decorative, has no mate yet, and the pollen is an ITree not genetically equal to it. `mateWith` calls `tree.mate(pollen)` and triggers a block update.

Pick and ripeness: `pickFruit` (383-395) on a fruit leaf that is not decorative: `produceStacks(ripeningTime)` then ripeningTime = 0. `getRipeness` = ripeningTime / ripeningPeriod (1.0 when the period is 0). `hasFruit` = fruit leaf and not destroyed. `addRipeness(add)` (418-423) adds (int)(period * add) to ripeningTime if the leaf is a fruit leaf, not full and not decorative. Fruit family of the leaf = the tree's fruit provider family.

## Treekeeping modes
### tree_growth: Treekeeping modes
`TreekeepingMode` (`TreekeepingMode.java:8-64`): constructor (name, yield, sappiness, maturation, mutation). Height modifier is always 1.0.
- EASY: yield 1.4, sappiness 1.3, maturation 1.2, mutation 1.2.
- NORMAL: 1.0, 1.0, 1.0, 1.0.
- HARD: 0.9, 0.9, 0.9, 0.9.
- HARDCORE: yield 0.7, sappiness 0.7, maturation 0.5, mutation 0.5.
- INSANE: yield 0.5, sappiness 0.5, maturation 0.2, mutation 0.1.
The active mode is `TreeHelper.getTreekeepingMode(world)`; it is applied at fruit drop (yield), leaf ripening (sappiness), mutation (mutation) and maturation.

## Species and templates
### tree_growth: Species and templates

Alleles each species sets over the default template (checked against the original's tree definitions):

  - treeOak: FRUITS fruitApple, FERTILITY saplingsAverage, MATURATION maturationFaster
  - treeDarkOak: FERTILITY saplingsAverage, MATURATION maturationFaster, GIRTH i2d
  - treeBirch: FERTILITY saplingsAverage, MATURATION maturationFaster
  - treeLime: FERTILITY saplingsLow, SAPPINESS sappinessLower, YIELD yieldLower
  - treeWalnut: FRUITS fruitWalnut, FERTILITY saplingsLower, YIELD yieldAverage, SAPPINESS sappinessLower, HEIGHT heightAverage, GIRTH i2d
  - treeChestnut: FRUITS fruitChestnut, YIELD yieldAverage, SAPPINESS sappinessLower, HEIGHT heightLarge, GIRTH i2d
  - treeCherry: FRUITS fruitCherry, FERTILITY saplingsLow, YIELD yieldAverage, SAPPINESS sappinessLow, HEIGHT heightSmaller
  - treeLemon: FRUITS fruitLemon, YIELD yieldLower, SAPPINESS sappinessAverage, HEIGHT heightSmallest
  - treePlum: FRUITS fruitPlum, YIELD yieldHigh, SAPPINESS sappinessAverage, HEIGHT heightSmallest
  - treeMaple: FERTILITY saplingsLow, SAPPINESS sappinessLower, HEIGHT heightAverage
  - treeSpruce: FERTILITY saplingsAverage, HEIGHT heightAverage, MATURATION maturationFaster
  - treeLarch: FERTILITY saplingsLow, SAPPINESS sappinessLower, HEIGHT heightAverage
  - treePine: FERTILITY saplingsLow, SAPPINESS sappinessLower, HEIGHT heightAverage
  - treeSequioa: HEIGHT heightLargest, SAPPINESS sappinessLower, MATURATION maturationSlower, GIRTH i3d, FIREPROOF boolTrue
  - treeGigant: HEIGHT heightGigantic, SAPPINESS sappinessLowest, MATURATION maturationSlowest, GIRTH i4d, FIREPROOF boolTrue
  - treeJungle: FRUITS fruitCocoa, HEIGHT heightLarger, MATURATION maturationFast
  - treeTeak: SAPPINESS sappinessLower
  - treeIpe: SAPPINESS sappinessLower, HEIGHT heightLarge, GIRTH i2d
  - treeKapok: HEIGHT heightLarge, SAPPINESS sappinessLow, MATURATION maturationSlow
  - treeEbony: HEIGHT heightAverage, SAPPINESS sappinessLow, MATURATION maturationSlower, GIRTH i3d
  - treeZebrawood: HEIGHT heightLarge, GIRTH i2d
  - treeMahogony: HEIGHT heightLarge, SAPPINESS sappinessLow, MATURATION maturationSlow, GIRTH i2d
  - treeAcacia: PLANT plantTypeDesert
  - treePadauk: SAPPINESS sappinessLower, HEIGHT heightLarge
  - treeBalsa: FERTILITY saplingsHigh, SAPPINESS sappinessLower, HEIGHT heightLarge
  - treeCocobolo: HEIGHT heightLargest
  - treeWenge: FERTILITY saplingsLowest, GIRTH i2d
  - treeBaobab: HEIGHT heightLarge, PLANT plantTypeDesert, SAPPINESS sappinessLower, MATURATION maturationSlow, GIRTH i3d
  - treeMahoe: HEIGHT heightSmall, SAPPINESS sappinessHigh, MATURATION maturationSlowest
  - treeWillow: HEIGHT heightAverage, SAPPINESS sappinessLow, MATURATION maturationFaster
  - treeSipiri: GROWTH growthTropical, HEIGHT heightLarge, SAPPINESS sappinessLow, MATURATION maturationSlow
  - treePapaya: FRUITS fruitPapaya, FERTILITY saplingsLow, SAPPINESS sappinessLower, HEIGHT heightAverage
  - treeDate: FRUITS fruitDates, FERTILITY saplingsLow, YIELD yieldLow, SAPPINESS sappinessLow, HEIGHT heightAverage
  - treePoplar: HEIGHT heightSmall, SAPPINESS sappinessLow, MATURATION maturationSlower

`TreeDefinition` (`TreeDefinition.java:77-1141`): one enum constant per species (35 NEW species, see map_trees.md). Each constant passes (branch, uid name, binomial, flag, leaf type, two colours, the wood meta, vanilla wood ItemStack) to its constructor, then overrides `getWorldGenerator`, `setAlleles`, `setSpeciesProperties` (fruit families via addFruitFamily), `registerMutations`. Oak example: FRUITS = fruitApple, FERTILITY = AVERAGE saplings, MATURATION = FASTER; family POMES.
`init()` (1104-1111): set species properties, take the branch template, set SPECIES to the species, apply setAlleles, build the genome from the template, register the template with the root. `initTrees()` runs init for all species, then registerMutations for all.
`registerMutation(parent1, parent2, chance)` (1113-1115): `treeMutationFactory.createMutation(species1, species2, template, chance)`.
`TreeHelper` (`TreeHelper.java:43-345`): root UID "rootTrees"; registers templates, mutations (`getMutations(shuffle)`), treekeeping modes, and the tree member stacks (`getMemberStack` for sapling, pollen).

## Mutation
### tree_growth: Mutation
`TreeMutation` (`TreeMutation.java:12-27`): extends the Mutation base; its chance = base chance * treekeeping mutation modifier (`getMutationModifier`), zero if the base is zero or less. The mutation table itself (parents, chance, requirements, template) is in map_trees.md. The roll is in Offspring above. Shared engine: bee_genetics-mutation.

## Treealyzer
### tree_growth: Treealyzer

Specimens: a Forustry sapling, pollen, or a vanilla sapling; analysing a vanilla sapling turns it into the Forustry sapling of that species.

ItemTreealyzer (`ItemTreealyzer.java:11-25`): a GUI item (`getGui`, `getContainer` with ItemInventoryTreealyzer). Recipe (carpenter, 100 ticks, water 2000, "X#X","X#X","RDR" with pane glass, copper ingot, redstone dust, diamond) is in map_trees.md, Tree and farm recipes.

GuiTreealyzer (`GuiTreealyzer.java:31-275`): three pages, text-laid-out (`textLayout.startPage`):
- Page 1 (85-129): two columns, active at x 90 and inactive at x 155, labels at x 12. Rows: species (primary and secondary, with custom name keys), saplings (fertility chromosome), maturity (maturation), height, girth shown as "NxN" (active, inactive), yield, sappiness, fireproof yes/no (active, inactive), effect.
- Page 2 (131-235): not read (105 lines).
- Page 3 (237-274): produce row (`getProduceList`) and specialty row (`getSpecialtyList`), each item drawn at 18 px steps from x 12, wrapping to a new line past x 148.

## Items
### tree_growth: Items
The arboriculture item registry (`ItemRegistryArboriculture.java:7-21`): sapling (ItemGermlingGE SAPLING), pollen_fertile (ItemGermlingGE POLLEN), treealyzer, grafter (4 uses), grafter_proven (149 uses). The sapling's item name is not in the lang file (map_trees). Fruits: `ItemFruit` (core) meta 0 to 6 (cherry, walnut, chestnut, lemon, plum, dates, papaya); the fruit item for each provider is its EnumFruit stack (`ItemFruit.EnumFruit.<X>.getStack()`).

Attributes for the player: placing a sapling on ground that can hold a tree; pollen on a leaf; grafter breaking; treealyzer opens the GUI on right click; fruit drops from ripe leaves and pods.

## Open questions and not read
- Girth allele value table (not found in the files read).
- The default ripening period in FruitProviderNone (cherry, lemon, plum use it).
- FruitProviderNone and FruitProviderPod bodies; TileFruitPod (tree_shapes).
- Tree.getProduceList, produceStacks and TileLeaves.isDestroyed bodies.
- Treealyzer page 2.
- Config values (research mutation boost).

### tree_shapes

# Forustry part: tree_shapes (arboriculture/worldgen, 1.7.10 NEW source)

Source: assets/decompiled/forestry_1.7.10-4.2.16.64 (NEW wins). The slice has 47 classes: 35 species generators,
4 base classes (WorldGenArboriculture, WorldGenTree, WorldGenTreeVanilla, the Direction enum inside Arboriculture),
8 block-type helpers (BlockType*, TreeBlockType*, ITreeBlockType). Calls read: WorldGenBase, Tree, TreeGenome,
TreeDefinition (setLeaves, setLogBlock, constants), GrowthProvider (canGrow, hasRoom, checkArea), TreekeepingMode,
BlockUtil.isReplaceableBlock, TileTreeContainer, TileSapling and TreeGenHelper callers (lines only).
Not read: GrowthProvider.hasSufficientSaplings, the TreekeepingMode subclasses, TileSapling tick chance.

### Tree Shapes: notation

Read this once; every table row below uses it.

- `H` = tree height (see base). `G` = girth (genome GIRTH). `B+r(V)` = base height B plus `rand(V)` (world RNG nextInt(V)).
- `rf` = nextFloat, `rb` = nextBoolean, `rand(n)` = nextInt(n) from the world RNG. Draw order matters for parity only.
- `T(h, v=p, lean=d:a)` = generateTreeTrunk(height h, girth G, vine chance p, lean direction d, lean amount a). Tops are the cells at y = h-1.
- `c y:r` = adjusted cylinder at absolute height y, one layer thick, radius r **plus G**. Suffix `N` = replace NONE (place only into air), `S` = SOFT (air or replaceable), `A` = ALL. Default in a row is N unless the Java call is the 5-argument form, which is S. Rows mark each call.
- `k(cx,cy,cz; r)` = plain sphere, radius r NOT adjusted, centre given raw (not centred). `cen(y,x,z)` = getCenteredAt: centre shifted +0.5 on x and z when G is even.
- `o(cen(y,x,z); r; w,h; p)` = ring (generateAdjustedCircle): radius r NOT adjusted, width w (ring thickness), height h, chance p per cell (a random draw per cell visited).
- `Br(y0; sY, sXZ; R; n; p)` = generateBranches: start at height y0, spreadY sY, spreadXZ sXZ, radius R, count n, chance p (default 1.0). Returns branch ends (x,y,z) that were placed.
- `S(p, m)` = generateSupportStems: chance p, max height fraction m.
- `V(p)` = vine chance p on each trunk cell (addVines: four neighbour tries, W, E, N, S in that order).
- `P` = trunk pods (generatePods) run when the trunk call runs and tree.allowsFruitBlocks() is true.
- `m` after a layer name = a float computed in the row (for example `m=H/6.0`). `floor(x)` on a divide of ints is integer division.
- Every `c` call inherits the girth; a ring or sphere never does.

### Tree Shapes: species map

35 constants in TreeDefinition map to one generator each (constant line -> return line -> class). Group is the
shape family (see the five group headings).

| Species constant (line) | Class | Group |
|---|---|---|
| Oak (78) | WorldGenOak | columns |
| DarkOak (110) | WorldGenDarkOak | columns |
| Birch (142) | WorldGenBirch | columns |
| Lime (172) | WorldGenSilverLime | branch_rings |
| Walnut (195) | WorldGenWalnut | branch_rings |
| Chestnut (221) | WorldGenChestnut | branch_rings |
| Cherry (249) | WorldGenCherry | branch_rings |
| Lemon (275) | WorldGenLemon | spheres |
| Plum (299) | WorldGenPlum | spheres |
| Maple (323) | WorldGenMaple | branch_heavy |
| Spruce (346) | WorldGenSpruce | branch_rings |
| Larch (377) | WorldGenLarch | columns |
| Pine (400) | WorldGenPine | branch_heavy |
| Sequioa (422) | WorldGenSequoia | supported |
| Gigant (448) | WorldGenGiganteum | supported |
| Jungle (480) | WorldGenJungle | supported |
| Teak (512) | WorldGenTeak | branch_rings |
| Ipe (533) | WorldGenIpe | branch_heavy |
| Kapok (556) | WorldGenKapok | supported |
| Ebony (579) | WorldGenEbony | spheres |
| Zebrawood (603) | WorldGenZebrawood | supported |
| Mahogony (627) | WorldGenMahogany | supported |
| AcaciaVanilla (653) | WorldGenAcaciaVanilla | columns |
| Acacia (682) | WorldGenAcacia | branch_heavy |
| Padauk (703) | WorldGenPadauk | branch_heavy |
| Balsa (725) | WorldGenBalsa | columns |
| Cocobolo (748) | WorldGenCocobolo | branch_rings |
| Wenge (769) | WorldGenWenge | branch_rings |
| Baobab (791) | WorldGenBaobab | spheres |
| Mahoe (825) | WorldGenMahoe | branch_heavy |
| Willow (848) | WorldGenWillow | supported |
| Sipiri (873) | WorldGenGreenheart (return line 876) | spheres |
| Papaya (897) | WorldGenPapaya | spheres |
| Date (921) | WorldGenDate | columns |
| Poplar (946) | WorldGenPoplar | columns |

Note: the Sipiri constant returns WorldGenGreenheart. No other constant returns it. Keep the Java mapping as it is.
Groups: columns 8, spheres 6, branch_rings 8, supported 7, branch_heavy 6 = 35.

### Tree Shapes: base

**Entry.** `WorldGenArboriculture.generate(world,x,y,z,forced)`: (1) spawnPods = tree.allowsFruitBlocks(); (2) leaf =
TreeBlockTypeLeaf(owner of the TileTreeContainer at x,y,z, or null); (3) wood = TreeBlockTypeLog (facing UP);
(4) preGenerate (height, girth, start coords); (5) unless forced, if !canGrow -> return false (no tree; the RNG
for height was already drawn in step 4); (6) generate(world) (the species body). Returns true.

**Height and girth.** `WorldGenTree.preGenerate`: height = determineHeight(B, V):
base = B + rand(V); height = round(base * tree.getHeightModifier() * treekeeping.getHeightModifier(genome, 1.0)),
clamped to [4, 80]. `getHeightModifier()` = genome HEIGHT allele float (Tree.java 185). Treekeeping base returns 1.0
(TreekeepingMode 41); other modes are not read here. girth = genome GIRTH integer (Tree.getGirth, no RNG).
`modifyByHeight(val, min, max)` = clamp(round(val * heightMod * treekeep), min, max); only Baobab uses it.

**Growth gate (canGrow).** Tree.canGrow -> GrowthProvider.canGrow: (a) hasRoom: off = (G-1)/2; every cell with
x in [x-off, x+G-2off), y in [y+1, y+H+2), z in [z+off, z+G) must be air or BlockUtil.isReplaceableBlock;
(b) growth condition is not HOSTILE; (c) hasSufficientSaplings (not read). Forced growth skips the gate.

**Replaceable blocks (BlockUtil.isReplaceableBlock).** vine, tallgrass, deadbush, snow layer, or any block whose
material is flagged replaceable (the vanilla Material.isReplaceable set, which includes air-like and plant
materials; not enumerated here).

**Replace modes (addBlock, WorldGenArboriculture 238).** Position is local + (startX, startY, startZ).
- ALL: always placed, overwriting.
- SOFT: placed when the target is air or replaceable.
- NONE: placed only when the target is air (world.isAirBlock).
A refused block returns false. Callers with `break` stop on false (branch growth stops, the branch end is not recorded).

**Placement of blocks.** Wood: TreeBlockTypeLog.setBlock -> tree.setLogBlock(facing): the species' log (fireproof
gene picks the fireproof log) with the facing bits; a species with no wood type places vanilla wood with meta
+8 for N/S facing or +4 for E/W facing (TreeDefinition 1035). Leaves: tree.setLeaves -> TreeDefinition.setLeaves
(1066): place the leaves block (meta 0, flag 3), then set owner, decorative flag, and the Tree(genome) on the leaf
tile; if the leaf tile is missing or the block is not leaves, remove it. Vines: vanilla vine with meta N=1,
S=4, W=8, E=2, placed with NONE (only into air). Pods: tree.trySpawnFruitBlock(x,y,z) only when the target is
air or replaceable; it does nothing unless the fruit provider is suitable (Tree.java 228).

**Direction enum** (WorldGenArboriculture 286): order NORTH, SOUTH, WEST, EAST. getRandom = values()[rand(4)].
getRandomOther(dir) = the three others in enum order, pick index rand(3).

**Trunk: generateTreeTrunk(world, height, girth, yStart=0, vinesChance, leanDir, leanAmount).** Returns tops.
- leanStartY = floor(height * 0.33) (float times int, truncated).
- off = (girth-1)/2 (int division). prevX = prevZ = 0 (carried across all iterations; a quirk, keep it).
- Loops: x in [0,girth), z in [0,girth), y in [yStart, height), in that nesting order.
- lean(y) = 0 if y < leanStartY, else leanAmount * (y - leanStartY) / (height - leanStartY).
- xo = floor(leanDir.dx * lean - off), zo = floor(leanDir.dz * lean - off) (leanDir UNKNOWN has dx=dz=0).
- If (xo, zo) differs from the previous (prevX, prevZ): store it; if y > 0, place a wood step at (x+xo, y-1, z+zo)
  with facing leanDir, ALL; reset facing UP.
- Place wood at (x+xo, y, z+zo), ALL. addVines(x+xo, y, z+zo, vinesChance). If y+1 == height, add the top (x+xo, y, z+zo).
- After all loops: if spawnPods (the species allows fruit), generatePods(height, girth).
- Vines: when vinesChance <= 0, none. Otherwise each of W, E, N, S is tried with the chance, in that order.

**Pods: generatePods(height, girth).** For y in [3, height), x in [0,girth), z in [0,girth): only cells with x == 0 or
z == 0 (the x >= girth and z >= girth tests never fire). For each such cell try (x+1,y,z), (x-1,y,z), (x,y,z+1), (x,y,z-1),
offset by start, each through: if target is air or replaceable, tree.trySpawnFruitBlock.

**Support stems: generateSupportStems(height, girth, chance, maxH).** off = ceil(G/2.0); max = floor(G/2.0) + off;
if G even, max += 1. For x in [-off, max), z in [-off, max): skip the four corners (x==-off&&z==-off, x==max&&z==max,
x==-off&&z==max, x==max&&z==-off). For each other cell: stemHeight = rand(round(height * maxH)) (drawn BEFORE the
chance draw); if rf < chance, wood at (x, i, z) with SOFT for i in [0, stemHeight).

**Branches: generateBranches(startY, xo, zo, sY, sXZ, radius, count, chance=1.0).** radius < 1 -> 1. Returns ends.
For each direction in enum order N, S, W, E (wood facing = that direction): for i in [0,count): if !(rf > chance):
y=startY, x=xo, z=zo; for r in [0,radius): if rf < sY: y++ (wood facing is the previous one); else if rf < sXZ: a sideways
jitter: for N/S directions (dx==0) x += (rb ? +1 : -1), facing EAST; for E/W (dz==0) z += (rb ? +1 : -1), facing SOUTH;
else: x += dx, z += dz, facing = direction. Then addWood(x,y,z,SOFT); if it fails, break (end not recorded); else record end.

**Cylinders and spheres (WorldGenBase).**
- generateCylinder(centre, r, h, block, replace): cells x in [(int)(cx-r), (int)(cx-r)+(2r+1)), y in [cy, cy+h), z the same as x.
  A cell is placed when the 3D distance to (cx, y, cz) is <= r + 0.01. Facing is set per cell (EAST if x is the largest
  offset, SOUTH if z, else UP); only wood uses it.
- generateSphere(centre, int r, block, replace): cube of side 2r+1 starting at (cx-r, cy-r, cz-r); placed when the
  3D distance to the centre is <= r + 0.01.
- generateCircle(centre, r, w, h, block, chance, replace): the same square footprint over h layers; each cell draws
  rf first (skipped when rf > chance); placed when r - w - 0.01 < distance(xz) <= r + 0.01 (the ring of thickness w).
- generateAdjustedCylinder (WorldGenTree 39-52): centre = getCenteredAt(y, xo, zo); radius passed to generateCylinder
  is r + G. The 5-argument form uses SOFT; the 6-argument form uses the replace given; the 8-argument form has xo,zo.
- generateAdjustedCircle (WorldGenTree 54): centre = getCenteredAt; radius NOT adjusted.
- getCenteredAt(y, xo, zo): c = 0.5 when G even, else 0.0; centre = (c+xo, y, c+zo).

**Base generate (WorldGenTree.generate, used by Oak, DarkOak, Birch, AcaciaVanilla).** Trunk T(H, G), then
c H+1:0.0 N; c H:0.5 N; c H-1:1.9 N; c H-2:1.9 N. Pods via the trunk.

**Leaves are placed in the order each species writes them.** Every call above is in the order of the Java; see the
group headings. Branch ends often receive their own cylinder or ring after the branch call returns.

### Tree Shapes: columns

Oak, DarkOak, Birch, AcaciaVanilla, Poplar, Date, Larch, Balsa. Each row: height, trunk, leaf calls in order,
branches, extras. All radii adjusted (+G) as noted by `c`.

| Species | Height H | Trunk | Leaves, in order | Branches / vines / pods |
|---|---|---|---|---|
| Oak | 5+r(2) (vanilla base) | T(H,G) v=0 | c H+1:0.0 N; c H:0.5 N; c H-1:1.9 N; c H-2:1.9 N | none; P |
| DarkOak | 5+r(2) | as Oak (inherits WorldGenTree.generate) | as Oak | none; P |
| Birch | 5+r(2) | as Oak | as Oak | none; P |
| AcaciaVanilla | 5+r(2) | as Oak | as Oak | none; P |
| Poplar | 8+r(3) | T(H,G) v=0 | y = H+1 down to y = G (while y > G-1): c y:(G-1)/2 S | none; P |
| Date | 6+r(2) | T(H,G) v=0 | c H+1:2m S; c H:0.5m S; c H-1:0.0 S, with m = H/6.0 (float) | none; P |
| Larch | 6+r(5) | T(H,G) v=0 | c H+1:0.0 S; c H:sm S; then with y starting H-1 while y > 2: c y:2sm S, c y-1:sm S, repeat; sm = max(H/8 int, 1) | none; P |
| Balsa | 6+r(6) | T(H,G) v=0 | addLeaf(0,H,0) N (single block, no radius); c H-1:(G-1)/2 S; if H > 10: c H-2:(G-1)/2 S; then c y:(G-1)/2 S for y from (H-4 if H>10 else H-3) down to y = 7 | none; P |

Notes: Balsa's radius term (G-1)/2 is a float; Poplar's is too. Larch's `H/8` is integer division before max with 1.0.
Date's `2m`, `0.5m` use the float m.

### Tree Shapes: spheres

Lemon, Plum, Papaya, Ebony, Baobab, Greenheart (sipiri constant). Sphere crowns with a trunk, a sphere count
scaled by height, or a trunk that is replaced by many columns (Ebony).

| Species | Height H | Trunk | Leaves, in order | Branches / extras |
|---|---|---|---|---|
| Lemon | 6+r(3) | T(H,G) v=0 | yc = H-G if > 2 else 3; k(cen(yc,0,0); R) N with R = min(4, round((2+rand(G)) * H/4.0)) | P |
| Plum | 6+r(3) | as Lemon (identical code) | as Lemon | P |
| Papaya | 7+r(2) | T(H,G) v=0 | branches first: Br(H; 0.15, 0.25; R=H/4 (int); n1; p0.25), each end c end:1.0 N; then yc = H-G if > 3 else 4; k(cen(yc,0,0); round((2+rand(G)) * H/8.0)) N | P |
| Greenheart (Sipiri) | 10+r(8) | T(H,G) v=0.4; then S(0.5, 0.2) | c H+1:0.0 S; c H:0.5 S; c H-1:1.5 S; c H-2:1.9 S; c H-3:1.9 S; c H-4:1.5 S; c H-5:0.5 S. Then H/4 times: h = 10+rand(H-10) (if rb and h < H/2: h = H/2 + rand(H/2)); k((rand(3)-1, h, rand(3)-1); 1+rand(1)) N | P. H-10 must be > 0: H <= 10 throws in Java (see open) |
| Ebony | 10+r(4) | per cell (x,z) of the G square, x,z from -off with off=(G-1)/2: if rf < 0.6: wood ALL at (x,i,z) for i in [0,H), break when i > H/2 and rf < 0.1*(10/H) (int division); else clear (air) at (x,0,z). If no column was placed: T(H, G=1, v=0.6) fallback | 2H times: h = 2G+rand(H-G) (if rb and h < H/2: H/2+rand(H/2)); k((-G+rand(2G), h, -G+rand(2G)); 1+rand(G)) N | P only in the fallback trunk |
| Baobab | 6+r(6) | T(H-1, G) v=0; wood top: if rf < 0.3: cylinder (0,H-1,0) radius G, height 1, wood S; else if rb: radius G-1 S | branches first: Br(H; 0, 0.5; 4; n6), each end c end:0.0 N with h=2 (radius G); then c H+1:2.0 S; c H:1.5 S; c H-1:1.0 S; then H/2 times: h = H-1+rand(4) (if rb and h < H/2: H/2+rand(H/2)); k((-G+rand(2G), h, -G+rand(2G)); 1+(G>1 ? rand(G-1) : 0)) N; then H/4 times: delim = modifyByHeight(6,0,H); h = delim + (delim<H ? rand(H-delim) : 0); if rb and h < H/2: H/2+rand(H/2); k((-1+rand(3), h, -1+rand(3)); 1+rand(2)) N | P (trunk) |

Ebony's trunk cells are ALL (overwrite). The clear is air only. Ebony's H*2 sphere loop uses H-G; if G >= H the Java throws.

### Tree Shapes: branch_rings

Cherry, Spruce, Chestnut, Lime (SilverLime), Teak, Walnut, Wenge, Cocobolo. Branches end in ring or disc layers.

| Species | Height H | Trunk | Leaves, in order | Branches / extras |
|---|---|---|---|---|
| Cherry | 4+r(4) | T(H,G) v=0 | c H+1:0.0 S; c H:1.0 S; ls = H-1; for bw = H/2 (int), while ls > 2, bw++: lr = min(4, bw); Br(ls; 0.2, 0.5; R=bw; n1); each end: o(cen(end.y, x, z); lr; w3, h2; p1.0) N; ls -= 2 | P |
| Spruce | 5+r(3) | T(H,G) v=0 | c H+1:0.0 S; c H:1.0 S; bw = H/4; ls = H-1; while ls > 2: lr = min(4,bw); Br(ls; 0.2, 0.5; R=bw; n1); each end: o(cen; lr; w3, h2; p1.0) S; then c ls:2.0 S; ls--; c ls:1.0 S; ls--; bw++ | P (the ring is SOFT, Cherry's is NONE) |
| Chestnut | 7+r(3) | T(H,G) v=0 | c H+1:0.0 S; c H:0.5 S; ls = H-1; while ls > 4: c ls:2.0 S, ls--; if rb: c ls:2.0 S, ls--; Br(ls; 0.5, 0.5; R=H/2 (int); n2); each end c end:1.0 N h=2; then c ls:1.5 S | P |
| Lime (SilverLime) | 6+r(4) | T(H,G) v=0 | Br(3; 0.25, 0.1; R=round(H*0.25); n2; p0.5) first, each end c end:0.0 N h=1; then c H+1:0.0 S; then for y from H down to 2 with radius starting 1.0 and +0.25 per layer: c y:radius S | P |
| Teak | 6+r(3) | T(H,G) v=0 | lm = min(2, H/6.0); bw = H/3 (int); Br(H-3; 0.2, 0.5; R=bw; n1); each end o(cen(end.y, x, z); r=2.0 unadjusted; w=round(3*lm), h2; p1.0) N; then c H+1:0.0 S; c H:0.5*lm S; c H-1:1.9*lm S; c H-2:1.9*lm S; if rb: c H-3:1.9*lm S; then c ls:0.5*lm S with ls = H-3 (no rb) or H-4 (rb) | P |
| Walnut | 7+r(3) | T(H,G) v=0 | c H+1:0.0 S; c H:0.5 S; c H-1:1.5 S; c H-2:2.0 S; ls = H-3; bs = 2.0; while ls >= 3: lr = min(4, int bs); Br(ls; 0.2, 0.2; R=int bs; n1; p0.5); each end o(cen; lr; w2, h2; p1.0) S; ls--; bs += 0.25 | P |
| Wenge | 6+r(2) | T(H,G) v=0 | c H+1:0.0 S; c H:0.5 S; c H-1:1.5 S; c H-2:2.0 S; ls = H-3; bs = 3.0; while ls > 1: c ls:3.0 S; ls--; Br(ls; 0.2, 0.2; R=int bs; n2; p0.75); each end o(cen; 3.0 unadjusted; w3, h2; p1.0) S; ls--; bs += 0.5 | P |
| Cocobolo | 8+r(8) | T(H,G) v=0 | each top (x, H-1, z): addLeaf(x, H, z) N (single block); c H-1:1.0 S; if H > 10: c H-2:2.0 S, and the 0.0 layer is at H-3; else the 0.0 layer is at H-2. The 0.0 layer is c y:0.0 S (adjusted, h1). Then the diagonal loop: y starts at H-3 (H <= 10) or H-4 (H > 10) and runs down while y > 4: off = rb ? -1 : 1 (drawn each level); if y even: c(y; off,off; 2.0) N (8-arg, h1); else c(y; off,off; 0.0) N | P |

Cocobolo note: the layer walk is H-1 (r1.0) then (H>10: H-2 r2.0); then one 0.0 layer at H-2 (H<=10) or H-3 (H>10); the diagonal loop starts at the next level down and runs while y > 4. The row's loop start is H-3 (H<=10) or H-4 (H>10).

### Tree Shapes: supported

Kapok, Willow, Mahogany, Zebrawood, Sequoia, Giganteum, Jungle. Support stems and vines, with long branches.

| Species | Height H | Trunk | Leaves, in order | Branches / stems / extras |
|---|---|---|---|---|
| Kapok | 10+r(8) | T(H,G) v=0.6; S(0.8, 0.4) | c H+1:0.0 S; c H:0.5 S; c H-1:1.9 S; then one level at y = H-2: Br(H-2; 0.3, 0.25; R = round(G*2/1.5)+6; n6); each end c end.y+1:2.0 N h=2 | H/4 times: h=10+rand(max(1,H-10)) (if rb and h < H/2: H/2+rand(H/2)); k((-1+rand(3), h, -1+rand(3)); 1+rand(1)) N; P |
| Willow | 5+r(2) | T(H,G) v=0.8; S(0.2, 0.2) | c H+1:0.0 S; c H:1.5 S; c H-1:2.5 S; c H-2:3.0 S; c H-3:3.0 S; then for y from H-4 down to 3 (while y > 2): if (y-3) % 6 == 0: Br(y; 0,0; 2; n1) (ends discarded); then o((0,y,0); r4.0; w2, h1; p1.0) N (raw centre, unadjusted); after the loop: o((0,2,0); 4.0; w1,h1) N, o((0,1,0); 4.0; w1,h1) N, o((0,0,0); 4.0; w1,h1; p0.4) N | P |
| Mahogany | 12+r(6) | T(H,G) v=0.6; S(0.4, 0.4) | Br for y in {H-4, H-3}: Br(y; 0.15, 0.25; R=2; n1; p0.25), each end c end:2.0 N h=2; then c H+1:0.0 S; c H:1.5 S; c H-1:2.0 S; c H-2:3.0 S; c H-3:3.0 S; c H-4:2.0 S | P |
| Zebrawood | 8+r(8) | T(H,G) v=0; S(0.8, 0.3) | Br(H-4; 0.0, 0.25; R=3; n2; p0.75); each end c end:1.0 N h=2; then c H+1:0.0 S; c H:0.5 S; c H-1:1.9 S; c H-2:2.5 S; c H-3:2.5 S; c H-4:1.9 S; then H/4 times: h=10+rand(max(1,H-10)) (if rb and h<H/2: H/2+rand(H/2)); k((-1+rand(3), h, -1+rand(3)); 1) N | P |
| Sequoia | 20+r(5) | T(H,G) v=0; S(0.4, 0.4) | topHeight = H/3 + rand(H/6) (int divisions). For y in [topHeight, H): len = min(4, (H-y)/2 int); Br(y; 0.05, 0.25; len; n1; p0.5); each end c end:1.0 N h=1. Then c H+2:0.0 S; c H+1:1.0 S; c H:1.0 S; c y:1.0 S for y from H-1 down to topHeight+1; c topHeight:0.0 S | P |
| Giganteum | 35+r(15) | as Sequoia (inherits; ctor base 35 var 15) | as Sequoia | as Sequoia |
| Jungle | 5+r(2) (vanilla base) | if G >= 2: H = int(H*1.5), v=0.8; else v=0. T(H,G) with that v | if H > 10: for y = 6; y < H-2; y += rand(4): Br(y; 0.5, 0.0; 2; n1; p0.25); each end c end:0.0 N h=1. Then with m = H/7.0: c H+1:0.0 S; c H:0.5m S; c H-1:1.9m S; c H-2:1.9m S | P (trunk). H is not clamped after the x1.5 |

Mahogany branches are placed before the leaf layers. Kapok's branch radius uses G*2/1.5 with the level H-2 (only one level).
Sequoia branch lengths use int division: (H-y)/2 after Math.round on an int.

### Tree Shapes: branch_heavy

Maple, Pine, Ipe, Acacia, Padauk, Mahoe. Long branch sets, or a lean trunk with a second trunk.

| Species | Height H | Trunk | Leaves, in order | Branches / extras |
|---|---|---|---|---|
| Maple | 7+r(5) | T(H,G) v=0 | branches first: for y in [2, H-2): Br(y; 0.15, 0.25; R=round((H-y)*0.25); n1; p0.25), each end c end:2.0 N h=2; then dc = 1.0/H; c H+1:0.0 S; c H:1.0 S; while y > 1: c y:3*dc*k S; c y-1:2*dc*k S; k += 2 (k starts at 2) | P |
| Pine | 6+r(4) | T(H,G) v=0 | branches first: for y in [2, H-2): Br(y; 0.05, 0.1; R=round((H-y)*0.25); n1; p0.25), each end c end:2.0 N h=1; then dc = 1.25/H; c H+1:0.0 S; c H:1.0 S; while y > 1: c y:3*dc*k S; c y-1:2*dc*k S; k += 2 (k starts at 2) | P |
| Ipe | 6+r(4) | T(H,G) v=0 | ag = G*0.65 (float). c H+1:0.0 S; c H:0.2*ag S; c H-1:0.2*ag S; then for y = H-2 down by 2 while y > 2: radius = round(ag*(H-y)/1.5); Br(y; 0.25, 0.25; radius; n2) (ends collected); after the loop, each end c end:2.0 N h=2 | P |
| Acacia | 5+r(2) (base) | lean: d = random Direction; la = H/4.0; T(H,G) v=0 lean=d:la; if H > 5 and rb: d2 = random other than d; T(round(H*0.66), G) v=0 lean=d2:la; tops from both | for each top (x,y,z): yo = y+1; cm = (1.5H - yo + 2)/4.0; ct = max(1, round(yo/10.0)); c yo:cm N h=1; then yo -= 1; cw = rb ? 3.0 : 2.5; Br(yo-ct; 0, 0.1; R=round(cm*cw - 4.0); n2) (chance 1). Then each branch end (x,ye,z): ct2 = max(1, round(ye/10.0)); cm2 = (1.5H - ye + 2)/4.0; cw2 = rb ? 1.0 : 1.5; c (ye - ct2 + 1):(cm2*cw2) N h=ct2 | P (per trunk) |
| Padauk | 6+r(6) | T(H,G) v=0 | c H+1:0.0 S; c H:1.5 S; c H-1:3.0 S; then ct = rand(3)+1; ls = H-2; while ls > 3 and count < ct: c ls:4.5 S; ls--; count++; then for i in [0, 4G): if rb: side = ±1, len = nextInt(4), dir = N or E, all from new Random() (unseeded in Java); bs = ls (after decrement); for j in 1..len: if j == len and rb: bs++; wood ALL at (0,bs,j*side) for N or (j*side,bs,0) for E | P |
| Mahoe | 6+r(3) | T(H,G) v=0 | branches first: for y in [2, H-1): Br(y; 0.15, 0.25; R=round((H-y)*0.75); n1; p0.25), each end c end:2.0 N h=2; then yc = H-G if > 3 else 4; k(cen(yc,0,0); 3+rand(G)) N | P |

Padauk's side and direction draw from an unseeded Random; the port should use the world RNG (state in the outline,
the output is not reproducible in the original either).

### Tree Shapes: world generation

Not found in this decompile, for trees. Facts from the Java:
- `forustry.core.worldgen.WorldGenerator` generates apatite, copper and tin ore only (WorldGenerator 39-72). It has no tree decorator.
- `IWorldGenInterface.getTreeGenerators(String)` is declared in the API (forustry/api/world) and has no implementer in this source.
- Callers of `ITree.getTreeGenerator(world,x,y,z,bonemealed)`: TileSapling line 49 and 70 (sapling growth, passes `true` on one path
  and the bonemeal flag on the other), and the TreeGenHelper command (line 23, bonemealed = true). So trees are placed by saplings
  growing, not by biome chance.
- Tree.getTreeGenerator (124) = genome primary species -> getGenerator().getWorldGenerator(tree). The species generator is the class above.
- Growth gate: GrowthProvider.canGrow (see base). The sapling tick chance and TileSapling flow are in the tree_growth slice; not read here.

So the "decorator" is the sapling tick plus canGrow. No biome list or chance is in this part.

### Tree Shapes: placement notes for builders

- Leaves always go through TreeDefinition.setLeaves (tile owner and genome); a builder must keep the owner on every leaf.
- Replace modes decide where the tree may overwrite. Trunk and Ebony columns are ALL; most canopy is N or S (see the rows).
- Every `c` in a row adds G to the radius. Writing the radius without G is the most likely mistake.
- Calls with `ring` or `sphere` (`k`) do not add G. Calls marked `cen()` use the half-girth centre for even G.

### workbenches

# Forustry slice: workbenches (worktable, analyzer, escritoire, circuit boards, soldering iron)

Source: assets/decompiled/forestry_1.7.10-4.2.16.64 (NEW). Read: TileWorktable, RecipeMemory, MemorizedRecipe,
ContainerWorktable, GuiWorktable, InventoryWorktable, InventoryGhostCrafting, InventoryCraftingForustry, MemorizedRecipeSlot,
ClearWorktable, TileAnalyzer, ContainerAnalyzer, GuiAnalyzer, TileEscritoire, ContainerEscritoire, GuiEscritoire,
EscritoireGame, EscritoireGameBoard, EscritoireGameToken, EscritoireTextSource, GameTokenWidget, ProbeButton, Circuit,
CircuitBoard, CircuitRegistry, CircuitLayout, CircuitRecipe, CircuitLibrary, CircuitId, ISocketable, ISpeedUpgradable,
ISolderingIron, ItemCircuitBoard, EnumCircuitBoardType, SolderManager, ContainerSolderingIron, GuiSolderingIron,
ItemInventorySolderingIron (lines 1-160), TileCentrifuge#setSocket.

Not read (outside this slice's files, named where it matters): InventoryEscritoire (slot filters and the caller of
EscritoireGame.initialize), InventoryAnalyzer (slot filters), TilePowered, ContainerItemInventory, ItemInventory base,
ItemSolderingIron, SlotCraftMatrix, SlotCrafter, FluidHelper.drainContainers, TankWidget, GuiForustryTitled, CircuitSocketType
(enum values), the engine circuit classes (engines slice), species.getResearchBounty / getResearchSuitability (genetics slice).

## Workbench blocks at a glance
| id | block | tile | Java |
|---|---|---|---|
| worktable | BlockFactoryPlainType meta 2 | TileWorktable | forustry.factory.tiles |
| analyzer | BlockCoreType meta 0 | TileAnalyzer (extends TilePowered) | forustry.core.tiles |
| escritoire | BlockCoreType meta 1 | TileEscritoire (extends TileBase) | forustry.core.tiles |

Block shape, facing and placement box: not found in the classes read (MachineDefinition not in this slice).

### Workbenches: Worktable
- TileWorktable extends TileBase implements ICrafterWorktable; name "worktable". Two inventories:
  - Internal storage: InventoryWorktable, 18 slots (0..17), canSlotAccept 0..17 only. This is the only storage the craft uses.
  - Ghost grid: InventoryGhostCrafting(this, 10): slots 0..8 are the 3x3 craft grid (not real items: the stacks are copies
    set from the recipe), slot 9 is the result.
- Crafting from its own storage (not the player's inventory):
  - Container tick: if the grid changed, tile.setCurrentRecipe(craftMatrix copy). Recipe = RecipeUtil.findMatchingRecipes(grid, world).
    No match: currentRecipe null. Match: keep the current recipe when its output list contains the same output and the grid
    stacks are identical (ItemStackUtil.equalSets); else a new MemorizedRecipe(grid, outputs).
  - canTakeStack(9) (result slot) only when canCraftCurrentRecipe: RecipeUtil.getCraftRecipe(recipe grid items, storage, world,
    output) != null. Other slots always takeable.
  - onCraftingStart(player): getCraftRecipe again against storage; null -> false. removeSets(storage, 1, recipe items, player,
    false, false, false); null -> false. Sets the ghost grid to the crafted matrix (the stacks that will be consumed).
  - onCraftingComplete(player): for each ghost grid stack: a container item (hasContainerItem) is replaced by its container
    item; a stack of more than 1 keeps 1 and the split off rest is the container. A container that is damaged past max fires
    PlayerDestroyItemEvent; otherwise tryAddStack into storage, else the player drops it. Server only: recipeMemory.memorizeRecipe(worldTime, currentRecipe).
- Result: getResult() = copy of currentRecipe output.
- Conflict: MemorizedRecipe.hasRecipeConflict = more than one output (ambiguous grid). Buttons appear in GUI while it is true.
  Prev (id 0, at x+76, y+56) sends request 100 -> decrementRecipe; next (id 1, at x+85, y+56) sends 101 -> incrementRecipe.
  Selection wraps: next past the last -> 0; prev below 0 -> size-1.
- Recipe memory widgets: see "Workbenches: Worktable recipe memory".
- Clear button (ClearWorktable, at x+66, y+19, 7x7, no draw) sends request primary -1: clearCraftMatrix (ghost grid to empty) then updateCraftMatrix.
- Tile sync: writeData/readData send ghost grid and memory. Save: see recipe memory section.

GUI (GuiWorktable, texture worktable2.png, field_147000_g = 218 high; width default):
- Internal storage slots: indices 0..17 at x 8+k*18, y 90+i*18 (rows at y 90 and y 108, k 0..8).
- Ghost grid: SlotCraftMatrix indices 0..8 at x 11+k*18, y 20+l*18 (3x3).
- Result: SlotCrafter index 9 at (77, 38).
- Memory: MemorizedRecipeSlot index 0..8 at x 110+x*18, y 20+y*18 (3x3 at x 110..146, y 20..56).
- Clear: ClearWorktable at (66, 19) 7x7.
- Conflict buttons (GuiBetterButton, LEFT_BUTTON_SMALL / RIGHT_BUTTON_SMALL): (76,56) and (85,56). Added only while
  hasRecipeConflict; removed when conflict clears.
- Player inventory: ContainerTile(tile, inv, 8, 136).
- No gauges, no energy, no fluid.

### Workbenches: Worktable recipe memory
- RecipeMemory: capacity 9 (LinkedList<MemorizedRecipe>), lastUpdate (world time of last change; not saved), blacklist of
  item classes (ItemMap only).
- MemorizedRecipe: its own 3x3 craft matrix (InventoryCraftingForustry), list of recipe outputs, selectedRecipe, lastUsed
  (world time), locked.
- memorizeRecipe(worldTime, recipe), server only, runs after each completed craft:
  1. Invalid (null, no output, ItemMap) -> nothing happens.
  2. lastUpdate = worldTime; recipe.lastUsed = worldTime.
  3. If the recipe has a conflict: removeRecipeConflicts (keep the selected output only).
  4. Existing memory with the same output (any output in its list matches, ItemStackUtil.containsItemStack): replace it in place
     with the new recipe; if the lock states differ, toggle the new one, so the lock stays.
  5. Else, if fewer than 9: append.
  6. Else replace the oldest unlocked (lowest lastUsed; ties go to the later entry); if all 9 are locked, nothing is stored.
- Recall: left click on memory slot i (request primary 0, secondary i): chooseRecipeMemory(i) sets currentRecipe to memory i and
  copies its matrix to the ghost grid; server then updateCraftMatrix and sends the update. Storage is not touched.
- Lock: right click on memory slot i (request primary 1, secondary i): toggleLock(worldTime, i). Sets the memory's tile lastUpdate
  so the container resends the memory list. Clicks on an empty memory slot send nothing (MemorizedRecipeSlot checks the output).
- Memory slot draws its output item (getRecipeDisplayOutput(i)); locked slots get the "slots/locked" icon at 16x16 over it.
- Save (tile NBT): the ghost grid (craftingDisplay.writeToNBT) and "RecipeMemory" list. Each entry: its matrix
  (InventoryUtil.writeToNBT), "LastUsed" long, "Locked" boolean, "SelectedRecipe" int. Outputs are NOT saved.
- Load and validate (TileWorktable.func_145829_t, the validate hook): every entry recalculates its outputs from its matrix
  (calculateRecipeOutput); selectedRecipe resets to 0 if out of range; an entry with a conflict collapses to the selected output;
  entries with no output or an ItemMap output are dropped.
- Sync: writeData/readData = the matrix, locked flag, output list and selectedRecipe for each entry.

### Workbenches: Analyzer
- TileAnalyzer extends TilePowered implements ISidedInventory, ILiquidTankTile, IFluidHandler, IItemStackDisplay. Name "analyzer".
  TilePowered constructor args: 800 and 5000 (which is the store is decided by TilePowered; see engines-powered-base).
- Slots (InventoryAnalyzer, filters not read; positions from ContainerAnalyzer):
  - 0 specimen working slot (SlotWorking at x 73, y 59).
  - 1 honey container slot (SlotFiltered at x 143, y 24). Every 20 ticks FluidHelper.drainContainers(tankManager, tile, 1) empties it into the tank.
  - 2..7 input, 3 rows of 2 (SlotFiltered at x 8 + k*18, y 28 + i*18; index 2 + i*2 + k).
  - 8..11 output, 2 rows of 2 (SlotOutput at x 134 + k*18, y 48 + i*18; index 8 + i*2 + k).
  - Player inventory at (8, 94).
- Tank: FilteredTank 10000 mB, accepts honey only (Fluids.HONEY). TankManager in NBT and in sync.
- Each tick, hasWork() first runs moveSpecimenToAnalyzeSlot: if slot 0 is empty, the first input slot holding an individual
  (AlleleManager.alleleRegistry.isIndividual) moves to slot 0 and the input slot is emptied. If Arboriculture is enabled and the
  stack is not a tree member, GeneticsUtil.convertSaplingToGeneticEquivalent is tried first. Then work time/energy are set:
  - Not analysed: 125 work steps, one every 5 ticks (about 625 ticks), 20320 energy in all.
  - Already analysed: 1 tick, 0 energy (it only moves to output).
- Work cycle (workCycle, when the time completes):
  1. Slot 0 empty -> false.
  2. Not analysed: if the tank cannot drain 100 mB -> false. Else drain 100 mB, specimen.analyze(), write the individual's NBT onto
     the stack. The honey is spent here, before the output check.
  3. tryAddStack(output 8..11, stack). Full -> false (the analysis is kept on the stack; no honey is spent again on retry).
  4. Clear slot 0, send the display packet, true.
- hasWork error states (EnumErrorCode):
  - NO_SPECIMEN: slot 0 empty after the move.
  - NO_RESOURCE_LIQUID: not analysed and the tank cannot drain 100 mB.
  - NO_SPACE_INVENTORY: no room in output for the specimen (tryAddStack dry run).
  Work runs only when all three are clear.
- Display: getIndividualOnDisplay = slot 0 on the server, the client copy on the client; the tile re-renders when the stack changes.
- Gauges (GuiAnalyzer, texture alyzer.png, field_147000_g = 176 high):
  - Progress meter: drawAnalyzeMeter at (x+64, y+30). Width 4, height h = inventory.getProgressScaled(46), grows up from y+46
    (drawn at y+46-h). Source sprite: x = 176 + rated.getLevelScaled(16), y = 60+46-h, where rated = EnumTankLevel.rateTankLevel(getProgressScaled(100)).
    Kind: progress of the work cycle.
  - Honey tank: TankWidget at (95, 24), tank index 0. Kind: store (honey, 10000 mB).
- Save (NBT): tank manager (honey). The specimen is slot 0 (inventory); specimenToAnalyze is rebuilt from slot 0 on load.
- No sides are set in this slice (ISidedInventory methods not read).

### Workbenches: Escritoire
- TileEscritoire extends TileBase implements ISidedInventory, ISlotPickupWatcher, IStreamableGui. Name "escritoire".
  Owns one EscritoireGame. Block meta 1 (BlockCoreType).
- Slots (ContainerEscritoire; filters in InventoryEscritoire, not read):
  - 0 specimen: SlotFiltered at (97, 67), stack limit 1, pickup watcher = tile. Taking it out calls game.reset().
  - 1..6 bounty output, 3 rows of 2: SlotOutput at x 177 + j*18, y 85 + i*18 (index 1 + i*2 + j).
  - 7..11 probe samples: SlotFiltered at (17, 49 + i*18), blocked texture "slots/blocked_2" when not used.
  - Player inventory at (34, 153).
- Probe button (ProbeButton, at (14, 16), 22x25): request primary -1 -> tile.probe().
- Tokens: 22 GameTokenWidget, index 0..21 at these (x, y), each 22x22, icon at +3:
  0 (115,51) 1 (115,77) 2 (94,90) 3 (73,77) 4 (73,51) 5 (94,38) 6 (115,25) 7 (136,38) 8 (136,64) 9 (136,90) 10 (115,103)
  11 (94,116) 12 (73,103) 13 (52,90) 14 (52,64) 15 (52,38) 16 (73,25) 17 (94,12) 18 (52,12) 19 (136,12) 20 (52,116) 21 (136,116).
  Click sends request primary = index (secondary 0) -> tile.choose(player, index).
  Requests are accepted only while the status is PLAYING.
- Level icons: floor(bounty/4)+1 copies of Items.field_151121_aF at x+170+i*8, y+7 (bounty 16 gives 5; bounty 1..3 gives 1).
- Text: "attempt" line = 16 - bounty; hint text from EscritoireTextSource.getText, split across 90 px at x+170 (see the game section).
- GUI: escritoire.png, 228 wide, 235 high. No gauges.
- Reward: on SUCCESS, species.getResearchBounty(world, profile, individual, bountyLevel) stacks go into bounty output slots 1..6
  (InventoryUtil.addStack(inv, stack, 1, 6, true)); the return value is not checked.
- Save (tile NBT): game.writeToNBT (see the game section). Sync: game.writeData through IStreamableGui (sent each time game.lastUpdate changes).

### Workbenches: Escritoire research game
Entry: a specimen (individual) in slot 0. EscritoireGame.initialize(specimen) starts the game only if the specimen is an
individual; the caller (InventoryEscritoire) is not read. On start: status PLAYING, bounty 16, lastUpdate = now.
- Board size: EscritoireGameBoard.getTokenCount(genome) = complexity(primary) + complexity(secondary); odd values rounded
  up to even (Math.round(n/2.0)*2); clamp to 6..22.
- Tokens: tokenCount/2 random templates from the primary species root (root.getRandomTemplate); each template's member stack
  (getMemberStack(token, 0)) is added twice; the list is then shuffled. The list is not cleared before adding (reset clears it).
- Token states (EscritoireGameToken.State, NBT ordinal): UNREVEALED (0), PROBED (1), SELECTED (2), MATCHED (3), FAILED (4).
  Visible = any state but UNREVEALED. Colour: primary species icon colour (0), tinted x0.7 when matched; hidden tokens are white.
  Overlays: SELECTED "errors/unknown", FAILED "errors/errored". Tooltip: stack name, or "gui.unknown" when hidden.
- Probe (EscritoireGame.probe, status PLAYING only; TileEscritoire.probe server only, needs the specimen and the first
  getSampleSize(5) sample slots filled):
  1. If bounty > 1: bounty -= 1 (every probe costs one level, even one that finds nothing; the floor is 1).
  2. hideProbedTokens: PROBED -> UNREVEALED.
  3. Samples = getSampleSize(5): 0 when EMPTY; else tokenCount/4, at least 2, at most 5 (slot count).
  4. For each sample i in 0..samples-1: take 1 item from slot 7+i (the sample is consumed). If the stack existed and
     rand < species.getResearchSuitability(sample): reveal one random UNREVEALED token (state PROBED).
  5. lastUpdate = now.
- Choose (EscritoireGame.choose, status PLAYING only; EscritoireGameBoard.choose):
  - Token already MATCHED or SELECTED: no change, status stays PLAYING.
  - No SELECTED token: this token becomes SELECTED; probed tokens are hidden again.
  - Selected token exists and ItemStack.areItemStacksEqual(selected, token): both MATCHED; probed tokens hidden; if every token
    is MATCHED -> SUCCESS.
  - Selected token exists and they differ: both FAILED -> FAILURE (game over).
- Status: EMPTY (no game), PLAYING, FAILURE, SUCCESS (NBT ordinal). FAILURE and SUCCESS block choose and probe. Only taking the
  specimen out (reset: bounty 16, board cleared, EMPTY) starts again.
- Reward (TileEscritoire.processTurnResult, on SUCCESS): see the escritoire section.
- Bounty level: 16 at start, one less per probe (minimum 1). The GUI shows 16 - bounty attempts.
- Hints (EscritoireTextSource.getNoteLevel): PLAYING with bounty >= 16 -> level1; 9..15 -> level2; 5..8 -> level3; <= 4 -> level4.
  FAILURE -> failure; SUCCESS -> success; EMPTY -> empty. The text is a random note from that level's list, redrawn when the level changes.
- Save (tile NBT, game.writeToNBT): "bountyLevel" int, "lastUpdate" long (overwritten with now on read), board: "TokenCount" int
  and, when > 0, "GameTokens" list of {Slot byte, state int, tokenStack}; "Status" int (ordinal). Sync: bountyLevel, board, status.

### Workbenches: Circuit boards
Circuit boards (the item) carry a layout and up to four circuits, one per soldering row. Circuit classes are in the engines
slice (Circuit base here: uid, requiresDiscovery, limit default 1 via setLimit; registered in ChipsetManager at construction;
UID "forustry.<uid>", name "circuit.<uid>", tooltip lines "circuit.<uid>.description.<n>" until a key is missing).
- Board types (EnumCircuitBoardType, item meta 0..3): BASIC sockets 1, ENHANCED 2, REFINED 3, INTRICATE 4. Colours:
  primary 1644825 for all; secondary BASIC 7196662, ENHANCED 13335602, REFINED 13224393, INTRICATE 14863211.
  Item: ItemCircuitBoard (multi-pass, has subtypes); unlocalised "item.for.circuitboard.<type>"; creative list: four blank boards.
- CircuitBoard NBT (per board, read on every getCircuitboard): "T" short type ordinal; "LY" string layout UID (only when a layout
  is set); "CA.I0".."CA.I3" string circuit UID for each non-null circuit (index = soldering row).
- Layout (CircuitLayout): UID "forustry.<uid>", name "circuit.layout.<uid>.name", usage "circuit.layout.<uid>.usage", and a
  socket type (CircuitSocketType; NONE for the DUMMY layout "dummy"). Default layout: "forustry.engine.tin" if registered, else the
  first registered, else DUMMY. Layout UIDs and socket types come from the engines and farm slices.
- Registry (CircuitRegistry): layouts and circuits by UID; isChipset = the item is the circuit board item; getCircuitboard(stack)
  = a CircuitBoard from its NBT or null when the stack has none (blank boards are null).
- Soldering recipe (CircuitRecipe via SolderManager.addRecipe(layout, resource, circuit)): match = same layout UID and
  ItemStack.func_77969_a (same item and damage; NBT ignored). getMatchingRecipe returns the first registered match.
  The resource is the electron tube (its stack size is what one circuit consumes).
- Socket on a machine (TileCentrifuge.setSocket is the pattern; ISocketable: getSocketCount, getSocket, setSocket, getSocketType):
  - Only a chipset or null is accepted.
  - Removing: if the old slot holds a board, its circuits get onRemoval(i, tile) (in index order); then the slot is set.
  - Inserting: the slot is set, then the board's circuits get onInsertion(i, tile).
  - onLoad(i, tile) and onTick(i, tile) are per circuit index from the machine (engines and farm slices). getSocketType = board's layout socket type.
  - The board's NBT is not changed by the machine.
- ISpeedUpgradable: applySpeedUpgrade(double, double). Interface only, used by machines (engines and farm slices).
- CircuitLibrary: a WorldSavedData per player ("CircuitLibrary_<name>") with empty load and save. Holds nothing.
- CircuitId: constants 1 ELECTRIC_CHOKE_I, 2 FIRE_DAMPENER_I, 3 ELECTRIC_EFFICIENCY_I, 4 ELECTRIC_BOOST_I, 5 ELECTRIC_BOOST_II. Not used in this slice.
- Tooltip (CircuitBoard.addTooltip): gold layout usage line, then each circuit's tooltip; more than 4 lines and not shift -> an italic "<...>" line instead.

### Workbenches: Soldering iron
- Item: ItemSolderingIron (id soldering_iron; class not read). Its GUI: ContainerSolderingIron, GuiSolderingIron (texture solder.png,
  176 wide, 205 high). Item inventory ItemInventorySolderingIron: 6 slots, stack limit 1, RevolvingList of all registered layouts
  (current starts at the default layout).
- Slots: 0 blank board (SlotFiltered, x 152, y 12); 1 finished board (SlotOutput, x 152, y 92); 2..5 electron tubes (SlotFiltered at
  x 12, y 32 + i*20; row i). Player inventory at (8, 123).
- Layout selection: button id 1 at (12, 10) (12x18, "<") -> regressLayout; button id 2 at (130, 10) (">") -> advanceLayout. The
  current layout's name is drawn centred at x 8..146, y 16. Layout changes are sent to the client (PacketGuiLayoutSelect).
- Rows (GuiSolderingIron, i in 0..3, rows at y 36 + 20*i, text at x+32): the matched circuit's name and "(limit)", or "(no effect)"
  when no recipe matches the tube. When the tube slot is empty and the layout's socket type is FARM, the farm direction name
  (FarmDirection values[i], localised "gui.solder.<name>") is drawn at x+17.
- Solder action (ItemInventorySolderingIron.onSlotClick), only when the layout is not DUMMY:
  1. Slot 0 holds a board with stack size <= 1, slot 1 is empty, and the board is a chipset with a valid meta.
  2. The number of matched circuits (getCircuits(false)) equals the type's sockets.
  3. getCircuits(true): for each row i (0..3) with a tube that matches and whose circuit count so far is below the circuit's
     limit (getCount by UID), consume the recipe's resource stack size from the tube and set circuits[i].
  4. Output: createCircuitboard(type, layout, circuits) in slot 1; slot 0 emptied.
  Note: the match count uses all four tube slots, so a board of one socket with tubes in rows 0 and 1 cannot solder.
- Error states (getErrorStates):
  - NO_CIRCUIT_LAYOUT: layout is DUMMY; or the tubes in the first `sockets` rows match but the total matched count is not `sockets`.
  - NO_CIRCUIT_BOARD: slot 0 empty.
  - CIRCUIT_MISMATCH: non-empty tubes in rows 0..sockets-1 are not `sockets` in number.
- Save: the item's inventory and layout (save path of ItemInventory not read; layout is held in the RevolvingList).
- Blank board NBT: none (plain stack of the type's meta).

### Workbenches: Open reads
- Layout save: whether the soldering iron keeps its current layout in its NBT is not read (ItemInventory base).
- InventoryEscritoire: slot filters for 0 and 7..11, and the caller of EscritoireGame.initialize (open).
- InventoryAnalyzer: slot filters for 0..11 (only the positions from ContainerAnalyzer are used here).
- ItemSolderingIron: its own onItemUse or drop behaviour (not read).
- CircuitBoard.readFromNBT: a missing layout calls getDefaultLayout() but does not assign the result, so the layout stays null
  (getSocketType would then fail). Recorded as a bug candidate, not changed here.
<!-- parts:end -->
