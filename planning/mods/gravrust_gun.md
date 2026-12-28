# GravRust Gun (GravRust Gun): technical specification

Every class is 1.4.7v2's, in `assets/decompiled/GravityGun1.4.7v2`. The Java is obfuscated; the vanilla names below were resolved with the 1.4.7 mappings. Registry ids are `gravrust_gun:<name>`.

## 1. Overview & Version Target

| Version | Pack | Minecraft | Archive | Decompiled |
|---|---|---|---|---|
| 1.4.7v2 | Direwolf20 | 1.4.7 | `assets/direwolf20/mods/GravityGun1.4.7v2.zip` | `assets/decompiled/GravityGun1.4.7v2` (21 classes) |

- **Author** (`mcmod.info`): iChun. The settings text credits the custom model to mr_hazard|d95.
- **Licence**: the archive has no licence file (Q1).
- **What it is**: Half-Life 2's gravity gun. Right-click picks up a block or an entity, holds it in front of you and lets it go; left-click launches it. The supercharged gun reaches further and tears blocks out from a distance.
- Only this version is in our packs: nothing to merge.

## 2. Systems

- 2.1 The gun as a held item (`ItemGraviGun`, `EventHandler`)
- 2.2 Keys and packets (`TickHandlerClient`, `MapPacketHandler`, `PacketHandlerClient`, `PacketHandlerServer`)
- 2.3 Finding the target (`EntityHelper#getEntityLook`, `canGrab`)
- 2.4 Pick up (`EntityHelper#tryGrab`)
- 2.5 Pull from a distance (`TickHandlerServer#playerTick`, `holdingKey`)
- 2.6 Hold and drop (`TickHandlerServer#updateGrabbing`, `setGrabbed`)
- 2.7 Launch (`EntityHelper#tryThrow`)
- 2.8 Thrown things hurt (`TickHandlerServer#playerTick`, `tossedEntities`)
- 2.9 Thrown creepers explode (`TickHandlerServer#playerTick`, `chargedThrow`)
- 2.10 Block in flight (`EntityBlock`, `RenderBlock`)
- 2.11 Lightning supercharges guns (`TickHandlerServer#worldTick`)
- 2.12 Zombies use the gun (`TickHandlerServer#worldTick`)
- 2.13 Fuel (`EntityHelper#hasFuel`, `consumeInventoryItem`)
- 2.14 Settings and grab lists (`CommonProxy#loadProperties`, `Settings`)
- 2.15 Changing dimension, leaving, stopping (`ConnectionHandler`, `GraviGun#serverStopping`)
- 2.16 Drawing the gun (`ItemRenderGraviGun`, `ModelGravityGun`, `ModelGravityGunFancy`)
- 2.17 Sounds (`SoundHandler`)
- 2.18 Christmas spiders (`TickHandlerClient#worldTick`)
- 2.19 Other mods: API and Portal Gun (`Api`, `GraviGun#processIMCRequests`)
- 2.20 Not ported

### 2.1 The gun as a held item
`ItemGraviGun`, `EventHandler#onInteract`, `TickHandlerClient#preRenderTick`, `#playerTick`.
- Damage 0 is the normal gun, damage 1 the supercharged one. Both are named "GravRust Gun"; the supercharged one has the tooltip line "Supercharged". Stack size 1, no durability, Tools tab.
- While it is held the player never breaks a block (`onBlockStartBreak` true), hits an entity (`onLeftClickEntity` true), uses a block (`onItemUseFirst` true) or interacts with an entity (`EntityInteractEvent` cancelled). Chests and doors do not open; animals are not hit.
- No arm swing. Another hotbar slot lowers and raises the gun as any item; a gun changing in its own slot is shown at once.
- Its use action is `bow`, and the client keeps every holder "in use", so other players and the third-person view show the bow-aiming arms. The port sets the pose only (`get_arm_pose`), without the slower walk; never in first person.
- Only the main hand counts: a gun in the off hand does nothing and stops nothing.

### 2.2 Keys and packets
`TickHandlerClient#worldTick`, `#sendKeybind`; `MapPacketHandler#handleServerPacket`. The mod has no keys of its own: it reads the attack and use keys, whatever they are bound to, only with no screen open (and none open the tick before).

| Key code | When | Server does |
|---|---|---|
| 1 | attack pressed | launch (2.7) |
| 2 | use pressed | holding something: drop it, sound `drop`; else try to pick up (2.4) |
| 3 | use released | stop pulling (2.5) |

One press is one action; holding attack does not repeat. The server checks the held item itself. The payload is one byte.

Channel `GraviGun`, the other packets:

| Id | Way | Holds | Port |
|---|---|---|---|
| 0 | client to server, on login | the item id; a mismatch kicks the player | not ported: ids are names now |
| 0 | server to client | the ten settings of `settingsMap`, the block list, `graviGunFuel` | not ported: every rule is applied on the server |
| 2 | server to client | count, then pairs holder id, held id (-1: let go); all pairs on login, one pair on each change | not ported (decided): 2.6, 2.12 and 2.18 are done on the server |

### 2.3 Finding the target
`EntityHelper#getEntityLook(living, range)`: a ray from the eyes; blocks stop it, and the nearest entity whose box (grown by its collision border) it crosses wins over the block. Only entities with `canBeCollidedWith` count, so dropped items, experience orbs and arrows are never targets.

`EntityHelper#canGrab`: never paintings, the ender dragon or its parts. Players only with `grabablePlayers` 1. A block in flight always; other entities with `grabEntityMode` 1, only living ones with 2. Item frames, boats, minecarts, fireballs and primed TNT are allowed in mode 1.

### 2.4 Pick up
`EntityHelper#tryGrab`: range 4 blocks, for both guns.
- **Nothing in range**: the player starts pulling (2.5) until the use key is released.
- **An entity**: if it can be grabbed and is neither the player's mount nor rider, it is held. If it rides something, the mount is held instead.
- **A block**: it needs hardness 0 or more (no bedrock), must pass the lists (2.14), and must be one of: a normal full cube; a chest-type block (render type 22) with `grabChestTypeAllowed` 1; glass, glowstone, cake, TNT, ice, any slab, an anvil. The block becomes a `block` entity (2.10) and is held.
- Success costs 1 fuel (2.13) and plays `pickup` (volume 0.3, pitch 1). Failure is silent.

### 2.5 Pull from a distance
`TickHandlerServer#playerTick`, each tick while the use key stays down after a miss. Range 10 blocks, 15 supercharged. Stops when the gun is put away.
- **An entity** (`canGrab`): within 4 blocks it is held, with `pickup`, and pulling ends. Further away its velocity gets `(eyes - its middle) * m`, `m = 0.01 * 10 / distance` normal, `0.02 * 15 / distance` supercharged, every tick. x and z use the player's position, y the eye height.
- **A block**, supercharged only, with `enableChargedGrabbing` 1: not bedrock, passes the lists, and is a normal full cube, glass, glowstone, cake or TNT (not slabs, ice, anvils or chests). It becomes a `block` entity with age -2, which the next ticks pull in like any entity.
- A `block` entity being pulled has its age set to -2 each tick, so it does not fall or settle.
- Fuel is only checked each tick, and 1 is taken on world ticks divisible by 10.
- Quirks of the original: with the whitelist on, a block not listed at all can still be pulled; no hardness check, so unbreakable full cubes other than bedrock can be pulled. The port has neither: the pull obeys the lists and the hardness rule of 2.4 (decided, Q4).
- Opening a screen ends the pull (decided; the original goes on).

### 2.6 Hold and drop
`TickHandlerServer#updateGrabbing`, every server tick for each holder.
- Hold point: 3.5 blocks from the eyes along the look: `x - 3.5 sin(yaw) cos(pitch)`, `eye y - 3.5 sin(pitch)`, `z + 3.5 cos(yaw) cos(pitch)`.
- The held thing's velocity is set to the whole way to that point (its box's middle for y), so it collides with walls on the way. If it is more than 3.5 from the point it is first moved to the holder's position.
- Fall distance is zeroed, on-ground cleared, portal cooldown 5; a falling block's fall time is kept at 2 so it never expires; a fireball's own acceleration is zeroed.
- Let go when: the held thing is dead, becomes the holder's mount, or is in another dimension; the holder is dead or no longer has the gun in hand; or it is an enderman more than 6 from the hold point (it teleported). The code then plays `gravigun.stop`, which has no file: silent (Q3).
- One thing has one holder: a second grab takes it from the first. Grabbing also takes it off the thrown list (2.8).
- Dropping (use key) leaves its velocity as it was, zeroes the portal cooldown and plays `drop` (0.3, 1). A dropped fireball gets acceleration velocity / 8 (y: / 8 - 0.03).
- Client: `TickHandlerClient#worldTick` moves held things to the same point each tick so they follow smoothly, and raises their render distance to 10. Not ported: the server moves them, and clients see that.

### 2.7 Launch
`EntityHelper#tryThrow`. Fuel first: 3 times the normal amount, taken even when there is no target. Then `fire` (0.3, 1), also with no target.
- Target: what is held (let go first), else the entity looked at within 10 blocks, 15 supercharged, if `canGrab`. A block that is not held is not launched.
- Added velocity, with `d` the distance, at least 3: `x, z: (target - holder) * 0.3 * P / d`, `P` 10 normal, 12 supercharged; `y: (target's middle - eyes) * 0.52`.
- A launched player is sent their new velocity. A creeper remembers whether the gun was supercharged (2.9). A fireball gets acceleration velocity / 8 (y: / 8 - 0.03).
- If it is not touching anything it goes on the thrown list with its speed and thrower.

### 2.8 Thrown things hurt
`TickHandlerServer#playerTick`, once per server tick for each thrown thing; `speed` is the speed noted on the tick before.
- **Hits an entity on its way** (nearest box, grown by 0.3, between it and its next position): damage `floor(2.5 * speed) * (V / Vhit / 0.925)`, whole part, `V = (height * width^2)^0.33333` of the thrown one and `Vhit` of the one hit. It stays on the list.
- **Collides or dies**: it takes `floor(2.5 * speed)` itself and leaves the list. Otherwise its speed is noted again.
- Damage type: arrow, credited to the thrower.

### 2.9 Thrown creepers explode
`TickHandlerServer#playerTick`, `#getChargedThrow`. When a thrown creeper hits an entity or collides: `creeperExplosion` 1, always; 2 (default), only if the supercharged gun threw it; 0, never. Its own explosion radius (3), doubled when powered; breaks blocks only with `mobGriefing`. The creeper is removed.

### 2.10 Block in flight
`EntityBlock`, `RenderBlock`. Size 0.925 x 0.925, fire immune, solid (others collide with it and can stand on it), pushable; shadow radius 0.5 in the original; deferred, Horizon draws no shadow for declared general entities (follow-up horizon-declared-general).
- Made from a block: remembers block, state and block entity, and takes the block out of the world without dropping its contents.
- Each tick: age + 1; moves; when not held and age above 0, gravity 0.04. Then all velocity times 0.98.
- Becomes a block again (not held, age above 0) by `grabBlockMode`: 1 (default) on the ground, 2 when touching anything, 3 at once, floating. Horizontal velocity times 0.7, then at the block position it is in: if the block may be placed there and is not the same kind as what is there, it is placed with its state and block entity; else it drops as an item, and an inventory's contents spill. It waits while a moving piston is there.
- Removed below y -500, or if its block no longer exists.
- Saved: `block`, `meta`, `tileEntity`.
- **Port**: keep all block entity data and the spawner's mob (`planning/classic-bug-policy.md`, section 20). Chests, spawners and machines may be carried, as the original.
- Drawn as the block itself, full size, lit where it is.

### 2.11 Lightning supercharges guns
`TickHandlerServer#worldTick`. A lightning bolt turns every normal gun in the inventory of each player near it into a supercharged one. Box: 3 blocks each way, from 3 below to 9 above. The lightning still hurts. The port also changes a gun in the off hand, which 1.4.7 did not have (decided).

### 2.12 Zombies use the gun
`TickHandlerServer#worldTick`. A zombie holding a gun acts on 0.8% of ticks. 60% of those: drop what it holds (`drop`), else try to pick up (2.4: range 4, blocks only with `mobGriefing`). 40%: launch (2.7). No fuel. The client turns the zombie to face what it holds. It never pulls from a distance.

### 2.13 Fuel
Off by default (`graviGunFuel` 0). On: 1 glowstone dust per pick up, 1 per 10 ticks of pulling, 3 per launch; or, with `customFuel` 1, `customFuelAmount` of `customFuelId` (default redstone), launch 3 times that. Taken from the 36 inventory slots.
As written, with fuel on, a creative player and any player with `keepInventory` on can do nothing at all: the exemption is joined with "and". The port lets both use the gun free (decided, Q5).

### 2.14 Settings and grab lists
`CommonProxy#loadProperties`, `Settings`; file `GraviGun.cfg`.

| Group | Key | Default | Meaning |
|---|---|---|---|
| grab options | `grabablePlayers` | 1 | players can be grabbed |
| | `grabBlockMode` | 1 | 1 falls, 2 snaps to surroundings, 3 floats |
| | `grabEntityMode` | 1 | 1 most entities, 2 living only |
| | `grabBlockWhitelist` | 0 | the block list is a whitelist |
| | `grabBlockListIDs` | empty | `id: meta: meta, id, ...`: black- or whitelist |
| | `grabChestTypeAllowed` | 1 | chest-type blocks |
| | `enableChargedGrabbing` | 1 | the supercharged gun pulls blocks from a distance |
| | `creeperExplosion` | 2 | 0 no, 1 both guns, 2 supercharged only |
| fuel | `graviGunFuel` | 0 | fuel on (its config category is `gravigun`) |
| | `customFuel`, `customFuelId`, `customFuelMetadata`, `customFuelAmount` | 0, redstone, 0, 1 | another fuel |
| client | `enableSounds` | 1 | load the sounds |
| | `equipGraviGunSound` | 1 | equip sound |
| | `customModel` | 1 | 0: the flat sprite in hand |
| | `forceCustomModel` | 0 | 0 by the graphics setting (port: fancy), 1 simple, 2 fancy |
| ids | `itemId` | 13190 | not ported |

A second list, always a blacklist, is filled by other mods (2.19). Port: block names or tags in place of id and meta; the mods' blacklist is a block tag, `gravrust_gun:cannot_grab`. A bad value falls back to its default (decided).

### 2.15 Changing dimension, leaving, stopping
- `ConnectionHandler#onPlayerChangedDimension`: what the player holds goes with them, to the hold point, and is held again there (`EventHandler#onEntitySpawned` recognises it by the tag `graviGunGrabber`). If that fails it is let go, with `drop`.
- `ConnectionHandler#onPlayerLogout`: let go. `GraviGun#serverStopping`: every list is cleared.
- The lists live in memory only: nothing is held after a restart.

### 2.16 Drawing the gun
`ItemRenderGraviGun#renderItem` draws only the held gun; in the inventory and on the ground it is the flat sprite (`gravigun/items.png` index 0 normal, 1 supercharged; 256x256 sheet).
- **Port**: JSON item models chosen by `item_model_property`, no drawing code; files and poses are in the items part ("Held gun model choice", "Held gun model files", "Held gun poses").
- **Which model**: `customModel` 0 the flat sprite; `forceCustomModel` 1 simple, 2 fancy, 0 (default) in the original by the graphics setting, in the port fancy (Horizon offers no Fast or Fancy preset).
- **Simple** (`ModelGravityGun`, 64x32): `model_normal.png`, `model_supercharged.png`. One of its two side grips is drawn: `gripside1` in first person, `gripside2` otherwise.
- **Fancy** (`ModelGravityGunFancy`, 256x32): `gg_grav.png`, `gg_supergrav.png`, scale 0.7; then the whole model again with `gg_grav_glow.png` or `gg_supergrav_glow.png`, blended (one, one minus source alpha), unlit, at a fixed brightness (728736). The glow textures have only fully clear and fully opaque pixels, so the port draws the glow as cutout, unshaded, at full light. Side handle and gauge: `sidehandleL`, `gaugethingyL` in first person, `sidehandleR`, `gaugethingyR` otherwise.
- First person means the window's own player, first-person camera, not the inventory screen's figure.
- Transforms, in order. Fancy: scale 0.7, rotate 10 x, -140 z; then first person: 12 x, -10 z, move (-0.2, -0.2, -0.5); else move (-1.25, 0.2, -0.1). Simple: first person -6 x, -10 z, move (-0.22, 1.53, 0.19); else move (-0.02, 1.63, 0.19); then 8 x, -140 z. They start from 1.4.7's held-item pose, not today's.
- The parts are in the two model constructors (19 and 57 parts declared).

### 2.17 Sounds
`SoundHandler#onSoundLoad`; files `gravigun/*.ogg`; all played at volume 0.3, pitch 1.

| Sound | Played when |
|---|---|
| `pickup` | something is picked up, near or pulled in |
| `drop` | let go with the use key, by a zombie, or on a failed dimension change |
| `fire` | every launch, with or without a target |
| `equip` | the local player selects a gun; heard by them only; `equipGraviGunSound` |
| `fail` | never: loaded, but no code plays it (Q3) |

### 2.18 Christmas spiders
On 25 December (the computer's date at start) a spider that was held spins while in the air after it is let go: body yaw `(world time mod 5) / 5 * 360`. Client only in the original; the port turns it from the server, by the server's date (decided).

### 2.19 Other mods: API and Portal Gun
- `Api#addBlockIDToGrabList` and the message `addBlockIDToGrabList` add blocks to the mods' blacklist; a null list removes them. Port: the tag of 2.14.
- Message `PortalGun`: the two mods share one map of held things, and this mod then leaves the holding and the dimension change to Portal Gun (`hasPortalGun`). Portal Gun is not ported yet: nothing to build now (section 9).

### 2.20 Not ported
- `EntityHelper#isLookingAtMoon`: no class of this mod calls it. Dead code here.
- `CommonProxy#spawnParticle`: empty. `LoggerHelper`, the item id check, the sound installer (`SoundHandler#installSound`).

## 3. Items

- **GravRust Gun** (`ItemGraviGun` damage 0): range 10, launch power 10.
- **Supercharged GravRust Gun** (`ItemGraviGun` damage 1): range 15, launch power 12, pulls blocks from a distance, thrown creepers explode.

## 4. World generation & resources

None.

## 5. Complete registry

| Rekkit id | Name | Original | Class |
|---|---|---|---|
| `gravrust_gun:gravity_gun` | GravRust Gun | item 13190:0 | `ItemGraviGun` |
| `gravrust_gun:supercharged_gravity_gun` | GravRust Gun, tooltip "Supercharged" | item 13190:1 | `ItemGraviGun` |
| `gravrust_gun:block` | Block in flight | entity `gravigun_entityblock`, id 70, tracked 160 blocks, every 5 ticks, with velocity | `EntityBlock` |

Blocks, block entities, GUIs, commands, key bindings: none. Sounds: `gravrust_gun:pickup`, `drop`, `fire`, `equip`, `fail`.

## 6. Recipes

`CommonProxy#initModPart`. Two shaped crafting recipes; no machine recipes.

| Result | Pattern | Key |
|---|---|---|
| `gravrust_gun` | `DEI` / `EGE` / `IEO` | D diamond, E ender pearl, I iron ingot, O obsidian, G glowstone block |
| `supercharged_gravity_gun` | the same | G nether star |

Lightning is the other way to a supercharged gun (2.11).

## 7. Hazards

- Griefing: anyone can take full blocks and chests out of the world and throw them. Zombies too, with `mobGriefing`.
- Players can be grabbed, carried and thrown (`grabablePlayers`).
- Thrown creepers explode (2.9). Thrown things hurt what they hit and themselves (2.8).
- Item loss or duplication: the block entity must leave the world and arrive exactly once (2.10).

## 8. Hooks needed

`mod_api::Hooks` (Horizon 26.4.1), in `mods/gravrust_gun/hooks`; declarations in `horizon/crates/horizon-mod-vocab/src/hooks/` and `.../src/host/`. No native mixins.

| mod_api | Feature |
|---|---|
| `client_click_input` | swallow attack and use while the gun is held (2.1) |
| `key_mapping_pre` | press and release of `key.attack` and `key.use`; told only with no screen open (2.2) |
| typed payloads (`play_to_server_typed`, as in `mods/computercraft/hooks/src/glue/net.rs`) | the key byte, client to server only |
| `left_click_block`, `attack_entity` (`onLeftClickEntity`; per item `item_attack`), `on_item_use_first`, `use_item`, `entity_interact` | the server's side of the same veto |
| `player_tick_post` | pulling and holding; the thrown list must run once per server tick, not once per player |
| general entity type, `general_entity_tick` | the `block` entity |
| attachment with `sync: true` | its block state, sent to clients (`EntityPartState` never syncs) |
| `register_entity_render_state_modifiers` | hands that state to the renderer, which has no host |
| `register_entity_renderers` | draws it (`BlockEntityDrawContext::block`) |
| `entity_tick_pre` | zombies with a gun; also a held falling block, which must not expire or land |
| `entity_struck_by_lightning` | supercharging; its box is 3 around and 9 up, close to the original's |
| `entity_travel_to_dimension`, `player_changed_dimension`, `player_logged_out`, `server_stopping` | 2.15 |
| `item_model_property` | which JSON model is in hand |
| `should_cause_reequip_animation_in_slot` | no lowering when the gun changes in its slot |
| `item_tooltip` | the line "Supercharged" |
| `render_hand` | the launch kick only |
| `client_tick_post` | ends a pull when a screen opens; the kick; the equip sound |
| `get_arm_pose` | bow-aiming arms |
| `register_configs`, `config_loading`, `config_reloading` | settings |
| `play_sound` | `enableSounds` 0 |

Host calls: `level_ray_trace_entities` (it skips a box the ray starts in, the original does not: check those with `level_entities_in`), `level_clip_typed`, `level_entities_in`, `level_spawn_entity`, `entity_displace` (moves the `block` entity, which does not move by itself), `entity_set_velocity`, `entity_push`, `player_set_velocity` (`entity_set_velocity` refuses players), `entity_teleport_to`, `entity_teleport_to_level`, `entity_reset_fall_distance`, `entity_set_portal_cooldown`, `entity_hurt`, `entity_nbt` (a creeper's power and radius), `level_explode`, `entity_discard`, `level_play_sound`, `play_local_sound`, `block_entity_data`, `level_remove_block_entity`, `block_entity_replace_data`, `level_set_block`, `level_can_survive`, `level_roll_loot`, `level_spawn_item_with_motion`, `entity_set_rotation_for` (Christmas spiders), `block_state_solid_render`, `block_state_destroy_speed`, `level_game_rule_bool`, `living_equipment`.

Known gaps: no shadow for declared general entities (follow-up horizon-declared-general); a controller's presses do not reach `key_mapping_pre`. To prove early:
- `entity_set_velocity` is false for an entity Horizon does not simulate: try boats, minecarts, item frames and primed TNT.
- No host call found sets a fireball's acceleration (`entity_merge_nbt` refuses projectiles). Setting its velocity each tick should hold it, and after a launch it should fly on along its new velocity. If not, it is a `horizon:` follow_up.
- How smoothly clients see a held entity move, without the original's client-side copy (2.6).

## 9. Uses from rekkit_core

None of energy, tanks, grids, side config, multiblocks or frequencies. Candidate for later, when `portal_gun` is ported: the map of held things and the hold point (2.6, 2.19), which the originals share.

## 10. Open questions

None open. Decided by the conductor:
- Q1. Licence: none in the archive. A person reviews the art and the sounds.
- Q2. Two items, not one with a component: each has its own sprite, model and recipe. Both keep the name "GravRust Gun".
- Q3. `fail` and `gravigun.stop` stay silent, as the original; `fail` is shipped unused.
- Q4. The distance pull obeys the same lists and hardness rule as a near pick up.
- Q5. With fuel on, creative and `keepInventory` players use the gun free.
- Q6. Chest-type is chests, trapped chests and ender chests, by tag.
- Glass is plain glass only, by tag.
- An unrolled chest that cannot be placed rolls its loot before it spills.
- Opening a screen ends a pull.
- Lightning also changes a gun in the off hand.
- The Christmas spiders go by the server's date.
- The packets telling clients who holds what are not ported.
- A bad setting falls back to its default.
- Lightning and zombies are both ported as intended. The original looks for both in one list of the world, so one of the two may never have run in 1.4.7; not confirmed, no mappings here.

<!-- parts:begin (make spec-merge writes this; edit the part files) -->
## Part details

### blocks

### Block in flight look
`RenderBlock` (all of it), for the `block` entity. The mod registers no blocks of its own.
- Drawn as the block with its metadata, full size (1.0, so 0.0375 past the 0.925 box on every side), its middle on the middle of the entity. It never turns or tumbles, whatever the entity's yaw. White, lit by the light where the entity is.
- Drawn in its item form: a chest shows the chest model, closed; a spawner shows only its cage.
- Shadow radius 0.5 (`RenderBlock#<init>`). `EntityBlock#R` returning 0 is the shadow's height offset, so the original has a shadow; the port defers it (horizon-declared-general).

### Block in flight look on Horizon
Module `mods/gravrust_gun/hooks/src/block_look.rs`, client only, two registrations for `gravrust_gun:block`:
- `register_entity_render_state_modifiers`: an `EntityRenderStateModifier`. A renderer gets no host, so this is what reads the entity's synced block state and puts it in `values` under `gravrust_gun:block` (a `Tag`: name and properties). It has `&dyn ClientHost`, and `attachments()` needs `&mut`: read with `attachment_query("gravrust_gun", <name>)`, then the row of the entity.
- `register_entity_renderers`: an `EntityRenderer`. The pose starts at the entity's feet, already interpolated and not turned, and `BlockEntityDrawContext::block` draws from the block's lower north-west corner: `translate([-0.5, -0.0375, -0.5])` (y: 0.4625 - 0.5), then `block(key, properties)`. The renderer has no host to turn a name into a `BlockKey`, so the modifier resolves it (`host.block_key`) and leaves it for the renderer. Do not turn by `yaw`. Leave the light alone: the game sets it from where the entity is.
- `block` draws chests and other special models too, with default tints (grass is the default green, as the original's item form).
- The state is drawn as it will be set down (decided: a chest or furnace keeps its facing, where the original's item form showed a fixed side).
- No value yet (the first frames, before the sync arrives): draw nothing, return `Ok`. `block` false: return `Err` with the block's name. The game logs that once and stops asking until the next resource load, and an error in the log fails the harness.
- Shadow: Horizon casts none for general entities and offers no call for it. Port without it until it does.

### entities

### Block in flight entity
`EntityBlock` (`gravrust_gun:block`). 0.925 x 0.925, fire immune, solid, can be picked and pushed; shadow radius 0.5 in the original; deferred, Horizon draws no shadow for declared general entities (follow-up horizon-declared-general). Tracked 160 blocks, every 5 ticks. The original's position is its middle; Horizon's is its feet, 0.4625 lower.
- **Made from a block** (`EntityBlock(world, i, j, k, dummy)`): copies block, state and block entity, empties the original's block entity so nothing spills, sets air. It starts with its feet on the block's floor, in the middle of the cell. `dummy` is only ever false here (Portal Gun, deferred).
- **Each tick** (`#j_`): age + 1; move by its velocity, with collision; if not held and age above 0: y velocity - 0.04, then the landing check; last, all velocity times 0.98, held or not.
- **Landing check** by `grabBlockMode`: 1 on the ground; 2 touching anything; 3 always. x and z velocity times 0.7. The cell is the floor of its middle. A moving piston there: wait. Else the entity goes, and:
  - the cell can take the block (its content is replaceable and the block may stand there) and does not hold the same block: placed with its state and block entity;
  - else one item of the block drops, and an inventory's contents spill: stacks in lots of 10 to 30, each 0.1 to 0.9 from the entity's position (its middle, not the cell's corner; `EntityBlock.java:160`), velocity gaussian times 0.05, y + 0.2, components kept.
- It goes without a drop below y -500 or if its block no longer exists.
- Saves `block`, `meta`, `tileEntity`; not its age, so after a reload it starts at 0 and is held by no one.

### Block in flight on Horizon
- `declare_general_entity("block", GeneralEntityCategory::Misc, 0.925, 0.925, GeneralSavePolicy::Save, true, 10, 5, 1, &[])`, then `set_general_entity_pickable` and `set_general_entity_collidable`, both true. 10 chunks is the original's 160 blocks.
- A general entity does not move by itself: the part's `general_entity_tick` moves it with `entity_displace(entity, velocity, cause)`. What it returns, against what was asked, tells what it touched: less on y while falling is "on the ground", less on any axis is "touching".
- State in two places. `entity_part_with_state` (server only, it must not sync): age, block entity data. An `AttachmentType` with a codec and `sync: true`: the block state, which reaches the renderer on the client through `register_entity_render_state_modifiers`.
- Taking a block, in one call: `block_entity_data`, `level_remove_block_entity`, `level_set_block` to air, `level_spawn_entity`, then the state. If the spawn fails, put block and data back.
- Setting it down: replaceable is `#minecraft:replaceable` (or air), standing is `level_can_survive`; `level_set_block`, then `block_entity_replace_data`. `entity_discard` comes first, and the data is used once.
- Modern states: half of a double chest is taken as `type=single` (the other half becomes single by its neighbour update). A waterlogged block leaves its water behind and is taken dry.
- Contents to spill are the `Items` of the block entity data, with `level_spawn_item_with_motion`. A chest whose loot is not rolled yet has `LootTable` (and `LootTableSeed`) in place of `Items`: when it cannot be placed, roll that with `level_roll_loot` first and spill the result (decided). Placed, it keeps its table unrolled. All other data (a spawner's mob, a machine's state) is kept when placed.
- It has no health, so nothing burns or hurts it. `/kill` and `/tp` do nothing to it (`planning/harness.md`): tests wait for it to land.
- Drawing it (`RenderBlock`) is the `blocks` part's.

### Targeting
`EntityHelper#getEntityLook(living, range)`, `#getPosition`, `#rayTrace`. From the eyes along the look. The clip against blocks uses their outline, so tall grass and torches stop it too, and passes through fluids. An entity counts only nearer than the block hit, with its box grown by its collision border.
- Only entities that can be picked. Candidates come from the ray's box grown by 1.
- An entity whose box the eyes are inside is at distance 0. In the original a later entity in the list then replaces it; the port takes the nearest.
- The result is an entity, a block or nothing, and the caller must tell "nothing" (starts the pull) from "a block that cannot be taken" (does nothing).
- `#canGrab`: never paintings, the ender dragon or its parts. Players only with `grabablePlayers` 1, and also subject to `grabEntityMode`. A block in flight always. Others with mode 1; only living ones with mode 2.
- `#isLookingAtMoon` is called by nothing in this mod: not ported.
- **Horizon**: `level_clip_typed` (outline, no fluids), then `level_ray_trace_entities` with the holder excluded, plus `level_entities_in` around the eyes for boxes the ray starts in.

### Which blocks the gun takes
`EntityHelper#tryGrab`. All must hold; the distance pull (2.5) uses the first two as well (decided: the same lists and hardness rule as a near pick up).
1. Hardness 0 or more.
2. The lists: with `grabBlockWhitelist` 0 a listed block is refused; with 1 only a listed one is taken. `#gravrust_gun:cannot_grab` always refuses, also with the whitelist.
3. A zombie also needs `mobGriefing` (for blocks only, not for entities).
4. Its shape: a normal full cube (`block_state_solid_render`); or in `#gravrust_gun:chest_type` with `grabChestTypeAllowed` 1; or in `#gravrust_gun:grabable_shapes`.

Tags (ours, a pack may extend them):

| Tag | Holds |
|---|---|
| `gravrust_gun:chest_type` | chest, trapped chest, ender chest (decided) |
| `gravrust_gun:grabable_shapes` | glass (plain only, decided), glowstone, cake, TNT, ice, the spawner (a normal cube in 1.4.7, not solid render today), `#minecraft:slabs`, `#minecraft:anvil` |
| `gravrust_gun:pullable_shapes` | glass, glowstone, cake, TNT, the spawner: the distance pull's shorter list |
| `gravrust_gun:cannot_grab` | empty, for other mods |

### Picking up
`EntityHelper#tryGrab(living, isGun)`. Range 4 for both guns. The use key's press calls it when nothing is held.
- Nothing hit: a player joins the pulling list (once) and nothing else happens. A zombie does nothing.
- A block that passes the rules above, then fuel, then it becomes a `block` entity and is held.
- An entity: not the holder's mount or rider, and `canGrab`; then fuel; then it is held. If it rides something, the thing it rides is held (one level up, not checked with `canGrab`).
- Fuel is taken only when everything else passed. Then `pickup` (0.3, 1) at the holder. A failure is silent (decided: `fail` stays silent as the original).

### Launching
`EntityHelper#tryThrow(living, isGun)`.
- Fuel first, 3 times the amount, also with no target; without it nothing happens. Then `fire` (0.3, 1), always.
- Target: what is held (let go first), else an entity looked at within 10 blocks (15 supercharged) that `canGrab`. A block that is not held stays.
- Added to its velocity: x, z `(target - holder) * 0.3 * P / d`, `P` 10, supercharged 12; y `(middle of its box - eyes) * 0.52`. `d` is the distance between the two positions, at least 3.
- A player is sent the new velocity. A creeper notes which gun threw it. A fireball's acceleration becomes velocity / 8, y / 8 - 0.03.
- It joins the thrown list (2.8), with its speed and thrower, only if it is touching nothing at that moment. A mob standing on the ground when it is launched therefore neither hurts nor explodes; one that was held in the air does.
- **Horizon**: `entity_push`; for players `player_set_velocity` with the sum. Touching: `entity_on_ground`, and for living things `entity_horizontal_collision` and `entity_vertical_collision`.

### Fuel counting
`EntityHelper#hasFuel`, `#consumeInventoryItem`. Counts one item over the main inventory (hotbar included, not armour or offhand), adding stacks up; takes it from the first slots on, and takes nothing if there is not enough. An amount of 0 or less always succeeds.
- Default: fuel off, everything free. On: glowstone dust (`up.aT`), 1 for a pick up, 3 for a launch. With `customFuel` 1: `customFuelAmount` (1) of `customFuelId`, whose default is redstone (`up.aC`), and 3 times that for a launch.
- Zombies never need fuel.
- Decided: with fuel on, creative players and all players under `keepInventory` use the gun free (the original refuses them, 2.13).

### Hook modules
`mods/gravrust_gun/hooks/src`. `entities-wiring` writes `lib.rs` first; every ticket that adds a hook to it comes after that one.

| Module | Holds |
|---|---|
| `settings.rs` | the grab and fuel options of 2.14 with their defaults, read through one function; the `other` part loads them from the file |
| `held.rs` | who holds what, the pulling list, the thrown list with speed and thrower, the creepers' gun; keyed by UUID, since a handle goes stale when an entity changes level |
| `targeting.rs` | Targeting |
| `flying_block.rs` | Block in flight |
| `gun.rs` | Which blocks the gun takes, Picking up, Launching |

Arithmetic and rules without a host (launch velocity, hold point, list rule, fuel count) are in the domain crate, `mods/gravrust_gun/src/rules.rs`.

### Engine proofs
Proved by `entities-wiring`, the first ticket to move an entity, with `held.rs` and a throwaway trigger that is removed again:
1. `entity_set_velocity` every tick to the hold point on a boat, a minecart, an item frame and primed TNT. It refuses what Horizon does not simulate; `entity_displace` names item frames as such. Fallback: `entity_teleport_to` (it refuses wall-mounted entities).
2. A fireball: does velocity set each tick hold it, and does it fly on along a new velocity after a launch? There is no call for its acceleration.
3. How smoothly a client sees a held pig, minecart and `block` entity move while the player turns. Renderers get the pose of this tick and the last, but `block` is only sent every 5 ticks: if that shows, declare it with interval 1.

What fails is a `horizon:` follow_up, with the kind of entity named.

### items

### Gun items
`ItemGraviGun`, `CommonProxy#initModPart`. One 1.4.7 item (id 13190) with damage 0 and 1; two items here.

| Item | Original | Sprite | Tooltip |
|---|---|---|---|
| `gravrust_gun` | damage 0 | `gravigun/items.png#0` | none |
| `supercharged_gravity_gun` | damage 1 | `gravigun/items.png#1` | `Supercharged`, grey, right under the name |

- Both are named "GravRust Gun". Stack size 1, no durability (the damage value was the variant), no rarity, no glint, Tools and Utilities tab, normal gun first.
- The tooltip is a line of the `item_tooltip` hook at index 1, not lore (lore is purple and italic).
- `items.png` is 256x256, 16 px cells; only indexes 0 and 1 hold a sprite.
- What each does differently: spec 3. With fuel on, creative players and players under `keepInventory` use both free of charge (decided, Q5). `fail` and `gravigun.stop` stay silent, as the original (decided, Q3).

### Gun recipes
`CommonProxy#initModPart`. Shaped, one result each: `DEI` / `EGE` / `IEO`, D `minecraft:diamond`, E `minecraft:ender_pearl`, I `minecraft:iron_ingot`, O `minecraft:obsidian`; G `minecraft:glowstone` (the block) for the normal gun, `minecraft:nether_star` for the supercharged one.

### Held gun stops normal clicks
`ItemGraviGun#onBlockStartBreak`, `#onLeftClickEntity`, `#onItemUseFirst` (all return true), `EventHandler#onInteract`, `TickHandlerClient#preRenderTick`. With either gun in the main hand:
- No block is dug or broken, in creative either; digging under way is reset every frame, so no cracks.
- No entity is hit, and none is used (trading, mounting, shearing, item frames).
- No block is used: chests, doors, levers and buttons stay as they are.
- No arm swing.
- The off hand did not exist: with the gun in the main hand the off hand's use is stopped too; a gun only in the off hand does nothing and stops nothing.
- Client: `client_click_input` with no clicks and no held buttons, in both of its phases. Server, for a client that sends the action anyway: `left_click_block`, `attack_entity`, `on_item_use_first`, `use_item`, `entity_interact`, each cancelled only when the main hand holds one of our two items.
- The attack and use keys must still reach the gun's own key handling (2.2), which listens to `key_mapping_pre`, not to clicks.

### Gun raise and equip sound
`TickHandlerClient#preRenderTick`.
- Choosing another hotbar slot that holds a gun: the hand lowers and rises as for any item. Once it is fully up it stays up.
- The gun changing in the same slot (supercharged by lightning): shown at once, no lowering.
- `equip` (volume 0.3, pitch 1) plays to the local player only, at the moment the gun is fully up after a slot change, or at once when a gun appears in the slot already selected. Gun to gun in another slot plays it again. Setting `equipGraviGunSound` 0: never.

### Gun arm pose
`TickHandlerClient#playerTick`, `ItemGraviGun#b_` (use action bow). Every player holding a gun aims with both arms as with a drawn bow, always, seen by others and by oneself in third person (the inventory figure too). Never in first person: there the gun sits in the plain idle pose, with no bow pull. The original did it by keeping the player "in use"; port the pose only (`get_arm_pose`: `bow_and_arrow` for the main hand), not the slower walking that being in use brings. Zombies holding a gun keep their own arms.

### Held gun model choice
`ItemRenderGraviGun#handleRenderType`, `#renderItem`. Only the held view is custom; inventory, ground, item frame and head show the flat sprite.

| Setting or option | Drawn in hand |
|---|---|
| `customModel` 0 | flat sprite |
| `forceCustomModel` 1 | simple model |
| `forceCustomModel` 2 | fancy model |
| `forceCustomModel` 0 (default) | original: fancy with Fancy graphics (1.4.7's default), simple with Fast; port: fancy |

Port with data, no drawing code: `items/<gun>.json` is a `minecraft:select` on `minecraft:display_context`. `firstperson_*` and `thirdperson_*` lead to a `minecraft:condition` on `gravrust_gun:custom_model`, then one on `gravrust_gun:fancy_model`; every other context is the flat model. The hook `item_model_property` answers the two properties from the settings. `ClientHost::graphics_options` has no Fast or Fancy preset, so 0 means fancy until Horizon offers one; players on slow machines set 1. "First person" of the original (own player, first-person camera, not the inventory figure) is exactly the `firstperson_*` contexts.

### Held gun model files
`ItemRenderGraviGun#renderItem`. Four geometries, each with a normal and a supercharged texture:

| Model file (`models/item/`) | Side parts | Textures |
|---|---|---|
| `held_simple_first`, `held_simple_third` | `gripside1` first, `gripside2` third | `model_normal`, `model_supercharged` (64x32) |
| `held_fancy_first`, `held_fancy_third` | `sidehandleL`, `gaugethingyL` first; `sidehandleR`, `gaugethingyR` third | `gg_grav`, `gg_supergrav` (256x32), glow `gg_grav_glow`, `gg_supergrav_glow` |

- The supercharged files (`supercharged_held_...`) have the normal one as parent and only change the textures.
- Glow: the whole fancy model drawn a second time with the glow texture, unshaded, at full brightness. The glow textures are only ever fully clear or fully opaque (462 opaque pixels), so the original's blending comes down to cutout: repeat the elements with texture `#glow`, `light_emission` 15, `shade` false, grown by 0.01 px so they do not flicker, leaving out faces with no opaque glow pixel.
- `mods/gravrust_gun/gen_models.py` writes the files from the parts data, `mods/gravrust_gun/art/models/simple.json` and `fancy.json` (from part `other`), one entry per box: `{"part": name, "tex": [u, v], "box": [x, y, z, w, h, d], "pivot": [x, y, z], "rot": [x, y, z] in radians, "mirror": bool, "view": "both"|"first"|"third"}`, with `"texture_size": [w, h]` at the top.
- Box to element: old model units are pixels. `from` = pivot + box offset, `to` = `from` + size, rotated about the pivot; the old order is Rz * Ry * Rx (x applied first), the same as an element's `{"x", "y", "z", "origin"}` rotation in Horizon (`bake.rs`, `ElementMatrix::from_rotation`), so the angles go in as they are, in degrees.
- Faces, old box unwrap at (u, v), size w, h, d: -x (u, v+d, d, h), -z (u+d, v+d, w, h), +x (u+d+w, v+d, d, h), +z (u+2d+w, v+d, w, h), -y (u+d, v, w, d), +y (u+d+w, v, w, d); divided by the texture size, times 16. `mirror` swaps u on each face and swaps the two x faces.
- Elements must lie within -16 to 32. Move the whole model by one offset `c` (pixels) so its middle is at 8, 8, 8.

### Held gun poses
The `display` entries that put the gun where 1.4.7 did. They are 1.4.7's own hand pose, Forge's `renderEquippedItem` (translate (0, -0.3, 0), scale 1.5, rotate 50 y, 335 z, translate (-0.9375, -0.0625, 0)) and `renderItem`'s transforms, multiplied and taken apart for today's hand (first person (0.56, -0.52, -0.72); third person -90 x, 180 y, (1/16, 1/8, -5/8)). Rotation in degrees, order Rx * Ry * Rz; one unit of the model is 1/16 block.

| Model | Rotation x, y, z | Scale x, y, z | Translation `t`, blocks |
|---|---|---|---|
| fancy, first person | -48.34, 86.57, -127.22 | 0.42, 0.42, 0.42 | -0.1648, 0.1646, 0.4380 |
| fancy, third person | 84.62, -80.92, -99.98 | -0.6563, 0.6563, 0.6563 | -0.0088, 0.0286, -0.0461 |
| simple, first person | 159.23, 86.85, 25.79 | 0.6, 0.6, 0.6 | 0.0255, 0.9176, 0.1025 |
| simple, third person | 92.39, -82.58, -92.29 | -0.9375, 0.9375, 0.9375 | -0.1942, 1.3437, -0.0910 |

- `t` is for the model's own origin. With the model moved by `c` pixels, the file's translation in pixels is `16 * (t - R * S * (c / 16 - 0.5))`, and must stay within 80.
- The negative x scale is real: the original's third-person view is mirrored, which is why it draws the other side grip.
- The vanilla and Forge parts are from knowledge of 1.4.7, not from an archive in our packs, and the third-person row takes the gun as a "full 3D" item (`initModPart` calls the obfuscated `o()`, read as `setFull3D`). Compare a screenshot in both views with the original before calling it done.

### other

### Keys to actions
`TickHandlerClient#worldTick`, `#sendKeybind`, `MapPacketHandler#handleServerPacket`. Attack pressed: launch. Use pressed: drop what is held, else try to pick up. Use released: stop pulling. Only with a gun in the main hand and no screen open now or the tick before; each press once, holding repeats nothing.
- The server checks the main hand again.
- **Horizon**: `key_mapping_pre` for `key.attack` and `key.use`, never cancelled. It reports a key's repeat as another press: keep the last state and act on changes only. It is silent while a screen is open, so a release then is missed: `client_tick_post` sends the release when a screen opens during a pull (decided; the original goes on pulling until the next press and release).
- One typed payload, client to server, one byte (1, 2, 3), as in `mods/computercraft/hooks/src/glue/net.rs`. Any other byte is ignored.
- The original's other packets are not ported: the item id check (ids are names now), the ten settings and the block list (all rules run on the server), and the holder and held pairs (only its client-side copy of holding, the zombie's turn and the spiders read them; the port does the last two on the server).
- A controller's presses do not reach `key_mapping_pre`: a `horizon:` gap, not worked round.

### Launch kick
`TickHandlerClient#worldTick` takes 100 from the player's render arm pitch when attack is pressed with a gun, whether or not the server launches anything. Seen in first person only: the gun's hand turns up by 10 degrees (a tenth of the difference, about the view's x axis, front up) within one tick, then loses half of what is left every tick (10, 5, 2.5...), smooth between ticks.
- **Horizon**: `render_hand` turns `render`'s pose for the main hand; the angle is kept in `kick.rs`, set by the key and halved in `client_tick_post`. The field is `EntityPlayerSP#renderArmPitch` by 1.4.7's mappings; how the game draws and halves it is from knowledge.

### Holding and dropping
`TickHandlerServer#updateGrabbing`, `#setGrabbed`. Numbers in 2.6. Once per server tick for every holder, zombies too.
- Let go when the held thing is dead or gone, is what the holder rides, or is in another level; when the holder is dead, gone or has no gun in the main hand; when an enderman is more than 6 from the hold point. Silent. Checked before moving.
- Every tick: velocity to the hold point (`held.rs`), fall distance 0, portal cooldown 5 so it cannot leave by itself; a falling block does not age or land; a fireball's own acceleration is 0. A held player gets `player_set_velocity`.
- Dropping: portal cooldown 0, velocity left as it is (so a quick turn flings it), a fireball flies on along it, `drop` (0.3, 1) at the holder, heard by everyone near.
- A dropped thing is not on the thrown list: it hurts nothing.

### Pulling
`TickHandlerServer#playerTick`, second half. Numbers in 2.5. For each player on the pulling list, each tick, after holding.
- No gun in the main hand: off the list. Nothing or something forbidden in sight: stays on the list, does nothing.
- The look is taken anew each tick, so turning away lets the thing go on with its last velocity.
- Within 4 blocks (position to position): held, `pickup` (0.3, 1), off the list. Fuel for this is the pull's, not a pick up's.
- The pull is added to its velocity, not set, so it comes in faster and faster. A player gets `player_set_velocity`.
- Supercharged gun, a block in sight, `enableChargedGrabbing` 1: hardness and the lists as a near pick up, among them `#gravrust_gun:cannot_grab` (decided), and a full cube or in `#gravrust_gun:pullable_shapes`. It leaves the world as a `block` entity with age -2 and is pulled from the next tick on. A `block` entity being pulled has its age set to -2 each tick.
- Fuel on: enough for one must be there every tick, else nothing happens; 1 is taken when the game time divides by 10. Creative and `keepInventory` players: free (decided).

### Thrown things
`TickHandlerServer#playerTick`, first half; `#getChargedThrow`. Once per server tick for each entry of the thrown list, after holding. `speed` is the one noted a tick before (at first: at the launch).
1. Its way this tick: from its position along its velocity, cut short at the first block. Among entities that can be picked, itself excluded but its thrower not, the nearest whose box grown by 0.3 the way crosses is hit.
2. The one hit takes the whole part of `floor(2.5 * speed) * (V / Vhit / 0.925)`, `V = (height * width * width)^0.33333`, when above 0. It is done again each tick the way still crosses it; only the usual pause after a hit limits it.
3. A creeper that hit something, or that collides now, explodes if `creeperExplosion` is 1, or 2 and the supercharged gun threw it: radius its own (3), twice that when charged, blocks broken only with `mobGriefing`, no fire. It is removed. The note of which gun threw it goes at the first hit, exploding or not.
4. Touching something (on the ground, a wall, a ceiling) or dead: it takes `floor(2.5 * speed)` itself, when above 0, and leaves the list. Otherwise its speed now is noted.
- Damage type `minecraft:arrow`, with the thrower as both its direct and its causing entity: the original made a new arrow for it, and the knockback went away from the thrower.
- A thing touching something when launched never joins the list (decided, as the original): a creeper standing on the ground does not explode, one held in the air does.
- **Horizon**: `entity_hurt`, `level_explode` with the creeper as source and interaction `Mob`, power and radius from `entity_nbt`, `entity_discard`.

### Lightning and the gun
`TickHandlerServer#worldTick`. Every normal gun in the inventory of a player within 3 blocks of the bolt (up to 9 above it) becomes a supercharged one: hotbar and main inventory (the off hand did not exist; the port includes it, decided). The player is still hurt.
- **Horizon**: `entity_struck_by_lightning` has the same box, 3 around and 9 up. Never set `cancel`. It is not asked for a visual-only bolt, where the original does not tell them apart.

### Zombies with a gun
`TickHandlerServer#worldTick`. Each tick, a zombie with a gun in the main hand acts with chance 0.008 (husks, drowned, zombie villagers and zombified piglins too: the class check takes subclasses). Then 0.6: drop what it holds with `drop`, or else a near pick up (range 4); 0.4: launch with the held gun's numbers, which plays `fire` also with no target.
- It never pulls and needs no fuel. Blocks only with `mobGriefing`.
- While holding it faces the held thing, body too (`TickHandlerClient#worldTick`: up to 180 a tick sideways, 5 up and down). The hold point follows its look.
- **Horizon**: `entity_tick_pre`, never cancelled, with `entity_tick_listened`; `mob_look_at` and `entity_set_body_yaw`.

### Settings file
`CommonProxy#loadProperties`, `Settings`. 18 keys in the original, 17 here (no `itemId`); names, defaults and the 0 and 1 stay (2.14).
- Two files, TOML, through `register_configs`, with the original's explanations as comments: a `Common` one, tables `[graboptions]` (`grabablePlayers`, `grabBlockMode`, `grabEntityMode`, `grabBlockWhitelist`, `grabChestTypeAllowed`, `enableChargedGrabbing`, `creeperExplosion`, `grabBlockListIDs`), `[fuel]` (`customFuel`, `customFuelId`, `customFuelMetadata`, `customFuelAmount`) and `[gravigun]` (`graviGunFuel`); a `Client` one, `[client]` (`enableSounds`, `equipGraviGunSound`, `customModel`, `forceCustomModel`).
- `customFuelMetadata` is accepted and ignored: kinds of an item are items of their own now. `customFuelId` is a name, default `minecraft:redstone`. **Without `customFuel` the fuel is `minecraft:glowstone_dust`, not redstone** (`up.aT`, item 348; the file's own text says glowstone).
- `grabBlockListIDs`: names, `#tags` and states, separated by commas: `minecraft:dirt, #minecraft:logs, minecraft:oak_log[axis=x]`. The state replaces the old meta. Empty by default. An entry that cannot be read is logged once and skipped.
- A value out of range or of the wrong type: the default, logged once (the original's -2 switches things off).
- `config_loading` and `config_reloading`: a saved file takes effect within a second or two, without a restart (the original reads it once).
- `enableSounds` 0: this player hears none of the mod's sounds (`play_sound`, `sound` set to `None` for `gravrust_gun:` events).

### Other dimensions, leaving, stopping
`ConnectionHandler#onPlayerChangedDimension`, `#onPlayerLogout`, `EventHandler#onEntitySpawned`, `GraviGun#serverStopping`.
- A player who changes level while holding: the held thing goes to the hold point in the new level and is held again there. If it cannot: let go where it is, with `drop` at the player.
- Logout: let go. The port also takes the player off the pulling list (the original leaves them on it).
- Server stopping: all lists cleared. After a restart nothing is held; a `block` entity saved in flight comes down.
- A death respawn in another level carries nothing: the dead player had let go.
- **Horizon**: `player_changed_dimension` comes after the arrival, so the holding tick must not let go first because the levels differ: `entity_travel_to_dimension` (not cancelled) sets the pair aside until that hook, for 100 ticks at most. `entity_teleport_to_level` gives a new handle: hold again by UUID. It refuses falling blocks, armour stands and what Horizon does not simulate; for our own `block` entity, make a new one in the new level with the same state and data and discard the old, all or nothing.

### Christmas spiders
`TickHandlerClient#worldTick`, `ClientProxy#initTickHandlers`. The date is read once at start: 25 December of the computer's clock. A spider (cave spiders too) that was held is remembered until it dies; whenever it is off the ground and not held its body is turned to `(game time mod 5) / 5 * 360` degrees, 72 further each tick. Only its look changes, not where it walks.
- **Horizon**: a client hook cannot turn another entity's body. The server turns it for each viewer with `entity_set_rotation_for` (stores nothing), so the date is the server's; once on the ground its next real rotation takes over. If the client shows only the head turning, that is a `horizon:` follow_up.

### Sound files
`SoundHandler#onSoundLoad`. Five files in the archive, `gravigun/drop.ogg`, `equip.ogg`, `fail.ogg`, `fire.ogg`, `pickup.ogg`, copied unchanged to `content/assets/gravrust_gun/sounds/`, one event of the same name each in `sounds.json`. No subtitles in the original.
- `fail` is shipped and never played; `gravigun.stop` has no file and no event (both decided: silent as the original).
- Who plays which: 2.17. All at volume 0.3, pitch 1.

### Blocks other mods forbid
`Api#addBlockIDToGrabList`, `GraviGun#processIMCRequests`, `#addBlockIDToGrabList`. Always a blacklist, also with `grabBlockWhitelist` 1, for near pick ups and for pulling. Here it is the block tag `#gravrust_gun:cannot_grab`, empty; other mods and packs add to it. The original's Java API throws for every caller (it looks the method up with `Integer`, the method takes `int`): only the message ever worked.

### Simple model boxes
`ModelGravityGun#<init>`, 19 boxes, texture size 64, 32. For `art/models/simple.json`, in this order.
- `mirror` is false for all 19: the constructor sets the flag after the box is made, when it no longer has an effect (1.4.7's box builds its faces in its own constructor; from knowledge). If a screenshot shows the textures reversed, this is the first thing to doubt.
- All 19 are drawn, one of the two side grips at a time.

| Part | tex | box offset | box size | pivot | rot, radians | view |
|---|---|---|---|---|---|---|
| `base` | 0, 0 | 0, 0, 0 | 5, 5, 5 | -2, 19, -3 | 0, 0, 0 | both |
| `core` | 10, 24 | -11, 0, 0 | 6, 4, 4 | 3, 19.5, -2.5 | 0, 0, 0 | both |
| `corething1` | 0, 12 | -11, 0, 0 | 6, 1, 1 | 3, 19, -3 | 0, 0, 0 | both |
| `corething2` | 0, 10 | -11, 0, 0 | 6, 1, 1 | 3, 19, 1 | 0, 0, 0 | both |
| `corething3` | 0, 14 | -11, 0, 0 | 6, 1, 1 | 3, 21, 1 | 0, 0, 0 | both |
| `corething4` | 0, 16 | -11, 0, 0 | 6, 1, 1 | 3, 21, -3 | 0, 0, 0 | both |
| `frontbig` | 38, 0 | -18, 0, 0 | 1, 5, 5 | 9, 19, -3 | 0, 0, 0 | both |
| `frontsmall` | 0, 26 | 0, 0, 0 | 1, 3, 3 | -10, 20, -2 | 0, 0, 0 | both |
| `clawbottom1` | 0, 18 | -18, 0, 0 | 1, 1, 1 | 9, 18, -1 | 0, 0, 0 | both |
| `claw1` | 0, 20 | -21, 0, 0 | 3, 1, 1 | 9, 17.5, -1 | 0, 0, 0 | both |
| `clawbottom2` | 0, 18 | 0, 0, 0 | 1, 1, 1 | -9, 23, -4 | 0, 0, 0 | both |
| `claw2` | 0, 24 | -21, 0, 0 | 3, 1, 1 | 9, 23.5, -4.5 | 0, 0, 0 | both |
| `clawbottom3` | 0, 18 | 0, 0, 0 | 1, 1, 1 | -9, 23, 2 | 0, 0, 0 | both |
| `claw3` | 0, 22 | -21, 0, 0 | 3, 1, 1 | 9, 23.5, 2.5 | 0, 0, 0 | both |
| `baseright_box` | 40, 10 | 0, 0, 0 | 3, 3, 2 | -1, 20, 2 | 0, 0, 0 | both |
| `baseleft_box` | 40, 15 | 0, 0, 0 | 3, 3, 2 | -1, 20, -5 | 0, 0, 0 | both |
| `gripside1` | 28, 14 | 0, 0, -12 | 2, 2, 4 | -0.5, 20.5, 3 | 0, 0, 0 | first |
| `gripside2` | 28, 14 | 0, 0, -12 | 2, 2, 4 | -0.5, 20.5, 16 | 0, 0, 0 | third |
| `gripback` | 28, 20 | 10, 0, 0 | 5, 2, 2 | -7, 22, -1.5 | 0, 0, 0 | both |

### Fancy model boxes
`ModelGravityGunFancy#<init>`, 57 boxes, texture size 256, 32. For `art/models/fancy.json`, in this order. `mirror` false for all 57, as in the simple model.
- 53 are always drawn, `sidehandleL` and `gaugethingyL` in first person, `sidehandleR` and `gaugethingyR` otherwise.
- `clawtopthin`, `clawrightthin` and `clawleftthin` have one size of 0: a flat sheet seen from both sides.
- `clawleft*` turn 0.3471036 about z where `clawright*` turn 0.3490659: as in the original.

| Part | tex | box offset | box size | pivot | rot, radians | view |
|---|---|---|---|---|---|---|
| `coremain` | 26, 0 | -22, -6, -2 | 10, 4, 4 | 0, 0, 0 | 0, 0, 0 | both |
| `coretop` | 54, 0 | -22, -7, -1 | 10, 1, 2 | 0, 0, 0 | 0, 0, 0 | both |
| `corebottom` | 54, 0 | -22, -2, -1 | 10, 1, 2 | 0, 0, 0 | 0, 0, 0 | both |
| `coreright` | 54, 3 | -22, -5, 2 | 10, 2, 1 | 0, 0, 0 | 0, 0, 0 | both |
| `coreleft` | 54, 3 | -22, -5, -3 | 10, 2, 1 | 0, 0, 0 | 0, 0, 0 | both |
| `corebackmain` | 78, 20 | -12, -7, -3 | 4, 6, 6 | 0, 0, 0 | 0, 0, 0 | both |
| `corebacktop` | 98, 27 | -12, -8, -2 | 4, 1, 4 | 0, 0, 0 | 0, 0, 0 | both |
| `corebackbottom` | 98, 27 | -12, -1, -2 | 4, 1, 4 | 0, 0, 0 | 0, 0, 0 | both |
| `corebackright` | 114, 27 | -12, -6, 3 | 4, 4, 1 | 0, 0, 0 | 0, 0, 0 | both |
| `corebackleft` | 114, 27 | -12, -6, -4 | 4, 4, 1 | 0, 0, 0 | 0, 0, 0 | both |
| `corefrontmain` | 78, 0 | -23, -7, -3 | 1, 6, 6 | 0, 0, 0 | 0, 0, 0 | both |
| `corefronttop` | 92, 0 | -23, -8, -2 | 1, 1, 4 | 0, 0, 0 | 0, 0, 0 | both |
| `corefrontbottom` | 92, 0 | -23, -1, -2 | 1, 1, 4 | 0, 0, 0 | 0, 0, 0 | both |
| `corefrontright` | 102, 0 | -23, -6, 3 | 1, 4, 1 | 0, 0, 0 | 0, 0, 0 | both |
| `corefrontleft` | 102, 0 | -23, -6, -4 | 1, 4, 1 | 0, 0, 0 | 0, 0, 0 | both |
| `frontmain` | 114, 0 | -25, -5.5, -1.5 | 2, 3, 3 | 0, 0, 0 | 0, 0, 0 | both |
| `fronttop` | 124, 0 | -25, -6.5, -1.5 | 2, 1, 3 | 0, 0, 0 | 0, 0, 0 | both |
| `frontbottom` | 124, 0 | -25, -2.5, -1.5 | 2, 1, 3 | 0, 0, 0 | 0, 0, 0 | both |
| `frontright` | 134, 0 | -25, -5.5, 1.5 | 2, 3, 1 | 0, 0, 0 | 0, 0, 0 | both |
| `frontleft` | 134, 0 | -25, -5.5, -2.5 | 2, 3, 1 | 0, 0, 0 | 0, 0, 0 | both |
| `Rstick3` | 0, 15 | -22, -3, 3 | 10, 1, 1 | 0, 0, 0 | 0, 0, 0 | both |
| `Lstick2` | 0, 15 | -22, -6, -4 | 10, 1, 1 | 0, 0, 0 | 0, 0, 0 | both |
| `Rstick1` | 0, 15 | -22, -8, 1 | 10, 1, 1 | 0, 0, 0 | 0, 0, 0 | both |
| `Lstick3` | 0, 15 | -22, -3, -4 | 10, 1, 1 | 0, 0, 0 | 0, 0, 0 | both |
| `Rstick2` | 0, 15 | -22, -6, 3 | 10, 1, 1 | 0, 0, 0 | 0, 0, 0 | both |
| `Lstick1` | 0, 15 | -22, -8, -2 | 10, 1, 1 | 0, 0, 0 | 0, 0, 0 | both |
| `Mainbody` | 0, 0 | -8, -7.5, -3.5 | 6, 8, 7 | 0, 0, 0 | 0, 0, 0 | both |
| `bodyleftmain` | 42, 23 | -8, -6, -6.486667 | 5, 5, 4 | 0, 0, 0 | 0.0872665, 0, 0 | both |
| `bodylefttop` | 42, 18 | -7, -7, -6.486667 | 3, 1, 4 | 0, 0, 0 | 0.0872665, 0, 0 | both |
| `bodyleftbottom` | 42, 18 | -7, -1, -6.486667 | 3, 1, 4 | 0, 0, 0 | 0.0872665, 0, 0 | both |
| `bodyleftfront` | 42, 11 | -9, -5, -6.486667 | 1, 3, 4 | 0, 0, 0 | 0.0872665, 0, 0 | both |
| `bodyleftback` | 42, 11 | -3, -5, -6.486667 | 1, 3, 4 | 0, 0, 0 | 0.0872665, 0, 0 | both |
| `bodyrightmain` | 42, 23 | -8, -6, 2.5 | 5, 5, 4 | 0, 0, 0 | -0.0872665, 0, 0 | both |
| `bodyrighttop` | 42, 18 | -7, -7, 2.5 | 3, 1, 4 | 0, 0, 0 | -0.0872665, 0, 0 | both |
| `bodyrightbottom` | 42, 18 | -7, -1, 2.5 | 3, 1, 4 | 0, 0, 0 | -0.0872665, 0, 0 | both |
| `bodyrightfront` | 42, 11 | -9, -5, 2.5 | 1, 3, 4 | 0, 0, 0 | -0.0872665, 0, 0 | both |
| `bodyrightback` | 42, 11 | -3, -5, 2.5 | 1, 3, 4 | 0, 0, 0 | -0.0872665, 0, 0 | both |
| `stock1` | 26, 8 | -2, -6.5, -2.5 | 2, 6, 5 | 0, 0, 0 | 0, 0, 0 | both |
| `stock2` | 28, 28 | -3, -2.5, -1 | 5, 2, 2 | 0, 0, 0 | 0, 0, 0.3839724 | both |
| `stock3` | 18, 27 | 2, -2, -1 | 3, 3, 2 | 0, 0, 0 | 0, 0, 0 | both |
| `stock4` | 6, 26 | 5, -2, -1 | 4, 4, 2 | 0, 0, 0 | 0, 0, 0 | both |
| `clawtopbase` | 106, 0 | -24, -8.5, -0.5 | 3, 2, 1 | 0, 0, 0 | 0, 0, 0 | both |
| `clawtopthick` | 0, 17 | -18, -19.5, -0.5 | 1, 5, 1 | 0, 0, 0 | 0, 0, -0.3490659 | both |
| `clawtopthin` | 0, 17 | -19.5, -19.5, 0 | 1, 5, 0 | 0, 0, 0 | 0, 0, -0.3490659 | both |
| `clawtopend` | 0, 17 | -23, -20.5, -0.5 | 5, 1, 1 | 0, 0, 0 | 0, 0, -0.3490659 | both |
| `clawrightbase` | 106, 0 | -24, -1, 2.5 | 3, 3, 1 | 0, 0, 0 | 0.8726646, 0, 0 | both |
| `clawrightthick` | 0, 17 | -19, -3, 10.5 | 1, 1, 6 | 0, 0, 0 | -0.6981317, -0.3490659, 0.3490659 | both |
| `clawrightthin` | 0, 17 | -20.5, -2.5, 10.5 | 1, 0, 6 | 0, 0, 0 | -0.6981317, -0.3490659, 0.3490659 | both |
| `clawrightend` | 0, 17 | -24, -3, 16.5 | 5, 1, 1 | 0, 0, 0 | -0.6981317, -0.3490659, 0.3490659 | both |
| `clawleftbase` | 106, 0 | -24, -1, -3.5 | 3, 3, 1 | 0, 0, 0 | -0.8726646, 0, 0 | both |
| `clawleftthick` | 0, 17 | -19, -3, -16.5 | 1, 1, 6 | 0, 0, 0 | 0.6981317, 0.3490659, 0.3471036 | both |
| `clawleftthin` | 0, 17 | -20.5, -2.5, -16.5 | 1, 0, 6 | 0, 0, 0 | 0.6981317, 0.3490659, 0.3471036 | both |
| `clawleftend` | 0, 17 | -24, -3, -17.5 | 5, 1, 1 | 0, 0, 0 | 0.6981317, 0.3490659, 0.3471036 | both |
| `sidehandleL` | 60, 23 | -7, -5, -12.48667 | 3, 3, 6 | 0, 0, 0 | 0.0872665, 0, 0 | first |
| `sidehandleR` | 60, 23 | -7, -5, 6.513333 | 3, 3, 6 | 0, 0, 0 | -0.0872665, 0, 0 | third |
| `gaugethingyL` | 0, 28 | -3.5, -7, -6 | 1, 2, 2 | 0, 0, 0 | 0, 0, 0 | first |
| `gaugethingyR` | 0, 24 | -3.5, -7, 4 | 1, 2, 2 | 0, 0, 0 | 0, 0, 0 | third |

### What the last pass compared
Registered in the Java against the outline, all parts together: items 1 with 2 variants / 2 items; entities 1 / 1; recipes 2 / 2; renderers 2 (entity, item) / 2; models 2 / 2; textures 7 / 7; sounds 5 / 5; settings 18 / 18, of which `itemId` is not ported; packets 4 (key byte; id 0 up, id 0 down, id 2 down) / 4, one ported; keys read 2 (attack, use) / 2, of its own none; tick handlers 2 (server, client) / 2; events 3 (entity joins a world, entity interaction, sound load) / 3; player and connection handlers 4 that do something (login on the client, connection closed, logout, change of dimension) / 4, the first two only for packets not ported; messages from other mods 2 / 2; API methods 2 / 2. Blocks, block entities (`CommonProxy#registerTileEntity` has no caller), generators, smelting recipes, GUIs, containers, commands, key bindings: none.
- Found by this pass: the launch kick, and that the default fuel is glowstone dust.
- `EntityHelper#isLookingAtMoon` has no caller; `CommonProxy#spawnParticle` is empty and has none.
<!-- parts:end -->
