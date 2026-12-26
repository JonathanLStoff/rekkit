# Thermal Expansion: energy facts

Source: `assets/decompiled/ThermalExpansion-[1.7.10]4.1.5-248` (units RF; the 1.4.7 build in `assets/decompiled/thermalexpansion` used MJ). Paths are under `cofh\thermalexpansion\`. `UNSURE` = not read. `p1` = from the first pass, not re-read in the second pass (nothing read in the second pass contradicted it). Obfuscated names (`func_...`) are the Java's own; `Class#func_xxx` is the method at that line.

Loss rule: conduits and tesseracts lose 0% in the port (see `planning/classic-bug-policy.md`).

## Conflicts settled by the Java

- Dynamo default redstone control. The first pass said new items carry the `generalRedstoneControl` augment; the second said the control mode is DISABLED. Both hold: `BlockDynamo#initialize` (172-174) puts `TEAugments.generalRedstoneControl` in `defaultAugments[0]` when `defaultRedstoneControl`, and `ItemBlockDynamo#setDefaultTag` (line 20) sets `ControlMode.DISABLED`. The value of `defaultRedstoneControl`: UNSURE (declaration not read).
- Dynamo light. `TileDynamoBase#getLightValue` (91-93): 7 when active, else 0. `TileDynamoMagmatic#getLightValue` (34-36): 14 when active, else 0. First pass had both UNSURE.
- Cell side modes. 0 not connected, 1 output (extracts), 2 input (accepts). `TileCell#getNumConfig` (356-358) returns 3, so there are three modes; `decrSide` (329-334) wraps mod 3. The first pass's "mode 2 UNSURE" is settled.
- Cell recipes. First pass listed them and the second said "not read". This pass read `BlockCell#postInit` (211-298); the first pass matches it.
- Cell registry name. `TileCell#initialize` (43-46) registers `thermalexpansion.Cell`, as the first pass said.
- Cell light. `TileCell#getLightValue` (74-76) = min(8, scaled stored to 9): 0-8.
- Enervation and steam block fuel values. `blockRedstoneRF` and `blockCoalRF` are not read; the first pass's 640000 and 480000 are `p1` and unverified.

## Dynamos (block/dynamo)

### Blocks, tiles, items

- `BlockDynamo extends BlockTEBase`, 5 types. Meta = `Types` ordinal. Internal names `steam, magmatic, compression, reactant, enervation` (`BlockDynamo#NAMES` 40). Enum order (0 STEAM, 1 MAGMATIC, 2 COMPRESSION, 3 REACTANT, 4 ENERVATION): `p1` from `BlockDynamo#Types`; the enum is not re-read.
- Tile per meta (`BlockDynamo#func_149915_a`, p1): `TileDynamoSteam`, `TileDynamoMagmatic`, `TileDynamoCompression`, `TileDynamoReactant`, `TileDynamoEnervation`. Tile IDs `thermalexpansion.DynamoSteam`, `...DynamoMagmatic`, `...DynamoCompression`, `...DynamoReactant`, `...DynamoEnervation`, each registered by the tile's `initialize()`.
- `BlockDynamo#initialize` (165-187): calls `TileDynamoBase.configure()` and the five tiles' `initialize()`, sets `defaultAugments[0]` (see conflicts), builds one default-tagged stack per type and registers them as custom item stacks `dynamoSteam`, `dynamoMagmatic`, `dynamoCompression`, `dynamoReactant`, `dynamoEnervation`.
- Creative tab (`BlockDynamo#func_149666_a` 91-95): one stack per type, all always listed, each with the default tag.
- `enable` per type and `Dynamo.<Name>` config (p1, `BlockDynamo` static). Block ID config and `BlockTEBase`: UNSURE.
- Item tooltip (`ItemBlockDynamo#func_77624_a` 37-53): owner; shift: access; `info.thermalexpansion.dynamo.generate`; the per-type `info.thermalexpansion.dynamo.<NAME>`; steam adds `info.thermalexpansion.dynamo.steam.0`; RS control info. Item name `func_77667_c`: UNSURE.
- Item default tag (`ItemBlockDynamo#setDefaultTag` 18-24): facing 1, RS control DISABLED, default energy tag (`EnergyHelper.setDefaultEnergyTag`), augments from `BlockDynamo.defaultAugments`.

### Config (`TileDynamoBase#configure`, 63-76, p1)

- `Security` / `Dynamo.All.Securable` = true: dynamos are securable (`TileDynamoBase#enableSecurity` 96-98).
- Per meta `Dynamo.<Name>` / `BasePower` default 80, clamped to 10..160, then rounded down to a multiple of 10. This is `maxPower`.
- Base energy config (`TileTEBase$EnergyConfig#setParamsDefault`, `TileTEBase.java:217-225`), with P = BasePower:
  - maxPower = P (80); minPower = P / 10 (8); maxEnergy = P * 500 (40000)
  - minPowerLevel = maxEnergy / 10 (4000); maxPowerLevel = 9 * maxEnergy / 10 (36000)
  - energyRamp = maxPowerLevel / P (450)
- Fields (`TileDynamoBase` 40-61, read): `MAX_FLUID` 4000 (43), `SLOTS` {0} (44), `FUEL_MOD` 100 (45), `energyMod` 1 (60), `fuelMod` 100 (61), `energyStorage` = `EnergyStorage(0)` replaced from config (55), `augments[4]` and `augmentStatus[4]` (58-59), `enableSecurity` true (41).

### Shape, facing, placement

- Bounding boxes (`BlockDynamo` static 256-283, p1): body `Cuboid6(0,0,0 -> 1,0.625,1)`; coil `Cuboid6(0.25,0.5,0.25 -> 0.75,1.0,0.75)`. Indexes 0-5 are the body for each facing, 6-11 the coil. Selection `func_149743_a` (78-89) adds both for the tile's facing.
- `TileDynamoBase.facing` is a byte, default 1 (48). `getFacing` (563-565), `setFacing` (612-614).
- Six facings: `allowYAxisFacing` (567-569) returns true.
- `rotateBlock` (571-610, read): client returns false; refused when an entity is inside the block's box (576-583). With an adjacent energy receiver: steps facing+1..+5 mod 6 and takes the first side that has an adjacent receiver from that side, else refuses. With none adjacent: next facing mod 6. Each change refreshes neighbours and syncs.
- `isSideSolid` (129-137, p1): solid only on the face that points at the facing side.
- Placement (`func_149689_a` 98-107, p1): reads augments and `Energy` from the item NBT, `installAugments()`, `setEnergyStored(Energy)`.
- Breaking (`getItemStackTag` 150-163, p1): the item keeps `Energy` and the augments (`writeAugmentsToNBT`), and the default augment is in the item too.
- Right-click (`func_149727_a` 110-115, p1): a held fluid container fills the tank (`FluidHelper.fillHandlerWithContainer`) when the tile is an `IFluidHandler`; otherwise the GUI.
- `onWrench` (100-103) and `blockPlaced` (105-119): not read.

### Textures

- Icons (`BlockDynamo#func_149651_a` 140-147): `thermalexpansion:dynamo/Dynamo_Coil_Redstone` and per type `dynamo/Dynamo_Steam`, `Dynamo_Magmatic`, `Dynamo_Compression`, `Dynamo_Reactant`, `Dynamo_Enervation`.
- Active icon (`TileDynamoBase#getActiveIcon` 256-258): the water fluid icon (p2). `TileDynamoCompression#getActiveIcon` (64-66): the fill icon of `renderFluid` (lava). `TileDynamoReactant#getActiveIcon` (82-84): `renderFluid.getFluid().getIcon()`.
- Which face uses which sprite (`getIcon`): UNSURE.
- GUI textures: `thermalexpansion:textures/gui/dynamo/Dynamo<Type>.png` (`GuiDynamo*` class constant, e.g. `GuiDynamoSteam` line 12).

### Redstone control (`TileRSControl`, read this pass)

- Every dynamo extends `TileDynamoBase extends TileRSControl` (`TileRSControl` 21-132). `rsMode` default DISABLED (`TileRSControl` 25).
- `onNeighborBlockChange` (27-34): `isPowered` = world power at the tile; on a change, when `sendRedstoneUpdates()`, sends the RS packet and calls `onRedstoneUpdate()` (`onRedstoneUpdate` is empty here).
- `redstoneControlOrDisable` (40-42, final): true when `rsMode.isDisabled()` or `isPowered == rsMode.getState()`. Every dynamo tick gates generation on it (`func_145845_h` 136-170).
- `setControl` (103-110, final): sets `rsMode`; on the client sends the config packet to the server, on the server sends the update to clients.
- `ControlMode` values in this tree: DISABLED (dynamo and machine items, `ItemBlockDynamo.java:20`, `TileDynamoBase.java:505`) and LOW (`ItemBlockCell.java:24`, `ItemBlockEnder.java:23`). HIGH is not used here. The enum itself is not in this decompile (CoFHCore): `isDisabled`, `getState`, the ordinal order and the meaning of LOW are UNSURE. Stored as a byte ordinal (`ControlMode.values()[getByte()]`, e.g. `TilePlateExcursion.java:165`).

### Augments (`TileDynamoBase#installAugment` 441-501, p1)

- `augments[4]` (slots), `augmentStatus[4]`, booleans `augmentRedstoneControl`, `augmentThrottle`, `augmentCoilDuct` (50-52).
- DYNAMO_EFFICIENCY: `fuelMod += DYNAMO_EFFICIENCY_MOD[level]`. Rejected if the same augment also has DYNAMO_OUTPUT.
- DYNAMO_OUTPUT: `energyMod = max(energyMod, DYNAMO_OUTPUT_MOD[level])`; max transfer = max(maxExtract, maxPower * 2 * OUTPUT_MOD); `fuelMod -= DYNAMO_OUTPUT_EFFICIENCY_MOD[level]`.
- DYNAMO_COIL_DUCT: sets `augmentCoilDuct`; effect UNSURE.
- DYNAMO_THROTTLE: needs GENERAL_REDSTONE_CONTROL installed first (else rejected); sets `augmentThrottle` (used by `calcEnergyAugment`).
- GENERAL_REDSTONE_CONTROL: sets `augmentRedstoneControl`.
- ENDER_ENERGY: empty branch.
- Duplicate level or broken chain rejects the augment (`hasDuplicateAugment` 419-429, `hasAugmentChain` 431-439, p1).

Augment values (`TEAugments`, read this pass):

| Table (`TEAugments`) | Values (index 0..3) | Used for |
|---|---|---|
| `DYNAMO_EFFICIENCY_MOD` (17) | 0, 10, 25, 50 | `fuelMod` add (levels 1-3) |
| `DYNAMO_EFFICIENCY_MOD_SUM` (18) | 0, 10, 35, 85 | sum for the tooltip (use site UNSURE) |
| `DYNAMO_OUTPUT_MOD` (19) | 1, 2, 4, 8 | `energyMod` (levels 1-3 = 2, 4, 8) |
| `DYNAMO_OUTPUT_EFFICIENCY_MOD` (20) | 0, 15, 10, 5 | `fuelMod` subtract |
| `DYNAMO_OUTPUT_EFFICIENCY_SUM` (21) | 0, 15, 25, 30 | sum (use site UNSURE) |

- `NUM_DYNAMO_EFFICIENCY` = 3, `NUM_DYNAMO_OUTPUT` = 3 (10-11).
- Item registration (`TEAugments#initialize` 74-117): `generalRedstoneControl` meta 32 (`addAugmentData(32, ..., 1)`), `dynamoCoilDuct` meta 48 (data 1), `dynamoThrottle` meta 49 (data 2), `dynamoEfficiency[i]` meta 64+i (i = 0..2, data `1+i, 0`), `dynamoOutput[i]` meta 80+i (data `1+i, 0`). Meaning of the second data argument: UNSURE.
- Augment recipes (`TEAugments#postInit` 119-124): `generalRedstoneControl` = `" I "`, `"IXI"`, `" I "`, I `nuggetTin`, X `dustRedstone`; `dynamoCoilDuct` = same shape, I `nuggetLead`, X `ingotCopper`. Later recipes in postInit: UNSURE.
- `TEAugments.itemAugment` is an `ItemAugment` (`preInit` 70-72). `dynamoCoilDuct`, `dynamoThrottle` etc. are the `ItemStack` fields (31-34).

### Tick and generation (`TileDynamoBase`)

- `func_145845_h` (136-170, p1): 1. active, redstone allows, `canGenerate()`: `generate()` then `transferEnergy(facing)`. 2. active but blocked: deactivate, mark time. 3. inactive, redstone allows, `canGenerate()`: activate, `generate()`, `transferEnergy(facing)`. 4. otherwise `attenuate()`. 5. each time check compares `getScaledEnergyStored(15)` to the last value and notifies neighbours on change.
- `attenuate` (222-229, p1): not running and fuel > 0: `fuelRF -= 10` per time check, floor 0. Steam overrides.
- `transferEnergy(int)` (231-241, p1): pushes up to `min(maxExtract, stored)` RF per tick to the adjacent `IEnergyReceiver` on the facing side.
- `calcEnergy` (192-204, p1): inactive 0; augmentThrottle `calcEnergyAugment`; stored < minPowerLevel maxPower; stored > maxPowerLevel minPower; otherwise (maxEnergy - stored) / energyRamp.
- `calcEnergyAugment` (206-216, p1): stored >= maxEnergy 0; stored < minPowerLevel maxPower; stored >= maxEnergy - energyRamp 1; otherwise (maxEnergy - stored) / energyRamp.
- Stored energy is `energyStorage` (EnergyStorage), max = maxEnergy. `hasStoredEnergy` 218-220, `getScaledEnergyStored` 279-281.
- Fuel burn is `fuelRF`. `generate()` adds `calcEnergy() * energyMod` to stored each tick and burns the same amount of fuel.
- Comparator: `getComparatorInput` (87-89, read) returns `compareTracker`.
- Light: base 7 when active (see conflicts).

### Per-type generation (read this pass unless `p1`)

Each type's `canGenerate` and `generate` differ only in what it burns:

| Type | canGenerate | generate |
|---|---|---|
| Steam (`TileDynamoSteam`) | steam > 2000 mB: true; water < maxPower: false; else fuelRF > 0 or slot has a fuel value (63-71) | see below (86-121) |
| Magmatic (`TileDynamoMagmatic`) | fuelRF > 0 or tank >= 50 mB (39-41) | when fuelRF <= 0: `fuelRF += getFuelEnergy(fluid) * fuelMod / 100`, drain 50 mB; then `energy += calcEnergy * energyMod`, `fuelRF -= same` (44-53) |
| Compression (`TileDynamoCompression`) | fuelRF > 0: coolantRF > 0 or coolant >= 50; else coolantRF > 0 ? fuel >= 50 : (fuel >= 50 and coolant >= 50) (37-43) | refill fuel when fuelRF <= 0 (`getFuelEnergy * fuelMod / 100`, drain 50); refill coolant when coolantRF <= 0 (`getCoolantEnergy * fuelMod / 100`, drain 50); then energy += calc * energyMod and fuelRF, coolantRF each reduced by the same amount (46-61) |
| Reactant (`TileDynamoReactant`) | fuelRF > 0: reactantRF > 0 or slot has reactant; else reactantRF > 0 ? tank >= 50 : (tank >= 50 and slot has reactant) (52-58) | when fuelRF <= 0: `fuelRF += getFuelEnergy * reactantMod / 100 * fuelMod / 100`, drain 50. When reactantRF <= 0: `reactantRF += (getReactantEnergy(slot) / 100) * fuelMod`, `reactantMod = getReactantMod(slot)`, consume slot. Then energy += calc * energyMod; fuelRF and reactantRF each reduced by it (61-79) |
| Enervation (`TileDynamoEnervation`) | fuelRF > 0, or `getEnergyValue(slot) > 0` (46-48) | when fuelRF <= 0: if slot is an `IEnergyContainerItem`, its whole stored energy goes to fuelRF and the item is kept; else `getEnergyValue * fuelMod / 100` goes in and the item is consumed. Then `energy += min(fuelRF, calc * energyMod)`, fuelRF reduced by that (51-69) |

- Steam generate (`TileDynamoSteam#generate` 86-121, read):
  - If steam >= 2000 + steamAmount * energyMod: energy += calc * energyMod; steam drained by energy / 2. If fuelRF > 0: steam is filled from the steam tank's input, fuelRF -= 2 per steam mB; water drained on the time check.
  - Else: when fuelRF <= 0 and the slot has an item, `fuelRF += getEnergyValue(item) * fuelMod / 100` and the item is consumed. If fuelRF > 0: steam filled, fuelRF -= 2 per mB, water drained on the time check. If steam > 2000: energy += min((steam - 2000) * 2, calc) * energyMod, steam drained by energy / 2.
- Steam attenuate (`TileDynamoSteam#attenuate` 74-83, read): on each time check, `fuelRF -= 10` (floor 0) and `steamTank.drain(minPower)`.
- Steam fuel values (`TileDynamoSteam#getEnergyValue` 252-271; statics 37-41, p1): coal 48000 (config `Fuels.Steam` / `coal`); charcoal 32000 (`charcoal`); block of coal `blockCoalRF` (UNSURE; first pass 480000); wooden blocks (material wood) 4500 (`wood`); one special item and saplings `otherRF`; other burnable items `GameRegistry.getFuelValue(stack) * 10 * 3 / 2`. `addFuel(stack, rf)` (243-250, p1): accepted if rf in 640..200,000,000.
- Magmatic: tank 4000 mB (`tank`), render fluid lava 1000 (25-27, p1). Fuels (`Fuels.Magmatic`, `FuelManager#parseFuels` 60-69, p1): lava 180000; pyrotheum 2000000; any other listed fluid 180000; the fluid must be registered.
- Compression: fuel and coolant tanks 4000 mB each, render lava 1000 (28-30, p1). `getFuelEnergy(FluidStack)` (211-213) = `fuels.get(fluid)`, 0 for null; `getCoolantEnergy` (215-217) = `coolants.get(fluid)`. Fuel values (`Fuels.Compression`, p1): coal 1000000; biofuel 500000; bioethanol 500000; fuel 1500000; oil 150000; other 500000. Coolants (`Coolants`, p1): water 400000; cryotheum 4000000; ice 2000000; other 400000. Coolants are used only here.
- Reactant: tank 4000 mB, render lava 1000 (39-41, p1). `reactantMod` is set from the item on each consume; its field default: UNSURE. Fluids (`Fuels.Reactant`, p1): redstone 600000; glowstone 750000; mobessence 500000; sewage 12000; sludge 12000; seedoil 250000; biomass 450000; creosote 200000; other 200000. Items (static 250-256, p1): sugar 16000; gunpowder 160000; blaze powder 640000; ghast tear 1600000; nether star 6400000.
- `getReactantMod` (246-248, p2): 100 for any reactant stack, 0 for none.
- Enervation: no tank (32-34, p1). `getEnergyValue` (138-151, read): redstone item = `redstoneRF` (64000, `Fuels.Enervation` / `redstone`, p1); blockRedstone item = `blockRedstoneRF` (UNSURE; first pass 640000); an `IEnergyContainerItem` gives its stored energy (simulated extract); else 0. `isItemValid` on the slot is `getEnergyValue > 0` (`ContainerDynamoEnervation#isItemValid` 20-22).
- Magmatic, compression, reactant and enervation keep the base `attenuate`; only steam overrides it.

### Recipes (`BlockDynamo#postInit` 189-246, read)

- Each type is a `RecipeAugmentable(output, defaultAugments, shape)` with shape `" C "`, `"GIG"`, `"IRI"`: C = `TEItems.powerCoilSilver`, R = `dustRedstone`, G and I per type:
  - STEAM: G `gearCopper`, I `ingotCopper`
  - MAGMATIC: G `gearInvar`, I `ingotInvar`
  - COMPRESSION: G `gearTin`, I `ingotTin`
  - REACTANT: G `gearBronze`, I `ingotBronze`
  - ENERVATION: G `gearElectrum`, I `ingotElectrum`
- Each recipe is gated by `enable[type]`. All five are secure recipes (`TECraftingHandler.addSecureRecipe`).

### Containers and GUI (read this pass)

- Slot: one fuel slot, index 0, at (44,35), added as `SlotValidated` in the Steam, Reactant and Enervation containers (`ContainerDynamoSteam#ContainerDynamoSteam` 14-18, `ContainerDynamoReactant#ContainerDynamoReactant` 14-18, `ContainerDynamoEnervation#ContainerDynamoEnervation` 14-18).
- Containers call `ContainerTEBase#ContainerTEBase(inv, tile)` (35-37), which is the form with augment slots and player inventory both true (39-55).
- Validators: Steam `getEnergyValue(stack) > 0` (20-22); Reactant `TileDynamoReactant.getReactantEnergy(stack) > 0` (20-22); Enervation `TileDynamoEnervation.getEnergyValue(stack) > 0` (20-22).
- Base GUI `GuiDynamoBase#func_73866_w_` (40-55): energy bar `ElementEnergyStored` at (80,18); `TabAugment`; `TabSecurity` when `enableSecurity() && isSecured()`; `TabRedstone`; `TabEnergy` when max energy > 0; `TabInfo`; `TabTutorial`.
- Steam GUI `GuiDynamoSteam#func_73866_w_` (21-28): `ElementFluidTank` at (8,9) = `getTank(0)` and at (152,9) = `getTank(1)`; flame `ElementDualScaled` 16x16 at (115,35), `Scale_Flame.png`. `updateElementInformation` (31-34): duration = `getScaledDuration(16)`.
- Reactant GUI `GuiDynamoReactant#func_73866_w_` (22-29): energy (80,18); fluid tank `getTank(0)` at (152,9); `ElementDualScaled` 16x16 at (115,35), `Scale_Alchemy.png`.
- Enervation GUI `GuiDynamoEnervation#func_73866_w_` (21-27): energy (80,18); `ElementDualScaled` 16x16 at (115,35), `Scale_Flux.png`. No tank.
- Magmatic GUI `GuiDynamoMagmatic#func_73866_w_` (19-22): fluid tank `getTank(0)` at (152,9).
- Compression GUI `GuiDynamoCompression#func_73866_w_` (19-23): fluid tanks `getTank(0)` at (8,9) and `getTank(1)` at (152,9).
- The other GUI bodies (`updateElementInformation` of the base is 64-67; tabs' drawing) are UNSURE.

## Energy cells (block/cell)

### Blocks and tiers

| Meta | Name | Hardness (`BlockCell` 41) | Resistance (42) | Capacity RF (`TileCell` 32) | Send = Recv RF/t (30-31) | Rarity (`ItemBlockCell#func_77613_e` 57-68) |
|---|---|---|---|---|---|---|
| 0 | creative | -1 (unbreakable) | 1200 | infinite (stored as -1) | 100000 | epic |
| 1 | basic | 5 | 15 | 400000 | 200 | common |
| 2 | hardened | 15 | 90 | 2000000 | 800 | common |
| 3 | reinforced | 20 | 120 | 20000000 | 8000 | uncommon |
| 4 | resonant | 20 | 120 | 80000000 | 32000 | rare |

- `BlockCell extends BlockTEBase`, metas 0 CREATIVE, 1 BASIC, 2 HARDENED, 3 REINFORCED, 4 RESONANT (`BlockCell#Types`); names `creative, basic, hardened, reinforced, resonant`.
- Tile: `TileCell(meta)` with `type` = meta (`TileCell` default type 1, 41). Creative meta uses `TileCellCreative extends TileCell` (`thermalexpansion.CellCreative`, `TileCellCreative#initialize` 13-15). Basic and above `TileCell`, registered as `thermalexpansion.Cell` (`TileCell#initialize` 43-46).
- `BlockCell#initialize` (190-209): calls `TileCell.initialize()` and `TileCellCreative.initialize()`, makes one stack per type, default tag per stack (`ItemBlockCell.setDefaultTag(stack, 0)`), registers custom stacks `cellCreative`...`cellResonant`.
- Creative tab (`BlockCell#func_149666_a` 70-79): when `enable[0]`, a creative stack with energy -1; for metas 1-4, two stacks each: empty and full (`TileCell.CAPACITY[meta]`).
- Per-meta enable: `BlockCell` static `enable[]` (config `Recipe.Enable`, as for dynamos, p1).
- Hardness and resistance feed `BlockTEBase` (ctor not read).
- Placement (`BlockCell#func_149689_a` 82-104): meta 0 with creative not enabled is removed. If the item has NBT: stored energy, `Send` and `Recv` go to the tile's `energySend` and `energyReceive`. Facing from the placer (`determineXZPlaceFacing`); side modes rotated from the item's facing (91-99). Then base placement (owner, redstone control).
- Break (`BlockCell#getItemStackTag` 167-182): base tag, then `ReconfigurableHelper.setItemStackTagReconfig` (side config), `Energy` = stored, `Send` = `energySend`, `Recv` = `energyReceive`.

### Items and NBT

- `ItemBlockCell implements IEnergyContainerItem`; `setDefaultTag` (19-29, p2): facing 3; side cache = creative `DEFAULT_SIDES` or `TileCell.DEFAULT_SIDES`; RS control LOW (`ItemBlockCell.java:24`); `EnergyHelper.setDefaultEnergyTag`; `Send` = `MAX_SEND[meta]`, `Recv` = `MAX_RECEIVE[meta]`.
- `receiveEnergy` (109-127, read): creative returns 0; else `min(amount, capacity - stored, MAX_RECEIVE[meta])`, added to `Energy` unless simulated.
- `extractEnergy` (129-147, read): creative returns the requested amount (infinite); else `min(amount, stored, MAX_SEND[meta])`.
- `getEnergyStored` (149-155), `getMaxEnergyStored` (157-159): bodies UNSURE beyond the outline.
- Durability bar (43-55): `getMaxDamage` = capacity; `getDisplayDamage` = capacity - stored; `isDamaged` (53-55).
- Rarity (57-68) and tooltip (70-107, shift for details): owner, access; `info.cofh.charge: stored / capacity RF` (creative prints the literal `1.21G RF`); `send/receive: S/R RF/t`; RS control info.
- `TileCell#readPortableTagInternal` 180-200 and `writePortableTagInternal` 203-209: NBT `Type`, `Tracker`, `Send` and `Recv` clamped to the tier maxima; storage from `CAPACITY[type]` and `MAX_RECEIVE[type]`; meter reset (220-229 read).

### Capacity, send, receive (config, `TileCell` 29-32 and 382-404, p1)

- Config section `Cell.<Name>`: `Capacity`, `MaxSend`, `MaxReceive` (creative: `MaxValue`). Clamps: capacity >= old/10 and <= next tier's capacity; send and receive >= old/10 and <= old*1000 (creative `MaxValue` the same).
- Security: `Security` / `Cell.All.Securable` default true (`enableSecurity`).

### Sides and transfer (`TileCell`, read)

- Side cache (`sideCache` byte per face, read in `TileCell#func_145845_h`): 0 not connected, 1 output (extracts), 2 input (accepts). Checked by `receiveEnergy` (needs 2), `extractEnergy` (needs 1), `canConnectEnergy` (needs > 0).
- Default sides (`TileCell.DEFAULT_SIDES` 33): `{1, 2, 2, 2, 2, 2}`: side 0 (bottom) output, the rest input. Creative: all six `1` (`TileCellCreative` 11).
- `getNumConfig(side)` (356-358) = 3. `setSide(side, mode)` (345-353): sets when the value differs and is below `getNumConfig`; sends the server update. `incrSide` (337-342): steps mod 3. `decrSide` (329-334): adds 2 and takes mod 3.
- Facing: `rotateBlock` (322-326): base rotate then refresh neighbours. `allowYAxisFacing` false (317-319): horizontal facing only.
- Tick (`func_145845_h` 99-133, server only): refresh neighbours if not cached; if `redstoneControlOrDisable()`: round-robin from `outputTracker` over the six sides, `transferEnergy(side)` while stored > 0; `outputTracker` +1 mod 6 each tick. Each time check: comparator level `getScaledEnergyStored(15)` (0-15) sent when it changes; light sent and `updateLighting` when it changes.
- `transferEnergy(side)` (140-150): only mode-1 sides; pushes `min(energySend, stored)` into the neighbour's `receiveEnergy` from the opposite side (`VALID_DIRECTIONS[side ^ 1]`); the stored amount drops by what the neighbour took. No loss term.
- `receiveEnergy(dir, amount, sim)` (294-298): refused (0) if the side is not mode 2; else `energyStorage.receiveEnergy(min(amount, energyReceive), sim)`.
- `extractEnergy(dir, amount, sim)` (300-304): refused if the side is not mode 1; else `energyStorage.extractEnergy(min(amount, energySend), sim)`.
- `canConnectEnergy` (307-309): true when the side mode > 0.
- Comparator `getComparatorInput` (70-72): the stored 0-15 level. Light `getLightValue` (74-76): 0-8.
- Loss: none in this code. Recorded as 0%.
- Creative (`TileCellCreative`): tick (32-44): each tick every mode-1 side pushes `energySend` (100000) to the neighbour's `receiveEnergy`, not capped by stored (infinite). `transferEnergy` (47-53). `receiveEnergy` (62-64) returns `min(amount, energyReceive)` and stores nothing (void). `extractEnergy` (67-69) returns `min(amount, energySend)` on mode-1 sides. On load its stored value is set to its max (`func_145839_a` 56-59); its constructor sets stored to -1 (18, 23).
- `getLightValue`/`updateLighting`: the light is stored in `meterTracker`; a change calls `updateLighting` and sends a packet. `updateLighting` body: UNSURE.

### Recipes (`BlockCell#postInit` 211-298, read this pass)

- BASIC: `" I "`, `"IXI"`, `" P "`: I `ingotCopper`, X `BlockFrame.frameCellBasic`, P `TEItems.powerCoilElectrum`. Pulverizer (`PulverizerManager.addRecipe` 4000): redstone x8 (`Items.field_151137_ax`, the vanilla redstone dust by the 1.7.10 mapping, not checked in the tree) + lead x3 (`TFItems.ingotLead`).
- HARDENED (three recipes):
  - Shaped: `" I "`, `"IXI"`, `" P "`: I `ingotCopper`, X `frameCellHardened`, P coil electrum.
  - Upgrade from basic (`RecipeUpgradeOverride`): `" I "`, `"IXI"`, `" I "`: I `ingotInvar`, X `cellBasic`; `addInteger("Send", MAX_SEND[1], MAX_SEND[2])`, `addInteger("Recv", MAX_RECEIVE[1], MAX_RECEIVE[2])`.
  - Shaped alt: `"IYI"`, `"YXY"`, `"IPI"`: I `ingotInvar`, X `frameCellBasic`, Y `ingotCopper`, P coil electrum.
  - Pulverizer (4000): redstone x8 + `TFItems.ingotInvar` x3.
- REINFORCED: `" X "`, `"YCY"`, `"IPI"`: C `frameCellReinforcedFull`, I `ingotLead`, P coil electrum, X and Y `ingotElectrum`. No upgrade, no pulverizer.
- RESONANT (two recipes):
  - Shaped: same shape as reinforced, C `frameCellResonantFull`, I `ingotLead`, P coil electrum, X and Y `ingotElectrum`.
  - Upgrade from reinforced: `" I "`, `"IXI"`, `" I "`: I `ingotEnderium`, X `cellReinforced`; `Send` MAX_SEND[3] to [4], `Recv` MAX_RECEIVE[3] to [4]. No pulverizer.
- CREATIVE: no craft recipe (secure only).
- All five: `TECraftingHandler.addSecureRecipe`.
- `TileCell.MAX_SEND` / `MAX_RECEIVE` values: the table above.

### Textures

- Icons (`BlockCell#func_149651_a` 141-164): meters `CellMeter0`-`CellMeter8` (`thermalexpansion:cell/Cell_Meter_<n>`), `CellMeterCreative`; core/outer pairs `Cell0`/`Cell1` (creative outer/inner), `Cell2`/`Cell3` (basic), `Cell4`/`Cell5` (hardened), `Cell6`/`Cell7` (reinforced), `Cell8`/`Cell9` (resonant); `CellConfig_0` none, `CellConfig_1` orange, `CellConfig_2` blue, and the `CellConfig_CB_` set for colour-blind; `StorageRedstone` (`Cell_Center_Solid`).
- `TileCell#getTexture(side, layer)` (361-380): layer 0 is the bottom: `StorageRedstone` for types 0-1, else `FluidRedstone`; layer 1: `Cell` with index `type * 2`; layer 2: the side-mode config icon `textureSelection` with index `sideCache[side]`; layer 3: the front face (`facing`) shows `CellMeter<min(8, stored to 9)>`, other sides `textureSelection` index 0.
- Creative (`TileCellCreative#getTexture` 72-82): layer 0 `FluidRedstone`, layer 1 `Cell` index `type*2`, layer 2 config icon, front face `CellMeterCreative`.
- `textureSelection` is set by the colour-blind config (`BlockCell` 44-46: `CellConfig_` / `CellConfig_CB_`). Where it is set: UNSURE.
- Odd `Cell` indices (inner) and the layer that uses them: UNSURE.

### GUI and side tab

- `GuiCell(InventoryPlayer, TileEntity)` (31-37): `super(new ContainerTEBase(inv, tile), TEXTURE)`; name from the tile; `generateInfo("tab.thermalexpansion.cell", 2)`. Texture `thermalexpansion:textures/gui/Cell.png` (22-23).
- Container: the two-argument `ContainerTEBase` (augment slots and player inventory both true, 39-55). No item slot is added in `GuiCell` or in `TileCell` (none read); whether a cell has augment slots: UNSURE.
- Elements (`GuiCell` 42-48, p1; `updateElementInformation` 71-120, read in pass 2): `ElementEnergyStored` at (80,18) bound to the storage; tabs `TabRedstone`, `TabConfigCell`, `TabInfo`, `TabTutorial`, `TabEnergy`; `TabSecurity` when secured.
- Four buttons, all 14x14: DecRecv (28,56) and IncRecv (44,56) set receive; DecSend (118,56) and IncSend (134,56) set send. Sprite UV: dec `176,0` with hover `176,14` and press `176,28`; inc `190,0`, `190,14`, `190,28`.
- Button steps (`updateElementInformation`): none 50 / 10, Shift 1000 / 100, Ctrl 5 / 1 (Shift + Ctrl 10000 / 1000). Dec buttons active when `energyReceive` or `energySend` > 0; inc active when below `MAX_RECEIVE[type]` / `MAX_SEND[type]`.
- Foreground `GuiCell#func_146979_b` (174-236, read): labels `info.thermalexpansion.maxIn:` centred in the left half and `maxOut:` in the right half, both at y 32, colour 4210752; values `"<receive> RF/t"` and `"<send> RF/t"` at y 44, x starts at 20 (receive) and 110 (send): +6 each for a value below 10, below 100 and below 1000; -6 at 10000 or more; -3 at 100000 or more.
- Side tab `TabConfigCell` (`gui/element/TabConfigCell.java`): constructor (14-30) max width 100, max height 92, `TabConfiguration.defaultSide` as the default tab side; `addTooltip` shows `info.cofh.configuration` while closed.
- Side tab clicks `handleSideChange(side, button)` (106-124, read): Shift + click: if `side == facing`, `resetSides()`; else `setSide(side, 0)` (not connected). Plain click (button 0) `incrSide(side)` (mode cycles 0 to 1 to 2 to 0); button 1 `decrSide(side)`. Each click plays a click sound.
- Icons drawn on the tab (`IconSendOnly` etc.) and `drawBackground`/`drawForeground` of the tab: UNSURE.

## Tesseracts (block/ender, 1.7.10 tree)

Read: `BlockEnder`, `ItemBlockEnder`, `TileTesseract` (46-880, whole body), `GuiTesseract` (48-205), `TabConfigTesseract#onMousePressed`, `ContainerTEBase#ContainerTEBase`, `TileTesseract#addToRegistry`/`removeFromRegistry` (218-228). Not read: `RenderTesseract` bodies, `GuiBaseAdv` size, `BlockEnder` ctor.

### Block, item, recipe

- `BlockEnder extends BlockTEBase`; `enable` and `recipe` true (`BlockEnder` 36-37). Tesseract item = meta 0 (`initialize` 159-162). Tile registered as `thermalexpansion.Tesseract` (`TileTesseract#initialize` 73-75).
- Creative tab: one stack, default tag (`BlockEnder#func_149666_a` 51-55).
- Default NBT (`ItemBlockEnder#setDefaultTag` 22-29): RS control LOW (`ItemBlockEnder.java:23`), `Frequency` -1, `ModeItems` = `ModeFluid` = `ModeEnergy` = 1 (RECV).
- Recipe (`BlockEnder#postInit` 166-175), shaped `"BIB"`, `"ICI"`, `"BIB"`: C `BlockFrame.frameTesseractFull`, I `ingotSilver` (ore dict), B `ingotBronze` (ore dict). Also `TECraftingHandler.addSecureRecipe` (173): the secure variant, details UNSURE.
- Placement (`BlockEnder#func_149689_a` 58-97): server only; copies owner and access from the secure item (63-71), RS control (73-75), and if the item has `Frequency`, copies the three modes and frequency and joins the registry (78-91).
- Textures (`BlockEnder#func_149651_a` 123-129): icons `Tesseract` (`thermalexpansion:tesseract/Tesseract`), `TesseractInner`, `TesseractActive`, `TesseractInnerActive`, `SkyEnder`. Block icon `func_149691_a` (118-120) returns `Tesseract` for every side and meta: one texture on all faces. Render (`RenderTesseract` 35-70): UNSURE.
- Tile name key `tile.thermalexpansion.ender.tesseract.name` (`TileTesseract#getName` 81-83). Tile type 0 (85-87).
- Hardness, resistance, light, ctor: UNSURE.

### Tooltip (`ItemBlockEnder#func_77624_a` 47-79)

- Always: owner line, then `shift for details`. Shift: access info, two `info.thermalexpansion.ender.tesseract.0/.1` lines, `Frequency` (or "none" below 0), then Items, Fluid, Energy each showing a mode word, then RS control info.
- Mode words (`ItemBlockEnder.MODES` 15-20): index 0 Send, 1 Receive, 2 Send/Receive, 3 Blocked (`modeSend`, `modeRecv`, `modeSendRecv`, `modeBlocked`).

### Modes, frequency and access (`TileTesseract`)

- `TransferMode` (875-880): SEND 0, RECV 1, SENDRECV 2, BLOCKED 3. Per channel (items, fluid, energy) a byte, defaults RECV (69-71).
- Cycling: `incXMode`/`decXMode` wrap 0..3 (461-501).
- Send allowed in SEND or SENDRECV; receive in RECV or SENDRECV; BLOCKED neither (`modeSendX`/`modeReceiveX` 437-459).
- Frequency: int, -1 = none (68). `setFrequency` (672-684) accepts 0-999 and only if `access.isPublic()`. `clearFrequency` (686-698) only if public. Both remove and re-add the tile in the registry and mark the chunk dirty.
- Frequency is kept in the tile field and in NBT (`Frequency`, tile NBT 555-582, p2); placement copies it from the item NBT (78-91).
- Registry: `addToRegistry` (218-222) and `removeFromRegistry` (224-228) call `RegistryEnderAttuned.getRegistry().add(this)` / `.remove(this)`, server world only. The class `RegistryEnderAttuned` is not in this decompile (CoFHCore), so how the registry stores the tiles, whether it saves them, and `getLinkedItemOutputs`/`getLinkedFluidOutputs`/`getLinkedEnergyOutputs` bodies: UNSURE. Tiles join when placed with a frequency (122-127), leave on break (98-104, 117-120) and on chunk unload.
- Channel string (`getChannelString` 664-666): `_public_` when public, else the owner name lower-cased. Used for the frequency list.
- Access: the `AccessMode` enum is not in this decompile. `TileInventory` holds `access`, default `AccessMode.PUBLIC` (33); NBT key `Access` stored as the ordinal byte (`AccessMode.values()[getByte("Access")]`, 241); reset to PUBLIC at 251 (inside the NBT load 238-255). `setAccess` (392-396) and `getAccess` (398-400); `canAccess` (46-48), `isSecured` (50-52), `enableSecurity` (54-56). `TileTesseract#setAccess` (840-848) also sends the update and sets frequency -1 on the client; `setAccessQuick` (850-852). Constants other than PUBLIC: none are used anywhere in this tree, so their names and meanings (public, friends, private) are UNSURE.
- Owner: `isOwner` (188-190) compares the owner name. `setOwner` (413-435, TileInventory).
- Redstone: `sendRedstoneUpdates` true (90-92). Every transfer checks `redstoneControlOrDisable()` (lines 709, 738, 767, 788, 810). `TileRSControl` modes are in the dynamo section above.

### Items (`TileTesseract`)

- One slot (`func_70302_i_` 640-642). `getStackInSlot`, `decrStackSize`, `getStackInSlotOnClosing`, `setInventorySlotContents` (645-662): the slot always reads as empty. Setting it calls `sendItem`.
- Tick (`func_145845_h` 129-143): server only; if slot 0 has a stack, `sendItem` it; when empty, `callNeighborTileChange`.
- Insertion from the sides (`ISidedInventory`): `func_94128_d` (858-860) gives slot 0 when frequency != -1, redstone allows, `canSendItems`, and the slot is empty. `func_102007_a` (862-864) same test to insert; `func_102008_b` (866-868) false: no extraction. Outbound only by the tick.
- `sendItem` (323-359): round-robin over `RegistryEnderAttuned.getLinkedItemOutputs(this)`; each receiver with `canReceiveItems` (762-764: not already sending and `modeReceiveItems`) gets `receiveItem`. Leftover goes back into slot 0.
- `receiveItem` (766-785): requires redstone allowance; fills adjacent inventories that are not tesseracts (`isAdjacentInventory` 432-435, `Utils.isAccessibleOutput`, round-robin through `itemTrackerAdjacent`). Tesseract neighbours are skipped.
- Adjacent neighbours: cached per side (`updateAdjacentHandlers` 145-166, `updateAdjacentHandler` 168-186); fluid handler and energy receiver per side, skipping tesseracts.

### Fluid (`TileTesseract`)

- `fill` (809-817): accepted only if frequency != -1, redstone allows, `canSendFluid`, server world, non-null. Sends through `sendFluid` (284-321): round-robin over `getLinkedFluidOutputs`; each receiver with `canReceiveFluid` gets `receiveFluid`. Returns amount accepted.
- `receiveFluid` (737-756): requires redstone allowance; pushes into adjacent `IFluidHandler`s (`fill` on the side ^1) round-robin.
- `drain` (819-821) null; `canFill` true; `canDrain` false; `getTankInfo` `EMPTY_TANK_INFO` (835-837): no tank is shown.
- Buckets: none in this block's code.

### Energy (`TileTesseract`)

- `canConnectEnergy` true (805-807). `extractEnergy` 0 (793-795), `getEnergyStored` 0, `getMaxEnergyStored` 0 (797-803): the tesseract holds no energy.
- `receiveEnergy(ForgeDirection,int,boolean)` (787-791): if frequency != -1, redstone allows, `canSendEnergy`, server world: returns `sendEnergy(amount, simulate)`.
- `sendEnergy` (245-282): round-robin over `getLinkedEnergyOutputs`; each receiver with `canReceiveEnergy` gets `receiveEnergy`. Returns amount taken: `var4 - var1`, no loss term.
- `receiveEnergy(int,boolean)` (708-727): adjacent `IEnergyReceiver`s on the far side, round-robin, then `incrEnergyTrackerAdjacent`.
- Loss: none in this tree (`sendEnergy` 281). Policy: 0% loss for tesseracts (user decision).

### Redstone and GUI

- Redstone control is the `TileRSControl` base (read in the dynamo section). `RedstoneControlHelper` copies it to and from the item NBT (`writePortableTagInternal` 514-521, `readPortableTagInternal` 504-511).
- Tile NBT (`func_145841_b` 570-582, `func_145839_a` 555-567): `Item.Mode`, `Fluid.Mode`, `Energy.Mode` bytes; `Item.Adj`/`Item.Rem`, `Fluid.*`, `Energy.*` tracker ints; `Frequency`.
- Network: `getPacket` (585-592) sends the three modes and frequency; `handleTilePacket` (601-607) reads them; `handleTileInfoPacket` (610-637): `ALTER_NAME_LIST` (add/remove channel name) and `TILE_INFO` (sets modes, access, frequency, re-registers, neighbour update).
- `GuiTesseract` (48-55): `ContainerTEBase(inv, tile, false, false)`: no augment slots and no player inventory slots, so the GUI has no item slots. `drawInventory = false` (53). Texture `thermalexpansion:textures/gui/ender/Tesseract.png` (49). Screen size and GuiBaseAdv base: UNSURE.
- Tabs (57-68): TabRedstone, TabConfigTesseract, TabInfo, TabTutorial, and TabSecurity when `enableSecurity() && isSecured()`.
- Frequency field `tf_freq` at (102,27), 26x11, 3 digits, digits only (72-76). Name field `tf_name` at (8,43), 128x11, 30 chars (77).
- Buttons, all in Tesseract.png (79-107): assign (131,18) 20x20 UV 208,192 (hover 208,212, press 208,232); clear (151,18) 20x20 UV 228,192; add (139,40) 16x16 UV 208,128; remove (155,40) 16x16 UV 224,128. Assign enabled when the field is a number different from the current frequency; clear when frequency != -1; add and remove by name match (163-204).
- Frequency list `box_freq` (7,58) 130x104 (109-132); vertical slider `sl_freq` (140,58) 14x102 (145-149).
- Tab config (`TabConfigTesseract#onMousePressed` 60-108): click zone 18-82 x 16-40 (tab-relative). Items mode box x 24-40, y 20-36; fluid x 42-58; energy x 60-76. Left click next mode, right click previous, then sends `setTileInfo`. Background sprite at (18,16) (`drawBackground` 110-120). Icons `IconSendOnly`, `IconRecvOnly`, `IconSendRecv`, `IconBlocked` (`TabConfigTesseract` 19), drawn in `drawForeground` 122-193: UNSURE.

## Tanks (block/tank, 1.7.10 tree)

Read: `BlockTank` (35-36, 53-71, 74-105, 137-146, 169-212), `ItemBlockTank` (24-180, whole), `TileTank` (28-30 constants and fields, 40-120, 122-129, 131-177, 195-246, 265-317), `TileTankCreative` (8-64, whole). Not read: `RenderTank` (34-176), `BlockTEBase` icon and tile base, `FluidHelper.fillHandlerWithContainer`/`fillContainerFromHandler`, `RecipeUpgrade`, `FluidTankAdv`, `timeCheck` period, `updateLighting`, the `enable` config.

### Block and item

- `BlockTank extends BlockTEBase`, metas 0 CREATIVE, 1 BASIC, 2 HARDENED, 3 REINFORCED, 4 RESONANT (`BlockTank#Types` 223-229; names `creative`, `basic`, `hardened`, `reinforced`, `resonant`, 34).

| Meta | Name | Hardness (35) | Resistance (36) | Capacity mB (`TileTank` 30) | Rarity (`ItemBlockTank#func_77613_e` 32-43) |
|---|---|---|---|---|---|
| 0 | creative | -1 | 1200 | infinite (source) | epic |
| 1 | basic | 1 | 15 | 8000 | common |
| 2 | hardened | 3 | 90 | 32000 | common |
| 3 | reinforced | 4 | 120 | 128000 | uncommon |
| 4 | resonant | 4 | 120 | 512000 | rare |

- Creative tab (`BlockTank#func_149666_a` 63-71): creative listed only when `enable[0]`; metas 1-4 always listed (no enable check in the loop).
- Tile class: meta 0 gives `TileTankCreative` (only if `enable[0]`, else no tile and placement breaks the block, `func_149689_a` 75-76); others give `TileTank(meta)` (`func_149915_a` 53-61).
- Tile registry: `thermalexpansion.Tank` (`TileTank#initialize` 40-42), `thermalexpansion.TankCreative` (`TileTankCreative#initialize` 9-11).
- Item stack limit (`ItemBlockTank#getItemStackLimit` 24-26): 64 when the stack has no `Fluid` NBT, else `super` (value UNSURE).
- Fill and drain of the item only work on a stack of 1 or less (`fill` 99, `drain` 153).
- Item NBT: a `Fluid` compound (`FluidStack.writeToNBT`, with `Amount`). Stored fluid kept in the item.
- Item `fill` (`ItemBlockTank#fill` 98-150): simulate: min(capacity - stored, amount), or the full capacity if empty, 0 for a different fluid. Real fill writes the fluid into NBT, returns the amount taken.
- Item `drain` (152-180): returns min(stored, requested); on a real drain removes the `Fluid` tag (and the whole NBT when empty) unless the meta is creative (160-165).
- Placement (`BlockTank#func_149689_a` 74-89): copies the item's `Fluid` into the tile's tank and calls `calcLastDisplay`, then the base placement.
- Right-click (`BlockTank#func_149727_a` 92-105): base first; then fill the tank from a held container (`FluidHelper.fillHandlerWithContainer`); then fill the container from the tank (`fillContainerFromHandler`, with the tank's fluid); holding a fluid container does nothing more. Which containers: UNSURE (`FluidHelper`).
- Tooltip (`ItemBlockTank#func_77624_a` 45-86, shift for detail): fluid name in a colour by fluid rarity (grey common, yellow uncommon, aqua rare, magenta epic); creative shows `info.cofh.infinite` and `info.cofh.source`; others `info.cofh.level: amount / capacity mB`; empty shows `info.cofh.empty`.
- Item has no GUI and `IFluidContainerItem` is implemented (`ItemBlockTank` 15).

### Tile fluid rules (`TileTank`)

- `IFluidHandler`: `canFill` and `canDrain` true (294-300). `getTankInfo` returns one `FluidTankInfo` (302-304).
- `fill(side, stack, do)` (265-284): sides are ForgeDirection ordinals (DOWN 0, UP 1, N 2, S 3, W 4, E 5). In mode 1, a fill from DOWN with no tank below returns 0 (266-268). The tank stores what it can; from any side other than UP, the excess goes to the tank above (`adjacentTanks[1]`) with side DOWN (271-281). Returns total accepted.
- `drain(side, stack|int, do)` (286-292): refuses DOWN when mode 1 (returns null); otherwise drains own tank.
- `hasGui` false (227-229): no GUI. Info via `getTileInfo` (306-317): `info.cofh.fluid` name, `info.cofh.amount: amount/capacity mB`, or `info.cofh.empty`.
- NBT (232-246): `Type` byte, `Mode` byte, then the fluid tank's own NBT. Tank is rebuilt with `CAPACITY[Type]` on load.

### Auto-eject down (mode 1)

- `updateAdjacentHandlers` (145-177): side 0 (DOWN) fluid handler is stored; if it is a `TileTank`, `mode` becomes 1 and `adjacentTanks[0]` true. `mode` is not set back to 0 here, only sent to clients when it changes.
- `onWrench` (80-84): toggles `mode` between 0 and 1 and sends the update.
- `func_145845_h` (96-120), server only: if not cached, refresh neighbours; if `mode == 1`, `transferFluid()`; each `timeCheck`, sends a comparator change when `getScaledFluidStored(15)` moved (comparator 0-15 via `getComparatorInput` 61-63); each `timeCheckEighth` calls `updateRender`.
- `transferFluid` (131-143): if the tank has fluid and a handler is below, pushes `min(1000, amount)` mB per tick: the handler below is filled from UP, and only what it accepts is drained. So the auto-eject goes down, at most 1000 mB/tick, and it goes to any fluid handler below, not only a tank.
- Creative `transferFluid` (`TileTankCreative` 21-25): same gate, pushes 64000 mB per tick.
- `func_145843_s` (122-125): clears `cached` on break.
- `onNeighborBlockChange` and `onNeighborTileChange` (86-94): refresh the neighbours.

### Render and light

- `updateRender` (195-224): `lastDisplayLevel` = amount / capacity * 127 (0 when empty, at least 1 when not). Sent to clients when it moves by 4 or more (the code uses the literal 4) or when it becomes 0 or leaves 0.
- `RENDER_LEVELS` 128 (28-29): used by `RenderTank` (not read).
- `getLightValue` (65-78): fluid luminosity `L`; at or below 25% capacity `L >> 1`, at or above 75% `L`, linear between. 0 with no fluid.
- Comparator: 0-15 from fill level (`getScaledFluidStored` 127-129).

### Creative tank (`TileTankCreative`)

- Registered as `thermalexpansion.TankCreative`. Its tank holds a fluid type, not an amount: nominal 1000 mB (capacity array index 0).
- `fill` (28-41): refuses DOWN in mode 1 and horizontal sides (ordinals 2-5); from other sides, if the fluid differs from the stored one, sets the stored fluid to 1000 mB of the new fluid, sends the client update and re-renders; always returns 0 (never stores the fill).
- `drain` (44-52, stack): refuses DOWN in mode 1 and horizontal sides; returns a copy of the requested stack if it matches the stored fluid, else null.
- `drain` (55-63, int): same refusals; returns `new FluidStack(stored, amount)` for any amount, so it is infinite.
- Creative item: drain never reduces the NBT (`ItemBlockTank` 160). No recipe (not in `postInit`).

### Recipes (`BlockTank#postInit` 185-212, shaped unless marked)

| Output | Shape and ingredients |
|---|---|
| basic | `" G "`, `"GXG"`, `" G "`: G `blockGlass`, X `ingotCopper` |
| hardened | upgrade (`RecipeUpgrade`): `" I "`, `"IXI"`, `" I "`: I `ingotInvar`, X basic |
| hardened | shaped: `"IGI"`, `"GXG"`, `"IGI"`: I `ingotInvar`, G `blockGlass`, X `ingotCopper` |
| reinforced | upgrade: `" G "`, `"GXG"`, `" G "`: G `blockGlassHardened`, X hardened |
| reinforced | upgrade: `"IGI"`, `"GXG"`, `"IGI"`: G `blockGlassHardened`, I `ingotInvar`, X basic |
| resonant | upgrade: `" I "`, `"IXI"`, `" I "`: I `ingotEnderium`, X reinforced |
| resonant | upgrade: `"GIG"`, `"IXI"`, `"GIG"`: I `ingotEnderium`, G `blockGlassHardened`, X hardened |

- Each recipe is gated by `enable[type]`. Creative: no recipe. What `RecipeUpgrade` keeps (fluid, NBT): UNSURE.

### Textures (`BlockTank#func_149651_a` 137-146)

- Per type, six icons: `TankBottom`, `TankTop`, `TankSide`, each with an even index (`Blue`) and odd index (`Orange`): `thermalexpansion:tank/Tank_<Name>_<Part>_<Blue|Orange>`, `Name` title-cased. Icon ids `TankBottom<2t>`, `TankBottom<2t+1>`, and the same for Top and Side.
- Which colour a face or meta uses (`getIcon`, `RenderTank`): UNSURE.
- `BlockTank` has no own `func_149691_a`: the block icon comes from `BlockTEBase` (not read).

## Not read yet

- Dynamo: `BlockDynamo#Types` order and the `Types` enum body (order is `p1`); the declarations of `defaultRedstoneControl` and `defaultAugments`; `BlockTEBase` (block ID config, hardness, resistance); per-face sprite choice (`getIcon`); the Reactant `reactantMod` field default; the `blockRedstoneRF` and `blockCoalRF` values (first pass only); `addFuel` and the `Fuels.*` / `Coolants` tables (first pass only, from `FuelManager` and the config); the coil-duct effect (`installAugment`); `getScaledDuration` (287-289); `TileDynamoSteam.steamAmount`; the `ISidedInventory` method bodies (616-626); `hasDuplicateAugment`/`hasAugmentChain` and `installAugments` (first pass only); `ItemAugment`; TEAugments `postInit` lines after 124 and the meaning of the second `addAugmentData` argument; `GuiDynamoBase#updateElementInformation` (64-67) and the tab drawing.
- Cells: `RenderCell`; `TileCell#updateLighting`; `ItemBlockCell#getEnergyStored`/`getMaxEnergyStored` bodies; `textureSelection` setter; the side tab's icon drawing and `drawBackground`/`drawForeground` (`TabConfigCell`); `BlockTEBase` use of cell hardness.
- Tesseract: `RegistryEnderAttuned` (not in this decompile: CoFHCore), `AccessMode` enum (not in this decompile), `ControlMode` enum (not in this decompile: `isDisabled`, `getState`, ordinal order, LOW and HIGH meanings), the registry's `getLinked*Outputs` bodies, `RenderTesseract` bodies, `GuiBaseAdv` size, `BlockEnder` ctor, `TabConfigTesseract` icons.
- Tanks: `RenderTank`, `BlockTEBase` face mapping, `FluidHelper` container rules, `RecipeUpgrade` contents, `FluidTankAdv`, the `enable` config defaults, the tile's `timeCheck` period, `updateLighting`.
- Tree: `thermalexpansion/transport/block/BlockTeleport`, `TileTeleport`, `GridEnergy` (older tree); block/strongbox, block/cache, block/device, block/plate (`TilePlateTeleporter` and `TilePlateExcursion` are in the tree but not read this pass); the older `thermalexpansion/energy` (engines, restrictor) and `thermalexpansion/transport` (redstone energy conduit `BlockConduit`, `GridEnergy`).
