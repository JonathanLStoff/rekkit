# ComputerCraft 1.5 (rev 887): tile entities, peripherals, screens

Source: dan200/computer/shared/{TileEntityComputer, ComputerPeripheral, TileEntityMonitor, TileEntityDiskDrive, TileEntityPrinter, ContainerPrinter, TileEntityWirelessModem, WirelessModemPeripheral, WirelessNetwork, CommandBlockPeripheral}.java and dan200/computer/client/{GuiComputer, GuiTerminal, GuiPrinter, GuiPrintout}.java, FixedWidthFontRenderer.java (constants only).
Method indices are the order of getMethodNames. Lua-facing method names are the strings in getMethodNames. Errors are Exceptions with the message text shown. "UNSURE" = not proven by the code.

## Common peripheral rules

- A peripheral is attached to a computer side. canAttachToSide decides per peripheral (see each). A computer calls callMethod(computer, index, args).
- Arguments arrive as Java objects: numbers are Double, booleans Boolean, strings String, nil null, a table or other as is.
- A method with an unknown index returns null (assert in debug).
- Events are queued on the attached computer with queueEvent(name, args). Args list is given with each event.
- Attachment side: computer.getAttachmentSide() (a string side name, UNSURE exact spelling).
- A block-side peripheral is found by BlockComputerBase.getPeripheralAt: the tile entity implements IPeripheral, or a registered external IPeripheralHandler matches its class (ComputerCraft.registerExternalPeripheral). It must allow attachment on the side (canAttachToSide).

## TileEntityComputer (computer block entity)

- Implements INetworkedEntity, IComputerEntity, IPeripheral. All behaviour delegates to NetworkedComputerHelper (NOT READ).
- Constructor: NetworkedComputerHelper(isClient, this, computer block, "computer", width, height). Client terminal size 51 x 19. Server terminal size = ComputerCraft.terminal_width x terminal_height (defaults 51 x 19, caps 256).
- Class: TileEntityComputer.getComputerClass() returns RedPowerTileEntityComputer when RedPower is installed (class loaded by name), else TileEntityComputer.
- Methods delegated: getType (helper), getMethodNames, callMethod, canAttachToSide, attach, detach, setPeripheral, turnOn, isOn, shutdown, reboot, terminate, isCursorVisible, getComputerID, setComputerID, getPowerOutput, setPowerInput, getBundledPowerOutput, setBundledPowerInput, pressKey, typeString, clickMouse, updateClient, handlePacket, unload, destroy, isDestroyed, getTerminal, isColour, setColour, update.
- setColour(true) for advanced computers (BlockComputer#createNewTileEntity when subtype >= 1).
- isUseableByPlayer: the block entity must still be at its place and squared distance <= 64.
- Right-click: see blocks.md (BlockComputer#onBlockActivated): open GUI 101, turn on, send update.
- Terminal default size on the server: 51 x 19; the terminal object comes from Terminal (NOT READ).

## ComputerPeripheral (used when a computer is itself a peripheral)

- Type: the string given at construction (m_type). Not set in this file (UNSURE which caller sets it).
- canAttachToSide: true. attach and detach: no-op.
- Methods (indices):
  - 0 "turnOn": turns the computer on. Returns nothing.
  - 1 "shutdown": shuts it down. Returns nothing.
  - 2 "reboot": reboots. Returns nothing.
  - 3 "getID": if the computer is on, returns its ID. If off, returns nothing (nil).
  - 4 "isOn": returns boolean isOn().
- No argument checks.

## TileEntityMonitor (computercraft:monitor, computercraft:advanced_monitor)

- Implements IDestroyableEntity, INetworkedEntity, ITerminalEntity, IPeripheral. Terminal via NetworkedTerminalHelper (NOT READ) and Terminal (NOT READ).
- Render constants: RENDER_BORDER 0.125, RENDER_MARGIN 0.03125, RENDER_PIXEL_SCALE 0.015625 (1/64 block per pixel).
- MAX_WIDTH = 8 blocks, MAX_HEIGHT = 6 blocks (joined monitor size limit).
- Defaults: width 1, height 1, xIndex 0, yIndex 0, facing dir 2 (north), text scale 2 (= 1.0x), totalConnections 0.
- Colour flag: advanced monitor sets colour true (setColour); basic is monochrome.
- Text scale: stored as an integer scale; getTextScale = scale * 0.5 (so stored 2 = 1.0x, 1 = 0.5x, 10 = 5.0x).
- Terminal size from the joined block size (rebuildTerminal):
  - text scale s = getTextScale().
  - columns = max(round((width - 0.3125) / (s * 6 * 0.015625)), 1).
  - rows = max(round((height - 0.3125) / (s * 9 * 0.015625)), 1).
  - So a character cell is 6 x 9 pixels at scale 1.0 (one pixel = 1/64 block).
  - Resize keeps the existing terminal when copying from a previous terminal.
- Joining (expand / contract). Monitors are joined into a rectangle of up to 8 x 6 blocks. Only neighbours with the same facing (dir) and the same colour flag (isColour) and not destroyed count as similar.
  - Joining happens on placement (expand): repeatedly try to merge with the left, right, up, then down neighbour:
    - Merge left: the left neighbour has yIndex 0 and the same height, and the combined width <= 8.
    - Merge right: the right neighbour has yIndex 0 and the same height, combined width <= 8.
    - Merge up: the upper neighbour has xIndex 0 and the same width, combined height <= 6.
    - Merge down: the lower neighbour has xIndex 0 and the same width, combined height <= 6.
  - Removal (destroy, contractNeighbours, contract): the monitor is excluded, then its neighbours are re-laid out so each rectangle is a valid joined block. contract() rebuilds one block as the origin of the rest; the terminal is claimed from the first neighbour with a connection.
  - Every block of a joined monitor knows its xIndex, yIndex, width and height. The origin is the block at (0,0) of the rectangle.
- Textures: see blocks.md. Face textures depend on xIndex, yIndex, width, height.
- Bounding box (getRenderBoundingBox): the origin block (xIndex 0 and yIndex 0) spans the whole rectangle to the block at (width-1, height-1). Other blocks use the block's own box.
- Text scale method "setTextScale" and the packet (17) carry xIndex, yIndex, width, height, textScale, dir to clients.

### Monitor methods (computer calls)
Method names and indices (getMethodNames order):
- 0 "write" (text): text = args[0].toString() or "" if no args. Writes at the cursor, then moves the cursor by the text length. No error.
- 1 "scroll" (n): n must be a number (Double). Else error "Expected number". Scrolls the terminal by (int) n.
- 2 "setCursorPos" (x, y): both must be numbers. Else error "Expected number, number". Cursor set to (x-1, y-1) (API is 1-based).
- 3 "setCursorBlink" (bool): must be boolean. Else error "Expected boolean".
- 4 "getCursorPos": returns (cursorX + 1, cursorY + 1).
- 5 "getSize": returns (terminal width, terminal height) in characters.
- 6 "clear": clears the terminal. No return.
- 7 "clearLine": clears the cursor line. No return.
- 8 "setTextScale" (n): n must be a number. Else error "Expected number". Scale = (int)(n * 2). Valid when scale is 1..10 (n from 0.5 to just below 5.5). Else error "Expected number in range 0.5-5". On a change, the terminal is rebuilt and the update is sent.
- 9 "setTextColour" (c), 10 "setTextColor" (c): colour parsed by TermAPI.parseColour(args, isColour()) (NOT READ). Sets text colour.
- 11 "setBackgroundColour" (c), 12 "setBackgroundColor" (c): same, background colour.
- 13 "isColour", 14 "isColor": returns boolean isColour() (advanced monitor = true).
- Unknown index: returns null.
- If the origin block or its terminal is missing, every method returns nothing without error.
- All methods act on the origin block's terminal (the joined terminal), synchronised on it.

### Monitor attach/detach
- canAttachToSide: true for every side.
- attach: connections++. The origin's totalConnections++, addComputer. When totalConnections becomes 1: text scale reset to 2, terminal rebuilt, update flagged.
- detach: connections--. Origin removeComputer. When the origin's totalConnections reaches 0: terminal deleted.
- Events: touch events go to every attached computer. Name "monitor_touch". Args: (attachment side, xChar, yChar), both 1-based.

### Monitor touch (right-click on the monitor face)
- BlockPeripheral right-click (see blocks.md): if the monitor's facing equals the clicked side, monitorTouched(side, hitX, hitY, hitZ).
- queueTouchEvent (on the origin): pair = convertToXY(hitX, hitY, hitZ, side) by side:
  - side 2: (1 - x, 1 - y).
  - side 3 (and default): (x, 1 - y).
  - side 4: (z, 1 - y).
  - side 5: (1 - z, 1 - y).
  - pair.x += block xIndex. pair.y += (height - yIndex - 1).
- Ignored when pair.x or pair.y is outside [0.125, width - 0.125] (x) or [0.125, height - 0.125] (y) (in block units).
- xCharWidth = (width - 0.3125) / terminal width; yCharHeight = (height - 0.3125) / terminal height.
- xCharPos = (int) max((pair.x - 0.125 - 0.03125) / xCharWidth + 1, 1). yCharPos likewise with height. Both 1-based.
- Event "monitor_touch" with (side, xCharPos, yCharPos) is sent to every attached computer.

### Monitor packets (client sync)
- Packet 17 to clients: (x, y, z, xIndex, yIndex, width, height, textScale, dir).
- Packet 5 from a client: the server sends back the monitor state (createMonitorChangedPacket).

## TileEntityDiskDrive (computercraft:disk_drive)

- Implements IMedia-aware IPeripheral, INetworkedEntity, IDestroyableEntity, and an inventory of 1 slot. Inventory name "Disk Drive". Max stack 64. Slot accepts one item.
- Type: "drive".
- Methods (indices):
  - 0 "isDiskPresent": returns hasAnything() (server: disk present; client: light > 0).
  - 1 "getDiskLabel": returns the disk label (media getLabel) or nil when no media.
  - 2 "setDiskLabel" (label): label must be a string or nil; else error "Expected string". Sets the media label. Returns nothing. No effect when no media.
  - 3 "hasData": returns boolean: this computer has the disk mounted (mount path set).
  - 4 "getMountPath": returns the mount path string the computer mounted, or nil.
  - 5 "hasAudio": returns boolean: media has an audio record name.
  - 6 "getAudioTitle": returns the media's audio title, or nil.
  - 7 "playAudio": when media has an audio record name: queue the record to play; if already playing, restart it. Returns nothing.
  - 8 "stopAudio": clears the queued record and restart flag. Returns nothing.
  - 9 "ejectDisk": sets the eject flag if not already set. Returns nothing (the eject happens at the next update).
  - 10 "getDiskID": if the held item is an ItemDisk (expanded included), returns its ID (getDiskID, -1 when none). Else nothing.
- canAttachToSide: true. Attach: registers the computer with its attachment side and mounts the disk. Detach: unmounts and removes.
- Mount (mountDisk): if a disk is held and the media exists, the mount path is set from media.mountData(stack, computer). Then event "disk" with (side). The disk must be present.
- Unmount (unmountDisk): if a disk is held: unmount the stored mount path, clear it, then event "disk_eject" with (side).
- Insert/remove (setInventorySlotContents, decrStackSize etc.): unmount all attached computers, set the stack, updateContents, mount all, and send the light state if it changed. Removal of the disk plays the eject.
- Media: getMedia(stack) returns the item as IMedia if it is one, else a RecordMedia for music discs (vc items), else null. The drive light: 0 = nothing, 1 = item without media, 2 = media. Light is sent to clients (packet 8).
- Music disc playback: playRecord (server sends packet 7 with record name and info to all players; client calls ComputerCraft.playRecord). Record info (ComputerCraftProxyCommon#getRecordInfo): vanilla records (C418) show "C418 - " + name; others show the name.
- Ejection (ejectContents(destroyed)): the disk is removed from the drive and dropped as an item entity at (x + 0.5 + xOff * 0.5, y + 0.75, z + 0.5 + zOff * 0.5). Facing metadata 2 -> zOff = -1. 3 -> zOff = 1. 4 -> xOff = -1. 5 -> xOff = 1. Item motion (xOff * 0.15, 0, zOff * 0.15) as written in the code (the y motion is set to zOff * 0.15). If not destroyed, play world event 1000 at the drive.
- destroy(): ejectContents(true) (no sound), and stops record playback.
- Music disc in the drive plays on the client: record playback is stopped when the disk is removed.
- Right-click and sneak insert: see blocks.md.

## TileEntityPrinter (computercraft:printer) and ContainerPrinter

### Inventory (13 slots)
- Slot 0: ink (dye). Stack holds the ink count (stack.a). Ink colour = dye damage 0..15; damage outside 0..15 gives colour 0.
- Slots 1..6: paper input. Accepts paper (up.aK) or a single printed page (ItemPrintout damage 0).
- Slots 7..12: printed page output.
- Max stack 64. Inventory name "Printer". Type "printer".
- ISidedInventory rules:
  - Bottom side (ForgeDirection 0): start 7, size 6 (outputs).
  - Top side (1): start 1, size 6 (paper inputs).
  - Facing side (horizontal): start 7, size 6 (outputs). Other horizontal sides: start 0, size 1 (ink only).
- Facing: dir field (2 default). setDir when placed (blocks.md).

### Printing state
- Page is a Terminal of 25 characters wide by 21 lines (page size 25 x 21).
- Start a page (method 4 newPage): if the printer is already printing, first output the current page (outputPage). If that fails, return false. Then inputPage: needs ink in slot 0 and at least one paper in slots 1..6. Uses one ink and one paper. Text colour = ink damage (0..15) else 0. The page is cleared. If the paper is a printed page, its title, lines and colours are copied into the page (title from it, otherwise title ""). Sets printing = true. Returns true on success, false otherwise.
- Output (outputPage): creates a single printed page (ItemPrintout damage 0) with the page title, page lines and colours (21 lines x 25 characters). Stores it into slots 7..12 (InventoryUtils.storeItemStack, UNSURE final argument). If stored: printing = false, returns true. Else false.
- Animation (updateAnim): anim = 1 if a paper or single page is in slots 1..6, plus 2 if one is in slots 7..12. Sent to clients (packet 19: x, y, z, anim, dir). Client renders the arm when the container reports printing.

### Printer methods (indices)
- 0 "write" (text): text = args[0].toString() or "" if none. Requires printing; else error "Page not started". Writes at the page cursor, moves the cursor by the text length. No return.
- 1 "setCursorPos" (x, y): both numbers required (args length 2, Double). Else error "Expected number, number". Requires printing ("Page not started"). Cursor set to (x - 1, y - 1).
- 2 "getCursorPos": requires printing ("Page not started"). Returns (cursorX + 1, cursorY + 1).
- 3 "getPageSize": requires printing ("Page not started"). Returns (25, 21).
- 4 "newPage": see Printing state. Returns boolean.
- 5 "endPage": requires printing ("Page not started"). Calls outputPage. Returns boolean (true when stored).
- 6 "getInkLevel": returns the ink count in slot 0 if it is ink (dye), else 0.
- 7 "setPageTitle" (title): title = "" if none. If given and not a string: error "Expected string". Requires printing ("Page not started"). Sets the page title.
- 8 "getPaperLevel": returns the total paper count in slots 1..6 (paper items and single printed pages, by stack size).
- Unknown index: returns null.

### Printer attach
- canAttachToSide: true. attach and detach: no-op.
- Events: none.

### ContainerPrinter (GUI container, id 102)
- Slot positions (x, y) in the GUI:
  - Ink slot 0: (13, 35).
  - Paper input slots 1..6: x = 61 + i * 18, y = 22 (i = 0..5).
  - Output slots 7..12: x = 61 + i * 18, y = 49 (i = 0..5).
  - Player inventory slots (9..35 of the player): x = 8 + col * 18, y = 84 + row * 18 (3 rows, 9 columns).
  - Player hotbar (0..8): x = 8 + col * 18, y = 142.
- Shift-click from a printer slot (0..12): moves to the player inventory (merge into slots 13..48, reversed).
- Shift-click from a player slot: a dye goes to slot 0. Anything else goes to slots 1..12 (paper slots).
- Container state: isPrinting (the GUI draws the printing arm when true). Sent to the client as a property value 0 (1 = printing, 0 = idle). Sent when the state changes or on first sync.

## TileEntityWirelessModem (computercraft:wireless_modem)

- Implements IPeripheral, INetworkedEntity, IDestroyableEntity. Holds a Peripheral (WirelessModemPeripheral subclass). Type "modem".
- Light (m_light): true when the modem is active (computer attached and at least one channel open). Sent to clients (packet 13). Block texture changes (blocks.md).
- canAttachToSide: only on the side equal to its facing (BlockPeripheral.getDirectionFromMetadata(metadata) == side). Otherwise false.
- Position (for range): the block in front of the modem (facing direction) plus 0.5 in each axis. The network uses this position for range and distance.
- destroy(): the WirelessModemPeripheral's destroy (removes its receivers from the network, clears channels).
- Right-click: none.

## WirelessModemPeripheral (base of the modem's network logic)

- Type "modem". Method names (indices):
  - 0 "open" (channel): channel parsed (see below). If not already open: if 128 channels already open, error "Too many open channels". Else adds a receiver for that channel to the network and marks open.
  - 1 "isOpen" (channel): returns boolean (channel open).
  - 2 "close" (channel): if open: removes the receiver. If no channels remain: open false.
  - 3 "closeAll": removes all receivers and clears channels. Open false if it was open.
  - 4 "transmit" (channel, replyChannel, payload): channel and replyChannel parsed. payload = arguments[2] (no check; missing = Java index error, UNSURE message). Transmits on the network from the modem's position with the transmit range.
- parseChannel(args, index): if arg is a Double: channel = (int) value. Must be 0..65535, else error "Expected number in range 0-65535". If not a number: error "Expected number".
- Receive (receive(channel, replyChannel, payload, distance)): only if the computer is attached and the channel is open. Event "modem_message" with args (attachment side, channel, replyChannel, payload, distance).
- canAttachToSide: true in the base class (the tile entity restricts it to the facing side).
- attach: sets the computer, the network = WirelessNetwork.get(world), open = false. detach: removes all receivers, clears channels, network null, open false.
- isActive: computer attached and open.
- Range (getTransmitRange):
  - minRange = modem_range (64). maxRange = modem_highAltitudeRange (384).
  - If the world is stormy (world.N() && world.M(), raining and thundering, UNSURE names): minRange = modem_rangeDuringStorm (16), maxRange = modem_highAltitudeRangeDuringStorm (64).
  - Let y = position y. If y > 96 and maxRange > minRange: range = minRange + (y - 96) * ((maxRange - minRange) / (worldHeight - 1 - 96)). worldHeight = world.O() (UNSURE value; 256 expected for 1.4.7). Else range = minRange.
  - So clear weather: 64 blocks at y <= 96, rising linearly to 384 at the top of the world. Storm: 16 rising to 64.
- Receive range (getReceiveRange) = the same transmit range of the receiving modem.

## WirelessNetwork (one per world)

- get(world): one network per world object (WeakHashMap). Null world gives null.
- Receivers: keyed by channel; each channel holds a set of receivers. addReceiver / removeReceiver.
- transmit(channel, replyChannel, payload, range, x, y, z): for every receiver on that channel, tryTransmit.
- tryTransmit: receiver position; effective range = max(transmit range, receiver receive range). Distance^2 from the transmit point to the receiver position. If distance^2 <= range^2: receiver.receive(replyChannel, payload, sqrt(distance^2)).
- The sending modem is also a receiver. If it has the channel open, it receives its own message (no exclusion in the code).

## CommandBlockPeripheral (command block, only when enableCommandBlock = true)

- Type "command". Implements IHostedPeripheral. Registered as an external peripheral for the command block tile entity (ann) in registerTileEntities.
- Methods (indices):
  - 0 "getCommand": returns the command block's command string (commandTile.c()). Immediate.
  - 1 "setCommand" (command): command must be a string, else error "Expected string". Queued: on the next update, sets the command and sends a block update.
  - 2 "runCommand": queued: on the next update, runs the command block (commandTile.a(world)). No arguments.
- Unknown index: returns null.
- Queued tasks run in update(), in order (FIFO).
- canAttachToSide: true. attach and detach: no-op. readFromNBT and writeToNBT: no-op.
- No events.

## GuiComputer (computer screen, container 101)

- Class GuiComputer extends the container GUI base (avf, UNSURE). Container: ContainerComputer (no slots).
- Opens with keyboard repeat events on; closes with them off.
- Creates a GuiTerminal at the centre and sets the GUI size to terminal width + 24 by terminal height + 24 (see below).
- Closes (ESC key, code 1) go to the container. Other keys go to the terminal GUI.
- Mouse clicks go to the terminal GUI.
- Frame: texture corners.png (monochrome) or corners2.png (advanced, colour). Each piece is drawn at 12 pixel borders around the terminal:
  - Top-left corner: source (12, 28), 12 x 12, at (startX - 12, startY - 12).
  - Bottom-left corner: source (12, 40), 12 x 16, at (startX - 12, endY).
  - Top-right corner: source (24, 28), 12 x 12, at (endX, startY - 12).
  - Bottom-right corner: source (24, 40), 12 x 16, at (endX, endY).
  - Top edge: source (0, 0), width = terminal width px, height 12, at (startX, startY - 12).
  - Bottom edge: source (0, 12), width = terminal width px, height 16, at (startX, endY).
  - Left edge: source (0, 28), 12 x terminal height px, at (startX - 12, startY).
  - Right edge: source (36, 28), 12 x terminal height px, at (endX, startY).
  - endX = startX + terminal px width. endY = startY + terminal px height.
- Background: none (the frame and terminal are drawn).
- Update per game tick (updateScreen): if the computer is destroyed, close the screen (container). Else update the terminal GUI.

## GuiTerminal (terminal drawn inside a GUI)

- Sizes: MARGIN = 2 px. Font: FixedWidthFontRenderer FONT_WIDTH = 6 px, FONT_HEIGHT = 9 px (FixedWidthFontRenderer.java:16-17).
- Pixel width = 2 * 2 + columns * 6. Pixel height = 2 * 2 + rows * 9.
  - Default 51 x 19: width 310, height 175.
  - Computer window (GuiComputer): width + 24, height + 24, so 334 x 199 for the default size.
- Texture: /dan200/computer/client/terminal.png, drawn at (startX, startY) full size (0, 0).
- Text: each row drawn at (startX + 2, startY + 2 + row * 9). Colour strings per row from the terminal's colour lines. Empty border rows above and below the text use the empty line with the first and last row's colours.
- Cursor: drawn as "_" at (x + 6 * cursorX, y) in the text colour (hex digit of the terminal's text colour) when the cursor blink is on (blink && global cursor blink) and the cursor is on that row within width.
- Mouse (mouseClicked): inside the terminal rectangle, button 0..2, and only if the computer is colour (advanced). charX = (x - (startX + 2)) / 6, charY = (y - (startY + 2)) / 9, clamped to the terminal. clickMouse(charX, charY, button). Stores the last click button and cell.
- Mouse wheel (handleMouseInput): inside the rectangle and colour only. Wheel down (change < 0): clickMouse(..., 3). Wheel up (change > 0): clickMouse(..., 4).
- Drag: while a button is held and the cell changes: clickMouse(charX, charY, lastButton + 5). So drag codes are 5 (left), 6 (right), 7 (middle).
- Button released (not held anymore): last click reset.
- Keys (keyTyped):
  - Ctrl+V: char 22. Reads the clipboard. Cut at the first newline: if the newline is at index 0 the text is "", else the text is cut to nl - 1 characters (as written). Then limited to 128: if longer than 128, the text is cut to 127 characters. Sent by typeString.
  - Any other key: sent by pressKey(char, keycode) only when none of the three Ctrl-combo timers is 0.5 or more.
- Ctrl combos (update, called once per game tick): Ctrl is left 29 or right 157. While Ctrl is held:
  - Ctrl + T (key 20): terminate. Timer +0.05 per tick. At 1.0 (20 ticks, one second) calls terminate().
  - Ctrl + R (key 19): reboot. Same timer, at 1.0 calls reboot().
  - Ctrl + S (key 31): shutdown. Same timer, at 1.0 calls shutdown().
  - Releasing the key resets its timer to 0. Releasing Ctrl resets all three timers to 0.
  - Time held needed to fire: 1 second (20 ticks). Typed keys are blocked after 0.5 s (10 ticks) of holding.
- Keyboard codes: LWJGL codes as used (19 R, 20 T, 29 left Ctrl, 31 S, 157 right Ctrl).

## GuiPrinter (printer screen, container 102)

- Texture /dan200/computer/client/printer.png. Title "Printer", drawn centred (x = (xSize - titleWidth) / 2, y = 6), colour 4210752 (0x404040).
- "Inventory" label drawn at (8, ySize - 96 + 2), colour 4210752.
- Background drawn at (startX, startY) = ((screenWidth - xSize) / 2, (screenHeight - ySize) / 2), full xSize x ySize, source (0, 0).
- Printing arm (when container.isPrinting()): source (176, 0), 25 x 45, at (startX + 34, startY + 21).
- GUI xSize and ySize: NOT PROVEN in this file (set by the base GUI class). Slot positions in ContainerPrinter are the reference (inventory rows end at y 142 + 18 = 160).
- Slot positions: see TileEntityPrinter section above.

## GuiPrintout (printed page / pages / book viewer)

- Constants xSize 172, ySize 209.
- Texture /dan200/computer/client/printout.png.
- Pages: N = max(lines / 21, 1). Page width step = 8 px per page.
- startY = (screenHeight - 209) / 2. startX = (screenWidth - (172 + (N - 1) * 8)) / 2.
- Book (book = damage >= 2) covers and binding:
  - Left cover: source (220, 0), 12 x 233, at (startX - 8, startY - 8).
  - Right cover: source (232, 0), 12 x 233, at (startX + 172 + (N - 1) * 8 - 4, startY - 8).
  - Top edge: source (0, 209), 172 x 12, at (startX, startY - 8).
  - Bottom edge: source (0, 221), 172 x 12, at (startX, startY + 209 - 4).
  - For each extra page gap (n = 1..N-1): top piece source (0, 209), 8 x 12 at (startX + 172 + (n - 1) * 8, startY - 8). Bottom piece source (0, 221), 8 x 12 at (startX + 172 + (n - 1) * 8, startY + 209 - 4).
- Page edges:
  - Current page 0: left page edge source (24, 0), 86 x 209 at (startX, startY) plus source (0, 0), 12 x 209 at (startX, startY).
  - Pages before the current (n = 1..current-1): source (12, 0), 12 x 209 at (startX + n * 8, startY).
  - Current page > 0: left edge source (0, 0), 12 x 209 at (startX, startY). Pages n = 1..current-1: source (12, 0), 12 x 209 at (startX + n * 8, startY). Current page body: source (24, 0), 86 x 209 at (startX + current * 8, startY).
  - Last page: body source (110, 0), 86 x 209 at (startX + current * 8 + 86, startY). Right edge source (208, 0), 12 x 209 at (startX + current * 8 + 160, startY).
  - Not last page: right edge source (208, 0), 12 x 209 at (startX + (N - 1) * 8 + 160, startY). Pages from N-2 down to current: source (196, 0), 12 x 209 at (startX + n * 8 + 160, startY). Body source (110, 0), 86 x 209 at (startX + current * 8 + 86, startY).
- Text: 21 lines per page, each line at x = startX + current * 8 + 13, y = startY + 11 + line * 9 (FONT_HEIGHT 9). Line index = 21 * current + line. Coloured by the line's colour string.
- Keys: Right arrow (205) = next page (if not last). Left arrow (203) = previous page (if not first). ESC is the base GUI's close.
- Mouse wheel: wheel < 0 = next page, wheel > 0 = previous page (same limits).
- Opened from the item right-click (ItemPrintout#onItemRightClick, client only).

## Not read

- NetworkedComputerHelper, NetworkedTerminalHelper, Terminal, TermAPI (parseColour), CommandBlockPeripheralHandler, LabelStore, ComputerCraftProxyClient, GuiDiskDrive, ContainerComputer, PacketHandler, InventoryUtils.storeItemStack body, ComputerCraft.java lines 1-200 (read in the peripheral pass only for the registry helpers and the GUI and packet handler entry points).
- ComputerCraft.java was read in full (lines 1-243): config, GUI open calls (100, 101, 102), registerExternalPeripheral, getPeripheralFromClass, the Blocks and Items holders.
- FixedWidthFontRenderer: only FONT_WIDTH and FONT_HEIGHT read.
- GuiComputer and GuiTerminal base classes (avf, atb) and their drawing helpers (b(x, y, u, v, w, h) read as drawTexturedModalRect order (x, y, u, v, width, height); UNSURE).
- GuiPrinter and GuiPrintout base (aul, avf) xSize/ySize values.

## UNSURE

- Method names of the Minecraft world calls (world.N(), world.M(), world.O()); world height value (256 expected).
- Attachment side name strings (exact spelling) sent in events.
- Type string the helper gives the computer (NetworkedComputerHelper not read); the computer's getType is delegated.
- Printer GUI size (xSize, ySize) and the base GUI class fields.
- The meaning of the fourth argument to InventoryUtils.storeItemStack (7, 6, 7 call) beyond the slot range 7..12.
- Whether the drawn terminal uses terminal.png only (termgrey.png and termwhite.png exist in the folder but are not referenced by these four GUI files).
- Printer container property update value: the value sent is 1 when printing, 0 when not (from ContainerPrinter#b, id 0 property).
