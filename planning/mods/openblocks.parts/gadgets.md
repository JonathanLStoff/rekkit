# OpenBlocks: group `gadgets` (part gadgets)

Eight hand items, the dropped brick (`BrickManager`, with the tasty clay that adds to it and the B key that drops it), the first-join info book grant, the lore generator, and the sound events the sonic glasses draw. No block, no block entity, no entity. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`; OpenMods helpers under `assets/decompiled/OpenModsLib-1.7.10-0.10.1/openmods/`. Registry: `OpenBlocks.java` lines 560-561 (sonicglasses), 574-575 (slimalyzer), 592-593 (tasty_clay), 598-599 (cursor), 600-601 (info_book), 602-603 (devnull), 606-607 (pedometer), 610-611 (wrench); the brick achievement and stat 269-281.

Vanilla names: a `field_...` code is looked up in `planning/mods/openblocks.names.md` (1.7.10 names). The names used below are those of that table.

Left out: the changelog pages (`ChangelogBuilder`, `ChangelogPage`, `GuiInfoBook.createChangelogPages`, and the `latestChangelog` tag in `EntityEventHandler`). The MetasGeneric `cursor` metadata is left out (decision 1); the `cursor` item here is `ItemCursor`, a separate registered item. The info book's block and item pages come from `PageBuilder` (other groups' content).

## Settings (Config.java)

| Key (category / name) | Field | Default | Note |
|---|---|---|---|
| `features` / `infoBook` | `spamInfoBook` | true | Every player gets the info book on first join (see the info book join feature). On-line modifiable. |
| devnull (comment at 365) | `devNullSneakGui` | true | Right click in air opens the devnull's screen only while sneaking. |
| `cursor` / `cursorMaxDistance` | `cursorDistanceLimit` | 64 | Max distance the cursor reaches. Decision 4: the default stays 64, the port cuts it at 128. |
| `glasses` / `opacity` | `sonicGlassesOpacity` | 0.95 | 0.0 no change to the world, 1.0 fully obscured. On-line modifiable. |
| `glasses` / `useTexture` | `sonicGlassesUseTexture` | true | Obscure with the texture `glasses_obsidian.png` instead of a flat colour. |
| `loot` / `sonicGlasses` | `sonicGlassesLoot` | false | Adds the glasses to the dungeon chest. |
| `tomfoolery` / `sillyLoreDisplay` | `loreDisplay` | 1 | Lore tooltip: 0 hidden, 1 visible with ALT, 2 always (read by the enchant group's LoreFlimFlam). |
| brick key | `soSerious`, `fartTypying` | not checked | Read by the brick key's test; their defaults are not in the read lines. |

Config lines read: 136-141, 177-180, 243-245, 313-315, 324-327, 365-367.

## Recipes (Config.java)

Shaped recipes match a block by any colour, an item stack by its exact metadata (the names file's rule). Shapeless recipes match a block or item by metadata 0 only.

| Item | Recipe | Lines |
|---|---|---|
| slimalyzer | shaped, `igi` / `isi` / `iri`: `i` ingotIron (`c:ingots/iron`, 6 cells), `g` paneGlass (`c:glass_panes`), `s` slimeball (`c:slime_balls`), `r` dustRedstone (`c:dusts/redstone`) | 711-716 |
| pedometer | shaped, `www` / `rcr` / `www`: `w` plankWood (`minecraft:planks`, 8 cells), `r` dustRedstone, `c` clock (`field_151113_aN`) | 814-818 |
| devnull | shapeless, cobblestone (`c:cobblestones`) + apple (`field_151034_e`) -> 1 devnull | 803-806 |
| tasty_clay | shapeless, clay_ball (`field_151119_aD`) + milk_bucket (`field_151117_aB`) + brown dye (`ColorMeta.BROWN` on `field_151100_aR`, meta 3) -> 2 tasty clay | 789-792 |
| wrench | shaped, `i i` / `iii` / ` i `: `i` ingotIron (6 cells); the original's `iii` / `iii` is vanilla's iron bars, changed by the user's decision | 833-835 |
| info_book | shapeless, clay_ball (`field_151119_aD`) + book (`field_151122_aG`) -> 1 info book | 799-801 |
| cursor | shaped, `w  ` / `www` / `www`: `w` a white wool stack (`ColorMeta.WHITE` on `Blocks.field_150325_L`; an item-stack ingredient, so white only), 7 cells -> 1 cursor | 794-797 |
| sonicglasses | shaped, `ihi` / `oso` / `   `: `i` ingotIron, `h` iron_helmet (`field_151028_Y`), `o` obsidian (`field_150343_Z`), `s` stickWood (`c:rods/wooden`) | 657-663 |

Dropped brick: no recipe. The brick is the vanilla brick item (`field_151118_aC`).

## Systems

- `slimalyzer`: `ItemSlimalyzer` (the chunk-based detector; two states).
- `pedometer`: `ItemPedometer` and the tracker `PedometerHandler` (per-player state, data, speeds).
- `devnull`: `ItemDevNull` (one held stack, nesting depth, pickup absorb) and its screen `GuiDevNull`, container `ContainerDevNull`, renderer `ItemRendererDevNull`.
- `tasty_clay`: `ItemTastyClay` (food that adds one brick to the player).
- `wrench`: `ItemWrench` (rotates blocks by the clicked face).
- `info_book`: `ItemInfoBook` and the book screen `GuiInfoBook` with `IntroPage`, `TocPage`; the first-join grant in `EntityEventHandler`.
- `cursor`: `ItemCursor` (remembers a block, activates it from afar) and `GuiOpenHandler` (lets a held cursor open containers).
- `sonicglasses`: `ItemSonicGlasses` (helmet armour) and `ModelSonicGlasses`.
- `brick_manager`: `BrickManager` and `BowelContents` (the brick count per player; drop on death; drop on the BOO action) and the client key `KeyInputHandler` (B).
- `lore_generator`: `LoreGenerator` (names and lore sentences from grammars).
- `sound_events`: `SoundEventsManager` and `SoundIconRegistry` (the sounds the worn glasses show).

## Registry

Items (8): `slimalyzer`, `pedometer`, `devnull`, `tasty_clay`, `wrench`, `info_book`, `cursor`, `sonicglasses`. Each sets the `tabOpenBlocks` tab in its constructor (`ItemCursor` lines 18-21 too).

Screens (2): `GuiDevNull` (devnull, opened by `OpenBlocksGuiHandler` `GuiId.devNull`, `createDevNullContainer` 16-18, 39-44) and `GuiInfoBook` (info_book, client only).

Not registered here: the dropped brick (vanilla item), the lore (text).

## Hooks

Engine hooks found with `make hook-find`. A missing one is a follow_up to `horizon:`.

- `on_item_use_first` (server replace): wrench (`onItemUseFirst`), devnull (`onItemUseFirst`).
- `use_on` (both replace): devnull (`func_77648_a`, onItemUse), cursor (`func_77648_a`, records the block).
- `use_item` (both replace): pedometer, devnull, info_book, cursor (`func_77659_a`, onItemRightClick; the cursor's activation is server only).
- `use_duration` (both listen): the cursor's 50 ticks (`func_77626_a`).
- `can_eat_v2` (both replace): tasty_clay is always edible (`setAlwaysEdible`).
- `consume_effect` (server listen): tasty_clay adds one brick when eaten (`onFoodEaten`).
- `inventory_tick` (server listen): slimalyzer's check each tick (`func_77663_a`, server side).
- `item_model_select_property` (client listen): the slimalyzer's on/off icon by its damage; the pedometer's moving/still icon by the player's velocity (`getIcon`), through `item_model_property`.
- `client_tick_post` (client listen): the pedometer's per-tick update on the client for a hotbar stack (`updatePedometerData`, the Java's client-only path).
- `player_persistent_data` and `player_set_persistent_data` (host) plus `entity_constructing` (both listen): the per-player state (`Pedometer`, `Bowels`) kept with the player. The Java keeps them as extended properties (`registerExtendedProperties`); the engine's persistent player data is the nearest match.
- `living_drops` (server cancel): the brick drops on death (`onEntityDeath`).
- `entity_join_level` (server cancel): the first-join info book grant (`EntityEventHandler.onEntityJoinWorld`). `player_logged_in` (server listen) is the simpler option if the every-join timing is not needed; the flag makes both give once.
- `entity_play_sound` (host): `openblocks:slimalyzer.signal` at the entity, `openblocks:pedometer.use` at the player, `openblocks:best.feature.ever.fart` at the player.
- `chat_line` (host NetworkClientHost): the pedometer's chat lines, shown on this client only.
- `local_equipment` (host PlayersClientHost): the local player's helmet (armour slot) for the glasses' check.
- `play_sound_source` (client listen): the sounds the overlay records (after the engine set pitch, volume and position).
- `render_level_stage` (client listen): the overlay's dimming and sound icons.
- `mod_screen_open` (host ScreensClientHost): opens the book screen.
- `screen_render_foreground` (client listen): the book's foreground, where the book needs it.
- `register_special_model_renderer` (client listen): the devnull's renderer (cube and held stack).
- `menu_screen` (client replace, menu part): lays out the devnull container's screen (one big slot at slot 0).
- `menu_slot_rules` (both listen) and `menu_slot_pickup` (both listen): the devnull's one slot and the protected hotbar slot (`func_82869_a`: the player cannot take it).
- `container_opened` (server cancel): the cursor's `GuiOpenHandler` allows containers to open while the cursor is held (the Java sets `Result.ALLOW`; whether the hook can allow past a reach check is not checked).
- `register_key_mapping` (registrar) and `key_mapping_matches` (host ClientInputClientHost): the brick key.
- `client_tick_post` (client listen): the brick key's press edge, read each tick (the Java reads the key in `KeyInputEvent`; the port reads it per tick).
- `serverbound_packet_body` (server cancel): the BOO action the client sends to the server (`PlayerActionEvent`: a mod packet whose body is one type number).
- `living_swing` (host LivingBackendMut): the wrench's arm swing (`player.swingItem`, `func_71038_i`).
- `entity_is_shift_key_down` (host EntitiesBackend): the sneak check (`func_70093_af`, isSneaking).
- `player_container_open` (server listen): observed; not needed for the Java path.
- `item_container`, `item_container_insert`, `item_container_extract` (devnull): the one held stack (`ItemInventory(stack, 1)`, slot 0) lives in the item.
- `player_open_mod_menu` (devnull, from the right click in air, server) and `player_back_mod_menu_slots` (the devnull's one slot over its own storage, and the protected hotbar slot).
- `item_picked_up` (devnull, listen) with `item_entity_set_never_pickup` or the item entity change there: the absorb zeroes the picked stack when all of it fits.
- `level_use_item_on_block` (cursor, activation from a distance through the block's own use).
- `block_state_rotated` (wrench): the wrench turns a block by writing its state with another facing (the clicked face's rotation; `block_state_rotated` is the vertical-axis form).
- `level_seed` (slimalyzer): the per-chunk value is the seed-based arithmetic of the chunk (decision: the slime chunk rule), so the chunk read is deterministic.
- `head` display (sonicglasses): the glasses are worn in the head slot and drawn with their own model there (the `head` display of the item model).

Gaps (follow_ups for `horizon:`):

- `horizon: a stack's custom tag` - the cursor writes dimension, x, y, z and side into the stack's tag (`getItemTag`); no hook names a stack's tag. Not in the found list; the port needs an item data component for it.

## For base

Shared files this part needs from `base` (never in a ticket's `files`):

- Display names (en_US lang keys, `en_us.json`): slimalyzer, pedometer, devnull, tasty clay, wrench, info book, cursor, sonic glasses; the brick key `openblocks.keybind.drop_brick` and category `openblocks.keybind.category`; the info book pages' keys (`openblocks.gui.credits.*`, `openblocks.gui.bkey.*`, `openblocks.gui.restore_inv.*`, `openblocks.gui.config.*`, `openblocks.gui.blocks`, `openblocks.gui.items`, `openblocks.gui.misc`); the pedometer keys `openblocks.misc.pedometer.*` (spelled as the original: `straght_line_distance` and `straigh_line_speed` keep the typos); `openblocks.misc.hidden_lore` (enchant group).
- Creative tab `tabOpenBlocks`: all eight items.
- Textures (`asset-map.json`): slimeoff (slimalyzer off; the on icon name not checked), pedometer_still, pedometer_moving, devnull, devfull, devzerooverzero, yum_yum, info_book, glasses.png (`openblocks:textures/models/glasses.png`), glasses_obsidian.png, bookimage.png (`openblocks:textures/gui/bookimage.png`), wrench (`textures/items/wrench.png`).
- Sounds (`sounds.json`): `openblocks:slimalyzer.signal`, `openblocks:pedometer.use`, `openblocks:best.feature.ever.fart`.
- Tags: none of the eight items is a tool or a climbable block; `ItemWrench` is held full 3D (`func_77662_d`), a data flag, not a tag.

## Items

Every item below has two contract tickets, a data ticket `gadgets-<name>-content` and a code ticket `gadgets-<name>`.

### slimalyzer
- Class `ItemSlimalyzer` (extends `Item`). Registry `slimalyzer`, texture `slimeoff` (the `on` icon name: the names in `func_94581_a`, not checked). Tab `tabOpenBlocks`. Stack size: none set in the constructor, the item's default.
- Icons: damage 0 gives `off`, any other damage gives `on` (`getIconFromDamage`).
- Behaviour, server side only, each inventory tick (`func_77663_a`): a holder gives the chunk under it; `chunk.getRandomWithSeed(987234911L).nextInt(10) == 0` sets damage 1 (on), else 0 (off). So one chunk in ten is on. When damage goes from 0 to 1, `openblocks:slimalyzer.signal` plays at the holder (volume 1, pitch 1). No holder: damage 0.
- The state is the stack's damage, so every stack in one chunk shows the same state.
- Recipe: see the table. No settings.

### pedometer
- Class `ItemPedometer` (extends `Item`), max stack 1 (`func_77625_d(1)`). Registry `pedometer`, texture `pedometer_still`. Tab `tabOpenBlocks`.
- Icons: `openblocks:pedometer_moving` when the player's velocity squared (x, y, z) is above 0.01, else `openblocks:pedometer_still` (`getIcon`).
- Right click in air (`func_77659_a`): the client acts; the server plays `openblocks:pedometer.use` at the player (volume 1, pitch 1). Sneaking resets the tracking and says `openblocks.misc.pedometer.tracking_reset`. Not sneaking and not running: start (`state.init`), says `tracking_started`. Running: the data, as chat lines (on the client):
  - `start_point`: three numbers `%.1f` (x, y, z of the start);
  - `speed` (current), `avg_speed`, `total_distance`, `straght_line_distance` (typo kept), `straigh_line_speed` (typo kept), `last_check_speed`, `last_check_distance`, `last_check_time`, `total_time`.
  - Units (OpenMods `Units`): distance `DistanceUnit.M` formats `%.0f m`; speed `SpeedUnit.M_PER_TICK` formats `%.2f m/tick`. Both are the unit's factor times the value.
- Per tick update (`func_77663_a`): on the client, for a stack in hotbar slots 0-8, `PedometerHandler.updatePedometerData(player)` runs.
### pedometer_tracker
- Class `PedometerHandler`, in the same ticket as the pedometer item:
  - Player state under the key `Pedometer`; created on demand (`getProperty`).
  - `PedometerState`: `totalDistance`, `startTicks`, `startPos`, `prevTickPos`, `prevTickTime`, `lastCheckPos`, `lastCheckTime`, `lastResult`, `isRunning`. `reset` clears all but the start (stops, last result null, last check null, prev tick null). `init` sets the start point, the start time and the last check to now, and running. `update` (only while running): adds the step to `totalDistance` and makes the new `PedometerData`. `saveNBTData` and `loadNBTData` key names: not checked in the read lines.
  - `PedometerData`: `startingPoint`, `totalTime` (ticks from start), `totalDistance`, `straightLineDistance` (start to now), `lastCheckDistance` (to `lastCheckPos`), `lastCheckTime` (ticks since the last check), `currentSpeed` (step / ticks). `averageSpeed` = totalDistance / totalTime, 0 at 0 ticks; `straightLineSpeed` = straightLineDistance / totalTime; `lastCheckSpeed` = lastCheckDistance / lastCheckTime, 0 at 0.
  - As read: `update` never moves `lastCheckPos` or `lastCheckTime` (set only in `init` and `reset`), so the last-check values measure from the start. The port keeps it and the contract says so.
  - Ticks: the level's tick count (`OpenMods.proxy.getTicks(world)`).
  - The state lives on the client only in the original (started by the client's right click, updated by its inventory tick). That is the design; the port keeps it.
- No settings.

### devnull
- Class `ItemDevNull` (extends `Item`), max stack 1 (`func_77625_d(1)`) in its constructor. Registry `devnull`. Tab `tabOpenBlocks`. Icons `openblocks:devnull` (transparent), `openblocks:devfull` (full), `openblocks:devzerooverzero` (overload).
- Holds one stack in its own tag: `ItemInventory(stack, 1)` reads the stack's tag (`ItemUtils.getItemTag`), slot 0 (the sub-tag key is in OpenMods `ItemInventory`).
- `STACK_LIMIT` 5 is declared; the read code does not use it (not checked elsewhere).
- Match for absorbing: same item, damage and NBT (`StackEqualityTesterBuilder`: useItem, useDamage, useNBT).
- Depth (`calculateDepth`): 1 for an empty or non-devnull stack, plus one per devnull held. The devnull's inventory accepts a stack only when its depth is below 7 (`DevNullInventory.func_94041_b`). Inserting a stack of depth above 5 gives the achievement `stackAchievement` (advancement hook not checked).
- Right click in air (`func_77659_a`, server): opens the screen when `devNullSneakGui` is off or the player sneaks. The container's protected slot is the devnull's own hotbar slot (`player.inventory.currentItem`).
- Right click on a block:
  - `onItemUseFirst` (server): with a block item inside, the target cell is the clicked block, except: a snow layer (`snow_layer`, `field_150431_aC`) makes the side up; a clicked block that is not replaceable moves the cell one step along the clicked face. If the block cannot be placed there (`World.canPlaceEntityOnSide` false), the click stops and returns true. If it can be placed, the click falls through to `func_77648_a`.
  - `func_77648_a` (onItemUse): with a block item inside, its own onItemUse runs on the contained stack through `PlayerItemInventory(player, 1)` (the held slot); a count of 0 clears the slot and marks the inventory changed. With anything else inside, returns true and nothing happens.
- Pickup absorb (`onItemPickUp`, `EntityItemPickupEvent`): for each devnull in the player's inventory that holds a matching stack, `ItemDistribution.tryInsertStack(inventory, 0, picked, canMerge true)`: an empty slot takes up to the inventory's stack limit (the whole stack, then the picked count is 0); a matching slot takes up to its free space. If the picked stack is empty afterwards the search ends; otherwise, when a devnull absorbed something, the pickup is zeroed.
- Screen (`GuiDevNull`, `BaseGuiContainer`): one big slot (`GuiComponentPanel.bigSlot`) for slot 0. Container (`ContainerDevNull`): one slot at (80, 22); the player's inventory from (8, 55); the protected slot cannot be taken or dropped (`func_75144_a` with modifier 2, and the slot's `func_82869_a`).
- Renderer (`ItemRendererDevNull`, client): the cube (display list) in hand and on the ground, with a block item inside drawn small on top (`renderInHandStack`). In the inventory: the transparent icon, the held stack's icon and its count (`renderInventoryStack`). A counter stops recursion at depth 5 (`counter.enter() < 5`): past it, the inventory shows the overload icon (`renderOverload`).
- Settings: `devNullSneakGui`.

### tasty_clay
- Class `ItemTastyClay` (extends `ItemFood`): `super(1, 0.1F, false)`: food 1, saturation 0.1, not wolf food. `setAlwaysEdible` (`func_77848_i`). Registry `tasty_clay`, unlocalized `tasty_clay`, texture `yum_yum`. Tab `tabOpenBlocks`. Stack size: the item's default.
- Eaten (`onFoodEaten`, `func_77849_c`, no side check): `BrickManager.getProperty(player)` (if present) gets `brickCount++`.
- Recipe: see the table.
- Hooks: `can_eat_v2` (always edible), `consume_effect` (the brick), `use_duration` (food time: the item's default).

### wrench
- Class `ItemWrench` (extends `Item`), max stack 1 (`func_77625_d(1)`), held full 3D (`func_77662_d` true). Registry `wrench`. Tab `tabOpenBlocks`. Texture: the registry gives none (default).
- Sneak-only blocks (`sneakOnly`, filled in the constructor): `BlockLever`, `BlockButton`, `BlockChest` (their ids are not in the names table; the port maps them to the lever, button and chest blocks). A non-sneaking click on one of them is left to the block.
- `doesSneakBypassUse` true: a sneaking player's wrench click reaches the wrench first (`right_click_block` is the nearest hook; the exact semantics are not checked).
- Click (`onItemUseFirst`): no block -> nothing. A sneak-only block without sneaking -> nothing. Else the clicked face is the rotation axis (`ForgeDirection.getOrientation(side)`); when the block's `getValidRotations` contain it and `block.rotateBlock` on it succeeds, the player swings (`func_71038_i`) and the click is consumed on the server (returns `!isRemote`, so the client returns false). Otherwise nothing.
- The turn is written as the block's state with another facing (`block_state_rotated`); the block's valid rotations come from its own code.
- Recipe: see the table. No settings.

### info_book
- Class `ItemInfoBook` (extends `Item`), tab `tabOpenBlocks`. Registry `info_book`, unlocalized `info_book`, texture `info_book`.
- Right click in air (`func_77659_a`): on the client only, opens `GuiInfoBook`; returns the same stack.
- Screen `GuiInfoBook` (a `ComponentGui`, root `GuiComponentBook`, `createRoot` 67-114). Pages in order:
  1. a blank page, then `IntroPage` (an image 95 x 70 from `openblocks:textures/gui/bookimage.png`, UV rectangle in `iconImage`);
  2. credits (`TitledPage` `openblocks.gui.credits.title` and `.content`);
  3. contents, `TocPage` (margin 20, line width 140, start height 70, line height 15): one line per section with its page;
  4. section `openblocks.gui.blocks`: the block pages from `PageBuilder` (other groups), then aligned to even;
  5. section `openblocks.gui.items`: the item pages from `PageBuilder`;
  6. section `openblocks.gui.misc`: config page (`openblocks.gui.config`); restore-inventory page with a folder button (`openblocks.gui.restore_inv`, the save folder from `getSavePath`); the B-key page (`openblocks.gui.bkey`); the unstable page (`openblocks.gui.unstable`, only when the explosive enchantment exists), the last-stand page (`openblocks.gui.laststand`) and the flim-flam page (`openblocks.gui.flimflam`), each only when its enchantment exists (enchant group);
  7. section `openblocks.gui.changelogs`: left out.
- The book's size is the built book's width and height.
- Hooks: `use_item`, `mod_screen_open`, `screen_render_foreground`.

### info_book_join
- `EntityEventHandler.onEntityJoinWorld` (`EntityJoinWorldEvent`, lines 65-89): when `spamInfoBook` is on, the world is server side, and the joining entity is a player: the player's persistent tag `OpenBlocks` (`PlayerUtils.getModPlayerPersistTag`) is read; if `givenManual` is not set and the info_book item exists, a new info book goes into the player's inventory (`inventory.addItemStackToInventory`); if the inventory is full it is dropped at the player's feet (`BlockUtils.dropItemStackInWorld`). Then `givenManual` is set true.
- Each player gets it once, whatever the number of joins. The changelog tag `latestChangelog` in the same handler is left out.
- Hook: `entity_join_level` (server cancel); `player_logged_in` is the simpler option (the same result, since the flag guards it).

### cursor
- Class `ItemCursor` (extends `Item`). Registry `cursor`. Tab `tabOpenBlocks`. Max use duration 50 ticks (`func_77626_a`).
- Use on a block (`func_77648_a`, both sides): writes dimension, x, y, z and the clicked side into the stack's tag (`ItemUtils.getItemTag`); returns true.
- Right click in air (`func_77659_a`, server only): when the stack's tag has x, y, z and dimension, the player is in that dimension and the block is loaded (`world.func_72899_e`), `clickBlock`:
  - the block is not air and the player's distance to it is below the cursor distance limit: 64 by default, cut at 128 (decision 4);
  - creative: `block.onBlockActivated(world, x, y, z, player, side, 0, 0, 0)` runs, free;
  - survival: cost = `(int) max(0, distance - 10)` experience points; when `EnchantmentUtils.getPlayerXP` (levels plus progress) is at least the cost, the block is activated and `addPlayerXP(-cost)` takes the cost away. Otherwise nothing.
- Port: the cut at 128 is the bound on the distance setting, so a huge setting cannot stall the game (policy 2).
- `GuiOpenHandler.onGuiOpen`: while the held (main hand) stack is the cursor, the container open is allowed (`Result.ALLOW`).
- Recipe: see the table. Settings: `cursorDistanceLimit`.

### sonicglasses
- Class `ItemSonicGlasses` (extends `ItemArmor`): `super(ArmorMaterial.IRON, 2, 0)`: iron armour material (its durability and defence numbers are the material's, not read here), render index 2, armour type 0 (helmet). `isValidArmor` only for type 0. Registry `sonicglasses`. Tab `tabOpenBlocks`.
- Worn in the helmet slot. The armour model `ModelSonicGlasses` (a `ModelBiped`: an 8 x 8 x 8 head, a 10-wide bar, two lens frames, arms off; the head part is drawn, `DELTA_Y` 0). Armour texture `openblocks:textures/models/glasses.png` (`getArmorTexture`). The model is kept on the item.
- Loot: with `sonicGlassesLoot`, the glasses go into the dungeon chest (min 1, max 1, weight 2).
- Recipe: see the table. Settings: the three glasses keys.
- The worn effect is `sound_events`, a separate ticket.

### brick_manager
- `BrickManager` (`rubbish` package; key `Bowels`). Per-player `BowelContents` with `brickCount`, saved as `Bricks` (`saveNBTData`/`loadNBTData`).
- Created for each player when constructed (`onEntityConstruct`, `EntityConstructing`).
- Death (`onEntityDeath`, `LivingDropsEvent`, server only): `min(brickCount, 16)` bricks (`createBrick` each) join the drops.
- The BOO action (`onPlayerScared`, `PlayerActionEvent` type BOO from the client, server side): `openblocks:best.feature.ever.fart` plays at the player (volume 1, pitch 1). When `canDropBrick` is true (creative, or one brick taken off the count), a brick is dropped with pickup delay 20 (`drop.field_145804_b = 20`), the achievement `brickAchievement` and the stat `brickStat` +1 (`openblocks.dropped`).
- `createBrick`: a brick (`field_151118_aC`) from `ItemUtils.createDrop(dropper, brick)`, put 0.75 blocks behind the dropper (direction `(cos, sin)(yaw in radians - pi/2)`), velocity 0.5 that way and 0.2 up.
- `soSerious`/`fartTypying`: see the settings table.

### brick_key
- Key mapping `openblocks.keybind.drop_brick`, default key code 48 (B), category `openblocks.keybind.category` (`KeyInputHandler` line 25-26).
- Edge: the press counts once; the flag is cleared when the key is up (`brickKeyPressed`). On the press edge, when `isNastyStuffAllowed()` (not `soSerious`, and `fartTypying` or no screen open), it sends `PlayerActionEvent(BOO)` to the server (`sendToServer`).
- The event is one type number (`ByteUtils.writeVLI` of the type's ordinal; BOO is 0).

### lore_generator
- Class `LoreGenerator` (`rubbish` package, static).
- `generateName()`: a hero-style name from the grammar `createHeroGenerator` (lines 31-175), no parameters.
- `generateLore(playerName, itemName)`: a lore sentence from `createLoreGenerator` (lines 177-304), parameters `player` and `item`.
- `generate`: the output is capitalised, and runs of whitespace are cut to one space.
- Users: `LoreFlimFlam` (enchant group: `SillyLore` lines, split into 30-character words) and `RenameFlimFlam` (a name cut to 64 characters).
- Randomness: one shared unseeded `Random`; the port uses the engine's RNG.
- `main(argv)` (306-316) prints the combination count: a dev tool, not ported.
- The grammars are the data. Their library is OpenMods' `IGenerator` (`generate(random, params)`, `count()`), read in OpenModsLib; the port writes its own template generator.
- No engine hook.

### sound_events
- `SoundEventsManager` (client singleton `instance`). Registered on the event bus only when the sonic glasses item exists (`ClientProxy` 196-198). `init()` registers the icons.
- Worn check (`isPlayerWearingGlasses`): the local camera entity's helmet (slot 3) holds an `ItemSonicGlasses`.
- Sound started (`onSoundEvent`, `PlaySoundEvent17`), when worn: the icon is `icons.getIcon(sound's id)`; a `SoundEvent` holds the sound, the icon, size `ln(volume + 1)` and the sound's position.
- Each client tick (`tickUpdate`): each event updates against the sound handler and is removed when no longer alive.
- Render (`renderEvents`, world last): only in first person (third-person option 0) and while worn: the world is dimmed (`dimWorld`, 90-154: opacity, or the texture branch when `sonicGlassesUseTexture`), then each event's icon is drawn as a billboard at the sound's position relative to the camera's interpolated position, with its alpha for the partial tick.
- `SoundIconRegistry` (443 lines, 16 methods): `registerDefaults` maps sound ids to icons by category (`MappedCategory`), mob sounds (`MobSounds`) and paths to skip (`SkipPath`); block icons from `makeBlockIcon`. The table is for the sound-overlay ticket to read in pieces.
- Settings: `sonicGlassesOpacity`, `sonicGlassesUseTexture`.

## Watch for

- `dimWorld` and the icon table are big: the sound-overlay ticket reads them in pieces.
- `cursorMaxDistance` is cut at 128 (decision 4).
- The pedometer's last-check values are as read; do not change them silently.
- The devnull's protected slot, insert depth 7 and achievement depth 5 are exact.
- The brick key is edge-triggered: one BOO per press.
