# BuildRust - Technical Specification & Recreation Guide

## 1. Overview & Version Target
* **Versions:** Two originals are ported. Direwolf20 3.x (`assets/direwolf20/mods/buildrust.jar`, decompiled to `assets/decompiled/buildrust`) wins wherever both have a feature. Tekkit 2.2.14 for Minecraft 1.2.5 (`assets/decompiled/buildrust-2.2.14-mcpc1.2.5-r8`, a server build with no GUI or texture classes) fills the gaps and is tagged in `buildrust.features.json`.
* **Packages:** Tekkit 2.2.14 has `buildrust/{core,energy,factory,transport,transport/pipes,builders}`. Direwolf20 3.x adds `buildrust/silicon` (lasers, assembly table, chipsets, gates, facades, pipe wires).
* **Authors:** SpaceToad, CovertJaguar, SirSengir, Krapht (from the original notes; the Tekkit log prints "Copyright (c) SpaceToad, 2011").
* **Licence:** not confirmed; no licence file was read from either archive.
* **Core Philosophy:** Industrial logistics through visible mechanical action, moving parts, piping networks, autonomous construction, and physical resource extraction powered by kinetic Minecraft Joules (MJ).

### 1.1 Systems
One line each, with the class that holds it:
* Core: `BuildRustCore` - config, gears, wrench, triggers and actions (D20), eternal spring, fake player.
* Energy: `BuildRustEnergy`, `Engine`, `EngineWood`, `EngineStone`, `EngineIron`, `TileEngine` - engines, oil and fuel.
* Factory: `BuildRustFactory`, `TileQuarry`, `TileMiningWell`, `TilePump`, `TileTank`, `TileRefinery`, `TileAutoWorkbench`, `BlockFrame`, `BlockHopper` (D20) - machines and frames.
* Transport: `BuildRustTransport`, `BlockGenericPipe`, `TileGenericPipe`, `PipeTransportItems`, `PipeTransportLiquids`, `PipeTransportPower`, `PipeLogic*` - pipes.
* Builders: `BuildRustBuilders`, `TileMarker`, `TileFiller`, `TileBuilder`, `TileTemplate` (2.2.14) / `TileArchitect` (D20), `FillerRegistry` - landmarks, filler, builder, architect, blueprints.
* Silicon (Direwolf20 only): `BuildRustSilicon`, `TileLaser`, `TileAssemblyTable`, `TileAssemblyAdvancedWorkbench` - lasers, assembly table, chipsets, gates, facades.

---

## 2. Core Systems & Mechanics

### 2.1 Energy System: Minecraft Joules (MJ)
* **Energy Unit:** 1 MJ (Minecraft Joule). Standard conversion: $1 \text{ MJ} \approx 2.5 \text{ EU}$ (IndustrialCraft) or $10 \text{ RF}$ (Thermal Rustpansion). [unchecked]
* **Engines** (`Engine` subclasses; numbers read from the Java, same in both versions):

| Engine | Block meta | Buffer (`maxEnergy`) | Max accepted per tick (`maxEnergyReceived`) | Explosion range (`explosionRange`) |
|---|---|---|---|---|
| Redstone (`EngineWood`) | 0 | 1000 | 50 | 1 |
| Stirling (`EngineStone`) | 1 | 10000 (extract 100) | 200 | 4 |
| Combustion (`EngineIron`) | 2 | 100000 (extract 500) | 2000 | 8 |

  Units are the internal energy values in the Java; how they map to the in-game MJ/t readout is not confirmed.
  1. **Redstone Engine (Wood):**
     * Fuel: redstone pulse or continuous redstone signal. [unchecked]
     * Explosion: small (range 1), so it can explode; it does not stay safe.
     * Purpose: powers Wooden Transport Pipes to extract single items; powers Pumps and Flood Gates slowly. [unchecked]
  2. **Stirling Engine (Stone)** (the language file's name, which the player sees; `addName` in the code says "Steam Engine"):
     * Fuel: solid combustibles (Coal, Charcoal, Wood) via `getItemBurnTime`.
     * Temperature stages (`Engine.EnergyStage`): Blue (warming up) $\rightarrow$ Green (optimal) $\rightarrow$ Yellow (hot) $\rightarrow$ Red (critical). [stage thresholds unchecked]
     * Hazard: explosion range 4 when it blows.
  3. **Combustion Engine (Iron):**
     * Fuel: iron engine fuels from `IronEngineFuel`. Tekkit 2.2.14: lava (20000 units, power 1), oil still (10000, power 2), Fuel (50000, power 5). Direwolf20 3.x: lava (power 1.0, 20000), oil (power 3.0, 20000), Fuel (power 6.0, 100000). Direwolf20 is the newer set and wins.
     * Coolant: Direwolf20 only, `IronEngineCoolant` water (1000 mB, rate 1.0). Tekkit 2.2.14 registers no coolant. [water consumption in the engine body unchecked]
     * Hazard: when fuelled and out of coolant the temperature rises to Red and the engine explodes with range 8. [the exact rise rule is unchecked]

### 2.2 Pipe Network Mechanics
Pipes operate on a 1-block grid, routing Items, Liquids, or Energy. Pipes are items placed into the single `pipe` block (`BlockGenericPipe`).

**Pipe variants that exist (corrected from the Java):**
* **Item Transport Pipes:** Wooden, Cobblestone, Stone, Iron, Golden, Diamond, Obsidian (both versions). Direwolf20 3.x adds Emerald, Void, Sandstone and the Cobblestone Structure pipe. Tekkit 2.2.14 has none of those four.
* **Waterproof (Liquid) Pipes:** Wooden, Cobblestone, Stone, Iron, Golden (both versions). Direwolf20 3.x adds Emerald, Void and Sandstone. Crafted from a Pipe Waterproof and an item pipe.
* **Conductive (Power) Pipes:** Wooden, Stone, Golden (both versions). Crafted from Redstone and an item pipe. Power pipe loss is controlled by `power.usePipeLoss` (D20 config).
* **Pipe Waterproof** is an item (`pipe_waterproof`), not a pipe. It is made from one cactus green dye. The old notes called it "Pipe Sealant" and said it was smelted; the Java does not smelt it.

**Mechanics** (carried over from the older notes; these were not re-read in the Java, and are marked [unchecked] where specific):
* **Wooden Pipe:** Extracts items from adjacent inventories. Needs an engine or Autarchic Gate power. Excluded blocks come from config (`woodenPipe.item.exclusion`, `woodenPipe.liquid.exclusion`). [power requirement unchecked]
* **Cobblestone Pipe:** Basic item conveyor. [connection rules unchecked]
* **Stone Pipe:** Standard item conveyor. [connection rules unchecked]
* **Iron Pipe:** Directional one-way flow with a toggled output face. [unchecked]
* **Golden Pipe:** Accelerates items when powered by Redstone. [unchecked]
* **Diamond Pipe:** Six-way sorting by filter slots (`PipeItemsDiamond`). [unchecked]
* **Obsidian Pipe:** Sucks up dropped item entities nearby; power raises the range. [unchecked]
* **Overflow / Dropping Behavior:** An item with no valid path, or one that reaches a full inventory, pops out onto the ground. A pipe holding more than `pipes.maxItems` (100) items explodes. [limit confirmed in `BuildRustTransport.preInitialize`]
* **Waterproof Fluid Pipes:** Move Water, Oil, Fuel and Lava measured in mB.
* **Conductive Pipes:** Carry MJ; wooden extracts MJ from engines. Capacity is limited by the power provider.

### 2.3 Pipe Gates & Logic (Assembly System; Direwolf20 3.x only)
* **Gates:** Mounted on pipes to add logic. Each gate has a material and a logic type. Materials: Iron, Gold, Diamond. Logic: AND and OR. There is also a plain Gate (meta 0). Autarchic gates are the same with a pulse action, so wooden pipes extract without an external redstone engine.
  * The old notes listed "Basic / Iron / Gold / Diamond Gate" with 1/2/4/8 slots. The Java has no slot-count classes in the registration; the counts are [unchecked].
* **Pipe Wires:** Red, Blue, Green, Yellow. Made in the assembly table (see 6.3).
* **Conditions and actions:** `BuildRustCore` registers triggers (machine active and inactive, inventory empty/contains/space/full, liquid container states, redstone input active and inactive, engine heat Blue/Green/Yellow/Red) and actions (redstone output, machine on, off, loop). [slot-level behaviour unchecked]

---

## 3. Machines & Heavy Industry

### 3.1 Quarry (`BlockQuarry`, `TileQuarry`)
* **Frame Construction:**
  * If 3 or 4 Landmarks are placed in a rectangle and activated, the Quarry uses their perimeter. The marks reach 64 blocks; the quarry itself only refuses an area under 3 across or of more chunks than its ticket holds.
  * If no landmarks are used, it takes an area of 11 x 11, 5 high, behind it.
  * Constructs an orange-and-black structural frame around the area using automated laser heads. [unchecked]
* **Excavation Mechanism:**
  * A gantry arm moves along X and Z, lowering a drill head down Y.
  * Mined blocks become item entities and are ejected into adjacent chests or transport pipes.
  * Drills until Bedrock is reached across the footprint. [unchecked]
* **Chunk loading:** Direwolf20 3.x keeps the quarry's chunk loaded (`QuarryChunkloadCallback`).
* **Energy:** holds 15000 MJ; 25 MJ a frame block, 60 MJ a block dug.

### 3.2 Mining Well (`BlockMiningWell`, `TileMiningWell`)
* **Operation:** 1-block footprint vertical borehole. Puts a Mining Pipe (`BlockPlainPipe`) in place of the first block below that isn't one, 25 MJ each, until it meets one it cannot change (bedrock, lava). What it mined goes to an inventory or pipe beside it, else on the ground.

### 3.3 Pump (`BlockPump`, `TilePump`)
* **Operation:** Deploys a flexible suction pipe down into liquid reservoirs (Lava or Water lakes, Oil deposits). Pumps out contiguous fluid source blocks and fills connected Waterproof Pipes. [unchecked]

### 3.4 Refinery (`BlockRefinery`, `TileRefinery`)
* **Multiblock Construction:** Built from Tanks and a Diamond Gear (see 7.2); the Java has no multiblock check in the registration.
* **Refining Process** (`RefineryRecipe`, read from `BuildRustEnergy.initialize`):
  * Tekkit 2.2.14: 1 oil $\rightarrow$ 1 fuel, `energy` 10, delay 1 tick.
  * Direwolf20 3.x: 1 mB of oil $\rightarrow$ 1 mB of fuel, `energy` 12, delay 1 tick.
  * The old notes said 2 buckets of oil make 1 bucket of fuel; the Java says a 1:1 recipe. Fuel gives more power per bucket in a Combustion Engine than oil (power 5 vs 2 in Tekkit, 6 vs 3 in Direwolf20).

### 3.5 Auto Workbench (`BlockAutoWorkbench`, `TileAutoWorkbench`)
* **Function:** nine slots that hold the recipe, and no store of materials: it takes them from the inventories beside it, and crafts when these have every one.

### 3.6 Assembly Table & Lasers (Direwolf20 3.x only)
* **Laser (`BlockLaser`, `TileLaser`):** Consumes MJ and fires a beam at nearby Assembly Tables. 4 MJ a tick to one table that has work.
* **Assembly Table (`BlockAssemblyTable`, `TileAssemblyTable`):**
  * Meta 0 is the Assembly Table; meta 1 is the Advanced Crafting Table (`TileAssemblyAdvancedWorkbench`).
  * Runs `AssemblyRecipe`s; each recipe has an energy cost (see 6.3).

### 3.7 Architect Table, Builder & Filler (`BlockArchitect`, `BlockBuilder`, `BlockFiller`, `BlockMarker`, `BlockTemplate`)
* **Landmarks (`BlockMarker`, `TileMarker`):** Blue laser beacons defining a 3D box. Direwolf20 3.x adds the Path Mark (`BlockPathMarker`, `TilePathMarker`).
* **Architect Table** (2.2.14 name: Template Drawing Table): scans the volume enclosed by landmarks and writes the blueprint to a Blueprint or Template item.
* **Builder (`TileBuilder`):** Consumes MJ and reads a Blueprint or Template; places blocks into the volume using materials from an adjacent chest. [unchecked]
* **Filler (`TileFiller`):** Runs the filler patterns (`FillerRegistry`): Fill All, Flattener, Remover, Fill Walls, Fill Pyramid, Fill Stairs. The Java does not list "Clear", "Box" or "Cylinder" as separate patterns. `filler.destroy` in config makes it destroy blocks instead of breaking them (D20).
* **Blueprint Library** (Direwolf20 3.x only): `BlockBlueprintLibrary` stores blueprints.

---

## 4. World Generation & Fluids
* **Crude Oil:** Generated by `OilPopulate` (2.2.14) as surface oil springs and subterranean reservoirs. [unchecked for biomes]
* **Eternal Spring** (Direwolf20 3.x only): `BlockSpring` with `SpringPopulate`. Config key `modifyWorld` turns world generation off.
* **Fluid properties:** Oil is viscous, slows entities and is flammable. [unchecked]
* **Fluid registration:** Oil still and oil flowing are two blocks; the still id must be the flowing id plus 1 (checked in `BuildRustEnergy.initialize`).

---

## 5. Hazards and Hooks
Plain words for what the mod needs from the engine; no API numbers.
* **Block entities with a per-tick update** for every machine, engine, pipe and builder.
* **Power consumer and producer** on the MJ grid (engines produce; machines and pipes consume or carry).
* **Item menus (GUI containers)** with slots for engines, Quarry, Auto Workbench, Refinery, Filler, Builder, Architect, Assembly Table and the Advanced Crafting Table. [GUI layouts are not in the server build; read from Direwolf20 later]
* **Fluid tanks per face** on Tank, Refinery and Pump, and fluid pipes per face.
* **Item pipes per face** with items moving on exact coordinates.
* **Bucket pickup and placement** for oil and fuel (`OilBucketHandler`, `TankBucketHandler`).
* **Block break and place events** attributed to a fake player (`FakePlayer`, config `blocks.placedby`).
* **World generation hook** for oil (2.2.14) and the eternal spring (Direwolf20 3.x).
* **Network sync** of machine state to the client (`TileBuildRust` synchronised tiles; `PacketTileUpdate`, `PacketPipeTransportContent`).
* **Chunk loading** for the Quarry (Direwolf20 3.x).
* **Hazards:** engine explosions (range 1, 4, 8 per engine); pipes that exceed `pipes.maxItems` explode; a fuelled iron engine without coolant overheats; oil is flammable.

---

## 6. Complete Registry

### 6.1 Blocks
Both versions unless tagged. Names are the English lang names from the Java (`addName`); ids follow the Java field names in snake case.
1. `buildrust:engine_wood` (Redstone Engine)
2. `buildrust:engine_stone` (Stirling Engine)
3. `buildrust:engine_iron` (Combustion Engine)
4. `buildrust:oil_still` (Oil)
5. `buildrust:oil_flowing` (Oil)
6. `buildrust:pipe` (Pipe; hosts every pipe item)
7. `buildrust:quarry` (Quarry)
8. `buildrust:mining_well` (Mining Well)
9. `buildrust:mining_pipe` (Mining Pipe)
10. `buildrust:auto_workbench` (Automatic Crafting Table)
11. `buildrust:frame` (Frame)
12. `buildrust:pump` (Pump)
13. `buildrust:tank` (Tank)
14. `buildrust:refinery` (Refinery)
15. `buildrust:marker` (Land Mark)
16. `buildrust:filler` (Filler)
17. `buildrust:builder` (Builder)
18. `buildrust:architect_table` (Architect Table; 2.2.14 name Template Drawing Table)
19. `buildrust:hopper` (Hopper; Direwolf20 3.x only, off when `hopper.disabled`)
20. `buildrust:path_marker` (Path Mark; Direwolf20 3.x only)
21. `buildrust:blueprint_library` (Blueprint Library; Direwolf20 3.x only)
22. `buildrust:laser` (Laser; Direwolf20 3.x only)
23. `buildrust:assembly_table` (Assembly Table, meta 1 Advanced Crafting Table; Direwolf20 3.x only)
24. `buildrust:eternal_spring` (Eternal Spring; Direwolf20 3.x only; name taken from the id)

Not in the registry (checked, not registered in either build): Flood Gate, Docking Station (created in the class but not registered in `initialize`), Pollution block (class only), Legacy pipe blocks (compatibility for old worlds in 2.2.14; left out).

### 6.2 Items
1. `buildrust:wrench` (Wrench)
2. `buildrust:wooden_gear`, `buildrust:stone_gear`, `buildrust:iron_gear`, `buildrust:gold_gear`, `buildrust:diamond_gear` (Wooden/Stone/Iron/Gold/Diamond Gear). Gears are BuildRust items in both versions; other mods may share them (see the contract check in 7).
3. `buildrust:pipe_waterproof` (Pipe Waterproof)
4. Item pipes: `pipe_items_wood`, `pipe_items_cobblestone`, `pipe_items_stone`, `pipe_items_iron`, `pipe_items_gold`, `pipe_items_diamond`, `pipe_items_obsidian` (both versions); `pipe_items_emerald`, `pipe_items_void`, `pipe_items_sandstone`, `pipe_structure_cobblestone` (Direwolf20 3.x only). Names are the Java names with "Transport Pipe" or "Structure Pipe".
5. Liquid pipes: `pipe_liquids_wood`, `pipe_liquids_cobblestone`, `pipe_liquids_stone`, `pipe_liquids_iron`, `pipe_liquids_gold` (both versions); `pipe_liquids_emerald`, `pipe_liquids_void`, `pipe_liquids_sandstone` (Direwolf20 3.x only).
6. Power pipes: `pipe_power_wood`, `pipe_power_stone`, `pipe_power_gold` (both versions).
7. `buildrust:fuel` (Fuel), `buildrust:bucket_oil` (Oil Bucket), `buildrust:bucket_fuel` (Fuel Bucket)
8. `buildrust:template` (Template; 2.2.14 name Blank Template), `buildrust:blueprint` (Blueprint; Direwolf20 3.x only)
9. Pipe wires: `pipe_wire_red`, `pipe_wire_blue`, `pipe_wire_green`, `pipe_wire_yellow` (Direwolf20 3.x only)
10. Chipsets (Direwolf20 3.x only): `redstone_chipset`, `iron_chipset`, `golden_chipset`, `diamond_chipset`, `pulsating_chipset`
11. Gates (Direwolf20 3.x only): `pipe_gate` (Gate), `pipe_gate_iron_and`, `pipe_gate_iron_or`, `pipe_gate_gold_and`, `pipe_gate_gold_or`, `pipe_gate_diamond_and`, `pipe_gate_diamond_or`; Autarchic: `pipe_gate_autarchic` and the six `pipe_gate_autarchic_*` matches.
12. `buildrust:pipe_facade` (Pipe Facade; Direwolf20 3.x only; name not in the code)

Not in the registry: Frame/Filler block items beyond their blocks, and Flood Gate.

### 6.3 Features (subsystems)
See `planning/mods/buildrust.features.json` (`features`): MJ power, engine heat, iron engine fuels, refinery recipe, the three pipe transports, extraction, gate logic, filler patterns, blueprints, assembly recipes, oil generation, quarry chunk loading, fake player.

---

## 7. Key Recipes & Math
Each recipe shows its ingredients from the Java `registerShapedRecipe`/`addCraftingRecipe` calls. `D20` = Direwolf20 3.x; `2.2.14` = Tekkit. Where a recipe is the same in both it is not repeated.

### 7.1 Basic Components
* **Wrench:** 3 Iron Ingot (two at the top corners, one at the bottom centre) + 1 Stone Gear in the centre.
* **Wooden Gear:** 4 Sticks in a ring.
* **Stone Gear:** 4 Cobblestone in a ring + 1 Wooden Gear in the centre.
* **Iron Gear:** 4 Iron Ingot in a ring + 1 Stone Gear. **Gold Gear:** 4 Gold Ingot + 1 Iron Gear. **Diamond Gear:** 4 Diamond + 1 Gold Gear.
* **Pipe Waterproof:** 1 cactus green dye (dye meta 2). Shapeless in D20; a one-cell shaped recipe in 2.2.14.
* **Item Pipes (8):** material + glass + material in a row. Materials: Wood planks, Cobblestone, Stone, Iron Ingot, Gold Ingot, Diamond, Obsidian; D20 also Emerald (emerald + glass + emerald). Void (D20): black dye + glass + redstone. Sandstone (D20): sandstone + glass + sandstone.
* **Liquid Pipe (1):** Pipe Waterproof above an item pipe of the same material.
* **Power Pipe (1):** Redstone Dust above an item pipe (Wood, Stone or Gold).
* **Landmark:** lapis lazuli dye (meta 4) above a Redstone Torch.
* **Template:** 8 Paper around 1 black dye (centre). **Blueprint (D20):** 8 Paper + 1 lapis dye.
* **Pipe Wire (D20, 8 wires, assembly 500):** dye (red meta 1, blue meta 4, green meta 2, yellow meta 11) + Redstone Dust + Iron Ingot.

### 7.2 Machines & Engines
* **Redstone Engine:** 3 Wood Planks (oredict plankWood) in the top row, 1 Glass, 2 Wooden Gears, 1 Piston.
* **Stirling Engine:** 3 Cobblestone, 1 Glass, 2 Stone Gears, 1 Piston.
* **Combustion Engine:** 3 Iron Ingot, 1 Glass, 2 Iron Gears, 1 Piston.
* **Mining Well:** 6 Iron Ingot on the outer cells, 1 Iron Gear in the centre, 1 Redstone Dust top middle, 1 Iron Pickaxe bottom middle.
* **Quarry:** 3 Iron Gear + 2 Gold Gear + 2 Diamond Gear + 1 Redstone Dust + 1 Diamond Pickaxe (layout: iron, redstone, iron / gold, iron, gold / diamond, diamond pickaxe, diamond).
* **Automatic Crafting Table:** 4 Wooden Gears around a Crafting Table.
* **Tank:** 8 Glass in a ring.
* **Pump:** Tank above a Mining Well (both versions). D20 without mining enabled: 4 Iron Ingot, 1 Redstone Dust, 1 Tank, 2 Iron Gear, 1 Gold Liquid Pipe.
* **Refinery:** 2 Redstone Torches on the top row's sides, 3 Tanks (one above the centre, two bottom corners), 1 Diamond Gear bottom centre.
* **Hopper (D20):** 5 Iron Ingot, 1 Chest, 1 Stone Gear.
* **Filler:** 2 black dye (top corners), 1 Landmark (top centre), 2 yellow dye (middle corners), 1 Crafting Table (middle centre), 2 Gold Gear (bottom corners), 1 Chest (bottom centre). Builder: same with 2 Diamond Gear.
* **Architect Table (2.2.14 Template Drawing Table):** the Builder pattern with a Template item in place of the Chest on the bottom row.
* **Blueprint Library (D20):** 8 Blueprints around a Bookshelf centre.
* **Laser (D20):** 2 Obsidian, 5 Redstone Dust, 2 Diamond. Shape: obsidian/redstone/redstone, diamond/diamond/redstone, obsidian/redstone/redstone.
* **Assembly Table (D20):** 6 Obsidian, 1 Redstone Dust, 1 Diamond, 1 Diamond Gear.
* **Advanced Crafting Table (D20, meta 1):** 6 Obsidian, 1 Crafting Table, 1 Chest, 1 Redstone Chipset.

### 7.3 Assembly Recipes (D20; energy from the Java `AssemblyRecipe`, units unconfirmed)
* Redstone Chipset: 1 Redstone Dust, 10000.
* Iron Chipset: Redstone Dust + Iron Ingot, 20000. Golden: + Gold Ingot, 40000. Diamond: + Diamond, 80000.
* Pulsating Chipset: Redstone Dust + item `up.bn` (not identified; open question), 40000.
* Gate (basic): Redstone Chipset, 20000. Autarchic Gate: Gate + Pulsating Chipset + Iron Chipset, 10000.
* Iron AND / OR Gate: Iron Chipset + Red Pipe Wire, 40000. Autarchic iron gates: Gate + Pulsating + Iron chipsets, 20000.
* Gold AND / OR Gate: Golden Chipset + Red Pipe Wire + Blue Pipe Wire, 80000. Autarchic: 40000.
* Diamond AND / OR Gate: Diamond Chipset + Red + Blue + Green + Yellow Pipe Wires, 160000. Autarchic: 80000.

### 7.4 Math
* Engine buffer and accept rates: see the table in 2.1.
* Refinery: 1 oil $\rightarrow$ 1 fuel (Tekkit), or 1000 mB $\rightarrow$ 1000 mB (D20); energy and delay in 3.4.

---

## 8. Recreation Implementation Notes for Rekkit (Rust)
1. **Kinetic Pipe Flow:** Pipe items have exact float coordinates `[0.0, 1.0]` along a pipe segment. Update item trajectories each tick; handle junctions deterministically (check output filters, then choose a random valid non-reverse direction).
2. **Quarry State Machine:** Build as an asynchronous actor:
   * State `ConstructingFrame`: spawn frame blocks along the perimeter using a traveling builder beam.
   * State `Digging`: move the gantry coordinates $(X, Z)$, extend the drill tip down $Y$, call world block break events, buffer drops into the Quarry entity.
3. **Engine Heat Curves:** Model each engine with thermal energy $T$:
   $$T_{t+1} = T_t + \Delta_{\text{combustion}} - \Delta_{\text{cooling}} - \Delta_{\text{power\_out}}$$
   The heat thresholds (Blue, Green, Yellow, Red) are unchecked. When the engine explodes, use the range from the table in 2.1 (1, 4 or 8), not a fixed 3.5.

---

## Open questions
* Pulsating Chipset's assembly ingredient (`up.bn`) is not identified from the code.
* Pipe Facade and Eternal Spring names are not in the code; the names here are placeholders from their ids.
* The Pipe block and Mining Pipe name, and the Fuel item name in 2.2.14, come from `addName`-less registration; confirm in the lang file.
* Engine energy units (internal value versus MJ/t) are not confirmed.
* Direwolf20 GUI layouts and textures are not in the Java read so far (Tekkit is a server build).

<!-- parts:begin (make spec-merge writes this; edit the part files) -->
## Part details

### part03

# buildrust part03: core items and builders (landmarks, filler, builder, architect, library, spring)

Source: Direwolf20 3.x client build (`buildrust/builders`, `buildrust/core`), obfuscated names kept. Java read in this pass: TileMarker, TilePathMarker (outline only), TileFiller, TileBuilder, TileArchitect, TileBlueprintLibrary (outline only), FillerRegistry, FillerFillPyramid, FillerFillAll, FillerFlattener, ContainerFiller, ContainerBuilder, ContainerTemplate, GuiFiller, GuiBuilder, BlockSpring, SpringPopulate (outline only), ItemWrench (outline only), BuildRustBuilders (imports only). Not read: see the last section.

## Systems

### Marker box (builders/TileMarker, TilePathMarker)
- `tryConnection` sets the three axis vectors (`setVect` for j = 0..2) so one marker points at its neighbours; `linkTo` joins two markers into one shared `Origin` (vectO plus three `TileWrapper` vects) and rebuilds the lasers and signals.
- `maxSize` = 64 caps the box. The box (xMin..xMax, yMin..yMax, zMin..zMax) is what filler and builder read through `IAreaProvider`.
- Two markers on the same origin cannot link again (`linkTo` refuses when both are set).

### Path chain (builders/TilePathMarker)
- Two `EntityLaser` links per path marker; `searchSize` = 64 for `findNearestAvailablePathMarker`; `getPath` returns the BlockIndex list of the chain.
- Builder `initialize` finds a TilePathMarker in its 3x3x3 neighbourhood, takes its path, clears those cells and creates path lasers (`createLasersForPath`).

### Filler patterns (builders/FillerRegistry, FillerPattern, Filler*)
- Six pattern classes in the package: FillerFillAll, FillerFillPyramid, FillerFillStairs, FillerFillWalls, FillerFlattener, FillerRemover. Each `iteratePattern(tile, box, stack)` places one block per call and returns true when the pattern is finished; `fill` places the stack, `empty` removes.
- FillerFillPyramid: layers from the marker's y towards the far side; each layer shrinks by one block per side (steps while `step <= xSize/2` and `zSize/2`).
- FillerRegistry: `addRecipe(pattern, Object[])` builds a `ShapedPatternRecipe` (width, height, ItemStack[] of the shape, a Character to item map). `findMatchingRecipe` matches the 3x3 grid. The pattern id = recipe count.
- The seventh pattern is not found in the package listing (open question).

### Filler machine (builders/TileFiller, ContainerFiller, GuiFiller)
- 36 slots: slots 0..8 are the 3x3 pattern grid, slots 9..35 the 27-slot storage. `doWork` takes the first stack from slot 9 upwards into the pattern.
- Power: `useEnergy(25, 25)` per block step; while stored >= 25 it calls itself again (several steps per tick when charged).
- `initialize` takes the nearest area provider (a marker), removes that marker, creates Stripes lasers and recomputes the recipe.
- GUI: 175 x 240, pattern symbol at (125, 34). Grid slots at (31 + j*18, 16 + k*18), storage at (8 + j*18, 85 + k*18), player rows at y 153 and 211.

### Builder machine (builders/TileBuilder, ContainerBuilder, GuiBuilder)
- 28 slots: slot 0 at (80, 27) is the blueprint or template input; slots 1..27 are three rows of nine at (8 + j*18, 72 + k*18); player rows at y 140 and 198.
- Power: `useEnergy(25, 25)` per `iterateBpt` step (one step per tick at most), only when `builderRobot` is null or ready to build and the blueprint is not done.
- Walks a `PathIterator` (inner class, TileBuilder:430-521) over the path, building each `BptBuilderBase` step.
- GUI: 176 x 225, a 7 x 4 advanced slot grid at (179 + j*18, 18 + i*18) for the 28 slots.

### Architect table (builders/TileArchitect, ContainerTemplate)
- Two slots: input at (55, 35), output at (114, 35). `initializeComputing` starts a computation only when the box is initialized, slot 0 holds an `ItemBptBase` and slot 1 is empty; `computingTime` counts up, and `getComputingProgressScaled` gives the bar.
- `createBpt` / `createBptTemplate` / `createBptBlueprint` build the output. Scan details: not read (open question).
- Player rows at y 84 and 142.

### Blueprint library (builders/TileBlueprintLibrary, ContainerBlueprintLibrary, GuiBlueprintLibrary)
- Four item slots (`stack[4]`, progressIn and progressOut for the in/out slots), pages of `LIBRARY_PAGE_SIZE` = 12 names (`currentNames[12]`).
- Commands: next (1), prev (2), lock/update (3), delete (4). `getNextPage` / `getPrevPage` walk the owner's blueprint index by name.
- GUI: `GuiBlueprintLibrary` extends `GuiBuildRust`; size and slot positions not read.

### Blueprint and template items (builders/ItemBptBase, ItemBptBluePrint, ItemBptTemplate)
- Abstract `ItemBptBase` with an abstract `b(int)`; `ItemBptTemplate` and `ItemBptBluePrint` each implement it (the values are not read). The template is what the architect writes, the blueprint is what the builder consumes.

### Eternal spring (core/BlockSpring, SpringPopulate)
- `BlockSpring(id)`: texture index 17, material `agi.e`, blast resistance 6000000 (`b(float)`), not a cube (`b(true)` call not decoded). Creative tab: BuildRust core.
- `updateTick` and `neighborChanged` both call `assertSpring`: if the block above is air (`world.c(x, y+1, z)`), it places block `amq.E` (a fluid block; which one is not confirmed) at y+1.
- `SpringPopulate.populate` (world gen event) calls `doPopulate` (21-47) and `boreToSurface` (49-61) to place springs in the world. Chance and depth not read.

### Wrench (core/ItemWrench)
- `ItemWrench` extends `ItemBuildRust`, implements `IToolWrench`: `canWrench(player, x, y, z)` (lines 11-13) and `wrenchUsed` (16-17) for the wear hook; `shouldPassSneakingClickToBlock` (19-21) lets sneak-click reach the block.
- Core item shared with rustpower_2 (part01 notes).

### Gears and chipsets (core, BuildRustSilicon)
- Gears (wooden, stone, iron, gold, diamond) and the five chipsets are plain items. Their recipes are in 7.1 of the spec; the chipset assembly recipes are in part05 (7.3). Classes not read in this pass.

## Blocks

### marker: Marker (builders/BlockMarker, TileMarker)
- Placed to set one corner of a box; links to neighbours through `tryConnection`. Maxsize 64. Signals drawn as lasers.

### path_marker: Path Marker (builders/BlockPathMarker, TilePathMarker)
- Extends BlockMarker and TileMarker; two links, search radius 64, lasers `EntityLaser[2]`.

### filler: Filler (builders/BlockFiller, TileFiller)
- 36 slots, 25 MJ per block step, GUI 175 x 240, pattern grid in slots 0..8.

### builder: Builder (builders/BlockBuilder, TileBuilder)
- 28 slots, 25 MJ per step, GUI 176 x 225, walks a path from a path marker.

### architect_table: Architect Table (builders/BlockArchitect, TileArchitect)
- Two slots (input, output); computes a template or blueprint from a marker box. Textures not read (BlockArchitect has its own top and side texture fields).

### blueprint_library: Blueprint Library (builders/BlockBlueprintLibrary, TileBlueprintLibrary)
- Four item slots, 12 names per page, next/prev/lock/delete.

### eternal_spring: Eternal Spring (core/BlockSpring)
- Blast resistance 6000000, places a fluid block above when there is air; spawns in world gen.

## Items

### wrench: Wrench (core/ItemWrench)
- Right-click to rotate; `canWrench`, `wrenchUsed`, sneak pass-through.

### wooden_gear, stone_gear, iron_gear, gold_gear, diamond_gear (core)
- Crafting items; recipes in spec 7.1; class not read.

### template (builders/ItemBptTemplate)
- Output of the architect's template mode; extends `ItemBptBase`.

### blueprint (builders/ItemBptBluePrint)
- Output of the architect's blueprint mode; consumed by the builder.

### redstone_chipset, iron_chipset, golden_chipset, diamond_chipset, pulsating_chipset (BuildRustSilicon)
- Plain items; classes not read. Recipes: part05 7.3 (energy per recipe).

## Features

### filler_patterns (builders/FillerRegistry, Filler*)
- Six pattern classes, registered by 3x3 shape recipes; the pattern id is the recipe index.

### blueprints (builders/ItemBptBase, TileArchitect, TileBlueprintLibrary, TileBuilder)
- Template and blueprint items, the architect that writes them, the library that stores them in pages, and the builder that runs them.

### fake_player (builder robot, TileBuilder.builderRobot)
- The builder places and breaks through an `EntityRobot` (`readyToBuild`); the fake-player path is core's, not read.

## Hazards and hooks
- Block entity tick (filler, builder, architect), power consumer (25 MJ per step; filler and builder), item menus (filler, builder, architect, library), world generation (eternal spring, SpringPopulate), chunk events not used here.
- Unbreakable spring (blast resistance 6000000): break handling is the engine's default.

## Not read (gaps)
- BptBuilderBase (location not confirmed in core/blueprints), TileBuilder.iterateBpt (142-209), PathIterator internals.
- TileArchitect.g (tick), createBpt body, TileBlueprintLibrary getNextPage/command bodies, ContainerBlueprintLibrary and GuiTemplate and GuiBlueprintLibrary sizes and slot positions.
- FillerFillStairs, FillerFillWalls, FillerRemover, FillerFillAll and FillerFlattener bodies (only FillerFillPyramid read).
- BuildRustBuilders initialize (the seven pattern registrations, recipe shapes); the seventh pattern.
- BlockMarker, BlockArchitect, BlockBuilder, BlockFiller, BlockBlueprintLibrary textures and creative tab.
- SpringPopulate chance and depth; `amq.E` fluid identity.
- Gears and chipsets classes; ItemBptBase.b meaning.
- Wrench canWrench body (only the signature range read); sneak handling.

### part05

# buildrust part05: engines, factory machines, oil, silicon

Source: Direwolf20 client build (obfuscated names kept). Tekkit has no silicon package; lasers and assembly tables are Direwolf20 only. Numbers verified in the Java by the first pass; the gaps filled here are noted inline.

## Systems

### Energy: MJ provider (energy/PowerProvider as used by TileEngine.initialize)
- configure(0, minRecv, maxRecv, 1, maxEnergy): an engine has no output minimum; the buffer is the only store. Perdition and usePipeLoss are not part of the engine path.

### Engine heat and energy stages (energy/Engine, EngineIron)
- Base stage by energy % of maxEnergy: Blue <=25, Green <=50, Yellow <=75, Red <=100, else Explosion (addEnergy triggers an explosion of explosionRange).
- Iron heat: MAX_HEAT 100000, COOLANT_THRESHOLD 49000; stages Blue <=25000, Green <=50000, Yellow <=75000, Red <=100000, Explosion above.

### Iron fuel and coolant (BuildRustEnergy.initialize)
- Lava 1.0 power, burn 20000; oil 1000 mB power 3.0 burn 20000; Fuel 1000 mB power 6.0 burn 100000. Coolant: water 1000 mB at 1.0.

### Oil world generation (energy/OilPopulate)
- Desert biome 3% per chunk surface deposit (search y128 down to 66, radius 3). Medium 0.15% per chunk (sphere r 4..7 at y 20..29, surface r 5..9, column up to y+4). Large 0.005% per chunk (r 8..16 at y 20..29, surface r 20..39, column up to y+30 capped at 128). Two biomes excluded (obfuscated yy.k, yy.j).

### Quarry area (factory/TileQuarry, DefaultAreaProvider)
- Default offsets 10,4,10: footprint 11 x 11, height 5 (minimum height 5), placed behind the quarry. Minimum footprint 3x3. Forces its chunk through ForgeChunkManager; no chunk loader gives a chat message and isAlive false.

### Refinery recipe (BuildRustEnergy.loadRecipes)
- Oil 1 mB -> fuel 1 mB, energy 12, 1 tick per op. (The spec's 1000 mB reading is wrong.)

### Assembly recipes (BuildRustSilicon)
- Energy units as the Java `AssemblyRecipe` gives them; see the table in 7.3 of the spec.

## Blocks

### engine_wood: Redstone Engine (energy/EngineWood, BlockEngine, TileEngine)
- maxEnergy 1000, maxEnergyReceived 50, explosionRange 1, no burn. +1 energy every 20 ticks while redstone-powered. Piston speed 0.01/0.02/0.04/0.08 by stage. No GUI. Never connects to pipes. Texture base_wood.png.

### engine_stone: Stirling Engine (energy/EngineStone)
- maxEnergy 10000, maxEnergyExtracted 100, maxEnergyReceived 200, explosionRange 4. Burns one fuel item when redstone-powered and burnTime 0 (furnace burn time); 1 energy per tick while burning. delete() drops the fuel stack. Piston 0.02/0.04/0.08/0.16. GUI 21 (steam: steam_engine_gui.png, title tile.engineStone, flame bar x80 y24, 12 px tall, 14 wide). Fuel slot (80,41). Texture base_stone.png.

### engine_iron: Combustion Engine (energy/EngineIron)
- maxEnergy 100000, maxEnergyExtracted 500, maxEnergyReceived 2000, explosionRange 8. Fuel tank and coolant tank 10000 mB each. Heat rises by powerPerCycle per burning tick; burnTime = totalBurningTime/1000 ticks per 1 mB of fuel. Heat falls 10 per tick when unpowered or in penalty; losing power sets penaltyCooling 600. Water coolant (1000 mB) drains when heat > 49000. Piston 0.04/0.05/0.06/0.07. GUI 20 (combustion_engine_gui.png, title tile.engineIron y6, fuel gauge x104 y19, 58 px tall, 16 wide; coolant gauge x122 y19; fuel slot (52,41)). Texture base_iron.png.
- Engine output: TileEngine.g() at progress 0.5 pushes extractEnergy one block forward. Wrench switchOrientation turns it to a face with a powered tile. isPipeConnected: every face except the front.
- Ledger: current output MJ/t, stored MJ, heat/10 C.

### oil_still (energy/BlockOilStill)
- Liquid id from config. Constructor c(100.0) hardness, h(3) light. Texture DefaultProps.TEXTURE_BLOCKS. isBlockReplaceable true. Bucketable by OilBucketHandler: still/moving source with meta 0 becomes a bucket_oil.

### oil_flowing (energy/BlockOilFlowing)
- Same constructor values as oil_still. Flow decay 0..7 per block, updateFlow raises meta by 1 per step; flow cost picks the optimal direction per call (four neighbours). Texture DefaultProps.TEXTURE_BLOCKS.

### bucket_oil (energy/ItemBucketOil)
- Oil bucket, stack size 1, container BuildRustEnergy.oilMoving. Creative tab tabBuildRust. Texture TEXTURE_ITEMS. Filled by OilBucketHandler.fillCustomBucket: meta 0 source block becomes air, returns bucket_oil.

### bucket_fuel (BuildRustEnergy.bucketFuel; class not read)
- Fuel bucket, 1000 mB, container of fuel. Meaning of the set call c(3).d(1) unverified.

### fuel (BuildRustEnergy.fuel; item named "Fuel")
- Fluid item for combustion engines; burn value in iron_engine_fuel (Fuel 1000 mB, power 6.0, burn 100000).

### quarry (factory/TileQuarry, BlockQuarry)
- MAX_ENERGY 15000. configure(20,25,100,25,15000). dig() configure(20,30,500,50,15000); 60 energy per target. Each tick energy = 2 + stored/500 used; head moves 0.1 + energy/200 blocks per tick. Mines a block when canChangeBlock and not soft; drops via BlockUtil; items go to an adjacent inventory, then a pipe, then the ground. Block hardness 1.5, resistance 10; textures front 39, top 40, side 41; placed facing away from the player. No GUI. Wrench reinitialises the area.
- Break: marks frame blocks to decay.

### mining_well (factory/TileMiningWell, BlockMiningWell)
- configure(50,1,25,25,1000); 25 energy per operation. Each operation replaces the first non-pipe block below with a mining_pipe, and puts its drops into an inventory, a pipe, or the ground. Stops when it cannot change one (no extension to bedrock; the spec's 3.2 says it does). Block hardness 1.5, resistance 10; textures front 35, top 36, sides 37, back 38. doWork call rate not read.

### mining_pipe (factory BlockPlainPipe)
- Sheet tile 32. Bounds x,z 0.25..0.75, y 0..1; height 0.5 in the model.

### auto_workbench (factory/TileAutoWorkbench)
- 9-slot 3x3 recipe grid (not a material buffer). Materials are pulled from neighbouring inventories (getNearbyItem*). ContainerAutoWorkbench: grid (30+k*18, 17+l*18), result (124,35), player rows 84, 142. GUI 30 uses the vanilla /gui/crafting.png texture; title tile.autoWorkbenchBlock y6. Block hardness 1.0; sheet top 43, sides 44.

### hopper (factory/TileHopper, Direwolf20 only)
- 4 slots, stack limit 64. Every 5 ticks moves one item into the block below (Transactor). ContainerHopper slots (62,18),(80,18),(98,18),(80,36); player rows 71, 129. GUI 32: hopper_gui.png, no title. Block hardness 5; not a cube; renders by entity model (RenderHopper: top box 16x7x16 at y 1, middle frustum from hopper_middle.png, bottom box 6x3x6 at y -8; textures hopper.png, hopper_middle.png).

### frame (factory BlockFrame)
- Sheet 34, hardness 0.5. Meta 1 decays on a random tick with 40 percent chance (nextInt(10) > 5). Collision box 0.25..0.75, widened to the face when a frame or pipe neighbour is present (Utils.checkLegacyPipesConnections). Not a cube. Pipes connect to frames only.

### pump (factory/TilePump, BlockPump)
- MAX_LIQUID 1000. configure(20,1,10,10,100); 10 energy per pumped block. Flood fill of the same liquid id, horizontal radius 64 (dx^2 + dz^2 > 4096 excluded), upward layers. The tube lowers 0.01 per tick; rescan every 100 ticks. Outputs to adjacent tank containers. Hardness 5; sheet bottom 100, top 101, sides 99. consumeWaterSources config removes water sources.

### tank (factory/TileTank, BlockTank)
- LiquidTank 16000 mB. moveLiquidBelow. Bounds x,z 0.125..0.875, y 0..1. Sheet 98 top/bottom, 96 sides, 97 side when a tank is below. Right-click: a bucket fills it, an empty bucket draws from it. No GUI. Hardness 0.5. Liquid level render (RenderTank): box x,z 0.135..0.865, 100 display stages.

### refinery (factory/TileRefinery, BlockRefinery)
- configure(20,25,100,25,1000). Two ingredient tanks and one result tank, 4000 mB each. Recipe: 12 energy per 1 tick op. GUI 31. Block hardness 0.5; wrench turns WEST -> SOUTH -> EAST -> NORTH; a liquid container in hand fills the tank, else the GUI opens. Placed facing away from the player.
- GUI 31: 175x207, refinery_filter.png, title tile.refineryBlock y6, arrows "->" at (63,59) and "<-" at (106,59); filter slots (38,54) and (126,54); result (82,54); inventory rows at y 123 and 181. Tank gauges not read (GuiAdvancedInterface draws slots with AdvancedSlot sprites; gauge positions unverified).
- RenderRefinery: tank box 8x16x8, liquid box 0.26..0.74 in x,z, 100 display stages; magnet boxes 8x4x4.

### laser (silicon/TileLaser, BlockLaser; Direwolf20 only)
- configure(20,25,25,25,1000). Draws up to 4 energy per tick into the target (useEnergy(0,4)). powerRequest 25 while a laser exists or stored >= 200; with no power the laser is removed. Searches a box 5 blocks each way, cut in half on the facing axis, for an ILaserTarget with work; picks one at random. Block hardness 0.5, isACube; sheet front 46, back 47, sides 45.

### assembly_table (silicon/TileAssemblyTable, BlockAssemblyTable meta 0; Direwolf20 only)
- 12 slots (3 wide, 4 tall) at (8+k*18, 36+l*18). Output planning list. Energy from receiveLaserEnergy; a recipe runs when energyStored >= recipe.energy. Output goes to an adjacent inventory, then a pipe, then the ground. GUI id = meta (0 table): 175x207, assembly_table.png, title tile.assemblyTableBlock y15, 8 recipe slots at x134/152, y 36..90, progress bar x95 y36 (70 px), energy ledger (MJ; MJ/t as average/100). Sheet top 108, bottom 47, sides 107.

### advanced_crafting_table (silicon/TileAssemblyAdvancedWorkbench, BlockAssemblyTable meta 1; Direwolf20 only)
- 500 energy per craft (getRequiredEnergy). 27 storage slots, 9x3 at (8+j*18, 85+k*18). 3x3 craft grid at (31+j*18, 16+k*18); output (124,35). GUI id 1 (meta 1): GuiAssemblyAdvancedWorkbench 175x240, assembly_advancedworkbench.png, title tile.assemblyWorkbenchBlock y6; player rows 153, 211. Sheet top 63, sides 62.
- BlockAssemblyTable: createNewTileEntity meta 0 makes the table, else the advanced workbench.

## Items

### bucket_oil, bucket_fuel, fuel
- See the Blocks section for the behaviour of each; stack limit 1 for the buckets.

## Recipes

### Engines (BuildRustEnergy.loadRecipes)
- Wood engine: w plankWood, g obfuscated item (amq.P, not named), G woodenGear, p obfuscated item (amq.ac). Stone engine: w cobblestone, G stoneGear. Iron engine: w iron ingot, G ironGear.

### Refinery
- oil 1 mB -> fuel 1 mB, energy 12, 1 tick.

### Assembly (Direwolf20; part of spec 7.3)
- Chipsets: redstone 10000 MJ (iron plate ...), iron 20000, golden 40000, diamond 80000, pulsating 40000 (Java output count 2; addName says 1).
- Gates belong to part06 (pipes).

## Hazards and hooks

- Explosions: engine explosion at stage Explosion (world explosion of explosionRange). Quarry and mining well drops go to the ground when no target exists.
- Redstone: wood engine powered by redstone; stone engine burns fuel only when powered; iron heat falls unpowered.
- Block entity tick: engines, quarry, mining well, pump, refinery, hopper, auto workbench, laser, assembly tables.
- Power consumer and producer: engines produce; every other machine consumes via MjReceiver.
- Fluid tanks per face: tank, pump, refinery (two ingredient, one result), iron engine (fuel and coolant).
- Item menus: GUI 20 and 21 (engines), 30 (auto workbench), 31 (refinery), 32 (hopper), assembly tables by meta (0 table, 1 advanced; ids 0 and 1 collide with other GUI ids unless offset, unverified).
- Bucket pickup: OilBucketHandler (meta 0 source of oil only).
- World generation: OilPopulate (three deposit sizes).
- Chunk loading: quarry forces its chunk.

## Contradicts planning/mods/buildrust.md

- 3.4 refinery says oil 1000 mB to fuel 1000 mB; Java is 1 mB each.
- 3.5 says the auto workbench has a 9-slot material buffer; Java is a 9-slot recipe grid, materials from neighbours.
- 3.1 quarry default "11x11 or 9x9"; Java default is 11x11, height 5.
- 3.2 mining well extends the pipe to bedrock; Java converts the first non-pipe block below and stops when it cannot.
- 3.6 laser power unchecked; Java is 4 per tick.
- Assembly GUI id: the spec says meta 1 is the advanced workbench, Java GUI id = meta.

## Not read (gaps)

- GuiAdvancedInterface tank gauge positions (refinery and iron engine).
- Refinery and engine GUI default size (GuiEngine, GuiHopper) assumed 176x166.
- Name and class of bucketFuel and fuel items.
- PowerProvider perdition formula; the mining well doWork call rate.
- EntityMechanicalArm, BptBlock*, SiliconRenderBlock, SiliconProxy, PacketHandlerSilicon, ItemAssemblyTable.

### part06

# part06: pipes, gates, wires, facades (with part07's six files)

Source: Direwolf20 client build (`assets/decompiled/buildrust`), `buildrust/transport/**`. Tekkit Classic has no gates, wires, facades, emerald, void or sandstone pipes. Numbers are from the Java; `not read` marks what this part did not open.

Shape shared by every pipe (block `pipe`): centre box 4/16..12/16 on all axes; each connected side extends the arm to the face (0 or 16). A facade adds a 1/16 plate on its face, full face extents, the other axes forced to 0..1 (BlockGenericPipe:52-180). Pipe durability 0.25 (pipes.durability, DefaultProps:91).

## Systems

### Item transport (PipeTransportItems, all `pipe_items_*`)
- Normal speed 0.01 blocks per tick (Utils.pipeNormalSpeed, Utils:31). Default readjust (PipeTransportItems:43-54): speed above normal drops 0.01 per block, floor 0.01.
- Stack limit 100 items per pipe (pipes.maxItems, BuildRustTransport:163-164). Items on one pipe group at 32 (groupItemsTrigger, :166). Over the limit after grouping: explodes, power 1.0 (PipeTransportItems:87-91).
- Routing (PipeTransportItems:130-150): never back; side must be open; target must accept (same-kind pipe, IPipeEntry, or inventory with room, :152-164). Random choice among legal sides (:120-128).
- No exit: output unknown at centre, item drops at the input side (moveSolids, :184-254). Reaches a non-pipe non-inventory block: drops at output side (handleTileReached, :256-281). Inventory with leftover: reverseItem (:96-118).
- Void item pipe: the drop sets stack size 0, the item is destroyed (PipeItemsVoid:27-29).

### Item pipe kinds (`pipe_items_*`)
- wood: default speed; routing default; extraction (see Item extraction). Texture base 16, plain 31 (plain on the input side).
- cobblestone: default speed, refuses stone logic (see Connections).
- stone: speed drops 0.005 per block, floor 0.01 (PipeItemsStone:29-37); no routing filter (filterPossibleMovements returns as is). Texture 29 (sides vary).
- iron: routes only out of one side (PipeLogicIron:80-82, the side stored in metadata). Wrench cycles the side (blockActivated:60-71 -> switchPosition:21-44; skips wood logic and structure cobblestone; next side with IPipeEntry, inventory, tank or pipe). Redstone toggles the side (switchPower:13-19). Texture base 18, plain 19.
- gold: speed doubles per block, capped at 0.3 (30x normal), floor 0.01 (PipeItemsGold:34-41). Texture 30.
- diamond: 6 sides x 9 filter slots (54 slots, GUI 6 rows x 9). Item id match, subtype match if damageable; a side with no filter is default (PipeItemsDiamond:33-62). Speed via defaultReajustSpeed (:69-71). Texture 21 on the centre (`BuildRustTransport.diamondTextures` per side: values not read).
- obsidian: item extraction with suction (see Item extraction). Texture 28.
- emerald: wood extraction from ISelectiveInventory, 9 round-robin filter slots (PipeItemsEmerald:50-68). Costs stack count MJ per extract.
- void: destroys items (above).
- sandstone: connects to pipes only (PipeLogicSandstone:7-9). Texture 143.

### Item extraction (`pipe_extraction`)
- Wood item pipe: configure(latency 50, min 1, max 64, minActivation 1, maxStored 64), configurePowerPerdition(64,1) (PipeItemsWood:27-28). doWork:65-97 pulls from the inventory in front; 1 MJ per item moved (checkExtractGeneric:169-182 useEnergy(1,count)); an empty pull costs 1 MJ per tick (doWork:91).
- Emerald: as wood, with the filter (above).
- Obsidian: configure(25, 1, 64, 1, 256), perdition(1,1) (PipeItemsObsidian:31-32). Tries distances 1..4 (doWork:119-127); idle 1 MJ; canSuck:231-252 costs distance MJ per item (useEnergy(1,distance)). Sucks items and minecarts (minecarts at distance 1). Box: getSuckingBox:55-116. trySucc:129-162.
- Wood liquid pipe: see Liquids (buffers from tanks).

### Liquid transport (PipeTransportLiquids, all `pipe_liquids_*`)
- Capacity 250 mB per section (LIQUID_IN_PIPE, getCapacity:48-50). Default flowRate 10 per tick (:28), travelDelay 12 (:27). TTLs: INPUT 60, OUTPUT 80, OUTPUT_COOLDOWN 30 (:21-23).
- Connects to tanks, pipes, and IMachine.manageLiquids; allowsConnect only liquid transports (PipeTransportLiquids:327-345).
- Gold liquid pipe: flowRate 40, travelDelay 4 (PipeLiquidsGold:9-13). Stone and cobblestone liquid pipes: base defaults (PipeLiquidsStone:9-11, PipeLiquidsCobblestone:9-11).
- Wood liquid: configure(50, 1, 100, 1, 250), perdition(1,1) (PipeLiquidsWood:33-34). doWork:38-57 buffers up to 1000 mB from the tank in front, 1 MJ per 1000 mB (:52). updateEntity:70-90 moves up to flowRate per tick.
- Iron liquid: output side only (PipeLogicIron); texture base 115, plain 19.
- Sandstone liquid: accepts fill only from pipes (PipeLiquidsSandstone:27-35).
- Void liquid: fill returns the amount, i.e. destroyed (PipeLiquidsVoid:26-28).
- Emerald liquid: not read (assumed wood-like; confirm).

### Power transport (PipeTransportPower, `pipe_power_*`)
- Internal store per side (6 sides). MAX_POWER_INTERNAL 10000; OVERLOAD_LIMIT 7500 (display). Reaching 10000 on a side explodes the pipe (power 3.0, receiveEnergy:198-201).
- receiveEnergy(from, val) (:187-203): stores val * (1 - powerResistance) when BuildRustTransport.usePipeLoss is on (default not read), else val.
- powerResistance 0.05 default; gold 0.005 (PipePowerGold:10-11).
- Decay: each world tick a side with no request this tick loses 1 stored MJ (step:170-185).
- requestEnergy adds to nextPowerQuery (:205-213); the update (lines 140-160 of the transport) passes energy to neighbours that asked. Full formula not read.
- Connects to pipes, IMachine and IPowerReceptor; allowsConnect power transports only (:41-43, :249-251).
- Wood power pipe: configure(50, 2, 1000, 1, 1000), perdition(1, 100) (PipePowerWood:23-24). Overheat counter MAX 100 ticks (PipePowerWood:14, 57-86); above 40 MJ it leaks to neighbour pipes at 1/40 of stored.
- Stone power pipe: texture 120. Gold power pipe: texture 122. Wood power pipe: base 118, plain 31.

### Structure transport (`pipe_structure_cobblestone`)
- allowsConnect structure transports only (PipeTransportStructure:5-7). Cobblestone logic: refuses stone-logic pipes. Skipped by the iron wrench.

### Waterproof (`pipe_waterproof`)
- Not read. Id from the outline only. Behaviour to confirm before tickets go past content.

### Gates (`pipe_gate*`, feature `pipe_gate_logic`)
- Java: one ItemGate with 7 metas (Gate.GateKind: Single, AND_2, OR_2, AND_3, OR_3, AND_4, OR_4; BuildRustTransport:234-237, ItemGate:52-60). The port splits them: meta 0 `pipe_gate` (Single), 1 `pipe_gate_iron_and` (AND_2), 2 `pipe_gate_iron_or` (OR_2), 3 `pipe_gate_gold_and` (AND_3), 4 `pipe_gate_gold_or` (OR_3), 5 `pipe_gate_diamond_and` (AND_4), 6 `pipe_gate_diamond_or` (OR_4). Series 1 is the autarchic set: `pipe_gate_autarchic` and `pipe_gate_autarchic_{iron,gold,diamond}_{and,or}`.
- Tier names are the language file's ("Iron AND Gate" etc.); not in the Java code.
- Autarchic: adds EnergyPulser (GateVanilla:22-27, 100-108). Not on the wood power pipe.
- Triggers and actions (GateVanilla:149-209): red/blue/green/yellow signal wires; energy pulser action. Wire colours by kind: >= AND_2 red; >= AND_3 blue; >= AND_4 green and yellow.
- Pipe holds 8 trigger and 8 action slots (Pipe:41-43). Pipe triggers: empty, items, energy, liquids, plus gate triggers (PipeTriggerProvider:11-34).
- EnergyPulser (update:18-33): when the gate is active, a pulse runs progress 0 to 1; past 0.5 it sends 1.0 MJ to the pipe's power provider from the WEST side, then resets.
- Gate GUI 175 wide; file gate_interface_1 (Single), _2 (AND_2/OR_2), _3 (AND_3/OR_3), _4 (AND_4/OR_4) under /gfx/buildrust/gui (Gate:289-299). Title centred y 15; inventory label y 110 (GuiGateInterface:81-86). Single: trigger (65,54), action (99,54). AND_2/OR_2: triggers (65,46),(65,64), actions (99,46),(99,64). AND_3/OR_3: triggers x 60 y 36+18k, actions x 112, parameters x 78. AND_4/OR_4: triggers x 8 and 100, actions x 60 and 152, parameters x 26 and 118. Signal icons at 176,0/18 in the gate texture. Height 207 for _1 to _4 (per GateVanilla GUI size; the _3/_4 height not read).
- Gate icon: ItemGate.b:20-45 row 2 (series 0) or 3 (series 1), 16*row+6..12.
- Gate recipes (assembly table, energy in MJ): plain gate 20000 from chipset 0; autarchic 10000; AND/OR iron 40000, gold 80000, diamond 160000. Ingredient lists not read (BuildRustSilicon).
- Gate on the block: BlockGenericPipe:315-402 sets pipe.gate = GateVanilla; not on the interface. Sneak with empty hand strips gate and wires (stripEquipment:404-427). Gate stubs: an unconnected side with no facade draws a stub: 0.15..0.25 or 0.75..0.85 along the axis, 0.3..0.7 across (PipeWorldRenderer:327-366).

### Wires (`pipe_wire_{red,blue,green,yellow}`)
- One wire per colour per pipe (BlockGenericPipe:315-402). A wire connects only to same-colour neighbours that accept the connection (Pipe:519-534).
- Signal: source 255, decays 1 per pipe (Pipe:203-258). Trigger TriggerPipeSignal, action ActionSignalOutput.
- Render texture index: red off 5 / on 6; blue 7/8; green 9/10; yellow 11/12 (TileGenericPipe:160-182). Wire box geometry: not read (PipeWorldRenderer 200-326 not opened).

### Facades (`pipe_facade`)
- ItemFacade.onItemUseFirst:55-82: sneak removes the facade; otherwise adds it to the clicked face, costs 1 item unless creative.
- Allowed blocks (ItemFacade.initialize:84-111): opaque full cubes with no tile entity, excluding block ids 7, 18, 19, 95. Encoded as meta 0..14 by unique name.
- Render (PipeWorldRenderer:129-203): a facade on an unconnected face is one plate, full face, thickness 1/16. On a connected face it is four plates of 1/16 at the edges (0..0.25 and 0.75..1 on both axes), leaving the arm's 0.25..0.75 hole. A second pass after the plates binds TEXTURE_BLOCKS index 125 (PipeWorldRenderer:191-192); its geometry is not read.
- Facade drop: dropFacade gives the facade item back (TileGenericPipe:481-496).

### Pipe connections (table)
Rule: a pipe joins a neighbour only if the transports are the same class or the transport allows the other (TileGenericPipe:369-387), and both logics accept (Pipe:100-102). Non-pipe neighbours: items join inventories (routing decides); liquids join tanks and IMachine; power joins IMachine and IPowerReceptor. Cobblestone and stone refuse each other unless BuildRustTransport.alwaysConnectPipes (default false, DefaultProps:90).

| Pipe | Transport | Joins pipes of | Joins non-pipes | Refuses |
|---|---|---|---|---|
| pipe_items_wood | items | items | inventories | wood logic (wood items, wood liquid, wood power) |
| pipe_items_cobblestone | items | items | inventories | stone logic |
| pipe_items_stone | items | items | inventories | cobblestone logic |
| pipe_items_iron | items | items | inventories, tanks, machines | none |
| pipe_items_gold | items | items | inventories | none |
| pipe_items_diamond | items | items | inventories | none |
| pipe_items_obsidian | items | items | inventories, minecarts (sucked) | Stripes (not ported) |
| pipe_items_emerald | items | items | selective inventories | wood logic (assumed, emerald extends wood) |
| pipe_items_void | items | items | inventories | none |
| pipe_items_sandstone | items | pipes only | none | non-pipes |
| pipe_liquids_wood | liquids | liquids | tanks | wood logic |
| pipe_liquids_cobblestone | liquids | liquids | tanks, machines | stone logic |
| pipe_liquids_stone | liquids | liquids | tanks, machines | cobblestone logic |
| pipe_liquids_iron | liquids | liquids | tanks, machines | none |
| pipe_liquids_gold | liquids | liquids | tanks, machines | none |
| pipe_liquids_emerald | liquids | liquids | tanks (assumed) | wood logic (assumed) |
| pipe_liquids_void | liquids | liquids | tanks | none |
| pipe_liquids_sandstone | liquids | pipes only | none | non-pipes |
| pipe_power_wood | power | power | machines, IPowerReceptor | wood logic |
| pipe_power_stone | power | power | machines, IPowerReceptor | cobblestone logic (assumed) |
| pipe_power_gold | power | power | machines, IPowerReceptor | none |
| pipe_structure_cobblestone | structure | structure | none (not read) | stone logic |
| pipe_gate* | any carrying gate | same as the carrier pipe | as the carrier | none beyond carrier |
| pipe_wire_* | wire (overlay) | same-colour wire neighbours | none | other colours |
| pipe_facade | overlay | none (blocks the face) | n/a | n/a |

Items joining items: a same-transport item pipe always joins; a liquid or power pipe next to an item pipe does not (transport class differs and allowsConnect is false for items), so the table's "items" column means item pipes only.

## Open in this part
- Liquid emerald, stone power, stripes, structure cobblestone: logic and transport not read; table marks the assumptions.
- usePipeLoss default (BuildRustTransport:142-144) and BuildRustTransport.diamondTextures values: not read.
- Power transfer formula (PipeTransportPower update, lines 100-160): not read beyond the request step.
- Wire box and facade strips beyond 203: not read.
- Waterproof item behaviour: not read.
- Gate and facade item recipes (BuildRustTransport 177-237): not read except the assembly gate energies above.
<!-- parts:end -->
