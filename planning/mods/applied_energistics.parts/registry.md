# Applied Energistics rv9-i (MC 1.4.7): registry facts from the Java

Source: `assets/decompiled/appeng-rv9-i/appeng/`. Cites are `Class#method`. Files are read in the decompile's obfuscated form: vanilla references appear as `up.*` (Item), `amq.*` (Block), `ur` (ItemStack), `yc` (World), `qx` (EntityPlayer), `agi` (Material). Their vanilla names are NOT in the files read, so they are shown as written. Tile classes (`appeng/me/tile`) were NOT read.

Key: `UNSURE` = not proven by the files read.

## 0. Mod ids and registration

- Mod: `@Mod(modid="AppliedEnergistics", name="Applied Energistics", version="rv.9.i")` (`AppEng`). Channel `AX2AppEng.net`.
- Item/block registries: `GameRegistry.registerBlock` names `MultiBlock1` (blockMultiA, ItemBlock `AppEngMultiItemBlock`), `MultiBlock2` (blockMultiB), `WorldBlock` (blockWorld, ItemBlock `AppEngWorldItemBlock`) (`AppEng#load`).
- Multi-item: `GameRegistry.registerItem(this,"AppEngMultiItem")` (`AppEngMultiItem#<init>`). Materials: `"AppEngMaterials"`. Tools: name-registered by class (`tools/tool*#<init>`).
- Creative tab: `"Applied Energistics"` (`AppEngConfiguration.creativeTab`).
- Tile registrations (`AppEng#postInit`): TileCable, TileChest, TileController, TileAssembler, TileWireless, TilePatternEncoder, TileTerminal, TileDrive, TileInterface, TilePreformatter, TileInputCable, TileOutputCable, TileCraftingTerminal, TileLevelEmitter, TileAssemblerMB, TileDarkCable, TileStorageBus, TileIOPort, TileCraftingMonitor, TileStorageMonitor, TileColorlessCable, `appeng.tech1.TileGrinder`, `appeng.tech1.TilePhantom`.
- NOT registered, and the blocks are never added: `BlockP2PTunnel`, `BlockProgramableInterface` (no `addSubBlock` in `AppEng#load`; fields are declared, never assigned for use).

## 1. Blocks

### 1.1 Multi-block containers (block ids, meta = addSubBlock order)

Metadata = order of `addSubBlock` (`AppEngMultiBlock#addSubBlock`, `AppEng#load`). Block ids come from config (section 5).

**blockMultiA** (id 900, ItemBlock `MultiBlock1`):

| meta | Java field / class | English name (`this.name`) | Tile (getTE) |
|---|---|---|---|
| 0 | blkCable / `BlockCable(mb,0)` | "ME Cable - " + Colors[0] | TileCable(offset) |
| 1 | blkAssembler / `BlockAssembler` | ME Pattern Provider | TileAssembler |
| 2 | blkController / `BlockController` | ME Controller | TileController |
| 3 | blkDrive / `BlockDrive` | ME Drive | TileDrive |
| 4 | blkPatternEncoder / `BlockPatternEncoder` | ME Pattern Encoder | TilePatternEncoder |
| 5 | blkWireless / `BlockWireless` | ME Wireless Access Point | TileWireless |
| 6 | blkTerminal / `BlockTerminal` | ME Access Terminal | TileTerminal |
| 7 | blkChest / `BlockChest` | ME Chest | TileChest |
| 8 | blkInterface / `BlockInterface` | ME Interface | TileInterface |
| 9 | blkPreformatter / `BlockPreformatter` | ME Preformatter | TilePreformatter |
| 10 to 15 | blkCable_Colored[0..5] / `BlockCable(mb,x)`, x=1..6 | "ME Cable - " + Colors[x] | TileCable(x) |

- Colored cables: loop `for x=1; x<BlockCable.Colors.length` (`AppEng#load`). The array `blkCable_Colored` has 6 slots, so the loop gives 6 colored cables if `Colors.length` is 7. `Colors` is in `IColoredMETile`, NOT read: UNSURE for the exact color names and count.

**blockMultiB** (id 901, ItemBlock `MultiBlock2`):

| meta | Java field / class | English name | Tile |
|---|---|---|---|
| 0 | blkOutputCable / `BlockOutputCable` | ME Export Bus | TileOutputCable |
| 1 | blkInputCable / `BlockInputCable` | ME Import Bus | TileInputCable |
| 2 | blkPhantom / `tech1.BlockPhantom` | "Phantom Block!" | TilePhantom |
| 3 | blkCraftingTerminal / `BlockCraftingTerminal` | ME Crafting Terminal | TileCraftingTerminal |
| 4 | blkLevelEmitter / `BlockLevelEmitter` | ME Level Emitter | TileLevelEmitter |
| 5 | blkCraftingAccelerator / `BlockCraftingAccelerator` | ME Crafting CPU | TileAssemblerMB (quirk: see below) |
| 6 | blkHeatVent / `BlockHeatVent` | ME Heat Vent | TileAssemblerMB |
| 7 | blkAssemblerFieldWall / `BlockAssemblerFieldWall` | ME Assembler Containment Wall | TileAssemblerMB |
| 8 | blkDarkCable / `BlockDarkCable` | ME Dark Cable | TileDarkCable |
| 9 | blkStorageBus / `BlockStorageBus` | ME Storage Bus | TileStorageBus |
| 10 | blkIOPort / `BlockIOPort` | ME IO Port | TileIOPort |
| 11 | blkCraftingMonitor / `BlockCraftingMonitor` | ME Crafting Monitor | TileCraftingMonitor |
| 12 | blkStorageMonitor / `BlockStorageMonitor` | ME Storage Monitor | TileStorageMonitor |
| 13 | blkColorlessCable / `BlockColorlessCable` | ME Cable | TileColorlessCable |

**blockWorld** (id 902, ItemBlock `WorldBlock`):

| meta | Class | Name | Tile |
|---|---|---|---|
| 0 | blkQuartz / `tech1.BlockQuartz` | Quartz Crystal | none (see 1.4) |
| 1 | blkGrinder / `tech1.BlockGrinder` | Quartz Grind Stone | TileGrinder |

### 1.2 Block properties (`AppEngMultiBlock#<init>`, `AppEngWorldBlock#<init>`)

- Multi blocks: material `agi.f` (UNSURE: name of material), hardness `c(1.9F)`, resistance `b(5.0F)` (`AppEngMultiBlock#<init>`). Method names are obfuscated; hardness and resistance are inferred from the usual 1.4.7 names: UNSURE.
- World block (blockWorld): hardness `c(3.5F)`, and `h(16)` (`AppEngWorldBlock#<init>`). `h(16)` is not identified: UNSURE (likely light opacity or similar).
- Harvest tool: none set in code: UNSURE.
- Light: `getLightValue`/`getLightOpacity` ask the tile (`AppEngMultiBlock#getLightValue/getLightOpacity`); tile values NOT read: UNSURE.
- Opaque/normal cube: `b()` and `c()` return false for multi blocks, true for `AppEngWorldBlock` (`AppEngMultiBlock#b/c`, `AppEngWorldBlock#b/c`). `isBlockNormalCube` asks the tile; default true when no tile. UNSURE: which Block method names these overrides map to.
- Torch placement: `canPlaceTorchOnTop` = false (`AppEngMultiBlock#canPlaceTorchOnTop`).
- Solid on side: `isBlockSolidOnSide` is FALSE (no side solid) for: BlockLevelEmitter, BlockCable, BlockColorlessCable, BlockOutputCable, BlockInputCable, BlockStorageBus, BlockPhantom. All others: true (`AppEngMultiBlock#isBlockSolidOnSide`).
- Redstone: `canConnectRedstone` is per sub-block, default false (`AppEngSubBlock#canConnectRedstone`, only for tiles). Weak/strong power asks the tile (`AppEngMultiBlock#b/c(ym...)` -> `AppEngTile#isProvidingWeakPower/StrongPower`).
- Bounding box: default full cube; ICustomCollision tiles supply their own box (`AppEngMultiBlock#a(...)`, `b_`). Shapes of cables and buses are in the tiles, NOT read: UNSURE.
- Facing: `AppEngMultiItemBlock#placeBlockAt` calls `setOrientationBySide` on the tile (tile not read): UNSURE how each block faces.
- Right-click (`onBlockActivated` per sub-block, `AppEngMultiBlock#a(...activate)`), all skip if the player is sneaking (`p.ah()`) unless noted. A tile must exist; `null` tile = nothing happens.
  - ME Pattern Provider (meta 1): GUI id 5.
  - ME Assembler Containment Wall (blockMultiB 7): if the TileAssemblerMB is not complete, do nothing; else GUI 5 (server only).
  - ME Heat Vent (blockMultiB 6): same as wall: GUI 5 if complete.
  - ME Controller (2): GUI 4.
  - ME Drive (3): with IToolWrench in hand: sneak = GUI 19; else rotate `rotation++` mod 4 and mark update. Without wrench: GUI 3 (client returns true).
  - ME Pattern Encoder (4): GUI 2.
  - ME Wireless Access Point (5): GUI 10.
  - ME Access Terminal (6) and ME Crafting Terminal (blockMultiB 3, GUI 13): needs grid; no grid = message "Unable to communicate with controller."; else open GUI (6: `GuiToOpen=7`) and `addViewingPlayer`.
  - ME Chest (7): wrench: sneak = GUI 19, else rotate 0..3. Plain: GUI 1 if the tile is a grid tile.
  - ME Interface (8): GUI 6.
  - ME Preformatter (9): GUI 8.
  - Cables (0 and 10..15, blockMultiB 8 Dark, 13 Colorless): `BlockCableBase` only handles facade items when Better-Buildcraft proxy is present (`BlockCableBase#onBlockActivated`). Otherwise no action.
  - ME Export Bus (blockMultiB 0): with wrench: cycle orientation, `notifyNeightbors`, `Grid.TriggerGridUpdate`. Else GUI 9.
  - ME Import Bus (blockMultiB 1): with wrench: cycle orientation as above. Else GUI 9.
  - ME Level Emitter (blockMultiB 4): with wrench: cycle orientation. Else GUI 14.
  - ME Storage Bus (blockMultiB 9): sneak + wrench = GUI 19. Wrench = cycle orientation. Else GUI 18.
  - ME IO Port (blockMultiB 10): GUI 20.
  - ME Crafting Monitor (11): no grid = "Unable to communicate with controller."; no power = "Crafting Monitor has no power."; else GUI 21 and `addCraftingPlayer`.
  - ME Storage Monitor (12): see code; with ME Conversion Matrix + sneak = `upgrade()`; with wrench + sneak = toggle lock (message "Storage Monitor is now locked./unlocked."); otherwise, if powered, `setItem(hand)`; messages as in `BlockStorageMonitor#onBlockActivated`.
  - ME Wireless Access Point: GUI 10 (above).
  - Crafting CPU (blockMultiB 5) and Phantom (2): see 1.3.
  - Grinder (blockWorld 1): see 1.4.
  - Quartz Crystal block (blockWorld 0): no activation.
- Pick-block: `getPickBlock` returns null for Phantom block (`AppEngMultiBlock#getPickBlock`).

Texture = sprite index in `block.png` (`AppEngConfiguration.GfxPath("block.png")`, `AppEngMultiBlock#getTextureFile`). Side order in `getBlockTextureFromSide(int side)`: 0 = bottom, 1 = top, 2..5 = the 4 horizontal sides (Forge/MCP convention, not proven in these files: UNSURE). Sprites are listed per side below as `side0,side1,side2,side3,side4,side5` where the code gives them. Default `SubBlock` returns 0. Tiles may override, so the tile-driven states (on/off/powered) are UNSURE.

| Block | Sides as written in code | Notes |
|---|---|---|
| ME Pattern Provider | 0:0, 1:6, else 19 | GetTE. Tile may override. |
| ME Assembler Containment Wall | all 37 | |
| ME Heat Vent | all 35 | |
| ME Cable (colorless) | all 85 | |
| ME Cable (colored, meta 0 and 10..15) | `cableColorTexturesLit[offset]` (all sides) | array in IColoredMETile: UNSURE |
| ME Dark Cable | `cableColorTexturesDark[0]` (all sides) | array UNSURE |
| ME Chest | 0:0, 1:3, 2:1, else 2 | |
| ME Controller | 0:0, 1:6, else 5 | |
| ME Crafting CPU | all 18 | TileAssemblerMB tile |
| ME Crafting Monitor | 0:0, 1:6, 2:70, else 5 | |
| ME Crafting Terminal | 2:23, else same as Terminal | |
| ME Drive | 0:0, 1:6, 2:7, 3:24, else 5 | |
| ME Export Bus / Import Bus / Level Emitter / Storage Bus | `cableColorTexturesLit[0]` (all) | |
| ME Interface | all 14 | |
| ME IO Port | 0:0, 1:53, else 52 | |
| ME Pattern Encoder | 0:0, 1:16, else 5 | |
| ME Preformatter | 0:0, 1:22, else 5 | |
| ME Programable Interface | all 38 | NOT registered |
| ME Storage Monitor | 0:0, 1:6, 2:126, else 5 | |
| ME Access Terminal | 0:0, 1:6, 2:15, else 5 | |
| ME Wireless Access Point | all 21 | |
| Phantom | not set (default 0) | tile may draw |
| Grinder | see 1.4 | |
| Quartz Crystal | all 32 | |

Right-click, sneak, and GUI ids from the list above are in the Java as written; the GUI id meanings are NOT in the files read: UNSURE.

### 1.3 Multi block tile-less specifics
- Crafting CPU and Heat Vent and Wall: created with `TileAssemblerMB` (`BlockCraftingAccelerator#createNewTileEntity`, `BlockHeatVent`, `BlockAssemblerFieldWall`). Facts about the multiblock (`isComplete`) are in tiles: UNSURE.
- Phantom (`tech1/block/BlockPhantom`): has a tile; no drops (`getDrops` empty); neighbor change calls `checkValid`; right-click calls `activateEntity(player)` on the tile; pick-block is null.

### 1.4 Grinder and quartz (`appeng/tech1/block`)

- **Quartz Crystal block** (`BlockQuartz`): `hasTileEntity` is not overridden, so no tile is created even though `createNewTileEntity` returns `TileAssembler` (quirk). Texture 32 all sides. Drops (`BlockQuartz#getDrops`):
  - Quartz Crystal: count = 1 + rand % (1 + fortune).
  - Quartz Dust: count = rand % (3 + fortune); dropped only when > 0.
- **Quartz Grind Stone** (`BlockGrinder`, blockWorld meta 1): tile `TileGrinder`.
  - Textures: side 0 = 65, side 1 = 49, sides 2..5: `(side-2)%4==1 ? 64 : 48` (so side 3 = 64, sides 2, 4, 5 = 48).
  - Right-click with the Wooden Crank (matCrank): if the block above is empty, consume 1 crank, place Phantom block (`AppEng.blkPhantom`) at y+1 and set its `item = matCrank` (`BlockGrinder#onBlockActivated`). Otherwise, with a tile and no sneak, open GUI 11.
- **Phantom** (`BlockPhantom`): see 1.3.

## 2. Items and materials

### 2.1 Multi-item (`AppEngMultiItem`, sprite sheet `item.png`, `GfxPath("item.png")`)

Metadata = registration order in `AppEngMultiItem#<init>` / sub-item constructors (`AppEngSubItem#<init>` uses `SubItems.size()`). Stack size 1 (`d(1)`), damage 0 (`e(0)`), has subtypes (`a(true)`). Sprite index is set by each class's `c(int)` where given; the multi-item sprites come from the class's own `c` calls, which were NOT found in these files (the sub-item constructors don't set one): UNSURE.

| meta | Class | English name | Creative tab |
|---|---|---|---|
| 0 | ItemCell1k | ME 1k Storage | yes (ordered first) |
| 1 | ItemCell16k | ME 16k Storage | yes |
| 2 | ItemCell64k | ME 64k Storage | yes |
| 3 | ItemAssemblerPattern | ME Blank Pattern | NO (filtered: `AppEngMultiItem#getSubItems`) |
| 4 | ItemEncodedAssemblerPattern | ME Encoded Assembler Pattern | yes |
| 5 | ItemWirelessTerminal | ME Wireless Access Terminal | yes |
| 6 | ItemEncodedLocation | ME Encoded Location Pattern | NO (filtered) |
| 7 | ItemCell4k | ME 4k Storage | yes (ordered second) |

Creative order (`AppEngMultiItem#getSubItems`): the `Ordered` list = "ME 1k Storage", "ME 4k Storage", "ME 16k Storage", "ME 64k Storage", then the rest. Note that the items with NO creative entry are 3 and 6.

**Storage cells** (`ItemCell1k` and subclasses; `CellInventory` is the logic, NOT read):
- Bytes (`bytes` field): 1k = 1024, 4k = 4096, 16k = 16384, 64k = 65536.
- Bytes per type (`BytePerType`): 1k = 8, 4k = 32, 16k = 128, 64k = 512.
- Right-click (`ItemCell1k#onItemRightClick`): sneak + cell is empty (`storedItemTypes()==0`), and the player's inventory can take the internal part: the cell is replaced by Storage Cell Housing (matStorageCellHouseing) and the internal part is added to the inventory. Internal parts: 1k = Storage Cell; 4k = Storage Segment; 16k = Storage Block; 64k = Storage Cluster.
- Tooltip (`ItemCell1k#addInformation`): name suffix " - <cell name>" on the first line if named; "<used> of <total> Bytes Used"; "<types> of <max> Types"; "Preformatted" if preformatted.

**Encoded patterns:**
- ItemAssemblerPattern (3), class `AssemblerPatternInventory`: tooltip "Crafts: <output name>" when encoded. Blank: not encoded. `Type()` returns name.
- ItemEncodedAssemblerPattern (4): tooltip "Crafts: <count> <output>" then "With <n> <name>" / "and <n> <name>" lines from `condensedRequirements()`. Right-click while sneaking returns a Blank Pattern (matBlankPattern); otherwise returns itself.
- ItemEncodedLocation (6): tooltip "Links to: x, y, z" if NBT not empty (the method name `d()` is UNSURE; it appears to test for no tags). NBT keys x, y, z (`Platform.openNbtData`).

**Wireless terminal** (`ItemWirelessTerminal`, meta 5): NBT keys `encKey` (string), `d` (dimension), `x`, `y`, `z`.
- Link check (`getGrid`): key non-empty; same dimension as the player; the tile at x,y,z is a `TileController` with the same `EncryptionKey`; `inWirelessRange(player)`. Fail messages are logged with FMLLog only, except "no signal".
- Right-click: client returns the item; server: if grid found, open GUI 7 at the controller's coords and `addViewingPlayer`. If none: message "Wireless Access Terminal - No Signal".
- Tooltip: "Linked" if the NBT has a non-empty `encKey`, else "Unlinked".
- Range config: WirelessRange 16.0, max extenders 16, extender bonus 1 (section 5).

### 2.2 Materials (`AppEngMaterials`, item registered "AppEngMaterials", texture `material.png`)

Damage = index in `Names` (`AppEngMaterials#<init>`). Max stack 64 (`d(64)`), no durability (`e(0)`), has subtypes (`a(true)`). Creative order: names "Storage Cell", "Storage Segment", "Storage Block", "Storage Cluster" first (matched by name, so "Storage Cell" = meta 1 and "Storage Segment" = meta 17 both appear), then the rest; Wooden Gear is hidden in BuildRust mode (`AppEngMaterials#a(int, tj, List)`).

| meta | English name | Field (Materials.*) |
|---|---|---|
| 0 | Conversion Matrix | matConversionMatrix |
| 1 | Storage Cell | matStorageCell |
| 2 | Storage Block | matStorageBlock |
| 3 | Storage Cluster | matStorageCluster |
| 4 | Wireless Receiver | matWireless |
| 5 | Wireless Booster | matWirelessBooster |
| 6 | Quartz Crystal | matQuartz |
| 7 | Quartz Dust | matQuartzDust |
| 8 | Iron Dust | matIronDust |
| 9 | Gold Dust | matGoldDust |
| 10 | Wooden Gear | matWoodenGear |
| 11 | Wooden Crank | matCrank (name spelled "Crank" in Java: keep) |
| 12 | Flour | matFlour |
| 13 | Silicon | matSilicon |
| 14 | Quartz Fiber | matQuartzFiber |
| 15 | Storage Cell Housing | matStorageCellHouseing |
| 16 | ME Blank Pattern | matBlankPattern (a different item from multi meta 3, same display name) |
| 17 | Storage Segment | matStorageSegment |
| 18 | ME Basic Processor | matProcessorBasic |
| 19 | ME Advanced Processor | matProcessorAdvanced |
| 20 | Basic Processor Assembly | matProcessorBasicUncooked |
| 21 | Advanced Processor Assembly | matProcessorAdvancedUncooked |

Sprites: `material.png` at the index in the `Names` list above is NOT given in code (the sprite is implicit by damage): UNSURE for the grid index; assume the damage value unless proven.

Materials with NBT/behavior: none in these files except the Wooden Gear removal in BuildRust mode.

### 2.3 Tools (`appeng/tools`)

All sprites: `item.png` (`GfxPath("item.png")`), via class `c(int)` where given. Sprite index is the number in the call. Damage (`e(n)`) and stack (`d(n)`) only where given. Tool material for axe/hoe/pick/shovel/sword is `uq.c` (UNSURE: name and values not in these files).

| Class | English name | Sprite | Durability | Notes |
|---|---|---|---|---|
| toolQuartzWrench | Quartz Wrench | 246 | not set (default) | IToolWrench: `canWrench` true; `k()`=1 (`getItemEnchantability`? UNSURE); sneak-pass-through true. Recipe below. |
| toolQuartzKnife | Quartz Cutting Knife | 253 | 200 | Not repairable (`isRepairable` false); `getContainerItemStack` adds 1 damage (crafting remainder that damages the knife and keeps it); `s()`=true (has container item). |
| toolQuartzAxe | Quartz Axe | 250 | not set (uses material) | `un(id, uq.c)` |
| toolQuartzHoe | Quartz Hoe | 251 | not set (uses material) | `uo(id, uq.c)` |
| toolQuartzPick | Quartz Pick Axe | 249 | not set (uses material) | `uy(id, uq.c)` |
| toolQuartzShovel | Quartz Shovel | 248 | not set (uses material) | `vj(id, uq.c)` |
| toolQuartzSword | Quartz Sword | 247 | not set (uses material) | `vu(id, uq.c)` |
| toolEntropyAccelerator | Entropy Accelerator | 254 (`texEntropyAccelerator`) | 27 (ElectricTool `e(27)`), max power 12000, op cost 800 | Electric tool (`ElectricTool`); stack 1. Registered as "EntropyAccelerator" only if `enableEntropyAcc` (`AppEng#load`). |
| toolVibrationCatalyst | Vibration Catalyst | 255 (`textoolVibrationCatalyst`) | 27 (ElectricTool), max power 12000, op cost 800 | Stack 1. Registered as "VibrationCatalyst". |

Tool behaviour (code as written):
- **Quartz Wrench**: `canWrench` true for any block. Used by every block's `IToolWrench` checks (rotate / cycle orientation, see 1.2).
- **Entropy Accelerator** (`toolEntropyAccelerator#a(ItemStack, EntityPlayer, World, x, y, z, side, ...)`): on right-click on a block with a conversion (table below), if `use()` succeeds, plays "fire.ignite", replaces the block, and spawns drops. Attack-entity returns false (no effect). Conversions keyed `blockId:meta`, `*` = any meta:
  - `amq.w:0` -> `ur(amq.z)` (vanilla ids UNSURE)
  - `amq.bp:0` -> `amq.bp` meta 2
  - `amq.G:*` and `amq.F:*` -> `amq.as`
  - `amq.D:*` -> no block, drops snowball (`up.aD`)
  - `amq.E:*` -> `amq.aW`
- **Vibration Catalyst** (`toolVibrationCatalyst`): right-click on a block: if it is in the heat table, replace with the table result; else, if the block's drops include a furnace-smeltable item, replace the block with the smelted drops. Table: `amq.aW:0` -> `amq.E`; `amq.D:*` and `amq.E:*` -> Fizzle (no change, fizzles). Attack on entity: `target.c(8)` (fire/knockback UNSURE).

### 2.4 Shared item class facts
- `AppEngItem` (base class): creative tab set; texture `item.png`; `b(name)` sets unlocalized `appeng.<name lowercased no spaces>` and language name (`AppEngItem#b`).
- `AppEngMaterials` `d(stack)` gives the name from `Names`, else "Unnamed Material".

## 3. Recipes

Notation: shaped rows as written; key lists obfuscated ids. Ore dictionary names are quoted. Output count 1 unless shown. `ShapedOreRecipe` = accepts ore dictionary names; `GameRegistry.addRecipe` = plain shaped; `addShapelessRecipe` = shapeless.

### 3.1 Key: obfuscated ids used in the recipes (UNSURE vanilla names)
- `up.o` = used as Iron ingot (its smelt output from Iron Dust is `up.o`, `AppEng#postInit`). Inferred: UNSURE.
- `up.p` = used as Gold ingot (`up.p` -> Gold Dust in grinder). Inferred: UNSURE.
- `up.aC` = Redstone (used in most cell/machine recipes). UNSURE.
- `up.D` = Stick (tools use it as the handle). UNSURE.
- `amq.P` = used as a frame/glass-like block in most machine recipes. Vanilla name UNSURE.
- `up.aT` = Paper (ME Blank Pattern). UNSURE.
- `up.aW` = Dye (cable colors: meta 1,2,3,4,5 etc. in `DataValues`). UNSURE.
- `amq.w`, `amq.z`, `amq.H`, `amq.T`, `amq.aB`, `amq.ax`, `amq.bn`, etc.: UNSURE; NOT named.
- `GoldChip` / `DiamondChip`: see 3.4 (Basic/Advanced Processor by default).

### 3.2 Materials
- **Storage Cell** (matStorageCell, ShapedOre): rows `RQR` / `QXQ` / `RQR`; R = `up.aC`, Q = "ingotQuartz", X = GoldChip. (`AppEng#postInit`)
- **Storage Segment**: rows `RCR` / `XGX` / `RXR`; R = `up.aC`, C = GoldChip, G = `amq.P`, X = Storage Cell. Shaped (not ore).
- **Storage Block**: rows `RCR` / `XGX` / `RXR`; R = `up.aT`, C = DiamondChip, G = `amq.P`, X = Storage Segment.
- **Storage Cluster**: rows `RCR` / `XGX` / `RXR`; R = `up.aT`, C = DiamondChip, G = `amq.P`, X = Storage Block.
- **Conversion Matrix**: ShapedOre rows `IQI` / `RXR` / `IQI`; G = `amq.P`(unused), R = `up.aC`, I = `up.o`, X = GoldChip, Q = "ingotQuartz".
- **Wireless Receiver**: `" E "`, `"IFI"`, `" I "`; I = `up.o`, F = Quartz Fiber, E = `up.bn`. Shaped.
- **Wireless Booster**: ShapedOre rows `QR ` / `II ` / `   `; Q = "ingotQuartz", R = `up.aC`, I = `up.o`.
- **Quartz Fiber**: ShapedOre rows `GGG` / `QQQ` / `GGG`; G = `amq.P`, Q = "dustQuartz". Output count 4 (`matQuartzFiberRecipe.a = 4`).
- **Basic Processor Assembly** (matProcessorBasicUncooked): ShapedOre rows ` K ` / `RXR` / ` S `; K = `ur(itemQuartzKnife, 1, -1)` (knife any damage), S = Silicon, R = `up.aC`, X = `up.p` (gold ingot). Advanced: X = `up.n` (diamond, UNSURE), otherwise identical.
- **Blank Pattern** (matBlankPattern): ShapedOre rows `GRG` / `RXR` / `III`; G = `amq.P`, R = `up.aT`, I = `up.o`, X = "ingotQuartz".
- **Crank** (matCrank): `SSS` / `  S` / `  S`; S = stick (`up.D`). Shaped.
- **Wooden Gear** (matWoodenGear), BuildRust present: via BC assembly (`AssemblyRecipe`), not a grid recipe. If BC is absent: `" S "`/`"S S"`/`" S "` with S = `up.D`. Shaped, only if grinder enabled.
- **Processor Basic/Advanced** (BC present): assembly recipes: Basic: silicon, BC chipset `up.aC`, `up.p` (60000 cost); Advanced: silicon, `up.aC`, `up.n` (100000 cost). Shapeless conversions from BC chipsets only when `enableBCtoMEChipRecipe` (config default false).

### 3.3 Cells and parts (all shaped unless noted)
- **ME 1k Storage**: `GRG` / `RXR` / `III`; G = `amq.P`, R = `up.aC`, I = `up.o`, X = Storage Cell. Shapeless: Storage Cell Housing + Storage Cell.
- **ME 4k Storage**: same, X = Storage Segment. Shapeless: Housing + Segment.
- **ME 16k Storage**: same, X = Storage Block. Shapeless: Housing + Block.
- **ME 64k Storage**: same, X = Storage Cluster. Shapeless: Housing + Cluster.
- **Quartz Wrench** (ShapedOre): `Q Q` / ` Q ` / `Q Q`; Q = "ingotQuartz".
- **Quartz Cutting Knife** (ShapedOre): `  S` / `IS ` / `QQ `; S = stick, I = `up.o`, Q = "ingotQuartz".
- **Quartz Shovel**: ` Q ` / ` S ` / ` S `; S = stick, Q = ingotQuartz.
- **Quartz Hoe**: `QQ ` / ` S ` / ` S `.
- **Quartz Pick Axe**: `QQQ` / ` S ` / ` S `.
- **Quartz Axe**: `QQ ` / `QS ` / ` S `.
- **Quartz Sword**: ` Q ` / ` Q ` / ` S `.
- **Entropy Accelerator** (ShapedOre): `TQ ` / `QX ` / `  I`; T = `amq.aW`, Q = ingotQuartz, I = `up.o`, X = Conversion Matrix.
- **Vibration Catalyst** (ShapedOre): `TQ ` / `QX ` / `  I`; T = `up.ay`, Q = ingotQuartz, I = `up.o`, X = Conversion Matrix.

### 3.4 Machines and cables (shaped unless noted)
- **Quartz Crystal block**: not a recipe. Grinder recipe only (3.5).
- **ME Grinder** (`blkGrinder`, only if `enableGrinder`): ShapedOre `SGS` / `QSQ` / `CQC`; S = `amq.w`, G = Wooden Gear, C = `amq.z`, Q = "dustQuartz".
- **ME Cable (colorless)** (`blkColorlessCable`): shapeless: Cable (meta 0) -> colorless; each colored cable -> colorless (shapeless); Quartz Fiber + 2 `up.aC` -> colorless (shapeless). (`AppEng#postInit`)
- **ME Cable colored** (8 each): `CCC` / `CDC` / `CCC`; C = colorless cable, D = dye (`up.aW`, meta from `DataValues` = {0, 15, 3, 1, 11, 2} for the 6 colored slots). Output count 8.
- **ME Controller** (ShapedOre): `IQI` / `QXQ` / `IQI`; Q = ingotQuartz, X = DiamondChip, I = `up.o`.
- **ME Drive**: `IRI` / `GCG` / `IRI`; C = `amq.ax`, R = GoldChip, G = `amq.P`, I = `up.o`.
- **ME Interface**: `IGI` / `CXG` / `IGI`; C = colorless cable, I = `up.o`, G = `amq.P`, X = Conversion Matrix.
- **ME Wireless Access Point**: `IGI` / `AWG` / `IGI`; A = colorless cable, I = `up.o`, G = `amq.P`, W = Wireless Receiver.
- **ME Access Terminal**: `IIG` / `AXG` / `IIG`; A = colorless cable, I = `up.o`, G = `amq.P`, X = Conversion Matrix.
- **ME Crafting Terminal**: `IIG` / `CSX` / `IIG`; I = `up.o`, G = `amq.P`, S = Storage Cell, C = `amq.aB`, X = Access Terminal.
- **Wireless Access Terminal** (item): ` W ` / ` X ` / `   `; W = Wireless Receiver, X = Access Terminal block.
- **ME Pattern Provider** (Assembler): `ITI` / `XDX` / `ISI`; D = DiamondChip, I = `up.o`, T = `amq.aB`, S = Storage Cell, X = Conversion Matrix.
- **ME Pattern Encoder**: `IXI` / `ITI` / `III`; I = `up.o`, T = `amq.aB`, X = Conversion Matrix.
- **ME Preformatter**: `GXG` / `ITI` / `III`; G = `amq.P`, I = `up.o`, T = `amq.aB`, X = Conversion Matrix.
- **ME Export Bus**: ` C ` / `IXI` / ` P `; I = `up.o`, P = `amq.ac`, C = colorless cable, X = Interface.
- **ME Import Bus**: ` C ` / `IXI` / ` P `; I = `up.o`, P = `amq.Y`, C = colorless cable, X = Interface.
- **ME Level Emitter**: ` I ` / `CXR` / ` I `; I = `up.o`, C = colorless cable, R = `amq.aT`, X = GoldChip.
- **ME Storage Monitor**: `IIG` / `AXG` / `IIG`; A = colorless cable, I = `up.o`, G = `amq.P`, X = Level Emitter.
- **ME Chest** (GameRegistry.addRecipe): `GMG` / `ICI` / `III`; G = `amq.P`, M = Conversion Matrix, I = `up.o`, C = `amq.ax`.
- **ME Assembler Containment Wall** (ShapedOre): `IGI` / `GQG` / `IGI`; I = `up.o`, G = `up.p` (gold ingot), Q = ingotQuartz.
- **ME Heat Vent** (ShapedOre): `IGI` / `GCG` / `IGI`; I = `up.o`, G = `amq.bs`, C = colorless cable.
- **ME Crafting CPU** (ShapedOre): `IQI` / `GXG` / `IQI`; I = `up.o`, G = `up.aT`, Q = ingotQuartz, X = DiamondChip.
- **ME Dark Cable** (ShapedOre): ` R ` / `CLC` / ` R `; C = colorless cable, L = `amq.aM`, R = `up.aC`.
- **ME IO Port** (ShapedOre): `GGG` / `DCD` / `IXI`; C = colorless cable, D = ME Drive, G = `amq.P`, I = `up.o`, X = GoldChip.
- **ME Storage Bus**: ` C ` / ` X ` / `III`; I = `up.o`, C = colorless cable, X = Interface.
- **ME Crafting Monitor**: `IIG` / `AXG` / `IIG`; A = colorless cable, I = `up.o`, G = `amq.P`, X = GoldChip.

Chip items used above: `GoldChip = ur(up.n? no: see code)` — NOT derived. In the code, `GoldChip` = `Materials.matProcessorBasic` by default (`AppEng#postInit`, `ur GoldChip = Materials.matProcessorBasic`), and `DiamondChip = matProcessorAdvanced`. If `useBuildcraftChips` (default false), they are BC chipset meta 2 and 3.

### 3.5 Grinder recipes (`AppEngRecipeManager`, cost = int param)
The 3rd argument is written as `cost`; in the grinder code it is stored as `energy` (`AppEngRecipe`). The unit is UNSURE (the energy-per-operation of the grinder is in tile code, NOT read). "turns" as a unit is NOT in these files: UNSURE.

| Input | Output | Count | Cost |
|---|---|---|---|
| `up.p` (gold ingot) | Gold Dust | 4 | 4 (default) |
| `up.o` (iron ingot) | Iron Dust | 4 | 4 (default) |
| `amq.J` | Gold Dust x2 | 8 | 8 |
| `amq.K` | Iron Dust x2 | 8 | 8 |
| Quartz Crystal | Quartz Dust x4 | 8 | 8 |
| `amq.w` | `amq.z` | 1 | 1 |
| `amq.z` | `amq.H` | 8 | 8 |
| `amq.T` | `amq.H` | 4 | 4 |
| `amq.P` | `amq.H` | 4 | 4 |
| `up.bo` | `up.bw` x4 | 8 | 8 |
| `amq.bg` | `up.aT` x4 | 8 | 8 |
| `amq.I` | `up.ap` | 2 | 2 |
| `up.aX` | `up.aW` (dye meta 15) x6 | 4 | 4 |
| `up.T` x2 | Flour | 3 | 3 |
| Quartz Block (blockWorld 0) | Quartz Dust x10 | 8 | 8 |

Input is matched by `Platform.isSameItem` (`AppEngRecipeManager#getRecipeForInput`). Recipes are also added from ore dictionary (3.6).

Note: the grinder input `amq.P` (vanilla name UNSURE) gives `amq.H` x4 (listed above).

### 3.6 Ore dictionary
Registered (`AppEng#load`): oreQuartz (blkQuartz), ingotQuartz (matQuartz), dustQuartz (matQuartzDust), dustGold (matGoldDust), dustIron (matIronDust), dustWheat (matFlour).

Grinder entries from ore dictionary (`AppEngRecipeManager#addOreDiciontaryEntires`):
- `addOreDiciontaryEntry(name)` for Copper, Tin, Silver, Lead, Bronze, Brass: if `dust<name>` exists: each `ore<name>` -> dust x2 (cost 8); each `ingot<name>` -> dust x1 (cost 4). If no dust entry: nothing.
- `addOreDiciontaryEntry(stack, name)` for: Ender Pearl (`up.bn`, dust name "dustEnderPearl"), Obsidian (`amq.as`, "dustObsidian"), Coal (`up.m`, "dustCoal"), Charcoal (`up.m` meta 1, "dustCharcoal"): dust found -> recipe input = the stack, output = first dust, cost 4. (Note: the dust names are only used if another mod registered them; none are registered in these files.)

### 3.7 Smelting (`GameRegistry`/`wj.a().addSmelting`, `AppEng#postInit`)
- Iron Dust -> `up.o` (Iron ingot), XP 0.7.
- Gold Dust -> `up.p` (Gold ingot), XP 1.0.
- Flour -> `up.U` (bread item? UNSURE), XP 0.1.
- Quartz Dust -> Silicon, XP 0.2.
- Basic Processor Assembly -> Basic Processor, XP 0.2.
- Advanced Processor Assembly -> Advanced Processor, XP 0.2.

### 3.8 IC2 / TE / ballistic integrations (recipes added only if the mod is present)
- IC2 macerator: `up.T` x2 -> Flour; Quartz Crystal -> Quartz Dust; Quartz Block -> Quartz Dust x10. Compressor: Quartz Dust x4 -> Quartz Crystal.
- Thermal Rustpansion pulverizer (cost 240): Quartz Crystal -> Quartz Dust x4; Quartz Block -> Quartz Dust x10.
- BC assembly (`AssemblyRecipe`, cost 60000 basic, 100000 advanced).

## 4. World generation (`AppEng#generate`)

Only ONE ore: Quartz (blkQuartz, meta 0), when `enableWorldGenQuartz` (default true) and `Blocks.blkQuartz != null`.
- `sealevel = w.u.i() + 1 + oreDepthModifier` (default modifier 0). `w.u.i()` is not identified: UNSURE; if it returns world height 256, `sealevel = 257` (UNSURE).
- `oreDepthMultiplier = 15 * sealevel / 64` (INT division, then to double).
- `scale = round(gaussian * sqrt(m) + m)`; loop `x < scale / 2` (int).
- Vein per iteration: x = chunkX*16 + rnd(22); z = chunkZ*16 + rnd(22); y = rnd(40*sealevel/64) + rnd(22*sealevel/64) + 12*sealevel/64.
- Vein: `WorldGenMinable(block, meta=0, size = 4 + oreDensityModifier)` (`aby`, `AppEng#generate`). Density default modifier 0 (min 0).
- Biome, distance, and dimension limits: NONE in these files (generated in every call of `generate`): UNSURE if `IWorldGenerator` is gated elsewhere.

Drop of the quartz ore block: see 1.4 (Quartz Crystal 1 + rand%(1+fortune); Dust rand%(3+fortune) if >0).

## 5. Configuration (`AppEngConfiguration`, defaults as written)

Logging (`logging`): enableLogging = false; logGrinderOres = false; logPowerUsage = false; logCrafting = false.

Graphics (`graphics`): gfxDrivesHighDef = true; gfxCableAnimation = true.

BuildRust (`appeng.bcIntegration`): useBuildcraftChips = false; enableBCtoMEChipRecipe = false.

Features (`features`): enableSpaceClickMoving = true; enableGrinder = true; enableVibrationCata = true; enableEntropyAcc = true.

Options (`appeng.options`): enableWorldGenQuartz = true; enableVersionChecker = true; ore.densityModifier = 0 (clamped >=0 in code); ore.depthModifier = 0 (documented as deprecated).

Item IDs (`item` category; values are item ids):
- appeng.itemMulti = 4105
- appeng.materialID = 4106
- appeng.toolEntropyAccelerator = 4107
- appeng.toolVibrationCatalyst = 4108
- appeng.toolQuartzAxe = 4109
- appeng.toolQuartzHoe = 4110
- appeng.toolQuartzShovel = 4111
- appeng.toolQuartzPick = 4112
- appeng.toolQuartzSword = 4113
- appeng.toolQuartzWrench = 4114
- appeng.toolQuartzKnife = 4115

Block IDs (`block` category):
- appeng.blockMulti = 900 (MultiBlock1)
- appeng.blockMulti2 = 901 (MultiBlock2)
- appeng.blockWorld = 902 (WorldBlock)

Me options (`me.options`):
- largeDrives = false (deprecated)
- requirePower = true (set false if `powerUsageMultiplier < 0.01`)
- powerUsageMultiplier = 1.0
- terminalUseLargeFont = false
- terminalAutoSearch = true
- base.wireless.range = 16.0
- max.wireless.extenders = 16
- max.wireless.extenderBonus = 1
- terminalSortBy = Name (Name, Size, Priority)
- terminalSortDirection = ASC (ASC, DESC)
- terminalViewItems = ALL (ALL, STORED, CRAFTABLE)

Other constants: `texEntropyAccelerator` = 254 and `textoolVibrationCatalyst` = 255 (sprite indices, `AppEngConfiguration`). `disallowCells` = true (constant; effect NOT in these files: UNSURE). GFX path prefix "/appeng/gfx/".

## 6. Gaps and UNSURE list
- Tile classes (`appeng/me/tile`, `appeng/tech1/tile`, `AppEngTile`) NOT read. Needed for: facing, on/off/powered sprites, light, bounding boxes, cable colors, drive/monitor/terminal behavior, grid rules.
- `IColoredMETile` (color names, cable sprite arrays), `AppEngCellRegistry`, `CellInventory`, `AssemblerPatternInventory`: NOT read.
- GUI ids (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 14, 18, 19, 20, 21): meanings UNSURE.
- Vanilla ids: all `up.*`, `amq.*`, `agi.*`, `uq.*` are obfuscated; names are inferred only where the code gives a use (see 3.1).
- Obfuscated method names (for example `c(float)` hardness vs `c(int)` sprite on items): inference only.
- Grinder cost unit: UNSURE. Entropy/vibration conversion ids: UNSURE.
- `h(16)` on blockWorld: UNSURE.
- `w.u.i()` in world gen (world height) and whether `IWorldGenerator` is gated by biome/dimension: UNSURE.
- `disallowCells = true` effect: UNSURE.
- `uq.c` tool material values: UNSURE.
- `GoldChip`/`DiamondChip`: the shapes use the same variable; default is Basic/Advanced Processor items (code proven, §3.4).

## 7. Vanilla names (the UNSURE ids above, from the order of the 1.4.7 fields; each fits its recipe)
- Blocks `amq`: w stone, z cobblestone, D flowing water, E water, F flowing lava, G lava, H sand, I gravel, J gold ore, K iron ore, P glass, T sandstone, Y sticky piston, ac piston, as obsidian, aB crafting table, ax chest, aM lever, aT redstone torch, aW ice, bg glowstone, bp stone bricks (2 = cracked), bs iron bars.
- Items `up`: m coal, n diamond, o iron ingot, p gold ingot, D stick, T wheat, U bread, ap flint, aC redstone, aD snowball, aT glowstone dust, aW dye, aX bone, ay lava bucket, bn ender pearl, bo blaze rod, bw blaze powder.
- So: storage blocks, clusters, blank patterns and the crafting CPU take glowstone dust; processors take a gold ingot or a diamond.
