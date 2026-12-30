# OpenBlocks: group `glider` (part glider)

The hang glider item, the entity it opens (ridden by its player, not a mount), the thermal lift and the variometer (client sound and three keys), the body tilt while flying and the glider's draw. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`:

- `common/item/ItemHangGlider.java` (14-45), `common/entity/EntityHangGlider.java` (25-258), `common/IVarioController.java`, `common/Vario.java` (3-154), `common/BeepGenerator.java` (11-218)
- `client/bindings/KeyInputHandler.java` (13-78), `client/GliderPlayerRenderHandler.java` (9-20), `client/ClientTickHandler.java` (11-37, the per-frame update), `client/renderer/entity/EntityHangGliderRenderer.java` (12-90), `client/renderer/item/ItemRendererHangGlider.java` (15-55)
- Registry: `OpenBlocks.java` 554-555 (item `hangglider`), 343 (entity `Hang Glider`, id 701, tracking range 64, update frequency 1, velocity updates on). Recipe: `Config.java` 650. Setting: `Config.java` 368-374.

Side notation: **owner** = the player who has the glider out, on that player's own client; **server**; **other** = every other client. The entity's tick (`func_70071_h_`) has no side check: it runs on every side and moves that side's copy of the player.

Vanilla names: `planning/mods/openblocks.names.md`. Names not there are written as their code, marked "not in names.md".

### hangglider
- Class `ItemHangGlider` (extends `Item`). Registry name `hangglider`, creative tab `tabOpenBlocks`. No durability, no tool, no max stack size set (the item class default, not checked).
- Right click (`func_77659_a`, `onItemRightClick`, server only; the stack is returned unchanged, never used up):
  - if the server has a glider out for this player (`spawnedGlidersMap`), it is removed;
  - else one is spawned at the player's position with the player's pitch and yaw, and added to the world.
- Recipe (`Config.java` 650): shaped, one hangglider from `openblocks:gliderwing` (the base group's material, one id), `c:rods/wooden`, `openblocks:gliderwing`, as one row `wsw`.
- In the hand: no own draw while a glider of the holder is out (see hang glider render, the hand part).
- Settings: none of its own (the thermal setting is on the entity's feature).
- Not kept on save and reload: the glider is not written (`hang_glider`).

### hang_glider
- Class `EntityHangGlider` (extends `Entity`, implements the spawn-data interface). Registry name `hang_glider`, display name `Hang Glider`, id 701, tracking range 64, update frequency 1, velocity updates on.
- No `setSize` in the Java: the hitbox is the engine's default (not checked). Not pickable and not collidable: the Java does not override either (engine general-entity default off, matches).
- Who owns it: `player` is set by the item's spawn (server) or by the spawn data on other clients (`readSpawnData`, the player's entity id, an int; the id -42 is written when the owner is null and logs a warning). Clients keep a map from player to glider (weak keys and values in the Java; the port uses explicit removal, see Decisions).
- Spawn data: the entity writes the owner's id only. On a client, `readSpawnData` acquires the variometer controller only when the owner is the local player; an unknown id kills the entity at once.
- Attributes that are not saved: `func_70037_a` and `func_70014_b` are empty and the save check (`func_70039_c`, name not in names.md) returns false, so no glider is written to the world.
- Validity (`isGliderValid`, every tick on every side, and every frame on clients): valid while the owner is not dead, the glider is not dead, the owner's held item (`func_70694_bm`, the main hand) is a `hangglider`, and the owner's dimension (`field_73011_w.field_76574_g`) equals the glider's. Otherwise the glider removes itself (`func_70106_y`).
- Removal (`func_70106_y`): removes the player's record, and when the variometer controller is valid, kills its watchdog and releases it, clearing the vario counters.

#### Follow (where the glider sits)
- Server, each tick (`fixPositions(player, false)`): copies the owner's previous and current position, sets its position to the owner's position, then raises it by 1.2 blocks (`field_70163_u` and the previous and last-tick y, plus 1.2). Copies the owner's previous body yaw (`field_70760_ar`) and body yaw (`field_70761_aq`) to its previous and current yaw, and the owner's pitch (`field_70125_A`); none of these codes is in names.md. Sets its velocity to the owner's position change this tick.
- Owner's client, each rendered frame (`updateGliders`, from `ClientTickHandler.onRenderTickStart`, phase START, when a world exists): the same copy, but with no 1.2 offset for the local player (in 1.7.10 the own player's `posY` on the client is 1.62 above the feet, so the owner's glider and its noise are taken there). For other players the 1.2 offset applies, as on the server.
- A glider whose validity fails in the frame is removed on that client too.

#### Deployed (flying)
- Deployed = the owner is not on the ground (`field_70122_E`, not in names.md), not in water (`func_70090_H`) and not sleeping (`func_70608_bn`). Evaluated every tick on the server, written to the synced flag (watcher slot 17, a byte: 1 deployed, 0 not), and read by every client through that flag.
- Default flag value before any tick: 1 (deployed), so a new glider reads as deployed on the clients until the first server tick.
- The flag is server-set and read on each client; the port has no hook for a mod entity's own synced value (see gaps).

#### Flight, per tick while deployed (see `flight` for the numbers)
- Runs on every side (no side check). The numbers move the owner's copy of the player. The owner's client moves the owner (predicted); the server moves its copy with the same numbers (the Java's authority). Other clients run the same tick on a remote player, where the packets overwrite the change.
- The gate: the owner's vertical motion is below the glider's last target (`lastMotionY`, starts at 0). Only then does the flight act. Rising or slower falls are left alone.

### flight
- Vertical target = max(base + noise * coef, -0.32), in blocks a tick:
  - base -0.052 normal, -0.176 sneaking (the owner's sneak state, `func_70093_af`);
  - coef 0.4 when noise >= 0, 0.32 when noise < 0;
  - floor -0.32 in both cases. No ceiling in the Java.
- With thermal off, or noise 0: normal fall -0.052 a tick (-1.04 blocks a second), sneak -0.176 a tick, terminal -0.32.
- The target is written to the owner's vertical motion (`field_70181_x`, not in names.md) and to the glider's vertical motion, and kept as `lastMotionY`.
- Horizontal push added to the owner's horizontal motion (`field_70159_w`, `field_70179_y`, not in names.md), on top of what the game already does (vanilla air drag not checked here):
  - speed 0.03 blocks a tick normal, 0.1 sneaking;
  - x = cos(radians(head yaw + 90)) * speed, z = sin(radians(head yaw + 90)) * speed, where the head yaw is `field_70759_as` (not in names.md). The +90 makes it the facing direction.
- Fall distance (`field_70143_R`, not in names.md) set to 0 on each such tick, so the landing does not hurt after a glide. Not on a tick that does not pass the gate.
- Each such tick counts toward the variometer's five-tick window (`ticksSinceLastVarioUpdate`); the window's sum of the target values is kept (`verticalMotionSinceLastVarioUpdate`).
- Not deployed: the variometer's counters are cleared and its frequencies set to 0 and 0 (silent), when the controller is valid.
- Horizontal motion is not capped in the Java. Policy rule 2 (`planning/classic-bug-policy.md`) asks for a velocity guard: the port adds one (open question for its value).

### thermal lift
- Setting `Config.hanggliderEnableThermal` (category `hangglider`, key `enableThermal`, default `true`, on-line modifiable; `Config.java` 368-374). Off: noise 0 at every tick, so the flight is the no-lift one. It is read live each tick, while the variometer keys are registered only at client start (see variometer keys).
- Noise (`getNoise`, every tick, both sides):
  1. v = 2-octave perlin (`NoiseGeneratorPerlin`, built once per glider from `new Random(world seed element 6)`) at (posX/20, posZ/20) as floats, divided by 4. The perlin algorithm and the seed element (`func_83015_S().get(6)`) are not checked: vanilla 1.7.10 class, not in the decompiled jar, and `func_83015_S` is not in names.md. The port uses its own two-octave perlin on the world seed (`level_seed`) and says so.
  2. strong = v > 0.7 (checked before the envelopes; the perlin range is not checked, so strong may be rare or never).
  3. Height envelope: v *= min(max(y - 70, 0)/40, 1), then v *= min(max(136 + bonus - y, 0)/(26 + bonus/4), 1), bonus 100 when strong else 0. The constants `THERMAL_HEIGTH_MIN` 70, `_OPT` 110, `_MAX` 136, `_STRONG_BONUS_HEIGTH` 100 exist in the Java; the code uses the literals, so the numbers are the same.
  4. Day envelope on t = world time mod 24000 (`func_72820_D`, not in names.md): v *= min(t/1000, 1), then v *= min(max(12000 - t, 0)/1000, 1). Zero at t = 0, full from 1000 to 11000, zero from 12000 to 24000. Engine: `level_day_time` keeps counting past 24000; the port takes the modulus itself.
  5. Dimension: if the owner's dimension is not 0 (`field_71093_bK`), the noise is 0 (not checked beyond the overworld rule).
  6. Else, if it rains (`func_72896_J`, `level_is_raining`) and not strong: v = -0.5 where the biome at the owner's block column rains (`biomeRain > 0`, the biome's int rainfall, `func_76744_g`, not in names.md; snowy biomes have it too, so the port counts rain and snow of `level_precipitation_at`), else 0. This replaces the value, it is not multiplied.
- Clients and server both compute the noise from their own copy of the weather and the time; the Java has no sync for them (a desync risk, kept as the port's default: the port reads the server's weather value via the level hooks).
- Height numbers, worked: noise 0 below y 70; full at y 110; zero at 136 (not strong). Strong: full from 110 to 185, zero from 236.

### variometer
- Class `Vario` (singleton, client only), with `BeepGenerator` (the sound) and `IVarioController` (the glider's handle: setFrequencies, keepAlive, kill, isValid, release; a null controller `NULL` does nothing).
- State: enabled (default false), volume counter `varioVolume` (default 8, range 2 to 20 by 2), one controller per local glider; a new glider releases the old controller.
- Enabling: the switch key toggles it. Enabled and a controller: each flying tick calls `keepAlive` (the watchdog ping, `resetWatchdog` starts a watchdog thread when enabled and not running).
- Watchdog thread: wakes every 50 ms; each wake adds one to the missed count, and after 11 wakes with no ping (about 0.55 s) it stops and silences the beeper. It also ends when the variometer is disabled or the glider is killed.
- Update rule (`func_70071_h_`, flying tick, valid controller): the flying tick counter goes up and the target is summed; when the counter is above 4 (every fifth flying tick), the variometer receives the sum divided by 4.0 (the Java's `/ 4.0`, kept as is), then both counters reset.
- Frequencies (`updateVario`, v = that average):
  - v <= 0: v = max(v, -0.32); tone = (v + 0.32)/0.32 * 300 + 300 Hz (300 at -0.32, 600 at 0); beep rate 0.
  - v > 0: v = min(v, 0.4); tone = v/0.4 * 1400 + 600 Hz (600 at 0, 2000 at 0.4); beep rate = v/0.4 * 20 + 4 (4 at 0, 24 at 0.4).
  - The Java's `FREQ_MAX` 2000 and `BEEP_RATE_MAX` 24 are the upper ends of the same formulas.
- Beeper (`BeepGenerator`, a thread per start, the Java's audio line):
  - format 44100 Hz, 16-bit signed, mono, big-endian; one buffer is 5512 samples (0.12498866 s), written when the line has room (the Java's check compares the byte count `available()` with 5512, then writes 11024 bytes); the writer thread polls every 100 ms;
  - tone glide: the current tone moves toward the target by at most 50 Hz per buffer (`limit`), and within a buffer the frequency is linear from the buffer's start to its end (sweep rate k = (f1 - f0)/0.12498866). Phase is continued from buffer to buffer and kept modulo 2 pi;
  - sample = (short)(amplitude * sin(phase)), amplitude = max(volume * master sound, 2), where volume is the beeper's short (`varioVolume << 8`: 2048 at 8, the start, 512 at 2, 5120 at 20); master sound level 0 gives a zero buffer; both tones 0 give a zero buffer;
  - beep gate: samplesPerBeep N = (int)(44100 / beep rate), 0 when the rate is 0 (no gate, continuous tone). With N > 0: samples are on while the gate counter is below N, off after, and the counter resets after 2N (so the gate is on about N samples and off about N, a rate of about (beep rate)/2 gates a second);
  - start with no audio line available: a warning only; the variometer stays silent.
- Volume (keys): volume up adds 2 to `varioVolume` (max 20), volume down subtracts 2 (min 2); each sets the beeper volume (`varioVolume << 8`) at once. The starting volume is 2048 (8 << 8): the generator's field says 2560, but `Vario`'s constructor sets the volume at once.
- Nothing on the server. Nothing for other players: the controller is acquired only for the owner's own glider.

### variometer keys
- Registered at client setup (`KeyInputHandler.setup`), each only when `Config.hanggliderEnableThermal` is true at that time, in the category `openblocks.keybind.category`:
  - `openblocks.keybind.vario_switch`, code 47 (LWJGL key code; the letter it maps to is not checked against the engine's key names);
  - `openblocks.keybind.vario_vol_up`, code 0 (no key by default);
  - `openblocks.keybind.vario_vol_down`, code 0 (no key by default).
- Handled on `KeyInputEvent` (the Java's event bus) with an edge flag per key: a press (held state changes from up to down) fires once; holding does not repeat.
  - switch: toggles the variometer enabled flag;
  - volume up: `incVolume`; volume down: `decVolume` (the numbers above).
- The keys are not in the brick group: the brick key (`drop_brick`, code 48) is gadgets.
- Re-enabling the setting while running does not register the keys (setup runs once); turning the setting off does not unregister them (the noise is read live). The port matches this: keys at start, noise live.

### glider pose
- `GliderPlayerRenderHandler.onPlayerBodyRender` (`PlayerBodyRenderEvent`, the body draw of each player): if the player's glider is deployed (`EntityHangGlider.isGliderDeployed`, any player in the client's glider map), then:
  - three player fields are zeroed (`field_70754_ba`, `field_70722_aY`, `field_70721_aZ`; names not in names.md: not checked, and the port must find their meaning before it writes them);
  - the body is turned by glRotatef 75 with the axis (-1, 0, 0), that is a 75 degree lean about the x axis, forward for the player.
- Client only. Not drawn in plain first person (the 1.7.10 first-person view has no body model; in 26.x the `render_first_person_body` hook decides, not checked for this case).
- Engine: `set_player_pose` (client, listen: pose a player's body each frame) is the place for the lean; `set_local_body_yaw` and `set_local_body_yaw_previous` exist for the body yaw. Not decided here: see the hooks in the features file.

### hang glider render
- Renderer `EntityHangGliderRenderer` (per entity draw, client). Owner: `glider.getPlayer()`; skipped when the owner is null.
- Owner local flag: owner is the local player. First person: `gameSettings.thirdPersonView == 0`. Deployed: the glider's flag.
- Drawn when `!isLocalPlayer || !isFpp || isDeployed`: so the owner in first person sees it only while deployed.
- Transform: translate (x, y, z) of the entity; rotate 180 - yaw about y, where yaw = prev yaw to yaw interpolated by the partial tick, wrapped to [-180, 180).
- Offsets (after the yaw rotation):
  - owner, not deployed: (0, -0.2, 0.3); owner, first person, deployed: (0, 0.2, 0); owner, third person, deployed: (0, -0.8, -1.0);
  - other player, not deployed: (0, 0.2, 0.3); other player, deployed: (0, -0.5, -1.0).
- Not deployed: rotate 90 about x, scale x and z by 0.4 (y by 1). Deployed: no change.
- Geometry: one quad in the y = 0 plane, vertices (2.4, 0, 2.4), (-2.4, 0, 2.4), (-2.4, 0, -2.4), (2.4, 0, -2.4), UVs (1,1), (0,1), (0,0), (1,0); culling off while it is compiled (`glDisable 2884`, restored after); white colour. Compiled once into a display list (the port draws it as a mesh).
- Texture `openblocks:textures/models/hangglider.png` (path from the Java; the file is in the jar, the asset map is base's).

### hand item (the hang glider in the hand)
- `ItemRendererHangGlider.renderItem` (equipped and equipped first person only; `shouldUseRenderHelper` true): when no glider of the holder is out (`isEntityHoldingGlider` is false), the item's icon is drawn: translate (0, -0.3, 0), scale 1.5, rotate 50 about y, rotate 335 about z, translate (-0.9375, -0.0625, 0), then one 3D icon quad of thickness 0.0625. Terrain sheet when the stack's sprite number is 0, else the item sheet.
- While the glider is out, nothing of the item is drawn in the hand (the arm is not part of this renderer).

## For base
- Display names (`assets/openblocks/lang/en_US.lang` in the jar, not checked here): item `item.openblocks:hangglider` and the entity's name `Hang Glider` (EntityRegistry name, the Java's own). The keys `openblocks.keybind.vario_switch`, `openblocks.keybind.vario_vol_up`, `openblocks.keybind.vario_vol_down`, and the category `openblocks.keybind.category` (names not checked).
- Creative tab: `tabOpenBlocks`, the item's tab place.
- Textures: `openblocks:textures/models/hangglider.png` (the entity quad) and the item icon sprite `hangglider` (name of the jar's item texture not checked: base-textures reads the jar).
- Setting `hanggliderEnableThermal` (category `hangglider`, default true, on-line modifiable): a row of the base settings table (`base-config`).
- Material: `openblocks:gliderwing` (base's `base-materials-content-1`).
- No sounds in the jar for the variometer: it is synthesised (`open_audio_stream`).

## Engine features already found (do not report these as gaps)
`make hook-find TEXT="<name>"` prints each one's text.
- Right click with the item, no target: `use_without_item`. Spawn an entity: `level_spawn_entity` for a declared general entity (`declare_general_entity`, collidable off by default: `set_general_entity_collidable` is opt-in).
- Position each tick and read it: `entity_teleport_to` (the follow), `entity_position`, `entity_eye_position`, `entity_previous_position`; the entity's own tick: `general_entity_tick` (server).
- The owner's motion: on the owner's client `set_local_player_velocity` (predicted, no packet: the flight); on the server `player_set_velocity` (sends the change to the owner) and `entity_set_velocity` (the glider's own velocity).
- Fall distance: `entity_reset_fall_distance` and `entity_set_fall_distance` (server); `reset_local_fall_distance` (client).
- Body lean and body yaw: `set_player_pose` (client, listen), `set_local_body_yaw` and `set_local_body_yaw_previous`, `local_body_yaw`, `entity_set_rotation_for` (one viewer).
- Drawing: `register_entity_renderers`, `render_player_pre` and `render_player_post`, `render_hand` (client cancel, the held item), `render_first_person_body`, `camera_pose`, `render_needs`.
- Flags: `entity_is_shift_key_down` (sneaking, the client's live state), `level_day_time` (time of day past 24000), `level_is_raining`, `level_is_raining_at`, `level_precipitation_at` (the biome's rain, for the thermal's rain rule), `dimension` (for the overworld check).
- Keys: `register_key_mapping` (client, the three mappings), `set_keybind` (rebinding).
- Sound: `open_audio_stream` (continuous PCM, 16-bit, up to 32 streams): the beeper's output; `play_local_pcm` is a short-sample alternative.
- Passengers: `entity_passengers` and `entity_is_passenger` exist; the Java does not ride the glider (no `startRiding`): it copies the position, so the port does the same and does not mount.
- Seed for the perlin: `level_seed` (the world's seed; the Java's element `get(6)` is not checked).

## Gaps (filed as follow-ups in the report)
- `horizon: a mod entity's own synced value` (server writes it; every client reads it on that entity): the glider's deployed flag is one. Three wordings searched: "synced field", "sync", "entity data", "entity_state": only block entities, menus, mobs' flags and `player_send_entity_data` (one viewer) came up. Until the engine has one, the port sends the deployed state in a mod packet or derives it from the owner's ground, water and sleeping state, which every client gets from the engine.

## Numbers not checked (never guessed)
- The 1.7.10 `NoiseGeneratorPerlin` algorithm and its range (vanilla class, not in the jar); the world-seed element `func_83015_S().get(6)`.
- The biome's int rainfall (`func_76744_g`) and its threshold (`> 0`).
- Names not in names.md: `field_70181_x`, `field_70179_y`, `field_70159_w`, `field_70143_R`, `field_70122_E`, `field_70090_H`, `func_70608_bn`, `field_70759_as`, `field_70761_aq`, `field_70125_A`, `field_70163_u`, `field_70167_r`, `field_70137_T`, `field_70126_B`, `field_70177_z`, `field_70754_ba`, `field_70722_aY`, `field_70721_aZ`, `field_71093_bK`, `field_73011_w.field_76574_g`, `func_70039_c`, `func_72820_D`, `func_72896_J`, `field_70180_af` (the synced data).
- The perlin's real output range, so whether `strong` ever happens.
- The entity's default hitbox (no `setSize` in the Java).
- The item's max stack size (class default, not set here).
- The lang names of the item, the entity and the keys (in the jar, not read).
- Key code 47's letter in the engine's key names.

## Decisions and port notes
1. Flight on both sides: the owner's client moves the owner in predicted movement (`set_local_player_velocity`); the server mirrors with `player_set_velocity`. Same numbers.
2. Glider record: an explicit per-player record, removed when the glider is removed (item toggle, invalid, dead, logout). The Java's weak maps (`gliderMap`, `spawnedGlidersMap`) hold the glider until the garbage collector runs, so a right click after a glider ended can do nothing once (the item's stale entry). The port clears the record at once: the toggle then spawns on the next click. This is a fix (classic-bug policy: leaks and stale state are fixed), not a preserved quirk.
3. Velocity guard: the Java has no ceiling on the horizontal push and no ceiling above on the vertical target. The port caps both at a guard value (open question 2).
4. Keep the Java's variometer quirks: the five-tick window divided by 4.0, the watchdog's 11 missed wakes (about 0.55 s) before silence, the buffer check in bytes.
5. Thermal weather: the port takes rain from the engine's level state (`level_is_raining`, `level_precipitation_at`), so both sides agree; the Java lets each side read its own.
6. The lean and the three body fields are in the pose hook, client only.
7. The glider is not saved: nothing is persisted (kept from the Java).
8. The variometer is client only and the keys exist only if the setting is on at start.

## Open questions
1. The perlin: port the vanilla 1.7.10 algorithm (needs its source, not in the jar), or use the port's own two-octave noise on the world seed and report the difference? Default: own noise, reported.
2. The velocity guard value for the horizontal push and the upward target (policy rule 2). Default: none chosen; the ticket must pick one from the base's guard and report it.
3. The deployed flag's sync (see gaps): a mod packet, or the owner's engine state? Default: derive from the owner's ground, water and sleeping state, which every client has.
4. The three body fields (`field_70754_ba`, `field_70722_aY`, `field_70721_aZ`): their meaning must be found before the pose ticket writes them.

## Conductor's answers (they win over "not checked" above)

- `world.func_83015_S()` is `World.getCurrentDate()`, a `Calendar`; `get(6)` is `DAY_OF_YEAR`. The thermals' noise is seeded with the real day of the year (1 to 366), so the lift lies elsewhere every real day, the same in every world. Server and clients each take their own date in the Java; the port's server sends its day with the glider, so both sides agree.
- `NoiseGeneratorPerlin(random, 2)` is two layers of 2D simplex noise (Gustavson's, factor 70, a permutation table shuffled by `java.util.Random`, no offsets in the 2D sum): `noise(x, z) = s0(x, z) + s1(x / 2, z / 2) * 2`. Each layer is within -1..1, so the sum is within -3..3 and after the division by 4 within -0.75..0.75: the strong case (above 0.7) is rare. The generator makes three doubles before each permutation table (the unused offsets): they are drawn from the random too.
- No velocity guard: the push is at most 0.1 a tick against the game's own air drag (0.91), so the speed stays near 1.1 blocks a tick.
- `field_70754_ba` limb swing, `field_70721_aZ` limb swing amount, `field_70722_aY` its previous value: the legs hang still while gliding.
- `field_70122_E` on ground, `func_70090_H` in water, `func_70608_bn` sleeping, `field_70181_x` / `field_70159_w` / `field_70179_y` motion y / x / z, `field_70143_R` fall distance, `field_70759_as` head yaw, `field_70761_aq` body yaw, `field_71093_bK` dimension (0 the Overworld).
- The deployed flag: the server sends it to the trackers when it changes (`add_payload`), with the owner's id at the start.
- Two-layer noise, Java's random and the flight are pure Rust with unit tests.
