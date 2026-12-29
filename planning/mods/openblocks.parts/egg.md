# OpenBlocks: group `egg` (part egg)

Two things: the golden egg (block `goldenegg`, its tile entity `TileEntityGoldenEgg`, drawn only by a tile entity renderer) and the mini me it hatches (entity `mini_me`, `EntityMiniMe`). The egg lifts blocks with the carried-block entity of group `crane` (`EntityBlock`, key `crane-carried-block`). Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`; the library under `assets/decompiled/OpenModsLib-1.7.10-0.10.1/openmods/`.

Registry: `OpenBlocks.java` 537-538 (`goldenegg`, tile entity `TileEntityGoldenEgg`, texture name `egg`); 239 (`ENTITY_MINIME_ID` 710); 350 (`EntityRegistry.registerModEntity(EntityMiniMe.class, "MiniMe", 710, ...)`, tracking range 64, update every 1 tick, velocity sent); 323 (`EntityMiniMe.OwnerChangeEvent` registered as a network event, replaced here by a payload). Client: `ClientProxy.java` 176 (the egg's tile entity renderer), 206-208 (the mini me renderer, bound only when the egg exists), 129 (the owner-change handler). Recipe: `Config.java` 598-599.

Overview: the egg is a block that is not opaque and draws only through its tile entity. Placed by a player, it remembers the player's profile. It then goes through its stages: four random waits (about 15 seconds in all on average), a 400-tick float during which it tries about 67 random cells in its area and lifts those the whitelist accepts, a 10-tick fall that drops the lifted blocks, and an explosion (breaking blocks around, not the lifted ones, which are already falling), and leaves a mini me: a child mob with its owner's skin that rides its owner and breaks flowers and torches.

Java files read: `TileEntityGoldenEgg.java` (32-287: fields, tick, save, the state enum), `BlockGoldenEgg.java`, `TileEntityGoldenEggRenderer.java`, `ModelEgg.java`, `EntityMiniMe.java` (48-266), `EntityMiniMeRenderer.java`, `ModelMiniMe.java`, `EntityAIPickupPlayer.java`, `EntityAIBreakBlock.java`. The library's `SyncedTileEntity.java` (23-109: the save and sync map).

### goldenegg

- Class `BlockGoldenEgg` (extends `OpenBlock`). Registry name `goldenegg`, creative tab OpenBlocks, default item block (its item is the block's item; no item class).
- Material ground (`field_151578_c`). Not opaque (`func_149662_c` false). Render mode `TESR_ONLY`: no block model; the 3-D egg is drawn by the tile entity renderer only. Hardness and step sound: not set here (OpenBlock defaults: hardness 1.0, stone sound).
- Inventory icon: the texture named `egg` (`textureName`). No item renderer is registered for it in `ClientProxy` (the 3-D egg is not drawn in the inventory: the port draws the icon only).
- Click: nothing. Neither the block nor the tile entity has an activation method. Redstone: none. Neighbour changes: none. No inventory, no energy, no fluid, no sides.
- Placed by a player (`onBlockPlacedBy`, server only): the tile entity's owner is the placer's profile. Placed by anything else: no owner (see the fallback in `goldenegg: stages`).
- Break (`onBlockBroken`, `IBreakAwareTile`): the tile entity drops its lifted blocks (`goldenegg: when it breaks, unloads or stops`). The block itself drops one `goldenegg` item (default block drop; not overridden).
- Recipe (Config.java 598-599): shaped, 9 cells `ggg / geg / ggg`, `g` = `ingotGold` (port: `c:ingots/gold`), `e` = `minecraft:egg`. One goldenegg.
- Setting: `egg/pickBlocks` (`Config.eggCanPickBlocks`, default true, group egg). Off: the float picks nothing; the stages, the rise, the fall and the hatching stay as they are. The online flag of the row: not checked.
- Saved (`func_145841_b`): `Owner` (the profile: UUID and name) when there is an owner; the stage, which `SyncedTileEntity` saves through its sync map (the stage is a synced field from `createSyncedFields`). Read (`func_145839_a`): `owner` (a name, resolved through the server's profile cache), `OwnerUUID` (a UUID string, no name), `Owner` (the compound). Not saved: `tickCounter`, the rotation and progress (client), the lifted blocks list.

### goldenegg: stages

Server side unless said. The stage is the synced enum `TileEntityGoldenEgg.State`; each tick the server runs the current stage's `onServerTick`, then `getNextState`, and moves on when it returns a state (then `onEntry` and a sync). `tickCounter` counts server ticks and is set by the stage on entry.

| stage | client spin, deg per tick (smoothed 0.9 old, 0.1 new) | client rise speed (progress per tick) | phantom and star | onEntry / per tick | leaves when |
|---|---|---|---|---|---|
| INERT | 0 | 0 | no | counts up | a try: `tickCounter % 100 == 0` and a roll below 0.8 |
| ROTATING_SLOW | 1 | 0 | no | counts up | the same try, to ROTATING_MEDIUM |
| ROTATING_MEDIUM | 10 | 0 | no | counts up | the same try, to ROTATING_FAST |
| ROTATING_FAST | 50 | 0 | no | counts up | the same try, to FLOATING |
| FLOATING | 100 | +0.0025 (progress 1.0 at 400 ticks, offset 5 blocks) | yes | entry: `tickCounter = 400`; per tick: `tickCounter -= 1`, and the lift (see `goldenegg: lifting`) | `tickCounter <= 0`, i.e. after 400 ticks, to FALLING |
| FALLING | 150 | -0.1 (back to 0 in 10 ticks) | yes | entry: `tickCounter = 10` and drop every lifted block; per tick `tickCounter -= 1` | `tickCounter <= 0`, after 10 ticks, to EXPLODING |
| EXPLODING | 666 | 0 | yes | entry: explode (below) | never (the block is gone) |

- A try is made on each tick where the counter is a multiple of 100 (the counter rises by one each tick in the first four stages and is never reset between them). Each try passes with 80%. The mean wait per stage is about 75 ticks; the four waits together about 300 ticks; the whole egg takes about 710 ticks on average (about 36 seconds).
- Explode (`explode()`, on EXPLODING entry): the egg block becomes air (no drop, no break callback); an explosion of power 2.0 at the centre of the block (`x+0.5, y+0.5, z+0.5`), no source entity, blocks broken (the explosion's "smoking" flag), no fire; then a mini me is made with the owner's profile, or with the fallback profile when there is none: UUID `d4d119aa-d410-488a-8734-0053577d4a1a`, no name. It is placed at the same centre with yaw 0 and spawned after the explosion. The egg item is not dropped.
- Saved counter: `tickCounter` is not saved. A reload in FLOATING starts with the counter at 0, so the float ends at its first tick (FALLING at once, EXPLODING 10 ticks later). Kept as the original (a question for the conductor, see Open questions).

### goldenegg: lifting

- Only in FLOATING, server side, on each tick with the setting on: a roll `nextInt(6) == 0` (about one try in six); the cell is `x + nextInt(20) - 10`, `y + nextInt(2) - 1`, `z + nextInt(20) - 10` (x and z from -10 to 9, y -1 or 0 from the egg). If `MagnetWhitelists` (group crane) accepts the block there, the egg lifts it: a fake player (`FakePlayerPool`) asks `EntityBlock.create(fake player, world, x, y, z)` for the carried-block entity (crane's: it takes the block out of the world; `null` when it cannot). If it is not null: air resistance off, gravity off, motion y +0.1 per tick, added to the egg's list and to the world.
- Expected count: about 400 / 6 = 67 tries per float; how many lift depends on the blocks around (not checked: the whitelist is crane's).
- A lifted block rises 0.1 blocks per tick while it has no gravity: a block lifted on the first tick rises about 40 blocks by the end of the float; a later one rises less.
- Port guard (classic-bug policy, rule 2): a lifted block that reaches the world's top build height is set to fall there; the rise never goes above the build height. (The build height value: not checked; the engine's world height is used.)

### goldenegg: when it breaks, unloads or stops

Every lifted block comes back or drops. Where each one ends up:

- Normal hatch: FALLING entry sets each block's motion to -0.9 and gravity on, then clears the list. Each block falls from where it is (up to about 40 blocks above the egg) and lands; what a landing does (placed back or dropped as an item) is the crane's rule (`crane-carried-block`), not decided here.
- The egg is broken while floating (`onBlockBroken`): the same as the normal hatch, at once. The egg block drops its item; the lifted blocks fall where they are.
- The egg is broken while in another stage: nothing is lifted, nothing to do.
- The chunk of the egg unloads (`on_chunk_unloaded`), or the server stops (`server_stopping`, before the save): the original leaves the lifted blocks in the world with gravity off, so they float forever (they keep no link to the egg after the reload). Port fix (classic-bug policy, rule 1): on either event the tile entity sets every lifted block to fall (as the hatch does) and saves nothing of them; on load (`block_entity_on_load`) it also sets any block whose UUID it saved in a `CarriedBlocks` list to fall, and drops the list.
- The egg is replaced by another block without its break callback (`setblock`, another mod): the original leaves the lifted blocks floating too. The port drops them when the egg's chunk unloads or the server stops (above). A hook for a tile entity removal was not found (`block entity removed` and `unload` tried: see Engine features), so this case is a gap for the follow-ups.
- The explosion: the lifted blocks are already falling at EXPLODING; they are not in the explosion's block list.
- Items: a lifted block dropped as an item is the crane's; the egg never gives an item for a lifted block, so nothing is duplicated.

### goldenegg: drawing

Client only, through the tile entity renderer (`TileEntityGoldenEggRenderer`, `func_147500_a`). Each frame: translate to `(x+0.5, y+1, z+0.5)`, flip 180 degrees about X (the egg hangs from the block top), move down by `offset = progress * 5` (rises by up to 5 blocks in the world), spin by the smoothed rotation about Y.

- The egg model (`ModelEgg`, texture `textures/models/egg.png`, 128 by 64): six stacked boxes, 16 pixels tall (one block), widest 14 pixels (x and z from -7 to 7). It fills its block when flipped.
- Brightness of the egg: `128 + 128 * progress` (the light ramps from half to full brightness as it rises); INERT to ROTATING_FAST show 128 (progress 0 until FLOATING).
- Phantom (FLOATING, FALLING, EXPLODING): a second copy of the model drawn with additive blending (source alpha, one), alpha `0.2 + 0.8 * progress`, scale `1.5 * (0.2 + 0.8 * progress)`, moved down by `0.1 * progress`, full brightness, lighting off.
- Star (the same three stages): up to 60 beams at progress 1 (count `(p + p*p)/2 * 60`), each a fan of triangles from the centre to three points at distance `1 + 2*f2 .. 3 + 2*f2` (random, seeded 432 each frame, so the same beams each time), tip distance `5 + 10*f2 .. 15 + 10*f2`, where `f2 = (p - 0.8) / 0.2` once progress passes 0.8 (beams reach out and fade in FALLING). Colour white at alpha `192 * (1 - f2)` to gold (#FFD700) at alpha 0. Depth writes off; the star turns about the axis (0.5, 1, 0.5) at `rotation * -0.2` degrees.
- The renderer's bounding box covers the whole column (from -1024 to 1024), so the egg is drawn whenever its chunk is in view.
- Client-only state: spin and progress are not saved and not synced; a player who joins during a float sees the rise start again (the original's behaviour, kept).

### mini_me

- Class `EntityMiniMe` (extends `EntityCreature`, implements spawn data). Registry name `mini_me`, network id 710 in the original (tracking range 64, update every tick, velocity sent). Not vanilla: its own entity type.
- Size: hitbox 0.6 wide, 0.95 tall. Rider offset `height + 0.15` (1.1). It is a child (`isChild` true): the renderer draws it small.
- Attributes: max health 10; movement speed 0.3. Never despawns (`canDespawn` false). Its AI is enabled (`isAIEnabled` true).
- Drops: none (no drop method in the class; the mob base gives none). Dies like a mob; a rider is put off by the engine.
- Owner: a profile (UUID and name) from the egg (or the fallback profile, see `goldenegg: stages`). Saved: `Owner` (compound, the profile) and `pickupCooldown` (int). Read: the same three forms as the egg (`owner` name through the server's profile cache, `OwnerUUID`, `Owner`). Spawn data: a flag, then the profile when there is one.
- Click: nothing of its own (no interaction method). Naming it with a name tag changes its owner (`mini_me: skin and owner`).
- Sounds: none of its own in the class (the mob base's sounds apply: not checked). Particles: none of its own.
- The explode spawn (above) is its only way in.

### mini_me: AI

Goals (priority, from `EntityMiniMe` 66-71; the mutex bit 3 is shared by the pick-up and the break):

1. swimming (`EntityAISwimming`).
2. pick up the owner (`EntityAIPickupPlayer`, mutex 3).
3. break a flower or torch (`EntityAIBreakBlock`, mutex 3).
4. wander at speed 1.0 (`EntityAIWander`).
5. watch the closest player within 6 blocks (`EntityAIWatchClosest`).
6. look idle (`EntityAILookIdle`).

Two navigator flags are set in the constructor (what they allow is not checked: their names are not in the names table).

- Pick up (`EntityAIPickupPlayer`): may start only when the pick-up cooldown is 0 and the navigator is idle. Server side: finds players within 10 blocks (the box grown by 10 in each direction) whose UUID is the owner's UUID and who ride nothing. Walks to the player at speed 1.0 and, when less than 1 block away, makes the player ride it (`func_70078_a`). It goes on while the owner is alive, near and not riding; the goal stops when the navigator stops.
- Ridden: the mini me walks as usual, with the rider on top (1.1 blocks up). Its arms go up while ridden (the model sets the two arms to a pitch of -3 and a roll of plus or minus 0.3).
- Dismount: when the rider leaves (`wasRidden` true and no rider), the pick-up cooldown is set to 1200 ticks (60 seconds); it counts down each tick in `onLivingUpdate`. The cooldown is saved.
- Break (`EntityAIBreakBlock`): on server ticks where `(tick + offset) % 4 == 0`, with `offset = random(0..9)` seeded by the entity id, and when the navigator is idle: up to 20 tries of a cell at `x + rand(-8..7)`, `y + rand(-1..1)`, `z + rand(-8..7)`. A cell is a target when it is a vanilla flower (`BlockProperties.isFlower`) or a torch (names table: `field_150478_aa` is torch). The goal walks next to it at speed 1.0; within 1 block, the server posts a break event for a fake player; if no one cancels it and the fake player can harvest the block, the block drops its item (`dropBlockAsItem`, fortune 0) and the cell becomes air. The target is cleared after each try. The dropped item is not picked up by the mini me.
- Stop: the break goal stops when the navigator is idle, the cell is no longer a flower or torch, or the mini me is dead.
- Wander, watch and look: the mob base's versions, unchanged.

### mini_me: skin and owner

- Client: the skin is the owner's (`getLocationSkin`, `getResourceLocation`): the skin texture of the owner's profile from the client's texture cache; when there is no owner or the skin is not loaded, the default Steve skin (`AbstractClientPlayer` default). The renderer is `RenderBiped` with `ModelMiniMe` (a biped model with a 64 by 32 texture, model scale 0.5, shadow 0.5), its texture per entity.
- Server, owner profile filled (`fetchFullProfile`): when a profile has no `textures` property, the original asks the session service on the server tick. Port fix (classic-bug policy, rule 1, no freeze): the profile is resolved off the tick (`resolve_name` or the profile hook) and the skin appears when it arrives; a profile already holding `textures` is used as it is.
- Rename (`setCustomNameTag`, from a name tag): when the new name is not the owner's name, the server looks the name up (profile cache, a network call) and sets the owner to that profile (or none when it is unknown); then it sends the owner change to every client. Port: the lookup is off the tick (as above); the owner change is a payload to the clients (`add_payload`).
- Owner change, client: the new profile replaces the old one and the skin changes at once.
- Fallback owner (no owner): the UUID `d4d119aa-d410-488a-8734-0053577d4a1a` with no name; its skin is that account's (not checked which skin it has). The pick-up never matches it: no player has that UUID unless it is that account.

## For base

- Display names: `goldenegg` and `mini_me` from the jar's `assets/openblocks/lang/en_US.lang` (not read here; base copies them). No name made up.
- Creative tab: `tabOpenBlocks` (the goldenegg block; the mini me has no item, so no tab entry).
- Textures: `egg` (the block's icon, `textures/blocks/egg.png` by the `textureName`: file name not checked), `textures/models/egg.png` (the 3-D egg, 128 by 64), the mini me's biped texture is vanilla (the Steve default) or the owner's skin.
- Sounds: none in this group.
- Tags and vanilla names: the recipe uses `c:ingots/gold` (vanilla `gold_ingot`) and `minecraft:egg`. `Items.field_151110_aK` is `egg` (`planning/mods/openblocks.names.md`). Flowers use the vanilla flower tag; torch is `minecraft:torch`.
- Settings: `egg/pickBlocks` as above (the setting table of `base.md` holds the row).

## Engine features

`make hook-find` names used (each found; the three wordings before a gap were tried where a gap is noted):

- Tile entity ticks on the server: `block_entity_tick`; tile entity loads with its saved data: `block_entity_on_load`; its unload: `on_chunk_unloaded`; the server stops: `server_stopping`, `server_stopped`.
- The egg's placer: `set_placed_by`. The egg's break callback: not searched yet (the code ticket runs `make hook-find` for "block broken" first).
- Fake player for the pick-up and the break: `fake_player`, `player_is_fake`, `player_remove_fake`. The break goal's event (protection may cancel it): `break_block` (cancel; asked for a player's break, the port asks it for the fake player too). Break effects: `level_block_break_effect`.
- Gravity and motion of an entity: `entity_set_no_gravity`, `entity_no_gravity`, `entity_set_velocity`, `entity_teleport_to`.
- Explosion: `level_explosion_destroy_blocks` and the host's `level.explode(...)` (power 2, no fire, blocks broken), `explosion_start` (listen, cancel).
- Spawn: `entity_join_level`, `entity_added_to_level`.
- Mini me's AI: `mob_add_goal` (goals by priority), `mob_move_to`, `mob_move_to_path`, `mob_stop`, `mob_set_navigation_ticks`.
- Mini me: attributes `living_set_attribute_base`, `living_attributes`; child: `mob_set_baby`, `living_baby`. Never despawning: the engine's despawn rule for a mob that cannot despawn (not searched; the code ticket checks it).
- Riding: `entity_mount`, `entity_start_riding`, `entity_dismount_location`.
- Owner and skin: `player_profile` (the UUID, name and `textures` of a profile), `resolve_name` (a name to a profile with its signed textures), `player_set_profile_property` (not needed), `client_player_skins` (skin texture of a player in the Tab list: an offline owner is not covered), `resolve_player_skin` (the local player only).
- Rename: `player_name_entity` (a server player named a mob with a name tag, after its name changed).
- Payload to clients: `add_payload` (an entity of the mod's own sends its owner change when it changes, and once to a player who starts to see it).
- Drawing: `block_entity_submit` with `BlockEntityDrawContext` (`model_part`, `kept_model`, `quad`, `rotate_about`) for the egg; `render_living_tint` (colour only, not the skin).
- Gaps found (follow-ups): a mob drawn with a skin texture chosen per entity (the mini me's skin): `render_living_*` gives a colour and the worn items, not a texture (tried: `player skin`, `skin`, `render player`). A tile entity removed without its break (`block entity removed`, `unload`: none found for the removal).

## Sounds and particles

- The egg: no sound and no particle of its own (the explosion makes the usual sound and smoke). The stars and phantom are drawn, not particles.
- The mini me: none of its own.

## Open questions

1. Save `tickCounter` so a float resumes after a reload? The original does not, and a reload ends a float at once. Kept as the original unless the conductor says otherwise.
2. `MagnetWhitelists` (crane): does it accept the egg's own cell (the cell range includes 0,0)? Not checked.
3. The world's build height the rise stops at: the engine's value, not read here.
4. The fallback UUID's skin (`d4d119aa-d410-488a-8734-0053577d4a1a`): not checked.
5. The key of the `MagnetWhitelists` ticket: expected inside `crane-carried-block`; the egg's lift ticket is ordered after that key. If crane names another key for the whitelist, add it there.
6. Gap for the follow-ups: a tile entity's removal without its break; a mob drawn with a chosen skin texture.
7. Display names: from the lang file, by `base-content`.
8. Names not in the names table (`func_110163_bv`, `func_75491_a`, `func_75495_e`, `func_70650_aV` as "AI enabled", `func_70631_g_` as "child"): read from the Java's structure, not by name; not checked beyond that.
9. The lifted blocks' landing rule: crane's (`crane-carried-block`).

## Conductor's answers (they win over the open questions above)

1. The tick counter is not saved, as in the original: a reload ends a float and the lifted blocks come down.
2. The egg never lifts itself: a block with a block entity passes `testBlock` only when it is in the container whitelist (vanilla containers), and the egg is not.
3. The rise stops at the level's build top (`level_height`).
4. and 6. The mini me has a renderer of its own (`register_entity_renderers`) that draws a player model (wide or slim) with any texture path; `client_player_skins` gives the owner's skin while the owner is listed, kept by the client for the session; without one, the game's default skin for that UUID. No engine gap.
5. The whitelist is `crane-whitelists` if crane has a ticket of that key, else `crane-carried-block`; the lift ticket is after both that exist.
6. The egg taken away without a break (/setblock, a piston, another mod): `pre_remove_side_effects` (hook, block_entity part) lets go of the lifted blocks. No engine gap.
9. Landing: crane's rule.
