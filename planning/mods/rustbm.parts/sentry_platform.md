# sentry_platform: turret platform, terminal, access, screens

Source: RustBM_Sentry_v1.0.6.168 (Voltz 1.4.7, rustbm v1.0.6.168). Java files: sentry/platform/BlockTurretPlatform.java, sentry/platform/TileEntityTurretPlatform.java, sentry/container/ContainerTurretPlatform.java, sentry/gui/GuiPlatformBase, GuiPlatformContainer, GuiPlatformSlots, GuiPlatformTerminal, GuiPlatformAccess, sentry/terminal/TileEntityTerminal, AccessLevel, UserAccess, CommandRegistry, command/CommandAccess, CommandUser, CommandDestroy, CommandGet, CommandHelp, sentry/SlotAmmunition, universalelectricity/prefab/SlotSpecific, SlotModifier.

Not in this slice: the turret (TileEntityBaseTurret, ITurret: sentry_turrets), ItemAmmo and conventionalBullet (ammo items), RustBMSentry.blockTurret (turret item), the base classes BlockMachine, TileEntityIC2Runnable and the UE electricity base (registry and power slices). Values here that come from them are marked.

### sentry_platform: turret platform block (turret_platform)

- Class `BlockTurretPlatform extends BlockMachine` (sentry/platform/BlockTurretPlatform.java:10-59). Block name `turretPlatform`, hardness 50.0 (`c(50)`), blast resistance 100.0 (`b(100)`), creative tab RustBMTab, machine material `UniversalElectricity.machine`, texture file `/icbm/sentry/textures/blocks.png`.
- Textures by side: bottom (side 0) = base index, top (side 1) = base+1, the four sides = base+2. No rotation: the block has no facing; the turret side is `deployDirection` (UP by default).
- Placement (`a(world,x,y,z,entity)`, server only): when a player places it, the platform adds the player's username as OWNER with save = true.
- Right-click (`onMachineActivated`): not a platform TE: returns false. Platform, held item is the turret block item and the clicked side equals `deployDirection.ordinal()`: returns false (the turret block places itself). Otherwise: returns true, and on the server, if a turret is present (`getTurret() != null`), opens GUI id 0 (ammunition screen). With no turret the click is consumed and no screen opens.
- Hitbox: not set in this class (BlockMachine default).

### sentry_platform: tile state and slots (TileEntityTurretPlatform)

- Class `TileEntityTurretPlatform extends TileEntityTerminal implements IAmmunition, ISidedInventory` (sentry/platform/TileEntityTurretPlatform.java:13-224).
- Fields: `deployDirection = ForgeDirection.UP` (not saved; always UP after load), `UPGRADE_START_INDEX = 12`, `containingItems = new ur[16]`.
- Inventory: 16 slots. Slots 0-11 are ammunition, slots 12-15 are upgrades. Stack limit 64 (`c()`); `a(int,ur)` clamps a stored stack to 64.
- `getTurret()`: the tile at (x + deploy.offsetX, y + deploy.offsetY, z + deploy.offsetZ); if it is a TileEntityBaseTurret it is linked, otherwise null. The link is re-read in `g()` (update, server side) only when `isRunning()` (= `!isDisabled()`, UE base).
- Energy in (`onReceive(ElectricityPack)`): if `UniversalElectricity.isVoltageSensitive` and pack voltage > `getVoltage()` (UE base): set the platform block to air at its position and `createExplosion(null, x, y, z, 1.5, smoke true)`. Otherwise `wattsReceived = min(wattsReceived + pack watts, getWattBuffer())`.
- Energy request (`getRequest()`): with a turret and `wattsReceived < turret.getRequest()`: pack of `(turret request / turret voltage, turret voltage)`; otherwise an empty pack. The platform takes exactly what the turret needs, at the turret's voltage.
- Energy store: `getWattBuffer()` = turret request (J) when a turret is linked, else 0. The store is `wattsReceived` (J). Its numbers are the turret's, so they live in sentry_turrets. IC2 side: this class adds no IC2 method; EU come from TileEntityIC2Runnable (base). Conversion: 40 J per EU (UE IC2_RATIO).
- Ammunition (`IAmmunition`): `hasAmmunition(stack)` is true when any slot 0-11 holds a stack that `isItemEqual` the given stack. `useAmmunition(stack)` takes the first such slot and removes 1 (`decrStackSize(i, 1)`), returns true; otherwise false.
- Gauge (the Slots screen text): `wattsReceived` / `getWattBuffer()` in joules, see the screens heading.
- Sides (`ISidedInventory`): `getStartInventorySide(any side)` = 0; `getSizeInventorySide(any side)` = 12. Every side exposes slots 0-11 (ammunition) and no slot 12-15. The class has no `canInsertItem` / `canExtractItem`, so the base rules apply.
- Upgrades: `getUpgrades(name)` loops `for (i = 12; i < 4; i++)`: the loop body never runs, so it always returns 0. Quirk kept (see Open questions in the report).
- `destroyTurret()`: when the linked turret exists, clears the link and calls `turret.destroy(false)` (no explosion); returns its result, otherwise false. The platform stays.
- `destroy(doExplosion)`: if `doExplosion`, explosion power 2.0 (smoke true) at the platform. Then the block's `breakBlock(world, x, y, z, meta, 0)`, then `setBlockToAir`; returns the air result (true). Whether stored items drop is decided by the base block class (not overridden here).
- Owner and player count: `playersUsing` counts open screens (`l_()` on open, `f()` on close); not saved.
- Container reach (`a_(player)`): the world holds this TE and squared distance from player to the block centre <= 64 (8 blocks).
- NBT save (`b(nbt)`, after the terminal base): `Items` list, one compound per non-null stack with byte `Slot` (0-15); load (`a(nbt)`) rebuilds the 16-slot array and ignores slot indices outside 0-15. Not saved: deployDirection, the turret link, playersUsing, the console text and scroll.

Container layout (sentry/container/ContainerTurretPlatform.java:9-88): ammunition slots 0-11 are `SlotAmmunition` at x = 8 + column*18, y = 40 + row*18 (3 rows of 4). Upgrade slots 12-15 are plain `Slot` (not SlotModifier) at x = 89 + i*18, y = 77. Player main inventory (player indices 9-35) at container slots 16-42, x = 8 + col*18, y = 97 + row*18. Hotbar (player indices 0-8) at container slots 43-51, x = 8 + col*18, y = 155. Container slot count 52.

- Ammunition slot (`SlotAmmunition`, sentry/SlotAmmunition.java): accepts only the conventional bullet item (`RustBMSentry.conventionalBullet`, metadata not sensitive: any damage of that item) on insert (SlotSpecific valid stacks). Taking a stack out (`canTakeStack`) needs access level > NONE (ordinal > 0: BASIC or higher).
- Upgrade slot: plain Slot, no item filter, so any item can be dropped in by hand (the `SlotModifier` class is not used). Shift-click is filtered (below).
- Shift-click (`transferStackInSlot`, ContainerTurretPlatform.b:43-83). From a platform slot (0-15): merge into player slots 16-51. From a player slot (16-51), with the player's access > NONE: an `ItemAmmo` goes to ammunition slots [0,12); an `IModifier` goes to upgrade slots [12,16); anything else is not moved (returns null). From a player slot with access NONE: main inventory (16-42) merges to hotbar [43,52); hotbar (43-51) merges to main [16,43). The stack is cleared when count reaches 0; when the count did not change the return is null.
- Screen rule: the container is closed at the server (`onContainerClosed`: `f()`), and the GUI closes itself on the client when the turret is gone (see screens).

### sentry_platform: screens

- Tab bar (`GuiPlatformBase`, the base of all three screens, sentry/gui/GuiPlatformBase.java:14-87): `ySize = 190`. Four `GuiButtonImage` tabs at x = left - 22 and y = top + 0 / +22 / +44 / +66, ids 0-3, image indices 3, 0, 1, 2. Tooltips: "Terminal", "Access", "Protection", "Ammunition".
- Tab actions (only when a turret is linked, on click): id 0 (Terminal) opens GUI 1; id 1 (Access) opens GUI 2; id 2 (Protection) and id 3 (Ammunition) open GUI 0. So the "Protection" tab opens the ammunition screen (quirk kept).
- Open: the screen sends GUI_EVENT true (playersUsing++, output resent). Close: GUI_EVENT false. Each frame, if the turret is null, the screen closes (`c()`).
- Background: `/icbm/sentry/textures/gui_base.png` drawn at (left, top) size xSize x ySize. `xSize` is not set by these classes (superclass default). Ammunition and Terminal screens use `ySize` 190.

- Screen 0, Ammunition (`GuiPlatformSlots`, GUI id 0): base background plus overlay `/icbm/sentry/textures/gui_platform_slot.png` at the same rect. Title: `tile.turret.<turret name>.name` gray, x = xSize/2 - len*2.5, y = 4. Labels: "Ammunition" at (8, 30); "Energy Per Shot" at (85, 43); value text at (87, 53): `<wattsReceived J>/<buffer J>` (ElectricInfo JOULES short form), green when not disabled and `wattsReceived >= buffer`, else red; "Upgrades" at (87, 66). Slots: container layout above. No bar is drawn; the gauge is text.
- Screen 1, Terminal (`GuiPlatformTerminal`, GUI id 1): background `/icbm/sentry/textures/gui_platform_terminal.png`. Title "Terminal" gray, x = xSize/2 - 4*2.5, y = 4. Console: 15 lines, `drawConsole(25, 16, 15)`, line spacing 10 px, scale 0.92, colour 0xE0E0E0, first line = scroll offset. Command line text field at (left+12, top+165), 135 x 11, max 30 characters. Scroll arrows: up id 4 at (left+151, top+21), down id 5 at (left+151, top+152), each +/-1; mouse wheel +/-2 per notch; Up key -1, Down key +1. Enter sends the command text to the server (`GUI_COMMAND`) and clears the field. Escape closes. Scroll clamp: 0..console size (`TileEntityTerminal.setScroll`).
- Screen 2, Access (`GuiPlatformAccess`, GUI id 2): background as the terminal. Title "User Access" gray, x = xSize/2 - len*3, y = 4. List: up to 15 rows, `drawConsole(15, 25, 15)`, row i at (15, 25 + 10*i), text `<username> (<level displayName>)`, colour 0xE0E0E0. Row hit box: from the row point (-2, -2), 132 x 12. Same command field, arrows, wheel (+/-2), keys and Escape as the terminal; scroll clamp 0..user count.
  - Left click on a row: the level steps by one: ordinal + 1; if >= 5 it wraps to 0; if <= 0 it becomes 1. So BASIC -> USER -> ADMIN -> OWNER -> BASIC. Sends `access set <username> <new displayName>`.
  - Enter: if the typed name matches a listed user (case-insensitive), sends `users remove <name>`, else `users add <name>`. The field clears.

### sentry_platform: terminal

Dispatch (`CommandRegistry.onCommand`, sentry/terminal/CommandRegistry.java:16-43). Server side only. Empty string: nothing happens. Otherwise: the echo line `\u00A7A<player>: <command>` is added to the console; `args = cmd.split(" ")`. Each registered command whose prefix equals `args[0]` (case-insensitive) is tried in registration order:
- `canMachineUse(platform)` false: console "N/A", stop (never happens for this machine).
- `canPlayerUse(player)` false: console "Access Denied.", stop.
- `processCommand` returns true: stop.
- processCommand false: the next command with the same prefix is tried.
- Nothing handled: console "Unkown Command." (spelling kept).
After a command from the GUI, the server sends the console to clients (`sendTerminalOutputToClients`, radius 10).

Console (`TileEntityTerminal.addToConsole`): server only, returns true when added. Text longer than 23 characters is cut to its first 22 characters. The list has no cap. Not saved.

Access levels (sentry/terminal/AccessLevel.java:3-34, ordinal = rank): NONE 0 "None", BASIC 1 "Basic", USER 2 "Standard", ADMIN 3 "Admin", OWNER 4 "Owner". `AccessLevel.get(x)`: a string matches the display name or the enum name, case-insensitive; an integer is an ordinal in range; anything else (including unknown text) is NONE.

Commands (command/*.java). `help` shows a command's usage only if its `showOnHelp` and `canMachineUse` hold:

| Command | Needs | Behaviour and exact replies |
|---|---|---|
| `help` | any (NONE included) | `help` alone prints "----------------------", "Listing commands", "----------------------", "Help command", then the usage lines of every command the player may see, then "-----------------------". `help <prefix>` prints per visible command with that prefix: separator, "<prefix> commands", separator, its usage lines (duplicates dropped, case-insensitive), separator. Unknown prefix: nothing. |
| `get owner` | any | One line per OWNER username; "No owners" when none. |
| `get position` | any | "position: <x>x <y>y <z>z " (platform coordinates, trailing space). |
| `get kills` | any | "Not yet useable". |
| `get <other>` | any | Not handled: "Unkown Command.". |
| `access ?` | BASIC or higher | "Access Level: <sender's displayName>". NONE gets "Access Denied.". |
| `access set <user> <level>` | ADMIN or higher, 4 words | The user must already be listed (else "Unkown Command."). `~root` prints "WIP" and then "Unkown Command.". Target level = `AccessLevel.get(level)`; unknown text gives NONE. Allowed when (the target's current level is not OWNER, or more than one OWNER exists) and the new level is not NONE. Then sets it (saved) and replies "<user> set to <displayName>". Otherwise "Unkown Command.". An ADMIN may set any level, including OWNER (no rank check; quirk kept). |
| `users list` | ADMIN or higher | "" (blank line), "Listing Users", then " <i>) <username>" for each entry, i from 0. |
| `users add <user>` | ADMIN or higher, a name | Replaces any existing entry with the same name at USER (saved), replies "Added: <user>". The "User already exists." branch is unreachable (add always succeeds). Missing name: "Unkown Command.". |
| `users remove <user>` | ADMIN or higher, a name | Removes every entry with that name (case-insensitive): "Removed: <user>"; if none: " User not found." (leading space). Missing name: "Unkown Command.". |
| `destroy` | ADMIN or higher | No words after the command: the platform is destroyed (`destroy(false)`: block broken, no explosion), no reply. Any extra word: only the turret is destroyed (`destroyTurret`, no explosion), the platform stays, reply "Destroyed Turret". |

Packets (sentry/terminal/TileEntityTerminal.java:58-107): the client sends `GUI_EVENT` (open/close counter) and `GUI_COMMAND` (player name, command text). On the server a `GUI_COMMAND` looks up the player by name, then runs the command (see Dispatch; null player is a crash in the Java, guarded here). The server sends `TERMINAL_OUTPUT` (count + lines) to clients within 10 blocks; the description NBT (`DESCRIPTION_DATA`) is sent every 5 ticks while playersUsing > 0, within 12 blocks. The client takes a new console size as scroll = size - 15 (clamped at 0).

### sentry_platform: access levels and users

- User list: `UserAccess` (sentry/terminal/UserAccess.java:3-30): `username` (string), `level` (AccessLevel), `shouldSave` (boolean). NBT: "username" (string), "ID" (int ordinal). Load: `loadFromNBT` makes a NONE/save-true entry and reads both fields.
- Lookup (`getUserAccess`, TileEntityTerminal:110-118): first listed username equal ignoring case; otherwise NONE. A player with NONE is not listed and cannot use the terminal commands (Access Denied).
- `addUserAccess(name, level, save)` removes existing entries of that name, then adds one (always true). `removeUserAccess(name)` removes all matches, true when any was removed.
- Saved: the `Users` NBT list holds entries with `shouldSave` true. Every caller in this slice passes true (placement owner, `access set`, `users add`).
- Owner at placement: the placing player, OWNER, saved.
- Permission summary: NONE: get and help. BASIC and USER: get, help, `access ?`, and any ammunition take-out and ammunition shift-click (access > NONE). ADMIN and OWNER: all commands, `access set`, `users`, `destroy`. OWNER is only protected by the "other owner exists" rule in `access set`.
- Saved state of the platform, together: `Items` (16 slots), `wattsReceived` (J), `Users`. Nothing else in this slice is saved.

Crashes and desyncs of the original that this port guards (other behaviour kept):
- GUI_COMMAND from a player who is not found (player lookup null) crashed `CommandRegistry.onCommand` on `player.bR`: now ignored.
- The Access and Ammunition screens call `getTurret().p()` (turret name) for the title: NPE once the turret is removed while open: the title is skipped and the screen closes.
- Unchecked casts and nulls (`getTurret()` in destroy, `getUserAccess`, `ItemStack` null in `transferStackInSlot`): guarded.

Quirks kept (named): the upgrade loop (`getUpgrades` never counts); the "Protection" tab opens the ammunition screen; `access set` lets an ADMIN grant OWNER; "users add" silently resets an existing user to USER; "Unkown Command." spelling; `destroy` with words does not destroy the platform; over-voltage destroys the platform with explosion 1.5; the console keeps 23-character lines and trims longer lines to 22; the upgrade slots accept any item by hand; the ammunition shift-click accepts any ItemAmmo but a hand drop accepts only the conventional bullet; `deployDirection` is not saved.
