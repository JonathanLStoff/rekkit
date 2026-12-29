# RustyRails machines (1.4.7 Java)

Status: parts 1 and 2 written, with gaps listed in `## Not read yet`. Parts 3 to 5 are not read.
Sources: `assets/decompiled/rustyrails/rustyrails/common/blocks/machine/`. Obfuscated names are used as in the Java; vanilla names are given in brackets.

Texture indexes below are the `EnumMachineAlpha` / `EnumMachineBeta` / `EnumMachineGamma` `texture` arrays (`Enum#getTexture(index)`). The sheet (terrain or a RustyRails sheet) is UNSURE: the array gives the sprite number only. Index 0 is used when the structure is not valid or as the default face; `getTexture(i)` falls back to index 0 when `i` is out of range.

## 1. Multiblock system

Files: `MultiBlockPattern`, `TileMultiBlock`, `TileMultiBlockInventory`, `TileMultiBlockOven`.

### Pattern (`MultiBlockPattern`)
- A pattern is `char[y][x][z]`. Indexing is `pattern[y][x][z]`, the height is first.
- Constructor args: `pattern`, `offsetX`, `offsetY`, `offsetZ` (default 1,1,1), and an optional entity-check box.
- The master offset gives the master's position inside the pattern. For a block at pattern cell `(patternX, patternY, patternZ)` the master is at `posX + offsetX - patternX`, and so on for Y and Z (`getMasterRelativeX/Y/Z`).
- Any cell outside the array (negative or past the size) returns the marker `'O'` (`getPatternMarkerChecked`).
- Entity check bounds: `getEntityCheckBounds(masterX, masterY, masterZ)`. Null when the pattern has no bounds.

### Marker letters (as used by the machines)
| Marker | Meaning (from `isMapPositionValid` in `TileBlastFurnace`) |
|---|---|
| `'A'` | Must be air or a replaceable block (`k.c(i,j,k)` or material `agi.i`, UNSURE which material). |
| `'B'` | Must be this machine: same machine block and same meta (`p()` = machine type). |
| `'W'` | Must be this machine, same as `'B'`. It is also the **wall** that changes texture and lights up (see below). |
| `'O'` | Must NOT be this machine (`id != machine || meta != type`). Also the value of out-of-range cells, so the edge of a pattern is "not this machine". |
| other | Patterns use the letter `'W'` and `'B'` for block positions, `'A'` for space. Other letters: UNSURE, not read (`isMapPositionValid` base class and per-machine patterns not read yet). |

Each machine overrides `isMapPositionValid(x, y, z, mapPos)`; the base is in `TileMultiBlock` (not read yet).

### How a structure is found and which block is master
- Every block of the structure holds a `TileMultiBlock`. Each knows its `masterBlock` and `isMaster`.
- `setMaster(bool)` sets `isMaster`; `retestMasterBlock()` clears `tested` on the master so the next check runs again.
- `isStructureValid()` is true when all four hold: `masterBlock != null`, `masterBlock.tested`, `masterBlock.isMaster`, and `!masterBlock.r()` (the `r()` check is UNSURE: probably "is the master dead / removed").
- `getMasterBlock()` returns the master. If the structure is no longer valid it clears `masterBlock` and sends an update to the client.
- `canCreatureSpawn` is false while the structure is valid and the block is at pattern Y below 2 (no mobs spawn inside the lower layers). Otherwise the default is used.
- Detection (`TileMultiBlock#getMasterBlockState`, `#testIfMasterBlock`, read in full):
  - `getMasterBlockState` tries each pattern in order. The pattern is placed so the tile sits on the master cell (tile position minus the master offset). Each cell goes through `isMapPositionValid`. A cell in an unloaded chunk gives `UNKNOWN` (retried later). The first pattern that passes wins, unless a living entity is inside the pattern's entity box (`INVALID`).
  - `testIfMasterBlock`: `UNKNOWN` clears `tested`. `VALID` makes this tile the master (`isMaster`). For every cell whose marker is not `A` or `O`, that tile gets `masterBlock`, `tested`, the pattern and its cell position. A cell holding a non-multiblock tile stops the loop early. `INVALID` while master clears `isMaster` and calls `onMasterReset`.
  - Base `isMapPositionValid`: `A` needs air. `B` and `W` need this machine block with the same meta. `O` needs NOT this machine block. Other markers (for example `D`) are not checked, but the tile in that cell is still linked.
  - Neighbour change (`onBlockChange`): clears `tested` on the master and its neighbours, up to a recursion depth (`getMaxRecursionDepth`, not read). Timers: `UNKNOWN_STATE_RECHECK` 256 ticks, `NETWORK_RECHECK` 64, `NEIGHBOR_CHECK` 32.

### Inventory and state held by the master
- `TileMultiBlockInventory` owns one `StandaloneInventory` with `invSize` slots. Only the master's inventory is real: `getStackInSlot`, `setInventorySlotContents`, and `getSizeInventory` on a non-master read/write through the master, and return `null` / 0 when there is no valid master.
- Max stack size is 64 (`c()` returns 64). The GUI title is `RustyRailsLanguage` of the tag given to the constructor (e.g. `gui.coke.oven`, `gui.blast.furnace`).
- When the master is reset (`onMasterReset`) the inventory is dropped on the ground at the master.
- NBT: the inventory is saved as `invStructure` on each block.

### Ovens (`TileMultiBlockOven`)
- Fields: `cookTime`, `cooking` (saved as `cookTime` and `cooking`, and sent in packets as int and boolean).
- `getCookTime()` and `isCooking()` read from the master, return `-1` / `false` without one.
- `isBurning()` = `isCooking()`.
- `setCooking(c)` sends a client update only on a change.
- Every 4 ticks, a block whose marker is `'W'` updates its lighting: `updateLighting()` sends a block update when `isBurning()` flips.
- Light: `getLightValue()` is 13 when marker is `'W'`, structure valid and burning; otherwise 0.
- Client flame particles: when marker is `'W'`, structure valid, 20% of client ticks, and burning, 4 `flame` particles at the top of the box (`randomDisplayTick`).
- Abstract: `getTotalCookTime()`, `getBurnProgressScaled(int)`.
- `getCookProgressScaled(i)` = `cookTime * i / totalCookTime`, clamped to `0..i`, 0 when either is 0.

### Block textures, per machine (same pattern in all three)
- Marker `'W'` block: `getBlockTexture` returns sprite 6 (idle wall) or 7 (burning wall). When the structure is invalid, or the block is not `'W'`, it returns sprite 0.
- Those sprite numbers are the array indexes: see each machine below.

## 2. Alpha machines: multiblock and single

Machine ids come from `EnumMachineAlpha` (`alpha/`). Tags are `rc.machine.alpha.<tag>`. Module gate: `ModuleManager.Module` (the block is removed when the module or config is off).

| Enum | Tag | Module | Tile class | Texture array (index: sprite) |
|---|---|---|---|---|
| `WORLD_ANCHOR` | world.anchor | CHUNK_LOADING | `TileAnchorWorld` | 0:185 1:185 2-5:201 6:169 |
| `TURBINE` | turbine | ENERGY | `TileSteamTurbine` | 0:2 1:2 2:2 3:2 4:32 5:2 6:0 7:1 8:16 9:17 10:18 11:32 12:33 13:34 |
| `PERSONAL_ANCHOR` | personal.anchor | CHUNK_LOADING | `TileAnchorPersonal` | 0:183 1:183 2-5:199 6:167 |
| `STEAM_OVEN` | steam.oven | FACTORY | `TileSteamOven` | 0:226 1:226 2:243 3:243 4:242 5:243 6:224 7:225 8:240 9:241 |
| `COKE_OVEN` | coke.oven | FACTORY | `TileCokeOven` | 0-3:170 4:171 5:170 6:171 7:172 |
| `ROLLING_MACHINE` | rolling.machine | FACTORY | `TileRollingMachine` | 0:186 1:188 2-5:187 |
| `FEED_STATION` | feed.station | AUTOMATION | `TileFeedStation` | 0:234 1:236 2-5:235 |
| `BLAST_FURNACE` | blast.furnace | FACTORY | `TileBlastFurnace` | 0-3:215 4:216 5:215 6:216 7:217 |
| `TANK_WATER` | tank.water | TRANSPORT | `TileTankWater` | 0:214 1:214 2-5:213 |
| `ROCK_CRUSHER` | rock.crusher | FACTORY | `TileRockCrusher` | 0:3 1:5 2-5:4 |

Note: the array index numbers in the table are the value passed to `getTexture(n)`. For the oven rows, the first entries are the sprites of the normal/off faces; the wall idle and burning sprites are `getTexture(6)` and `getTexture(7)`. For the coke oven the wall idle is 171 and burning is 172. For the blast furnace the idle is 216 and burning is 217. Which face gets which index is set by `BlockMachine` (not read; UNSURE).

Deprecated (module null, kept for old worlds): `LIQUID_UNLOADER` (26, 28, 27...), `ITEM_UNLOADER_ADVANCED` (138, 138, 139, 140...), `DISPENSER_CART` (106, 106, 107, 108...), `ENERGY_LOADER` (202, 202, 203, 204...), `ENERGY_UNLOADER` (218, 218, 219, 220...), `DISPENSER_TRAIN` (231, 231, 232, 233...). Their behaviour is in part 5.

Creative tab list (`EnumMachineAlpha` static): COKE_OVEN, BLAST_FURNACE, STEAM_OVEN, TANK_WATER, ROLLING_MACHINE, ROCK_CRUSHER, FEED_STATION, WORLD_ANCHOR, PERSONAL_ANCHOR, TURBINE.

Item tooltips (`addItemInfo`): both anchors show "fuel remaining" in hours when their refuel config is above 0 (`fuel / 72000`). Other machines show a `gui.tip.<tag>` line when that lang key exists.

### Base machine behaviour (`TileMachineBase`, all machines)
- Machine id = the enum ordinal (`getId()`). Block `BlockMachine` stores it as meta.
- Hardness 2.0, resistance 4.5. Solid on every side. Redstone: `isPoweringTo` false and `canConnectRedstone` false (no redstone output, no redstone input by default).
- Dropped item: the machine's own item (one).
- On a right-click (`blockActivated`): the GUI opens unless the player is sneaking, or holds an item that blocks activation (`IActivationBlockingItem`), a track item (`ITrackItem`), or a placeable block. The machine then returns true. Machines with a tank first try `LiquidManager` (see coke oven).
- On removal, if the tile holds an inventory it drops its items.
- If the module is off or the config disables the sub-block, the block is removed on the first tick. If the tile class does not match the meta, the meta is fixed.

### Coke oven (`alpha/TileCokeOven`)
- Pattern (`static` block, lines 300-309, read): 5 layers y0-y4, footprint 5x5, master cell (x1,y1,z1) = bottom corner.
  | Layer | Contents |
  |---|---|
  | y0, y4 | empty |
  | y1 | 3x3 `B` |
  | y2 | 3x3: corners `B`, edge midpoints `W`, centre `A` (air) |
  | y3 | 3x3 `B` |
  26 blocks (`B` and `W`) around a 1-block air hole in the middle layer.
- Inventory: 4 slots.
  - Slot 0 (SLOT_INPUT): coal-type input (recipe `cokeOven`).
  - Slot 1 (SLOT_OUTPUT): coke output.
  - Slot 2 (SLOT_LIQUID_OUTPUT): the filled container comes out here (creosote bucket or bottle).
  - Slot 3 (SLOT_LIQUID_INPUT): an empty container goes in here and is filled from the tank.
- Tank: one `StandardTank`, capacity 64000 mB, in a `TankManager`.
- Cook: every 50 ticks (`update % 50 == 0`) the recipe is looked up from slot 0. The step adds 50 to `cookTime`. When `cookTime >= recipe cookTime`, the output is added (slot 1 gets the stack, or `+count` if it matches) and the input loses 1. The liquid output is filled into the tank.
- Before a step starts, the output slot must match or be empty, have room, and the tank must accept the liquid output (fill simulated).
- If there is no recipe for slot 0, the item is ejected (dropped) and cooking stops. If the input is empty or synthetic, cooking stops.
- Liquid containers: every 8 ticks `processContainers` moves liquid between the tank and slots 3 and 2. Non-container items in slots 2 and 3 are dropped.
- Power: none. No fuel. It is "burning" (lit) while `cooking` is true.
- Time: default 3600 ticks (`cookTimeTotal`) before a recipe is known.
- Sides (ISidedInventory):
  - UP: slot 0 (1 slot, input).
  - DOWN: slot 3 (1 slot, top liquid container).
  - Other sides: slots 1-2 (2 slots: coke output and bottom liquid container).
- Right-click: if the structure is valid and `LiquidManager.handleRightClick` takes the held container, that is used; otherwise the GUI opens. The GUI opens only when the structure is valid. Screen: `EnumGui.COKE_OVEN`.
- Textures: the wall `'W'` uses 170 (off), 171 (idle wall), 172 (burning wall). Other blocks: 170.
- Light: not set here (base `getLightValue` = 13 when burning and `'W'`, from `TileMultiBlockOven`).
- Fuel trigger: `needsFuel()` is true when slot 0 has fewer than 8 items (BuildRust trigger only).

### Blast furnace (`alpha/TileBlastFurnace`)
- Pattern (`static` block, lines 327-337, read): 6 layers y0-y5, footprint 5x5, master cell (x1,y1,z1) = bottom corner.
  | Layer | Contents |
  |---|---|
  | y0, y5 | empty |
  | y1 | 3x3: corners `B`, edge midpoints `W`, centre `B` |
  | y2, y3 | 3x3 `B` with centre `A` (air) |
  | y4 | 3x3 `B` |
  34 blocks (`B` and `W`). The lava cells are the centre column: master + (1,1,1) and master + (1,2,1), the two `A` cells.
- Inventory: 3 slots, each its own mapper.
  - Slot 0 (SLOT_INPUT): ore input (recipe `blastFurnace`).
  - Slot 1 (SLOT_FUEL): fuel.
  - Slot 2 (SLOT_OUTPUT): output.
- Fuel: accepted items are coal with damage 1 (charcoal, `up.m` with damage 1) and `RustyRailsToolItems.getCoalCoke()` (coal coke). Burn time from `MiscTools.getItemBurnTime`.
  - Corrected values: charcoal 1600 (`MiscTools#getItemBurnTime` falls through to vanilla `anr.a`). Coal coke 6400 (`common/items/FuelHandler#getBurnTime`, registered by `ModuleCore:201`; `anr.a` reaches it). The 1200 that was in use is the steel cook time, not a burn time.
  - Coal (not a blast fuel here) is 3200 in `MiscTools#getItemBurnTime`. `ModuleFactory#getFuelValues` gives coke 3200; which one the game uses is UNSURE.
  - Creosote bottle and bucket: not named by `FuelHandler`; no fuel value here.
  - Fuel is taken only when `burnTime <= 10`, and a recipe exists with room in the output. One fuel item is used, and `currentItemBurnTime = itemBurnTime + burnTime`.
  - `burnTime` drops by 5 every tick (`FUEL_PER_TICK = 5`), never below 0.
  - So one coal item (burn time 1600 in vanilla) lasts about 320 ticks; UNSURE on the exact vanilla value, it depends on `MiscTools` (not read).
- Cook: step 8 ticks (`COOK_STEP_LENGTH = 8`), only when `update % 8 == 0` and burning. `cookTime += 8`. When `cookTime >= recipe cookTime`: output gets the recipe output (or `+recipe output size`), input loses 1, `cookTime = 0`.
- Recipe checks use `recipe.isRoomForOutput(output)`. Without a recipe, `cookTime` is not advanced.
- Total cook time for the progress bar = the current recipe's cook time, or 1 when no recipe.
- Burn progress = `burnTime * i / currentItemBurnTime`, clamped.
- Lava: when burning, the blocks at (x+1, y+1, z+1) and (x+1, y+2, z+1) are set to a lava block (`amq.F`, meta 1). When not burning, (x+1, y+1, z+1) is set to `amq.G` meta 7 (UNSURE: these are probably flowing and still lava; not verified). These lava blocks are removed again in `destroyLava` (on reset). A block is placed only where the cell is empty.
- Power: none. Redstone: none (base).
- Textures: marker `'W'` 215 (off), 216 (idle wall), 217 (burning wall).
- Light 13 while burning and `'W'` (from `TileMultiBlockOven`).
- Sides (read, `getStartInventorySide` and `getSizeInventorySide`, lines 215-225): DOWN gives slot 1 (fuel); UP gives slot 0 (input); every other side gives slot 2 (output). Each side exposes 1 slot.
- `addItem` (lines 279-309, read; only when the structure is valid): coal with damage 1 (charcoal) and coal coke go to fuel slot 1. Any stack with a blast furnace recipe goes to input slot 0. Anything else is refused. Returns the count inserted.
- `extractItem` (lines 312-325, read): takes from output slot 2 only, up to `maxItemCount`.

### Water tank (`alpha/TileTankWater`, extends `TileTank`)
- Pattern (lines 214-223, read): 5 layers, footprint 3x3, centre of layer y2 is `A` (air). Master cell (x1,y1,z1) = bottom corner.
  | Layer | Contents |
  |---|---|
  | y0, y4 | empty |
  | y1, y3 | 3x3 `B` |
  | y2 | 3x3 `B` with centre `A` |
  26 blocks.
- Tank: one `FilteredTank` 400000 mB holding still water only (`amq.E`), pressure 1.
- Item slots: 0 = input (`SlotWaterOrEmpty`: water containers or empty containers), 1 = output. Every 8 ticks `processContainers` moves liquid between the tank and those slots.
- Refill every 8 ticks, not in the Nether (`u.h == -1`), master only: base 10 mB times the biome humidity (`biome.G`).
  - If none of the 3x3 cells one block above the structure (y+3) can see the sky, the rate is halved.
  - If open to the sky and raining: halved in a snowy biome (`biome.c()`), times 3 otherwise.
  - The result is floored, minimum 1 mB per 8 ticks.
  - Example: humidity 0.8, open, no rain gives 8 mB per 8 ticks, about 1 mB per tick.
- Output: every tick the tank pushes up to 40 mB/tick to adjacent tank containers on the five non-top sides (`getOutputOnSide`: UP gives nothing). Neighbours are re-read on neighbour change.
- Input: `fill` accepts water only, and only from the UP side. `drain` always returns null: no pipe or tank takes water out except through the outputs above.
- Right-click (master, structure valid): `LiquidManager` may fill or drain from a held container. Otherwise the GUI opens: `EnumGui.TANK`.
- Power, redstone, side inventory: none (no sides defined).
- Texture (`getBlockTexture`): 214 for DOWN (0) and UP (1), 213 for the four sides (2-5).

### Rock crusher (`alpha/TileRockCrusher`, multiblock, 18 slots)
- Two alternative patterns (`map1`, `map2`, lines 312-327, read). Both are 2 layers high (y1, y2). Master cell (x1,y1,z1) = `B` in both.
  | Pattern | Layer y1 | Layer y2 | Footprint |
  |---|---|---|---|
  | map1 | x1: `B D B`, x2: `B D B` | x1 and x2: `B B B` | 2 (x) by 3 (z) |
  | map2 | x1: `B B`, x2: `D D`, x3: `B B` | 3x2 all `B` | 3 (x) by 2 (z) |
  Each has 10 `B` and 2 `D`.
- `D` has no check (any block passes), but the tile in that cell must be a multiblock tile to be linked (see detection). What the `D` cells are meant to hold is UNSURE.
- Slots: 0-8 input, 9-17 output. Max stack 64.
- Sides: UP gives input slots 0-8 (9 slots). Any other side gives output slots 9-17 (9 slots). `addItem` accepts only from UP and only items with a rock crusher recipe.
- Process (`g`, master only): the first input slot with a recipe is used. Each powered tick adds 1 to `processTime`. At `processTime >= 100` the recipe's randomised outputs are checked for room (a copy of the output slots). If there is room, they are added, one input item is removed, sound `mob.irongolem.death` plays (pitch 0.7-0.95), and `processTime` resets. No recipe resets `processTime` to 0.
  - 100 ticks per item.
  - Power: 16 units per tick while working, 1600 per item. Buffer 1600.
  - BuildRust provider `configure(0, 1, 500, 16, 1600)`, perdition `(1, 10)`. The meaning of the first numbers is UNSURE.
- `processActions` every 16 ticks (pause and similar actions).
- Redstone: none. Texture: 3 for DOWN, 5 for UP, 4 for the sides (index = ForgeDirection ordinal).
- GUI: `EnumGui.ROCK_CRUSHER`, opened through the master.

### Rolling machine (`alpha/TileRollingMachine`, single block, not multiblock)
- Slots: 0 = result (1 slot). 1-4 = buffer (4 slots). The 3x3 craft grid is a separate matrix (`RollingContainer`), not in those slots.
- Sides: UP gives buffer slots 1-4 (insert). Any other side gives result slot 0 (extract).
- `addItem` (any side): an item goes into a grid slot that already holds the same item (up to its max), the smallest count first. Items with no matching grid slot are refused. Returns the count inserted.
- `extractItem`: takes from the result slot only.
- Tick (`g`, every tick, host only):
  1. Each buffer item moves into the matching grid slot with the smallest count. Items with no match, or that are not valid, are dropped.
  2. Grid slots holding exactly 1 item take one matching item from an adjacent chest-class inventory (`anm`, UNSURE: probably chest).
  3. `processActions` every 16 ticks.
  4. If not paused: find the recipe (`RollingMachineCraftingManager.findMatchingRecipe`). No recipe or `canMakeMore` false gives progress 0. Progress 100 or more: if the output fits in slot 0, each grid slot loses 1 and the output moves to slot 0; progress 0. Otherwise progress +1 per tick while power is paid.
- Time: 100 ticks per craft.
- Power: 5 units per tick (`ACTIVATION_POWER`). `MAX_RECEIVE` 100, `MAX_ENERGY` 500. BuildRust provider `configure(0, 1, 100, 5, 500)`, perdition `(1, 40)`. Parameter names UNSURE.
- Redstone: none. Texture: 186 for DOWN, 188 for UP, 187 for the sides.
- GUI: `EnumGui.ROLLING_MACHINE`. Opens only within 64 squared distance of the player.

### Steam oven (`alpha/TileSteamOven`, multiblock inventory, 18 slots, tank)
- Pattern (lines 398-406, read): 2 layers (y1, y2), footprint 2x2, all `B`. 8 blocks. Master cell (x1,y1,z1) = bottom corner.
- Slots: 0-8 input, 9-17 output.
- Sides: UP gives input slots 0-8. Any other side gives output slots 9-17. Each side exposes 9 slots.
- Tank: 8000 mB steam only (`FilteredTank`, `LiquidFilter.STEAM`).
- Cycle (every 16 ticks, master, host):
  - Idle (`cookTime <= 0`), a recipe exists in the input, and steam >= 8000 mB: drain 8000 mB and set `cookTime` to 1.
  - Running with a recipe: `cookTime` += 16 each step.
  - At `cookTime >= 256` and `smeltItems()` succeeds: `cookTime` = 0, `finishedCycle` true (client steam puff), sound `machine.steamburst`.
  - No recipe: `cookTime` = 0.
  - So 256 ticks and 8000 mB per batch (31.25 mB per tick). Up to 9 items per batch (`ITEMS_SMELTED` 9). `smeltItems` details UNSURE (not read).
- Verified (`TileSteamOven#smeltItems`, `#hasRecipe`, `#g`): the smelt takes from input slots 0-8 only. Passes go over the 9 slots in order, taking one item from each slot whose one item smelts (`getSmeltingResult`) and whose result fits the output. Passes repeat while fewer than 9 items were taken; a pass is not cut off at 9, so one batch can take more than 9. A batch with nothing smelted keeps `cookTime` at 256 or more and tries again on the next 16-tick step.
- Verified (`#hasRecipe`): a recipe exists when any input slot 0-8 smelts, room or not. Every 16 ticks: idle (`cookTime <= 0`) with a recipe and steam drains 8000 mB and sets `cookTime` to 1; running with a recipe adds 16; without a recipe `cookTime` is set to 0.
- Facing: set from the placing player (`MiscTools#getHorizontalSideClosestToPlayer`), default NORTH. A wrench on a horizontal side: if already facing that side, turn to the opposite side; otherwise face that side. Then the master is retested.
- Textures (structure valid): the facing side shows 4 sprites by position: 6 (top layer, one half), 7 (top, other half), 8 (bottom, one half), 9 (bottom, other half). Which half is tested depends on the facing: NORTH tests pattern x=2, SOUTH x=1, WEST z=1, EAST z=2. Other horizontal sides: 2 (243). UP and DOWN: 0 (226). Invalid structure: the same, but with no front.
- Redstone: none. GUI: opened through the master with `EnumGui.STEAN_OVEN` (spelling as in the Java; UNSURE it exists under that name).

### Steam turbine (`alpha/TileSteamTurbine`, multiblock, 1 slot)
- Patterns (lines 455-470, read). Both 2 layers high. Master cell (x1,y1,z1) = `B`.
  | Pattern | Layer y1 | Layer y2 | Footprint |
  |---|---|---|---|
  | map1 | 2x3 all `B` | x1 and x2: `B W B` | 2 (x) by 3 (z) |
  | map2 | 3x2 all `B` | x1: `B B`, x2: `W W`, x3: `B B` | 3 (x) by 2 (z) |
  Each has 10 `B` and 2 `W`. The `W` cells are the wall marker: they drive the gauge texture.
- Slot 0: turbine rotor (`RustyRailsPartItems.getTurbineRotor`). Only that item runs the turbine.
- Tanks: 0 = steam, 4000 mB, steam only. 1 = water, 4000 mB, pressure 1, water only.
- Per tick (master, host): if energy < 64 and steam >= 320 mB and the rotor is present:
  - use 320 mB steam, add 64 energy units;
  - with a 3/4 chance (`nextInt(4) != 0`), fill 2 mB water into tank 1;
  - with a 1/200 chance, damage the rotor by 1.
- Output (`output`, 0-100): each tick `output` = (output × 49 + (100 if it produced this tick, else 0)) / 50. Gauge state from it: below 30 = 0, below 70 = 1, otherwise 2. Sent to the client when it changes (only when the structure has a `W`).
- Energy out, per tick:
  - IC2 installed: `emitEnergy(100)`, takes 64 × (100 − accepted) / 100.
  - UE conductors on each side: if the request is at least 5000 W at 120 V, produce 5000 W and take 64; otherwise a ratio of the request. Pack `ElectricityPack(41.67, 120)`.
- `getMaxEnergyOutput`, `needsMaintenance` (435-453) and `onDisable` not read. UNSURE.
- Redstone: none. Texture: `getBlockTexture` (242-323) not read. Index array is `2,2,2,2,32,2,0,1,16,17,18,32,33,34`, mapping to states UNSURE.

## A. Iron tank (`beta/TileTankIron` base, `TileTankIronWall`, `TileTankIronGauge`, `TileTankIronValve`)

Block ids: `EnumMachineBeta` `TANK_IRON_WALL`, `TANK_IRON_GAUGE`, `TANK_IRON_VALVE`. Module TRANSPORT. Tags `rc.machine.beta.tank.iron.{wall,gauge,valve}`. Resistance 15. Recursion depth 500 (`getMaxRecursionDepth`).

### Structure
- Shell of `N x N` footprint and `h` layers. `N` is the interior width: 3, 5, 7 or 9. `h` is 4 to 8 layers. Built in `TileTankIron#buildPatterns`, read in full.
- `N = 5` is built only if the server config `getMaxTankSize()` is at least 5; `N = 7` needs 7; `N = 9` needs 9. The config default is UNSURE. Client always builds all patterns.
- Layers, bottom to top (with stacking allowed, the default case is UNSURE; see below):
  | Layer | N = 3 | N = 5, 7, 9 |
  |---|---|---|
  | bottom | all `B`, centre `M` | outer ring `B`, inside `W`, centre `M` |
  | middle (every layer between) | corners `B`, edge midpoints `W`, centre `A` (air) | corners `B`, edges `W`, interior `A` |
  | top | all `B`, centre `T` | outer ring `B`, inside `W`, centre `T` |
- Markers: `B` = iron wall only (meta `TANK_IRON_WALL`). `W` = any tank block (wall, gauge or valve). `M` and `T` = any tank block; a non-multiblock tile there is removed (`k.r`). `A` = air. `O` = outside, must not be a tank block.
- Master cell: `M` (bottom centre). Offsets: `x = z = 2` for N=3, `3` for N=5 and `4` for N=7, `5` for N=9 (`yOffset` 0).
- Stacking: with `allowTankStacking` on (UNSURE default), the pattern is the layers above. With it off, the pattern gets an extra empty `O` layer above and below, and the master Y offset becomes 1.
- Each pattern stores its own entity box. A living entity inside the box makes the structure `INVALID`.
- Wall blocks in the sides (`W` cells) can be walls, gauges or valves. Bottom/top centres can be any tank block.

### Capacity
- Capacity = `N * N * h * 16000` mB (`onPatternLock`, master only; the other tiles hold no liquid).

| N \ h | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|
| 3 | 576,000 | 720,000 | 864,000 | 1,008,000 | 1,152,000 |
| 5 | 1,600,000 | 2,000,000 | 2,400,000 | 2,800,000 | 3,200,000 |
| 7 | 3,136,000 | 3,920,000 | 4,704,000 | 5,488,000 | 6,272,000 |
| 9 | 5,184,000 | 6,480,000 | 7,776,000 | 9,072,000 | 10,368,000 |

- Inventory: 2 slots (`StandaloneInventory`, GUI title `gui.tank.iron`). Slot 0 = input (`SlotLiquidContainer`), slot 1 = output.
- Every 8 ticks (master): `processContainers(tank 0, inv, 0, 1)` fills or empties containers in the slots.
- Every 128 ticks (master): client sync.
- Right-click: if structure valid, `LiquidManager.handleRightClick` on the tank (fill or drain with a held container). Otherwise the GUI opens: `EnumGui.TANK`. A held item with id `up.aE` blocks the GUI (UNSURE what `aE` is).
- Pipes and tanks: `TileTankIron` itself has no `fill` or `drain` methods of its own. Liquid moves in and out through the valves only (see below).

### Valve (`TileTankIronValve`)
- Texture array `TANK_IRON_VALVE` = `{35, 35, 51, 51, 51, 51, 19, 20}`. Rule (`getBlockTexture(side)`):
  - Structure valid and the neighbour on that side is outside (marker `A` or `O`): sprite `texture(side)`, i.e. 35 for DOWN and UP, 51 for the four sides.
  - Structure valid and the neighbour is part of the structure: DOWN or UP face = sprite 19 (`texture 6`); a side face = sprite 20 (`texture 7`).
  - Structure invalid: `texture(side)`.
- `fill` (any side, all index values) adds to the master tank and sets `filling` = 20 ticks (sync to client when it changes). Returns the amount accepted.
- `drain` works only if the valve is in the bottom two layers: `patternPosY - masterOffsetY <= 1`. Above that, drain returns null and `getTankPressure` is 0. Bottom two layers have pressure 1.
- Auto-transfer (master valve only, every tick): a valve directly below (block at `y-1`) that is another valve of a valid structure with marker `T` gets the liquid:
  - If the lower tank is nearly full (`>= capacity - 1000`): the lower tank pushes up to what fits in this tank (up to 1000 mB) into this tank.
  - Otherwise this tank pushes up to 1000 mB/tick down into the lower tank.
  - A valve with no valid lower `T` valve does nothing.
- Redstone, power: none. Sides: the valve is solid, no sides are used for items.

### Gauge (`TileTankIronGauge`)
- Texture array `{36, 36, 36, 36, 36, 36, 52, 53, 37, 21}` (indexes 0-5 = sides, 6 to 9 = special).
- Rule (`getBlockTexture(side)`):
  - Structure invalid or no pattern: `texture(side)` = 36.
  - Neighbour in the face direction is a structure block (not `A`/`O`): sprite 52 (`texture 6`).
  - Horizontal faces (N, S, E, W) of a gauge that is not on the outside surface: check the gauge block above and below (same meta). Both: 37 (`texture 8`). Only above: 53 (`texture 7`). Only below: 21 (`texture 9`). Neither: 36.
  - UP or DOWN faces: if the cell above the gauge is `A` or `O` (top surface), check the blocks at `z-1` and `z+1` the same way (both 37, only north 53, only south 21, else 36). Otherwise 36.
- No other logic.

### Wall (`TileTankIronWall`)
- Texture array `{19, 19, 20, 20, 20, 20}`: DOWN and UP = 19, four sides = 20. Structure state does not change it.

### Sprite file
- All three use the machine sheet `/rustyrails/client/textures/machines.png` (see section D). The liquid inside is drawn by `RenderIronTank` with the fluid's own texture (not read, UNSURE).

## B. Boiler (`beta/TileBoiler`, `TileBoilerTank`, `TileBoilerFirebox`, `TileBoilerFireboxSolid`, `TileBoilerFireboxLiquid`)

Blocks: `BOILER_FIREBOX_SOLID`, `BOILER_FIREBOX_LIQUID`, `BOILER_TANK_LOW_PRESSURE`, `BOILER_TANK_HIGH_PRESSURE` (module ENERGY). Constant names `TANK_WATER = 0`, `TANK_STEAM = 1` (tank indexes).

### Pattern (`TileBoiler#buildMap`, read in full)
- Layers: y0 empty. y1 = firebox layer, `w x w` interior of `F` (firebox), ring `O`. y2 .. y(th+1) = tank layers, `w x w` interior of the tank char (`H` high or `L` low), ring `O`. Top layer empty. Array is `(th+3) x (w+2) x (w+2)`.
- `F` cells: the firebox block must be the same type as the tile that tests (uniform), and in the firebox set. Ring `O` cells must not be a boiler block.
- Master cell: offset (1,1,1), i.e. the bottom firebox corner. The master is the firebox.
- Patterns in order (the first valid wins): the six `H` patterns, then the six `L` patterns.

| Pressure | (w, tank layers th) | numTanks | Steam per tank cap | Ticks per conversion | Max heat |
|---|---|---|---|---|---|
| H (high) | (3,4) | 36 | 32 | 8 | 1000 |
| H | (3,3) | 27 | 32 | 8 | 1000 |
| H | (3,2) | 18 | 32 | 8 | 1000 |
| H | (2,3) | 12 | 32 | 8 | 1000 |
| H | (2,2) | 8 | 32 | 8 | 1000 |
| H | (1,1) | 1 | 32 | 8 | 1000 |
| L (low) | same six sizes | same | 16 | 16 | 500 |

- `numTanks = w * w * th`. The firebox layer has `w*w` firebox blocks.
- Mixing high and low tank layers is not valid (the `H`/`L` markers are exact).

### Tanks (`TileBoilerFirebox#onPatternLock`)
| Tank | Capacity | Fluid |
|---|---|---|
| 0 water | `numTanks * 4000` | water (`LiquidFilter.WATER`) |
| 1 steam | `numTanks * 1000 * steamPerTank` (32000 per tank for high, 16000 per tank for low) | steam, pressure 1 |
| liquid firebox tank 2 | 16000 mB fuel (`BoilerFuelTank`, accepts only liquids with a boiler fuel value) | boiler fuel |

- Tank pressure: steam tank pressure 1. Boiler tanks (`TileBoilerTank`) have no tank of their own: `getTank` returns the master's steam tank.

### Heat (`TileBoilerFirebox#increaseHeat`, `#reduceHeat`, host, every tick, master only)
- `heatLevel = heat / maxHeat`. `heat` starts at 20 and is reset to 0 when the pattern changes.
- Burning (`isBurning`): add per tick `(0.05 + 0.05 * k) / numTanks`, where `k` counts the thresholds `heatLevel < 0.25`, `< 0.5`, `< 0.75` that hold. Result (per tank count 1): below 0.25: +0.20; 0.25 to 0.5: +0.15; 0.5 to 0.75: +0.10; 0.75 and up: +0.05. Capped at max heat.
- Not burning: subtract `(0.05 + 0.05 * k) / numTanks` where `k` counts `> 0.25`, `> 0.5`, `> 0.75`. Result (per tank count 1): above 0.75: -0.20; 0.5 to 0.75: -0.15; 0.25 to 0.5: -0.10; 0.25 and below: -0.05. Floor 20.

### Fuel (`#getFuelPerConversion`, `#addFuel`, `#g`)
- Each conversion is every `ticks` (8 high, 16 low): `burnCycle` counter.
- `fuelNeeded = getFuelPerConversion(numTanks) * numTanks` where `getFuelPerConversion(n) = f * (9 - 8h)` and `f = 6.4 - 0.08 n`, `h = heat / maxHeat`.
  - Example: n = 36, h = 1: 126.72 per conversion. h = 0: 1140.5.
- While `burnTime < fuelNeeded`: `addFuel` (take one fuel, add its burn value to `burnTime`). Stops when no fuel.
- If `burnTime >= fuelNeeded`: `burnTime -= fuelNeeded`, `burning = true`. Otherwise `burning = false`. Burning changes send a client update.
- Burn progress: `burnTime / currentItemBurnTime * i`.
- Light 13 when burning (`getLightValue`), and the texture flag below.

### Steam production (per conversion, when `heat >= 100`)
- Drain `numTanks` mB of water (or what is there), then add `160 * water drained` mB of steam to tank 1.
- Per tick: water `numTanks / ticks` mB, steam `160 * numTanks / ticks` mB. High (8 ticks): water `numTanks/8`, steam `20 * numTanks` per tick. Low (16 ticks): water `numTanks/16`, steam `10 * numTanks` per tick.
- Example: 36 tanks high: 4.5 mB water per tick, 720 mB steam per tick made.
- Output to the world: every tick (`TileBoiler#g`, any boiler tile), if steam is present and (`heat < 100` or steam `>= half` capacity): `outputLiquid(outputs, 1, 80)`, up to 80 mB/tick to neighbours.
  - Firebox neighbours: `ISteamUser` tiles (engines).
  - Tank neighbours: any `ITankContainer` that is not a boiler tile.
- Steam tank is capped at `numTanks * 1000 * steamPerTank`.

### Water input
- Fill from pipes or tanks: only at the firebox (`TileBoilerFirebox#fill(from)` = `fill(0)`). The tank blocks (`TileBoilerTank`) and `TileBoiler#fill(from)` refuse all fluid.
- `fill(0, water)` when `heat >= 300` and the water tank is empty: explosion (see below) and the fill is refused in `TileBoiler#fill(int)`. The firebox's own water wrapper explodes and still fills.
- Water containers: every 8 ticks `processContainers` moves water from the solid firebox's slot 0 into tank 0 (empty containers to slot 1). The liquid firebox does the same plus fuel containers into tank 2.
- Right-click on a boiler (structure valid) with a held container: `handleClick` (LiquidManager, tank 0). Else the GUI opens: `EnumGui.BOILER_SOLID` or `BOILER_LIQUID` through the master.

### Explosion
- `TileBoiler#explode`: world explosion at the master, strength `5.0 + 0.1 * numTanks`, with fire (`isFlaming` true). Host only.
- Trigger: water filled into an empty water tank while `heat >= 300`.

### Solid firebox (`TileBoilerFireboxSolid`, 6 slots)
- Slots: 0 water input, 1 water output (empty containers), 2 burn slot, 3-5 fuel stock.
- `process()` each tick: one item moves from stock (3-5) to burn (2). Then `moveOneItem(burn, water output, bucket)`: one bucket-type item from burn goes to output (UNSURE which items).
- Fuel from neighbour inventories: every tick (host), the first adjacent inventory on sides N, S, E, W (not a firebox) that gives a fuel item moves one into stock (3-5). Neighbour list rebuilt on neighbour change.
- `getMoreFuel`: take the burn slot item; burn value from `MiscTools.getItemBurnTime` (ticks); the item is depleted (`InvTools.depleteItem`, leaving the container if any).
- Sides: DOWN gives slots 0-1 (size 2; water). Other sides (UP included): slots 2-5 (size 4; fuel), per `getStartInventorySide`/`getSizeInventorySide`.
- `addItem`: any item with burn time `> 0` into slots 2-5 (fuel, `moveItemStack`). A filled container holding water into slot 0. Other items refused.
- `extractItem`: slot 1 (water output) only.
- `needsFuel` (BuildRust trigger): fuel count in slots 2-5 `< 64`.
- Texture: `BOILER_FIREBOX_SOLID` = `{99, 99, 100, 100, 100, 100}`. Side faces (2-5) add +1 while burning: sprite 101. Top and bottom: 99.

### Liquid firebox (`TileBoilerFireboxLiquid`, 2 slots + fuel tank)
- Slots: 0 water input, 1 water output. No fuel items.
- Fuel tank 2: `BoilerFuelTank` 16000 mB, fills only with boiler-fuel liquids (`FuelManager.getBoilerFuelValue > 0`). `fill(from)`: water goes to tank 0, fuel to tank 2.
- `getMoreFuel`: drain 1000 mB from tank 2; burn value = `FuelManager.getBoilerFuelValue(fuel)` (per 1000 mB); if less than 1000 mB, scale by amount / 1000. Units of the value: UNSURE (FuelManager not read).
- `addItem`: a container with water or boiler-fuel liquid goes to slot 0.
- `extractItem`: slot 1.
- `getTank(side)`: DOWN gives the water tank (with explosion wrapper), other sides give tank 2 (fuel).
- Texture: `BOILER_FIREBOX_LIQUID` = `{115, 115, 116, 116, 116, 116}`, side faces +1 while burning (117).

### Boiler tanks (`TileBoilerTankLow`, `TileBoilerTankHigh`)
- Textures: low `BOILER_TANK_LOW_PRESSURE` = `{97, 97, 98, 98, 98, 98}` (top and bottom 97, sides 98). High `BOILER_TANK_HIGH_PRESSURE` = `{113, 113, 114, 114, 114, 114}`. No burning variant.
- Fill: refused (returns 0). Drain: via the master's steam tank (index 1). Output steam to neighbours that are not boiler tiles (`getOutputOnSide`).
- The tank's own `getTank` returns the master's steam tank.
- Pattern marker: `H` for high, `L` for low: the tank block's meta must match.

## C. Steam engines (`beta/TileEngine`, `TileEngineSteam`, `TileEngineSteamHobby`, `TileEngineSteamLow`, `TileEngineSteamHigh`)

Blocks: `ENGINE_STEAM_HOBBY` (sprite 83), `ENGINE_STEAM_LOW` (84), `ENGINE_STEAM_HIGH` (85) in the enum. Module ENERGY. Gui: `EnumGui.ENGINE_STEAM` (low, high), `EnumGui.ENGINE_HOBBY` (hobby). Redstone: `canConnectRedstone` true.

### Common engine (`TileEngine`)
- Output direction `direction` (default UP). `switchOrientation` (wrench) cycles to the next neighbour side that holds a powered tile (`EngineTools.isPoweredTile`). Placing sets it too.
- Solid: the face opposite the output side. Pipes connect on every side except the output side (`isPipeConnected`).
- Powered: needs a redstone signal (`checkPower`: world redstone power at the block, `k.A` or `k.B`; which call is which is UNSURE). Unpowered: energy drops by 1 per tick when above 1 MJ, steam use stops, steam vents (5 mB/tick).
- Energy stage from `energy / maxEnergy`: BLUE < 0.2, GREEN < 0.4, YELLOW < 0.6, ORANGE < 0.8, RED < 1.0, OVERHEAT at 1.0.
- OVERHEAT: `overheat()` subtracts 5 MJ and vents 5 mB steam per tick. No output while overheated. A wrench use resets the stage (`resetEnergyStage`).
- Piston speed (host): `max(0.16 * energyLevel, 0.01)` per tick. Client uses stage values: BLUE 0.01, GREEN 0.02, YELLOW 0.04, ORANGE 0.08, RED 0.16, OVERHEAT 0.
- Sending power: when the stroke passes 0.5 progress in stage 1 and the output tile is a power receptor: `extractEnergy(receiver min, receiver max, true)` and `receiveEnergy` to it. Engine stroke starts only if `extractEnergy(..., false) > 0`.
- `extractEnergy(min, max, doExtract)`: needs `energy >= min`. Limit = `min(max, maxEnergyExtracted + 0.5 * extraEnergy)`, then takes up to that from stored energy.
- Energy: `addEnergy` capped at `maxEnergy`.
- Output display: `"%3.1f MJ"` (`GuiEngineSteam`, `GuiEngineSteamHobby`).
- Power provider: `configure(0, 2, maxEnergyReceived, 1, maxEnergy)`.
- `currentOutput` = `(currentOutput * 74 + output) / 75` per tick: a moving average of the last output in MJ.

### Steam engine (`TileEngineSteam`, base of low, high and hobby)
- Steam tank 0: `FilteredTank` (steam only), capacity 8000. Hobby sets it to 4000.
- `fill(from)`: refused when not powered. Only steam fills tank 0. `drain` returns null (no pipe takes steam out).
- Each tick (`burn`), when not overheated:
  - Powered: if steam `>= capacity/2 - 160` (4000 - 160 = 3840 for 8000), drain up to `steamUsedPerTick - 1` mB into `steamUsed`.
  - Always drain 1 mB into `steamUsed`.
  - Powered: if `steamUsed >= steamUsedPerTick`: `steamUsed -= steamUsedPerTick`, output = max MJ, `addEnergy(max MJ)`.
  - Unpowered: `steamUsed = 0` and vent 5 mB.
- `currentOutput` moving average as above.
- Steam particles: BLUE 1, GREEN 2, YELLOW 3, ORANGE 4, RED 5, OVERHEAT 8 per client tick (when active or overheated).

| Engine | Max MJ per tick (`getMaxOutputMJ`) | Steam per tick (`steamUsedPerTick`) | Steam per MJ | Steam tank | Energy cap (`maxEnergy`) | Max received (`maxEnergyReceived`) | Max extracted per stroke (`maxEnergyExtracted`) |
|---|---|---|---|---|---|---|---|
| Hobby | 2 | 10 | 5 | 4000 | 10000 | 300 | 40 |
| Low | 4 | 20 | 5 | 8000 | 20000 | 600 | 80 |
| High | 8 | 40 | 5 | 8000 | 30000 | 1200 | 160 |

- Full power uses steam at 5 mB per MJ. The MJ sent per stroke is at most `maxEnergyExtracted`, and at most the receiver's max.
- Piston speed at full stored energy (`energyLevel` 1): 0.16 per tick, a stroke about 6 ticks. At low energy (0.01 per tick) a stroke takes about 100 ticks.
- Textures: `TileEngine` and `TileEngineSteam` do not override `getBlockTexture`, so the tile returns the base value 0 (machines.png sprite 0). The engine body is a `RenderPneumaticEngine` (TESR and item) model (see below). UNSURE if the block-face fallback (`BlockMachine.a(side, meta)`, not read) shows the enum sprite 83/84/85.

### Hobby engine (`TileEngineSteamHobby`, self-burning)
- Extra interface: fuel and heat. Output 2 MJ per tick at full steam (10 mB/tick).
- Inventory (3 slots): 0 fuel, 1 water input (filled containers), 2 output (empty containers).
  - Sides: UP gives slot 1 (size 1, water input). DOWN gives slot 2 (size 1, output). Other sides give slot 0 (size 1, fuel).
  - `addItem`: filled containers into slot 1; burnable items into slot 0.
  - `extractItem`: slot 2 only.
  - Every 8 ticks: `processContainers(this, tank 1, inv, 1, 2)` moves water from slot 1 into tank 1 and empties to slot 2.
- Tanks: 0 steam (cap 4000, FilteredTank steam), 1 water (4000 mB, water only).
  - `fill(from)`: steam to tank 0 when powered; water to tank 1. Other fluids refused.
  - `fill(1, ...)` when heat `>= 300` and water tank empty: explosion (strength 2.0, fire).
- Fuel conversion every 20 ticks (`burnCycle`): `fuelNeeded = round(8 * (9 - 8h))` with `h = heat / 500`. That is 8 at full heat, 72 at zero. While `burnTime < fuelNeeded`: `addFuel` (only if powered and not overheated) takes one item from slot 0 and adds its burn time (`MiscTools.getItemBurnTime`). Then `burnTime -= fuelNeeded` (floor 0).
- Steam: if `heat >= 100`, each conversion drains 1 mB of water and adds 160 mB of steam to tank 0. That is 8 mB steam per tick on average, less than the 10 mB/tick full-load need, so the engine runs at about 80% duty when fuel and water keep up.
- Heat per tick (`increaseHeat` while `isBurning`, `reduceHeat` otherwise): rise `0.05 + 0.05` per threshold `< 0.25`, `< 0.5`, `< 0.75` (up to 0.20). Fall: `0.05 + 0.05` per threshold `> 0.25`, `> 0.5`, `> 0.75` (up to 0.20). Heat capped 500 and floor 20.
- Heat level for the gauge: `(heat - 20) / 480`.
- Light and texture: `ENGINE_STEAM_HOBBY` sprite 83 (single sprite entry).
- `ITemperature` implemented: `getTemperature()` = heat.
- `needsFuel` (BuildRust trigger): slot 0 empty or fewer than 8 items.
- Water and steam of the hobby use tank 0 for steam: its `getTank` for UP and DOWN is steam; for sides the water wrapper (tank 1).

### Low and high engines
- Just the stats in the table. No fuel, no heat.

## D. Sprite sheets (per block) and fixes for the open UNSUREs

- `BlockMachine.getTextureFile()` = `/rustyrails/client/textures/machines.png`. `ItemMachine.getTextureFile()` = the same. No subclass in `blocks/machine` overrides it, so every alpha and beta machine block (coke oven, blast furnace, steam oven, rolling machine, rock crusher, water tank, turbine, iron tanks, boiler tanks, fireboxes, hobby, low, high engines) uses `machines.png`. Sprite numbers in this file are the enum arrays above.
- Engine body is not on machines.png: `RenderPneumaticEngine(texture)` with:
  - Hobby: `/rustyrails/client/textures/engines/steam_hobby.png`
  - Low: `/rustyrails/client/textures/engines/steam_low.png`
  - High: `/rustyrails/client/textures/engines/steam_high.png`
  Same file used for the item renderer (`addItemRenderer`) and the TESR.
- Engine model parts (`RenderPneumaticEngine#render`): `ModelEngineFrame`, `ModelEngineBase`, `ModelEngineTrunk` (five colour parts: blue, green, yellow, orange, red, one shown for the current energy stage, see `ModelEngineTrunk#render(stage, factor)`), `ModelEnginePiston` (moves with the piston progress). Angles from `angleMap` (6 entries, one per output direction); body rotates to `orientation`.
- Iron tank TESR: `RenderIronTank` for gauge, wall and valve. Liquid drawn with the fluid's texture (`bindLiquidTexture`). The fill height is from `getVerticalScaleSide` (UNSURE in full).
- Turbine block texture (`TileSteamTurbine#getBlockTexture`, read in full):
  - Top and bottom (sides 0 and 1): pattern map1 (index 0) = sprite 18 (`texture 10`); map2 = sprite 2 (`texture 0`).
  - Gauge marker `W` (any side not top or bottom): sprite 32 + gauge state (`texture 11 + gaugeState`): 32 low (state 0), 33 mid (1), 34 high (2).
  - Map1 (`patIndex 0`), side N (2) and S (3) only: front face sprites: side 2 uses `texture 6` (sprite 0) on top layer x=2, `texture 7` (sprite 1) on top layer other, `texture 8` (16) bottom layer x=2, `texture 9` (17) bottom other. Side 3 uses x=1 for the same split.
  - Map2 (`patIndex != 0`), side W (4) and E (5): same split using z (side 4 uses z=1, side 5 uses z=2).
  - Any other face, and invalid structure: `texture(0)` = sprite 2.
- Turbine maintenance (`needsMaintenance`, read in full): true when the master has no rotor, the rotor is not `RustyRailsPartItems.getTurbineRotor` (sample), or rotor damage / max damage `> 0.75`.
- Turbine disable (`IDisableable`): `onDisable(duration)` sets `disabled` on the master. `isDisabled()` is `disabled <= 0`. Who decrements `disabled` is UNSURE (not found in the read range).
- Coke oven sides: UP = slot 0 (1, input); DOWN = slot 3 (1, top liquid container); others = slots 1-2 (2, output and bottom liquid container).
  - `addItem`: an empty container goes to slot 3 first (`moveItemStack` into `InventoryMapper(mBlock, 3, 1)`). A synthetic item is refused. A coke-oven recipe item goes to slot 0. Others refused.
  - `extractItem`: slots 1-2 (`invOutput`), any side.
- Blast furnace sides (read in full):
  - DOWN gives slot 1 (fuel), size 1.
  - UP gives slot 0 (input), size 1.
  - Other sides give slot 2 (output), size 1.
  - `addItem` is in part 2 (fuel to slot 1 and recipe items to slot 0, as recorded).

## Not read yet
Still open:
- `TileSteamOven` `smeltItems` (209-234): how many items per batch and which input is used
- `TileTank` (base of the water tank, `common/blocks/machine/TileTank.java`: `fill`, `drain`, `outputLiquid`)
- `TileBoilerFireboxSolid#process` bucket move (`moveOneItem(burn, output, bucket)`): which items
- `FuelManager.getBoilerFuelValue` units (boiler liquid fuel), `MiscTools.getItemBurnTime` values
- `allowTankStacking`, `getMaxTankSize` config defaults (iron tank sizes that are built)
- `IDisableable.disabled` decrement (turbine), `aoe`/entity box sizes beyond the patterns
- `EnumGui` names used by steam oven (`STEAN_OVEN` spelling) and boiler/engine GUIs (`BOILER_SOLID`, `BOILER_LIQUID`, `ENGINE_STEAM`, `ENGINE_HOBBY`, `TANK`) are as in Java; GUI pixel positions are rc-loaders' file.
- `RenderIronTank` fluid fill geometry (`getVerticalScaleSide`, `draw`)
- `common/liquids/tanks`, `common/util/steam`
- `beta/*` (boiler, tanks, engines, sentinel)
- `gamma/*` (loaders, unloaders, dispensers)
- `common/gui/containers` and `client/gui` screens
- `BlockMachine`, `ItemMachine`, `ITankTile`, `TileTank`, `TileMachineItem`

## Settled from the Java (rc-ovens round 3)

- `TileRockCrusher#g` (common/blocks/machine/beta/TileRockCrusher.java 75-145): no entity search, no items thrown on top, no creature damage. Works on the input and output slots only. Sound `mob.irongolem.death` (pitch rand*0.25+0.7, volume 1.5).
- `TileRockCrusher#processActions` (258-268): clears actions; PAUSE is set only when a BuildRust gate action of type PAUSE is queued. Actions are added only at TileRockCrusher.java:274 and TileRollingMachine.java:320, produced by `common/plugins/buildrust/actions/ActionProvider.java` (PAUSE line 17, SEND_CART line 21). Decision: PAUSE left out; only a BuildRust gate can start it.
- `TileRollingMachine#g` (203-295), chest pull at 243-260: each tick, the first grid slot holding exactly one stackable item takes one more of the same item from an adjacent chest (`InvTools#getAdjacentInventories(world,x,y,z, anm.class)`, six sides; `InvTools#removeOneItem` takes one matching item). At most one pull per tick. `anm` is assumed to be the chest class (not confirmed).
- `TileRollingMachine#processActions` (306-316): same PAUSE-only logic as the crusher. Left out.
- `InvTools#getAdjacentInventories` (28-43), `InvTools#removeOneItem` (780-800).
- `TileTankIron#onPatternLock` (104-114): on the master, `tankManager.setCapacity(0, (W-2) * (H - masterOffsetY*2) * (D-2) * 16000)`. On a non-master block, the tank is set to null (no liquid).
- `TankManager#setCapacity` (225-232): sets the capacity, and clamps any liquid above it (excess lost).
- `TileMultiBlock#onMasterReset` (152-153) and `TileTank#onMasterReset` (106-108): empty. `TileTankIron` does not override it. A master reset keeps the liquid.
- `TileTankIronValve#drain` (132-139): returns null when `patternY - masterOffsetY > 1`; otherwise drains. `#fill` (141-161): fills from any side.
- `TileTankIronWall`, `TileTankIronGauge`: no fill or drain methods; they refuse pipes.
- `TileTankWater#g` (74-124): on the master, every 8 ticks rate = 10 * biome humidity; halved if no block of the 3x3 at y+3 sees sky; raining (and not snowy) x3, snowy x0.5; floor, min 1; not in the Nether. `processContainers` every 8 ticks. `#fill` (175-182): from UP and water only. `#getOutputOnSide` (127-129): null.
- Horizon: `BiomeProperties.downfall` (horizon-mod-vocab world/biome.rs:66) via `level_biome_at` + `level_biome_properties` (host/levels.rs 179, 256).

## Boiler, engine and turbine facts (verified in the Java, rc-factory)
- `FuelManager.addBoilerFuel` (common/api/fuel/FuelManager.java:11) is a map from liquid to heat value, read by `getBoilerFuelValue`. Values per 1000 mB: Creosote Oil 3200 (`LiquidItems.java:47`, the liquid is `liquidCreosoteOil`, our `rustyrails:creosote`); BuildRust fuel 96000 (`ModuleCore.java:222`, only when BuildRust is present, our `buildrust:fuel`); Forestry biofuel 32000 (not ours). No buildrust:oil and no lava are registered, so neither is a boiler fuel.
- Liquid firebox `getMoreFuel` (TileBoilerFireboxLiquid.java:59-74): value = `getBoilerFuelValue(fuel)` of 1000 mB; if above 0, drain 1000 mB and scale by amount/1000 when less. The value is added to burnTime in ticks. Fuel tank accepts only fuel-valued liquids (BoilerFuelTank.java:12).
- Liquid firebox `addItem` (TileBoilerFireboxLiquid.java:77-94): slot 0 takes water or fuel-valued containers. `processBuckets`: water into tank 0, then fuel into tank 2 (`processContainers(this, 2, ...)`), slots 0 in and 1 out.
- Solid firebox `addItem` (TileBoilerFireboxSolid.java:127-150): any item with burn time into slots 2-5; water containers into slot 0. `process()` moves one item stock to burn each tick and an empty bucket from burn to slot 1. `getMoreFuel` takes the burn-slot item and `depleteItem` leaves its container.
- Boiler steam output (TileBoiler.java:130-158, TileBoilerFirebox.java:126-129): every boiler block's six sides give steam to a neighbour only when it is an `ISteamUser` (engines and turbine). Pipes do not get boiler steam. Outflow 80 mB per tick, when heat < 100 or steam >= half capacity.
- Hobby engine (TileEngineSteamHobby.java): fuel slot 0 (`addItem`, burn time); liquid input slot 1, output slot 2, processed every 8 ticks into water tank 1 (`burn` line 102). Heat scale: `getHeatLevel = heat / 500` (line 170), max heat 500, so the screen heat bar is heat/500 x 43. Fill: steam only when powered; water always (`fill` lines 356-362). A water fill into an empty tank at heat >= 300 explodes (`fill(int,...)` 365-374).
- Engine placement (TileEngine.java:180-226): `onBlockPlacedBy` calls `switchOrientation`, which tries sides in ForgeDirection order after the current one (Down, Up, North, South, West, East, cycling back to current) and keeps the first whose neighbour is a power receptor (`EngineTools.isPoweredTile`). Default direction is UP. Wrench use calls the same.
- Powered (TileEngine.java:193-199): redstone signal at the block (`k.A || k.B`), checked on neighbour change.
- Steam turbine `TileSteamTurbine#g` (common/blocks/machine/alpha/TileSteamTurbine.java:75-148, master only): when energy < 64 and steam >= 320 and the rotor is present: energy += 64, steam -= 320, water fill of 2 mB with chance 3/4 (`nextInt(4) != 0`), rotor damage `damageItem(rotor, 1)` with chance 1/200 (`nextInt(200) == 0`).
- Turbine output (same method): when energy > 0, `IC2Plugin.emitEnergy(this, 100)` offers up to 100 EU per tick; the energy removed is (100 - unaccepted)/100 x 64, clamped at 0. The UE pack (5000 W at 120 V, lines 59-60, 134-141) is not ours and is not ported.
- Turbine energy cap: energy is only raised while < 64, so it holds at most 127. `getMaxEnergyOutput` = 128 (line 358).
- Turbine tanks (TileSteamTurbine.java:61-67): tank 0 steam 4000, tank 1 water 4000 at pressure 1, water filter. `getTank`: DOWN gives tank 1 (water), any other side gives tank 0 (steam) (lines 405-418). Water comes back to the water tank and is drained from the bottom.
- Rotor (RustyRailsPartItems.java:413-421): `rustyrails:turbine_rotor`, `setMaxDamage(30000)`, stack size 1. `damageItem` (InvTools.java:152-170) adds damage; at the maximum the stack loses one and damage resets, so the one rotor is removed. `needsMaintenance` at damage/max > 0.75 (not ported).
- Screen fluid numbers (screens.rs `fluid`): 1 water, 2 steam, 3 creosote, 4 lava, 5 buildrust oil, 6 buildrust fuel. Boiler and engine hooks use 1, 2, 3, 6; tanks.rs has no steam or creosote entries.

## Anchors, feed station, goggles, magnifying glass, chest loot (rc-factory)
Sources: `common/blocks/machine/alpha/TileAnchorWorld.java`, `TileAnchorPersonal.java`, `beta/TileSentinel.java`, `alpha/TileFeedStation` (`common/blocks/machine/beta/TileFeedStation.java`), `common/items/ItemGoggles.java`, `ItemMagnifyingGlass.java`, `common/plugins/forge/LootPlugin.java`, `common/liquids/LiquidItems.java`.

### World anchor (`TileAnchorWorld`)
- Slot 0 holds the fuel: `RustyRailsConfig.anchorFuelItemID` (`TileAnchorWorld#g`, line 215). Refuel time `anchorRefuel` hours per item (`getRefuelTime`, 267-269); the personal anchor uses `anchorRefuelPersonal` (`TileAnchorPersonal#getRefuelTime`, 26-28). One item sets `fuel = hours * 72000` ticks (line 217). Empty slot 0 at zero fuel releases the ticket (220-221).
- Fuel counts down only while the ticket is held (208-209). `openGui` opens `WORLD_ANCHOR` only while `getRefuelTime() > 0` (92-98).
- Ticket: `ForgeChunkManager.requestTicket(mod, world, NORMAL)` (`getTicketFromForge`, 275-276); `requestPlayerTicket(mod, owner, ...)` for the personal anchor (`TileAnchorPersonal#getTicketFromForge`, 21-23). Ticket data: `xCoord`, `yCoord`, `zCoord` (279-282).
- Chunks: no sentinel -> `getChunksAround(x, z, 1)` (the 3x3 around, 316); with a sentinel -> `getChunksBetween` to the sentinel's chunk, at most `getMaxSentinelChunks()` (`9`, or the ticket's depth below 9, 101-102, 313-314). `MAX_CHUNKS = 9`, `ANCHOR_RADIUS = 1` (lines 37-38).
- Requested only when not powered and it has fuel or needs no fuel (`meetsTicketRequirements`, 271-272); the personal one also needs the owner connected (`TileAnchorPersonal#meetsTicketRequirements`, 31-32).
- Released on redstone power (`g`, 195-196 with `refreshTicket`), on block removal (`onBlockRemoval`, 242-244), and when the sentinel is gone (`g` 228-231, every 128 ticks). `deleteAnchors` config deletes the block (191-193).
- Personal anchor: the ticket is released when the owner has been away more than 6000 ticks (`TileAnchorPersonal#g`, 37-46; `MINUTES_BEFORE_DISABLE = 5`, line 12).
- Pairing (`TileAnchorWorld#blockActivated`, 71-89): a crowbar on the anchor, when the player has a sentinel in `pairingMap`, pairs it (`setSentinel`, 105-142). The sentinel is pairable when in the same dimension, with chunks aligned on one axis (`xChunk != xSentinelChunk && zChunk != zSentinelChunk` refuses, 112) and within the sentinel's range; a failure message is sent to the player (`gui.anchor.pair.fail.alignment` / `.distance`). Success sets the sentinel position and requests the ticket (134-136).
- `clearSentinel` (144-152): sets -1 and requests the ticket again.

### Anchor sentinel (`TileSentinel`)
- A crowbar click on the sentinel stores its position for the player (`pairingMap.put(player, WorldCoordinate(dimension, x, y, z))`, `TileSentinel#blockActivated`, 23-40), then the crowbar's `onWhack`. The anchor's next crowbar click completes the pair.

### Feed station (`TileFeedStation`)
- Constants: `AREA = 3`, `MIN_FEED_INTERVAL = 128`, `FEED_VARIANCE = 256`, `ANIMALS_PER_FOOD = 2` (lines 23-26).
- Food in slot 0. Every 32 ticks it pulls one matching item from each adjacent inventory (`InvTools.moveOneItem(inv, this, EnumItemType.FEED)`, `g` 64-69) while slot 0 is not full.
- Feeds when not powered (`!powered`, `onNeighborBlockChange` sets it from redstone), a food is in slot 0, and the timer has run out (`feedTime--`, 73-74). Next feed in `128 + rand(256)` ticks (75).
- Target area: from `(x, y-1, z)` to `(x+1, y+3, z+1)` grown by 3 on X and Z (76-77).
- Target: a living animal with `c(food)` (breeding item) that `feedAnimal` accepts: `animal.b() == 0` (adult) and `!animal.r()` (not already in love) (114-120). The animal is put in love for 600 ticks (`d = 600`), hearts spawn (128-141). The first feed of each food item is also counted: food is used on every second animal (`feedCounter` 2, 81-86). One food item is depleted per two animals.
- Limits: one animal per feed. `EntityAIMateBreeding.modifyAI` runs on the host (122).
- Screen: `ContainerFeedStation` with one feed slot (`SlotFeed`); the GUI is `GuiFeedStation`. Not read in detail.

### Goggles (`ItemGoggles`)
- Auras: `Aura` enum `NONE`, `ANCHOR`, `TUNING` (`ItemGoggles.java:117-133`); the cycle is `aura = (aura + 1) % AURAS.length` (`incrementAura`, 49-64), so the order is NONE, ANCHOR, TUNING, NONE.
- Right click (`ItemGoggles#a(stack, world, player)`, 89-98): cycles the aura; on the client it shows `gui.goggles.mode` with the aura name.
- Tooltip (`addInformation`, 108-115): the current aura (`gui.goggles.mode`) and `gui.goggles.tip`.
- What each aura draws: not read (UNSURE; `Aura.ANCHOR`/`TUNING` have no other user in the decompiled source found by name).

### Magnifying glass (`ItemMagnifyingGlass`)
- Right click on a RustyRails tile (`onItemUseFirst`, 65-79, host only): shows the tile's name and owner (`gui.mag.glass.placedby` with `tile.b()`, `tile.getOwner()`); returns true, no other effect.
- Click on a minecart (`onEntityInteract`, 50-63, host only): shows the cart item's display name and `CartTools.getCartOwner(cart)` with `gui.mag.glass.placedby`, and cancels the interaction.
- Signals: not in these two methods (UNSURE whether a signal block is also named).
- `IActivationBlockingItem`: the glass stops the block's own screen from opening on click (`TileMachineBase#blockActivated` returns false for it, line 60).

### Chest loot (`LootPlugin`)
- `addLootMineshaft` -> `mineshaftCorridor`; `addLootTool` -> `mineshaftCorridor`, `villageBlacksmith`; `addLootWarrior` -> `villageBlacksmith`, `dungeonChest`, `pyramidDesertyChest`, `pyramidJungleChest`, `strongholdCorridor`, `strongholdCrossing` (`LootPlugin.java:26-47`).
- Our port: `loot_table_load` (Horizon) adds one pool per vanilla chest table, with the rustyrails entries (`glue/loot.rs`). Chance per chest and the number of rolls are not modelled.
- `fuel.coke` (chest_loot.json entry) has no function in the Java read so far (`UNSURE chance per config`), so nothing is added for it.
- Creosote bottle: `LiquidItems.getCreosoteOilBottle`, 1000 mB, `registerBottle(getCreosoteOilLiquid(1000), item)` (`LiquidItems.java:92`).
