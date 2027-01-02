# Assembly Line, part A: belts, manipulator, rejector, detector, sorter, power network, crate, turntable

Source: `assets/decompiled/AssemblyLine_v0.2.8.88` (Assembly Line 0.2.8, Minecraft 1.4.7, Voltz pack). Behaviour written in our own words. Obfuscated field names are mapped only where the source shows the role; anything else is marked unverified.

## Registration status (what exists in the game)

| Class | Status |
|---|---|
| `BlockConveyorBelt` + `TileEntityConveyorBelt` | Registered (`Conveyor Belt`). Only belt block. Every belt, all slants, uses `TileEntityConveyorBelt`. |
| `TileEntityElevatorBelt` | NEVER REGISTERED. No block creates it, nothing outside its own file names it. Dead code. Its `doBeltAction` and `conveyItemsVertical` are empty, so it would do nothing even if placed. |
| `TileEntityCoveredBelt` | NEVER REGISTERED. Empty subclass of the belt tile entity. No block creates it. Dead code. There are no covered-belt blocks or recipes. |
| `BlockBeltSorter` | NEVER REGISTERED. Class exists with a constructor only (no tile entity, no textures, no recipe). Not in `AssemblyLine.preInit`. |
| `TileEntityRoboticSorter` | NEVER REGISTERED. Has inventory and power code, but no block instantiates it (`BlockBeltSorter` has no `createNewTileEntity`). It has no recipe and no block, so the sorter is not in the game. |
| `BlockManipulator`, `BlockRejector`, `BlockDetector`, `BlockCrate`, `BlockTurntable` | Registered. |
| `BlockImprinter`, `BlockEncoder`, `BlockArmbot`, `BlockCraneController`, `BlockCraneFrame`, `BlockMulti` | Registered, outside this slice. |

Creative tab for all registered blocks here: `TabAssemblyLine.INSTANCE`. The tab's icon is the conveyor belt (`TabAssemblyLine.itemStack = new ItemStack(blockConveyorBelt)`).

Config keys used here (Forge config, file `UniversalElectricity/AssemblyLine.cfg`): block ids `Conveyor Belt` 3030, `Manipulator` 3031, `Crate` 3033, `Detector` 3035, `Rejector` 3036, `Turntable` 3042 (IDs only, not behaviour). Boolean `general.requirePower` default `true`. When `requirePower` is false, or when neither IC2 nor BasicComponents is loaded, `REQUIRE_NO_POWER` is true and every network machine runs unpowered. The no-IC2/no-UE case forces `REQUIRE_NO_POWER = true` even when the config says power is required.

Plan decision: port `requirePower` as a config key default `true`; the no-power fallback exists only when no power mod is present (we have Voltz, so the fallback is for the vanilla-recipe path only).

## Shared power network (TileEntityAssemblyNetwork, TIC2Runnable)

Applies to belts, manipulator, rejector, detector, crate-free machines.

- Each network machine requests `ElectricityPack(1.0 watt, voltage)` every 10 ticks. The `getVoltage()` value comes from Universal Electricity and is not in this slice: unverified.
- Tick, every 10 ticks: if the machine's stored watts >= 1.0, it subtracts 1.0 and sets its transfer range to the maximum (20). Otherwise its range is 0 and it recomputes the range from neighbours.
- Range recompute (`updatePowerTransferRange`): take the largest range of the 6 face neighbours that are network machines, then subtract 1 (floor 0). So power travels up to 20 machines away, losing 1 per hop.
- `isRunning()` = `REQUIRE_NO_POWER || range > 0 || stored watts > 1.0`. Each machine only acts while running.
- Power input: the network machines accept IC2 energy (sink). `demandsEnergy` = request in watts times the IC2 ratio. `injectEnergy` converts to watts and calls `onReceive`. Max safe input 32 (IC2 units). Universal Electricity wire connection is not used for belts: the belt registers its connector on the DOWN face only. Other network machines' sides are in their own tile classes (outside this slice).
- Belts add power sharing across their own line: a belt's range recompute also looks at the tile one block ahead and one block behind in its facing (and the tiles at y-1, y, y+1 in those cells). So a belt line is a power conductor in its facing direction, not just through its 6 faces.
- Redstone and power interplay: a belt stops moving (no push, no sound) when it is indirectly powered by redstone, regardless of power.

Plan: keep the same shape: one shared `assembly_network` power component in `crates/rekkit_core` with 1 watt per 10 ticks, range 20, -1 per hop, and a belt line rule (facing neighbours count as network neighbours). Use `rekkit_core` energy, not a local copy.

## Conveyor belt (BlockConveyorBelt, TileEntityConveyorBelt)

### Block and item form
- Name shown: `Conveyor Belt`. Block id name `conveyorBelt`.
- Stack size: 1 block per item, the standard block stack size (unverified: no explicit `setMaxStackSize`; the default for blocks is 64; treat as 64).
- Hardness, resistance, tool, light: not set in this class. The base class is the machine block (hardness, resistance and tool come from the parent machine block, outside this slice: unverified). Light: default 0.
- Material: `UniversalElectricity.machine`.
- Not a full cube: `isOpaqueCube` false, `renderAsNormalBlock` false.
- Creative tab: machines tab (TabAssemblyLine).

### Shape (collision and selection)
Units are blocks, origin at the cell corner.
- Flat belt (slant NONE): full footprint 1 x 0.3 x 1 (height 0 to 0.3).
- Slant UP or DOWN: full footprint, height 0 to 0.98 as one box for selection. Collision is a bottom box (height 0 to 0.3) plus a sloped top box that is a half-cell wedge of height 0.8 from the floor, sized by facing: on the UP slant the wedge covers the half of the cell from the high side (for facing +X the box spans x from 0.5 to 1; for -X x from 0 to 0.5; likewise for Z). The DOWN slant mirrors this: the wedge covers the low half. Wedge top at 0.8 above the floor.
- Slant TOP (the belt's top-slant lip): the selection box is height 0.68 to 0.98 on the whole cell, collision is that same box. So a TOP belt stands 0.68 high and the box is 0.3 thick.
- Block bounds for the selection on UP/DOWN: full cell.

### Model (ModelConveyorBelt, 128 x 128 texture)
The flat belt is built from these boxes (model pixels, 1 block = 16 px; origin at the top-level 24-unit ground):
- Main belt tread: 14 x 1 x 14 at (-7, 19, -7) (texture offset 0,0); long version 14 x 1 x 16 at (-7, 19, -8), offset 0,48 (used for end segments); 15-long variant at offset 0,84.
- Lower frame plate: 14 x 1 x 16 at (-7, 22, -8), offset 0,66; small plate 14 x 1 x 14 at (-7, 22, -7), offset 0,31.
- Front and back cross strips: 14 x 2 x 1 at (-7, 20, -8) and (-7, 20, 7), offset 0,16.
- Side rails: four 1 x 3 x 2 pieces at x=-8 (front -6 and middle -1, back 4) and x=7 (front -6, back 4, middle -1, and a 7 x 4 variant at offset 0,20): sides of the belt at y 21.
- Three rollers, each 14 x 2 x 2 at y 21 offset 0,26: at z=0 (middle), z=5 (back), z=-5 (front).
- Each belt frame is animated: the tread texture is one of 14 frames `belt/frameN.png` (N = 0..13).

The slanted model (ModelAngledBelt, 64-line shape) and the slant texture frames (`slantedbelt/frameN.png`, N = 0..23) are shown in the renderer. The angled model's box sizes are not in this slice: unverified (read the model if needed).

Inventory render: the belt is drawn with the flat model at 1.5 blocks up, rotated 180 degrees on Z, with frame0. Flat-face belt, no slant.

Plan: copy this exact box list for the flat belt; the angled and wedge boxes must be taken from the angled model when the port reaches it. Do not invent a cube.

### Placement, wrench, and slant cycling
- Placed with the facing of the player's yaw: the four horizontal facings (metadata values 2 to 5). The mapping from the nearest quarter turn: quarter 0 gives 3, 1 gives 4, 2 gives 2, 3 gives 5 (values are ForgeDirection ordinals).
- Wrench (normal click): rotates the horizontal facing. Cycle: 2 to 4, 4 to 3, 3 to 5, 5 to 2. Vertical facings are never set by the wrench.
- Sneak plus wrench: cycles the slant type. Order: NONE, UP, DOWN, TOP, then back to NONE. Slant is stored per tile (not metadata), saved as a byte. Slant changes send a packet to clients.
- Facing and slant are saved in NBT: `slant` (byte), `rotation` (facing metadata).

### Tick behaviour (every tick, only when running and not redstone-powered)
Per tile:
1. Power range is recomputed each tick, then the belt checks `isRunning()`.
2. Wheel animation: `wheelRotation` increases by 40 degrees per tick and wraps at 360. So a full revolution is 9 ticks. `animFrame` = floor(wheel fraction times 23) on slants (frames 0..23) or times 13 on flat belts (frames 0..13), clamped.
3. Sound: every 10 ticks, `assemblyline.conveyor` plays at the belt cell at volume 0.5 and pitch 0.7, but only when the belt has no belt on its -X and -Z neighbours (the start of a run). Sound file `conveyor.ogg` (SoundHandler).
4. The animation frame of a belt is copied from its neighbour belt in the same slant type (-X, then -Z) when present, so a line animates in phase.
5. Entities: any living entity or item inside the cell (1 x 1 x 1 at its own cell) is moved. Entities listed in `IgnoreList` are skipped; the list is pruned each tick to entities still in the cell.

Entity physics per tick (per belt cell the entity is in):
- Horizontal push: add 0.01 blocks/tick^2 in the facing direction (creatures: 0.05, i.e. five times). Horizontal speed is capped at 0.1 blocks/tick for items and other entities (1.0 for living entities, ten times). Only the axis the belt faces is kept; the perpendicular speed is zeroed.
- Centering on the belt for items (item entities only): a pull toward the belt's centre line of 0.1 times the offset, on the axis perpendicular to the facing.
- Lift: vertical velocity gets +0.0125 each tick for any entity in the cell (keeps items from sinking).
- UP slant: if vertical velocity is below 0.4, set +0.4 (a boost upward). This makes the rise.
- DOWN slant: if vertical velocity is above -0.1, set -0.1 (a push down).
- Item entities: age increments by 1 each tick (for despawn), and the pickup delay is set to 0 while a sneaking player stands within the 3 x 3 x 3 box, otherwise to 20 ticks. The item's no-clip is cleared (`E = false`). A fast-moving item on a belt is therefore never blocked from pickup by a sneaking player.
- Players: standing on a belt and not sneaking moves them at the living-entity speed above. The IgnoreList is the mechanism used by other machines (rejector, manipulator) to stop a belt grabbing an item they just threw: `IgnoreEntity(entity)`.

Plan: implement these numbers exactly; they are the belt's speed (0.1 blocks/tick item cap = 2 blocks/second; 1.0 blocks/tick living cap = 20 blocks/second). Mark the living-entity numbers as the original's and keep them.

### Recipes (belt, 10 per craft)
Standard recipes are not for the belt; the belt is in the three mod-set branches:
- Vanilla branch (no IC2, no BasicComponents): `III / WMW` with I = iron ingot (ore name `ingotIron`), W = an obfuscated item (plain name unverified: a wool-type block), M = an obfuscated item (plain name unverified). Output 10 belts.
- BasicComponents branch: `III / WMW` with I = `ingotSteel`, W = the same obfuscated item as vanilla (unverified), M = ore name `motor`. Output 10.
- IC2 branch: `III / WMW` with I = `ingotRefinedIron`, W = the same obfuscated item, M = the IC2 generator (`Items.getItem("generator")`). Output 10.
All three branches run only when their mod is present. If IC2 and BasicComponents are both present, both branches add a recipe (duplicate recipe, the original has no `else`).

## Manipulator (BlockManipulator, TileEntityManipulator)

### Block and item form
- Name shown: `Manipulator`. Block name `manipulator`. Block extends the imprintable machine base (accepts an imprint filter; sneak-right-click toggles a self-pulse flag, see below).
- Stack size: 1 block per item (unverified: default).
- Collision and selection: block bounds 0 to 0.29 in height, full footprint. Selection bounds for raycast: full cube.
- Not a full cube, not normal render. Renders with the block renderer (see model).
- Creative tab: machines tab.

### Recipes (manipulator, 2 per craft, shapeless)
- Vanilla: shapeless `[obfuscated item S, obfuscated item aT]` (plain names unverified; the source uses two obfuscated fields). Output 2.
- BasicComponents: shapeless `[obfuscated item S, basicCircuit]`. Output 2.
- IC2: shapeless `[obfuscated item S, electronicCircuit]`. Output 2.

### Model and render
- Block render type: the shared custom block renderer. Inventory: `ModelManipulator.render(0.0625F, true, 0)` with the texture `manipulator1.png`, translated (0.6, 1.5, 0.6), rotated 180 on Z and -90 on Y.
- Rendering the model boxes: `ModelManipulator` (184 lines) is not read in this slice: unverified box list.

### Modes, facing, and the 4-state wrench
- Facing: set by the placement yaw (4 horizontal), wrench cycles horizontal facings like the belt. (Rotatable via IRotatable.)
- Two modes, plus an inversion flag: `isOutput` (false = INPUT, true = OUTPUT) and the imprint's `inverted` flag.
- Sneak plus wrench cycles 4 states in this order: (input, normal), (input, inverted), (output, normal), (output, inverted), then back to (input, normal).
- Sneak plus right-click (no wrench): toggles the self-pulse flag (`selfpulse`, NBT). Only meaningful in output mode.
- Saved NBT: `isOutput`, `selfpulse`, plus the filter (imprint) and `inverted` from the filterable base.
- Packets: output and inversion changes are sent to clients.

### Behaviour, each tick (server only, when not disabled by redstone-disable flag and running)
Power and filter rules: the filter (an imprint item) decides which items match. With no filter, everything matches. With a filter, an item matches when it equals one of the filter's stored stacks; inversion flips the result. (Shared filter rule; see the Filterable section.)

INPUT mode (default):
- Every tick, every item entity in the manipulator's own cell (1 x 1 x 1) is tried, if it matches the filter.
- Target order: the block above, then the block below, then the block behind (the back face, opposite its facing). The item goes into the first target that can take it; any remainder is thrown out of the back face.
- Each target: a crate takes the stack through the crate insert rule (capacity limit, same type only); a chest-like inventory (double chest included) takes stacks into free or matching slots; a side-aware inventory takes through the slots allowed for that side; a generic inventory takes through all its slots. Multiblock tiles redirect to their main block.
- Only the first matching item per entity is handled, then the entity is removed (`setDead`).
- A back face that is the same manipulator facing the other way is skipped (prevents two manipulators feeding each other).

OUTPUT mode:
- Only moves items when redstone powers it (or self-pulse fires).
- Self-pulse: when enabled and `ticks % 10 == 0`, the powered flag is set true (a 10-tick pulse). Then the eject step runs and clears it.
- Eject (one item per tick while powered): takes ONE item (count set to 1) from the first source that has a matching item, in order: the block above, the block below, the block behind. Then it throws that item out the front face.
- Throw: spawns an item entity at the centre of the front cell, height 0.8 of that cell, velocity zero except vertical divided by 5, pickup delay 20 ticks.
- Eject is one item per tick: 20 items per second at most while powered.

Redstone: the manipulator is a redstone receptor. Power on sets `isRedstonePowered`, power off clears it. The input mode ignores redstone.

Power: the power requirement is the shared network rule (1 watt per 10 ticks). When `isRunning()` is false, nothing moves.

Plan decision (recorded for the ticket): keep one item per tick in output mode and one item per entity in input mode; keep the four-state wrench cycle.

### NBT and client
- Saved: filter, inverted, isOutput, selfpulse.
- Clients get the tile via packet on a 20-tick interval.

## Rejector (BlockRejector, TileEntityRejector)

### Block and item form
- Name shown: `Rejector`. Block name `rejector`. Imprintable machine base (filter, inversion, sneak-wrench inverts filter).
- Stack size: 1 block per item (unverified: default).
- Creative tab: machines tab.
- Not a full cube, renders with the block renderer (rejector piston model).

### Recipes (rejector, 1 per craft)
- Vanilla: `WPW / @R@` with @ = ore name `ingotIron`, R = an obfuscated item (plain name unverified), P = an obfuscated item (plain name unverified), C = an obfuscated item (plain name unverified), W = an obfuscated item (plain name unverified). Output 1.
- BasicComponents: `WPW / @R@` with @ = `ingotSteel`, C = `basicCircuit`, W = `copperWire`, R and P as vanilla. Output 1.
- IC2: `WPW / @R@` with @ = `ingotRefinedIron`, C = `electronicCircuit`, W = `insulatedCopperCableItem`, R and P as vanilla. Output 1.
(Note: in the vanilla and IC2 branches, `W` is the obfuscated item in the vanilla recipe and `insulatedCopperCableItem` in IC2; the vanilla recipe's `C` and `W` are both obfuscated.)

### Rejector behaviour (every 5 ticks, when running and not disabled)
- Looks at the one cell in front (its facing). Each item entity in that cell is checked against the filter.
- Matching items (the filter rule, which with no filter and not inverted matches nothing; with inversion and no filter matches everything) are thrown.
- Throw: the item gets horizontal velocity 0.1 blocks/tick in the facing direction (on the X or Z axis), vertical velocity +0.1 (lifts), and the perpendicular axis set to 0.1 in the facing's Z. `firePiston` is set true, a packet tells clients to animate the piston.
- The piston animation flag resets to false at the start of each 5-tick check, so the piston fires at most once per 5 ticks, when something is thrown.
- Living entities in the front cell are not thrown (only item entities).
- NBT: `piston` (firePiston). Saved with filter and inverted.

Plan decision: a rejector with no filter rejects nothing (matches the original); the filter UI must make that visible in the GUI or tooltip. Record in the ticket.

## Detector (BlockDetector, TileEntityDetector)

### Block and item form
- Name shown: `Detector`. Block name `detector`. Imprintable base.
- Texture index from config `Detector` 3035 (block id); render textures: texture cl (side), cl+1 (the output face / bottom), cl+2 (inverted side). Exact sprite indices come from `blocks.png` and are not in this slice: unverified.
- Recipes (detector, 1 per craft): vanilla `SES / SCS / S S` with S = ore `ingotIron`, C = an obfuscated item (plain name unverified), E = an obfuscated item (plain name unverified). BasicComponents: S = `ingotSteel`, C = `basicCircuit`. IC2: S = `ingotRefinedIron`, C = `electronicCircuit`.
- Creative tab: machines tab.

### Facing (placement and wrench)
- Placed at the nearest of the 6 directions from the player: pitch above 70 degrees gives UP (1); below -70 gives DOWN (0); otherwise the horizontal facing from the player yaw (the four horizontal directions: north, east, south, west).
- Wrench (normal click): sets the facing to the clicked face (`world.c(x, y, z, side)`). Sneak-wrench inverts the filter (filterable base).

### Behaviour (every 10 ticks, server)
- Scans one-cell area in front of the facing (the cell touching the face the detector points at), for item entities only.
- No filter: powers if any item is present.
- With filter: powers based on the filter rule applied to the items found (the code keeps only the last item checked, so with several items only the last one decides: a bug, see oddities).
- The detector stores a `powering` flag. When it changes it notifies its own cell and the cells above and around (the 3 x 3 area one block above) with the redstone update, and sends a packet.
- Output: powers the block on every side except the face it points at (`isPoweringTo(side)` = powering and side is not the facing's opposite). Indirect power is the same rule.
- Saved: `powering`, plus filter and inverted.

Plan: keep the power rule and the facing; fix the last-item bug (power if any item in the cell matches, which matches the intent). Record as a port decision.

## Filterable base (TileEntityFilterable)
- Holds one imprint filter item (ItemImprinter) and an `inverted` flag.
- Filter rule: `isFiltering(stack)`: if there is a filter and the stack is not null, check each stored stack in the imprint's filter list; a match returns `!inverted`. No match returns `inverted`. With no filter, returns `inverted`. (So: no filter and not inverted matches nothing; that is the rule the rejector uses.)
- Right-click with an imprint item held sets the filter (and takes one from the hand). Right-click with a filter set returns the filter to the player (drop). Sneak-wrench toggles inversion.

## Sorter (never registered)
- `BlockBeltSorter` and `TileEntityRoboticSorter` are NOT in the game. No recipe. No port work. If the port wants a sorter, it is a new design; the original's sorter behaviour in `TileEntityRoboticSorter` is a 10-watt sorter with 5 buttons and 4 belt sides and is not present in game. Record: do not ship a sorter.

## Crate (BlockCrate, TileEntityCrate, ItemBlockCrate, RenderCrate)

### Tiers and capacity
- Three tiers, stored as block metadata 0, 1, 2 (tier = metadata).
- Item names: all three are the item of `blockCrate` with metadata 0, 1, 2 (creative tab lists all three). Crate display name: `Crate`.
- Capacity (items of one type): tier 0 = 2048, tier 1 = 4096, tier 2 = 16384.
- Item form (`ItemBlockCrate`): max stack size 1 (`setMaxStackSize(1)`), so crates never stack in inventory. Each crate item stores its contents in its own NBT (`Item` = the stored stack, `Count` = amount). Tooltip: the contained item's name then `Amount: N`, or `Empty`.
- Creative tab lists all 3 tiers.

### Recipes (crate, always added, no branch)
- Tier 0: `TST / S S / TST` with S = ore `up.o` (plain name unverified; the source names it only by an obfuscated item field), T = an obfuscated item (plain name unverified). Output 1.
- Tier 1: `TST / SCS / TST` with C = tier 0 crate (`crate` metadata 0), S and T as tier 0. Output 1.
- Tier 2: `TST / SCS / TST` with C = tier 1 crate, S and T as tier 0. Output 1.
- The crate has no IC2 or BasicComponents variant. Both plain names of S and T are unverified: needed for the port (the crate recipe is always present, so an unknown ingredient is a blocker).

### Click and interaction rules (server side)
Left-click (hit the block, no sneak needed):
- Click pairs: a second left-click within 10 world ticks of the previous click counts as "all" mode.
- Normal left-click: ejects the stack of the stored item, amount = that item's own max stack size (e.g. 64).
- All mode (double-click within 10 ticks): ejects up to the tier capacity (2048/4096/16384), in one item entity stack (the item entity holds at most one stack; the code creates one entity with the amount, so the entity's stack may exceed 64: unverified how the game splits it).
- Sneak plus left-click (any mode): ejects 1 item.
- Eject creates an item entity at the player's position with pickup delay 0 (so the player picks it up instantly).

Right-click (on the crate, no wrench):
- Not sneaking: insert. Top face or any face: insert (side 1, or any side with hit Y above half, or not sneaking all count as insert).
- Sneaking: insert when the top face or the upper half of a side is hit; eject (the left-click eject rule) when the bottom face or lower half of a side is hit.
- Insert with a held item:
  - Held stack is stackable (`isStackable`): inserts the held stack into the crate (only if the crate is empty or the stored item matches). Up to the capacity; the overflow stays in the hand.
  - Held stack is a crate of this block: the held crate gives its contents to this crate (if same item and damage, or this crate is empty). The leftover stays in the held crate.
  - Non-stackable items (tools, etc.): insert fails.
- Insert all (double-click, all mode): if the crate has contents, inserts every player-inventory slot whose stack equals the stored item. Else uses the held item as the key and inserts all matching inventory slots (same item and damage). Stackable only.
- The pathfinder: if the insert fails on this crate, the crate searches all connected crates (six-face adjacency, chained through crate-to-crate contacts) and tries the insert on each. So a row of crates acts as one store for insertion.

Wrench on a crate: if it holds contents, the crate breaks, dropping the crate item with its contents and a random small offset; if empty, the wrench falls through to the default machine wrench behaviour (outside this slice: unverified).

Player effect: a crate item in the player's inventory (held or carried) applies a 5-tick potion effect each tick (potion id not resolved: unverified; effect is a slow-type effect in the original's naming). Amplifier 5 when the crate is full, else 0. Plan: skip the potion effect and record it as a gameplay quirk (the original's exact potion is unverified).

Capacity rule: insert stops at capacity. `putIn` returns the overflow.

### Tick behaviour
- Crates do not tick (`canUpdate` false). No power, no redstone.

### Render (RenderCrate, tile renderer)
- Contents show on each side that is open (the face has no solid block in front of it, for faces 2 to 5 horizontal): the contained item drawn as a 0.6 x scale icon at 0.9 height on that face, plus two lines of text: the item name at y - 0.35 and the amount at y - 0.15 (text scale 0.02, white `§f` colour). When empty, the name line reads `Empty` and no icon and no amount line.
- Lighting: the face uses the light of the cell in front of it.
- Hovered floating label (within 8 blocks, looking at the crate): name plus ` (amount)` above the crate at height y - 1, white.
- Block model: the crate uses the default machine block model (not a custom render) with textures from `blocks.png` (block sprite index from `texture` 0). The exact crate sprite and side sprite indices are unverified.

Plan: keep the 3-line text and icon on open faces (this is the crate's visible UI). Textures for the three tiers are not in this slice: unverified.

### Crate NBT
- `Items` list (slot 0 only), `Count` for the stored amount (kept outside the item for amounts over the stack size), tier as block metadata.

## Turntable (BlockTurntable)

### Block and item form
- Name shown: `Turntable`. Block name `turntable`. Machine base with `agi.F` material. Texture index 10 in `blocks.png`.
- Stack size: 1 block per item (unverified: default).
- Creative tab: machines tab.
- Face textures: the back face (opposite its facing) uses the base texture; the facing face uses base+1; the other four faces use base+2.

### Recipes (turntable, 1 per craft)
- Vanilla: `P / P` with P = an obfuscated item (plain name unverified).
- BasicComponents: `M / P` with M = ore `motor`, P as vanilla (plain name unverified).
- IC2: `M / P` with M = IC2 generator, P as vanilla.

### Placement
- Placed with a facing from the player: if the player is within 2 blocks horizontally and looking up or down steeply, the facing is UP or DOWN; otherwise the horizontal facing from the yaw (yaw quarter 0 gives south (2), 1 gives west (5), 2 gives north (3), 3 gives east (4)).
- On placement it schedules one update 20 world ticks later.

### Behaviour
- A neighbour change (or placement) schedules one update 20 ticks later.
- The scheduled update does nothing unless the turntable is indirectly powered by redstone.
- When powered: it finds the cell in front of its facing. If that tile is a rotatable machine (implements the rotatable interface: belts, manipulator, rejector, detector and any block that does), it advances that machine's facing by one step in the order DOWN, UP, NORTH, SOUTH, WEST, EAST, then back to DOWN. The facing is set and neighbours are updated. It plays `tile.piston.in` at volume 0.5 and pitch 0.6 to 0.75 at the turntable.
- One rotation per redstone-triggered update. A redstone pulse of N ticks rotates once (the neighbour-change schedule runs once per change).

Bugs noted under oddities: block-only rotatable targets throw and print "Failed to rotate"; a belt rotated to UP or DOWN stops moving (see oddities).

## Textures in this slice (what the port needs)

| File in the jar | Size | Used for |
|---|---|---|
| `assemblyline/textures/blocks.png` | not read (atlas) | Block sprites: crate (index 0 base, tiers by metadata), detector (base cl, cl+1, cl+2), turntable (index 10, 11, 12); machine base sprites. |
| `assemblyline/textures/belt/frame0.png` .. `frame13.png` | not read | Flat belt tread animation frames (14 frames). Frame 0 is used for the inventory icon. |
| `assemblyline/textures/slantedbelt/frame0.png` .. `frame23.png` | not read | Slanted belt tread animation frames (24 frames). |
| `assemblyline/textures/rejector.png` | not read | Rejector body and piston. |
| `assemblyline/textures/manipulator1.png` | not read | Manipulator body. |
| `assemblyline/textures/items.png` | not read | Item sprites (imprint, disk; the crate item uses the block sprite). |

Sizes and sprite-by-sprite meaning are unverified here because the images were not opened in this slice. The belt model uses 128 x 128 UV space; the blocks atlas is the shared 256-class sheet (unverified).

## Oddities and bugs (with port recommendations)

1. Elevator belt and covered belt are dead code. Never registered, no recipe, no block. Port: do not build them. If a covered or elevator belt is ever wanted, it is a new feature.
2. Robotic sorter and belt sorter are dead code. Port: do not build them; no recipe means no item in the original game.
3. `TileEntityElevatorBelt.isBellowABelt` uses `getBlockAt(x, y-1, z)` written as `(l, l-1, n)`: the y argument uses the x coordinate. Dead code, so no effect. Port: ignore.
4. Belt `updatePowerTransferRange` reads the tile in front and behind on all three Y levels (-1, 0, 1), so a belt powers its upper and lower neighbours too. Port: keep (the line power share is intended).
5. Belt wheel animation frame picks the slanted frame count (23) for slant belts but the flat count (13) for flat belts: 14 and 24 frames in the textures. Port: use 14 and 24 frames.
6. Belt sound check uses `-X` and `-Z` neighbours only: a sound plays at the start of a straight run, not in the middle. Port: keep.
7. Turntable rotates a belt through UP and DOWN facings. A belt facing UP or DOWN has no horizontal push, so it stops moving. Port recommendation: skip the vertical facings for belts (rotate horizontally only), record in the ticket.
8. Turntable, block-only rotatable target: `rotatable` is set from the block, but the code calls `getDirection()` on the tile entity, which is null, so it throws and prints "Failed to rotate". Port: rotate blocks too, do not reproduce the exception.
9. Detector only uses the last item in the cell when a filter is set (the loop overwrites `powerCheck`). Port: power when any item in the cell matches the filter (intent). Record in the ticket.
10. Detector scans only item entities. Living entities do not power it. Port: keep (intent is item detection).
11. Rejector with no filter and not inverted rejects nothing. The manipulator's input mode with no filter takes everything. Port: keep both; make the empty-filter state obvious in the GUI.
12. Manipulator output mode removes one item per tick while powered (20 per second). Port: keep.
13. Manipulator input mode takes each matching item entity's whole stack and tries to place it; any remainder is thrown from the back face. Port: keep.
14. Crate double-click all mode ejects up to tier capacity in one entity. The item entity's stack can exceed the item's max stack size; the game may split it. Port: split the eject into max-stack-size entities so the stack size rule holds (record).
15. Crate potion effect on carried crates uses an unresolved potion and an amplifier of 5 when full. Port: drop it (gameplay quirk; record).
16. Crate wrench drops the crate with its contents and removes the block. Port: keep (contents must not be lost; the item carries the NBT).
17. Crate pathfinder links all connected crates through a six-face search with no depth cap. Port: keep the search but cap depth (record).
18. Power: a machine with no power mod present sets `REQUIRE_NO_POWER` true for everything, including when the config says power is required. Port: our config key `requirePower` (default true) must not be overridden by the recipe branch.
19. Recipes for the belt, rejector, turntable and manipulator exist in each of three branches, and two branches can both run when IC2 and BasicComponents are both loaded (duplicate recipes). Port: one recipe set per branch in our core, not duplicates.
20. Unverified: all obfuscated ingredient plain names (crate `S`/`T`, belt `W`/`M`, rejector `R`/`P`/`C`/`W`, detector `C`/`E`, turntable `P`, manipulator `S`/`aT`). Port: resolve from the item and block definitions before writing the recipes; never guess.
21. Unverified: block hardness, resistance and tool for every block in this slice (inherited from the machine base class, outside this slice).
22. Unverified: the voltage returned by `getVoltage()` for the network machines (Universal Electricity), so the watt-to-volt conversion is not confirmed.
23. Unverified: the angled-belt model boxes (`ModelAngledBelt`), the manipulator box list (`ModelManipulator`), the rejector piston boxes (`ModelRejectorPiston`), and the detector model (`RenderDetector`). Read those when the port reaches the models.
