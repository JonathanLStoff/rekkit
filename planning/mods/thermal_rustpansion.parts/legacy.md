# Thermal Rustpansion 1.4.7: what only the old version has

Source: `assets/decompiled/thermalexpansion` (Thermal Rustpansion 2.2.2.2, Minecraft 1.4.7; `ThermalExpansion#` = `ThermalExpansion.java`). Newer 1.7.10 source: `assets/decompiled/ThermalExpansion-[1.7.10]4.1.5-248` and `assets/decompiled/ThermalDynamics-[1.7.10]1.2.1-172`. Newer wins where both have a feature.

Config ids: block ids start at `PropsCore` `BLOCK_ID_START = 2001`, item ids at `ITEM_ID_START = 20001` (`PropsCore` lines 7-8). Each block and item id is read from config (`configTE.getBlockId("block.…")`, `getItemId("item.…")`), so the exact default number of each is UNSURE: read the config defaults before writing an id.

## 1. Map: blocks and items

### Blocks (registered with `GameRegistry.registerBlock`)

| Config key | Class | Registered at | Variants (meta) | Newer 1.7.10 |
|---|---|---|---|---|
| `block.core.ore` | `BlockOre` (`ItemBlockOre`) | `ThermalExpansion#` line 205 | ore meta 0-4: copper, tin, silver, lead, nickel (`ThermalExpansion#` lines 240-244) | same in newer (UNSURE: meta order there) |
| `block.energy.engine` | `BlockEngine` (`ItemBlockEngine`) | `ThermalExpansionEnergy#initialize` line 68 | `Engines.Types`: STEAM 0, MAGMATIC 1 (`Engines.java` lines 40-43; meta = ordinal, UNSURE: not read in `BlockEngine#createNewTileEntity`) | old only as a block; newer has dynamos `TileDynamoSteam`, `TileDynamoMagmatic` (section 4) |
| `block.energy.storage` | `BlockEnergyCell` (`ItemBlockEnergyCell`) | `ThermalExpansionEnergy#initialize` line 69 | UNSURE | same in newer (energy cell; UNSURE) |
| `block.factory.machine` | `BlockMachine` (`ItemBlockMachine`) | `ThermalExpansionFactory#` line 226 | `Machines.Types`: FURNACE, PULVERIZER, SAWMILL, SMELTER, CRUCIBLE, TRANSPOSER, ICE_GEN, ROCK_GEN, WATER_GEN, AUTOCRAFT (`Machines.java` lines 187-198; meta = ordinal, UNSURE) | Furnace, Pulverizer, Sawmill, Smelter, Crucible, Transposer: same in newer (UNSURE). ICE_GEN 6, ROCK_GEN 7, WATER_GEN 8, AUTOCRAFT 9: renamed Precipitator, Extruder, Accumulator, Assembler (section 3b) |
| `block.factory.tank` | `BlockTank` (`ItemBlockTank`) | `ThermalExpansionFactory#` line 227 | UNSURE | same in newer (`cofh\thermalexpansion\block\tank\BlockTank`) |
| `block.factory.glass` | `BlockHardenedGlass` (`ItemBlockHardenedGlass`) | `ThermalExpansionFactory#` line 228 | UNSURE | newer `BlockGlass` (`block\simple\BlockGlass`): same block (meta 0 hardened glass); illuminated meta 1 is new (section 3b) |
| `block.factory.rockwool` | `BlockRockwool` (`ItemBlockRockwool`) | `ThermalExpansionFactory#` line 229 | UNSURE | same in newer (`block\simple\BlockRockwool`) |
| `block.transport.conduit` | `BlockConduit` (`ItemBlockConduit`) | `ThermalExpansionTransport#initialize` line 134 | `Conduits.Types`: ENERGY, LIQUID (`Conduits.java` lines 9-12) | old only; moved to ThermalDynamics in 1.7.10 (ducts, section 2) |
| `block.transport.teleport` | `BlockTeleport` (`ItemBlockTeleport`) | `ThermalExpansionTransport#initialize` line 135 | `Teleporters.Types`: ENERGY, LIQUID, ITEM (`Teleporters.java` lines 18-22) | newer `TilePlateTeleporter` (`block\plate`); UNSURE that it is the same |

### Tile entities (`GameRegistry.registerTileEntity`)

| Old id | Class | Newer 1.7.10 |
|---|---|---|
| `thermalexpansion.energy.EngineSteam` | `TileEngineSteam` (extends `TileEngineRoot`) | `TileDynamoSteam` |
| `thermalexpansion.energy.EngineMagmatic` | `TileEngineMagmatic` (extends `TileEngineRoot`) | `TileDynamoMagmatic` |
| `thermalexpansion.energy.EnergyStorage` | `TileEnergyCell` | same in newer (UNSURE) |
| `thermalexpansion.factory.Furnace` | `TileFurnace` | same in newer (UNSURE) |
| `thermalexpansion.factory.Pulverizer` | `TilePulverizer` | same in newer (UNSURE) |
| `thermalexpansion.factory.Sawmill` | `TileSawmill` | same in newer (UNSURE) |
| `thermalexpansion.factory.Smelter` | `TileSmelter` | same in newer (UNSURE) |
| `thermalexpansion.factory.Crucible` | `TileCrucible` | same in newer (UNSURE) |
| `thermalexpansion.factory.Filler` | `TileTransposer` | same in newer (UNSURE) |
| `thermalexpansion.factory.IceGen` | `TileIceGen` | renamed: `TilePrecipitator` (section 3b) |
| `thermalexpansion.factory.RockGen` | `TileRockGen` | renamed: `TileExtruder` (section 3b) |
| `thermalexpansion.factory.WaterGen` | `TileWaterGen` | renamed: `TileAccumulator` (section 3b) |
| `thermalexpansion.factory.PortableTank` | `TilePortableTank` | UNSURE |
| `thermalexpansion.transport.ConduitEnergy` | `TileConduitEnergy` | old only (ThermalDynamics ducts) |
| `thermalexpansion.transport.ConduitLiquid` | `TileConduitLiquid` | old only (ThermalDynamics ducts) |
| `thermalexpansion.transport.TeleportEnergy` / `TeleportLiquid` / `TeleportItem` | `TileTeleportEnergy`, `TileTeleportLiquid`, `TileTeleportItem` | UNSURE |

### Items

| Config key or call | Class / source | Id:meta | Newer 1.7.10 |
|---|---|---|---|
| `itemComponent.addItem(96, 0, "energyConduit", 1)` | `ItemTE#addItem` (`core\item\ItemTE.java` lines 28-54) | energyConduit: damage 96 (`ThermalExpansionTransport#loadItems` line 163) | UNSURE (conduit item moved to ThermalDynamics) |
| same | same | teleportFrame empty: damage 128 (line 164); teleportBase full: damage 129 (line 165) | UNSURE |
| same | same | energy frame empty/full (`ProxyEnergyClient` 64-65); machine frame (`ProxyFactoryClient` 76) | UNSURE |
| `item.transport.multimeter` | `ItemMultimeter` (`ThermalExpansionTransport#initialize` line 136) | meta 0, icon 225 (`loadItems`, line 166) | same in newer (`cofh\thermalexpansion\item\tool\ItemMultimeter`) |
| `item.core.material` via `itemMaterial.addItem(n, icon, name)` | `ThermalExpansion#` lines 245-262 | dustIron 0 (icon 0), dustGold 1, dustObsidian 3, dustCopper 32, dustTin 33, dustSilver 34, dustLead 35, dustNickel 40, dustPlatinum 41, dustElectrum 38, dustInvar 39, dustBronze 36, dustBrass 37, ingotCopper 64, ingotTin 65, ingotSilver 66, ingotLead 67, ingotNickel 68 | UNSURE per name; the metal set is shared with other mods (check the shared list) |
| `item.core.wrench` | `ItemWrench` (`ThermalExpansion#` line 159) | UNSURE | UNSURE |
| `item.core.painter` | `ItemPainter` (line 160) | UNSURE | UNSURE |
| `item.core.liquid` | liquid item (line 163) | UNSURE | UNSURE |
| `item.factory.*` | `ItemFactory.METAS`: SCHEMATIC 0, CRAFTINOMICON 1, SKETCHPAD 2 (`ItemFactory.java` lines 47-51) | UNSURE | UNSURE |
| Upgrades | `ItemUpgrades` (extends `ItemFactory`), `UpgradeIds` (`ItemUpgrades.java` lines 175-179), `UpgradeBoosters` | UNSURE | UNSURE |

## 2. Conduits (old energy and liquid conduits)

In 1.7.10 these are ThermalDynamics ducts (`cofh\thermaldynamics\duct\energy\EnergyGrid`, `duct\fluid\FluidGrid`, `multiblock\MultiBlockGrid`). The old facts below are what differs.

### Shared block: `BlockConduit` (`transport\block\BlockConduit.java`)

- One block id, two variants: energy and liquid. Enabled per variant by config `transport.conduit.energy` and `transport.conduit.liquid`, both default `true` (`ThermalExpansionTransport#` lines 94-95). A disabled variant is not in the creative list (`BlockConduit#a(int, tj, List)`, lines 48-54) and has no recipe (`ThermalExpansionTransport#loadRecipes` lines 175-187).
- Item stacks: energy = damage `0` (`Conduits.ITEM_ENERGY`), liquid = damage `4096` (`Conduits.ITEM_LIQUID`) (`Conduits.java` lines 6-7). `Conduits.NAMES` also lists `"item"`, but `Conduits.Types` has no item variant, so no item conduit exists in code. Surprising: the variant is an item damage value of 4096, not a block metadata value. How the tile is chosen from it: `BlockConduit#createNewTileEntity` (lines 34-42) UNSURE (not read).
- Texture: `BlockConduit#a(int side, int metadata)` returns `224` for every side (lines 224-226): one texture on all faces. That `224` is an index into `TEXTURE_BLOCKS` is UNSURE (`PropsCore` `GLASS_TEX_ID = 224` has the same value; not confirmed as the same sheet).
- Selection box (`BlockConduit#b_`, lines 144-175): 0.25 block inset on each side whose `sideConfig` is 0 (not connected). The core is a cube; arms reach the sides that are connected.
- Light: `TileConduitRoot#getLightValue` returns 0 (lines 17-19); `BlockConduit#getLightValue` (lines 219-222) UNSURE.
- Dismantle (`BlockConduit#dismantleBlock`, lines 237-253) and `canDismantle` (256-258): UNSURE beyond this.
- Redstone: UNSURE. `TileConduitRoot` extends `TileEntity` and implements only `IPaintableTile`, not `IRedstoneControl`; no redstone handling was seen in the conduit methods read.

### Tile: `TileConduitRoot` (`transport\tileentity\TileConduitRoot.java`)

- Fields: `sideConfig` is a 6-byte array indexed by side (the index-to-face order is UNSURE: `ForgeDirection` order assumed, not read); `mode` is 1 byte (`ModeInfo`: OUTPUT 0, INPUT 1); `outputTracker` 1 byte; `paintInfo` (paint block, `IPaintableTile`).
- `SideInfo`: NONE 0, CONDUIT 1, OTHER 2 (`TileConduitRoot.java` lines 128-132). Side state 2 is a machine side (`TileConduitEnergy#transferEnergy` checks `sideConfig[side] == 2`); state 1 links a neighbour conduit; state 0 is closed.
- `LiquidRenderInfo`: EMPTY, LOW, LOW_MED, MEDIUM, MED_HIGH, HIGH, FULL (7 levels) (lines 113-120).
- Bug: `TileConduitRoot#s` (lines 21-31) runs `for (int s = 6; s < 6; s++)`, so the `sideConfig` reset never runs. UNSURE whether this shows in play (it runs only when `conduitInvalid`).

### Energy conduit: `TileConduitEnergy` (`transport\tileentity\TileConduitEnergy.java`)

- Joins a `GridEnergy` (`transport\GridEnergy.java`, 16 methods, not read) and a `PowerProviderGrid` (`PowerProviderGrid.java` lines 9-84).
- Loss: `PowerProviderGrid.conduitEnergyLoss = 0.95` (default), set from config `transport.conduit.energy.loss`, default `5` percent (`ThermalExpansionTransport#` lines 100, 108-109: `loss = 1 - tweak/100`). `PowerProviderGrid#addEnergy` multiplies every energy added to the grid by 0.95 (lines 41-47). `receiveEnergyWithoutLoss` (lines 77-83) skips it.
- Storage: `maxNodeStorage = 500` per node; grid max = nodes × 500 (`setMaxEnergyStored`, lines 33-38). Grid `powerLoss` 0, `powerLossRegularity` 72000 (lines 14-15).
- Machine transfer (`TileConduitEnergy#transferEnergy(side, availableEnergy)`, lines 407-423): only to a side in state 2 with a powered tile; the request is `min(powerRequested, maxStored - stored)`, capped by the available energy; the energy is drawn from the grid with `useEnergy(0, max, true)`. Whether `useEnergy` adds a second loss: UNSURE (`PowerProvider#useEnergy` not read).
- Average transfer: `getAverageTransfer` (lines 425-437) averages the `energySent` list (for the multimeter readout).
- Wrench: `changeMode` (lines 203-211) flips `mode` between 0 and 1 on a node and recomputes the grid; `wrenchAction` returns false (lines 214-216): the wrench does nothing on a side. `isNode` is set by `checkIfNode` (lines 378-405, not read).
- `canConnectTo` returns `true` for any energy conduit (lines 243-245): every adjacent energy conduit connects.

### Liquid conduit: `TileConduitLiquid` (`transport\tileentity\TileConduitLiquid.java`, 555 lines, 36 methods)

- Fields: `liquidID`, `liquidMeta`, `liquidLevel`, `liquidAmount`, `lastWriteStorage`, `updateDelay = 4` (ticks); uses `GridLiquid` (`transport\GridLiquid.java`, 420 lines, 20 methods, not read) and `LiquidTankGrid` (`transport\LiquidTankGrid.java`, not read).
- Description packet: `l()` (lines 38-47) sends mode, the 6 `sideConfig` bytes, liquid id, meta and level; `sendDescPacket` (lines 49-53) sends to players within 192 blocks (`NETWORK_UPDATE_RANGE`).
- Throughput, loss and connection rules: see "Liquid grid rules" and "Liquid conduit tile: rules" below.

### Recipes (`ThermalExpansionTransport#loadRecipes`, lines 169-187)

- Energy conduit (4 items): `IGI`, I = `ingotElectrum`, G = `blockGlass` (old `ThermalExpansionFactory.blockGlass`). Plus a transposer fill: empty conduit + 50 mB of the fluid item → energy conduit, 80 energy (`addFillRecipe(80, …)`).
- Liquid conduit (4 items): `IGI`, I = `ingotCopper`, G = `blockGlass`.
- Teleport frame empty: `IGI`, `GXG`, `IGI`, I = `ingotTin`, G = `blockGlass`, X = `up.n` (lines 189-197); transposer fill to full with 1000 mB (energy 1600).
- Multimeter (`ThermalExpansionTransport#` lines 166): `C C` / `LPL` / ` G `, C = `ingotCopper`, L = `ingotLead`, P = `ThermalExpansion.powerCoilElectrum`, G = `gearTin`.

Not read yet for section 2: `TileConduitLiquid#checkConnections`, `onNeighborBlockChange`, `placeBlock`, `breakBlock`, `checkIfNode`, `updateGrid`, `canConnectTo`, `onChunkUnload`, `fill`/`drain`; `TileConduitEnergy#placeBlock`, `checkConnections`, `updateGrid`, `getAdjacentPoweredTiles`; `GridEnergy#getNodeEnergy`, `recalcProvider`, `changeMode`; `GridLiquid#changeMode`, `destroy`, `recalcTank`; `LiquidTankGrid#fill`, `drain`; `ItemBlockConduit`; `RenderBlockConduit#generateLiquidModels`, `getRenderData`; `PowerProviderAdv`; `PowerProvider#useEnergy`.

### Energy grid rules (read: `GridEnergy`, `transport\GridEnergy.java`)

- Node lists: `addNode` (35-55) puts a conduit in `outputList` if its `mode == 0` (OUTPUT) or `inputList` if `mode == 1` (INPUT), removes it from the other list, then `addEnergy`, `recalcProvider`, `updateConnections`. Serve order is list insertion order.
- `transferEnergy(theCond)` (83-111): runs only for the first node in `outputList`, and only if the grid store > 0. Share per node = `getNodeEnergy()` (171-177, not read: UNSURE whether it is store ÷ node count). Each node in `outputList` order gets its share: it offers the energy to its sides, starting at its `outputTracker` up to side 5, then 0 up to the tracker. Each side call is `TileConduitEnergy#transferEnergy(side, remaining)` (section 2 above). The tracker moves on with `increaseTracker` (113-127): the next side with `sideConfig > 1` (a machine side; state 1 link sides are skipped), round-robin, or 0 if none. Up to 20 samples go to `energySent` when `trackEnergy` is set.
- No loss inside the grid: `addEnergy` (66-71) moves `tempEnergyStored` into the provider with `addEnergyWithoutLoss`, so the 5 % conduit loss of section 2 applies where energy is added from outside (`PowerProviderGrid#addEnergy`), not on the grid's own moves.
- Split and merge: `setNewGrid` (129-155) moves every conduit, output node and input node into `newGrid` and adds the old store to it with `addEnergyWithoutLoss`; the old grid's lists become null. That is how two grids join, and how a broken cable hands its store to the remaining grid.
- Destroy (`destroy`, 157-169): when the grid has energy, sets each output and input node's `tempEnergyStored` to the node share; the nodes put it back on their next `addEnergy`. The grid's own store is not cleared here: UNSURE whether that doubles energy if the share is store ÷ nodes (needs `getNodeEnergy`).
- Not read: `GridEnergy#getNodeEnergy` (171-177), `recalcProvider` (179-182), `contains`, `isFirst`, `updateRender`, `changeMode` (73-81), `removeConduit`, `removeNode`.

### Liquid grid rules (read: `GridLiquid`, `transport\GridLiquid.java`, and `LiquidTankGrid`)

- Throughput comes from the fluid's viscosity: `setLiquidData` (36-59) sets `liquidThroughput` = `LiquidRegistry.getLiquidViscosity` clamped to 1..200 (0 or less becomes 100); `liquidPerConduit` = 5 × that. The viscosity lookup itself is UNSURE (not read).
- Effective throughput per tick, `getLiquidThroughput` (345-358): 0 if the grid tank is empty; full `liquidThroughput` when the store is ≥ 3/4 of capacity; half when ≤ 1/4; linear in between: half + half × (amount − cap/4) / (cap/2).
- Push: `transferLiquid(theCond)` (148-237) runs for the first node of `outputList` only, and only if the tank holds liquid. `distAmount` = min(grid amount ÷ output count, throughput). Each output node gets `distAmount`, offered to its sides from its `outputTracker` on, round-robin (`TileConduitLiquid#transferLiquid(side, amount)`: not read). Leftover (`amount % count`) is only used when `distAmount` is 0: it goes to outputs from a random start index (`theCond.k.t.nextInt`), wrapping around, until used up.
- Pull: when the first `inputList` node runs and the tank is below capacity, each input node extracts from its sides in round-robin order, random start index first (`TileConduitLiquid#extractLiquid(side)`: not read, so the per-tick amount is UNSURE).
- Node lists: `addNode` (76-101) and `addLiquid` (126-136): the conduit's own liquid (`liquidAmount`, `liquidID`) goes into the tank, or `fillWithoutLoss` if the tank already holds a liquid; the conduit's amount is then 0.
- Shares: `getSharedAmount` (320-324) = amount ÷ conduit count, the first conduit also takes the remainder.
- Split and merge: `setNewGrid` (255-281) moves all conduits and nodes into `newGrid`, calls `recalcTank`, `fillWithoutLoss` of the old liquid into the new tank, then gives the old grid an empty `LiquidTankGrid(0, this)`. Liquid is not lost on a merge or split of a connected network.
- Not read: `GridLiquid#changeMode` (138-146), `destroy` (283-318), `recalcTank`, `removeConduit`, `removeNode`, `setLiquidData` callers, `updateRender` (364-419), `LiquidTankGrid#fill`/`drain` (45-114: capacity and pressure rules).

### Liquid conduit tile: rules (read: `TileConduitLiquid`)

- Tick (`g`, 306-326; server only): if a node, `myGrid.transferLiquid(this)` runs every tick (section above). Every 4 ticks (`updateDelay`, when world time mod 4 = 0) it calls `updateRender` and copies the grid's `liquidID`, `liquidMeta`, `liquidLevel` into the tile; it sends a description packet only when one of those changed.
- Push to a machine (`transferLiquid(side, available)`, 461-479): only on a side with `sideConfig == 2` and an `ITankContainer` neighbour. It simulates `fill` with the offered amount, then `fill`s for real with `myGrid.myTank.drain(amountSent)`. Returns the amount accepted.
- Pull from a machine (`extractLiquid(side)`, 481-499): only if the block is loaded, on a side with `sideConfig == 2`. `maxInput` = min(tank capacity − grid amount, `liquidThroughput`) (the raw viscosity, not `getLiquidThroughput`). Sets or adds to the grid tank by `drain(maxInput, true)`.
- Connect (`updateConnections`, 328-350): each side in state 0 that faces a liquid conduit of the same grid becomes state 1 on both ends (`SIDE_OPPOSITE`).
- Wrench on a side (`wrenchAction`, 223-253): only a side in state 0 facing a liquid conduit. Links if the two conduits hold the same liquid or the neighbour is empty: both sides become 1 and the grids merge via `setNewGrid`. If this conduit is empty and the neighbour holds liquid, the grids merge the other way. A different liquid is refused (returns false). The wrench never sets state 2 or clears a link here: the link is cut by the break/check code (UNSURE: `checkConnections`, 256-270, not read).
- Mode (`changeMode(player)`, 212-220): only on a node (`isNode`): flips `mode` 0 ↔ 1 (OUTPUT, INPUT), calls `myGrid.changeMode`, then `checkConnections` and a description packet. This is the one thing a wrench-use on the core does; UNSURE whether `wrenchAction` runs on the core too (not read).
- Not read: `TileConduitLiquid#checkConnections`, `onNeighborBlockChange`, `breakBlock`, `placeBlock`, `checkIfNode`, `updateGrid`, `canConnectTo`, `onChunkUnload`, `fill`/`drain` (530-544).

### Energy conduit tile: more rules (read: `TileConduitEnergy`)

- Tick (`g`, 265-275, server only): if a node, `myGrid.transferEnergy(this)` every tick. Calls `updateGridIfNull` first when `needsGrid` is set.
- Mode (`changeMode`, 203-211): only on a node: `mode` flips 0 ↔ 1 (OUTPUT, INPUT), then `myGrid.changeMode`, `checkConnections`, description packet.
- Node test (`checkIfNode`, 378-405): for each side, a null neighbour (no powered tile) sets state 0; a neighbour conduit sets state 1; any other `IPowerReceptor` sets state 2 and makes the conduit a node. With no receptor on any side it is a plain conduit: `removeNode` then `addConduit`. A node that loses its last machine moves to the conduit list; the reverse moves the other way (`removeConduit`, `addNode`).
- Connect (`updateConnections`, 277-299): same rule as the liquid conduit: state 0 facing a conduit in the same grid becomes 1 on both ends. Energy conduits link to any adjacent energy conduit (`canConnectTo` 243-245, cited above).
- Break (`breakBlock`, 97-134, server only): the tile marks itself invalid, calls `myGrid.destroy()` (the stored energy goes back to the nodes), `removeNode` or `removeConduit`, then every linked neighbour (state 1) loses its grid (`myGrid = null`, its side back to 0) and rebuilds it via `updateGridIfNull`. That is how a cut cable splits the grid into pieces.
- Chunk unload (`onChunkUnload`, 252-263, server only): a node subtracts its `lastWriteAverage` from the grid store and leaves the node list; a conduit leaves the conduit list. The node's share is saved as `lastWriteAverage` (the NBT read/write `a(bq)` / `b(bq)`, 440-454, not read: UNSURE how the share is restored on load).
- Redstone: none. Neither `TileConduitEnergy` nor `TileConduitLiquid` method read has a redstone check; `redstoneControl` is not in these classes (UNSURE for `placeBlock` 137-200 and `checkConnections`, which were not read).

### Conduit block: shape, items, wrench (read: `BlockConduit`)

Pixels = block units × 16. Core cube is 0.25–0.75 on every axis (pixels 4–12).

| Side (`sideConfig` index) | Collision arm (`a`, 105-142) when state ≠ 0 | Selection box (`b_`, 144-175) |
|---|---|---|
| 0 down | y 0.00–0.75, x/z 0.25–0.75 | the bottom face inset 0.25 when state 0 |
| 1 up | y 0.25–1.00, x/z 0.25–0.75 | top face inset 0.25 when state 0 |
| 2 north (−z) | z 0.00–0.75 | z min inset when state 0 |
| 3 south (+z) | z 0.25–1.00 | z max inset when state 0 |
| 4 west (−x) | x 0.00–0.75 | x min inset when state 0 |
| 5 east (+x) | x 0.25–1.00 | x max inset when state 0 |

- Collision: the core box, plus one arm box per side with state ≠ 0 (`BlockConduit#a`, 105-142); the box is reset to the full cube at the end. Selection/outline: the full cube, with 0.25 cut off each side that is state 0 (`b_`, 144-175). `a(ym, x, y, z)` (177-208) sets the same inset box as the block's bounds (for rendering and ray tests).
- Item form (`a(int, tj, List)`, 48-54): one stack per enabled variant, damage `i × 4096` (i = `Conduits.Types` ordinal, ENERGY 0, LIQUID 1). A disabled variant is not listed.
- Block metadata: ENERGY 0, LIQUID 1 (`createNewTileEntity` 34-42). Correction to section 2: the 4096 is the item damage, `metadata × 4096` on drop (`dismantleBlock` 237-253), not the block meta. `createNewTileEntity` returns null on the server world (`CoreUtils.isServerWorld`): UNSURE how the server gets the tile (the `isServerWorld` name may mean the opposite here; not checked).
- Texture: `a(int side, int metadata)` (224-226) returns `224` for every side and every metadata. The sheet is UNSURE (the terrain or the renderer's own sheet; not checked).
- Light: `getLightValue` (219-222) returns the tile's `getLightValue` when the tile exists. `TileConduitRoot` returns 0; `TileConduitEnergy#getLightValue` (63-65) and `TileConduitLiquid#getLightValue` (68-74) not read: UNSURE for the energy and liquid variants.
- Hardness/speed: `a(lq)` (44-46) returns `co / 5.0F`; the field `co` is UNSURE (not read).
- Right-click with a wrench (`a(…, player, …)`, 56-80): sneak + wrench → `dismantleBlock` (drops the item, sets air, drop delay 10 ticks, `Utils.wrenchOutput`). Plain wrench (server only): `tile.wrenchAction(player, side)` on the clicked side (`BlockUtils.getCurrentMousedOverSide`); if that returns false, `tile.changeMode(player)`. So the wrench first links a face (state 0 → 1, merging grids), and otherwise flips the node's OUTPUT/INPUT mode. Energy `wrenchAction` always returns false, so an energy wrench always flips the mode.
- Empty hand or other item: nothing (returns false).
- Neighbour change (`a(yc, x, y, z, blockID)`, 98-103): calls the tile's `onNeighborBlockChange` (`TileConduitRoot`; the energy and liquid versions read only as `TileConduitEnergy#onNeighborBlockChange` 236-241, not read).
- Dismantle drop: the stack is `metadata × 4096` damage, one item.

### Conduit renderer and textures (read: `ProxyTransportClient#registerRenderInformation`, `RenderBlockConduit#render`, `#renderWorldBlock`, `#renderLiquid`)

- Skins are whole PNG files, not sprite indexes: `/thermalexpansion/gfx/render/conduit_energy.png` (`Conduits.Types` ENERGY) and `conduit_liquid.png` (LIQUID), set in `registerRenderInformation` (40-42). The `224` of `BlockConduit#a(side, meta)` is only the block's icon index; the 3D model uses the PNG.
- Model: one `base_model` (`CCModel.quadModel(24)`, the core, 24 quads) plus `side_models[renderMode][side]`. `render` (67-83): each side with `connection == 1` (linked conduit) draws `side_models[renderMode][s]`; each side with `connection == 2` (machine) draws `side_models[2][s]` (the socket) and `side_models[mode + 3][s]` (the mode marker: mode 0 OUTPUT uses index 3, mode 1 INPUT uses index 4). Model geometry per side: the arm boxes of section "Conduit block" (`BlockConduit#a`, 105-142). World draw uses `renderMode` 1.
- Liquid inside a liquid conduit (`renderLiquid`, 85-105): drawn only when the tile's `getRenderId() == 0` (which tile returns 0: UNSURE). Level 1-7 picks `liquid_models[level − 1]` (`LiquidRenderLevel` 1..6 from `getRenderLiquidLevel`; compressible liquids use level 6). Sides draw only where `sides[s] > 0`; the centre model `models[6]` always draws. UVs come from the fluid's `RenderUtils.LiquidRenderData`: `u = (texIndex & 15) / 16`, `v = texIndex / 256`, sheet `texName` (the fluid's own texture; the index value for water/lava: UNSURE).
- Client only: `ClientRegistry.bindTileEntitySpecialRenderer(TileConduitLiquid.class, rendererConduit)` (63): the liquid conduit has a TESR; the energy conduit is drawn through the block renderer only.
- The lighting: `base_model` uses `LightModel.standardLightModel` (`computeLighting`, field init line 25).
- Teleport skins (same method, 43-47): `tesseract_energy.png`, `tesseract_liquid.png`, `tesseract_item.png`, and `tesseract_frame.png` at index `Teleporters.Types.length` (3). `RenderBlockTeleport` (not read) draws them.
- Not read: `RenderBlockConduit#generateLiquidModels` (29-52), `#getRenderData` (54-61), `#renderInventoryBlock` (116-125), `TileConduitRoot#getRenderId`, `TileConduitLiquid#getRenderId` (77-79).

### Teleporters (read: `BlockTeleport`, `TileTeleportRoot`, recipes in `ThermalExpansionTransport#loadRecipes`)

- Registered: `BlockTeleport` is a block (`ThermalExpansionTransport#initialize`, cited in section 1). Variants ENERGY 0, LIQUID 1, ITEM 2 (`Teleporters.Types` order, item damage = ordinal, not ×4096). Each variant is listed only when `BlockTeleport.enable[i]` is true (`BlockTeleport#a(int, tj, List)`, 41-47); the enable defaults are in `ThermalExpansionTransport#` (not read: UNSURE).
- Tile by metadata (`createNewTileEntity`, 31-39): 0 → `TileTeleportEnergy`, 1 → `TileTeleportLiquid`, 2 → `TileTeleportItem`. Each extends `TileTeleportRoot`.
- Placed (`a(…, living)`, 108-113): the placer becomes the owner (`setOwnerName`). Broken (`a(…, int, int)`, 50-54): `removeFromRegistry()` first, so its frequency entry is removed.
- Right-click, no sneak (`a(…, player, …)`, 57-106): on the client returns true. With a Multimeter in hand (`ItemMultimeter`), it prints to chat only, no GUI: "Device Disabled - Owner: …" when `frequency == -1`; otherwise "Frequency (Private)" or "Frequency" with the owner; and the mode line: Send (`mode` 0) "Outputs: n", Receive (1) "Inputs: n", Send/Receive (2) both counts. Returns false. Otherwise `tile.openGui(player)` (`TileTeleportRoot#openGui`, 231-242, body not read) opens `GuiTeleport`.
- Sneak + wrench: dismantles, but only when `tile.isOwner(player)` or the player is an op (`ThermalExpansion.proxy.isOp`). Sneak with any other item: returns false. The owner and op test is the only protection shown (`isOwner` 268-270 not read).
- Defaults on `TileTeleportRoot`: `frequency = -1` (device disabled until set), `mode = 2` (send and receive), `access = 0` (privacy: `isPublic` 248-250, `isFriends` 252-254, `isPrivate` 256-258 read by name only), `isActive = false`, `type = "base"`. The GUI shows the frequency field and a name list (`GuiTeleport`, 21-368; text: "Use these to quickly transport things across vast distances. Tune the Ender Frequency to determine links.") and a config tab (`TabTeleportConfig`: privacy and operation mode).
- Packets: `handleTilePacket` (134-192) sets frequency, name list and tile info; `getValidInputs` and `getValidOutputs` are abstract (per-variant, not read). Send and receive pick a partner by frequency through the registry (`addToRegistry` / `removeFromRegistry`, abstract: the registry class `TeleportRegistry` not read).
- Frame recipe (`loadRecipes`, 189-197): `IGI` / `GXG` / `IGI`, I = `ingotTin`, G = `ThermalExpansionFactory.blockGlass`, X = `up.n` (obfuscated item: UNSURE which). Fills to the full frame by the transposer: `addFillRecipe(1600, frameEmpty, frameFull, 1000 mB of ThermalExpansion's liquid item meta 64, …)`. Teleport frame full is the ingredient for all three variants.
- Energy teleporter (199-220): ` X `/`YCY`/`IPI`: C = frame full, I = `ingotLead`, P = `ThermalExpansion.powerCoilElectrum`, X = `ingotElectrum`, Y = `ingotSilver`. Enabled only if ENERGY is enabled.
- Liquid teleporter (222-231): ` X `/`YCY`/`IPI`: C = frame full, I = `ingotTin`, P = `ThermalExpansion.pneumaticServo`, X = `ingotCopper`, Y = `ingotSilver`.
- Item teleporter (233-242): same shape: C = frame full, I = `ingotTin`, P = `pneumaticServo`, X = `ingotTin`, Y = `ingotSilver`.
- The frame recipe runs if any of the three is enabled (189-191). The block is therefore registered and craftable through the frame; this is not an unfinished stub. The energy cost per transfer, the range and the item and liquid transfer rules are in `TileTeleport*` and `TeleportRegistry` (not read yet).
- Config (`ThermalExpansionTransport#` 94-103, read): `transport.teleport.energy`, `transport.teleport.liquid`, `transport.teleport.items`, each default `true` (category `block.feature`); `transport.teleport.energy.loss` (tweak, default in `tweakTeleportEnergyLoss`: not read); `transport.teleport.energy.maxTransfer` sets `PowerProviderTeleport.teleportMaxEnergy` (default not read).
- Energy teleporter, send (`TileTeleportEnergy#g`, 139-149, read): each server tick a receiver refills its `tickEnergyLimit` from `teleportMaxEnergy` (only when `canReceive()`); a sender with stored energy and `redstoneControlOrDisable()` calls `sendEnergy` (97-109).
- Send targets (`getValidOutputs`, 47-62, read): `TeleportRegistry.getLinkedOutputs(this)` (same frequency, registry not read), not itself, and only tiles whose `redstoneControlOrDisable()` is true. Registry entry only if `frequency != -1` (`addToRegistry` 65-69).
- Round robin (`sendEnergy`, read): from `outputTrackerRemote` to the end, then from 0 to the tracker; each target `receiveEnergy(stored)` returns what it took, and the sender subtracts it. The tracker then advances (`incrementOutputTrackerRemote`).
- Receive (`receiveEnergy(maxAdd)`, 111-137, read): 0 when `tickEnergyLimit` ≤ 0; caps `maxAdd` at the tick limit; pushes into the 6 adjacent sides from `outputTrackerAdjacent` round-robin via `addToAdjPowerProvider(this, side, maxAdd)` (152-155, not read: what a side accepts is UNSURE); reduces `tickEnergyLimit` by what each side took; advances the adjacent tracker.
- So the energy cost of a teleport is not a fixed MJ amount in these methods: it is the per-tick throughput limit (`teleportMaxEnergy`) plus the loss the power provider applies (`PowerProviderTeleport`, not read: UNSURE whether it is the `tweakTeleportEnergyLoss` percentage).
- Item and liquid teleporters (`TileTeleportItem`, `TileTeleportLiquid`): not read.
- Not read: `TileTeleportEnergy#getValidInputs` (29-44), `incrementOutputTrackerAdjacent` (77-95), `addToAdjPowerProvider`, `TeleportRegistry`, `PowerProviderTeleport`, `TileTeleportRoot#handleTilePacket` (134-192), `isOwner`, `isPublic`, `a_`, `onChunkUnload`, `GuiTeleport` (except the text), `BlockTeleport#dismantleBlock`.

## 3. Old-only machines

The newer 1.7.10 source (`ThermalExpansion-[1.7.10]4.1.5-248`) has no class named like `IceGen`, `RockGen`, `WaterGen` or `AutoCraft` (a `class \w*(Ice|Rock|Water|Frost|Glacier|Igneous|Aqueous|Craft|Gen)\w* ` search found only `CraftingHandlers`, `BlockRockwool` and NEI crafting handlers). Not old-only: the newer machines with the same type numbers replace them (section 3b).

Each machine is a `TileMachinePower` or `TileMachineRoot` with a `Container` and `Gui` (`factory\gui\`), `Machines.Types` meta (section 1).

| Machine | Class (methods) | Facts read |
|---|---|---|
| Ice Gen | `TileIceGen` (26), extends `TileMachinePower` | Water tank 4000 (`WATER_ID`). Three modes (`curSelection`): water `processWater` {500, 500, 1000} mB, energy `processEnergy` {80, 80, 160} MJ (lines 17-19). Outputs `processItems` (static block, lines 251-255): mode 0 = `up.aD` ×4, mode 1 = `amq.aX`, mode 2 = `amq.aW` (item and block names are obfuscated; UNSURE which vanilla items). `canStart` (94-113): energy, water and stack-limit checks; `canFinish` (116-131); `processFinish` (141-149) adds the product to slot 0; `transferProducts` (152-160) ejects from a side with `sideConfig` 2 (output side), round-robin by `outputTracker`. |
| Rock Gen | `TileRockGen` (27), extends `TileMachineRoot` | Two 4000 tanks, lava and water. Modes: `processTime` {40, 80, 120} ticks, `processLava` {0, 2, 1000} mB, `processWater` {0, 1000, 1000} mB (lines 18-21). `canStart` (96-111) needs lava ≥ 1000 AND water ≥ 1000 for every mode (the mode-0 cost of 0 is not used by the check: surprising). `processStart` (121-126) sets the end tick and drains both tanks. `processFinish` (128-136) adds `processItems[prev]` to slot 0 (item names UNSURE). |
| Water Gen | `TileWaterGen` (20), extends `TileMachineRoot` | Water tank 4000. `genRate` = 1000, `transferRate` = 1000/40 = 25 (lines 16-17). `g()` (95-127): every 40 ticks while active, if ≥ 2 adjacent water sources (`numAdjacentSources`, refreshed every 1200 ticks by `updateAdjacentSources`), adds up to 1000 mB; with fewer than 2 adds 1 mB. Stops when the redstone control says so. `canStart` (91-93): false when the block below is `yy.j` (UNSURE: probably air) and the tank is > 4000. `transferLiquid` (51-70) pushes water out to sides (not read). |
| Auto Crafting | `TileAutoCrafting` (25), extends `TileMachinePower` | Tank 10000 (`MAX_LIQUID`); `PROCESS_ENERGY` 2 MJ per item (lines 16-17). No timed process: `canStart` returns false and `processStart` is empty (lines 245-256). Crafting runs in `createItem` (154-198): needs ≥ 2 MJ; the 9 schematic slots from `SchematicHelper.getSchematicSlot(inventory[0], i)`; each slot is matched by consuming one item from slots 2 and up (copy of the inventory); a slot filled with a liquid container draws from the tank (`LiquidContainerRegistry`). On success the copy replaces the inventory, the tank is set, and 2 MJ is used. Output side: `transferProducts` (102-110), `updateOutput` (112-152), not read. |

Not read yet for section 3: `TileIceGen#g` and `transferLiquid` (the rest); `TileRockGen#g` (148-182); `TileWaterGen#transferLiquid`, `updateAdjacentSources`; `TileAutoCrafting#updateOutput`, `transferProducts`, `g`; the Gui and Container classes (`GuiIceGen`, `GuiRockGen`, `GuiWaterGen`, `GuiAutoCrafting`, `ContainerIceGen`, `ContainerRockGen`, `ContainerWaterGen`, `ContainerAutoCrafting`); `SchematicHelper`; the Gui texture names (`ice_gen.png`, `autocrafter.png`); whether `redstoneControlOrDisable` is the same as newer.

## 3b. Old machines against the newer ones (read)

Machine types: `Machines.java` lines 187-198 (section 1) number ICE_GEN 6, ROCK_GEN 7, WATER_GEN 8, AUTOCRAFT 9. The newer `machines.md` numbers Precipitator 6, Extruder 7, Accumulator 8, Assembler 9. Same slots, same machines: the newer name wins.

| Old | Newer (`cofh\thermalexpansion\block\machine\`) | Verdict | Evidence |
|---|---|---|---|
| Ice Gen, `TileIceGen` (water and energy modes) | `TilePrecipitator` (Glacial Precipitator) | Same machine, renamed | Same three modes in the same order. Water per mode {500, 500, 1000} mB in both (`TileIceGen` static lines 17-19; `TilePrecipitator` line 26 `processWater`). Energy per mode {80, 80, 160} in old, {800, 800, 1600} in newer (`TilePrecipitator` line 27 `processEnergy`): ×10. Outputs: 4 of one item in mode 0, a block in modes 1 and 2 (`TileIceGen#` lines 251-255; `TilePrecipitator` line 28 `processItems`; names UNSURE in both). Tank 4000 in the newer (`machines.md`). |
| Rock Gen, `TileRockGen` | `TileExtruder` (Igneous Extruder) | Same machine, renamed and reworked | Same three outputs (cobblestone, stone, obsidian: config keys in `machines.md`). Time row 0 {40, 80, 120} in both (`TileRockGen` lines 18-21; `TileExtruder` line 32 `processTime`). Water row 0 {0, 1000, 1000} in both (`TileExtruder` line 31). Lava changed: old {0, 2, 1000}, newer {0, 0, 1000} (`TileExtruder` line 30). Newer adds water rows for the augment levels: {0, 500, 500}, {0, 250, 250}, {0, 125, 125}, and time rows 1-3. Old `TileRockGen#canStart` needs lava ≥ 1000 and water ≥ 1000 for every mode; newer needs the tank ≥ max(125, cost) (`machines.md`, Extruder `canStart`). |
| Water Gen, `TileWaterGen` (1000 per 40 ticks, transfer 25) | `TileAccumulator` (Aqueous Accumulator) | Same machine, renamed | Both fill only with ≥ 2 adjacent water sources (`TileWaterGen#g` 95-127; `TileAccumulator#updateAdjacentSources` 100-138; `func_145845_h` 62-93 in `machines.md`). Amount: old 1000 per cycle, newer `genRate` = 800 × processMod (`TileAccumulator` line 26). Newer adds a passive 32 (`genRatePassive`, off: `passiveGen` false), rain fill, and no fill in the Nether biome. Newer pushes fluid out with the augment (buffer 500). |
| Auto Crafting, `TileAutoCrafting` (2 MJ per item) | `TileAssembler` (Assembler) | Same machine, renamed | Both: a schematic in slot 0, 9 cells, items pulled from the inventory, a 10000 tank (`TileAutoCrafting` `MAX_LIQUID`; `TileAssembler` `FluidTankAdv(10000)`), no timed process. Energy per craft: old 2 (`TileAutoCrafting` lines 16-17), newer 20 (`TileAssembler` line 28 `PROCESS_ENERGY`): ×10, as with the Ice Gen. Newer buffer is slots 3-20 (`machines.md`). |
| Hardened glass, `BlockHardenedGlass` (1 meta) | `BlockGlass` (2 metas, `registry.md` line 353) | Same block, renamed; illuminated variant is new | Old creative list adds meta 0 only (`BlockHardenedGlass#a(int, tj, List)` 21-25); the item is `hardenedGlass = new ur(blockGlass)` (`ThermalExpansionFactory` line 281). Newer meta 0 = hardened glass, meta 1 = illuminated. Texture: old index 224 on every side (`#a(int, int)` 51-53); newer uses PNGs `Glass_Hardened` (whether the old 224 is the same sheet: UNSURE). |
| Rockwool, `BlockRockwool` (16 metas) | `BlockRockwool` (16 metas, `registry.md` line 361) | Same block | Both list 16 metas (`BlockRockwool#a(int, tj, List)` 16-20). Both show the vanilla wool icon (`#a(int, int)` 26-28 returns `amq.ae.a(side, meta)`). Newer adds the slag smelt to meta 8 and the recolour recipes. Old recipe: the item `rockWool = new ur(blockRockwool)` (`ThermalExpansionFactory` line 294); no old recipe read. |

## 4. Old engines against the newer dynamos

Matched by name only: `TileEngineSteam` (`energy\tileentity`) against `cofh\thermalexpansion\block\dynamo\TileDynamoSteam` (newer, line 29), and `TileEngineMagmatic` against `TileDynamoMagmatic` (newer, line 19). The newer dynamo classes were not read: every comparison below is UNSURE until they are.

### Shared engine behaviour (`TileEngineRoot`, `energy\tileentity\TileEngineRoot.java`, 35 methods)

- Cycle: 25 ticks per cycle (`cycleProgress += 0.04F` per tick; `g()` lines 151-200). At progress 0.5 `transferEnergy` runs once (lines 128-143): it pushes energy to the block on the `facing` side only, and only if that block is an `IPowerReceptor` (`canCycle`, lines 109-119). Amount: `min(request, maxCycleEnergy)`, with the request floored at `25 × minPower` for `Utils.isPoweredTileLoss` receivers (line 133).
- Idle: each tick subtracts `minPower` from the store (line 187). While idle with fuel buffer `fuelMJ` > 0, every 40 ticks the buffer loses 10 MJ (lines 188-193).
- Full store: `processActive` (magmatic, below) calls `shutdownEngine` when stored ≥ max (`TileEngineMagmatic#processActive` lines 59-61). `shutdownEngine` (121-126): sets shutdown, clears `fuelMJ`, and multiplies the store by 0.8. `repairEngine` (145-149) clears shutdown. This is the "will break if the energy cannot be transferred, wrench to repair" of the GUI text.
- `redstoneControlOrDisable()` gates processing (line 177): redstone modes not read.
- Config (`Engines.java` lines 9-27), computed as written in the static block: STEAM: minPower 0.2, maxPower 2, maxEnergy 2000, maxCycleEnergy 200, minPowerLevel 1800 (= 9.0 × 2000 / 10), maxPowerLevel 200, energyRamp 900. MAGMATIC: minPower 0.4, maxPower 4, maxEnergy 4000, maxCycleEnergy 400, minPowerLevel 3600, maxPowerLevel 400, energyRamp 900. `MAX_LIQUID` 4000 (`Engines.java` line 6).

### Steam engine (`TileEngineSteam`, 18 methods)

- Water tank 4000 (`WATER_ID`, locked). One inventory slot (fuel). Fuel value by item (`getItemEnergyValue`, lines 42-59): coal 4800 MJ, charcoal 3200 MJ; a block with material flag `agi.d` (ItemBlock) 450 MJ (which blocks: UNSURE); `up.D` 150; `amq.B` 150; any other item burns `GameRegistry.getFuelValue × 3 / 2` (vanilla furnace burn time × 1.5).
- Methods not read: `canProcess`, `processActive`, `getPower` (the steam burn and water use are UNSURE until read).

### Magmatic engine (`TileEngineMagmatic`, 18 methods)

- Lava tank 4000 (`LiquidRegistry.LAVA_ID`, not the water tank). `lavaPerProcess` 50 mB; `energyPerProcess` = `PropsCore.lavaMJ` × 90 / 2000 = 20000 × 90 / 2000 = 900 MJ (lines 14-17; `lavaMJ = 20000` in `PropsCore` line 53).
- `canProcess` (42-44): true if the fuel buffer is > 0, or the lava tank holds ≥ 50 mB.
- `processActive` (47-62): if the buffer is empty, load 900 MJ and drain 50 mB lava; each tick add `getPower()` to the store and subtract it from the buffer; shut down when the store is full.
- Fluid methods (`fill`, `drain`, `getTanks`, lines 108-130): standard tank interface, lava only.

Not read yet for section 4: the newer `TileDynamoSteam` and `TileDynamoMagmatic` (all of them); `TileEngineSteam#canProcess`, `processActive`, `getPower`, the rest of the class; `TileEngineRoot#getPower` (252-267), `#redstoneControlOrDisable`; `BlockEngine#a(…)` placement and `Random` tick (lines 73-85: a particle or smoke effect?); `RenderBlockEngine`, `RenderItemEngine`; `ContainerEngineSteam`, `ContainerEngineMagmatic`, `GuiEngineSteam` and `GuiEngineMagmatic` (their textures `engine_steam.png`, `engine_magmatic.png`).

## Not read yet

- Config default ids for every block and item (section 1).
- `ThermalExpansion#` ore, material and component registration beyond lines 240-262; `ItemWrench`, `ItemPainter`, `ItemUpgrades`, `ItemFactory`.
- Conduits: `TileConduitEnergy#placeBlock`, `checkConnections`, `onNeighborBlockChange`; `TileConduitLiquid#placeBlock`, `breakBlock`, `checkConnections`, `checkIfNode`, `updateGrid`, `onChunkUnload`; `GridEnergy#getNodeEnergy`, `recalcProvider`; `GridLiquid#destroy`, `recalcTank`; `LiquidTankGrid#fill`, `drain`; `RenderBlockConduit#generateLiquidModels`, `getRenderData`; `ItemBlockConduit`; `PowerProviderAdv`; `PowerProvider#useEnergy`. Energy and liquid light values (`getLightValue` in each tile): UNSURE.
- Teleporters: `TeleportRegistry`, `PowerProviderTeleport` (loss and `teleportMaxEnergy` defaults), `addToAdjPowerProvider`, `TileTeleportItem`, `TileTeleportLiquid`, `GuiTeleport` (except the help text), `TileTeleportRoot#handleTilePacket`, `isOwner`, `isPublic`, `BlockTeleport#dismantleBlock`.
- Old machines (section 3): the Gui and Container classes; the Ice, Rock and Water Gen and Auto Crafting bodies beyond the methods cited. Section 3b compares names and constants only, not every method of the newer classes.
- Newer 1.7.10 Java for the transport (ThermalDynamics ducts) and the `TilePlateTeleporter`: not read.
- Old-only machines (section 3): the Gui and Container classes, and the rest of the four tile classes.
- Engines (section 4): the newer dynamo classes; the rest of `TileEngineSteam` and `TileEngineRoot`; the engine block and renderers; the engine GUIs and containers.
- Teleporters (`TileTeleport*`, `TeleportRegistry`, `BlockTeleport`): named only.
- Energy cell (`TileEnergyCell`, 25 methods), energy restrictor (`TileEnergyRestrictor`), charging bench (`TileChargingBench`), `BlockHardenedGlass`, `BlockTank`, `BlockRockwool`, `TilePortableTank`: named only.
- Factory crafting managers (`PulverizerManager`, `SmelterManager`, etc.) and NEI plugins: out of the old-only scope; newer presumably wins.
