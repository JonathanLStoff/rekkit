# Turtle: block, items, upgrades, recipes, workbench, container, GUI, renderer

Source: `dan200.turtle.shared` BlockTurtle, ItemTurtle, ItemTurtleExpanded, TurtleTool, TurtleModem, TurtleWorkbench, TurtleWorkbenchPeripheral, TurtleInventoryCrafting, TurtleUpgradeRecipe, CCTurtleProxyCommon (all 329 lines), ContainerTurtle; `dan200.turtle.client` GuiTurtle, TileEntityTurtleRenderer. All read in full.
Obfuscated Minecraft names are kept as written; UNSURE where not proven. Tick/queue/Lua behaviour is in turtle.md.

## Block: `computercraft:turtle` (BlockTurtle)

- Name key "ccturtle"; display name = festive turtle name (see ItemTurtle#getFestiveTurtleName).
- Constructor: material `agi.f` (UNSURE), hardness 1.0 (`c(1.0F)`).
- Not a normal block: `b()` false (no normal render), `c()` false (not opaque). Can't be replaced by leaves.
- Flammable only on its top face (`isFlammable` returns true for ForgeDirection.UP).
- Blast resistance: 2000 against living entities (`a(Entity)`, UNSURE name), else the base value.
- Selection and collision box: a 0.75 cube inset 2/16 on every side (0.125 to 0.875), moved by the turtle's render offset during its move animation (`BlockTurtle#a(IBlockAccess,x,y,z)`; `#e` = collision box uses it).
- Creative and sub-item lists: all turtle items from `CCTurtle.addAllUpgradedTurtles` (see Creative list below).
- Tile entity class: `TileEntityTurtle.getTurtleClass()` (RedPower subclass if installed).
- createNewTileEntity(world, metadata): facing = 2 + ((metadata >> 2) & 3); the other metadata bits are unused.
- getDirection(world,x,y,z): turtle's facing, default 3.
- Placement by a player (`BlockTurtle#onBlockPlacedBy`): from the player's yaw: `ang = round(yaw*4/360 + 0.5) & 3`: 1 -> facing 4, 2 -> facing 2, 3 -> facing 5, 0 -> facing 3.
- Placement with a direction (`a(world,x,y,z,dir,...)`): dir 0 or 1 becomes 3; sets facing.
- Right click (`BlockTurtle#onBlockActivated`): if the player is NOT sneaking: on server, open the turtle GUI (`CCTurtle.openTurtleGUI`), turn the computer on (`turnOn`), `updateClient(player)`; the click is consumed (returns true). If sneaking: returns false (normal behaviour).

## Item: `computercraft:turtle` (ItemTurtle, block item of BlockTurtle)

Damage (metadata) encoding, basic turtle:
- bit 0 (value 1): left upgrade present; it is upgrade id 5 (Mining).
- bit 1 (value 2): right upgrade present; it is upgrade id 1 (Wireless modem).
- bits 2 and up: (computer id + 1) << 2, only when the computer id is valid (`id >= 0 && id <= ItemComputer.HIGHEST_ALLOWED_ID`, value UNSURE); read back as ((damage & 65532) >> 2) - 1.
- Base turtle (no upgrades, no id): damage 0.

NBT (basic turtle): "fuelLevel" (int) only when the computer id is valid AND fuel > 0.

Creating the item (`ItemTurtle#createFromIDAndUpgrades(id, left, right, fuel)`):
- If left is null or id 5 AND right is null or id 1: basic turtle (above).
- Otherwise: ItemTurtleExpanded stack (below).

Dropped/picked-up turtle (`ItemTurtle#createFromComputer(computer, metadata)`):
- Computer id is kept only when the computer has a label on the server (`getComputerLabelOnServer(id)` non-null); otherwise id = -1 (so no id and no fuel are stored). The label itself lives server-side under the id (not in this item).
- Upgrades and fuel are taken from the turtle (`getUpgrade`, `getFuelLevel`).

Placement (`setupComputerAfterPlacement`):
- Upgrades from damage bits: left = (damage & 1) -> 5, right = (damage & 2) -> 1.
- Fuel from NBT "fuelLevel" (0 if absent) only on the server world.

Display name (`ItemTurtle#l`): festive name + upgrade adjectives:
- Both: "<right adjective> <left adjective> <name>"  (example: "Wireless Mining Turtle" needs right = Wireless, left = Mining).
- Left only: "<left adjective> <name>". Right only: "<right adjective> <name>". None: "<name>".
- Festive name (`getFestiveTurtleName`, holiday from `ComputerCraftProxyCommon.getHoliday()`): 1 "Love Machine", 2 "Batturtle", 3 "Elf", otherwise "Turtle".

Other:
- `ItemTurtle#q()` returns true (UNSURE: probably hasSubtypes).
- `ItemTurtle#a(damage)` returns the damage unchanged (sprite/metadata passthrough, UNSURE name).

## Item: expanded turtle, block `computercraft:turtle_expanded` (ItemTurtleExpanded; block BlockTurtleExpanded NOT READ)

- Damage: left upgrade id = damage & 0xFF; right upgrade id = (damage >> 8) & 0xFF (0 = none). Any upgrade id 1..255 is allowed here.
- NBT: "computerID" (int) and "fuelLevel" (int, only when > 0), both only when the computer id is valid (0..HIGHEST_ALLOWED_ID). Computer id read as "computerID" or -1.
- Not in the creative list (`ItemTurtleExpanded#a` adds nothing). Obtained by crafting or from a turtle with non-basic upgrades.
- Upgrades read from damage: left = upgrade id (damage & 0xFF) if > 0; right = (damage >> 8) & 0xFF if > 0.
- Name: same as basic (`ItemTurtle#l`).
- Port note: the expanded block's English name equals the basic name (LanguageRegistry names both with the festive name). Block id `computercraft:turtle_expanded` is the port's snake_case guess (UNSURE from the source, BlockTurtleExpanded NOT READ).

## Creative list (`CCTurtleProxyCommon#addAllUpgradedTurtles`)

Order:
1. Base turtle (no upgrades).
2. For each non-secret Tool upgrade (left only).
3. For each non-secret Peripheral upgrade (right only), then for each left upgrade L with L.id != R.id and (L is Tool or R is TurtleModem) and L not secret: turtle (L left, R right).

## Upgrades: ids, adjectives, type, item, icon

Registration: `CCTurtleProxyCommon#registerTurtleUpgrade` (API); ids 0..63 reserved for ComputerCraft (error "Error registering '<adjective> Turtle'. UpgradeID 'N' is reserved by ComputerCraft"). Ids 64..255 for other mods. Duplicate id error: "... is already registered by '<other adjective> Turtle'". Id outside 0..255: "... is out of range".

| id | adjective | class | type | crafting item | icon (texture, index) |
|---|---|---|---|---|---|
| 1 | Wireless | TurtleModem | Peripheral | `ComputerCraft.Blocks.peripheral`, damage 1 (UNSURE: wireless modem block item) | /dan200/computer/client/terrain.png, 48 off / 50 on |
| 2 | Crafty | TurtleWorkbench | Peripheral | block `amq.aB` (UNSURE, probably crafting table), damage 0 | terrain.png, 128 |
| 3 | Melee | TurtleSword (NOT READ) | Tool | vanilla item `up.z` (sword) | item sheet of that item |
| 4 | Digging | TurtleShovel (NOT READ) | Tool | vanilla item `up.A` (shovel) | item sheet |
| 5 | Mining | TurtleTool | Tool | vanilla item `up.B` (pickaxe) | item sheet |
| 6 | Felling | TurtleAxe (NOT READ) | Tool | vanilla item `up.C` (axe) | item sheet |
| 7 | Farming | TurtleHoe (NOT READ) | Tool | vanilla item `up.Q` (hoe) | item sheet |
| 8-12 | RedPower ruby set (sword, shovel, pickaxe, axe, hoe) | secret | | RedPower items | only if RedPower world installed |
| 13-17 | RedPower green sapphire set | secret | | RedPower items | same |
| 18-22 | RedPower sapphire set | secret | | RedPower items | same |

- Items 3-7 are one set registered by `addStandardToolSet(3, up.z, up.A, up.B, up.C, up.Q, false)` (not secret). A null item skips that upgrade.
- Ids 8-22 use `addStandardToolSet` with secret = true; the set is added once, the first time an upgrade is looked up, if `RedPowerInterop.isRedPowerWorldInstalled()`.
- Tier of the vanilla tools `up.z, A, B, C, Q`: UNSURE.
- Ids 1 and 2 are registered first, then 3-7 (registration order matters for the recipe list).
- Upgrade lookup by id: `CCTurtle.getTurtleUpgrade(id)`; by item: first upgrade whose crafting item has the same item and (its damage < 0 or same damage).

### Tool upgrades: `TurtleTool` (class read; id 5 Mining is this class)

- Fields: id, adjective, crafting item (stack, count 1, damage 0), secret flag.
- Type Tool. Icon texture = the crafting item's texture file; icon index = its icon index. No peripheral (createPeripheral returns null).
- Damage multiplier for attacks: 0.5 (`getDamageMultiplier`).
- `useTool(turtle, side, verb, dir)`: Attack -> attack; Dig -> dig; other verbs -> false.
- Attack: `turtle.attackWithItemStack(copy of crafting item, dir, 0.5)`. The copy means the tool does not take durability damage in this path.
  - Damage to entity: item's damage vs entity (UNSURE name), then with multiplier 0.5: `max((int)(damage * 0.5), 1)` if damage > 0, else 0. Only the first entity within 1 block of the turtle is hit (see turtle.md).
- Dig (`TurtleTool#dig`), target = turtle position + direction offset:
  1. Turtle position null -> false.
  2. Target y < 0 or y >= world height (UNSURE, probably 256) -> false.
  3. canBreakBlock: block id != 0, id != `amq.C` (UNSURE what, excluded), and block hardness > -1 (unbreakable = -1 excluded) -> else false.
  4. If canHarvestBlock (Forge check of the block against a fake player holding the crafting item): drops = block's dropped items (fortune 0, metadata). Each drop: store in turtle; else drop behind the turtle (opposite of facing); else drop in front (facing). If not harvestable: no drops.
  5. Break effect (world event 2001 with block id + metadata * 4096, UNSURE name), then set the block to air.
  6. Return true.
- Tool is used only when the upgrade is on the side the verb asks for; the left upgrade is tried first (turtle.md).

### Peripheral upgrades

- Peripheral upgrades have no useTool (always false) and create a peripheral on the side: left = side 4, right = side 5 (turtle.md).

#### TurtleModem (id 1, "Wireless")

- Type Peripheral. Crafting item: `ComputerCraft.Blocks.peripheral` damage 1 (UNSURE).
- Icon: 48 when off, 50 when `isActive` (client; via the peripheral). Texture /dan200/computer/client/terrain.png.
- Peripheral (`TurtleModem.Peripheral`, extends WirelessModemPeripheral (NOT READ)): position = turtle position + (0.5, 0.5, 0.5). Server `isActive` = base; client `isActive` = the light flag.
- Server update: when `pollChanged()` (UNSURE name) and world is server, send packet type 13 to all players with (x, y, z, active 1/0).
- Packet handling: server answers packet 5 with the light packet; client sets light from packet 13 (dataInt[3] > 0).
- NBT: none (readFromNBT / writeToNBT empty).

#### TurtleWorkbench (id 2, "Crafty")

- Type Peripheral. Crafting item: block `amq.aB`, damage 0 (UNSURE).
- Icon 128 in terrain.png.
- Peripheral: `TurtleWorkbenchPeripheral` (see below).

## Crafty workbench peripheral: `TurtleWorkbenchPeripheral`

- Type string "workbench". Method list: `craft` only.
- `craft([count])`: count default 64 when no argument. Non-number: "Expected number". Outside 0..64: "Crafting count N out of range".
- Returns `{commandId}`; queues a turtle command (command 666 handler, see turtle.md). Handler: `doCrafting(world, count)` on the 3x3 grid; if a result exists, store it in the turtle (else drop behind it); command success = result not null. For count 0 the handler returns a stack with count 0 and reports success with nothing made.
- Animation on success: wait (8 ticks).
- No NBT; attach/detach (assert-only checks).

### TurtleInventoryCrafting (3x3 view of the turtle's 4x4 inventory)

- Wraps the turtle as a 3x3 crafting grid (`k_()` = 9 slots). Slot i maps to x = i % 3 + xOffset, y = i / 3 + yOffset; valid only when 0 <= x < 4 and 0 <= y < 4 (then turtle slot x + y*4), otherwise empty.
- Four candidate positions tried in order: (0,0), (0,1), (1,0), (1,1) offsets. A position is used only when the line of the 4x4 outside the 3x3 (one column and one row) is empty (`tryCrafting`). The first that gives a recipe result wins.
- Stack max 64. Name "Turtle Crafting".
- `doCrafting(world, maxCount)`:
  - maxCount < 0 -> null.
  - Result from the crafting manager for the grid (UNSURE name, `wn.a().a(this, world)`).
  - maxCount == 0: result count set to 0, returned.
  - maxCount > 1: numToCraft = min(smallest non-empty grid stack, result max size / result count, maxCount) if smallest > 1, else 1; result count *= numToCraft.
  - Consume numToCraft from each grid slot; a container item (e.g. bucket) left behind is put back as its container item (`stack.b().r()`, UNSURE name), not consumed.

## Recipes

### Base turtle (`CCTurtleProxyCommon#registerTileEntities`)

Shaped 3x3, both registered (a TurtleRecipe and an ImpostorRecipe with the same grid):

```
iron     iron     iron
iron     computer iron
iron     amq.ax   iron
```

- iron = item `up.o` (UNSURE: iron ingot). Seven iron.
- computer = `ComputerCraft.Blocks.computer`, any damage.
- amq.ax = block (UNSURE, likely chest) in the middle bottom.
- Output: base turtle, damage 0.

### Upgrade recipes (`CCTurtleProxyCommon#registerTurtleUpgradeInternal`, non-secret upgrades only)

Let B = base turtle, I = upgrade's crafting item, T = turtle with this upgrade alone (the shape used below), output = crafted turtle.
- Tool upgrade (X type Tool): shape 2x1 = [B, I] -> T (tool on the left).
- Peripheral upgrade: shape 2x1 = [I, B] -> T (peripheral on the right).

For each other non-secret upgrade O with a different id (combinations, where O's crafting item is OI and its single-upgrade turtle is OT):
- This Tool, other Peripheral: combo (this left, O right), craftOnLeft:
  - 2x1 [T, OI] -> combo.
  - 2x1 [I, OT] -> combo.
  - 3x1 [I, B, OI] -> combo.
- This Peripheral, other Tool: combo (O left, this right), craftOnLeft false:
  - 2x1 [OT, I] -> combo.
  - 2x1 [OI, T] -> combo.
  - 3x1 [OI, B, I] -> combo.
- This is TurtleModem, other Peripheral: combo (O left, modem right), craftOnLeft false (same shapes as the row above).
- This Peripheral, other is TurtleModem: combo (this left, modem right), craftOnLeft true (same shapes as the first row above).
- Combos are only made for those pairs; a Peripheral with a Peripheral (except modem) gets none.

Where "2x1" and "3x1" mean width x height in items, left to right in the given order.

### Upgrade-swap recipe: `TurtleUpgradeRecipe` (dynamic, 3x3 grid)

- Output: the turtle's own computer id and fuel, with the new upgrades (`ItemTurtle.createFromIDAndUpgrades(computerID, left, right, fuel)`).
- Inputs (in one row, contiguous, in any order, no other items in the grid):
  - exactly one ItemTurtle (the turtle), and one or two other items.
  - An item that is not an upgrade (no registered upgrade for it) -> no recipe.
- Upgrades: each extra item needs a registered upgrade. Tool goes to left if left free; Peripheral goes to right if right free. If left is free and right is taken, a modem may take left and the old right moves left (exact rules in `TurtleUpgradeRecipe#a(inv)`).
- Fail when: left and right have the same upgrade id; an item cannot be placed (its slot is already taken by an existing upgrade of that side); no extra item.
- Recipe count `a()` = 3 (grid size).

## Container: `ContainerTurtle`

- Turtle inventory: 16 slots as a 4x4 grid. Slot item positions: x = 176 + col*18, y = 135 + row*18 (col 0..3, row 0..3), slot index = col + row*4.
- Player main inventory: 27 slots (indices 16..42 in the container), x = 8 + col*18, y = 135 + row*18 (rows 0..2), inventory index = col + row*9 + 9.
- Player hotbar: 9 slots, x = 8 + k*18, y = 193, inventory index k.
- Shift-click (`ContainerTurtle#b`): from a turtle slot (index < 16) -> player slots 16..51 (merge); from a player slot -> turtle slots 0..15 (merge). Move is applied only if the count changed (empty source slot cleared).
- Usable by player (`a(qx)`): `TileEntityTurtle#a_(player)`: squared distance to the turtle centre <= 64 (8 blocks), and the turtle is still in the world at its position.
- Terminal sync: packet type 51 with ints (window id, terminal x, terminal y, terminal z, selected slot), sent when position or selected slot changes or once after opening.
- Selected slot getter used by the GUI: `getSelectedSlot()`.

## GUI: `GuiTurtle` (client)

- Background texture: `/dan200/turtle/client/turtlegui.png`. Size 254 x 217 (`b` = 254, `c` = 217).
- Drawn at x = (screenWidth - 254) / 2, y = (screenHeight - 217) / 2, the full texture at (0, 0).
- Selected-slot highlight: texture region (0, 217) size 24 x 24, drawn at (x + 173 + col*18, y + 132 + row*18), col = slot % 4, row = slot / 4. Only when slot >= 0.
- Terminal: a `GuiTerminal` (NOT READ) at (x + 8, y + 8) with the computer's terminal; keyboard repeat on while open (off on close). Escape (key code 1) closes the GUI; other keys go to the terminal. Terminal is drawn in the background pass.
- No foreground text (`drawGuiContainerForegroundLayer` empty).
- Slot grid of the container matches the 4x4 at x 176..230, y 135..189; the player inventory is below at y 135..189 and the hotbar at y 193.

## Renderer: `TileEntityTurtleRenderer` (client)

- Model: `ModelTurtle` (NOT READ: its box shapes in pixels are not in this file). Rendered at scale 0.0625 (1/16 of a block = one pixel).
- Texture: `/dan200/turtle/client/turtle.png`; `/dan200/turtle/client/elf.png` when holiday is 3.
- Turtle transform: translate by (offset * direction) during animation, centre (0.5,0.5,0.5), rotate about Y by the render angle, back. Tool angle from `getToolRenderAngle`.
- Peripheral (`renderPeripheral`), per side:
  - translate (0, 0, 1/32).
  - Right side only: rotate 180 about the block centre (x 0.5, z 0.5).
  - translate (0.875, 0, 0), (0, 0, 0.5), rotate 270 about Y, translate (-0.5, 0, 0), rotate 270 about X, translate (0.5, 0, 0.5), scale 0.666.
  - Icon drawn as a 4-sided "block" with 2 px border inset (borderStep 0.125 = 2 px) and depth 0.1875 (3 px): four side quads (rotating 90 degrees each), then the top quad at y = depth. Texture region from the icon index in a 16x16 sheet of 256 px cells.
- Tool (`renderTool`), per side:
  - translate (0, 0.5, 0.5), rotate (tool angle + 90) about X, translate (0, -0.5, -0.5).
  - Left: translate x 0.875. Right: translate x 0.0625 (1 px).
  - translate (0, 0, 0.5), rotate 270 about Y, translate (-0.5, 0, 0).
  - 2D item sprite of thickness 0.0625 (1 px), region from the icon index (item sheet).
  - Tool pivot: the transform rotates about the line (y 0.5, z 0.5) by the tool angle, then moves to x 0.875 (left) or x 0.0625 (right). Final pixel placement is UNSURE beyond these numbers (the exact rotations compose in the order listed).
- Peripheral placement: the same numbers in the order listed above; the right side is the left-side transform after the 180 turn about the centre.
- Upgrade order: left first, then right (both drawn if present).
- Inventory render (`renderInventoryTurtle`): same, no tool angle, no turtle object (icons use null turtle).

## Not read

- TurtleSword, TurtleShovel, TurtleAxe, TurtleHoe (their damage and block rules; only TurtleTool is read).
- BlockTurtleExpanded, TileEntityTurtleExpanded (turtle expanded block and entity).
- ModelTurtle (model boxes), GuiTerminal, WirelessModemPeripheral, BlockComputerBase, ItemComputerBase, ItemComputer (HIGHEST_ALLOWED_ID value).
- CCTurtle config values (turtleBlockID, turtleUpgradedBlockID, turtlesNeedFuel default) and the client/server proxy implementations (getTurtleGUI, playItemSuckEffect, handleChangedTerminal).
- ComputerCraftProxyCommon.getHoliday (only the values 1, 2, 3 seen in code).
- RedPowerInterop item fields.
- The label-to-id store (getComputerLabelOnServer, label storage).

## UNSURE

- amq.ax (base recipe middle block, likely chest), amq.aB (workbench block, likely crafting table), up.o (iron, likely ingot), up.z/A/B/C/Q (vanilla tools), amq.C (dig-excluded block), material agi.f.
- Obfuscated calls: `r.b/c/d` offset tables; `world.O()` height; `isBlockReplaceable`; `getBlockDropped`; Forge harvest check; `wn.a().a(...)` crafting lookup; `getContainerItemStack`.
- Source bug: `CCTurtleProxyCommon#setEntityDropConsumer` calls `items.clear()` when `capturedDrops` is null (NullPointerException as written).
- Port ids: `computercraft:turtle_expanded` (guess from the snake_case rule; source name not read).
