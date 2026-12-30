# OpenBlocks: group `death` (part death)

The grave (block, tile entity, drawing), the search for its place when a player dies, what stops a grave, the store of dead players' inventories on disk, and `/ob_inventory`. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. Library classes: `assets/decompiled/OpenModsLib-1.7.10-0.10.1/openmods/`. Vanilla names: `planning/mods/openblocks.names.md`.

Source map: `common/block/BlockGrave.java` (17-60), `common/tileentity/TileEntityGrave.java` (37-200), `common/PlayerDeathHandler.java` (52-456), `common/PlayerInventoryStore.java` (43-313), `common/CommandInventory.java` (21-221), `client/model/ModelGrave.java` (8-52), `client/renderer/tileentity/TileEntityGraveRenderer.java` (12-49), `common/GameRuleManager.java` (21-22). The two API events (`api/GraveDropsEvent.java`, `api/GraveSpawnEvent.java`) are not ported (decision 2): their defaults are written below.

Settings: the table in `base.md` (rows `debug/gravesDebug` ... `graves/*`, `additional/dumpDeadPlayersInventories`). Defaults used here: debugGraves false, destructiveGraves false, graveSpawnRange 10, backupGraves true, spawnSkeletons true, skeletonSpawnRate 0.002, requiresGraveInInv false, graveSpecialAction 0.03, graveBase true, minGraveY 6, maxGraveY 249 (the original's, for a world from 0 to 255; the port's defaults are -58 and 313, see the last section), dumpStiffsStuff true.

## Overview: a death, start to end

Order of the events on a player's death (the port's order is the same; the hook is named in the last section):

1. **Death dump** (`PlayerInventoryStore.onPlayerDeath`, `LivingDeathEvent`, priority HIGH, line 282-298). If `dumpStiffsStuff` is on and the dead player is a real `EntityPlayerMP` (not a fake player), the 36 main stacks are written to a `death` file before anything drops. Nothing is removed from the player. Its message is logged (`Log.info`); a failure is logged (`Log.severe`) and changes nothing else.
2. **Drops** (`PlayerDeathHandler.onPlayerDrops`, `PlayerDropsEvent`, priority LOW, receiveCanceled true, line 92-165). The grave decision, see "What stops a grave" for each early exit.
3. **Grave placement, next server tick** (`GraveCallable`, line 233-409, scheduled through `DelayedActionTickHandler`; the tick it runs in is not checked). The callback owns its stacks and the death position (no weak references: the port's rule). It finds the place, places the grave, writes the backup file, or, when no place is found or the placing fails, drops every stack where the player died.

## Blocks and items

### grave
- Class `BlockGrave` (extends `OpenBlock`), registry name `grave`, tile entity `TileEntityGrave`, default item block (the grave item: no own class). Registry `OpenBlocks.java` 469-470.
- Material ground (`field_151578_c`). Hardness: not set here, so 1.0 (`OpenBlock` default, names fact). Blast resistance 2000 (`func_149752_b(2000.0F)`). Step sound: stone (OpenBlock default).
- Not opaque (`func_149662_c` false). Render mode TESR_ONLY: no block model; the whole look is the tile entity's drawing (see "Drawing"). The block item is drawn by the same tile entity's model in the port (`block_entity_submit`).
- Rotation: four directions (`BlockRotationMode.FOUR_DIRECTIONS`); not rotatable with the tool (`canRotateWithTool` false). Placement mode: the `OpenBlock` default (`ENTITY_ANGLE`, the placer's look).
- Bounds (`func_149676_a(0, 0, 0, 1, 0.2, 1)`): a full square of 1 x 1 blocks and 0.2 high. The same box is the collision and the selection.
- Quantity dropped (`func_149745_a`): 0. Breaking the block itself drops no grave item (see "Breaking" below for what does drop).
- `canEntityDestroy` false: no entity (a mob, a wither, a dragon) breaks it.
- Logs only: `func_149749_a`, `removedByPlayer` and `func_149723_a` (explosion) write a debug line with the position and dimension (level INFO when debugGraves, else DEBUG). Not ported beyond the port's own log.

### grave: how it is placed (port: `set_placed_by`)
- Placed by a real player (not fake; server side only, line 91): the username is the held stack's custom display name when the stack is renamed, else the placer's name (`PlayerName`). The username is `perishedUsername` (a synced string).
- If the placer is in creative (`player.capabilities.isCreativeMode`): the grave's inventory is set to a **copy** of the placer's 36 main stacks (`setLoot(player.inventory)`); the placer keeps theirs. Kept (conductor's answer O2).
- Then `updateBlockBelow` (`onSoil`, see below) and `sync()` to the client.

### grave: the soil flag
- `onSoil` is true when the block one below is dirt (`Blocks.field_150346_d`) or grass (`field_150349_c`). Only dirt and grass count: mycelium, podzol, sand and the rest are false. Checked on: placement (`onBlockPlacedBy`), `onAdded` (line 135), and every neighbour change (`onNeighbourChanged`, line 139-142, which also syncs). The flag is synced to the client; it changes the drawing only (see "Drawing").

## Tile entity: what it holds

`TileEntityGrave` (extends `SyncedTileEntity`, implements the placer, inventory provider, neighbour, activate and add interfaces).
- **Inventory**: `GenericInventory("grave", false, 1)`, registered as an inventory callback. The slot count is set to the loot's count on placement: `clearAndSetSlotCount(invent.size)` then `copyFrom`. So a grave has exactly as many slots as the loot inventory it was given (one per loot entry, see "Placement at the place"). Empty slots are kept (null).
- **Username** (`perishedUsername`, synced string; default empty). **Death message** (`deathMessage`, an `IChatComponent`, saved as JSON under `Message`; not saved when null). **onSoil** (synced boolean, default true before the first update).
- **Save** (`writeToNBT`, line 108-115): the inventory (`writeToNBT`), then `Message` when set. **Load** (line 117-124): the inventory, then `Message` when the tag is not empty. The username is not written in this class: it is a synced field, saved by `SyncedTileEntity`'s base (not checked).
- **Gauges**: none. No progress bar, no store. The grave has no screen.
- **Ticks** (server only, `func_145845_h`, line 49-67): see "Skeletons and bats".

### grave: what the right click does (`onBlockActivated`, line 151-167; server side only)
- Holding an item whose tool class is `shovel`: `robGrave` (below) and the click is used. Port: test by the item tag `minecraft:shovels` (base's tag file; the engine has no tool-class test, and the conductor's answer is the item tag).
- Otherwise, if the grave has a death message: the message is sent to the player in chat (`player.sendMessage`). The click is always used, so a grave with no message and no shovel does nothing at all.
- Port: `use_without_item` sends the message (`Game::native_chat`); `use_item_on_block` with a shovel robs.

### grave: robbing with a shovel (`robGrave`, line 169-190)
1. Every non-empty slot's stack is dropped at the grave's block position (`BlockUtils.dropItemStackInWorld`: one item entity per stack; spread offset not checked). Every slot is cleared, the inventory is 0 slots afterwards.
2. Only if something was dropped: break event 2001 at the block with the dirt block's id (the dirt break particles and sound); the held shovel takes 2 damage (`held.damageItem(2, player)`); then, with chance `graveSpecialAction` (default 0.03, one roll per robbery that dropped something): `ohNoes`.
3. `ohNoes` (line 192-199): the rob sound `openblocks:grave.rob` at the player (volume 1.0, pitch 1.0). The world goes to rain and thunder for 700 ticks (rain time 700, thunder time 700, raining true, thundering true). Port: `level_set_weather` with 700 ticks of rain and thunder.
- The grave block stays, empty, with its username and death message. An empty grave with a shovel does nothing: no damage, no message, no sound.
- Item count: every stack goes to the world exactly once (the slots are cleared in the same step). Nothing is doubled.

### grave: breaking (`OpenBlock` base; names fact)
- Breaking the block drops the tile entity's inventory into the world: each stack once (`OpenBlock.getTileBreakDrops`, OpenModsLib `openmods/block/OpenBlock.java` 203-211 and 213-230). The grave's block item is not dropped (quantity 0). The username and the death message go with the tile entity: nothing is kept.
- **Who breaks it does not matter**: the original has no owner check. The owner, another player, an explosion or any other removal all drop the same inventory, once each. (The code's `removedByPlayer` only logs.) The port does the same; the scenarios check the owner's break and another player's break.
- Port: `block_drops` (server cancel) builds the drops from the inventory; the grave's own item is not in the list.
- Not checked: whether a creative-mode break also drops the inventory (the `OpenBlock` branch on the player's mode is not read). Until it is read, the port treats both modes alike (the grave's contents drop on any break).

### grave: explosions
- Blast resistance 2000 (above). The vanilla blast rule of the engine decides; the port declares resistance 2000 (`block_state_explosion_resistance`). With that number no ordinary blast removes it. If one does, it breaks as above (inventory dropped, nothing lost).

## Drawing

`ModelGrave` (8-52) and `TileEntityGraveRenderer` (12-49). Model units are 1/16 of a block (the renderer scales by 0.0625).
- Texture: `openblocks:textures/models/grave.png`, model texture size 128 x 32.
- **Stone** (`stone`): a box 12 x 15 x 2 (x, y, z), texture offset (64, 0), mirrored. Origin (0, 15.5, 6) when on soil, (0, 16.5, 6) when not. Rotation: x -0.0743572 rad (about -4.26 degrees), z +0.0371786 rad (about +2.13 degrees), y 0. So it leans and sits a pixel higher when not on soil.
- **Floor** (`floor`): a box 16 x 1 x 16, texture offset (0, 0), origin (0, 15, 0), no rotation. Drawn only when on soil.
- The renderer first translates to (x + 0.5, y + 1.0, z + 0.5), flips about x by 180 degrees, then turns about y by minus the block's orientation angle (`BlockUtils.getRotationFromOrientation`, the four facings: 0, 90, 180, 270 degrees).
- **Name text** (`func_147500_a`): the username. Scale = min(0.5 / text width in font units, 0.02) (so a short name is 0.02 per unit; the 0.5 is the stone's width in blocks). On soil: translated to (-(scale x width)/2, 0.3, 0.36). Not on soil: (-(scale x width)/2, 0.35, 0.34). Then rotated -5 degrees about x and 2 degrees about z. Depth writes off while drawing; no shadow.
- A block's own bounding box for render: 1 x 1 x 1 from its position (`getRenderBoundingBox`).
- Port: `block_entity_submit` with `BlockEntityDrawContext` for the two parts (`model_part`, `kept_model`, `rotate_about`) and the rotation above. The name text is `BlockEntityDrawContext::text` (the conductor's answer): the same scale, offsets and tilt as above.

## Skeletons and bats (`func_145845_h`, line 49-67; server only)
- Every server tick the grave rolls once (`nextDouble() < skeletonSpawnRate`, default 0.002: on average one roll that hits every 500 ticks, about 25 seconds). Only when `spawnSkeletons` is on (default true) and the difficulty is not peaceful.
- Box: the grave's own box grown 7 blocks in every direction (`getBB().expand(7, 7, 7)`), so 15 x 15 x 15 block cells around the grave (the box is 1 wide, grown on both sides). Hostile mobs (`IMob`) in the box are counted. Only when fewer than 5 are there.
- Kind: a random roll below 0.5 gives a skeleton (`EntitySkeleton`), else a bat (`EntityBat`). Position: (x + 0.5, y + 0.5, z + 0.5) of the grave's block, yaw random 0 to 360, pitch 0. Spawned only when the new mob's `getCanSpawnHere` (the vanilla rule) is true.
- **Port cap (policy 2)**: as the code is written, bats are not `IMob`, so they never count against the 5: bats accumulate without a limit. The port counts bats in the same box with the same 5 limit. (Whether `EntityBat` implements `IMob` in 1.7.10 is not checked here; the port counts them either way.)
- Port: `block_entity_tick` (server listen) and `level_spawn_entity`.

## Grave placement: the search for a place

Start, `GraveCallable` constructor (line 243-254): the player's position is floored: X = floor(x), Y = floor(y), Z = floor(z), taken at the moment of death (the drops event), not at the callback.

`findLocation` (line 360-370):
1. **Polite pass**: `findLocation(world, player, POLITE)` (line 342-358) with the search below and the checker `POLITE` (line 67-72). If it finds a cell, use it.
2. **Brutal pass**: only when the polite pass found nothing and `destructiveGraves` is on (default off). The checker `BRUTAL` (line 73-78).
3. Otherwise no location: the grave is not placed (see "No place found").

Search (line 342-358):
- Y is first clamped into the height limits: `limitedPosY = min(max(posY, minGraveY), maxGraveY)`. The original's limits are 6 and 249; the port's are -58 and 313 (the conductor's answer). So a death below the bottom limit (in the void) starts at the bottom limit, and a death above the top limit starts at the top limit.
- The search size is `graveSpawnRange / 2` (integer division; default 10 gives 5). The cells are all (dx, dy, dz) with each of dx, dy, dz from -size to +size: 11 x 11 x 11 = 1331 cells at the default.
- Order (`SearchOrder`, `SEARCH_COMPARATOR`, line 52-65 and 431-455): by the sum |dx| + |dy| + |dz| ascending (nearest first, a diamond); ties by the largest of |dx|, |dy|, |dz| first. The list is sorted once per size and cached (`getSearchOrder`, line 80-86).
- Each cell: y = limitedPosY + dy; the cell is skipped when y is above the top limit or below the bottom limit. Else x = posX + dx, z = posZ + dz, and the checker runs on (x, y, z).
- Cells are never searched above or below the height limits: the search is a cube clipped to the limits, in the player's own dimension. No special case for other dimensions (the nether, the end): the same limits apply there (the port's limits are one set for every dimension).

`POLITE` (line 415-426, the shared checker): the cell must be loaded (`world.blockExists`, a chunk exists), the player must be allowed to mine there (`canMineBlock`, the spawn protection and claim rule), and the block there must be air or replaceable (`isReplaceable`). Port: air or the engine's `canBeReplaced` (air, grass, water, snow layers; `block_state_replaceable`). Water is therefore a place: the grave replaces the water. Lava is a place too: 1.7.10's liquid materials are replaceable, and the engine's `replaceable` says so as well (seen in the game).

`BRUTAL` (line 73-78): the cell must be loaded and mineable, the block's hardness must be 0 or more (`getBlockHardness >= 0`: bedrock, hardness -1, is excluded, air at 0 is in), and there must be no tile entity at the cell (chests, furnaces, other mods' machines are excluded). Then the cell is replaced: what was there is not dropped (liquids and plants are removed as they are). Lava's and water's hardness are not checked here; the port reads them from the engine's block table.

"Void": a death below the bottom limit is searched from the bottom limit upward only (the cube's bottom is clamped to it, see above); cells below it are never chosen.

## Placement at the place (`trySpawnGrave`, `tryPlaceGrave`, `backupGrave`; line 311-379)

1. The `GraveSpawnEvent` (API, not ported) gives the default: the found location (or none). Its default is "no cancel". Port: the same.
2. No location: no grave (see "No place found").
3. Base (`graveBase`, default true): when `canSpawnBase` is true for the cell one below (y - 1: loaded, air, mineable by the player), the cell one below is set to dirt (`Blocks.dirt`, no flags). So the grave stands on dirt, and its `onSoil` is true.
4. The grave: `setBlock(grave, meta 0, flags 3)` at the location. If the tile entity is there: (a) if `backupGraves` (default true): the `grave` backup file is written first (a copy of the loot, see the store section; `Placed` true; `GraveLocation` = the cell); (b) the username is set to the player's name; (c) the loot is set into the grave (`setLoot`, a copy); (d) the death message is set (the cause and the day, below). Returns true.
5. The tile entity missing: a warning and false. The port then removes the bare block it just set (back to air), so no grave without its contents is left; the stacks and the used grave item drop as in "No place found" (path E). The original leaves the bare block (not checked what it does).

The death message (`GraveCallable` constructor, line 250-252): the lang key `openblocks.misc.grave_msg` with the death cause (the player's last damage message component) and the day: the world time in days, `world.getTotalWorldTime / 24000` (`func_82737_E`: it does not jump back with `/time set`) formatted "%.1f", white, bold. The lang text is not checked (base). Port: the same two values; the text comes from the port's lang entry copied by `base-content`.

The username (grave name) is the player's name (`gravestoneText`), or the event's override (API, not ported).

## No place found, or the placing fails

When `trySpawnGrave` returns false (no location, the event cancelled, or the tile entity missing), `run()` (line 382-408) does:
1. If `backupGraves`: a fresh copy of the loot into a `grave` file with `Placed` false (no `GraveLocation`).
2. Every loot stack (the `EntityItem`s of the loot list, not copies) and, when one was consumed (`requiresGraveInInv`), the used grave block item are spawned into the world at the death spot: `world.spawnEntityInWorld`.

So with the backup on, the stacks are in the world and, as copies, in the file. With it off, the world only. The port never loses a stack: nothing here depends on a weak reference (path J).

## What stops a grave (every early exit, in order)

`onPlayerDrops`, line 93-165. Each exit leaves the drops to vanilla unless stated.

| # | Condition | Result |
|---|---|---|
| 1 | Client side | Nothing (the event runs on the server) |
| 2 | Grave block not registered (`OpenBlocks.Blocks.grave == null`) | Nothing; vanilla drops |
| 3 | Fake player (`FakePlayer`) | Nothing; vanilla drops |
| 4 | Drops event cancelled (`event.isCanceled()`) | Nothing; warning; vanilla drops |
| 5 | No drops (`drops` empty) | Nothing |
| 6 | Game rule `keepInventory` on (`gameRules.getGameRuleBooleanValue("keepInventory")`) | Nothing; vanilla keeps the inventory. The death dump still runs (it is not gated by the rule) |
| 7 | Game rule `openblocks:spawn_graves` off | Nothing; vanilla drops. The death dump still runs |
| 8 | `GraveDropsEvent` (API) cancelled | Nothing; warning; vanilla drops |
| 9 | Stacks left in the store list after the event: none | No grave (`graveLoot` empty); the DROP stacks drop as vanilla |
| 10 | `requiresGraveInInv` on, the player not in creative, and no grave block item in the drops | **No grave. The store-list stacks drop as they would without the mod** (the original deleted them; fixed) |
| 11 | `requiresGraveInInv` on and a grave block item found | One grave block item is removed (from the store list first, then the drops); the grave goes ahead |
| 12 | All the checks pass | The grave callback is scheduled for the next tick (line 156) |

`requiresGraveInInv` (default false): the grave item is only "consumed" when the rule is on; in creative mode the rule is skipped (`player.capabilities.isCreativeMode`).

`GraveDropsEvent` default (no listener, the port's rule): every stack is `STORE`. The API's `DELETE` (the stack is gone) and `DROP` (the stack is dropped as vanilla) are other mods' tools and are not ported.

Game rules: `keepInventory` is the vanilla rule (`minecraft:keep_inventory` in the engine; `level_game_rule`). `openblocks:spawn_graves` is the mod's rule: declared and set to true on each world load when it is not set (`GameRuleManager`, base owns the declaration; port: `game_rule_bool` with default true). Read here: `level_game_rule_bool`.

## Every stack: where it ends up (each path)

Notation: "grave" = the grave's inventory; "world" = item entities in the world; "file" = a store file (a copy, see the store section). Each path below gives every stack exactly one live place (grave, world or player). A file is a copy by design and is a record, never a live place.

| Path | Where each stack ends up (once each) | Copies left in files | Port rule |
|---|---|---|---|
| A. Death, grave placed (default settings) | grave: each loot stack once; the store-list stacks are not spawned (the loot copies are the grave's). The grave item is consumed only under `requiresGraveInInv` | `death` file (dump, main 36); `grave` file (Placed true) | records |
| B. Death, grave placed, backup off | grave, as A | `death` file only | records |
| C. No place found, backup on | world: each loot stack once, at the death spot; the consumed grave item too, if one was consumed | `grave` file (Placed false) | records |
| D. No place found, backup off | world: as C | none | as C |
| E. Placing fails after the block is set (tile entity missing) | world: as C; the bare block is removed (air), so nothing stays in it | `grave` file as C | as C |
| F. Early exits 2 to 8, keepInventory, gamerule off, fake player | world once (vanilla drop); with keepInventory the player keeps them, as vanilla | `death` file if dumpStiffsStuff (not for fake players) | vanilla |
| G. requiresGraveInInv, no grave item (exit 10) | world once, at the death spot, as vanilla drops would give them (no grave is made) | `death` file | fixed: no stack lost (the original deleted them) |
| H. requiresGraveInInv, grave item found, placed | grave: as A; one grave block item removed (consumed, not returned) | as A | the grave item is the cost of the rule |
| I. As H, but no place is found or the placing fails | world: the loot and the consumed grave item, at the death spot (path C) | `grave` file as C | fixed: the grave item drops too (the original lost both) |
| J. The placing callback runs later | the callback holds its own stacks and death position (no weak references); it places the grave (A or H) or drops them (C or I). Nothing is discarded | as the path it takes | fixed (the original lost them when the player or world was gone) |
| J2. The server stops between the death and the placing | the queue is emptied before the last save: A or C | as the path it takes | fixed (the original lost them) |
| K. Creative placer puts a grave down (`onBlockPlacedBy`) | grave holds a copy of the placer's 36 main stacks; the placer keeps theirs (a copy by design) | none | kept (O2) |
| L. Break the grave (owner, another player, explosion or any removal) | world: the inventory, each stack once (via `OpenBlock`); the block item: none | none | the same for every breaker |
| M. Shovel rob (`robGrave`) | world: every stack once; the grave is left empty | none | once |
| N. `/ob_inventory restore` into a player | each file stack goes into its slot; the stack that was in that slot moves to the player's first free main slot, or drops at the player's feet when none is free. Nothing is overwritten or lost | the file stays (its stacks are copies) | fixed (the original overwrote the slot); copy by design (O1) |
| O. `/ob_inventory spawn` | world: each spawned stack once, at the sender's block position; the file stays | the file stays (copies) | copy by design (O1) |
| P. `/ob_inventory store` | file: a copy of the player's 36 main stacks; the player keeps them | the file (a snapshot) | a snapshot |

Store files of a player (`death`, `command`) hold the armour too: `storeInventory` copies the whole `InventoryPlayer`, whose size is 40 (36 main slots and 4 of armour; `PlayerInventoryStore.java` 77-88, 121-130), and `restore` puts back every slot (258-). Where this part says "36 main stacks" of such a file, read 40.

## The store on disk (`PlayerInventoryStore`)

**When written**:
- `death`: on the player's death, in the death dump (step 1 above; every death of a real player when `dumpStiffsStuff` is on, default true, even with keepInventory and grave off).
- `grave`: in `tryPlaceGrave` (the grave is placed; `backupGraves` on, default true), or in `run()` when no grave is placed (`backupGraves` on).
- `command`: on `/ob_inventory store`.

**File name**: `inventory-<player>-<yyyy-MM-dd_HH.mm.ss>-<type>-<n>` plus `.dat` (`getNewDumpFile`, line 58-71). `<player>` is the player's name with each character that is not `A-Z a-z 0-9 _ -` replaced by `_` (`SAFE_CHARS`, applied in `storeInventory`). The date is the server's local time (`SimpleDateFormat`, the default zone; not checked whether the server uses UTC). `<type>` is `death`, `grave` or `command`. `<n>` starts at 0 and counts up until the name is free (a second death in the same second gets `-1`). The folder is the save's data folder (the world's map storage; the `.dat` suffix is the vanilla map-file rule, not checked further). Port: `world_data_files` (`horizon-mod-data/openblocks/`, copied and deleted with the save), the same names; the folder is the port's choice.

**Contents** (gzipped NBT, `CompressedStreamTools`):
- `Inventory`: the 36 main stacks, by slot (the grave's loot for `grave` files, a copy of the 36 main slots for the others). Null slots are not written.
- `Created`: a long, milliseconds since the epoch. `Type`: the type string.
- `PlayerName`, `PlayerUUID` (the UUID as text) for every file.
- `Location` (`death` and `command` files): the player's position as three doubles (`TagUtils.store`).
- `SubInventories`: a compound; for other mods' sub-inventories, from the `InventoryEvent.Store` event (API, not ported: the port writes an empty compound). `grave` files have no `SubInventories`.
- `grave` files: `PlayerLocation` (the position as ints, `TagUtils.store` of ints), `Placed` (boolean), and `GraveLocation` (the grave's cell, ints) only when placed.

**Reading** (`loadInventories`, line 234-250; `loadInventoryTag`, line 192-207): the file is `inventory-` + the id with `inventory-` and `.dat` removed (`stripFilename`, case-insensitive). A missing or unreadable file gives a warning and no data. A file with no `Inventory` tag gives no main inventory (the restore then reports success with nothing restored: kept as the original; the port reports it).

**Listing** (`getMatchedDumps`, line 209-227): the names of the files in the folder that start with the typed text (with `inventory-` added when missing; the match is case-sensitive, the `inventory-` check is not). The name shown is the file name without `inventory-` and without the last 4 characters (`.dat`).

## `/ob_inventory` (`CommandInventory`)

- Name `ob_inventory`, no aliases. Usage (the text the command gives): `ob_inventory store <player> OR ob_inventory restore <player> <file without 'inventory-' and '.dat'> OR ob_inventory spawn <file without 'inventory-' and '.dat'> [<sub_inventory OR 'main'>, [<index of item>]]`.
- **Who may use it**: `canCommandSenderUseCommand(4, "ob_inventory")`: permission level 4 (the op level 4, and the console). Port: `register_commands` with the usage and level 4 (`Command::op`), `run_mod_command` to run it.
- Arguments (`args` includes the sub-command word): wrong counts give a syntax error (the usage).

| Sub-command | Args | What it does | Replies (lang keys) |
|---|---|---|---|
| `store <player>` | exactly 2 | The player's 36 main stacks to a `command` file (a copy; the player keeps them) | `openblocks.misc.stored_inventory` with the absolute path; on failure `openblocks.misc.cant_store` with the name |
| `restore <player> <file>` | exactly 3 | The file's 36 main stacks into the player's main slots 0-35 by index. Each restored stack goes into its slot; the stack that was there goes to the player's first free main slot, or drops at the player's feet when none is free (nothing is overwritten). The sub-inventories `Load` event (API, none here). Returns "restored" even when the file has no main inventory (kept from the original) | `openblocks.misc.restored_inventory` with the name; on failure (no player, no file, unreadable, or exception) `openblocks.misc.cant_restore_player` with the name |
| `spawn <file> [target] [index]` | 2 to 4 (the sub-command word included in the count: `spawn` plus 1 to 3) | Loads the file. `target` is `main` (the default) or a sub-inventory key. `index` is a slot number; with it, only that slot's stack is dropped, else every stack of the target. Each stack is dropped in the world at the sender's block position (`BlockUtils.dropItemStackInWorld`). No success message | errors: `openblocks.misc.cant_restore_inventory` (no file, or no main inventory), `openblocks.misc.invalid_sub_inventory` (no such key), `openblocks.misc.invalid_index` (not a number), `openblocks.misc.empty_slot` (the slot is empty) |

- Player argument: `CommandUtils.getPlayer` (the named player must be online; the exact error text is not checked).
- `spawn`'s index: a negative or too-large index is not checked in the original (an uncaught array error on the main inventory: the port returns the empty-slot error instead).
- Tab completion (line 172-216): arg 1 completes the sub-commands (`store`, `restore`, `spawn`); for `store` and `restore`, arg 2 completes player names; `restore` arg 3 completes the store files; `spawn` arg 2 completes the store files, and arg 3 completes `main` plus the file's sub-inventory keys.
- Usernames (`isUsernameIndex`, line 218-220): argument index 1 is a player name for every sub-command except `spawn`.
- Copies (O1, decided): `restore` and `spawn` leave the file as it is, so a second `spawn` gives the same stacks again, as an operator's command does (like `/give`); a second `restore` changes nothing. `store` is a snapshot.

## Port rules (decided; the conductor's answers below)

- **Every stack has one live place (policy 1)**: after a death each stack is in exactly one of the grave, the world or the player (the table above). Paths G, I, J and the displaced stacks of N are fixed: nothing is lost, nothing is doubled.
- **The newest 2048 store files are kept (user's decision, 2026-12-30)**: the original keeps all, but the engine gives a mod 4096 files in a world and the maps need room. Older ones are deleted (`KEPT` in `src/death/store.rs`).
- **Store files are copies (O1, decided)**: `restore` and `spawn` read a file and leave it. A second `spawn` gives the stacks again; a second `restore` changes nothing, because a stack that still lies in its slot as saved stays there (`PlayerInventoryStore` 264-267 sets the same slots). `store` takes a snapshot. A file is never a live place.
- **Creative grave (O2, decided)**: the grave made by a creative placer holds a copy of the placer's main inventory, as in the original.
- **Skeletons**: the 5-mob cap counts hostile mobs and bats (port cap, above).
- **Death dump and grave backup are records** (not spawned, not restorable as live items on their own).
- **Owned data**: the placing callback holds its stacks and the death position itself; it never uses a weak reference.

## Hooks (for the engine)

Feature names from `make hook-find` (the rule: engine features already found are not gaps).

- Death dump: `living_death` (the death before the drops; read the player's main stacks, write `world_data_files`).
- Drops: `living_drops` (server cancel: the whole drop list, nothing spawned until it returns; the grave takes the store list, the rest are the drops).
- Next-tick callback: `server_tick` (listen): a queue of the placements, run at the next tick (the port's delayed action; the engine has no delayed-callback hook: `delayed` finds nothing, so the queue is the port's own).
- Store: `world_data_files`, `world_dir` (the folder), `player_inventory` (read the 36 main stacks).
- Game rules: `level_game_rule` (`keep_inventory`), `game_rule_bool` (declare `openblocks:spawn_graves`, default true), `level_game_rule_bool` (read it).
- Grave placement: `set_placed_by`, `neighbor_changed`, `block_entity`, `block_entity_tick` (skeletons), `block_state_replaceable` (polite test), `chunk_loaded` (blockExists), `player_is_creative`, `player_is_fake`.
- Break and rob: `block_drops` (server cancel), `drop_at` (host: a stack at a block's middle), `use_without_item` (the message), `use_item_on_block` (the shovel rob), `level_set_weather` (the curse), `play_level_sound_at_position` (the rob sound), `block_entity_data` (save).
- Spawns: `level_spawn_entity` (skeleton, bat, item entities), `item_spawn` (listen).
- Explosion: `block_state_explosion_resistance` (2000).
- Drawing: `block_entity_submit` with `BlockEntityDrawContext` (`model_part`, `kept_model`, `rotate_about`, `text`).
- Restore: `player_set_inventory_slot`, `player_inventory_slots`. Chat to one player: `rekkit_hooks::game::Game::native_chat`.
- Command: `register_commands`, `run_mod_command`, `player_command`, `console_command` (the sender).

## Gaps for the engine (follow-ups)

None left for this part. The four gaps the outline first listed are answered by the conductor and by engine features: the grave's name text is `BlockEntityDrawContext::text`; a player's slot is `player_set_inventory_slot` and `player_inventory_slots`; a line to one player is `rekkit_hooks::game::Game::native_chat`; the shovel is the item tag `minecraft:shovels`. A hook that is not in the engine when a ticket is built is a follow-up then, not now.

## Mod-level notes

- The grave has no recipe: `Config.java` has no reference to the grave (`java-find` of `grave` names no Config line). It comes from death, the creative tab and `/give`-style commands only.
- Creative tab: the grave is in `tabOpenBlocks` (base's list).

## For base

What base's shared files must carry (read by `base-content` and `base-textures`):

- Display names (en_us): the block `grave` (the lang key `tile.openblocks:grave` or the block's name in the jar: not checked, copy the original's).
- Lang texts of the messages this group sends (not checked; copy the original's lang file): `openblocks.misc.grave_msg` (the death message, with the cause and the day), `openblocks.misc.stored_inventory`, `openblocks.misc.cant_store`, `openblocks.misc.restored_inventory`, `openblocks.misc.cant_restore_player`, `openblocks.misc.cant_restore_inventory`, `openblocks.misc.invalid_sub_inventory`, `openblocks.misc.invalid_index`, `openblocks.misc.empty_slot`.
- Textures (asset map, jar names not checked): `assets/openblocks/textures/models/grave.png` (texture size 128 x 32, the model's texture).
- Sounds: `openblocks:grave.rob` (the rob sound; the sound file is in the jar, name not checked).
- Tags: the item tag `minecraft:shovels` (base's tag file, for the shovel test). Not in any ticket of this group.
- Game rule: `openblocks:spawn_graves` declared with default true (base owns the declaration; `GameRuleManager`, line 7-23).
- Creative tab: the grave block item, placed in `tabOpenBlocks` in base's order.
- Config table: the death keys are in base's table already (rows `debug/gravesDebug` to `graves/requiresGraveInInv`, `graves/canSpawnBase`, `graves/minimalPosY`, `graves/maximalPosY`, and `additional/dumpDeadPlayersInventories`). Nothing to add.

## Conductor's answers (decided 2026-12-29; the text above applies them)

- O1: the store on disk is a backup for operators. `/ob_inventory restore` and `spawn` make copies and leave the file, as in the original (an operator's command, like /give). `restore` puts what lay in a slot back into the inventory or drops it at the player: nothing is overwritten and lost.
- O2: a grave placed in creative mode holds a copy of the placer's main inventory, as in the original.
- `requiresGraveInInv` on and no grave carried: the items drop as they would without the mod (the original deletes them; policy: fixed).
- The grave is placed in the same server tick or the next with owned data, never by a weak reference; no place found, or the placing fails: every stack drops where the player died, the used grave item too.
- Engine: text on a block entity is `BlockEntityDrawContext::text`; a player's slot is `player_set_inventory_slot`, `player_inventory_slots`; a line to one player is `rekkit_hooks::game::Game::native_chat`, a command answers through its own source; a shovel is the item tag `minecraft:shovels`.
- Heights: `minimalPosY` 6 and `maximalPosY` 249 were chosen for a world from 0 to 255. The port's defaults are the same distances from today's bottom and top: -58 and 313. The limits apply in every dimension.
