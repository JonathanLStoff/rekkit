# OpenBlocks, part redstone (group `redstone`)

Four blocks, each with one block entity (`TileEntity*`), no items and no entities. The big button has the only screen. Java read from OpenBlocks 1.7.10-1.6 (`assets/decompiled/OpenBlocks-1.7.10-1.6`). Vanilla fields (`Blocks.field_...`, `Material.field_...`) are the obfuscated ids as written in the Java; their 1.7.10 names come from `planning/mods/openblocks.names.md`.

Shared by the four: no block has an item of its own (the default block item), each is `TESR_ONLY` in the original (drawn by its block entity, the block model is empty), the block entity syncs to clients, and each sends neighbour updates when its redstone state changes. Sounds are `openblocks:*` names (`target.open`, `target.close`, `beartrap.open`, `beartrap.close`) or the vanilla `random.click`.

## Blocks

### bigbutton

Class `openblocks.common.block.BlockBigButton` (registered `bigbutton`, tile entity `TileEntityBigButton`). Material `circuits` (`Material.field_151594_q`).

- Placement: `SURFACE`, rotation `FOUR_DIRECTIONS`. It can go on a wall only where the neighbour on `blockDirection.north()` is solid (`isNeighborBlockSolid`). Not opaque, not a normal cube (`func_149662_c`, `func_149686_d` false).
- Shape: outline 1/16 in from each side in x and y (0.0625 to 0.9375). Depth from the wall: 0.125 when raised, 0.0625 when pressed. Item-render box 0.4 to 0.525 deep (`func_149683_g`). Rotated by the block's orientation.
- Sides: no energy, items or fluids in or out. Its one inventory slot holds the hold time: `getTickTime()` = the slot's stack count, or 1 when the slot is empty.
- Redstone out: weak power 15 on every side while pressed (`func_149709_b`); strong power 15 only on the side the button is attached to (`func_149748_c`, the side equal to `getOrientation().north()`). 0 when raised.
- Press: right-click (not sneaking) on the server sets `active`, sets `tickCounter = getTickTime()`, plays `random.click` at volume 0.3, pitch 0.6, syncs. Sneak + right-click opens the screen (`openGui`).
- Tick: while `tickCounter > 0` it counts down; at 0 it turns `active` off, plays `random.click` at 0.3 and pitch 0.5, and syncs. `canOpenGui` returns false, so the screen only opens through sneak.
- Input runs out: the slot empties, the hold falls back to 1 tick. Output full and store full: none (no store).
- Recipe (`Config.java` 469): `bb / bb`, b = `stone_button` (`Blocks.field_150430_aB`, shaped, so any variant of it). 4 of them, output 1 (the Java gives no count).
- Bug to fix (policy: never preserve): a slot whose count is 0 (non-null empty stack) gives a hold of 0 ticks, so the button stays pressed until the next press. The port holds at least 1 tick.

### bigbutton screen

`openblocks.client.gui.GuiBigButton` (size 176 by 142, texture `openblocks.gui.bigbutton`) with `openblocks.common.container.ContainerBigButton`: one slot at (80, 23) (`addInventoryGrid(80, 23, 1)`), player inventory at y 60 (`addPlayerInventorySlots(60)`). The slot is the one inventory of `TileEntityInventory(this, "bigbutton", true, 1)`: `true` means the name `bigbutton` is a lang key (`isInvNameLocalized`), and the helper lets a player use it while within 8 blocks (squared distance 64) of the block entity. Breaking the block drops the slot's stack (OpenBlock). Its stack count, not its item, sets the hold time.

### target

Class `openblocks.common.block.BlockTarget` (registered `target`, tile entity `TileEntityTarget`). Material `rock` (`Material.field_151576_e`). Light 0.3 (`func_149715_a`).

- Placement: `canPlaceBlockOnSide` = on top of a solid block. Surface direction DOWN. Rotation `FOUR_DIRECTIONS`. Renders by its block entity (`TESR_ONLY`).
- Shape: enabled (powered): the board, a 1 by 1 by 0.1 plate on the `south()` side of its orientation, flush to the face (`func_149719_a`). Disabled (unpowered): a flat 1 by 0.1 by 1 plate on the floor (`func_149676_a(0,0,0, 1,0.1,1)`). The collision check (`func_149633_g`, `func_149668_a`) uses the same shape.
- Enable: follows redstone. `updateRedstone` on neighbour change and on add: when the block is powered (`isBlockIndirectlyGettingPowered`) and not enabled, enable and `dropArrowsAsItems`; the reverse when unpowered. Enabled = powered. Sound `openblocks:target.open` / `openblocks:target.close` at volume 0.5, pitch 1.0. The board's model rotates: upright (0 degrees) when enabled, -90 degrees when disabled (`getTargetRotation`).
- Arrow hit: an `EntityArrow` in the board's box (`func_149670_a`, server only) counts only on its second collision in a row (the first records the arrow's id in `lastEntityHit` and returns). Then `onTargetHit`: when enabled, the bullseye is the centre of the board (x + 0.5 + 0.5 times the south offset; y + 0.55 + 0.45 times the south offset in y; z likewise); strength = 15 - min(15, max(0, (int)(distance * 32))). Distance 0 gives 15; 0.47 blocks or more gives 0.
- Strength out: `func_149709_b` and `func_149748_c` both return the strength (weak and strong). The strength stays 10 ticks after a hit (`tickCounter = 10`, neighbours updated), then goes back to 0.
- Prediction: each server tick, for each target, all projectiles in a 20 by 20 by 20 box around it (`EXTRA_PROJECTILE_CLASSES`, filtered by `PROJECTILE_SELECTOR`) that the ray from their position hits the board are sent to `onTargetHit`. The Flans Mod bullet class is loaded with `SafeClassLoad` (`com.flansmod.common.guns.EntityBullet`); Flans is not ported, so the set stays empty.
- Arrows on a close (power drops or rises): `dropArrowsAsItems` runs a fake player over the arrows in a 1.1 box around the block: each arrow collides with it (so the player collects it), and all of the fake player's stacks drop at the block. An arrow whose collision throws drops as an arrow item (`Items.field_151032_g`, count = the failures). The collision is the fake player's pickup; the port uses the fake-player hook (`fake_player`).
- Input runs out (power drops): enabled goes false at once; strength is kept until its 10 ticks run out. Output full and store full: none.
- Recipe (`Config.java` 418): `www / www / s s`, w = wool of any colour (`Blocks.field_150325_L`, shaped: tag `minecraft:wool`), s = `c:rods/wooden`. 6 wool, 2 sticks.
- Bug to fix (policy: desync): `lastEntityHit` is one field of the one `BlockTarget` shared by every target in the world, so an arrow counted on one target counts on the next. The port keeps the last hit per block position and entity, and keeps the two-collision rule.

### beartrap

Class `openblocks.common.block.BlockBearTrap` (registered `beartrap`, tile entity `TileEntityBearTrap`). Material `rock` (`Material.field_151576_e`). Not opaque, not a normal cube.

- Placement: `canPlaceBlockOnSide` = on top of a solid block; surface DOWN; rotation `TWO_DIRECTIONS`; `TESR_ONLY`.
- Shape: outline 0.1 to 0.9 in x and z, 0 to 0.4 high (`func_149719_a`). Collision box (`func_149668_a`): the whole top, 1 by 0.1 by 1 (y 0 to 0.1), so a mob walks onto it.
- Closing: `onEntityCollidedWithBlock` (`func_149670_a`) calls `TileEntityBearTrap.onEntityCollided`: an `EntityCreature` (mobs only; players and other entities pass) closes the trap if it is not locked, not shut already, and `tickSinceOpened > 15` (OPENING_ANIMATION_TIME). Closing records the mob's UUID in `trappedEntity`, sets `isShut`, plays `openblocks:beartrap.close` (volume 0.5, pitch 1.0) and notifies neighbours.
- Holding: every server tick the trapped mob (found by UUID; the cache is kept until the UUID changes) is pinned to (x + 0.5, y, z + 0.5) with fall distance and velocity zeroed (`immobilizeEntity`, the move fields are set to the same spot). If the mob is gone (dead, or not in the loaded entity list) the trap opens. The loaded-list scan runs only when the cache misses.
- Opening: right-click on the trap opens it (`open`: clears `trappedEntity`, sets not shut, plays `openblocks:beartrap.open` at 0.5, 1.0, notifies). Redstone power locks it open: `updateRedstone` on neighbour change and on add sets `isLocked` to the power state and opens the trap when powered. A locked trap does not close.
- Comparator out: `hasComparatorInputOverride` true; level = 1 + the trapped mob's `field_70168_am` ordinal (its creature attribute; the field's name is not checked), or 0 when empty. No redstone power out.
- Jaw animation (`ModelBearTrap.renderAll(shut, ticksSinceOpened)`): the jaws sit at 1.4 radians when shut; while open they go to `max(0, 1.4 - ticks / 15)`, so they open over 15 ticks. In the inventory they draw open (`renderAll(false, 15)`). `ticksSinceOpened` counts up every tick and resets when the flags change to open on the client (sync listener).
- Sync: the server syncs the block entity every tick (`sync()` in `func_145845_h`; whether it sends only changes is not checked).
- Input runs out: none (the trap is an event, not a store). Output full and store full: none.
- Recipe (`Config.java` 438): `fif / fif / fif`, f = `iron_bars` (`Blocks.field_150411_aY`), i = `c:ingots/iron`. 6 f, 3 iron ingots.

### village_highlighter

Class `openblocks.common.block.BlockVillageHighlighter` (registered `village_highlighter`, tile entity `TileEntityVillageHighlighter`, which extends `SyncedTileEntity` only and has no redstone input). Material `rock` (`Material.field_151576_e`).

- Placement: rotation `FOUR_DIRECTIONS`; default placement (not overridden); `TESR_ONLY`. Not opaque.
- Redstone out: `getSignalStrength` = 15 when a village it stands in can breed (`canVillagersBreed`: villagers < 0.35 times the doors), else 0; weak and strong (`func_149709_b`, `func_149748_c`). No input from redstone: the block only reads the world.
- Village scan: every 10 server ticks (`getTicks % 10 == 0`) it looks at each village in the world's village list (`field_72982_D`) that contains its position (`func_75570_a`, the containment test; name not checked). For each, 7 values are stored: the village radius (`func_75568_b`), its centre x, y, z relative to the block, its door count (`func_75567_c`), its villager count (`func_75562_e`), and `System.identityHashCode(village)`. The values sync to clients every 10 ticks (`SyncableIntArray`, `sync()` each scan).
- Block update: when `canVillagersBreed` changes, the block's neighbours update (`func_147459_d`), so comparators and wires next to it follow.
- Render (client, `TileEntityVillageHighlighterRenderer`): only while the block is powered (`isPowered`). For each village in the data: a sphere of 1500 points at the village radius (point size 4, line width 10) in the colour `identityHashCode % 16777215` (its RGB), and a box 16 by 6 by 16 (x and z -8 to 8, y -3 to 3) at the village centre drawn as three line loops (floor, ceiling, and the vertical edges). The block itself draws `ModelVillage`: main 16 by 14 by 14 at y 2, step 4 by 1 by 2 at (0, 15, -8), roof 12 by 2 by 10 at y 0; texture `openblocks:textures/models/village.png`, 128 by 64.
- View distance 65536 (squared, so 256 blocks); the render box grows 200 blocks each way (`getRenderBoundingBox`).
- Input runs out and output full: none. Store full: the village list holds all villages it stands in (no cap).
- Recipe (`Config.java` 496): `www / wew / ccc`, w = `minecraft:planks` (any planks), e = `minecraft:emerald` (`gemEmerald`, the emerald item `field_151166_bC`), c = `c:cobblestones`. 5 planks, 1 emerald, 3 cobblestone.
- Not ported: `AdapterVillageHighlighter` (ComputerCraft peripheral; left out with `integration`).
- Notes: the colour from `identityHashCode` changes between runs, so the port colours by the village's position (not a crash, a stability change, not a bug fix the policy asks for).
- Gap: the engine gives only whether a point is in a village (`level_is_village`); it does not give a village's centre, radius, door or villager count. See the open questions.

## Hooks needed (checked with `make hook-find`)

- Redstone out, strong and weak: `block_signal` (block part, server listen), `analog_output` and `has_analog_output` (comparators, block part, server collect). Redstone in: `level_direct_signal_to`, `level_signal` (host), `is_signal_source`.
- Neighbour update: `level_update_neighbors` (host). Tick for block entities: `block_entity_tick` (server listen), `block_entity_ticks`.
- Arrow and mob collision with a block: `entity_inside` (block part, both collect). Projectile positions: `level_entities_in`, `level_ray_trace_entities` (host).
- Pin a mob: `entity_position` (read), `entity_set_velocity` (write), `entity_move_by` and `entity_move_self` (offset moves, host). No absolute teleport-in-place write was found (see open questions).
- Fake player for arrow pickup: `fake_player` (host). Drop items: `level_item_entities` (read); spawn is the host's item drop.
- Use: `use_without_item` (block part, server replace); `use_item_on_block` (cancel). Sneak check: `Player` state is read by the host (not searched).
- Sounds: `level_play_sound` (host). Block-entity draw: `block_entity_submit` (client listen), `block_entity_render_bounding_box`, `block_entity_view_distance` (answers 256 blocks), `model_part` and `kept_model` (`BlockEntityDrawContext`) for the bear trap jaws and the target board.
- Screen: `menu_slot_changed` (menu part), `screen_slot`, `open_menu`, `player_open_mod_menu`, `block_entity_set_changed`, `contents_changed`.
- Village: `level_is_village` (host, boolean only).
- Sync to clients: `block_entity_sync` (host).

## Open questions

1. Village records: no hook gives a village's centre, radius, doors or villagers (only `level_is_village`). Filed as `horizon: village records`. The highlighter cannot be complete until it exists.
2. Absolute entity move: the bear trap pins a mob in place. Only offset moves (`entity_move_by`) and `entity_move_self` were found. Filed as `horizon: set an entity's position in place (no ties)` unless `entity_move_self` is enough.
3. Line and quad drawing: the village sphere and box are lines. The `BlockEntityDrawContext` hooks found draw models, fluids and blocks; no line or quad primitive was found. Filed as `horizon: line primitive in block entity draw`.
4. The bear trap's block entity: whether `SyncedTileEntity` saves its synced fields (`trappedEntity`, `isShut`, `isLocked`) in the save. Not checked; the port saves them.
5. Test levels in `features.json` follow the scenario levels: L1 shape and placement, L3 behaviour, L4 redstone reaches a neighbour, L5 saves and syncs.
6. The comparator's `field_70168_am` (the mob's creature attribute, an entity field not in `openblocks.names.md`) is not checked; the port reads the mob's attribute by its ordinal.

## For base

- Display names: "Big Button", "Target", "Bear Trap", "Village Highlighter". Their block ids are `bigbutton`, `target`, `beartrap`, `village_highlighter`.
- Textures (jar, `assets/openblocks/textures/`): `models/beartrap.png`, `models/target.png`, `models/village.png` (the ResourceLocations in the renderers); the big button's screen texture `openblocks.gui.bigbutton` (its file path is not checked).
- Sounds the blocks play: `openblocks:target.open`, `openblocks:target.close`, `openblocks:beartrap.open`, `openblocks:beartrap.close`; vanilla `random.click`. The sound files and their names in `sounds.json` are not checked.
- Creative tab place: base decides; the four blocks are OpenBlocks blocks (no tab placement is in the Java read here).
- Tool and level: none (no block here needs a harvest tool).
- Block defaults (OpenBlock): hardness 1.0, stone step sound, breaking drops the block entity's inventory (the big button's slot).

