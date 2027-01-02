# ComputerCraft 1.5 (rev 887, Minecraft 1.4.7, Forge): blocks, items, recipes, config

Source: dan200/ComputerCraft.java, dan200/computer/shared/{BlockComputer, BlockComputerBase, BlockPeripheral, ItemComputer, ItemComputerBase, ItemPeripheral, ItemDisk, ItemDiskExpanded, ItemPrintout, DiskRecipe, PrintoutRecipe, ComputerCraftProxyCommon}.java.
Obfuscated Minecraft names are kept as found. "UNSURE" = the code does not prove the meaning.
Port ids: computercraft:computer, computercraft:advanced_computer is damage 16384 of computercraft:computer (see Items), computercraft:disk_drive, computercraft:wireless_modem, computercraft:monitor, computercraft:advanced_monitor, computercraft:printer, computercraft:floppy_disk, computercraft:printed_page, computercraft:printed_pages, computercraft:printed_book.

## Config (ComputerCraft#setupConfig, read in pre-init, saved back)

Mod: modid "ComputerCraft", name "ComputerCraft", version "1.5". Network channel "CC". Creative tab name "ComputerCraft".
Block ids and item ids (Configuration.getBlock / getItem):
- computerBlockID = 207 ("The Block ID for Computers")
- peripheralBlockID = 208 ("The Block ID for all Peripherals")
- diskItemID = 4000 ("The Item ID for Floppy Disks")
- diskExpandedItemID = 4001 ("The Item ID for Coloured Floppy Disks")
- printoutItemID = 4002 ("The Item ID for Printouts")
General (category "general"):
- enableAPI_http = false ("Enable the \"http\" API on Computers")
- enableCommandBlock = false ("Enable Command Block support")
- terminal_width = 51, capped to max 256 (Math.min). "The width of Computer screens, in characters"
- terminal_height = 19, capped to max 256. "The height of Computer screens, in characters"
- modem_range = 64, capped to max 100000. Low altitude, clear weather, metres.
- modem_highAltitudeRange = 384, capped to max 100000. Maximum altitude, clear weather.
- modem_rangeDuringStorm = 16, capped to max 100000. Low altitude, stormy weather.
- modem_highAltitudeRangeDuringStorm = 64, capped to max 100000. Maximum altitude, stormy weather.
- computerSpaceLimit = 2097152 bytes (0 = unlimited). "for computers and turtles"
- floppySpaceLimit = 524288 bytes (0 = unlimited). "for floppy disks"
Config has no minimum clamp, only the max caps above. Version string "1.5". Load log line "Loading ComputerCraft v1.5 (rev 887)" (ComputerCraftProxyCommon#load).

## Shared block facts (BlockComputerBase, BlockComputer, BlockPeripheral)

- Both block classes use texture file /dan200/computer/client/terrain.png. Terrain index = row*16 + column.
- Both block ctors (BlockComputer#ctor, BlockPeripheral#ctor) take Material agi.e (UNSURE which material).
- Both call c(1.0F) once: hardness 1.0. No resistance, light or step sound set in the ctor (UNSURE: names of the other calls r(), b(String)).
- Light: no light value set in either ctor, so 0.
- Opacity: both override b() and c() to return false (not opaque, not a normal cube; names UNSURE).
- Creative tab: ComputerCraft.getCreativeTab() on both blocks and all items.
- Both blocks are block-with-tile-entity (createNewTileEntity). Tile entity ids (GameRegistry.registerTileEntity): "computer", "diskdrive", "wirelessmodem", "monitor", "ccprinter".
- Block drops: see per block. Breaking calls the tile entity destroy() (BlockComputerBase#onBlockDestroyed, BlockPeripheral#onBlockDestroyed).
- Neighbour change: BlockComputerBase#onNeighborBlockChange calls refreshInput. Computers feed redstone in and out (below).
- Redstone input for a computer (BlockComputerBase#refreshInput): for each of the 6 world sides, the neighbour's power counts as input if any of: neighbour powered (world.l/k, UNSURE names), indirect power, a redstone wire (amq.ay, UNSURE) with meta > 0, or RedPower. The 6 inputs go to local sides via getLocalSide. If RedPower is installed, 16-channel bundled input is also set per side (RedPowerInterop).
- Redstone output for a computer (BlockComputerBase#b and #c, the weak and strong power callbacks): output = computer.getPowerOutput(local side), where the local side is getLocalSide(world side, facing).
- getLocalSide (BlockComputerBase#getLocalSide). Local sides: 0 top, 1 bottom, 2 back, 3 front, 4 left, 5 right. The world side is "front" when it equals the facing. Table by facing (metadata & 7):
  - facing 2: back 3, left 4, right 5.
  - facing 3: back 2, left 5, right 4.
  - facing 4: back 5, left 3, right 2.
  - facing 5: back 4, left 2, right 3.
  - world sides 0 and 1 stay 0 and 1 in the same way as the top and bottom (local sides 0 and 1 unchanged, see the code).
- World side numbering used by Minecraft 1.4.7: 0 bottom (-Y), 1 top (+Y), 2 north (-Z), 3 south (+Z), 4 west (-X), 5 east (+X). Opposite side table: 0<->1, 2<->3, 4<->5.
- Computer and peripheral placement/facing: see each block.

## Block: computercraft:computer (BlockComputer, BlockComputerBase)

- Block name "cccomputer". Item name "cccomputer".
- Subtype in metadata bit 8 (value 8): standard = 0, advanced = 1 (BlockComputer#getSubtype). Facing in metadata bits 0-2 (values 2..5, see below).
- Default facing when placed without a player (BlockComputer#onBlockAdded, setDefaultDirection): metadata = (meta & 8) + 3 (facing south).
- Facing on placing with a player (BlockComputer#onBlockPlacedBy): dir = floor(yaw*4/360 + 0.5) & 3 (yaw = entity rotation Y). dir 0 -> facing 2 (north). dir 1 -> facing 5 (east). dir 2 -> facing 3 (south). dir 3 -> facing 4 (west). Then refreshInput. Subtype bit kept.
- Computer label and ID are copied from the item on placement (ItemComputerBase#onItemUse, setupComputerAfterPlacement): if the item ID >= 0, the computer's ID is set to it.
- Item drop (BlockComputerBase#getBlockDropped, ItemComputer#createFromComputer): one item. id = computer ID; if the server has no label for that ID, id = -1. upgraded = (metadata & 8) != 0. Item damage is built by createFromID.
- Right-click (BlockComputer#onBlockActivated): if the player is sneaking, return false (not handled). Otherwise on the server: open the computer GUI (container id 101), turn the computer on, send its state to the player. Returns true. Client: returns true, does nothing.
- Hardness 1.0 (see shared).
- Redstone out and in: see shared. Computer power output is on the local side.
- Block textures (terrain.png). Standard first index 16, advanced first index 21 (firstIndex = subtype==1 ? 21 : 16).
  - Item / inventory form (BlockComputer#getBlockTextureFromSideAndMetadata, the a(side, meta) call): sides 0 and 1 (top/bottom) = first+2. side 3 = first+4 (front). Other sides = first+3.
  - World form (BlockComputer#d(world, x, y, z, side)): top/bottom = first+2. Front side (side == facing) when the tile entity is a computer: if on and cursor visible -> first+4; if on -> first+1; if off -> first+0. Front side without a computer entity -> first+3. Other horizontal sides = first+3.
  - Standard computer: off front 16, on front 17, cursor-blink front 20, sides 19, top/bottom 18.
  - Advanced computer: off front 21, on front 22, cursor-blink front 25, sides 24, top/bottom 23.
  - Constants BlockComputer#blinkTexture = 20 and blinkTexture2 = 25 exist; their use is not read.
- Bounding box: full cube (block default). isBlockSolidOnSide returns true on all sides (BlockComputer#isBlockSolidOnSide). Flammable only on top (BlockComputer#isFlammable: face == UP). Leaves cannot replace it (canBeReplacedByLeaves false).
- isUseableByPlayer (TileEntityComputer): the tile entity must still be at its place and the player's squared distance to it <= 64 (8 blocks).

Items for this block (see Items below): ItemComputer.

## Block: computercraft:disk_drive, wireless_modem, monitor, printer, advanced_monitor (BlockPeripheral, subtypes)

- Block name "ccdiskdrive". Items named by ItemPeripheral.
- Subtype from metadata (BlockPeripheral#getSubtypeFromMetadata):
  - metadata 2..5 -> subtype 0 = disk drive. Metadata value = facing.
  - metadata 0, 1, 6, 7, 8, 9 -> subtype 1 = wireless modem.
  - metadata 10 -> subtype 2 = monitor.
  - metadata 11 -> subtype 3 = printer.
  - metadata 12 and above -> subtype 4 = advanced monitor.
- Metadata written on placing from the item damage (ItemPeripheral#getMetadata while placing): damage 0 -> 2. damage 1 -> 0. damage 2 -> 10. damage 3 -> 11. damage 4 -> 12. Any other damage -> 2.
- Item damage = subtype: 0 disk drive, 1 wireless modem, 2 monitor, 3 printer, 4 advanced monitor.
- Item damage when dropped (BlockPeripheral#damageDropped = getSubtypeFromMetadata). Block drop is one block item with that damage.
- Creative order (BlockPeripheral#addCreativeItems): disk drive (0), printer (3), monitor (2), advanced monitor (4), wireless modem (1).
- Placement rule (BlockPeripheral#canPlaceBlockOnSide, allowPlaceInAir set by ItemPeripheral#onItemUse to damage != 1): only the wireless modem (damage 1) needs support. It needs the block on the opposite side of the clicked face to be solid on the side facing the modem. All other peripherals can be placed in air.
- Placing facing (BlockPeripheral#onBlockPlaced, arg side = clicked face):
  - Disk drive: if clicked face is top or bottom (side < 2), facing = getDirectionFromBlockLookup. Otherwise facing = clicked side. Metadata = facing.
  - Wireless modem: data = opposite(clicked side); if data >= 2 then data += 4. Metadata = data. So the modem front points back at the block it is attached to. Top/bottom give metadata 1 (clicked bottom) and 0 (clicked top).
  - Monitor (2, 4): if clicked top or bottom, side = getDirectionFromBlockLookup. Then monitor.setDir(side). Metadata unchanged (10 or 12).
  - Printer (3): if clicked top or bottom, side = 2. printer.setDir(side). Metadata unchanged (11).
  - getDirectionFromBlockLookup: looks at the 4 horizontal neighbours (solid = amq.q table, UNSURE). Returns 3 (south) by default. Returns 2 when the north neighbour is solid and the south is not... see code order: solid north and not solid south -> 3; solid south and not solid north -> 2; solid west and not solid east -> 5; solid east and not solid west -> 4; else 3.
- Placing facing by player (BlockPeripheral#onBlockPlacedBy, server only). getDirectionFromEntityRot: yaw index dir = floor(yaw*4/360+0.5) & 3: 0 -> 2, 1 -> 5, 2 -> 3, 3 -> 4.
  - Disk drive: metadata = that direction (overrides the placing facing).
  - Monitor (2, 4): monitor.contractNeighbours(), setDir(dir), contract(), expand().
  - Printer (3): printer.setDir(dir).
  - Modem: nothing.
- Neighbour change (BlockPeripheral#onNeighborBlockChange): a modem that no longer has its support is dropped as an item (dropBlockAsItem) and removed (set to air).
- Breaking (BlockPeripheral#onBlockDestroyed): the tile entity destroy() is called (disk drive ejects its disk; printer drops all 13 slots; monitor contracts neighbours; modem releases its network).
- Redstone: peripherals provide no redstone output and do not read redstone.
- Solid sides (BlockPeripheral#isBlockSolidOnSide): subtypes 0, 2, 3, 4 solid on every side. Subtype 1 (modem) solid only on the side equal to its facing. Printer = subtype 3 is solid on every side ("default" case returns false for other values).
- Right-click (BlockPeripheral#onBlockActivated, sneak = player.ah()):
  - Disk drive: not sneaking: server opens disk drive GUI (container 100), returns true. Sneaking and the held item is an IMedia or a music disc (vc), the drive slot is empty: server inserts the held stack into the drive (one item), decrements the held stack (entityplayer.bT), returns true. Otherwise returns false.
  - Printer: not sneaking: server opens printer GUI (container 102), returns true. Sneaking: returns false.
  - Monitor (2, 4): not sneaking: if the monitor's facing != clicked side, return false. Otherwise on the server, monitor.monitorTouched(side, hitX, hitY, hitZ), returns true. Sneaking: returns false.
  - Modem: no right-click handling (returns false).
- Bounding box (BlockPeripheral#setBlockBoundsBasedOnState):
  - Subtypes 0, 2, 3, 4: full cube.
  - Modem: a plate on the facing side, thickness 0.1875, inset 0.125 on the two other axes (0.125 to 0.875). Facing 0: y 0 to 0.1875. Facing 1: y 0.8125 to 1. Facing 2: z 0 to 0.1875. Facing 3: z 0.8125 to 1. Facing 4: x 0 to 0.1875. Facing 5: x 0.8125 to 1.

### Peripheral block textures (terrain.png)

Item / inventory form (BlockPeripheral#a(side, meta)):
- Disk drive (subtype 0): side 3 = 32. Top/bottom (0, 1) = 35. Other sides = 33.
- Modem (subtype 1): sides 2 or 5 = 49 (inactive) or 51 (active). Other sides = 48 (inactive) or 50 (active). Active flag is useActiveModemTextures.
- Monitor (subtype 2): top/bottom = 80. side 3 = 95. Other sides = 112.
- Advanced monitor (subtype 4): top/bottom = 176. side 3 = 191. Other sides = 208.
- Printer (subtype 3): top/bottom = 149. side 3 = 144. Other sides = 148.

World form (BlockPeripheral#d(world, x, y, z, side)):
- Disk drive: top/bottom = 35. Facing side: drive empty = 32; drive holds a non-media item = 36; drive holds media = 34. Other horizontal sides = 33.
- Modem: offset = 2 when the modem is active, else 0. Facing 0 or 1: 48 + offset for every side. Facing horizontal: side == opposite(facing) -> 48 + offset. Else side 2 or 5 -> 49 + offset. Else -> 48 + offset.
- Monitor and advanced monitor: offset = 0 (monitor) or 96 (advanced). Monitor data from the tile entity (no entity: xPos 0, yPos 0, width 1, height 1, dir 2).
  - Top/bottom: width 1 -> offset+80. xPos 0 -> offset+81. xPos = width-1 -> offset+83. Else -> offset+82.
  - Facing side: offset + 96 + faceTexture(xPos, yPos, width, height).
  - Back side (opposite facing): offset + 112 + faceTexture(width-1-xPos, yPos, width, height).
  - Other horizontal sides: height 1 -> offset+84. yPos 0 -> offset+85. yPos = height-1 -> offset+87. Else -> offset+86.
  - faceTexture (BlockPeripheral#getMonitorFaceTexture): 1x1 -> 0. Single row (height 1): x 0 -> 1, x last -> 3, middle -> 2. Single column (width 1): y 0 -> 6, y last -> 4, middle -> 5. Otherwise: top row (y 0): x 0 -> 7, x last -> 9, middle -> 8. Bottom row (y last): x 0 -> 13, x last -> 15, middle -> 14. Middle rows: x 0 -> 10, x last -> 12, middle -> 11.
  - So a standard monitor's face textures are 80..127 range (offset 0), advanced 176..223 (offset 96). Note the face indices above are added to 96 (front) and 112 (back), so the front block indices for a standard monitor are 96..111 and back 112..127 (plus the side offsets 80..87 and 84..87 as listed).
- Printer: top/bottom = 149. Facing side = 144 + anim. Other horizontal = 148. No entity: facing 2, anim 0.
- Printer anim (TileEntityPrinter#updateAnim): anim = 1 if any of input slots 1..6 holds paper or a single printed page (damage 0) + 2 if any of output slots 7..12 holds one. So anim 0..3.

### Monitor textures and sizes: see peripherals.md.

## Block: computercraft:computer item and advanced item (ItemComputer, ItemComputerBase)

- Item class ItemComputerBase: max stack 64 (setMaxStackSize 64, `d(64)`). Has subtypes (`a(true)`). Unlocalised name "cccomputer". Creative tab set.
- No getTextureFile override: the item uses the default item sheet (UNSURE: default sheet name).
- Icon index (ItemComputer#a(damage)): standard = 0. Advanced = 8.
- Damage layout (ItemComputer):
  - Low 14 bits (mask 16383) = computer ID + 1. Empty ID = 0. createFromID: if id in 0..16382 (HIGHEST_ALLOWED_ID 16382), damage = id + 1; else 0.
  - Bit 16384 = advanced (ItemComputer#getSubtypeFromDamage). createFromID(id, upgraded) adds 16384 when upgraded.
  - ID of a stack = (damage & 16383) - 1 (ItemComputer#getComputerIDFromItemStack). -1 = no ID.
- Creative list (ItemComputer#getSubItems): createFromID(-1, false) then createFromID(-1, true).
- Unlocalised names (ItemComputer#getUnlocalizedName): damage subtype 0 = "item.computer" (English "Computer"). Subtype 1 = "item.ccadvancedcomputer" (English "Advanced Computer").
- Tooltip (ItemComputerBase#addInformation): the computer's label from the client label store if non-empty (one line).
- Placement (ItemComputerBase#onItemUse): the block is placed by the normal item path; the tile at the placed position receives the ID (setComputerID) if the stack's ID >= 0.
- Crafting outputs: see Recipes.

## Items: ItemPeripheral (disk drive, modem, monitor, printer, advanced monitor)

- Unlocalised name "diskdrive". Max stack 64. Has subtypes. Creative tab set.
- Item damage 0..4 = subtype (see the peripheral block).
- Unlocalised names (ItemPeripheral#getUnlocalizedName): 0 "item.ccdiskdrive" (Disk Drive), 1 "item.ccwirelessmodem" (Wireless Modem), 2 "item.ccmonitor" (Monitor), 3 "item.ccprinter" (Printer), 4 "item.ccadvmonitor" (Advanced Monitor).
- Icon (ItemPeripheral#getIconFromDamage): returns damage when not placing (0..4). No getTextureFile override, so the default item sheet (UNSURE).
- Placing: ItemPeripheral#onItemUse sets BlockPeripheral.allowPlaceInAir = (damage != 1), runs the normal use, then clears it.
- Creative list: BlockPeripheral#addCreativeItems (disk drive, printer, monitor, advanced monitor, modem).

## Items: ItemDisk (computercraft:floppy_disk), ItemDiskExpanded (coloured floppy)

- ItemDisk: unlocalised name "ccdisk". Max stack 1 (setMaxStackSize 1). Has subtypes. Creative tab set. Icon index base 64 (field cl = 64). getTextureFile = /dan200/computer/client/terrain.png.
- Two render passes (ItemDisk#b() returns true, UNSURE name). Icon: pass 0 = 64, pass 1 = 65. Pass 0 colour = white 16777215. Pass 1 colour = getColor(stack).
- Disk ID:
  - Plain ItemDisk: ID stored in the stack damage. getDiskID = damage if > 0, else -1. setDiskID: damage = id if id > 0, else 0.
  - ItemDiskExpanded: ID in NBT tag "diskID" (int) if the ID was set with id >= 0. getDiskID = NBT "diskID" if present, else -1.
- Colour:
  - Plain ItemDisk: hasColor = false. getColor = 5530009 (fixed grey-blue).
  - ItemDiskExpanded: hasColor = true. getColor = NBT "color" if present, else oldDiskColours[min(15, damage)].
- oldDiskColours (ItemDiskExpanded, 16 ints, index 0..15): 1973790, 7805209, 2058240, 5122316, 5530009, 9580747, 36494, 12171204, 4934732, 16744118, 8966679, 13816382, 8368383, 16732671, 14385421, 13553358.
  - Index 4 (5530009) is the plain disk colour.
- ItemDisk.createFromIDAndColour(id, colour): if colour == 5530009, returns plain ItemDisk (damage = id when id > 0). Otherwise returns ItemDiskExpanded with NBT "color" = colour, and NBT "diskID" when id >= 0 (ItemDiskExpanded.createFromIDAndColour).
- Creative list: ItemDisk lists 16 disks, one per oldDiskColours[0..15] (no ID). ItemDiskExpanded lists nothing itself.
- Label (LabelStore, see ItemDisk#getLabel, setLabel): label stored per disk ID on the server, synced to the client. Tooltip (ItemDisk#addInformation): the label if non-empty.
- Right-click use on the drive (sneak) and shouldPassSneakingClickToBlock = true (sneaking click on a block passes to the block). See the drive.
- Computer mount (ItemDisk#mountData): if the disk has no ID (< 0): createNewSaveDir("computer/disk") and store the new ID on the stack. Then mountSaveDir("disk", "computer/disk", diskID, false, floppySpaceLimit). The fourth argument is false (UNSURE: read-only flag). Returns the mount path.
- Audio: ItemDisk returns null for audio title and audio record name. Music discs (vc items) are played through RecordMedia.
- Crafting outputs: see Recipes.

## Items: ItemPrintout (printed page, printed pages, printed book)

- Unlocalised names (getUnlocalizedName by damage): 0 "item.ccpagesingle" (Printed Page), 1 "item.ccpagemultiple" (Printed Pages), 2 "item.ccbook" (Printed Book). Halloween English names: Batpage, Batpages, Batbook.
- Max stack 1. Has subtypes. Creative tab set. getTextureFile = /dan200/computer/client/terrain.png.
- Icon index = 160 + damage: 160 (single), 161 (multiple), 162 (book).
- Constants: LINES_PER_PAGE 21, LINE_MAX_LENGTH 25, MAX_PAGES 16.
- NBT: "title" (string, optional), "pages" (int; default 1 if absent), "line0".."lineN" (string), "colour0".."colourN" (string of colour codes). Lines = pages * 21.
- Right-click (ItemPrintout#onItemRightClick): on the client only (ComputerCraft.isClient and world is remote): opens the printout GUI (book = damage >= 2) with the text and colours. Returns the stack unchanged. Nothing sent to the server.
- Tooltip: the title if non-empty.
- Creative list (ItemPrintout#addCreativeItems): single (21 empty lines), multiple (42 empty lines = 2 pages), book (42 empty lines = 2 pages). All with null title.
- Printed pages made by the crafting recipe (Recipes) are created without NBT (default one page, no text).

## Recipes

Vanilla id mapping used below (today's names): redstone dust = minecraft:redstone (item up.aC), paper = minecraft:paper (up.aK), string = minecraft:string (up.K), leather = minecraft:leather (up.aF), dye = minecraft:dye (up.aW, damage = dye colour index), skull = minecraft:skull (up.bQ; damage 1 and 3 used, damage 3 with NBT SkullOwner).
Unknown Minecraft ids are written as found: amq.w, amq.bt, amq.aT (blocks or items, UNSURE which), up.p (UNSURE; used for advanced computer and advanced monitor).

Shaped (GameRegistry.addRecipe), rows top to bottom, X/Y/Z are the keys:
1. Computer (standard, ID -1): "XXX","XYX","XZX"; X = amq.w, Y = redstone, Z = amq.bt.
2. Advanced computer (damage 16384, ID -1): "XXX","XYX","XZX"; X = up.p, Y = redstone, Z = amq.bt.
3. Disk drive (peripheral damage 0): "XXX","XYX","XYX"; X = amq.w, Y = redstone.
4. Wireless modem (damage 1): "XXX","XYX","XXX"; X = amq.w, Y = amq.aT.
5. Monitor (damage 2): "XXX","XYX","XXX"; X = amq.w, Y = amq.bt.
6. Printer (damage 3): "XXX","XYX","XZX"; X = amq.w, Y = redstone, Z = dye damage 0 (black dye).
7. Advanced monitor, result count 4 (damage 4): "XXX","XYX","XXX"; X = up.p, Y = amq.bt.

Custom (IRecipe classes):
8. DiskRecipe. Grid of 3x3 slots. Accepted contents:
   - One floppy disk plus at least one dye, and no paper or redstone.
   - Or redstone and paper, and no disk. (Any dye may be present with these; see result.)
   - Any other item, a second disk, a second paper, or a second redstone fails the match.
   - Result: disk with the input disk's ID (or -1). If there is no dye, the colour is 3361970 (decimal). If there are dyes: each dye's colour is read from the dye table (pe.d, UNSURE name), converted to 0..255 integers per channel, and averaged over the dye count. The average of the per-dye maximum channel gives the brightness, and each channel is scaled so the largest channel reaches that brightness. Packed as R<<16 | G<<8 | B. The result is ItemDisk.createFromIDAndColour(id, colour).
   - The branch that would stop paper plus redstone from giving a null result tests the same item twice, so it never fires (as written).
   - getRecipeSize returns 10. Output item is null (computed per craft).
9. PrintoutRecipe. Grid 3x3. Accepted contents:
   - At most one string (up.K).
   - Any number of ItemPrintout stacks with damage < 2 (single or multiple) and any number of paper items. Each paper counts as one page. Each printout counts its page count.
   - At most one leather. Anything else fails.
   - Result needs: total pages <= 16, one string, at least one printout, and number of sheets (printouts plus paper) >= 1 when leather is present, >= 2 otherwise.
   - Output: book (damage 2) if leather is present, else multiple (damage 1). Title = title of the first slot's printout (if it is a printout). Text = each printout's lines in order; each paper contributes 21 empty lines.
   - Recipe output size 3 (a() returns 3, the grid size).

Shapeless (GameRegistry.addRecipe with ImpostorShapelessRecipe; matching code in that class NOT READ):
10. Basic disk: redstone + paper -> disk created with ItemDisk.createFromIDAndColour(-1, 4). Colour 4 is not 5530009, so the output is an ItemDiskExpanded with colour 4 (flag: not the plain disk colour).
11. For each colour c in 0..15: input is a disk created as createFromIDAndColour(-1, oldDiskColours[c]) with dye damage c. Output is that disk. Other inputs: any other coloured disk for each other colour j in 0..15, built as createFromIDAndColour(-1, j), so its colour value is j, not oldDiskColours[j] (flag: the ingredient is built with the index, not the colour value).
12. For each colour c in 0..15: redstone + paper + dye damage c -> disk with colour oldDiskColours[c] (ID -1).
13. Printed pages (multiple): printed page (single) + printed page (single) + string -> printed pages (damage 1, no NBT).
14. Printed book: leather + printed page (single) + string -> printed book (damage 2, no NBT).
15. Dan head (player skull, damage 3, NBT SkullOwner "dan200"): computer (standard) + skull (damage 1, UNSURE kind) -> skull damage 3 with SkullOwner "dan200".
16. Cloud head (player skull, damage 3, NBT SkullOwner "Cloudhunter"): monitor (standard, damage 2) + skull (damage 1) -> skull damage 3 with SkullOwner "Cloudhunter".

## Config values used by blocks and items

- computerBlockID 207, peripheralBlockID 208, diskItemID 4000, diskExpandedItemID 4001, printoutItemID 4002 (see Config).
- floppySpaceLimit 524288 bytes (disk mount capacity).
- computerSpaceLimit 2097152 bytes (computer disk).
- Holiday names (ComputerCraftProxyCommon#getHoliday): Feb 14 (month 1 day 14) = valentine; Oct 31 (month 9 day 31) = halloween; Dec 24..30 (month 11) = christmas. Only halloween changes names: spookyNames = (holiday == 2) gives Batcomputer, Advanced Batcomputer, Batdrive, Batmodem, Batmonitor, Batprinter, Advanced Batmonitor, Batdisk, Batpage, Batpages, Batbook. Valentine and christmas change nothing.

## English names (LanguageRegistry, en_US)

- Computer, Advanced Computer, Disk Drive, Wireless Modem, Monitor, Printer, Advanced Monitor, Floppy Disk (plain and coloured), Printed Page, Printed Pages, Printed Book.

## Not read

- ComputerCraftProxyCommon#registerForgeHandlers, ForgeHandlers tick and chunk-unload details (only the handler names read).
- ImpostorShapelessRecipe (matching rules; needed to resolve the flagged ingredient mismatch in item 11).
- LabelStore, CreativeTabComputerCraft, CommandBlockPeripheralHandler, ComputerCraftProxyClient.
- BlockComputerBase#getPeripheralAt body beyond the lines read: read; RedPowerInterop internals not read.
- ItemComputerBase#onItemUse base (called through super; the base class code is in Minecraft, not read).

## UNSURE

- Material agi.e; calls r(), b(String), c(float) by name; amq.q solid table.
- Obfuscated item/block fields: amq.w, amq.bt, amq.aT, up.p, amq.ay (redstone wire), pe.d (dye colour table), up.bQ (skull), up.aC/aK/K/aF/aW (taken as redstone, paper, string, leather, dye from use).
- Default item sheet name used by ItemComputer and ItemPeripheral.
- Meaning of world.l/k/a/h calls for power and metadata (names only).
- Mount call arguments: fourth (false) argument of mountSaveDir.
- Meaning of InventoryUtils.storeItemStack(stack, inv, 7, 6, 7) last argument.
- getBlockTextureFromSideAndMetadata naming for the metadata/side mapping (code order used, not names).
