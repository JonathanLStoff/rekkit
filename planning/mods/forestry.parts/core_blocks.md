# Core blocks slice (forestry, 1.7.10 NEW = forestry_1.7.10-4.2.16.64)

Read: BlockSoil, BlockResourceOre, BlockResourceStorage, BlockRegistryCore, BlockCoreType, BlockBase, BlockForestry, BlockRegistry, BlockForestryFluid, Fluids (enum and constants), LiquidRegistryHelper, PipetteContents (addTooltip only), TileForestry (core methods), MachineDefinition (core methods), WorldGenerator, WorldGenMinableMeta, ItemLiquidContainer, ItemPipette, ItemRegistryFluids, EnumContainerType, PluginFluids (createFluid, createBlock, doInit), PluginFood (mead containers), ItemForestry, Config (generateApatiteOre only).
Not read: FluidHelper, TankManager, FakeTankManager, AccessHandler, WorldGenBase, BlockType*, BlockCore, BlockStructure, IMachineProperties*, the analyzer and escritoire tile entities, Config defaults.

### Core blocks: Soil

- Class `BlockSoil` (BlockSoil.java:26-206). Three metas: 0 humus, 1 bog earth, 2 peat (map ids soil_humus, soil_bog_earth, soil_peat). Hardness 0.5 (ctor), tickRandomly true, creative tab forestry.
- Type and stage come from meta: `type = meta & 3`, `maturity = meta >> 2`. `getTypeFromMeta`: type 1 gives BOG_EARTH while maturity < 3, PEAT once maturity is 3; every other type (including 2) reads as HUMUS. So a placed soil_peat (meta 2) behaves as humus in NEW; the peat stage is meta 1 with maturity 3. Peat as a placed block: not found in NEW.
- Tick: `tickRate` returns 500 (func_149738_a). `updateTick` acts only on the server, by type.
- Humus wear: `updateTickHumus`: if `isEnrooted` (scan the 3x3 at y+1 for a log, sapling or IGrowable, stopping at the centre block) then `degradeSoil`: 1 chance in 140 per tick to add one grade (meta grade = meta >> 2, up to 3). At grade 3 the block becomes dirt (Blocks.dirt meta 0), otherwise the meta is written and neighbours are notified.
- Bog earth matures: `updateTickBogEarth`: if `isMoistened` (water or flowing water anywhere in the 5x5 at the same y) then `matureBog`: 1 chance in 13 per tick to add one maturity stage, stops at 3 (which reads as PEAT).
- Growth: `canSustainPlant` is true only for Crop and Plains plant types on HUMUS (meta type != 1); bog earth and peat sustain nothing.
- Drops (`getDrops`): humus gives dirt; bog earth gives itself (meta 1, the same meta as stored); peat gives the peat item plus dirt.
- Harvest levels (BlockRegistryCore): shovel level 0 for metas 0 and 1; peat has no level set (not found).
- Meta is the saved value (`getDamageValue` = meta & 3).

### Core blocks: Ores and generation

- Class `BlockResourceOre` (BlockResourceOre.java:20-94). Metas: 0 apatite, 2 tin (ResourceType ordinal; copper meta 1 is vanilla copper, not ported). Hardness 3.0, resistance 5.0, pickaxe harvest level 1 (BlockRegistryCore), creative tab forestry. Ore dict names oreApatite, oreTin.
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

- Class `BlockForestryFluid` (BlockForestryFluid.java:29-190), one block per fluid from `Fluids.makeBlock()`. Registered in PluginFluids.createBlock as `forestry.fluid.<tag>`; the block exists only when the constant returns one (LEGACY_HONEY returns null: no block).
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

- Class `ItemLiquidContainer` (extends ItemForestry). Types `EnumContainerType`: GLASS, JAR, CAN, CAPSULE (name "waxCapsule"), REFRACTORY, BUCKET. Created by ItemRegistryFluids for each fluid and each type of `getContainerTypes()`, named type key + fluid key (can_ethanol, wax_capsule_ethanol, refractory_ethanol, bucket_ethanol). Each container holds 1000 mb (LiquidRegistryHelper default).
- Empties: `can_empty` (CAN), `wax_capsule_empty` (CAPSULE), `refractory_empty` (REFRACTORY), each an ItemLiquidContainer with no contents. Buckets empty to the vanilla bucket (setContainerItem). Registered with FluidContainerRegistry via LiquidRegistryHelper.
- Stack size: buckets 1 (ctor sets maxStack 1 on the bucket type); cans, capsules and refractory 64 (ItemForestry default).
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

- `BlockBase<T>` (BlockBase.java:37-232) and `MachineDefinition` (MachineDefinition.java:28-191) are the base of every Forestry machine block (other slices give the machine logic). `BlockForestry` sets hardness 1.5 and the forestry creative tab.
- Facing: `TileForestry.orientation` (default WEST when the NBT has none, else the saved ordinal). `rotate(axis)` changes it only for UP or DOWN (`getRotation(axis)`), any other axis returns false. The wrench calls `BlockBase.rotateBlock` which hands to the definition's `rotateBlock`, which hands to the tile. `rotateAfterPlacement`: yaw * 4 / 360 + 0.5, & 3: 0 NORTH, 1 EAST, 2 SOUTH, 3 WEST (the player faces the machine).
- Setting a new orientation marks a network update, and neighbour and light updates at the block (setOrientation).
- Textures per side: `MachineDefinition.getIcon` remaps the side by orientation: WEST swaps 2<->4, 3<->5 and maps 0 to face 6 and 1 to face 7; EAST swaps 2<->5, 3<->4 (sides 0 and 1 map to 6 and 7); NORTH swaps 2<->3, 4<->5; SOUTH is the identity. `faceMap` from `setFaces`.
- Bounding box per definition (setBoundingBox); the block with a TESR is not opaque and does not render as a normal block (isOpaqueCube and renderAsNormalBlock are both !hasTESR); `getUseNeighborBrightness` is hasTESR.
- Activation (`onBlockActivated`): shift-click returns false (the block places normally). The access check: a usable player (TileUtil.isUsableByPlayer) only; a filled fluid item in hand (not an empty bucket) is handled by FluidHelper.handleRightClick when the tile is a fluid handler and the player may alter; else on the server the GUI opens when `allowsViewing`, otherwise the chat message "for.chat.accesslocked" with the owner name.
- Breaking (`breakBlock`, server only): an IInventory tile drops its inventory (InventoryUtil.dropInventory), TileForestry.onRemoval, and ISocketable sockets are dropped.
- Tick offset: `TileForestry.tickCount` starts at nextInt(256) and is incremented each tick; `updateOnInterval(n)` is tickCount % n == 0 (so each machine's interval fires at its own offset). Server ticks `updateServerSide`, client `updateClientSide`; a pending network update is sent after each tick.
- Access: `AccessHandler` (owner and shared rights) is on the tile; `onSwitchAccess` re-notifies neighbours when the mode changes to or from SHARED.
- Saved NBT (TileForestry.writeToNBT and readFromNBT): inventory, access handler, Orientation.
- Inventory sides: TileForestry forwards slot rules to the internal inventory adapter (canSlotAccept, isLocked, getAccessibleSlotsFromSide, canInsertItem, canExtractItem). Which sides give or take is the adapter's job (not read; each machine slice).
- Comparator: not found in these classes (BlockBase and TileForestry do not override getComparatorInputOverride); keep it out of the base.
- Energy and fluid sides: none in the base; each machine slice gives them.

### Core blocks: Analyzer and escritoire

Claimed by the workbenches slice (its contract ticket covers both ids); not built or contracted here.

- `BlockCoreType` enum (BlockCoreType.java:11-50): ANALYZER (meta 0, TileAnalyzer) and ESCRITOIRE (meta 1, TileEscritoire); both implement IMachinePropertiesTESR (the machine base, TESR path). The tile entities and GUIs are other slices.
- Block id `core` is registered by BlockRegistryCore (BlockCore, 7 lines, not read beyond the class).
