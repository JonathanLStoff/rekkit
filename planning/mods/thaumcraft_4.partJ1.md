# Thaumcraft 4.2.3.5 outline, part J1 (blocks and device blocks)

Source: assets/decompiled/Thaumcraft-1.7.10-4.2.3.5 (Java 1.7.10), names from assets/thaumcraft/lang/en_US.lang in the jar. Clean-room: behaviour is written in plain words; no Java identifiers are copied.

Status: section 1 partial (device blocks complete; other registered blocks listed, properties marked "not read"). Section 2 partial (bellows, arcane ear, pressure plates, bore base and bore, banner, arcane lamp read; growth/fertility lamps, grate, spa, flux scrubber, brain box and focal manipulator not finished).

Conventions: hardness and resistance are the values set in each class's constructor. Pixels are 1/16 of a block. "Tab" is the creative tab (Thaumcraft). "Default" means the engine default for that property.

## 1. Block table

### 1a. BlockMetalDevice (registry name blockMetalDevice, item class BlockMetalDeviceItem)

Shared properties: material metal-like, hardness 3.0, resistance 17.0, sound group metal-like, tab Thaumcraft, full cube bounds, not opaque to light (render type not standard), not flagged as normal cube. Harvest tool: not set in the constructor (unverified; default). Light: see per-row values. Drops: the item of the same meta, except the thaumatorium metas drop meta 9 (see Oddities).

| Meta | Shown name (lang) | Tile entity | Hardness | Resist | Light | Drops | Notes |
|---|---|---|---|---|---|---|---|
| 0 | Crucible | TileCrucible | 3.0 | 17.0 | 0 | 0 | excluded (crucible part) |
| 1 | Arcane Alembic | TileAlembic | 3.0 | 17.0 | 0 | 1 | excluded (alembic part) |
| 2 | Vis Charge Relay | TileMagicWorkbenchCharger | 3.0 | 17.0 | 0 | 2 | charger; not read |
| 3 | Advanced Alchemical Construct | none | 3.0 | 17.0 | 11 | 3 | light 11 when meta 3 |
| 5 | Item Grate | TileGrate | 3.0 | 17.0 | 0 | 5 | |
| 6 | Item Grate (Closed) | TileGrate | 3.0 | 17.0 | 0 | 5 | drops the open grate item |
| 7 | Arcane Lamp | TileArcaneLamp | 3.0 | 17.0 | 15 | 7 | |
| 8 | Lamp of Growth | TileArcaneLampGrowth | 3.0 | 17.0 | 15 or 8 | 8 | 15 with charges, else 8 |
| 9 | Alchemical Construct | none | 3.0 | 17.0 | 0 | 9 | |
| 10 | Thaumatorium | excluded | 3.0 | 17.0 | 0 | 9 | drop quirk |
| 11 | Thaumatorium (top) | excluded | 3.0 | 17.0 | 0 | 9 | drop quirk |
| 12 | Mnemonic Matrix | TileBrainbox | 3.0 | 17.0 | 0 | 12 | |
| 13 | Lamp of Fertility | TileArcaneLampFertility | 3.0 | 17.0 | 15 or 8 | 13 | 15 with charges, else 8 |
| 14 | Vis Relay | TileVisRelay | 3.0 | 17.0 | 10 or 2 | 14 | 10 when its node is valid, else 2; node device |

Creative list (metas shown in the tab): 0, 1, 5, 7, 8, 13, 9, 3, 12, 14, 2. Meta 6 and metas 10, 11 are not listed in the tab.

### 1b. BlockWoodenDevice (registry blockWoodenDevice, item BlockWoodenDeviceItem)

Shared: wood material, hardness 2.5, resistance 10.0, sound group wood, tab Thaumcraft, opaque-flag set in the constructor (meaning not confirmed, unverified). Harvest tool not set (default axe-like behaviour not confirmed).

| Meta | Shown name (lang) | Tile entity | Light | Notes |
|---|---|---|---|---|
| 0 | Arcane Bellows | TileBellows | 0 | 14-pixel wide box, 16 tall (see section 2) |
| 1 | Arcane Ear | TileSensor | 0 | full cube |
| 2 | Arcane Pressure Plate | TileArcanePressurePlate | 0 | 1 pixel tall plate |
| 3 | (no lang key; plate variant) | TileArcanePressurePlate | 0 | 0.5 pixel tall plate |
| 4 | Arcane Bore Base | TileArcaneBoreBase | 0 | full cube |
| 5 | Arcane Bore | TileArcaneBore | 0 | cube, grows 1 pixel toward the facing side |
| 6 | Greatwood Planks | none | 0 | full cube; stairs base for Greatwood Stairs |
| 7 | Silverwood Planks | none | 0 | full cube; stairs base for Silverwood Stairs |
| 8 | Crimson Cult Banner (16 colours: meta 8 with colour in item NBT) | TileBanner | 0 | wall or standing; see section 2 |

Creative list: 0, 1, 2, 4, 5, 6, 7, 8 and then the 16 colour variants of meta 8. Meta 3 is not in the tab.

### 1c. BlockStoneDevice (registry blockStoneDevice, item BlockStoneDeviceItem)

Shared: stone material, hardness 3.0, resistance 25.0, sound group stone, tab Thaumcraft, full cube, tile entity by meta.

| Meta | Shown name (lang) | Tile entity | Light | Notes |
|---|---|---|---|---|
| 0 | Alchemical Furnace | TileAlchemyFurnace | 12 while burning, else 0 | excluded (furnace part) |
| 1 | Arcane Pedestal | TilePedestal | 0 | excluded (pedestal part) |
| 2 | Runic Matrix | TileInfusionMatrix | 10 | excluded (infusion matrix part) |
| 3 | Infusion Pillar | TileInfusionPillar | 0 | pillar; not read |
| 4 | Infusion Pillar | none | 0 | lang name only; no tile entity |
| 5 | Wand Recharge Pedestal | TileWandPedestal | 0 | not read |
| 6 | Infusion Pillar | none | 0 | lang name only; no tile entity |
| 7 | Infusion Pillar | none | 0 | lang name only; no tile entity |
| 8 | Compound Recharge Focus | none | 0 | |
| 9 | Node Stabilizer | TileNodeStabilizer | 0 | excluded (node device) |
| 10 | Advanced Node Stabilizer | TileNodeStabilizer | 0 | excluded (node device) |
| 11 | Node Transducer | TileNodeConverter | 0 | excluded (node device) |
| 12 | Arcane Spa | TileSpa | 0 | see GUI in section 2 |
| 13 | Focal Manipulator | TileFocalManipulator | 0 | not read |
| 14 | Flux Scrubber | TileFluxScrubber | 0 | not read |

Creative list: 0, 1, 2, 5, 8, 9, 10, 11, 12, 13, 14.

### 1d. Other registered blocks (properties not read yet)

Registration names from ConfigBlocks, one row per block. Metas come from lang keys. Hardness and resistance come from the constructor lines listed; tool, light, sound and drops are "not read" unless given.

| Registry name | Class | Shown name(s) by meta | Hardness / resist (ctor) | Notes |
|---|---|---|---|---|
| blockFluxGoo | BlockFluxGoo | Flux Goo | fluid, not set | fluid block |
| blockFluxGas | BlockFluxGas | Flux Gas | fluid, not set | fluid block |
| blockFluidPure | BlockFluidPure | Purifying Fluid | fluid | fluid block |
| blockFluidDeath | BlockFluidDeath | Liquid Death | fluid | fluid block |
| blockHole | BlockHole | Empty Space | 6000000 / hardness not set | unbreakable; light 0.7 |
| blockCustomOre | BlockCustomOre | 0 Cinnabar Ore, 1-6 Infused Stones, 7 Amber Bearing Stone | 1.5 / 5.0 | harvest pickaxe level 2 |
| blockCustomPlant | BlockCustomPlant | 0 Greatwood Sapling, 1 Silverwood Sapling, 2 Shimmerleaf, 3 Cinderpearl, 4 Ethereal Bloom, 5 Vishroom | not set | bush |
| blockMagicalLog | BlockMagicalLog | Greatwood Log, Silverwood Log | 2.5 / default | rotated pillar |
| blockMagicalLeaves | BlockMagicalLeaves | Greatwood Leaves, Silverwood Leaves | 0.2 / default | |
| blockArcaneFurnace | BlockArcaneFurnace | Infernal Furnace | not read | furnace part |
| blockAlchemyFurnace | BlockAlchemyFurnace | Advanced Alchemical Furnace | 3.0 / default | furnace part |
| blockTable | BlockTable | 0 and 1 Table, research table, 14 Deconstruction Table, 15 Arcane Worktable | 2.5 / default | |
| blockChestHungry | BlockChestHungry | Hungry Chest | 2.5 / default | |
| blockCandle | BlockCandle | 16 colours of Tallow Candle | 0.1 / default | light 0.95 (candle) |
| blockJar | BlockJar | 0 Warded Jar, 1 Brain in a Jar, 2 Node in a Jar, 3 Void Jar | 0.3 / default | light 0.66 |
| blockArcaneDoor | BlockArcaneDoor | Arcane Door | 15.0 (or -1 when warded stone is on) / 999 | |
| blockLifter | BlockLifter | Arcane Levitator | 2.5 / 15.0 | |
| blockAiry | BlockAiry | 0 Aura Node, 1 Nitor, 2 and 3 Glimmer of Light, 4 Warding Aura, 5 Energized Aura Node, 10 Static Field, 11 Sapping Field, 12 Impassable | not set / default | cloth sound; generated by the lamps |
| blockCrystal | BlockCrystal | 0-6 crystal clusters, 7 Strange Crystals | 0.7 / 1.0 | light 0.5 |
| blockCosmeticOpaque | BlockCosmeticOpaque | Amber Block, Amber Bricks, Warded Glass | 1.5 / 5.0 | |
| blockCosmeticSolid | BlockCosmeticSolid | 16 metas (totems, tiles, stone blocks, ancient stone, pedestal) | 2.0 / 10.0 | |
| blockMirror | BlockMirror | Magic Mirror (0), Essentia Mirror (6) | 1.0 / 10.0 | |
| blockTaint | BlockTaint | Crusted Taint, Tainted Soil, Block of Flesh | ctor lines 40-47, not read | |
| blockTaintFibres | BlockTaintFibres | Fibrous Taint, Tainted Grass, Tainted Plant, Spore Stalk, Mature Spore Stalk | ctor lines 39-49, not read | |
| blockManaPod | BlockManaPod | Mana pod (no lang key) | not set | |
| blockTube | BlockTube | 8 tube and valve metas (see tubes part) | ctor 56-63, not read | excluded (tubes part) |
| blockWarded | BlockWarded | Warded Stone Block | ctor 38-44, not read | |
| blockMagicBox | BlockMagicBox | Old Urn / Abandoned Crate are loot; magic box not in lang | 2.5 / default | |
| blockEldritch | BlockEldritch | 0 Eldritch Altar, 1-2 Eldritch Obelisk, 3 Capstone, 4 Glowing Crusted Stone, 5 Glyphed Stone, 7 Ancient Doorway, 8 Locking Mechanism, 9 Crusted Opening, 10 Runed Stone | 50.0 / 20000 | |
| blockEldritchPortal | BlockEldritchPortal | Eldritch Portal | not set | portal |
| blockEldritchNothing | BlockEldritchNothing | (lang key blockPortalNothing not in table) | 6000000 / hardness not set | light 0.2 |
| blockEssentiaReservoir | BlockEssentiaReservoir | Essentia Reservoir | 2.0 / 17.0 | |
| blockStairsArcaneStone / Greatwood / Silverwood / Eldritch | BlockCosmeticStairs | Arcane Stone Stairs, Greatwood Stairs, Silverwood Stairs, Ancient Stone Stairs | base block hardness | stair shape |
| blockSlabWood / blockDoubleSlabWood | BlockCosmeticWoodSlab | Greatwood Slab, Silverwood Slab | 2.0 / 5.0 | slab, double slab |
| blockSlabStone / blockDoubleSlabStone | BlockCosmeticStoneSlab | Arcane Stone Slab, Ancient Stone Slab | 2.0 / 10.0 | slab, double slab |
| blockLootUrn | BlockLoot | Old Urn | 0.15 / 0.0 | urn sound; render type 1 |
| blockLootCrate | BlockLoot | Abandoned Crate | 0.15 / 0.0 | render type 2 |
| blockEldritchNothing | BlockEldritchNothing | see above | | |

Not yet in the table: blockWoodenDevice and blockMetalDevice are in 1a to 1c. Block classes whose constructors were not read: BlockTaint, BlockTaintFibres, BlockTube, BlockWarded, BlockManaPod, BlockMagicBox. Block classes not yet listed by lang: BlockFluidDeath/Pure metas, the 72 class count was not completed.

## 2. Behaviour of the device blocks

### 2a. Arcane Bellows (BlockWoodenDevice meta 0, TileBellows)

- Shape: a box 14.4 pixels wide and deep (inset 1.6 px per side), full height 16 px.
- Facing: the stored orientation (0-5) is set on placement; used to find the furnace in front of it.
- Saved data: orientation (byte) and a flag that it is next to a vanilla furnace.
- Behaviour: on the server, every 2 ticks while not powered by redstone, if the tile in front is a vanilla furnace with fuel burning (burn timer between 1 and 198), it adds 1 to the burn timer (speeds the furnace). On the client it animates an inflation value between 0.35 and 1.0 (step 0.075 down, 0.025 up) and plays a sound when fully inflated.
- Redstone: powered blocks stop the animation and the furnace boost.
- Multiple bellows: a static helper counts neighbouring bellows that point at a tile, used by the furnaces part.
- GUI: none.

### 2b. Arcane Ear (BlockWoodenDevice meta 1, TileSensor)

Not read. Full-cube shape from the block bounds method. Tile behaviour, sensing range and output: unverified.

### 2c. Arcane Pressure Plate (metas 2 and 3, TileArcanePressurePlate)

- Shape: meta 2 is a plate 14 px wide (inset 1 px), 1 px tall. Meta 3 is the same footprint, 0.5 px tall.
- Saved data: setting (byte) and an owner (inherited from the owned-tile base).
- Behaviour: the tile itself does not tick (no update loop). Its setting byte is sent to clients on update. Redstone and entity detection: not read (unverified).
- GUI: none.

### 2d. Arcane Bore Base (meta 4, TileArcaneBoreBase) and Arcane Bore (meta 5, TileArcaneBore)

- Base: full cube, a facing from the stored orientation (default side 2). Ticking is off. It is a multiblock partner: it stores the orientation, drains essentia (the drawEssentia method moves essentia out of its neighbours toward the bore), and accepts wand interaction.
- Bore: its bounds stretch 1 pixel toward the orientation side (positive side adds 1 px on that axis, negative side subtracts 1 px). Orientation default is 1.
- Bore tile: ticks; keeps a 2-slot inventory (contents), a fortune value, a speed value, an area and a current radius. It digs in a spiral out to a maximum radius of 2 at start, and repairs items with a repair cost in essentia (items per vis 20). Redstone: the gettingPower method stops digging when powered (unverified details).
- Saved data: orientation, base orientation, inventory, pause counters, repair vis, fortune, speed, area, dig progress.
- GUI: ContainerArcaneBore and GuiArcaneBore (inventory, 2 slots, plus player inventory). Slot coordinates not read.
- Wand: right click with wand sets orientation or focus (unverified).

### 2e. Crimson Cult Banner (BlockWoodenDevice meta 8, TileBanner)

- Shape: wall banner is a plate 2 blocks tall (32 px) by 0.25 block thick, sitting on the wall side given by the tile's facing value (four values 0, 4, 8, 12; which compass side each is: unverified). Standing banner is a 0.33 to 0.66 wide post, 2 blocks tall.
- Facing: wall banners use the tile's facing; standing banners use the rotation stored in the tile.
- Colour: 16 colours via the item's colour NBT tag.
- Saved data: wall flag and facing.
- Render: ModelBanner, not read in detail.

### 2f. Arcane Lamp (BlockMetalDevice meta 7, TileArcaneLamp)

- Light 15. Shape: standard full cube (not read).
- Facing: stored orientation (0-5), saved.
- Behaviour: every tick on the server, picks a random point within 16 blocks in x and z and within 16 blocks in y (clamped to 5 up to surface plus 4), and if that point is air and not already an aura light, and the sky light there is below 9, places a Glimmer of Light block (blockAiry meta 3). Range: a cube of about 32 blocks across. Essentia use: none.
- Removing: removeLights clears the aura lights in a 31-block cube (only meta 3).
- Redstone, GUI: none.

### 2g. Lamp of Growth (meta 8) and Lamp of Fertility (meta 13)

Light 15 when charges > 0, else 8. Tiles TileArcaneLampGrowth and TileArcaneLampFertility implement essentia transport. Charges, essentia use, range and effect: not read (next step).

### 2h. Item Grate (meta 5 open, meta 6 closed, TileGrate)

Tile is a sided inventory with 16 functions. Not read.

### 2i. Arcane Spa (BlockStoneDevice meta 12, TileSpa)

GUI: GuiSpa (a GuiContainer with a fluid render and a button) with ContainerSpa (which has a break time and a click handler). Slots and tile logic: not read.

### 2j. Flux Scrubber (meta 14), Mnemonic Matrix / Brain Box (BlockMetalDevice meta 12, TileBrainbox)

- Brain box: a facing (default unknown), saved in NBT as a byte; never ticks. Its GUI and item effects: not read.
- Flux scrubber: TileFluxScrubber, essentia transport. Not read.

## Oddities and bugs

1. Thaumatorium metas 10 and 11 drop meta 9 (Alchemical Construct) items, not thaumatorium items. Recommendation: port drops explicitly to the thaumatorium item; keep the thaumatorium excluded from this part.
2. Stone device meta 3, 4, 6 and 7 share the Infusion Pillar name but meta 4, 6, 7 have no tile entity. Recommendation: port meta 3 as the pillar; treat 4, 6, 7 as plain blocks or drop them (unverified which the original intends).
3. Wooden device meta 3 has no lang key (unnamed variant). Recommendation: name it "Arcane Pressure Plate (low)" or similar; record in the ticket.
4. Metal device meta 6 (closed grate) has the same tile as meta 5 but drops the open grate; keep drops equal to the open grate.
5. Block classes BlockTaint, BlockTaintFibres, BlockTube, BlockWarded, BlockManaPod and BlockMagicBox had constructor lines but properties were not read (unverified).

## Unverified or not finished

- Section 1d: most properties of the registered non-device blocks were not read; hardness is given only where the constructor was read.
- Sections 2b, 2h, 2i, 2j and the lamp charge/essentia details of 2g were not read.
- Vis Charge Relay, Focal Manipulator and Wand Recharge Pedestal tiles were not read.
- Sound group names are given as words (metal-like, stone, wood, cloth); the exact sound events are unverified.
