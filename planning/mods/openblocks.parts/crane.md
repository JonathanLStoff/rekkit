# OpenBlocks: group `crane` (part crane)

The crane backpack (worn in the chest slot), the crane control (the hand item that lengthens, shortens, picks up and drops), the magnet entity bound to the player, the block it carries (`EntityMountedBlock`), the whitelists that say what it lifts, the crane's drawing, and what happens to a carried thing when its magnet ends. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`:

- `common/item/ItemCraneBackpack.java` (22-81), `common/item/ItemCraneControl.java` (25-121), `common/CraneRegistry.java` (9-86), `common/MagnetWhitelists.java` (35-161)
- `common/entity/EntityMagnet.java` (29-338: base 29-245, `EntityPlayerTarget` 247-282, `IEntityBlockFactory` and `IOwner` 284-294, `PlayerBound` 296-337), `common/entity/EntitySmoothMove.java` (9-99), `common/entity/EntityMountedBlock.java` (8-28), `api/IMagnetAware.java` (3-5)
- `client/model/ModelCraneBackpack.java` (22-196), `client/renderer/entity/EntityMagnetRenderer.java` (11-48), `client/ClientProxy.java` (200-204)
- Registry: `OpenBlocks.java` 570-573 (items `craneControl`, `craneBackpack`), 344 and 345 and 346 (entities `Magnet` 703, `MountedBlock` 704, `Player-Magnet` 708), 351 (`MagnetWhitelists.instance.initTesters()`). Recipes: `Config.java` 690-709. Settings: `Config.java` 147-151 (crane), 349-353 (magnet).
- Library (OpenModsLib-1.7.10-0.10.1, under D:/Programming/rekkit): `openmods/entity/EntityBlock.java` (26-275, the carried block's base class), `openmods/entity/renderer/EntityBlockRenderer.java` (12-30), `openmods/utils/BlockManipulator.java` (14-101), `openmods/utils/ObjectTester.java` (8-91).

Not in this part: `common/item/MetaPointer.java` belongs to the `pointer` item (base's `generic_unstackable`, see `openblocks.md`); it is named here and written up with base. `common/item/MetaMiracleMagnet.java` is the `miracle_magnet` meta, left out (needs OpenPeripheral and turtles, decision 1). `EntityMagnet` used by `integration/MagnetControlAdapter.java` (ComputerCraft turtles) is left out: the base class registered as `Magnet` (703) exists only for turtles, so the port registers no entity 703.

Side notation: **owner** = the player wearing the backpack, on that player's own client; **server**; **other** = every other client. Crane code that runs on one side only is marked. The magnet's `func_70071_h_` (tick) branches on `isRemote`: server code sets the target and removes the magnet when it has no owner; both sides run the smoother.

Vanilla names: `planning/mods/openblocks.names.md`. Names not there are written as their code, marked "not in names.md".

## Overview of the crane's numbers (quick reference)

- Length of the line: 0.25 at rest, 10.0 at most; one step 0.1 a server tick while the control is held. (Java overshoots to 10.05, see decisions.)
- Magnet hangs 2.0 blocks in front of the player, at the head top minus the length.
- Carried: one entity or one block at a time (one rider per magnet, the Java's `field_70153_n`).
- Control use duration 72000 ticks (held until released); swing debounce 5 ticks.
- Magnet follow: server damp 0.5, cutoff 5.0, snap distance 128.0, minimal 0.01; client damp 0.25, cutoff 1.0, snap distance 8.0.
- Entity tracking: range 64, update every 1 tick, velocity sent (both magnet entities, numbers from `OpenBlocks.java` 344-346).

## craneBackpack (item)

- Class `ItemCraneBackpack` (extends `ItemArmor`, the vanilla armour base). Registry name `crane_backpack` (`OpenBlocks.java` 572, unlocalized `crane_backpack`, texture sprite `crane_backpack`). Creative tab `tabOpenBlocks`.
- Armour: `super(ArmorMaterial.IRON, 2, 1)`: iron material, armour type 1 = chest slot (only this slot accepts it: `isValidArmor` returns `armorType == 1`). The protection value and durability come from the iron material (vanilla, not in the jar: not checked here). Nothing in the Java slows the player: the item has no speed or jump effect, and the Java does not touch movement except the optional collision check below.
- Stack size: not set in the Java. Vanilla `ItemArmor` is stack 1 (not checked: vanilla class).
- Worn model: `getArmorModel` returns `ModelCraneBackpack.instance` for the chest slot (client only). Texture `openblocks:textures/models/crane.png` for the armour layer (`getArmorTexture`, any slot).
- Each tick it is worn (`onArmorTick`, both sides, the player's armour tick):
  1. `CraneRegistry.getData(player, true)` creates the player's crane data on both sides if missing (length 0.25, previous yaw and position taken from the player).
  2. Server only: `CraneRegistry.ensureMagnetExists(player)` (see the player magnet): the magnet is made when there is none, or replaced when the old one is dead or no longer valid.
  3. Collision check, only when `Config.doCraneCollisionCheck` (default false): see "Collision check".
- Worn test used by everyone: `isWearingCrane(player)` is true when armour slot 2 (vanilla `getCurrentArmor(2)`, the chest, `func_82169_q(2)`) holds an `ItemCraneBackpack`.
- Recipe (`Config.java` 698-709): shapeless, one backpack from `crane_engine` (`MetasGeneric.craneEngine`, base's material), `crane_magnet` (`MetasGeneric.craneMagnet`), `beam`, `beam`, `line`, `line`, `line` (`MetasGeneric.beam` and `MetasGeneric.line`), and `minecraft:leather` (`Items.field_151116_aA`, the vanilla leather, one id). Eight ingredients, no shaped form. The Java's shapeless recipe matches the stack's metadata 0 for each material (the port's materials are one id each).
- Not saved by the item: the backpack is an ordinary armour stack (its stack saves with the player's inventory, vanilla). The crane's runtime state (length, direction, magnet) is not in the item (see sync and save).

## craneControl (item)

- Class `ItemCraneControl` (extends `Item`). Registry name `crane_control` (`OpenBlocks.java` 570, unlocalized `crane_control`, texture sprite `manipulator_idle`). Creative tab `tabOpenBlocks`. Max stack 1 (`setMaxStackSize(1)`, `func_77625_d(1)`).
- Recipe (`Config.java` 690-696): shaped, rows `ili` / `grg` / `iri`: i = `c:ingots/iron`, g = `c:nuggets/gold`, l = `c:dusts/glowstone`, r = `c:dusts/redstone`. Result 1.
- Harvest: `canHarvestBlock` returns false (`func_150897_b`): a block that needs a tool, such as stone, breaks as slowly as by hand and drops nothing.
- Icon sprites (client only, `func_94581_a`): `openblocks:manipulator_down`, `openblocks:manipulator_up` (the extending state while held), `openblocks:manipulator_locked` (carrying), `openblocks:manipulator_detected` (something under the magnet). The base icon is `manipulator_idle`.
- Icon choice (`getIcon`, client, only when the holder wears the backpack and has crane data): while the control is the held item: `manipulator_down` when extending, `manipulator_up` when retracting; otherwise `manipulator_locked` when the magnet carries something, else `manipulator_detected` when the magnet is above a target (see `isAboveTarget`), else the base icon.

### Controls (the click table)

All clicks come from the holder's hand; the magnet is the holder's own (`CraneRegistry.getMagnetForPlayer`, which exists only while the backpack is worn).

| Click | Side | What it does |
|---|---|---|
| Right click, press (`func_77659_a`, `onItemRightClick`) | both (each side has its own crane data) | If crane data exists: `isExtending` = (`Config.craneShiftControl` ? the player is sneaking at this moment : not the previous value). Then the use starts (`setItemInUse`, duration 72000): the click is held. |
| Right click, held (`onUsingTick`) | server, each tick while held, and only for a server player (`EntityPlayerMP`) wearing the backpack | Length step: see "Crane length". |
| Left click, any (`onEntitySwing`, debounced) | both (the server gets the swing packet) | Calls `toggleMagnet()` on the magnet: picks up (nothing carried) or drops (something carried). |
| Left click on an entity (`onLeftClickEntity`) | server | Returns true: the attack does not happen; the control never hits an entity. |

- `onEntitySwing` debounce: `debouncerTime` keeps the tick of the last accepted swing per player (weak map); a swing within 5 ticks of it (`currentTime - lastClick <= 5`) is ignored. Accepted swings are more than 5 ticks apart.
- Control scheme, `Config.craneShiftControl` (key `boringMode`, default true, on-line modifiable): **true**: the direction is taken from the sneak state at the moment of the right click: sneaking extends the line (the magnet goes down), not sneaking retracts it (the magnet comes up); holding the click keeps going in that direction. **false**: every right click flips the direction (`!isExtending`), starting from retracting (`isExtending` false at the start).
- `Config.doCraneCollisionCheck` (key `doCraneCollisionCheck`, default false, not on-line modifiable): see "Collision check".

### Pick up and drop (`EntityMagnet.toggleMagnet`, `func_77659_a` is not used for it)

- If something is carried: `IMagnetAware.canRelease()` is asked of the carried thing when it implements the interface (only `EntityMountedBlock` does); a false answer keeps it. Otherwise the thing is released: it leaves the magnet at its own position (the Y is kept, so it does not move down). Returns true. Runs on both sides: the client releases on its prediction, the server is the authority. A block released this way is put down by its own tick (see the mounted block).
- If nothing is carried, server only: an entity is picked first when `Config.canMagnetPickEntities` (default true) and one is found; if none, a block when `Config.canMagnetPickBlocks` (default true) and one is found. Picked things are mounted on the magnet (`target.func_70078_a(this)`). On the client nothing is picked (the server does the pick and the entity link comes through the engine).
- Entity pick (`findEntityToPick`): the first entity of `detectEntityTargets()` (the list's order, not checked: the Java takes the first one the world returns).
- Detection box (`detectEntityTargets`): the magnet's bounding box grown 0.25 blocks in x and in z, its bottom lowered by 1 block (so it reaches one block below the magnet's feet, 0.25 on each side). The world's entity query excludes the magnet itself.
- Entity filter (`func_82704_a`, the magnet's selector): any `EntityLivingBase` (mobs and players, see lifted entities) or an entity the whitelist accepts. `PlayerBound` also refuses its own owner (`entity != owner`).
- Block pick (`createBlockEntity`, server): cell x = floor(magnet x), y = floor(magnet y - 0.5), z = floor(magnet z). The cell must be loaded and not air; then `MagnetWhitelists.testBlock` must accept the block (see whitelists). Then `EntityBlock.create(player, world, x, y, z, EntityMountedBlock.class)` (the library, see the mounted block) removes the block and makes the carried entity. The entity is put at (magnet x, magnet y + 0, magnet z) and spawned, then mounted. If the player (owner) is gone, `createByPlayer` returns null and nothing is picked.
- The rider's offset: `getMountedYOffset(rider)` is 0.5 for a player and 0.0 for anything else. A carried player sits 0.5 above the magnet's base; a carried block or mob sits at the magnet's base.
- Release is refused for a block when its cell is not air (`EntityMountedBlock.canRelease`: the cell floor(x), floor(y), floor(z) must be air). Players and mobs are always released (`IMagnetAware` is not implemented by them).
- `isLocked()` is true while something is carried (the control shows `manipulator_locked`).
- `isAboveTarget` is recomputed each server tick: true when `detectEntityTargets()` is not empty and `Config.canMagnetPickEntities` is true. Blocks never count as a target. The client computes it too (for the icon).
- Riding rules: `shouldRiderSit` false, `shouldDismountInWater` false, `canRiderInteract` false (the rider cannot use the magnet). The magnet's own `func_70042_X` (its rider offset) is `getMountedYOffset(rider)` (0.5 for a player, 0 otherwise, 0 with no rider).

## player_magnet (entity `EntityMagnet.PlayerBound`, id 708)

- Registry name `Player-Magnet` (`OpenBlocks.java` 346, id 708, tracking range 64, update frequency 1, velocity updates on). Entity class `EntityMagnet.PlayerBound` (extends `EntityMagnet`, implements `IEntityLoadListener`). Its owner is held in a weak reference; the target logic is `EntityMagnet.EntityPlayerTarget`.
- Size: 0.5 x 0.5 (`func_70105_a(0.5, 0.5)` in the constructor). `fixSize` each tick: with a rider, width = max(0.5, rider width) and height = 0.5 + rider height; without, 0.5 x 0.5.
- Created by `CraneRegistry.createMagnetForPlayer(player)`: `new PlayerBound(world, player)` (the owner target and the binding in the player's map), then spawned in the player's world. The magnet's first position is the target (`func_70107_b` at the owner's target).
- Life (`CraneRegistry.ensureMagnetExists`, server, each armour tick while worn): when the player has no magnet or the stored one is dead, a new one is made; when the stored one is alive but `isValid()` is false, it is removed and a new one is made.
- Validity (`EntityPlayerTarget.isValid`): the owner is still there (weak reference not cleared) and not dead, the magnet's world is the owner's world (`magnet.field_70170_p == player.field_70170_p`), and `ItemCraneBackpack.isWearingCrane(owner)` is true.
- Server tick (`func_70071_h_`): if the owner is null or not valid, the magnet removes itself and returns (its carried thing is not released by the Java: see the table of ends). Otherwise `smoother.setTarget(owner target minus (0, magnet height, 0))`.
- Owner target (`EntityPlayerTarget.getTarget`): x = player.x + 2.0 * cos((player yaw + 90) in radians), z = player.z + 2.0 * sin(the same); y = player.y + player height - the crane length (`CraneRegistry.getCraneMagnetDistance`: the length, 0.25 when the player has no data). So the magnet sits 2 blocks ahead of the player, its top `length` below the head top. The player height is the engine's (the Java reads `field_70131_O`; 1.8 vanilla, not checked here).
- Client: no owner, no target; the magnet follows the server's position through the smoother and spawn/position packets.
- Follow (the smoother, `EntitySmoothMove.MoveSmoother.update`, every tick, after `updatePrevPosition`):
  - d = target - position (per axis); lenSq = |d|^2.
  - if lenSq > snap^2 or lenSq < 0.01^2: snap to the target, motion zeroed. Snap distance 128.0 on the server, 8.0 on the client.
  - else: if |d| > cutoff, scale d to length cutoff (cutoff 5.0 server, 1.0 client); then move with collision by (motion + d * damp) (damp 0.5 server, 0.25 client). The motion fields are not updated by this move (only zeroed on a snap).
  - Effect on the server: the magnet closes half the gap each tick, at most 2.5 blocks a tick. Collision is the engine's normal entity move: the magnet stops against a solid block below or beside it.
- Spawn data (`writeSpawnData`): the magnet's `isMagic` (a boolean, false for `PlayerBound`) and the owner's entity id (an int, -1 when there is no owner). On a client, `readSpawnData` registers a load listener (`DelayedEntityLoadManager`) for the owner id; when that player entity loads, `onEntityLoaded` binds this magnet to the player in the client's map (`bindMagnetToPlayer`). Until then the client has no magnet for that player.
- Not saved: `func_70037_a` and `func_70014_b` are empty (`EntityMagnet`). A saved magnet reloads with no owner and removes itself on its first server tick (owner null). The next armour tick makes a new one if the player still wears the backpack.
- Not a mount: the magnet is never ridden (`shouldRiderSit` false); riders attach to it, see the pick and drop.
- Collision with the magnet itself: the Java sets no `canBeCollidedWith` override, so the engine's default applies (not checked); the magnet is not pushable or walkable (no override of `func_70104_M`/`func_70067_L`: default, not checked).
- Fall damage: `func_70081_e` (fall) is empty; the magnet takes none.
- `func_85032_ar` returns true and `func_90999_ad` returns false (both engine overrides; their meaning in the engine is not in names.md: not checked).
- Particles and sound: `isMagic` is false for the player magnet, so no portal particles (those are the turtle's magic magnet). None on the client.

## mounted_block (entity `EntityMountedBlock`, id 704)

- Registry name `MountedBlock` (`OpenBlocks.java` 345, id 704, tracking range 64, update 1, velocity on). Class `EntityMountedBlock` extends the library `openmods.entity.EntityBlock` and implements `IMagnetAware`.
- Base (`EntityBlock`, library): size 0.925 x 0.925 at construction; height is set every tick from the block's own height (`block.func_149669_A()`, name not in names.md: the block's maximum y, not checked here). Gravity is off (`hasGravity` false: the block does not fall), air resistance on (x, y, z motion * 0.98 each tick), no `shouldDrop` change (default true).
- State (answer 6: the whole block state, not a name and a number; see sync): the block state (set by `setBlockNameAndMeta` in the Java, one state id in the port) and the block entity's data (its NBT, server only; none for a plain block).
- `EntityBlock.create` (library, server, called from the pick): reads the block's name and meta; if the block has a tile entity, writes it to NBT (`saveWithoutMetadata`-like `func_145841_b`); then removes the block **silently** (`BlockManipulator.remove` with `setSilentTeRemove(true)`: spawn protection checked for the player, the Forge break event posted with exp 0, the tile entity removed without dropping its contents, then the cell set to air, which drops nothing). A cancelled break event, spawn protection, or a missing block returns null and the pick does nothing. Nothing is dropped and nothing is duplicated: the block exists only as this entity after the pick. Port (answer 7): the pick reads the block state and the block entity's data, removes the block without its side effects (a content drop would duplicate the items), exactly once, then spawns the entity; if the spawn fails, the block goes back exactly as it was. Tests count the items before, during and after.
- Tick (`EntityBlock.func_70071_h_`; `EntityMountedBlock` does not override it): if y < -500 it is removed. Otherwise: gravity (off), air resistance, previous position, `func_70091_d` move by motion (zero while carried, the vehicle moves it), height from the block. Then, server only, `shouldPlaceBlock()`: when true, `tryPlaceBlock`; if that fails `dropBlock`; then the entity is removed.
- `EntityMountedBlock.shouldPlaceBlock` (overrides the base): `ridingEntity == null` and server. So a carried block (riding the magnet) is never placed; a block that is not riding is placed on the server's next tick.
- Put-down (`tryPlaceBlock`, server, through a fake player from the pool): the cell (floor x, y, z) of the block is tried first, then the six neighbours in this order: up (0, +1, 0), north (0, 0, -1), south (0, 0, +1), west (-1, 0, 0), east (+1, 0, 0), down (0, -1, 0) (the offsets of Forge's `ForgeDirection` enum, not in the jar: taken as the standard values). For each cell that is air: `BlockManipulator.place(block, meta)` (spawn protection for the fake player, `setBlock` with flags 3, the place event, which restores the snapshot if cancelled). On success, when the stored tile entity exists: x, y, z are written into it, the placed block's tile entity reads it (`readFromNBT`), and the placement succeeded. The Java does not check whether the placed cell has a tile entity: a null there is a crash (port: guard). Port (answer 6): the placed state is fitted to its new neighbours (`level_update_from_neighbour_shapes`), so a half of a double chest placed alone becomes a single chest, and a waterlogged block placed dry.
- Drop when no cell works (`dropBlock`): the block as an item (`new ItemStack(block, 1, meta)`) at the entity, 0.1 speed; then the stored inventory: the Java checks `this.tileEntity instanceof IInventory`, but `tileEntity` is an NBT compound, never an inventory, so the check is always false and the stored contents are **not dropped** (Java bug, see decisions).
- Damage (`func_70097_a`, any source, server; the Java returns false = no hurt): `dropBlock` (the same drop, same inventory bug), then the entity is removed. So hitting a carried block breaks it into its item. Fire and lava never deal any: `func_70071_h_` does not call the base entity's tick (where lava hurts), puts the entity out every tick (`func_70066_B`), and the fire damage left in the move, `func_70081_e`, is empty. Of all blocks only a cactus hurts it.
- Collision: `func_70067_L` true while alive (collidable with entities), `func_70104_M` true while alive (pushable). A carried block therefore bumps into players and mobs; not checked whether the engine then pushes the magnet.
- Release (`canRelease`, `IMagnetAware`): the block's cell must be air (see the pick and drop).
- Save (base `EntityBlock` in the Java: `BlockName`, `BlockMeta`, `TileEntity`; port, answer 8): the block state and the block entity's data, with the chunk. On load the carried block is free (no link) and places itself by its own tick, or drops its item and its contents when no cell is free. The magnet link is not saved (answer 3, see the ends table).
- Sound and particles: none in the crane's classes or the library's `EntityBlock`/`BlockManipulator` (the placement's own sound is the engine's, not checked).
- Drawing: `EntityBlockRenderer` (library, registered in `ClientProxy` 203 for `EntityBlock.class`; a subclass uses the same renderer: the Java's lookup walks the superclasses, not checked for 1.7.10's `RenderManager`): translate (x, y + 0.5, z), rotate by the entity yaw about y, then the block drawn as an item-style cube (`renderBlockAsItem`; its 1.0 is the colour factor: the light is that of the entity's place) with the terrain atlas. The yaw is the one the entity had when it was made (0): the carried block does not turn. Port (answer 6): it draws the carried state, so a half chest is drawn as a single chest.

## Whitelists (`MagnetWhitelists`, `initTesters` at `OpenBlocks.java` 351, in preInit after the entity registrations)

Three lists: `entityWhitelist`, `blockWhitelist`, `tileEntityWhitelist`. An `ObjectTester` runs its testers in order; the first ACCEPT or REJECT wins, CONTINUE goes on, and the default when nothing answers is CONTINUE, which the check reads as not accepted (`check` is true only for ACCEPT). `ClassTester` accepts any object whose class is the given class or a subclass (`isAssignableFrom`).

### Entities (`entityWhitelist`, the magnet's selector also takes every `EntityLivingBase`)

1. `EntityItem` (dropped item entities): accepted.
2. `EntityBoat`: accepted.
3. `EntityMinecart` (and its subclasses, the carts): accepted.
4. Then `EntityRegisterEvent` is posted on the Forge bus: other mods may add classes (`addClass`, `addClassNames`). In this build: nothing else (the port adds only the three and the living rule).
- The magnet's selector: `entity instanceof EntityLivingBase || whitelist.check(entity)`.

### Blocks (`blockWhitelist`, for a non-container block)

Order, as the Java adds them:
1. Hardness below 0 is REJECT (`getBlockHardness < 0`, the unbreakable blocks such as bedrock). Port: `block_state_destroy_speed` below 0 (the engine's `destroyTime` -1 for bedrock).
2. Render type 0 is ACCEPT (`getRenderType() == 0`, the ordinary cube model in 1.7.10; which blocks have it is vanilla, not in the jar). Port mapping (answer 4): the block's collision shape is the full cube, or it is one of the kinds that were drawn like a cube without being one (leaves, slabs, carpets, snow layers and so on), but not a cube with a render type of its own (logs, hay, quartz block and pillar, pistons). The test reads the state's collision shape (`block_state_solid_render` is not enough: check the hook list with `make hook-find TEXT=collision` before the ticket).
3. `BlockSand` (and subclasses: sand, gravel) ACCEPT.
4. `BlockStairs` ACCEPT.
5. `BlockFence` ACCEPT (fences, the render type 11 blocks the rule 2 misses).
6. `BlockFenceGate` ACCEPT.
7. `Blocks.cactus` (`field_150434_aF`) ACCEPT by identity.
8. `BlockRegisterEvent` posted: other mods may add blocks (none here).
- Anything else: not accepted (iron bars, ladders, doors, torches and so on). The mod's own blocks have render ids of their own (`OpenBlock#func_149645_b`), so none is liftable but its ladder (`BlockLadder#func_149645_b` returns 0).

### Containers (`testBlock`, `BlockContainer` first)

- Air: not liftable.
- A `BlockContainer` (any block with a tile entity class in the vanilla sense): the tile entity must exist and must be an instance of one of: `TileEntityBeacon`, `TileEntityBrewingStand`, `TileEntityChest`, `TileEntityCommandBlock`, `TileEntityDispenser`, `TileEntityEnchantmentTable`, `TileEntityEnderChest`, `TileEntityFurnace`, `TileEntityHopper`, `TileEntityNote`, `TileEntityJukebox`. Any other container is refused, and the block list is not asked for containers (no fall-through).
- The tile entity whitelist has no register event (`TileEntityRegisterEvent` exists but is not posted).

A chest, a furnace, a hopper, a jukebox, a note block, a beacon, a brewing stand, a dispenser, an enchanting table and an ender chest can be lifted, and so can the blocks added since that extend these kinds in the game (trapped chest, dropper, blast furnace, smoker, copper chests) (answer 4). A stone, a plank, a sand, a stair, a slab, a carpet, a trapdoor, a button, a fence, a cactus, a glass or a leaf can be lifted; a log, a hay bale, a quartz pillar and a piston cannot. Bedrock cannot, and neither can a command block: its hardness is below 0, so the first rule refuses it (answer 4). An unlisted container (spawner, for instance) cannot.

## Lifted entities

- Any `EntityLivingBase`: mobs and players, except the owner of the magnet. Other players can be lifted, as in the original (answer 1).
- `EntityItem`, `EntityBoat`, `EntityMinecart` (and carts), plus what other mods add through the entity event (none here).
- Not liftable: projectiles, paintings, XP orbs, the magnet itself, the carried block (not living, not whitelisted), the glider and the luggage (not living; the luggage mob is living, so it is liftable as a mob).
- One carried entity or one block at a time (one rider per magnet).

## Crane length (`CraneRegistry.Data`)

- Per player per side: `length` (double), `isExtending` (boolean), `prevYaw`, `prevPosX`, `prevPosY`, `prevPosZ` (the collision check's last good place), `isDetected` (never written by the Java: unused). New data: length 0.25, previous place from the player.
- Constants: `MIN_LENGTH` 0.25, `MAX_LENGTH` 10.0, `LENGTH_DELTA` 0.1, `ARM_RADIUS` 2.0 (declared; the owner target uses the literal 2.0).
- Step (`updateLength`, server, each tick the right click is held and the player wears the backpack): if `isExtending` and length < 10.0: length += 0.1; if not extending and length > 0.25: length -= 0.1. So 0.1 blocks a tick (2 blocks a second), from 0.25 to 10.0 in 98 ticks, back in 98 ticks. Overshoot: the steps are 0.25 + 0.1n, so the last extension lands on 10.05 (the check is `< 10.0` before the step). The port clamps to [0.25, 10.0] (decision 3).
- Length is read by the owner target on the server only (`getCraneMagnetDistance`: the data's length, or 0.25 with no data). The client's length stays 0.25 and is not used for drawing: the client draws the magnet where the server's smoother puts it.
- Not saved: crane data lives in a weak-key map keyed by the player object; a new login makes a new player object, so the length starts again at 0.25 and direction at retracting.

## Collision check (`Config.doCraneCollisionCheck`, default false)

- Run in `onArmorTick` after the magnet step, on both sides, when the setting is on.
- Three probes, each a point at radius 2.0, 1.3333333333333333 and 0.6666666666666666 blocks, in the yaw + 90 direction, at height player y + eye height + 0.2 (eye height `func_70047_e`, engine), each tested as a box of half-width 0.1 for any collision (`world.getCollidingBoundingBoxes`).
- If any probe hits: the player's yaw and position are set back to the stored previous values and the motion is zeroed (the player is pushed back to where the arm was clear). Otherwise the stored previous values are updated to the current ones.
- Off by default: the arm passes through blocks.

## Sounds

- None. The crane's classes play no sound (checked: `EntityMagnet`, `EntityMountedBlock`, `EntityBlock`, `BlockManipulator`, `CraneRegistry`, both items, the model and the renderer). The carried block's placement or drop sound is the engine's.

## Drawing

### Backpack (worn, `ModelCraneBackpack`, client)

- A `ModelBiped` subclass, texture `openblocks:textures/models/crane.png`, texture size 128 x 64. Body (the biped chest, `field_78115_e`): box (-4, 0, -2) size 8 x 12 x 8 at texture offset (0, 0); the tower on the back: box (-1, -16, 6) size 2 x 24 x 2 at texture offset (32, 0).
- The arm: box (-1, 0, 1) size 2 x 2 x 42 at texture offset (0, 0), its pivot (0, -16, 7). Its yaw is the head yaw plus pi (`arm.rotY = pi + head.rotY`), so the arm points forward with the head.
- Crouch (`field_78117_n`, sneaking): arm z -0.15 and y -0.125. Standing: z 7.0, y 0.0.
- The backpack model is drawn as the chest armour of every player wearing it (any client): the body and the arm.

### First-person arm (owner's own view only)

- Event `RenderWorldLastEvent`, only when the game's third-person setting is 0 and the view entity is a player wearing the backpack: the arm model is drawn with the rotation -yaw about y, translate (0, 1.6, -1), its own yaw 0, scale 0.0625, lighting off. Then `drawLineFPP`.

### Line from the arm to the magnet

- Third person (`RenderPlayerEvent.Pre`, for every player wearing the backpack whose magnet this client knows): the arm tip: standing, from the player's position: x -= 0.45 cos(body yaw), z -= 0.45 sin(body yaw), y += 0.65, then the tip 2.4 blocks along the head yaw (x += 2.4 cos, z += 2.4 sin). Sneaking: y += 0.7 and the tip 2.0 blocks along the head yaw, no body offset. The angles are the body and head yaws in degrees plus 90, in radians, interpolated by the partial tick. Other players (`EntityOtherPlayerMP`): y += 1.62.
- The line goes from the arm tip to the magnet's top: (magnet x, magnet y + magnet height - 0.1, magnet z), interpolated by the partial tick. Drawn with lines of width 2.0, first a yellow dashed line (stipple 1365), then the two-pass `drawLine`.
- FPP line (`drawLineFPP`, local owner, first person): from the magnet's top (magnet y + height - 0.05) to a point 1.9 blocks ahead of the player 0.6 above the eyes (1.7.10's `posY` of the own player is the eye height), in the yaw + 90 direction.
- `drawLine` (two passes): black dashed (stipple factor 5, pattern 21845), then yellow dashed (stipple 5, pattern -21846); width 2.0; lighting and textures off during it. The Java draws the third-person line twice (once in the stipple call, once in `drawLine`).

### Magnet (`EntityMagnetRenderer`, client)

- Texture `openblocks:textures/models/magnet.png`, texture size 32 x 32. Three stacked boxes: (-3, 0, -3) size 6 x 1 x 6 at offset (0, 0); (-2, 1, -2) size 4 x 1 x 4 at offset (0, 7); (-1, 2, -1) size 2 x 1 x 2 at offset (0, 12). Scale 0.125 per model unit.
- Drawn at (x, y + height - 0.4, z), rotated by the entity yaw about y, white.

### Carried block

- `EntityBlockRenderer` (see the mounted block).

## Sync and save

- Magnet (player magnet): spawn data as above (owner id, `isMagic`); position and motion by the engine's entity tracking (range 64, update every tick, velocity sent). Its owner's link is re-made on each side from the spawn data.
- Carried block: the spawn data carries `hasGravity` (a boolean, false). In the Java, its block name and meta are in the library's entity data watcher (slots 11 and 12); the server sets them before the spawn, so every client that tracks it draws the right block. The tile entity's NBT is not synced (the client draws only the block). Port (answer 6): the block state id travels in a mod packet declared with `add_payload` (the registrar) on the entity's spawn, until the engine has an entity-data sync for mod entities (see gaps); the block entity's data is not sent (the client draws the state only).
- Carried things are linked through the engine's vehicle sync (the rider attaches on each side when the server says so); the crane adds nothing.
- Control: the click direction `isExtending` is set on both sides by the same click (each side toggles its own copy), so it matches on the server; the length is only on the server. The client draws the magnet from the server's position.
- Save: magnet nothing (empty). Carried block: the block state and the block entity's data (answer 8). Backpack and control: ordinary stacks (the player's inventory, vanilla). Crane length and direction: not saved. Crane data is re-made on login.

## Ends: what happens to a carried thing

Notation: "Java" is what the code does as written; "port" is the decision (decision list). Nothing is duplicated in any case: a carried block exists as one entity only, and the Java removes the entity exactly where it places or drops it.

| Event | Carried block (`mounted_block`) | Carried living thing or item | The magnet |
|---|---|---|---|
| Backpack taken off, or the armour slot is not the backpack | Java: the magnet's validity fails on its next server tick and it removes itself. The block keeps its riding link, its tick does not clear it (`EntityBlock.func_70071_h_` does not call the vanilla vehicle check), so `shouldPlaceBlock` stays false: the block floats where it was, as an entity, with no owner. Port: released at once (placed in the first air cell, else dropped as the item plus its stored contents). | Java: the magnet is gone; the rider is released by the engine's own vehicle rule (vanilla `Entity` code, not in the jar: not checked). Port: released at its position. | Removed on the next server tick. |
| Death (owner dies, the backpack drops as an item unless kept) | Same as taking the backpack off (validity fails: owner dead). Port: released at once, as above. | Same as above. | Removed on the next server tick. |
| Logout | Java: the owner's player object leaves; the magnet's validity fails (dead owner) or, after a reload, the saved magnet has no owner and removes itself. The block is saved with the chunk, riding link not saved (decision 4): on the next load it is not riding, so it is placed by its own tick. Port: released at logout, once. | Port: released at logout at its position. | Removed. |
| Dimension change | Java: the magnet's world no longer matches the owner, so it is invalid: removed, the block floats in the old world. Port: released in the old world, at the magnet's cell. | Port: released in the old world. | Removed in the old world; a new magnet is made in the new one by the armour tick. |
| Chunk unload (or the save of the magnet's chunk) | The magnet saves with no data and reloads with no owner: removed at once on load. The block saves with its block state and block entity data, not its link. Java: on load it is not riding, so it is placed at its cell by its tick (or dropped if no cell is free). Port: the same, with the link never saved; no loss, no copy. | The entity saves with its own data (not checked: the engine's default save). Its link is not kept: it is free on load. | Removed on load (owner null). |
| Magnet removed for any other reason (for example re-made by the armour tick) | Port: released as in the first row. Java: floats. | Port: released at its position. | Removed. |
| Carried block damaged (any source) | Java: dropped as the item (the stored contents are NOT dropped: bug), then removed. Port: the item and the stored contents are dropped, once. | n/a | n/a |
| Block put down with every cell blocked | Java: dropped as the item (the stored contents NOT dropped). Port: the item and contents, once. | n/a | n/a |

Where the Java keeps a carried block floating, the port must release it (fix, policy rule 1: no lost or stuck state). The release runs once: a flag on the block is set before it is placed or dropped, so a second end (for example death, then the magnet's removal) cannot put it down twice.

## Numbers from the code (all)

- Crane items: stack 1 for the control; backpack armour chest; backpack recipe 8 ingredients shapeless; control recipe rows `ili`, `grg`, `iri`.
- Magnet entity: size 0.5 x 0.5, width max(0.5, rider), height 0.5 + rider height; rider offset 0.5 for a player, 0 otherwise.
- Target: 2.0 blocks ahead; top at head top minus length; length 0.25 to 10.0 by 0.1 a tick (server).
- Smoother server: damp 0.5, cutoff 5.0, snap 128.0, minimal 0.01. Client: damp 0.25, cutoff 1.0, snap 8.0, minimal 0.01.
- Pick box: magnet box, 0.25 blocks wider on each side in x and z, 1 block lower.
- Pick cell: floor(x), floor(y - 0.5), floor(z).
- Control: use 72000 ticks; swing debounce 5 ticks (accepted when more than 5 apart).
- Put-down cells: the block's cell, then up, north, south, west, east, down (7 tries).
- Hardness rule: below 0 refused.
- Container list: 11 tile entity classes (listed above).
- Whitelist blocks: 4 classes and 1 identity (cactus).
- Whitelist entities: 3 classes plus living.
- Arm: 2 x 2 x 42 box; body 8 x 12 x 8; tower 2 x 24 x 2 (model units, as in the Java).
- Line: 1.9 blocks ahead, 0.6 above the eyes (FPP); 2.4 (standing) or 2.0 (sneaking) blocks from the shoulder (third person); offsets 0.45 back, 0.65 up, 0.7 up when sneaking; +1.62 for other players.
- Magnet model: 6, 4, 2 wide plates; scale 0.125; drawn at height - 0.4.
- Carried block: size 0.925; gravity off; air factor 0.98 per tick on each motion; drawn at y + 0.5. Void removal at y < -500.
- Entity tracking: range 64, update every 1 tick (both magnet entities and the carried block, per `OpenBlocks.java` 345-346).
- Collision check probes: 2.0, 1.3333333333333333, 0.6666666666666666 blocks; height eye + 0.2; box half-width 0.1.

## Engine features already found (do not report these as gaps)

`make hook-find TEXT="<name>"` prints each one's text.

- Right click with the control (no target): `living_start_using_item` (the use starts with the duration), `living_release_using_item`, `release_using` and `on_stop_using` (item part, both sides) for the release of the held click; `player_stop_using_item` (server).
- Held use each tick: the held-use duration and the server tick: `player_tick_post` (both sides, the armour tick) and the engine's `inventory_tick`, with the server-only test.
- Swing and left click: `on_entity_swing` (item part, both sides, the swing that starts a swing: the toggle), `left_click_block` and `left_click_empty` (server and client), `on_left_click_entity` (server, cancel: returns true, no attack), `attack_entity` (server).
- Chest armour: `local_chest_armor`, `swap_chest_armor`, `player_inventory_slots` (slot 38 is the chest), `living_equipment_change` (server), `render_worn_equipment` (client, the armour's model in the draw).
- Magnet entity: `declare_general_entity`, `level_spawn_entity` (spawn; the server side), `entity_teleport_to` (snap), `entity_set_velocity`, `entity_move_self` and `entity_displace` (collision-resolved move by a delta: the smoother), `entity_bounding_box`, `entity_set_render_bounding_box`.
- Owner and dimension: `entity_leave_level` (server, a removed entity), `player_logged_out`, `player_respawned`, `player_death_message` (not used), `player_tick_post`.
- Riding (the magnet's rider): `entity_start_riding` (board through the shared server mount path), `entity_mount` (server, cancel: refused mounts), `entity_vehicle`, `entity_passengers`, `entity_is_passenger`, `entity_eject_passengers`, `entity_dismount_location` (where the rider stands on release), `entity_is_vehicle`.
- Detection: `level_entities_in` (entities whose boxes intersect a box: the pick and the target).
- Carried block: `level_set_block` (remove to air, no drop; place), `block_entity_data` (the tile entity's data without identity: the stored NBT), `block_entity_merge_data` (restore the tile entity's data on placement), `block_state_destroy_speed` (hardness rule), `block_state_solid_render` (render type 0 mapping, answer 4; the collision shape test is named in the whitelists), `level_update_from_neighbour_shapes` (the placed state, answer 6), `break_block` (not used: the remove is silent), `can_entity_destroy` (not used).
- Block whitelist identity: `level_block_entities` and the block state reads, as needed by the pick.
- Draw: `render_non_living_pre` and `render_non_living_post` (the magnet and the carried block are non-living), `render_player_pre` and `render_player_post` (the line in third person), `render_first_person_body` and `render_hand` (the FPP arm: the owner's own view), `render_level_stage` (`WorldDrawContext`, the FPP line), `set_player_pose` (not needed: the arm is the backpack's model).
- Icons and item: `render_hand` (client, the held control), `item_entity_set_never_pickup` (not used: no item entity is made here).
- Sound: none needed.
- Keys: none (no key in this group).

## Gaps (filed as follow-ups in the report)

- `horizon: a mod entity's own synced value` (already filed by the glider: the server writes a value and every client reads it on that entity). The carried block needs its block id and meta on every client; the port sends them in the spawn payload (`add_payload`) until the engine has an entity-data sync for mod entities. The same gap: no separate follow-up.
- Nothing else is missing: every need above has a hook.

## Numbers not checked (never guessed)

- Iron armour material: protection and durability; the vanilla `ItemArmor` stack size 1.
- Player height (`field_70131_O`, 1.8 in vanilla) and eye height (`func_70047_e`): the engine's.
- Block height `func_149669_A` (the carried block's height).
- Which 1.7.10 blocks have render type 0 (vanilla; not in the jar).
- Whether the engine's default save check keeps the magnet's entity in a chunk (the magnet's own save check is not overridden here).
- The engine's vehicle rules on a dead vehicle (vanilla `Entity.onUpdate`, not in the jar) and whether vanilla saves the rider link.
- The order of `Entity` lists in `level_entities_in` (the first pick).
- The magnet's motion, collision and default entity flags (`canBeCollidedWith`, `canBePushed`): vanilla defaults.
- `func_85032_ar` and `func_90999_ad` (engine overrides; their meaning in the engine).
- `RenderManager` superclass lookup for `EntityBlockRenderer` (the subclass draw).
- The placement's own sound and particles (`setBlock`).
- The control's lang names and the sprite file names (jar assets; base copies them).
- Whether vanilla sends a left click's swing to the server on every click (vanilla `clickMouse`).
- Field codes not in names.md: `field_70131_O`, `field_70130_N`, `field_70121_D`, `field_70153_n` (riding entity), `field_70154_o` (riding link), `field_70170_p` (world), `field_70128_L` (dead), `field_70142_S` / `field_70137_T` / `field_70136_U` (previous position), `field_70760_ar` / `field_70758_at` / `field_70126_B` (previous yaws), `field_78117_n` (sneak flag of the model), `func_70078_a` (mount), `func_70106_y` (setDead), `func_70091_d` (move), `func_72314_b` (expand), `func_94576_a` (entities except one in a box), `func_72899_e` (cell loaded), `func_72962_a` (spawn protection), `func_72945_a` (colliding boxes), `func_147468_f` (set air), `func_147465_d` (set block), `func_147475_p` (remove tile entity), `func_145841_b` / `func_145839_a` (tile entity save and load), `func_149669_A` (block height), `func_149712_f` (hardness), `func_149645_b` (render type), `func_82169_q` (armour slot), `func_70093_af` (sneaking, engine name in names.md as isSneaking: fine), `func_71008_a` (start use), `func_150897_b` (can harvest).

## Decisions and port notes

1. A carried block never stays floating: whichever end comes first (backpack off, death, logout, dimension change, magnet removed by any other path, damage), the block is released once: placed in the first air cell in the Java's order (the block's cell, up, north, south, west, east, down), else dropped as its item with its stored contents. A flag on the block makes a second end a no-op. (Java leaves it floating: a stuck entity.)
2. Stored contents of a carried block (chest, furnace, hopper, dispenser, and so on) are dropped whenever the block is dropped (damage or no free cell). The Java's `instanceof IInventory` check is never true, so the Java loses the contents (policy rule 1: no item lost). The port drops every stack in the stored inventory once.
3. The length is clamped to [0.25, 10.0] exactly (the Java reaches 10.05). The step stays 0.1 a server tick.
4. The magnet's link is never saved and a loaded magnet is always removed (owner null), as the Java does; a carried block saved with the chunk is placed on load by its own tick, not kept riding (as the Java does when the link is absent). The port's save never writes a link.
5. The put-down cell is the block's own floor cell (the Java's rule): a magnet at a fractional height puts the block down one cell higher than it picked it up. Kept as the Java does (authentic, no loss).
6. Pick and release keep the Java's order: entities before blocks; the release of a block is refused when its cell is not air (the control shows `manipulator_locked`).
7. Speed guard: the smoother's own cutoff (5.0 server, 1.0 client) and snap distances (128.0, 8.0) are kept; with them the magnet moves at most 2.5 blocks a tick on the server. The length clamp and the one-rider rule bound the rest. No further guard.
8. Other players can be lifted, as in the Java (open question 1).
9. The control's left click on an entity does nothing (the Java returns true from `onLeftClickEntity`).
10. Port guard: when the placed cell has no tile entity to read the stored NBT into, the block is placed without that restore (the Java would throw a null pointer there).
11. Render type 0 is every full cube, glass, ice and leaves too, plus the Java's listed kinds (answer 4).
12. The carried thing is the whole block state with its block entity data, not an id and a number; a placed state is fitted to its neighbours (answer 6).
13. Taking a block out of the world reads its data, removes it without side effects and spawns it once; a failed spawn puts the block back (answer 7). The contents of a carried chest are never doubled or lost.

## Open questions (all five answered by the conductor, see the last section)

1. Lifting other players: the Java allows it (the magnet takes any `EntityLivingBase` except its owner). Default: keep as the Java does; the lifted player is released on any end like any carried thing. The lead decides whether owners may lift players at all.
2. The magnet's "owner" rule when the owner changes dimension: the default is release in the old world (decision 1). Confirm.
3. Whether the engine keeps a rider's vehicle link across a chunk save (vanilla, not in the jar): default, the port never saves the link (decision 4).
4. Render type 0 in 1.7.10: the list is vanilla and not in the jar. Default: the engine's opaque full cube, with the Java's other rules kept; glass and leaves are then refused. The lead decides whether glass counts as a cube (the Java may take it).
5. The count of `EntityLivingBase` lifts: none in the Java (one rider at a time is the only limit). Default: keep.

## For base

- Items: `crane_control` (craneControl; stack 1; base sprite `manipulator_idle`; icon sprites `manipulator_down`, `manipulator_up`, `manipulator_locked`, `manipulator_detected`; creative tab `tabOpenBlocks`), `crane_backpack` (craneBackpack; armour chest, iron material; item sprite `crane_backpack`; armour texture `openblocks:textures/models/crane.png`; creative tab `tabOpenBlocks`).
- Entities: `player_magnet` (id 708, name `Player-Magnet`, tracking range 64, update 1, velocity on), `mounted_block` (id 704, name `MountedBlock`, same tracking). `magnet` (703) is not registered: turtles only, left out.
- Textures: `openblocks:textures/models/magnet.png` (32 x 32), `openblocks:textures/models/crane.png` (128 x 64; the backpack and its armour layer).
- Settings (`base-config`): `crane/doCraneCollisionCheck` false (not on-line), `crane/boringMode` (`craneShiftControl`) true (on-line), `magnet/pickEntities` (`canMagnetPickEntities`) true (on-line), `magnet/pickBlocks` (`canMagnetPickBlocks`) true (on-line). The turtle settings are left out.
- Materials (base's `generic` metas): `crane_engine`, `crane_magnet`, `beam`, `line`; vanilla `minecraft:leather`; tags `c:ingots/iron`, `c:nuggets/gold`, `c:dusts/glowstone`, `c:dusts/redstone`.
- Recipes: `crane_control` shaped (`Config.java` 690-696), `crane_backpack` shapeless (698-709), both owned by this group.
- Whitelist: built once at preInit after the entity registrations (`OpenBlocks.java` 351); the port builds the lists the same way (a static list; the entity and block event hooks are not needed).
- Renderers: magnet entity renderer for the `player_magnet` class; the library's block entity renderer for `mounted_block` (`ClientProxy` 200-204). The backpack's model and the arm are drawn with the armour and the render hooks above.
- Library code used: `openmods.entity.EntityBlock` (base class of the carried block), `openmods.utils.BlockManipulator` (remove and place), `openmods.utils.ObjectTester` (the whitelists). The port uses the engine's equivalents (`level_set_block`, `block_entity_data`, `block_entity_merge_data`), not the library's classes.
- Names: display names of the control, the backpack, `Player-Magnet` and `MountedBlock` (`en_US.lang` in the jar, not checked here).
- Hooks: `level_update_from_neighbour_shapes` (answer 6, the placed state), `add_payload` (the carried state), `player_tick_post` (the armour tick), `on_entity_swing`, `on_left_click_entity`, `living_start_using_item`, `living_release_using_item`, `entity_start_riding`, `entity_mount`, `entity_passengers`, `entity_dismount_location`, `level_entities_in`, `level_set_block`, `block_entity_data`, `block_entity_merge_data`, `block_state_destroy_speed`, `block_state_solid_render`, `render_non_living_pre`, `render_player_pre`, `render_first_person_body`, `render_level_stage`, `render_worn_equipment`, `local_chest_armor`, `player_logged_out`, `entity_leave_level`.
- Shared code: `crates/rekkit_core` `inventory` (the stored contents drop), `side` (the server-only tick and placement).

## Conductor's answers (they win over the open questions above)

1. and 5. Players and other living beings can be lifted as in the original; one rider at a time.
2. Dimension change: released in the old world, confirmed. 3. The link is never saved.
4. (Corrected after the fourth review: render type 0 is not "every full cube".) It is every block drawn by the standard renderer. Lifted: full cubes, glass, ice and leaves too, and of those that are none slabs, wool and moss carpets, snow layers, farmland, path, soul sand, mud, honey, trapdoors, pressure plates, buttons and cake (with a candle too), by tag where the game has one; plus the Java's listed kinds: sand and gravel, stairs (`minecraft:stairs`), fences (`minecraft:fences`), fence gates (`minecraft:fence_gates`), cactus. Left, though they are full cubes: logs, wood and stems (`minecraft:logs`, render type 31), hay bales (31), quartz block, chiselled quartz and quartz pillar (39), pistons (16), and the mod's own blocks except its ladder. Blocks made since 1.7.10 follow their nearest kind: basalt, bone block and the other pillars are full cubes and lifted. A block without the ground it needs is put down all the same, as in the Java (`BlockManipulator.place` sets it without asking), and falls off when a neighbour changes. A block with a block entity: only the container list of `testBlock` (beacon, brewing stand, chest, command block, dispenser, enchanting table, ender chest, furnace, hopper, note block, jukebox), and of the blocks added since only those that extend these kinds in the game (trapped and copper chest, dropper, blast furnace, smoker). Hardness below 0 is always refused, a command block therefore too.
6. What is carried is the whole block state with the block entity's data, not an id and a number. A half of a double chest becomes a single chest, a waterlogged block goes dry; the state is fitted to its new neighbours when placed (`level_update_from_neighbour_shapes`).
7. The block entity's data is taken out of the world without dropping its contents and exactly once: read the data, remove the block without its side effects (a content drop is a duplicate), then spawn. If the spawn fails, the block goes back. Tests count the items before, during and after, also for a full chest put down where nothing is free.
8. The carried entity saves its state and data with its chunk; after loading it places itself, or drops the item and the contents.
9. `MetaPointer` is base's pointer, already in base's tickets.
