# AE2 Stuff (rv3-0.5.1.9, MC 1.7.10) - part A: Pattern Encoder, Crystal Growth Chamber, Advanced Inscriber

Source: `assets/decompiled/ae2stuff-rv3-0.5.1.9-mc1.7.10` (Scala decompile, read via java-show) and `assets/ae2stuff/config/tuning.cfg` of the jar `assets/agrarian/mods/ae2stuff-rv3-0.5.1.9-mc1.7.10.jar`. Second pass done: items that were "unverified" are closed below or listed under "Still unverified".

## Shared facts

- All three machines are AE2 grid tiles (power from the AE2 network through a grid node, sleep when idle) with a `Machine` definition (tuning read from `Machines.<Name>`) and a rotatable facing (6 facings).
- Upgrades: the grower and inscriber take Speed cards only (`UpgradeInventory` with Set(SPEED)). The encoder has no upgrades.
- Tuning file (`assets/ae2stuff/config/tuning.cfg`, section `Machines`), confirmed:
  - Encoder: `Enabled = Y`, `IdlePower = 1` (AE/t). No buffer key.
  - Grower: `Enabled = Y`, `IdlePower = 0`, `CycleTicks = 1`, `CyclePower = 100`, `PowerCapacity = 10000`.
  - Inscriber: `Enabled = Y`, `IdlePower = 0`, `CyclePower = 1000`, `PowerCapacity = 5000`, `CycleTicks = 100`.

## Pattern Encoder (`machines.encoder`)

Block/Tile: `BlockEncoder`, `TileEncoder` (grid tile, persistent inventory, sided inventory, rotatable, keeps data on break/place). Tile has 12 slots: recipe 0-8 (3x3), result 9, pattern input 10, encoded output 11.

- Purpose: a 3x3 crafting recipe goes in; an AE2 encoded pattern comes out.
- Recipe (recipes.cfg): shapeless, crafting table + illuminated panel (ore dict `itemIlluminatedPanel`) + AE2 calculation processor, result `B:ae2stuff:Encoder`.
- GUI: 176 x 166, `textures/gui/encoder.png`. Title = block name at (8,6), dark gray. Player inventory label at (8, height-96+3). Player inventory bound at (8, 84), hotbar at y = 142 (not 94/152 as first written).
- Slot positions (from `ContainerEncoder`, verified):
  - 3x3 recipe ghost slots (`SlotFakeCrafting`): x = 10 + col*18, y = 17 + row*18 (col 0-2, row 0-2). Each change calls `updateRecipe`.
  - result ghost slot (`SlotFakeCraftingResult`): (104, 35). Not takeable as a real item; it is set only by `updateRecipe`.
  - pattern input (`SlotValidating`, accepts only a blank AE2 pattern): (143, 17).
  - encoded pattern output (`SlotFakeEncodedPattern`): (143, 53).
- `updateRecipe`: builds a 3x3 crafting copy of the recipe slots and looks up the vanilla crafting result (`CraftingManager`). It writes that stack into the result slot (no network needed for this).
- Encode rule (`TileEncoder.encodePattern`, runs on every server-side markDirty, so the encoded slot is refreshed live): writes an encoded pattern only when ALL hold:
  1. the result slot is non-empty,
  2. at least one of the 9 recipe slots is non-empty,
  3. the pattern input slot holds a stack (it must be a blank pattern; the slot accepts only blank patterns).
  Otherwise the encoded output slot is set to empty.
  The encoded stack's NBT: `in` = list of the 9 recipe stacks (one full item NBT each, empty ones as empty compounds), `out` = list with the result stack. A third key (`crafting` flag) is written; its value and exact shape: partly read (not confirmed line by line).
  The blank pattern is not consumed inside `encodePattern`. Consumption happens when the player takes the encoded output: still unverified.
- Container click rules (`ContainerEncoder.func_75144_a` and `func_82846_b`):
  - Cursor holds an encoded pattern and the player clicks the pattern input slot: if it is empty, the slot gets a blank pattern with the cursor's count and the cursor is emptied. If not empty and the total fits the max stack, the count is added. Otherwise the click falls through to the normal click.
  - Shift-click on an encoded pattern in the player's inventory: same rule into the pattern input slot (it turns the pattern back into blank patterns). It does NOT move items into the recipe grid.
  - (The earlier note saying shift-click fills the recipe grid from the network was wrong.)
- Idle/no network: `ContainerEncoder.func_75142_b` (detect changes) on the server, when the grid node is not active, CLOSES the player's GUI (calls `closeScreen`). It does not clear the result slot. Encoding therefore works only while the node is online.
- Wildcard handling (`findMatchingRecipeStack`): a stack with damage 32767 is expanded to its subtypes before matching. The second comparison in the condition compares the item's max damage with its damage; the exact intent is still unverified. Port: treat a 32767 ingredient as "any subtype" and record the rule.
- NEI transfer (`EncoderOverlayHandler.overlayRecipe`, verified in shape):
  - Takes the displayed recipe's ingredient positions. Each position maps to a grid cell: col = (relx - 25) / 18, row = (rely - 6) / 18 (so the 3x3 grid's cells in NEI coordinates).
  - For each non-empty ingredient, the first candidate item that is not null is copied with count 1 into the NBT data, keyed by the grid index, and the data is sent to the server as a set-recipe message.
  - The result is not sent by NEI; the server recomputes it with `updateRecipe`.
  - The shift flag is passed in; in the code read it did not change which stacks are sent. Unverified whether it matters.
- Saved data: the recipe grid, result, pattern input and encoded output inventory, the rotation, and the grid node.
- Sides: AE2 grid connection on all faces; no pipe sides.
- Blocks: `top_on.png` / `top_off.png` (top, toggles with active state), `side.png`.

## Crystal Growth Chamber (`machines.grower`)

Block/Tile: `BlockGrower`, `TileGrower` (grid tile, powered tile, sleepable, keeps data).

- Recipe (recipes.cfg, shaped): row1 G H G / row2 G T G / row3 G C G, G = `B:appliedenergistics2:"tile.BlockQuartzGrowthAccelerator"`, H = vanilla hopper, T = vanilla chest, C = AE2 transparent glass cable (`C:cableGlass/Transparent`). Result `B:ae2stuff:Grower`.
- Power model (`MachineGrower`, tuning): `CyclePower = 100` per cycle, `CycleTicks = 1`, `PowerCapacity = 10000`, `IdlePower = 0`. Internal buffer `powerStored`.
- GUI: `textures/gui/grower.png` (ae2stuff). Container/GUI size 211 x 166; 246 x 166 when the tile has a toolbox.
  - Title at (8,6) dark gray. Player inventory label at (8, height-96+3).
  - Upgrade panel: texture `appliedenergistics2:textures/guis/inscriber.png` sub-rect (179, 0, 32, 68), drawn at the GUI's upgrade rect (179, 0, 32, 68).
  - Toolbox panel (only when the tile has a toolbox): same AE2 sheet, sub-rect (178, 86, 68, 68), drawn at GUI rect (178, 86, 68, 68).
- Slots (verified from `ContainerGrower`):
  - Crystal (seed/fluix) inventory: 27 slots, 3 rows of 9: x = 8 + col*18, y = 17 + row*18 (`SlotValidating`).
  - Upgrade slots: x = 187, y = 8 + i*18 for i < the upgrade inventory size (size not confirmed in this pass; the upgrade inventory's constructor was not matched).
  - Toolbox anchor: (186, 113) (the AE2 upgradeable helper's button anchor; not the card area).
  - Player inventory at (8, 84), hotbar at (8, 142).

### Tick (`TileGrower`, server, verified)

Runs each server tick when the world time is a multiple of `CycleTicks` (1 in config, so every tick) and the tile is awake. Let S = 1 + Speed cards.

1. `needPower = CyclePower * S`. If `powerStored >= needPower`, the work runs; otherwise nothing happens this tick.
2. Growth: for every inventory slot holding an `IGrowableCrystal` (the AE2 crystal seed item), call its `triggerGrowth` S times in a row on that stack and write the result back to the slot. Marks work done.
3. Fluix branch: for every slot holding a charged certus quartz (AE2 material `certusQuartzCrystalCharged`):
   - needs one redstone dust (vanilla `redstone`) and one nether quartz (vanilla `quartz`) somewhere in the inventory;
   - needs a fluix slot: an empty slot, or a fluix crystal stack with count <= max - 2;
   - one step consumes 1 charged certus, 1 redstone, 1 nether quartz and adds 2 fluix crystals (`addStackToSlots`, 2 of AE2 fluix crystal material). Marks work done.
   - Each slot is handled once per tick (it loops over all matching certus stacks).
4. If any work was done: `powerStored -= needPower`. If not: the tile goes to sleep. Then `requestPowerIfNeeded` (asks the grid for power when below capacity).

So the power per cycle is `100 * S` AE, drawn only on ticks that do work. Time per growth call is one tick per cycle (CycleTicks = 1). Growth multiplier per cycle is S calls per seed stack, so speed cards buy growth speed and power cost linearly.

- Power flow: inject and extract allowed (`PoweredTile` default), `isAEPublicPowerStorage` = false.
- Saved data: inventory, upgrade inventory, `powerStored`, the grid node.
- Blocks: `main_on.png` (animated, has `.mcmeta`), `main_off.png`.

## Advanced Inscriber (`machines.inscriber`)

Block/Tile: `BlockInscriber`, `TileInscriber` (grid tile, powered tile, sleepable, keeps data). Tile has top, middle and bottom input slots, one output slot, 5 upgrade slots.

- Recipe (recipes.cfg, shaped): row1 I H I / row2 P S P / row3 I H I, I = ore dict `ingotIron`, H = vanilla hopper, P = AE2 engineering processor (material `engProcessor`), S = AE2 inscriber block (`B:appliedenergistics2:"tile.BlockInscriber"`). Result `B:ae2stuff:Inscriber`.
- GUI size: 211 x 176 without toolbox, 246 x 176 with toolbox (the earlier 176 x 166 was wrong). Title = `tile.ae2stuff.Inscriber.name` at (8,6), dark gray.
- GUI textures (AE2's own sheets, not the mod's): background `appliedenergistics2:textures/guis/inscriber.png` sub-rect (0, 0, 176, 176); progress bar sprite from the same sheet at (135, 177, 6, 18); upgrade panel `appliedenergistics2:textures/guis/mac.png` sub-rect (179, 0, 32, 104) at GUI rect (179, 0, 32, 104); toolbox panel from inscriber.png (178, 105, 68, 68) at GUI rect (178, 105, 68, 68).
- Slots (verified):
  - top input: (45, 16)
  - middle input: (63, 39)
  - bottom input: (45, 62)
  - output: (113, 40)
  - upgrade slots: 5 slots (not 3), x = 187, y = 8 + i*18 for i = 0..4.
  - lock toggles (`WidgetSlotLock`, 8 x 8): top at (34, 20), bottom at (34, 66).
  - player inventory at (8, 94), hotbar at (8, 152).
- Progress widget: `WidgetFillDataSlot` bound to `progress()`, tooltip shows the percent with "%.0f".

### Speed cards and timing (verified)

- Per tick, while a recipe is in progress: `progressPerTick = (1 / CycleTicks) * (1 + Speed)`.
- Power needed that tick: `CyclePower * progressPerTick`. If the store can pay it, progress advances; otherwise the tile sleeps.
- Each full cycle therefore costs `CyclePower` = 1000 AE in total, whatever the speed. Ticks per craft = 100 / (1 + Speed): 100 at no cards (5 s), 50 with one speed card, 33.3 with two, and so on.
- When progress reaches 1: the output stack is added to the output slot (same item and count + output <= max, or a new stack if the output is empty), progress resets to 0, the output cache is cleared, and the tile sleeps until the next start.

### What stays in the input slots (verified)

- Start of a craft (not working, a recipe matches): progress = 0, the recipe output is cached, and the middle input loses 1.
- If the recipe's process type is Press, the top and bottom inputs also lose 1 each.
- For all other process types, the top and bottom inputs stay in their slots (they are not consumed). Port must keep this.
- Locks: the top and bottom input lock flags default to true on a new tile (`topLocked`, `bottomLocked`).

- Saved data: three input slots, output, progress, locks, power store, upgrades, grid node.
- Blocks: `side_on.png` (animated, `.mcmeta`), `side_off.png`, `top.png`.

## Textures (jar paths)

| File | Size (bytes, approx) | Shows |
|---|---|---|
| assets/ae2stuff/textures/blocks/encoder/top_on.png | 743 | Encoder top face, active state |
| assets/ae2stuff/textures/blocks/encoder/top_off.png | 505 | Encoder top face, idle |
| assets/ae2stuff/textures/blocks/encoder/side.png | 157 | Encoder side face |
| assets/ae2stuff/textures/blocks/grower/main_on.png (+ .mcmeta) | 2923 | Growth chamber face, active, animated |
| assets/ae2stuff/textures/blocks/grower/main_off.png | 905 | Growth chamber face, idle |
| assets/ae2stuff/textures/blocks/inscriber/side_on.png (+ .mcmeta) | 791 | Inscriber side, active, animated |
| assets/ae2stuff/textures/blocks/inscriber/side_off.png | 298 | Inscriber side, idle |
| assets/ae2stuff/textures/blocks/inscriber/top.png | 157 | Inscriber top |
| assets/ae2stuff/textures/blocks/icons/lock/on.png | 171 | Slot lock icon, locked |
| assets/ae2stuff/textures/blocks/icons/lock/off.png | 209 | Slot lock icon, unlocked |
| assets/ae2stuff/textures/gui/encoder.png | 1226 | Encoder GUI, 176 x 166 |
| assets/ae2stuff/textures/gui/grower.png | 1078 | Growth chamber GUI, 211 x 166 (246 x 166 with toolbox) |

GUI texture files used by the code but NOT in the mod's jar: `appliedenergistics2:textures/guis/inscriber.png` (inscriber background, progress, grower's upgrade/toolbox panels) and `appliedenergistics2:textures/guis/mac.png` (5-slot upgrade panel). The port must not copy them; it draws its own panel art at the same sub-rect sizes.

Sizes are compressed PNG sizes in the zip listing, not pixel sizes. Pixel sizes of the mod's own PNGs: unverified.

## Oddities and bugs

1. Grower CycleTicks = 1 with CyclePower = 100: the grower draws AE every tick that it has work. The 10000 buffer runs out fast without a steady source. Port: keep the values.
2. Grower fluix branch consumes 1 certus + 1 redstone + 1 nether quartz for 2 fluix (verified). Port: keep the 2-for-1 yield.
3. Inscriber recipe ingredient "P = engProcessor" is a material name, not an item id; the port resolves it through its material table.
4. Inscriber: Press-type recipes consume the top and bottom inputs; others do not. Port: keep, and note it in the ticket.
5. Encoder: the GUI closes when the grid node is offline (verified). Encoding works only while on a live network. Keep.
6. Inscriber's upgrade inventory has 5 slots, not 3 as first written.
7. Scala `bitmap$0` / lazy fields in the tiles are decompiler artifacts; ignore.

## Still unverified

- Encoder: the exact `crafting` flag value; whether taking the encoded output consumes the blank pattern; wildcard condition intent; the shift flag in NEI.
- Grower: upgrade inventory size (constructor not matched in this pass).
- Inscriber: the power subtraction line after `powerNeeded` (progress is confirmed; the store decrement was not read line by line).
- Mod textures' pixel sizes.
