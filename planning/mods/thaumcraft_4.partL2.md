# Thaumcraft 4.2.3.5 outline, part L2 (effects, sounds, sky, screen)

Clean-room behaviour notes. Numbers are from the decompiled Java; where a trigger was not traced, it is marked unverified.

## 1. Particles

Particle classes live in `client/fx/particles`, all extend the base particle class, and are spawned through the client helper `UtilsFX` (spawn methods) or direct `new` calls in the tile and entity renderers. Texture: the particle sheet (`particles` texture) unless noted; the node sheet is used by `FXBurst`.

| Class | Trigger (spawner) | Count | Colour | Size | Life (ticks) | Motion | Gravity | Blend | Texture cell |
|---|---|---|---|---|---|---|---|---|---|
| FXGeneric | generic multi-frame sprite; spawned with a start sprite index, frame count and step; loop flag | 1 by default | none (white, tinted by caller) | scale set by caller, base box 0.1 | max age plus delay set by caller | the given velocity, not changed | none | standard alpha | runs `numParticles` cells from `startParticle`; looping cycles them, non-loop plays once across the life. Fades in/out over the first and last tick (alpha halved) |
| FXBurst | node or rune burst at a point (spawned by the node renderer) | 1 | white full, alpha 0.75 | scale = caller factor | 31 fixed | zero | zero (gravity 0) | additive (src 770, dst 1) with depth mask off | node sheet, 32-frame strip; frame = age mod 32, each cell 1/32 wide |
| FXSpark | short electric spark (caller sets scale) | 1 | white, alpha from caller | scale = caller value | 5 + random 0..4 | zero | zero | standard | 8x8 cell grid: random start column group (0, 8, 16) plus age stepping 0..7 across life; random horizontal flip |
| FXVent | steam or fume vent from a machine, visible only within 50 blocks (25 if fancy graphics off) | 1 | caller RGB from an int colour | 0.05 to 0.15 random, grows by 1.15x per tick until it reaches the set max | ends when size exceeds the max (set by `setScale`), or immediately if out of view range | initial heading from caller, jittered by gaussian with factor 0.0075 per axis, then speed scaled 0.125 per axis; per tick y gets +0.0025 gravity-like lift, drag 0.85 per tick, extra 0.7 horizontal drag on ground | lift +0.0025 per tick upward | standard alpha, alpha falls linearly as size grows to max | 16x16 sheet, part index = 1 + size/max*4 |

| FXSparkle | sparkle from a caller (ley line, rune and magic effects); `multiplier` sets age step per frame | 1 per call; a ley-line flag spawns one child every tick | 8 colour types: 0 magenta-pink, 1 yellow, 2 blue, 3 green, 4 red, 5 near-black (blend 771), 6 white, 7 teal; each channel random within a band | scale 0.1 x caller factor, shrinks linearly to 0 over life when `shrink` | 3 x multiplier | caller velocity to a target (dx/life); else zero; drag 0.908 per tick, extra 0.7 on ground horizontal | gravity 0.04 x factor per tick (factor 0 by default) | additive (blend 1) for types 0-4, 6-7; 771 for type 5 | 4-cell row at row 0.25 of the particle sheet, cell = 16 + age/multiplier; full bright (light 240); optional "random.orb" tinkle at birth, 1-in-10, volume 0.02 |
| FXWisp | mote/wisp (aura, node glow, golem and wisp mobs) | 1 per call | same 8 types; type 7 is orange; type 5 near-black (771) | scale = caller factor; half-life stored for fade | 36 / (0.7..1.0 random), about 36-51 ticks | caller velocity to target, else zero | zero | additive; 771 for type 5 | particle sheet; despawns beyond 50 blocks (25 if fancy off) |
| FXBeamWand | wand beam, drawn from the caster hand to the target (see section 2) | 1 beam | caller RGB | see section 2 | caller `age`, extended to at least 4 ticks by `updateBeam` | none | none | additive | beam texture file (section 2) |
| FXArc | single-tick arc (see section 2) | n/a | caller RGB | n/a | 1 tick | ballistic path | 0.115 | additive | none |

Sound from these effects: FXSparkle plays `random.orb` at volume 0.02 and pitch about 1.4 on birth (1 in 10 when tinkle is set).

## 2. Beams and bolts

- **FXBeamWand** (wand draw, and the wand-based beams): three flat quads crossed at 60 degree steps around the beam axis, so the beam reads as a 3-blade ribbon. Half-width 0.15 per blade at full size, each side scaled by `endMod` at the far end. Pulse: size ramps from 0 to 1 over the first 4 ticks. Alpha 0.4; in the last 4 ticks alpha drops by 0.1 per tick. Texture: `textures/misc/beam.png` for type 0, `beam1`/`beam2`/`beam3` for types 1-3; wrap repeat; additive blend; back-face culling off; depth writes off; lighting 200. Scroll: texture slides with the world slide value, reversed when `reverse` is set; rotation about the axis at `rotationspeed` degrees per tick (default 5). Origin: the caster's hand, 0.3 blocks forward, 0.06 down, 0.04 sideways (first person gets this offset; third person uses the eye height). Life = the caller's age; `updateBeam` keeps it at least 4 ticks ahead, so a held beam follows the target without gaps. Impact sprite drawn when `impact` is above zero (counts down 1 per tick). Visible within 50 blocks (25 if fancy off).
- **FXArc**: one tick entity. Builds a ballistic chain from start to end with gravity 0.115 per tick (the vertical velocity loses gravity/1.9 each step), and jitters every point by up to 0.25 per axis for a crackle look. Max 50 points. Parameter `hg` sets the arc height. Colour from the caller, additive blend 1.
- **FXLightningBolt**: a wrapper around the common bolt generator (`FXLightningBoltCommon`). Width default 0.03 (set by `setWidth`); lifetime = the common bolt's max age; type and multiplier passed to the generator (`setType`, `setMultiplier`). Constructors take two points or two entities or a tile plus a point, with optional duration, a multiplier (default 1.0) and an optional speed. The bolt is finished once (`finalizeBolt`) and then added to the particle engine; it is removed when its age reaches max age.
- **FXBeamPower** (power conduit and relay beam between two points): base colour set to mid grey (0.5) until `setPulse`, which sets the caller colour and jumps opacity to 0.8 on a pulse. Otherwise opacity sits at 0.3 and decays 0.025 per tick down to 0.3. Position: endpoints are the two blocks; `updateBeam` keeps life at least 4 ticks. Same beam-quad rendering as the wand beam, additive, with the same texture family.
- **FXBeamBore, FXBeamGolemBoss**: classes exist; render methods not read (unverified in this pass). Bore uses the bore-particle path below.
- **Beam texture/colour summary**: all beam classes draw additive quads; colour from the caller; the wand beam uses the `beam*.png` set.

## 3. Sounds

`sounds.json` has 66 events; 28 of them pick randomly from 2 to 4 variants, the rest play one file (`stream: false`). All categories are `master`.

Multi-variant events (variant count): bubble 4, creak 2, squeek 2, jar 4, swarm 3, fly 2, cameraclack 3, pump 3, page 2, write 2, brain 4, wisplive 3, wand 3, ice 3, pech_idle 3, pech_hit 2, pech_charge 2, shock 2, zap 2, swing 2, wind 2, tool 2, gore 2, roots 3, tentacle 3, egidle 2, crabtalk 3, chant 3.

Single-file events: heartbeat, spill, alembicknock, golemironshoot, swarmattack, key, doorfail, cameraticks, learn, erase, crystal, wispdead, wandfail, rumble, jacobs, hhoff, hhon, pech_trade, pech_dice, pech_death, fireloop, craftfail, craftstart, runicShieldEffect, runicShieldCharge, upgrade, whispers, monolith, infuser, infuserstart, egattack, egdeath, egscreech, crabclaw, crabdeath, coins, urnbreak, evilportal.

Where played (volume, pitch) from call sites read with `find`:
- `thaumcraft:wand` (wand use on a block, elemental hoe): 0.75, pitch 0.9 to 1.1 random.
- `thaumcraft:wandfail` (wand failed use, elemental pickaxe): 0.2, pitch 0.2 to 0.4; hellbat focus fail: 0.1, pitch 0.8 to 0.9; cultist portal: 1.0, pitch 1.0.
- `thaumcraft:zap` (shock orb and golem orb flight, wisp attack, hand mirror): 1.0, pitch about 1.0 with a random +/-0.2 or fixed 0.8 or 1.1 depending on the source.
- `thaumcraft:shock` (shock focus discharge): 0.25, pitch 1.0 fixed; the orb entities also play it on impact.
- `thaumcraft:infuser` (infusion matrix while running, looped by the tile): 0.5, pitch 1.0; `infuserstart` on start: 0.5, pitch 1.0.
- `thaumcraft:heartbeat` (warp vignette event, type 0): 1.0, pitch 1.0.
- `thaumcraft:bubble` (alchemy furnace bubbling): 0.2, pitch 1.0 to 1.4 random.
- `thaumcraft:gore` (flux goo slime hits, falling taint): 1.0 and 0.5; falling taint pitch 0.8 to 1.0 random.
- `thaumcraft:roots` (taint spore): 0.1, pitch 0.9 to 1.1.
- `thaumcraft:upgrade` (golem upgrades): 0.5, pitch 1.0.
- `thaumcraft:cameraclack` (golem bell or camera): 1.0, pitch 1.0.
- Vanilla sounds reused: `random.orb` (sparkle tinkle, 0.02, pitch about 1.4), `random.chestopen`/`random.chestclosed` (trunk, 0.5 / 0.1), `random.eat`, `random.burp`, `mob.blaze.hit`, `random.bow` (fish AI 0.5).
- Not traced: 66-event list beyond these call sites (unverified for the rest: pech_*, crab*, eg*, tentacle, roots variants, chant, page, write).

## 4. Sky, fog, light, screen effects

- **Fog**: a fog-density override that is on only while `fogFiddled` is set. Set by server packet type 1 (duration 2400 ticks) and type 2 (at least 200 ticks). While on, the fog target ramps up: for the first 100 ticks it is 0.1 times (remaining/100), after that it creeps up 0.001 per tick to 0.1 at most. Applied in the fog-density event as exponential fog (mode 2048) with the target as density. Duration counts down each client tick; off at zero. Trigger: the server sends the packet for the cultist/eldritch event; exact trigger source unverified.
- **Warp vignette**: packet type 0 sets a 100-tick vignette timer and plays `heartbeat`. While the timer runs, the target brightness is 0 (the vignette is drawn over the portal overlay with the `vignette.png` texture) and it fades back over frames. Trigger for the packet: warp event on the server (unverified which event).
- **Post shaders tied to potions** (checked every client player tick, only for the local player):
  - death gaze potion: sets the warp vignette to 10 ticks each tick and applies `shaders/post/desaturatetc.json` (desaturate).
  - blur potion: `shaders/post/blurtc.json` (blur) while active.
  - unhunger potion: `shaders/post/hunger.json` while active.
  - sun-scorned potion: `shaders/post/sunscorned.json` while active.
  All four files are in `assets/minecraft/shaders/post/` in the jar. The jar's `assets/minecraft/shaders/program/` has only three files: `bloom2`, `bloomColor` and `color_convolve2` (JSON plus shader source), which are the stock-style post-processing programs; their use was not traced (unverified).
- **Shader pass**: shader groups run each frame in the overlay pre-event when `Config.shaders` is on and the GL version supports FBOs; frame buffers rebuild on window resize.
- **Biome sky, Outer Lands sky and biome light**: not traced in this pass (unverified). The outline search found no biome or sky class in the client code path; the Outer Lands dimension and its sky are not confirmed here.

## 5. Ranking (how much a player would miss it)

Must (a player would notice in the first session):
1. Wand beam (FXBeamWand) with `wand` and `wandfail` sounds: the core use of the wand.
2. Sparkle and wisp motes (FXSparkle, FXWisp) for node, aura and ley-line glow.
3. Infuser sounds (`infuser`, `infuserstart`) and the infusion matrix's looping sound.
4. Lightning bolt (FXLightningBolt) for shock focus and storms.
5. Warp vignette and heartbeat at 100 ticks, and the death gaze post shader.

Should (noticed by a regular player):
1. Vent steam (FXVent), burst node glow (FXBurst), spark (FXSpark).
2. Power beam (FXBeamPower) between relays.
3. Arc (FXArc) for shock and arc effects.
4. Fog ramp (fogFiddled, 2400-tick version).
5. Blur, hunger and sun-scorned post shaders.
6. Bubble and roots sounds (alchemy furnace, taint).

Could (rarely missed):
1. Tinkle orb sound on sparkles (0.02 volume).
2. Fibres, runes and block runes (FXBlockRunes), spiral smoke (FXSmokeSpiral), scorch, slimy bubble.
3. Golem sounds (creak, squeek, pump, cameraclack variants, chant).
4. Multi-variant sound picks beyond 2 variants.

## Unclear, unverified in this pass

- FXSwarm, FXDrop, FXBoreParticles, FXBoreSparkle, FXEssentiaTrail, FXSmokeTrail, FXSmokeSpiral, FXScorch, FXBubble, FXBubbleAlt, FXSlimyBubble, FXVisSparkle, FXSparkleTrail, FXWispArcing, FXWispEG, FXBreaking, FXBlockRunes: class names only, not read.
- FXBeamBore and FXBeamGolemBoss render methods: not read.
- FXLightningBoltCommon: constants (segment count, jitter) not read.
- Outer Lands sky and biome fog or light: not traced.
- Triggers for the fog packet and warp packet: source event not traced.
