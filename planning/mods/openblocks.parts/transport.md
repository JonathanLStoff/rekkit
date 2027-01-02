# OpenBlocks: group `transport` (part transport)

Three blocks (elevator, elevator_rotating, fan), their item (ItemElevator, shared by both elevators), the elevator's teleport and block rules, and the fan's push. No screen, no GUI. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`; library classes under `assets/decompiled/OpenModsLib-1.7.10-0.10.1/openmods/`.

Registry (`OpenBlocks.java`): `elevator` 461 (item ItemElevator, no tile entity), `elevator_rotating` 463 (tile entity TileEntityElevatorRotating, item ItemElevator, texture name `elevator`), `fan` 491 (tile entity TileEntityFan, default item).

Vanilla names come from `planning/mods/openblocks.names.md` (`field_150325_L` wool, `field_151576_e` rock, `field_151594_q` circuits, `field_151079_bi` ender pearl, `field_150411_aY` iron bars, `field_150333_U` stone slab).

Test levels used below: L1 registered and placed as the original, L3 its own behaviour, L4 works with other blocks or the player, L5 survives save, reload and the network.

### elevator
- Class `BlockElevator` (extends `OpenBlock`, implements `IElevatorBlock`). Registry `elevator`, item `ItemElevator`. No tile entity. One id; the colour is the block state (decision 6), 16 values.
- Material `field_151576_e` = rock. Hardness, sound and opacity are not set in the constructor: `OpenBlock` defaults (hardness 1.0, step sound stone, per the names file's facts).
- Colour: metadata 0-15 = `ColorMeta.vanillaBlockId`; the colour of metadata m is `ColorUtils.vanillaBlockToColor(m)` = `COLORS[~m & 15]`. So metadata 0 is WHITE and metadata 15 is BLACK. Tint: `ColorUtils.vanillaBlockToColor(m).rgb`, both for the block (`func_149720_d`) and the item (`func_149741_i`).
- The 16 colours (`ColorUtils.ColorMeta`, OpenModsLib, in ordinal order; the ore names are `dye` + the capitalised name): BLACK 1973019, RED 11743532, GREEN 3887386, BROWN 5320730, BLUE 2437522, PURPLE 8073150, CYAN 2651799, LIGHT_GRAY 11250603 (texture name `silver`), GRAY 4408131, PINK 14188952, LIME 4312372, YELLOW 14602026, LIGHT_BLUE 6719955 (texture `light_blue`), MAGENTA 12801229, ORANGE 15435844, WHITE 15790320 (all RGB values as decimal ints, the `rgb` field).
- Right click (`func_149727_a`): the held stack goes through `ColorUtils.stackToColor` (every ore id of the stack that is a `dyeX` name); one colour is picked at random when several match; the metadata becomes that colour's `vanillaBlockId`; returns true. Else false.
- `recolourBlock(world, x, y, z, side, colour)`: sets the metadata to `colour` when it differs (returns true only then). Callers are outside this part (the paint and recolour tools of other groups).
- `getColor` returns the metadata (the colour the teleport matches on). `getRotation` is always `PlayerRotation.NONE`: a teleport never turns the player.
- `func_149692_a(meta)` returns the meta unchanged: the dropped item keeps its colour.
- Item `ItemElevator` (extends `ItemOpenBlock`): `func_77627_a(true)` (has subtypes), damage = colour metadata, `func_77647_b` returns damage. Creative list is 16 stacks (metadata 0-15). Tint pass 0 is `vanillaBlockToColor(damage).rgb`. Both elevators use this item.
- Recipe: see recipes.

### elevator_rotating
- Class `BlockElevatorRotating` (extends `OpenBlock`, implements `IElevatorBlock`). Registry `elevator_rotating`, item `ItemElevator`, tile entity `TileEntityElevatorRotating`. Texture: the top face is `openblocks:elevator_rot` (registered in `func_149651_a`), the other faces use the `elevator` texture.
- Rotation mode `FOUR_DIRECTIONS` (the block turns in 4 directions; metadata = orientation). `getRotation` is the direction of the block's north face (`getOrientation(meta).north()`), mapped to NORTH, SOUTH, EAST or WEST; anything else is NONE. A teleport turns the player to that direction.
- Colour lives in the tile entity, not the metadata: `TileEntityElevatorRotating.color` is a `SyncableEnum<ColorMeta>`, default BLACK (`createSyncedFields`). `getColor` and the tint read `getColorMeta` (WHITE when the tile entity is missing). The teleport matches on `ColorMeta.vanillaBlockId`.
- Placed (`onBlockPlacedBy`): the colour is `ColorUtils.vanillaBlockToColor(stack.metadata)`.
- Right click (tile entity `onBlockActivated`, the client does nothing): if the held stack gives colours (as the elevator), one is picked at random and set; sync; returns true. Else false.
- `recolourBlock`: on the server only, sets the colour from `vanillaBlockToColor(colour)` when it differs (returns true only then, and syncs).
- Harvest: suppresses normal drops and drops `createStack()`: the item with the tile entity's `vanillaBlockId` as damage. Pick block gives the same stack.
- The tile entity has `canUpdate()` false: it never ticks. It is only a colour holder and syncs on change.
- Recipes: see recipes.

### fan
- Class `BlockFan` (extends `OpenBlock`), tile entity `TileEntityFan` (extends `SyncedTileEntity`, implements `IPlacerAwareTile`, `INeighbourAwareTile`, `IAddAwareTile`). Registry `fan`, default item (no `itemBlock`).
- Material `field_151594_q` = circuits. Not opaque (`func_149662_c` false). Collision and selection box: x and z 0.2 to 0.8, y 0 to 1. Render mode `TESR_ONLY`: no block model; the block entity renderer draws it.
- Placement: only on top of a solid block (`canPlaceBlockOnSide` = `isOnTopOfSolidBlock` on the side).
- Angle: a float stored in `angle`, set on placement from the placer's head yaw (`placer.field_70759_as`; the head-yaw read is not checked by name) and synced. The renderer turns the whole model by `angle` (around y after a 180 degree turn about x).
- Power: `power` is a synced byte 0-15. `updateRedstone` (on add and on neighbour change, server only, then `sync()`): when `redstoneActivatedFan` is true, it is the power input at the block (`World.getBlockPowerInput`, `func_94572_D`; port: `level_best_neighbor_signal`); when false, 15.
- Each tick (`func_145845_h`, runs on both sides in the original): `redstonePower = power/15`; `bladeSpeed = redstonePower`; `bladeRotation += redstonePower`. `maxForce = fanForce * redstonePower`. When `maxForce > 0`, it looks for every `Entity` in the search box (`getEntitySearchBoundingBox`: the block column from y-2 to y+3 over the block's 1 x 1 footprint, grown by `fanRange` on every side).
- Cone: angle = `radians(angle - 90)`; apex = block centre (x + 0.5, y + 0.5, z + 0.5) minus `cos/sin(angle) * 1.1` horizontally; base centre = (x, y + 0.5, z), without the half block in x and z, plus `cos/sin(angle) * fanRange` (`getConeBaseCenter`); axis = base minus apex.
- For each entity that is not a creative-mode player: direction = entity position minus apex. If it lies in the cone (`isLyingInSphericalCone`: the cosine of the angle between direction and axis is above `cos(0.6)`, `CONE_HALF_APERTURE` = 0.6 radians), force = `(1 - dist/fanRange) * maxForce`; when force > 0 it adds force times the unit direction to the entity's x and z velocity (no y change).
- Who moves whom (port decision, the original moves each player on the side that runs the block entity): the server pushes every non-player entity in the cone (items, mobs, boats, minecarts) with `entity_push`, and skips players. The client copy of the fan pushes only its own local player, with the same cone and force, through `push_player` (a push added to the local velocity, as an explosion's knockback; the client's own movement is what the player feels, and other players see it through their own clients' movement). So a player feels exactly one push per tick and nothing is pushed twice. The client reads the synced angle and power.
- Creative-mode players are skipped on both sides (`player_game_mode`).
- Blade: `ModelFan` draws 8 `outline` parts, `stand`, `base` and `fan` (the blade). The blade rolls about z by `bladeRotation + bladeSpeed * partialTick`. Texture `openblocks:textures/models/fan.png`. Renderer `TileEntityFanRenderer` (bound in `ClientProxy` line 167). `render` (`ModelFan`) turns `fan` by `bladeRotation`.
- Settings: `fanForce` 0.05 (maximum push per tick, linear decay with distance; no further velocity cap: the push is at most 0.05 a tick, as in the original), `fanRange` 10.0 blocks, `isRedstoneActivated` true (category `fan`). Both are online-modifiable in the original (`@OnLineModifiable`).
- Recipe: see recipes.

### elevator teleport (ElevatorActionHandler)
- Key press (the client): `PlayerMovementManager.updateMovementState` (OpenModsLib, `openmods.movement`) runs once per client tick on the local player's movement input. A JUMP event fires when the jump flag is set and was not set the tick before; a SNEAK event the same for sneak. So the event is on the key-down edge, not while the key is held. The event is posted on the client's event bus; a cancelled event clears the key (the elevator does not cancel it: the jump or sneak still happens).
- Port: the client's edge is read from `movement_input` (hook client listen, the local player's input before it is applied). On a rising edge of jump or sneak, the client sends one payload with `send_payload_to_server` (host, `PayloadsClientHost`) declared with `add_payload` (registrar) with a server receiver: the payload carries only the type (JUMP goes UP, SNEAK goes DOWN). The server does not trust a position from the client: it takes the block under the player's feet (y = floor(feet y) - 1, the same cell the original sends) and handles the payload only when that block is an `IElevatorBlock` and the player is not riding (`entity_is_passenger`, host `EntitiesBackend`, `Entity.isPassenger`).
- Search (`findLevel`, from the elevator's y, one step per block, up to `elevatorTravelDistance` steps): step to y+delta (UP +1, DOWN -1). If the chunk is not loaded (`chunk_loaded` false), fail. Air: continue. Otherwise, if it is an `IElevatorBlock` with the same colour (`getColor`) and the player fits above it (`canTeleportPlayer` at y+1 upwards), return that level and its rotation.
- The search also stops at the world's height (decision 4: the elevator looks at most the world's height); the original's bound is `elevatorTravelDistance`.
- Non-elevator, non-air blocks: unless `elevatorIgnoreBlocks`, look up the block's action (`ElevatorBlockRules.getActionForBlock`): ABORT fails the search (null); IGNORE passes it without counting; INCREMENT (the default) counts it, and fails once the count exceeds `elevatorMaxBlockPassCount`.
- `canTeleportPlayer(world, x, y, z)`: the block is air or null: true. Else false unless `irregularBlocksArePassable` (default true), when the mean of the three edge lengths of the block's collision box is below 0.7 (`func_72320_b`: a carpet passes, a slab does not) or the box is null. The player's check covers `ceil(height)` blocks from y+1 upwards (height from the bounding box).
- XP cost (`checkXpCost`): when `elevatorXpDrainRatio` is non-zero and the player is not in creative: needed = `ceil(ratio * distance)` (distance = |feet y - target level|); if the player has less, no teleport; else take it. Default ratio is 0.0 (free).
- Teleport (`activate`): yaw set to the rotation's yaw when not NONE (EAST 90, NORTH 0, SOUTH 180, WEST -90); position: if `elevatorCenter` then (x + 0.5, level + 1.1, z + 0.5), else (current x, level + 1.1, current z).
- Sound: `openblocks:elevator.activate`, volume 1, pitch 1, at the player's position, heard by the players in range: `level_play_sound` (host, `LevelsBackendMut`, range 16 blocks as `ServerLevel.playSound(null, ...)`).
- The search and teleport are one pass: no recursion, no chained teleport, bounded by `elevatorTravelDistance`.

### elevator block rules (ElevatorBlockRules)
- Singleton `ElevatorBlockRules.instance`, registered on the event bus when either elevator is registered. Action enum: IGNORE, ABORT, INCREMENT (the config names are lowercase: `ignore`, `abort`, `increment`).
- Rules come from `dropblock.specialBlockRules` (`Config.elevatorRules`, empty by default): entries `modId:blockName:action`, while `id:<blockId>:action` has no handling in the Java and counts as an unknown block. A bad entry is logged and skipped; an unknown action is an error for that entry; a missing block is a warning (skipped). Rules rebuild when that config key changes (`onReconfig`).
- Default for a block with no rule: IGNORE when `elevatorIgnoreHalfBlocks` (default false) and the block is not a full cube; else INCREMENT.
- Port: the rules are read from the config at load; the lookup is cached per session. The `id:` form is a spec decision (the port's ids are namespaced).

### settings (Config, categories `dropblock` and `fan`)
- `searchDistance` (`elevatorTravelDistance`) 20: how far the elevator searches, in blocks.
- `ignoreAllBlocks` (`elevatorIgnoreBlocks`) false: no block limit between elevators.
- `ignoreHalfBlocks` (`elevatorIgnoreHalfBlocks`) false: half blocks do not count.
- `maxPassThrough` (`elevatorMaxBlockPassCount`) 4: solid blocks allowed in the way.
- `centerOnBlock` (`elevatorCenter`) false: move the player to the centre of the block.
- `specialBlockRules` (`elevatorRules`) empty: see the block rules.
- `elevatorXpDrainRatio` 0.0: XP per block of distance.
- `irregularBlocksArePassable` true: blocks whose box has a mean edge length below 0.7 are passable.
- Fan: `fanForce` 0.05, `fanRange` 10.0, `isRedstoneActivated` true (`redstoneActivatedFan`).

### recipes
Names: `field_150325_L` is wool, a block in a shaped recipe matches every colour (tag `minecraft:wool`); in a shapeless recipe only metadata 0 (white). `ingotIron` is `c:ingots/iron`. `field_151079_bi` is `minecraft:ender_pearl`. `field_150411_aY` is `minecraft:iron_bars`.
- `elevator`: shaped `www` / `wew` / `www`, w = wool (`minecraft:wool`, any colour), e = ender pearl (`minecraft:ender_pearl`). Output 1 elevator (metadata 0, WHITE).
- `elevator_rotating`: shaped `wiw` / `wew` / `wiw`, w = wool (any colour), i = iron ingot (`c:ingots/iron`), e = ender pearl. Output 1 (default colour: the tile entity's BLACK, but the output stack's metadata 0 gives WHITE when it is placed).
- `elevator_rotating`: shapeless `elevator` + `ingotIron` + `ingotIron`. The elevator matches metadata 0 only (WHITE). Output 1 with metadata 0 (WHITE): a white elevator in, a white rotating elevator out.
- `fan`: shaped `f` / `i` / `s` (one column, top to bottom), f = iron bars (`minecraft:iron_bars`, any metadata), i = iron ingot (`c:ingots/iron`), s = stone slab (`field_150333_U`, any stone slab: `minecraft:smooth_stone_slab` plus the other stone slabs the spec names). Output 1. (`Config.java` line 488.)
- Recipes are added only when the block exists (`!= null`). The port always has the blocks, so the recipes are added.

### hooks
- Key press (client): `movement_input` (hook client listen). The payload: `send_payload_to_server` (host) with a payload declared by `add_payload` (registrar, server receiver). The server side reads the payload in its receiver.
- Feet block (server): `entity_on_block` (host, `Entity.getOnPos`, the solid block under the entity).
- Teleport: `entity_teleport_to` (host, `Entity.teleportTo`, places the player and tells them) for the same level; `entity_set_rotation` (host) for the yaw.
- Sound: `level_play_sound` (host, `LevelsBackendMut`) at the player's position.
- Chunk-loaded check before the search reads a block: `chunk_loaded` (host, `LevelsBackend`).
- Elevator block rules: no hook; a plain config read.
- Fan push (server): `level_entities_in` (host, entities whose boxes meet the search box) for the search; `entity_push` (host, `Entity.push`, delta = (fx, 0, fz)) for every non-player entity.
- Fan push (client): `block_entity_client_tick` (hook client listen, the client's copy of the fan at `pos`); `push_player` (host, `PlayersClientHost`) for the local player.
- Creative-mode test on a player: `player_game_mode` (host, `PlayersBackend`).
- Fan redstone power input (0-15 from the neighbours): `level_best_neighbor_signal` (host, the strongest power reaching the block from its six neighbours). Whether it equals 1.7.10's `getBlockPowerInput` is not checked.
- Fan placement yaw: `set_placed_by` (hook server listen, block part) and `on_block_placed_by` (item part) carry the placer; the placer's yaw read is `entity_rotation` (host, `getYRot`).
- Fan server tick: `block_entity_tick` (hook server listen, block_entity part).
- Fan renderer: `block_entity_submit` (hook client listen), `block_entity_view_distance` (hook client collect, default 64), `block_entity_render_bounding_box` (hook client collect) for culling.
- Fan redstone update on a neighbour change: `neighbor_changed` (hook server listen, block part).
- Rotating elevator colour: `set_placed_by` (block part) for the placement colour; `canUpdate` is false, so no `block_entity_tick` is needed.

### gaps to file
- None found for this part: chunk-loaded, power input, game mode, the key press (`movement_input`), the payload path and the sound all have hooks.

## For base
What the base part supplies (none of these is in this part's `files`):
- Display names of `elevator`, `elevator_rotating` and `fan`: the original's lang keys are not in the decompile (not checked); base reads them from the jar's `en_US` lang.
- Creative tab OpenBlocks: the elevator's 16-colour item (`ItemElevator`), the rotating elevator (its item is the same 16 colours) and the fan's default item.
- Textures in `mods/openblocks/asset-map.json`: `openblocks:elevator` (the `elevator` texture), `openblocks:elevator_rot` (the rotating top face), `openblocks:textures/models/fan.png`.
- Sound event `openblocks:elevator.activate` in the sounds file.
- Harvest tool and level: none is set in the Java; base's rules for rock and circuits materials decide (not checked).
- Tag files: none new from this group's Java (the elevator and fan carry no harvest tool call in the constructors).
