# OpenBlocks: group `sleep` (part sleep)

One item, the sleeping bag (`sleepingBag`), and the asm patch that lets a player sleep in it. No block, no tile entity, no screen, no entity. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. Registry: `OpenBlocks.java` 578-579 (`@RegisterItem(name = "sleepingBag", unlocalizedName = "sleepingbag", textureName = "sleepingbag")`). Id in the port: `sleeping_bag` (the merged outline's id; the registry name lowercased, with the underscore the outline uses). Display name: from the jar's lang file, copied by `base-content` (not checked here).

## Engine features already found

- Sleep in a bed: `living_start_sleeping`, `living_set_sleeping_pos`, `living_clear_sleeping_pos`, `living_stop_sleeping`, `living_is_sleeping`, `living_sleeping_pos`. Their docs take a bed (the bed whose head `pos` names; a bed without a sleep shape is refused). None sleeps a player at a bare position.
- Bed checks and events: `can_player_sleep` (problems `too_far_away`, `obstructed`, `not_possible_now`, `not_safe`, or none; a mod may set none or refuse), `player_bed_enter` (cancel), `player_bed_leave` (heard first, still asleep there).
- Night: `sleepers_needed`, `player_deep_sleep` (100 ticks), `player_counts_for_sleep`, `sleep_status_announce`, `sleep_finished_time`.
- Continue and wake: `can_continue_sleeping` (replaces the check that a sleeper may go on, run each tick).
- Pose: `entity_pose` (`sleeping`), `living_dimensions_for_pose` (the sleeping box 0.2).
- Not found: an "is in bed" check a mod can answer for its own item (`isInBed`); a class patch of the engine. Searched with "in bed", "start sleeping", "sleep in", "stop sleep", "sleeping pos". See the gap below.

## Items

### sleeping_bag (class `ItemSleepingBag`, extends `ItemArmor`)

- Constructor (51-54): `ArmorMaterial.IRON`, render index 2, armour type 1 (chest). Creative tab `OpenBlocks.tabOpenBlocks` (base's). Stack size 1 (an armour item). Durability: the iron chest value of the material, not checked here. Whether the bag takes damage while worn (vanilla armour damage): not checked.
- Only the chest slot: `isValidArmor` (86-88) is true for armour type 1 only.
- Constants: tags `Spawn`, `Position`, `Sleeping`, `Slot`. Texture `openblocks:textures/models/sleepingbag.png` (56-58, the same for every slot).
- Model (61-63): `ModelSleepingBag.instance` for the chest slot, null otherwise.

### Right click (`func_77659_a`, 65-84), server only

- Copies the bag and writes its `Slot` tag: the hotbar index the player holds (`inventory.currentItem`, 0-8).
- Puts the copy in the chest slot (`field_71071_by` armour slot 2, the chest).
- If the chest held a piece, the old piece comes back as the used stack, so it takes the bag's place in the hand.
- If the chest was empty, the hand's bag stack is set to size 0: one bag is used up.
- The client returns the stack unchanged (no change on the client side).
- Nothing is checked yet about whether the player may sleep: that happens on the next tick (below). So a bag right-clicked where sleep is refused is worn for one tick and then comes off.

### The tick after (`onArmorTick`, 90-117), server player only, every tick while worn

Branches, in order, only when the player is not asleep (`!isPlayerSleeping`):

1. `IsInBedHookSuccess` false (the asm patch did not apply): message `openblocks.misc.sleeping_bag_broken`, the bag comes off. The player never sleeps.
2. Tag `Sleeping` set (the player woke from the bag): restore spawn, restore position, remove the `Sleeping` tag, the bag comes off.
3. Otherwise try to sleep at the player's block (`floor` of x, y, z): if `canPlayerSleep` says yes, store the spawn, store the exact position, set `Sleeping` true, `sleepSafe`. If no, the bag comes off.

### Can the player sleep here (`canPlayerSleep`, 153-184)

- Refuses silently (false, no message) when the player is asleep or not alive.
- Ground: the block at the feet cell must have no collision box or be air (`isNotSuffocating`, 197-199), and the block under must have a box of at least 0.5 in x, y and z (`isSolidEnough`, 201-212). Failing either: message `openblocks.misc.oh_no_ground`, refused.
- `vanillaCanSleep` (134-151), in this order, first hit wins: Forge's `PlayerSleepInBedEvent` (a result set there is used); the dimension has no sky (`NOT_POSSIBLE_HERE`, no message); daytime (`NOT_POSSIBLE_NOW`); any `EntityMob` in the box x±8, y±5, z±8 (`NOT_SAFE`); else `OK`.
- The status goes to `SleepingBagUseEvent` (the API event, `openblocks.api`; not ported, see decision 2 in the groups file) with the chat from `findDefaultChatComponent` (186-195): `NOT_POSSIBLE_NOW` gives vanilla's `tile.bed.noSleep`, `NOT_SAFE` gives `tile.bed.notSafe`, every other status gives no message.
- The event result: ALLOW, sleep. DEFAULT: show the chat if any, sleep only if the status is `OK`. DENY, or anything else: show the chat if any, refuse.
- Port: the refusal reasons map to the engine's `can_player_sleep` problems: `not_possible_now` (daytime, the chat `tile.bed.noSleep`), `not_safe` (mobs, `tile.bed.notSafe`), `obstructed` and `too_far_away` have no Java counterpart here (the bag's own ground check is the `oh_no_ground` message). `NOT_POSSIBLE_HERE` (no sky) has no message in the Java and keeps none in the port.

### How the player sleeps (`sleepSafe`, 119-132)

- Dismounts if riding (`func_70115_ae`, then mount null).
- Sets the vanilla `sleeping` flag true and `sleepTimer` 0 (via `FieldAccess`, names in the code: `sleeping`, `sleepTimer`; not in `names.md`, not checked there).
- Sets `playerLocation` to the floor block x, y, z (the bed-like spot), zeroes the velocity.
- Updates the world's sleeping flags (`world.func_72854_c`), so the sleepers count for the night (the vanilla count runs off that flag).
- Sends `S0APacketUseBed` to the player and to the players tracking it.
- The player stays where they stand: there is no bed block and no move. The bag does not place a block.

### Waking, spawn and position

- The bag does not wake the player. The game wakes them (morning, or any vanilla rule, not checked here). The bag reacts on the next tick (branch 2 above).
- Spawn: `storeOriginalSpawn` (271-276) keeps the player's bed location (`getBedLocation` of the dimension) in the tag `Spawn` if there is one. `restoreOriginalSpawn` (278-284) sets it back (`setSpawnChunk`, not forced) and removes the tag. If there was no bed location, nothing is stored or restored. The bag never sets a spawn point of its own.
- Position: `storeOriginalPosition` (286-288) keeps the exact x, y, z in tag `Position`. `restoreOriginalPosition` (290-296) moves the player back there and removes the tag.
- The `Sleeping` tag is removed when the bag comes off.

### Getting out (`getOutOfSleepingBag`, 264-269, and `tryReturnToSlot`, 241-262)

- If the chest holds a bag: try to return it to the hotbar slot in its `Slot` tag (0-8). The tag is removed first.
  - No `Slot` tag: the chest is cleared and the bag goes to the inventory (`addItemStackToInventory`).
  - The hotbar slot holds a chestplate: the chestplate goes back to the chest, the bag takes the slot. Done.
  - The hotbar slot holds another item: the chest is cleared, the bag goes to the inventory. No swap.
  - The hotbar slot is empty: the bag goes there.
- If the inventory has no room, the bag is dropped at the player's feet (`dropItemStackInWorld`).
- The chestplate in the chest (`isChestplate`, 214-228): an `ItemArmor` of type 1 that is not a bag.

### The asm patch (`openblocks.asm`, `OpenBlocksCorePlugin`)

- `OpenBlocksCorePlugin` (10-16) returns `OpenBlocksClassTransformer` as the transformer. It throws if OpenModsLib is not loaded (needs at least 0.7.1).
- `OpenBlocksClassTransformer.transform` (10-21): for class `net.minecraft.entity.player.EntityPlayer` only, applies `EntityPlayerVisitor` through `VisitorHelper`.
- `EntityPlayerVisitor` (9-41): finds `isInBed` (`()Z`, names `isInBed` / `func_71065_l`) and puts at its start: if `openblocks/Hooks.isInBed(this)` return true. Sets `IsInBedHookSuccess` true when it applies.
- `Hooks.isInBed` (6-10): `ItemSleepingBag.isWearingSleepingBag(player)`, that is the chest slot holds a bag.
- Game effect: while the bag is worn, the vanilla `EntityPlayer.isInBed` answers true. What the vanilla game does with it is not checked in this Java. The bag needs the flag to sleep at all; if the patch did not apply, the bag says `sleeping_bag_broken` and comes off.
- Port: there are no class patches. The engine has no is-in-bed answer a mod can give for a worn item (gap below). So branch 1 (the flag) has no equivalent yet; the port keeps the rule "the bag is worn and the sleep check passes" and does not reproduce the vanilla `isInBed` read.

### Drawn on the sleeper

- `ModelSleepingBag` (12-38, a `ModelBiped`, texture 128x64): `main` a panel 18x26x7 at the origin (`func_78789_a`), `pillow` 8x18x1 at z 3, turned 90 degrees on z. Drawn with `func_78088_a` (the two boxes at the scale).
- It is the chest armour model: drawn on the player as worn armour, with the same texture for every colour.
- `SleepingBagRenderHandler` (client, 11-16): for other players (`EntityOtherPlayerMP`) that are asleep and wear a bag, the render sets the player's `yOffset` to 1.7. The local player is not changed.
- Registered on the client only (`ClientProxy` 214-216) when the item exists.

### Recipe (`Config.java` 719-723)

- Shaped, 1 sleeping bag. Rows `cc ` / `www` / `ccw`: `c` = carpet (every colour: a shaped recipe matches every metadata, `names.md` line 37), `w` = wool (every colour, tag `minecraft:wool`).
- Port: wool by its tag, carpet by the carpet tag (not checked in `names.md`). Added only when the item exists.

### Settings

- None of its own. The item's `isConfigurable` is the default of `@RegisterItem` (not checked).

## Gap

- No host call sleeps a player at a bare position. The bag's sleep needs a bed (`living_start_sleeping`: "a bed without a sleep shape" is refused; `living_set_sleeping_pos`: "the bed `pos` names"). Nearest way: while the bag is worn and the checks pass, place a bed-like block of the mod (invisible, one cell) under the sleeper's head for the night, sleep them with `living_set_sleeping_pos` or `living_start_sleeping`, and take the block away on waking (`living_clear_sleeping_pos`). Differences: the Java never places a block and never moves the player; the engine would move the sleeper onto a block the port placed. The port needs `horizon: sleep at a bare position` (follow-up).
- No "is in bed" answer for a mod's worn item (the asm patch of `EntityPlayer.isInBed`). Follow-up `horizon: ...`.

## Sleep hooks the port uses

- `can_player_sleep` (the checks, problems as above), `player_bed_enter` (none needed by the Java; the port may leave it unused), `player_bed_leave` (the bag's `Sleeping` tag is removed on the next tick, so no hook is needed), `can_continue_sleeping` (not in the Java: vanilla's day rule applies), `player_counts_for_sleep` (the bag's sleepers count for the night, as the Java's flag does), `player_deep_sleep` (vanilla).
- `extend_poi_types`: not used. The bag is not a bed block and the Java gives it no POI.

## Conductor's answers (they win over the gaps above; there is NO engine gap)

- Sleeping at a bare position: `living_set_sleeping_pos(player, feet cell)` needs no bed and does not move the player. Each tick the engine asks `can_continue_sleeping`; its `problem` is then `NotPossibleHere` (no bed at the place). While the bag is worn, the mod sets `may_continue = Some(true)`, and `Some(false)` once it is day (`level_is_dark_outside` or its like), the bag is gone or the ground under the player is gone. No block is ever placed.
- The worn bag as an "in bed" answer: the same hook. No vanilla `isInBed` is needed.
- The sleeper counts for the night: `player_counts_for_sleep`, `sleepers_needed`; waking: `living_stop_sleeping` or `living_clear_sleeping_pos` where standing up beside a bed would move the player; the bag puts them back at the stored position as in the original.
- No spawn point is ever set. The stored one is only a safeguard and stays as it was.
- The rules ticket tests first, in the game, that a player sleeps through the night this way alone and with a second player.
