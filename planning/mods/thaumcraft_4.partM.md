# Thaumcraft 4 (4.2.3.5) behaviour spec, part M: creature models, golem AI gaps, Outer Lands rooms

Source: `assets/decompiled/Thaumcraft-1.7.10-4.2.3.5`. Written in our own words. Box units are model pixels (1/16 block) as "from x,y,z size w,h,d"; texture offset is the (u,v) origin of the box's unwrapped faces. Pivot is the joint point (rotation point) relative to the model origin, in pixels. Angles are radians unless said otherwise.

## 1. Creature models

### 1a. Golem (ModelGolem, base body for all golem cores)
- Texture: the core's golem skin, texture size 128 x 128 (texture width and height passed to every part).
- Two variants from one constructor flag: "inactive" (flag true) puts the whole body at y offset -5 px; default puts it at +30 px. The render scales the whole model by 0.4 (glScaled 0.4 on all axes) before drawing.
- Parts (box from, size, texture offset, pivot):
  - Head: box (-4, -11, -5.5) size 8 x 9 x 8, offset (0,0), pivot (0, y0, -2).
  - Body: box (-8, -2, -6) size 16 x 12 x 11, offset (0,40), pivot (0, y0, 0). Belt/skirt: box (-4.5, 10, -3) size 9 x 5 x 6, offset (0,70), inflated by 0.5.
  - Right arm: box (-12, -2.5, -3) size 4 x 25 x 6, offset (60,21), pivot (0, y0, 0).
  - Left arm: same box mirrored to x = +8 (box (8, -2.5, -3)), offset (60,21), mirrored flag on.
  - Right leg: box (-3.5, -3, -3) size 6 x 16 x 5, offset (37,0), pivot (-4, 18+y0, 0), leg uses the (0,22) base offset.
  - Left leg: same box, pivot (5, 18+y0, 0), mirrored.
- Animation (angles):
  - Head: when inactive, fixed pitch 0.576 rad, yaw 0. When booting (bootup > 0), pitch = bootup/(180/pi). Otherwise head follows the entity's look yaw and pitch.
  - Legs: walk swing, right = -1.5 x wave x limb speed, left = +1.5 x the same wave. The wave is a triangle-like function of the walk phase with period 13.
  - Arms: while an action timer runs, both arms swing to about -2 rad plus 1.5 x a short wave over 5 ticks. Otherwise, with nothing carried and no bucket: arms swing in opposite phase (right -0.2 + 1.5 x wave, left -0.2 - 1.5 x wave). Carrying anything or a bucket: both arms held at -1.0 rad.
  - Core 6 (the carrier core) splays the arms outward by an angle that shrinks as carry limit grows (up to 25 degrees).
  - Healing: while healing > 0 in the base pass, the colour is tinted (0.5 + h/10, 0.9 + h/5, 0.5 + h/10) with h = healing ticks.
  - Second pass (pass 2) draws with blending on and alpha threshold 0.0039, used for the overlay.

### 1c. Travelling trunk (ModelTrunk, 64 x 64 texture)
- Chest-shaped model: a lid, a body, and a knob. Units in pixels.
- Lid: box (0,-5,-14) size 14 x 5 x 14, texture offset (0,0), pivot (1, 7, 15).
- Body: box (0,0,0) size 14 x 10 x 14, texture offset (0,19), pivot (1, 6, 1).
- Knob: box (-1,-2,-15) size 2 x 4 x 1, texture offset (0,0), pivot (8, 7, 15). The knob follows the lid's pitch.
- On the knob front, a small quad (scaled 0.15) shows the golem upgrade item icon that the trunk holds (its upgrade). It is drawn with additive blend and the item sprite sheet, not a model texture.
- Animation: the lid pitch is driven by the trunk's open/close state (see the entity part). No other moving parts.

### 1d. Taint spore (ModelTaintSpore, 64 x 64 texture)
- One cube group drawn at origin y = 24 px, texture offset (0,0) for both boxes.
- Inner core: box (-6,2,-6) size 12 x 12 x 12.
- Outer shell: box (-8,0,-8) size 16 x 16 x 16, drawn with alpha blend.
- Wobble: pitch = intensity x sin(age x 0.05), roll = intensity x sin(age x 0.1), intensity 0.02, raised to 0.04 while the hurt timer is above 0.

### 1e. Taint spore swarmer (ModelTaintSporeSwarmer, 64 x 64 texture)
- Two cubes, both 16 x 16 x 16.
- Outer cube: box (-8,0,-8), texture offset (0,0), pivot (0,0,0). Rendered on a rescaled matrix: a pulsing scale from displaySize x -0.07 with a sine pulse of amplitude 0.025 over age x 0.075, lifted 1.6 px up.
- Inner cube: box (-8,-8,-8), texture offset (0,32), pivot (0, 16, 0). Drawn at full light (the entity's own brightness).
- Wobble on the outer cube: same formula as the spore (pitch and roll, intensity 0.02 or 0.04 when hurt).

### 1f. Fire bat (ModelFireBat, 64 x 64 texture)
- Head: box (-3,-3,-3) size 6 x 6 x 6, texture offset (0,0). Two ears on it: boxes (-4,-6,-2) and (1,-6,-2), size 3 x 4 x 1, offset (24,0), the right one mirrored.
- Body: box (-3,4,-3) size 6 x 12 x 6, offset (0,16). A belly strap box (-5,16,0) size 10 x 6 x 1, offset (0,34).
- Right wing: box (-12,1,1.5) size 10 x 16 x 1, offset (42,0), child of the body. Left wing: box (2,1,1.5) size 10 x 16 x 1, same offset, mirrored.
- Outer wings: a 8 x 12 x 1 box on each wing tip, offset (24,16), placed at (-12,1,1.5) and (12,1,1.5) (mirrored).
- Hanging pose (bat is resting): head pitched 180 deg (flipped, pitch = head-look pitch, roll pi), body pitch pi, wings folded: right wing pitch -pi/20 and yaw -2pi/5, outer wings yaw -1.728, left wing copies the right with signs flipped.
- Flying pose: head follows the look yaw/pitch; body pitch pi/4 + 0.15 x cos(age x 0.1); wings flap with yaw = cos(age x 1.3) x pi/4 (left opposite); outer wings at half that yaw.
- Size constant reported by the model: 36 (used by the spawn box logic, not the model).

### 1g. Pech (ModelPech, texture size 128 x 64)
- Body: box (-3,0,0) size 6 x 10 x 6, offset (34,12), pivot (0,9,-3), pitched 0.313 rad.
- Right leg: box (-2.9,0,0) size 3 x 6 x 3, offset (35,1), pivot (0,18,0). Left leg: box (-0.1,0,0) size 3 x 6 x 3, same offset, pivot (0,18,0).
- Head: box (-3.5,-5,-5) size 7 x 5 x 5, offset (2,11), pivot (0,8,0).
- Jowls: box (-4,-1,-6) size 8 x 3 x 5, offset (1,21), pivot (0,8,0). Follows the head yaw and pitch plus a walk and mumble term.
- Lower pack: box (-5,0,0) size 10 x 5 x 5, offset (0,0), pivot (0,10,3.5), pitched 0.301 rad.
- Upper pack: box (-7.5,-14,0) size 15 x 14 x 11, offset (64,1), pivot (0,10,3), pitched 0.454 rad. This is the large back sack.
- Arms: box (-2,0,-1) size 2 x 6 x 2, offset (52,2), pivots (-3,10,-1) right and (3,10,-1) left.
- Animation: head yaw and pitch follow the look angles. Legs swing with cos(walk x 0.6662) x 1.4 x speed, out of phase. Arms swing with cos x 2 x speed x 0.5, out of phase. Lower pack wobbles yaw and roll by cos x 2 x speed x 0.125. Mumble term opens the jowls up to 20 deg. Sneak: arms raised 0.4 rad, legs spread to 72 deg pitch with yaw plus or minus 18 deg. Idle: arms rock on sin/cos of age (0.05 rad) and bob slightly.
- Attack swing (hand swing progress) lifts the right arm by a sine arc and sways the right arm roll by -0.4 x sin.

### 1h. Watcher (ModelWatcher, 64 x 64 texture, same layout as the vanilla guardian)
- Body: box (-6,10,-8) size 12 x 12 x 16, offset (0,0), root pivot. Side fins: boxes (-8,10,-6) and (6,10,-6) size 2 x 12 x 12, offset (0,28), the left one mirrored. Top and bottom plates: boxes (-6,8,-6) and (-6,22,-6) size 12 x 2 x 12, offset (16,40).
- Spines: 12 cubes of size 2 x 9 x 2 at offset (0,0), each a child of the body. Their pitch, yaw and roll come from fixed angle tables (multiples of pi). They shift outward with a breathing term (cos of age x 1.5 plus index, amplitude 0.01) and a retraction term that grows when the watcher is charging its gaze.
- Eye: box (-1,15,0) size 2 x 2 x 1, offset (8,0), pivot at z -8.25. It drops to y 0 when the target is above and rises to y 1 when it is below. Its x offset follows the target's side angle, scaled by 2.
- Tail: three joints. Tail 0: box (-2,14,7) size 4 x 4 x 8, offset (40,0). Tail 1: box (0,14,0) size 3 x 3 x 7, offset (0,54), pivot (-1.5, 0.5, 14). Tail 2: box (0,14,0) size 2 x 2 x 6 at offset (41,32) plus a fin box (1,10.5,3) size 1 x 9 x 9 at offset (25,19), pivot (0.5, 0.5, 6). Tail yaw sways with sin(phase) x pi x 0.05, 0.1 and 0.15 per joint.
- Whole body follows the entity's yaw and pitch. Model render distance constant: 54.

### 1i. Taint tentacle (ModelTaintacle, 64 x 64 texture, built with a length parameter)
- Root segment: cube (-4,-4,-4) size 8 x 8 x 8, offset (0,0), pivot (0,12,0).
- Chain of length-1 segments: cube (-4,-4,-4) size 8 x 8 x 8, offset (0,16), each child of the previous, pivot 8 px above it (y = -8).
- Orb: cube (-2,-2,-2) size 4 x 4 x 4, offset (0,56), child of the second-last segment.
- Tip: cube (-6,-6,-6) size 12 x 12 x 12, offset (0,32), child of the second-last segment.
- Animation: each segment pitch = 0.15 x flail x sin(age x 0.1 x speed - k/2), roll = 0.1 / flail x sin(age x 0.15 - k/2). Speed is 3 when agitated, otherwise 1 plus or minus the hurt-scaled mod. Flail goes negative when no hurt and no attack timer.
- Scale: the model is scaled by entity height / 3. Lift: 0.6 px for height 3, 1.2 px otherwise, plus a rising term during the first height x 10 ticks after spawn.
- Render uses a 0.88 alpha blended pass.

### 1j. Eldritch crab (ModelEldritchCrab, texture size 128 x 64)
- Torso: box (-3.5,-3.5,-6.07) size 7 x 7 x 6, offset (0,18), pivot (0,18,0), pitched 0.052 rad.
- Head: two boxes. Head0 (-2.5,-2,-8.07) size 5 x 5 x 2, offset (0,31). Head1 (-2,-1.5,-9.07) size 4 x 4 x 1, offset (0,38). Both pivot (0,18,0).
- Tail, two variants: TailHelm box (-4.5,-4.5,-0.4) size 9 x 9 x 9 at offset (0,0), used when the crab wears a helm; TailBare box (-4,-4,-0.4) size 8 x 8 x 8 at offset (64,0). Both pivot (0,18,0), pitched 0.105 rad.
- Arms: RArm and LArm box size 2 x 2 x 6, offset (44,4), pivots (-3,17,-4) and (4,17,-5), yawed plus or minus 0.75 rad.
- Claws, each side: claw0 box size 4 x 5 x 3 at offset (0,55); claw1 box size 4 x 3 x 5 at offset (0,47); claw2 box size 3 x 2 x 5 at offset (14,54), pitched 0.314 rad. Pivots at x = plus or minus 6 px, y 15.5 to 18.5, z -7 to -10. Left side is mirrored.
- Legs: eight legs, four per side. Each leg is two boxes: leg0 size 6 x 2 x 2 at offset (36,0) and leg1 size 2 x 5 x 2 at offset (36,4). Pivots at (-4 or 4, 20, -1.5 or -3.5). Leg roll is plus or minus 0.436 rad, yaw plus or minus 0.209 rad, with a walk term of 0.4 x cos(walk x 1.33) added to yaw and roll (opposite sides opposite).
- Animation: tail sways with cos(walk x 0.666) x 0.25 x speed on yaw, and a smaller term on roll. Claws open and close: claw2 pitch = 0.314 minus 0.25 x sin(age / 4), claw1 roll = 0.125 x sin(age / 4); the left side uses age / 4.1 so the two claws do not sync.

### 1b. Golem accessories (ModelGolemAccessories, texture size 128 x 128)
- Every accessory is an optional part, drawn only when the golem's decoration string contains its letter. The model is scaled 0.4 like the body. Each part's pivot is the head pivot (0, -7, -2) for head pieces and (0, -7, 0) for body pieces. The base inflate is 0 (the inflate argument is the render pass value).
- Head pieces (pivot follows the head pitch and yaw):
  - Fez, letter F: box (-4.5,-15,-6) size 9 x 7 x 9, offset (0,94).
  - Hat, letter H: box (-4.5,-17,-6) size 9 x 9 x 9, offset (0,110). Rim box (-6.5,-9,-8) size 13 x 1 x 13, offset (36,114), no inflate.
  - Glasses, letter G: box (-4.5,-8,-6) size 9 x 4 x 9, offset (0,80).
  - Visor, letter V: box (-5,-8,-6) size 10 x 5 x 5, offset (0,70).
  - Advanced golems only: brain box (-3.5,-14,-5) size 7 x 3 x 7, offset (96,70); jar box (-4,-15,-5.5) size 8 x 4 x 8, offset (96,56), drawn additive; evil-head box (-4,-9,-5.5) size 8 x 7 x 8, offset (64,65), shown only when the core is 0 or higher, scaled 1.01 in x and z.
- Body pieces (pivot at the body):
  - Plate, letter P: box (-6.5,-1,-7) size 13 x 12 x 13, offset (32,40). Side plates: left box (-8.5,-4,-6.5) size 3 x 6 x 12 and right box (5.5,-4,-6.5) same size, offset (0,44), mirrored.
  - Bowtie, letter B: box (-8.5,-2,-6.5) size 17 x 4 x 12, offset (0,0), drawn additive.
  - Dart gun, letter R: box (7.9,7.5,-3.5) size 6 x 16 x 7, offset (80,80), on the right arm.
  - Mace, letter M: box (-13,15,-5) size 6 x 8 x 10, offset (80,26), on the left arm.
- Arm animation: with an action timer running, the gun and mace both swing to -2 rad plus 1.5 x a 10-tick wave. Otherwise, carrying something: both at -1.0. Otherwise idle walk: gun pitch (-0.2 - 1.5 wave) x speed, mace (-0.2 + 1.5 wave) x speed. Head parts (fez, glasses, visor, hat, brain, jar, evil head) copy the fez's yaw and pitch.
- Head pitch rules are the same as the golem body: fixed 0.576 rad when inactive or no core, bootup angle when booting, else the look angles.

### 1k. Eldritch guardian and eldritch warden (ModelEldritchGuardian, texture size 128 x 64)
- Shared model for the guardian and the warden (the warden adds a glowing hood eye).
- Body group pivot (0,-6,0) for the belt, chest, hood, back and cloak root. Hood: box (-4,-8,-4) size 8 x 8 x 8, offset (40,12). Hood eye (warden only, additive, light 195 + 15 sin(age/3) + 15): box (-4,-8,-4) size 8 x 8 x 8, offset (0,0), inflated 1.01 scale.
- Hood flaps: three boxes on the hood, each pitched forward (-0.227, -0.349, -0.576 rad): box (-3.5,-8.7,2) size 7 x 7 x 3 at offset (36,28); box (-3,-9,2.5) size 6 x 6 x 3 at offset (22,19); box (-2.5,-9.7,3.5) size 5 x 5 x 3 at offset (40,4).
- Chest: plate box (-4,1,-4) size 8 x 7 x 2 at offset (56,45). Back plate box (-4,1,2) size 8 x 11 x 2 at offset (36,45). Belt pieces: four 1 x 3 x 6 side belts at offset (76,44), and a middle belt box (-4,8,-3) size 8 x 4 x 1 at offset (56,55).
- Arms: shoulder boxes size 5 x 5 x 5 at offset (56,35), pivots (-5,-4,0) and (5,-4,0). Upper arm boxes size 4 x 10 x 5 at offset (72,8), forearm boxes size 4 x 3 x 3 at offset (76,28) and wrist boxes size 4 x 3 x 2 at offset (76,23), children of the upper arm.
- Shoulder plates: top plates size 2 x 1 x 7 at offset (110,37), side plates 1 x 4 x 7 at offset (110,45) and 1 x 3 x 7 at offset (94,45), all pitched and yawed outward (about 0.37 rad pitch, 0.31 yaw, 0.44 roll).
- Leg and side panels: small panels (1 to 5 px wide, 1 to 5 px tall) at offsets (0,18), (0,22), (0,35), (0,43), (0,47), (0,54), (6,43), (16,45), (16,54), (32,59). Side panels form two chains (roll only, 0.12 to 0.30 rad at each joint).
- Cloak: root box (0,0,-0.5) size 10 x 18 x 1 at offset (106,0), pivot (-5,-6,4). Two child strips size 10 x 4 x 1 at offsets (106,19) and (106,24), chained.
- Animation (age plus partial ticks):
  - Hood yaw and pitch follow the look angles.
  - Left arm pitch = -1 - armLift_L + 0.08 sin((age + 20) / 10). Right arm pitch = -1 - armLift_R + 0.08 sin(age / 10). Arm lift values come from the entity.
  - Leg panels: centre panel pitch -0.15 + 0.12 sin(age / 8), next two chained with 5 and 10 tick phase delays and amplitudes 0.13 and 0.14.
  - Cloak: root pitch 0.2 + 0.08 sin(age / 7); strips 0.1 and 0.12 with 5 and 10 tick phase delays.
  - Side panels: roll chains with the same 8-tick pattern, left side offset by +10 ticks, right side by -5 ticks; amplitudes 0.12, 0.13, 0.14.

### 3a. Default passage room (GenPassage.generateDefaultPassage, one 16 x 16 cell, base y = y)
- Only one passage variant exists, so every passage cell uses this builder.
- First, the connection pass (generateConnections, the shared helper from the room base) runs with a weight of 4 on the cell's open sides.
- Mod flag: if all four sides are open, a 50 percent roll sets mod = 1. mod = 1 is a "pillared" centre: a block-role 7 trim is placed in the middle of the floor and ceiling at (x+8, y+2 / y+8, z+8), the sides are shortened by one cell each (connections use a 1-cell inset), and the eight corner pillars (see below) are placed.
- Shell (interior 7 x 7 at x+5..x+11, z+5..z+11, height y+1..y+9):
  - Floor at y and ceiling at y+10: stone (block role 1), whole 8 x 8 footprint from x+5 to x+12.
  - Walls at y+1 and y+9 of the interior are block role 8 (inner trim), and the row at y+2 and y+8 is role 2 (wall brick). In feature 11 each of these cells becomes role 20 with a 1-in-3 roll.
- Sides: each side is walled. If a side is open, the wall cells there get the connection pattern (PAT_CONNECT, a lookup table not read; unverified) in a 7 x 7 window (2 + mod to 8 - mod on both axes). If a side is closed, a solid wall (role 2, role 8 trim, role 1 for floor/ceiling strips) is built and two torch-like lamps are set at y+3 and y+7 on the wall (role 3 facing the interior, and role 5), only for the middle three cells.
- Corner details: when a side is open and mod is 0, two extra lamps are set on the adjacent side walls (role 3/5 at y+3 and y+7, at z+6 or z+10 offsets, facing into the room).
- Pillars when mod is 1: 16 small lamps and trim blocks (roles 3, 4, 5, 6) at the eight corner cells (x+5/x+6/x+10/x+11 by z+5/z+6/z+10/z+11), at heights y+3 and y+7, each facing the nearest wall.
- Feature 12 (a centre sphere): inside the 9 x 9 x 9 box centred at (x+8, y+4, z+8), each air cell or matching solid has a 50 percent roll to be replaced with role 21 (a deco block).
- Feature 13 (taint growth): in the same box with a 7 x 7 x 9 extent, each air cell next to a solid has a 2 in 3 roll to become taint fibre (meta 1 with a 1 in 4 roll, else meta 0). The biome of the whole column is set to the taint biome.
- Feature 14 (spider nest): in the 7 x 7 x 7 box around the centre, each air cell has a 35 percent roll to become vanilla cobweb. The centre (x+8, y+4, z+8) becomes a mob spawner set to the Mind Spider entity.
- Unverified: exact content of PAT_CONNECT, the connection helper, and the placeBlock meta rules (in GenCommon). Those are in another file and were not read.

## 2. Golem AI still missing (from partG2 section 1)
- Pending: home place, harvest, lumber, fish, butcher, essentia gather. Not yet read (turn cap reached in this slice).

## 3. Outer Lands rooms (from partH2 section 3d)
- GenPassage: done, see 3a. Pending: Gen2x2 (239 lines), landing spot in TeleporterThaumcraft. Not yet read (turn cap reached in this slice).

## 4. Still missing from section 1
- Eldritch golem (ModelEldritchGolem, 328 lines), cultist (RenderCultist, biped based: say so once read), orbs, wisp, and the renderer texture files and sizes for every creature in this part. Renderer texture paths were not read.

## 5. Status
- Written so far: section 1 (all creatures except eldritch golem, orbs, wisp, cultist), section 3a. Everything else in this part is unverified until appended.
