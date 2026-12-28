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
- Damage type `minecraft:arrow`, directly from the thrown thing (the original made an arrow for it), caused by the thrower.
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
