# Additional Pipes - Technical Specification & Recreation Guide

## 1. Overview & Version Target

| Version | Pack | Minecraft | Archive | Decompiled |
|---|---|---|---|---|
| 2.1.3 (client build, "Minecraft 1.2.5, Buildcraft 2.2.14, Forge 3.0.1.75") | Tekkit Classic | 1.2.5 | `buildcraft-client-DA-additionalpipes-2.1.3` | `assets/decompiled/buildcraft-client-DA-additionalpipes-2.1.3` |
| 2.1.3 (server port, `AdditionalPipes-2.1.3-MCPC1.2.5-r3.zip`) | Tekkit Classic server | 1.2.5 | `assets/tekkit/mods` | not decompiled: same version, no art or GUI |

One version, so nothing to merge. An add-on of BuildCraft (`getPriorities` = `after:mod_BuildCraftTransport`): every pipe is a `BlockGenericPipe` pipe. The archive names no author or licence (`Open questions`).

## 2. Systems

### 2.1 Pipes on BuildCraft's transport
Eight pipes, each a transport (`PipeTransportItems`, `PipeTransportLiquids`, `PipeTransportPower`) and a logic. They join BuildCraft's own pipes. No gate, wire or facade code of its own.

### 2.2 Teleport network (`PipeTeleport`, `PipeLogicTeleport`)
- Every ticking teleport pipe is in one static list; `removeOldPipes` drops those whose block is gone. It is emptied when the world closes (`mod_AdditionalPipes#onTickInGUI`).
- `getConnectedPipes(ignoreReceive)`: the other pipes of the **same class** (item, liquid and power never mix) with the same `freq` and the same `owner` (ignoring case; single player ignores the owner, so the harness, which plays single player, cannot test it), that have `canReceive` on unless `ignoreReceive`. Only in the pipe's own world.
- `freq`: an integer, 0 at first, changed by -100/-10/-1/+1/+10/+100, never below 0. It is a number, not a colour triple, so `rekkit_core::frequency::FrequencyKey` does not fit; `ChannelOwner` does.
- `owner`: empty until the first player right-clicks the pipe (`PipeLogicTeleport#blockActivated`), then that player's name, for good. That click counts also when it opens nothing.
- Right-click opens the GUI, but not with a pipe in hand, nor with a wrench (config `wrenchOpensGui`, off).
- Joins (`isPipeConnected`): any pipe of its own transport; never an inventory, tank or machine. A teleport never goes to an inventory beside the receiver either: `Utils.checkPipesConnections` asks the same rule, so the `io` branch of `PipeItemTeleport` is dead code.
- What is sent does not pass through the receiver: it goes into a pipe **beside** the receiver.

### 2.3 Chunk loading (`TileChunkLoader`, `ChunkLoadingHandler`)
A Teleport Tether keeps the 3x3 chunks around its own chunk loaded and ticking, as long as it stands (`getLoadArea`; `canUnloadChunk` false). F9 (`laserKeyBinding`, key 67, "Turn on/off chunk loader boundries") shows or hides, at the player's height, a blue 16x16 outline on every loaded chunk and a red 2x2 one in its middle (7..9) (`mod_AdditionalPipes#toggleLasers`).

### 2.4 Config (`config/AdditionalPipes.cfg`, `mod_AdditionalPipes#modsLoaded`)
`saveLagFix` false (never read), `wrenchOpensGui` false, `EnableWaterProofRemoval` false, `logLevel` 1, `TeleportTether.Enabled` true, `enable<Pipe>` true each, and the ids. The port uses the defaults. `EnableWaterProofRemoval` would add ten one-to-one recipes that turn waterproof and power pipes back into transport pipes: not shipped.

## 3. Machines / devices

All pipes: 8x8x8 middle (4..12) with an arm to each joined side, one 16x16 texture.

### 3.1 pipe_items_teleport (`PipeItemTeleport`)
As an item enters: a random connected receiving pipe is picked, then a random side of it with an item pipe that takes the item, and the item goes there at once. No connected pipe, or no pipe beside the picked one: the item goes back the way it came. Speed: BuildCraft's default (`defaultReajustSpeed`).

### 3.2 pipe_liquids_teleport (`PipeLiquidsTeleport`)
Holds nothing. `fill` passes the liquid on: a random connected receiving pipe, then its waterproof pipes in random order until one takes some; the amount taken is the answer, 0 when none. Flow rate 80, delay 2 (unused, it never stores).

### 3.3 pipe_power_teleport (`PipePowerTeleport`)
`receiveEnergy`: MJ is split evenly over the connected receiving pipes that have a conductive pipe beside them which is asking for power (`powerQuery > 0`), then over those pipes. Only pipes are fed, never a machine directly. `calculateLoss` returns the power unchanged: **no loss over distance** (`PowerLossCfg` 0.995 is never read). `requestEnergy`: a receiving pipe passes a request on to the pipes beside every connected pipe, receiving or not. **Fix:** the original hands every pipe the whole share (`powerToSend`, not `powerToSend2`), which makes MJ from nothing; the port gives `powerToSend2`.

### 3.4 pipe_items_distributor (`PipeItemsDistributor`, `PipeLogicDistributor`)
One open side at a time (the metadata). `distData[6]` (down, up, north, south, west, east; 1 each at first) is how many item stacks go out a side before the next one's turn. A side counts when it has a pipe (not a wooden or advanced wooden one), inventory or tank, and its number is above 0. Placed: counts on from up. An item goes out the open side, also back where it came from; if that side does not take it, it drops. Then `curTick` goes up, and at `distData[side]` the next side opens and it is 0 again. The wrench opens the next side; any other click without a pipe in hand opens the GUI. Never into an engine. Each arm has its own texture (Dist0..Dist5). **Fix:** `switchIfNeeded` stands still on a wooden pipe; the port goes on to the next side. The speed of an item is not changed.

### 3.5 pipe_items_advanced_wood (`PipeItemsAdvancedWood`, `PipeLogicAdvancedWood`)
A wooden pipe with a filter. Power: latency 50, 1..64 MJ a push, works from 1 MJ, holds 64, loses 64 MJ every tick (`configurePowerPerdition(64, 1)`): MJ left over after a work is gone. Each work: the first stack the filter lets through in the inventory it points at, 1 MJ an item, as many as the MJ pays for; nothing found costs 1 MJ. Filter: 9 slots (the original keeps real items in them; the port keeps pictures of items, as BuildRust's pipes do, so none is lost); one matches by item, and by damage unless the item wears out. `exclude` off: only matching items (empty filter: nothing); on: all but those (empty filter: everything). Points at an inventory or tank that is not a pipe; the wrench turns it to the next one, and it looks again when a neighbour changes. Joins neither wooden nor advanced wooden pipes. The arm to its source has the closed texture.

### 3.6 pipe_items_advanced_insertion (`PipeItemsAdvancedInsertion`, `PipeLogicStone`)
As an item enters: into a random inventory beside it (not the one it came from) that has room, at once; what is left tries again, and what fits nowhere goes on as in any pipe. Speed and joins of a stone pipe (not to cobblestone pipes). `PipeLogicAdvancedInsertion` is never used.

### 3.7 pipe_items_redstone (`PipeItemsRedstone`, `PipeLogicStone`)
A stone pipe that gives a strong and weak redstone signal of 15 on every side while an item is in it, with the powered texture.

### 3.8 pipe_liquids_redstone (`PipeLiquidsRedstone`, `PipeLogicGold`)
A golden waterproof pipe (flow 80, delay 2 in BuildCraft 2.2.14, which golden pipes had there; the port uses BuildRust's golden pipe) that gives a signal of 15 on every side while its middle is full (`getCenter() >= 250`), with the powered texture. **Fix:** `updateEntity` flips `isPowering` every tick below 250; the port follows the level only.

### 3.9 teleport_tether (`BlockChunkLoader`, `TileChunkLoader`)
Full cube, sprite 0 of `chunkloader.png` on every side, cloth material, hardness 0 (never set: breaks at once by hand), drops itself. Loads chunks (2.3).

## 4. Tools, armor, items
None. A pipe's item shows the pipe itself, held as BuildCraft's are.

## 5. World generation & resources
None.

## 6. Complete registry

| Rekkit id | Name | Original | Class |
|---|---|---|---|
| `additional_pipes:pipe_liquids_redstone` | Waterproof Redstone Pipe | item 4042 | `PipeLiquidsRedstone` |
| `additional_pipes:pipe_items_redstone` | Redstone Transport Pipe | item 4043 | `PipeItemsRedstone` |
| `additional_pipes:pipe_items_advanced_insertion` | Advanced Insertion Pipe | item 4044 | `PipeItemsAdvancedInsertion` |
| `additional_pipes:pipe_items_advanced_wood` | Advanced Wooden Transport Pipe | item 4045 | `PipeItemsAdvancedWood` |
| `additional_pipes:pipe_items_distributor` | Distribution Transport Pipe | item 4046 | `PipeItemsDistributor` |
| `additional_pipes:pipe_items_teleport` | Item Teleport Pipe | item 4047 | `PipeItemTeleport` |
| `additional_pipes:pipe_liquids_teleport` | Waterproof Teleport Pipe | item 4048 | `PipeLiquidsTeleport` |
| `additional_pipes:pipe_power_teleport` | Power Teleport Pipe | item 4049 | `PipePowerTeleport` |
| `additional_pipes:teleport_tether` | Teleport Tether | block 189:0 | `BlockChunkLoader` |

Block state and saved data of the port: every pipe `down up north south west east` (joined), the distributor and the advanced wooden pipe `facing` (the open side; the source, or `none`), the redstone pipes `powered`. NBT: `freq` int, `can_receive` byte, `owner` string (teleport); `dist` int array of 6, `count` int (distributor); `filters` JSON string, `exclude` byte, `mj` float (advanced wood).

### 6.1 GUIs

| Pipe | Class | Size | Texture | Contents (x, y, w, h in the GUI) |
|---|---|---|---|---|
| teleports | `GuiTeleportPipe` | 228x117 | `gui.png` | buttons -100 (10,20,34,20), -10 (46,20,34,20), -1 (81,20,34,20), +1 (116,20,34,20), +10 (150,20,34,20), +100 (189,20,34,20), Switch (16,52,34,20); text "Frequency: n" (8,6), "Connected Pipes: n" (100,6; counts every connected pipe, receiving or not), "Can Receive: true/false" (8,42), "Owner: name" (8,75); no slots, no inventory |
| distributor | `GuiDistributionPipe` | 175x130 | `DistGUI.png` | six rows, y = 17, 35, 53, 71, 89, 107 (17 high): "-" (31,20 wide), the number (53, 30 wide), "+" (85, 20 wide); no slots. A number never goes below 0; all six at 0 become 1 again |
| advanced wood | `GuiAdvancedWoodPipe` | 175x156 | `advancedwoodgui.png` | 9 filter slots (8 + 18n, 18); player inventory at (8,76), hotbar at (8,134); button (8,40,140,20) "These items are required" / "These items are excluded"; the filter's name (8,6), "Inventory" (8,66) |

## 7. Recipes (`mod_AdditionalPipes#modsLoaded`)

| Output | Shape |
|---|---|
| 8 pipe_items_teleport | `dgd`: diamond gear, glass |
| 1 pipe_items_teleport | 1 pipe_power_teleport |
| 1 pipe_liquids_teleport | pipe waterproof over pipe_items_teleport |
| 1 pipe_power_teleport | redstone over pipe_items_teleport |
| 8 pipe_items_distributor | ` r ` / `IgI`: redstone, iron ingot, glass |
| 8 pipe_items_advanced_wood | ` r ` / `WgW`: redstone, planks, glass |
| 8 pipe_items_advanced_insertion | ` r ` / `SgS`: redstone, stone, glass |
| 8 pipe_items_redstone | `RgR`: redstone, glass |
| 1 pipe_liquids_redstone | pipe waterproof over pipe_items_redstone |
| 4 teleport_tether | iron ingots around lapis lazuli |

BuildCraft's items come from BuildRust: `buildrust:pipe_waterproof`, `buildrust:diamond_gear` (tag `c:gears/diamond`).

## 8. Hazards
- MJ from nothing at a power teleport with several pipes beside the receiver (3.3): fixed.
- Any number of Teleport Tethers may stand: 9 chunks each. Left as the original (policy 24, free chunk loaders).
- The GUI's packets set the server's pipe with no check of who sent them: the port's buttons go through the menu.

## 9. Hooks needed

| Hook | Feature |
|---|---|
| `BlockEntityPart` tick, update tag, submit | transport, teleport list, drawing items and liquid |
| `BlockPart` neighbour, use, signal | joins, wrench and GUI, redstone pipes |
| `block_container` + `screen`, `screen_draw_v2`, `menu_button` | the three GUIs |
| capabilities `ITEM_CONDUIT`, `FLUIDS`, `MJ`, `MJ_CONDUIT` | joins with BuildRust and other mods |
| ticket controller | Teleport Tether |
| key mapping, level render | F9 chunk outlines |

## 10. Uses from rekkit_core
`side::Direction`, `inventory::ItemStack`, `frequency::ChannelOwner`; `rekkit_hooks::{conduit, power, page, machine, game}`. The pure transport is `rekkit_core::pipe` (`items`, `liquid`, `connect`, `mj`), shared with BuildRust.

## 11. Open questions
- The author and licence are not in the archive (`mod_AdditionalPipes` names none).
- A distributor's item speed: the original leaves it alone, BuildRust's `ItemPipe` always slows it.
