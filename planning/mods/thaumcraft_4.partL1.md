# Thaumcraft 4 (1.7.10 4.2.3.5) part L1: procedurally drawn block looks

Scope: the look of blocks drawn by code: tile renderers (client/renderers/tile), block renderers (client/renderers/block), and the non-entity models (client/renderers/models). Entity models are not covered.

Units: boxes are in model pixels (1 block = 16). Each box is given as origin (x,y,z) and size (w,h,d) relative to its pivot. Pivot is the ModelRenderer rotation point. "mirror" means the mirror flag is set on that part (no effect on look in a symmetric box). Texture offset is the (u,v) of the box's top-left in the sheet. Angles are radians unless marked degrees.

## 1. Arcane workbench, deconstruction table, focal manipulator, table

### ModelArcaneWorkbench (texture sheet 128 x 64)
| part | texture offset (u,v) | pivot (x,y,z) | box origin | box size | notes |
|---|---|---|---|---|---|
| Top | 0,0 | -8,0,-8 | 0,0,0 | 16,8,16 | table top, mirror |
| Base | 0,32 | -8,12,-8 | 0,0,0 | 16,4,16 | lower plate, mirror |
| Leg1 | 72,0 | 3,8,-7 | 0,0,0 | 4,4,4 | corner leg, mirror |
| Leg2 | 72,0 | -7,8,3 | 0,0,0 | 4,4,4 | corner leg, mirror |
| Leg3 | 72,0 | 3,8,3 | 0,0,0 | 4,4,4 | corner leg, mirror |
| Leg4 | 72,0 | -7,8,-7 | 0,0,0 | 4,4,4 | corner leg, mirror |

No moving parts. All rotations are zero. Drawn with the block's facing turn. Item form: none drawn by code (uses the standard block icon).

### ModelTable (texture sheet 64 x 32)
| part | texture offset | pivot | box size | notes |
|---|---|---|---|---|
| Top | 0,0 | -8,0,-8 | 16,4,16 | flat top |
| Leg1 | 0,20 | 2,4,-2 | 4,8,4 | |
| Leg2 | 0,20 | -6,4,-2 | 4,8,4 | |
| Crossbar | 16,20 | -8,12,-4 | 16,4,8 | low brace between legs |

No moving parts. Mirror flag set on all parts.

### ModelResearchTable (texture sheet 128 x 64)
| part | texture offset | pivot | box origin | box size | notes |
|---|---|---|---|---|---|
| Top | 0,0 | -8,0,-8 | 0,0,0 | 32,4,16 | wide top |
| Leg1 | 0,24 | -6,4,-6 | 0,0,0 | 4,12,4 | |
| Leg2 | 0,24 | -6,4,2 | 0,0,0 | 4,12,4 | |
| Leg3 | 0,24 | 18,4,-6 | 0,0,0 | 4,12,4 | |
| Leg4 | 0,24 | 18,4,2 | 0,0,0 | 4,12,4 | |
| Crossbar | 24,24 | -4,10,-2 | 0,0,0 | 24,4,4 | |
| Inkwell | 0,44 | -6,-2,3 | 0,0,0 | 3,2,3 | drawn with blending on |
| ScrollTube | 0,0 | -2,-2,2 | -21,-0.5,-8 | 8,2,2 | yaw 10 degrees (fixed) |
| ScrollRibbon | 0,4 | -2,-2,2 | -15.1,-0.275,-6.75 | 1,2,2 | yaw 10 degrees; tinted by scroll colour; scaled 1.2 when drawn |

Inkwell: drawn in its own pass with alpha blending on (src alpha, one minus src alpha), then blending off. Ink colour is the texture colour, not tinted.
Scroll: the tube is drawn in the base colour, then the ribbon is drawn tinted by an RGB colour (alpha 1) and scaled 1.2 about its origin. The colour comes from the tile's tint value. Tube and ribbon are fixed (no animation).

## 2. Crucible

- Fluid: drawn only when the tank holds more than 0 units. The quad is drawn at (x, y + fluid height, z + 1) rotated 90 degrees about X, so it lies flat on the fluid surface. Fluid height comes from the tile (getFluidHeight). Icon is the vanilla still-water icon.
- Colour: the quad colour comes from the metal device block colour function, with the tint reduced by an amount from the tag total (tagAmount / 100, clamped above 0, then 0.5 + x/2 when positive). Red stays 1.0, green is 1 - t/3, blue is 1 - t, alpha is 1 - t/2, where t is that value. Blend mode 771 (one minus src alpha) with alpha 1.0.
- Crucible has no moving parts and no model of its own in this renderer. The base body is drawn by the block renderer.

### Texture bindings and draw order (section 1)

| renderer | texture file (under textures/) | draw order and transforms |
|---|---|---|
| TileArcaneWorkbenchRenderer | models/worktable.png | translate to block centre +0.5 x, +1.0 y, +0.5 z; roll 180 about X (model is upside down in world space); draws ModelArcaneWorkbench.renderAll. If slot 10 holds a casting wand, draws that item as an entity icon at (0.65, 1.0625, 0.25) rotated 90 about X and 20 about Z, scale 1, no bob. |
| TileTableRenderer | models/table.png | only when metadata < 6; translate and roll as above; metadata 1 adds a 90 degree yaw. Draws ModelTable. |
| TileResearchTableRenderer | models/restable.png, then models/restable2.png for the scroll | metadata 2 yaw 270, 3 yaw 90, 4 yaw 180. Draws ModelResearchTable.renderAll. If slot 0 holds a scribe tool: renderInkwell, then a quill item quad (quill icon from the table block, scaled 0.5, offset -0.17, 0.1, -0.15, yaw 15). Then six parchment quads (textures/misc/parchment.png, blend 771) stacked at 0.1 x, -0.01 - 0.015*i y, 0.35 z, each rotated 90 about -X and 15 + (i%3)*2 about Z, scaled 0.5, 0.6, 0.6. If slot 1 holds research notes: bind restable2.png, colour from the note's colour (default 10066329 = grey), then renderScroll. |
| TileDeconstructionTableRenderer | (uses ModelArcaneWorkbench) | draws a thaumometer item on the table; texture not set here (inherits from the bound model, unverified) |
| TileFocalManipulatorRenderer | (uses ModelArcaneWorkbench) | draws an item on top; texture not set here (unverified) |

### Crucible: corrected notes
- The fluid quad (above) is the only thing this renderer draws. The crucible body comes from the block renderer, not this file (see section 6 when it is written).
- The colour value passed for the fluid quad is the metal device block's colour function, not water's. The tint values are derived from the tile's tag amount (see the formula above). Red 1.0, green 1 - t/3, blue 1 - t, alpha 1 - t/2 where t = recolor (0 when empty, else 0.5 + amount/200 for amount > 0).

## 3. Pedestal (item float) and pillar

### TilePedestalRenderer
- Draws only when slot 0 holds an item.
- Bob: h = sin(ticks / 16) * 0.05, where ticks = world time (ticks mod 32767) + partial tick. Item rests at y = block + 1.15 + h.
- Spin: yaw = ticks mod 360 degrees per frame (one degree per tick).
- Scale 2.0 for block items, 1.0 for everything else.
- Item drawn as an entity with bob (field 70290 d = 0, so no entity bounce). Drawn twice (front and back) unless the game is in fancy mode (Minecraft.isFancyGraphics false => second pass rotated 180 about Y).

### TileInfusionPillarRenderer (pillar)
- Model: textures/models/pillar.obj, loaded once in the constructor with the obj loader. Texture: textures/models/pillar.png.
- Transform: translate to block centre x +0.5, y +0, z +0.5; roll 90 about -X (model stands up).
- Orientation: 3 turns 90 about Z, 4 turns 270 about Z, 5 turns 180 about Z, others no turn. Orientation is the tile field "orientation".
- Draws the whole obj (renderAll).

## 4. Infusion matrix (cubes, idle and active motion)

Files: models/infuser.png (64 x 64 sheet, 3757 bytes). Model = ModelCube(0), a 16 px cube (box -8..8 on each axis, texture origin 0,0) and an overlay ModelCube(32) with texture origin v = 32. Both drawn at pixel scale 1/16 then scaled 0.45 each.

Transform: translate to block centre (+0.5, +0.5, +0.5). When the matrix is in a world (not an item), it spins and tilts with start-up progress s (is.startUp, 0 to 1):
- yaw = (ticks mod 360) * s degrees about Y (one degree per tick at full start-up)
- pitch = 35 * s degrees about X
- roll = 45 * s degrees about Z

Eight cubes sit at the corners of a 2x2x2 arrangement, each at offset (+/-0.25 on X, Y, Z). For each of the 8 corners (a, b, c in 0..1), the cube is translated by its corner offset and rotated 90 degrees about each axis whose index is 1 (a, b, c), then scaled 0.45 and drawn. So the 8 cubes are the same cube at 8 orientations.

Idle (not active): no motion, cubes rest at their corner offsets.
Active: each cube gets a sine offset on each axis:
- X: sin((ticks + 10*a) / (15 - k/2)) * 0.01 * s * k
- Y: sin((ticks + 10*b) / (14 - k/2)) * 0.01 * s * k
- Z: sin((ticks + 10*c) / (13 - k/2)) * 0.01 * s * k
where k = instability: min(6, 1 + instability * 0.66 * min(craftCount, 50)/50). So the wobble grows with instability and craft count, capped at k = 6.

Glow overlay (active only): same 8 transforms and offsets drawn again with model_over, after: alpha test 516 at 0.0039, blending on with func src alpha (770), dst one (1), full brightness light 15728880 (240 sky and block light), then blend off and alpha test back to 0.1. This is the additive glow that makes the cubes shine.

Halo (crafting only): drawHalo at the matrix centre, after the cubes.
- Spokes: q = 10 spokes, or 20 when fancy graphics is on.
- Seeded random (seed 245) so the layout is fixed; each spoke is a random orientation, plus a spin of (craftCount/500) * 360 about Z.
- Each spoke is a triangle fan: a centre at the origin (white, alpha 255 * (1 - f2) with f2 = 0) and three outer points (cyan-white colour 13369599, alpha 0) at (-0.866 f4, fa, -0.5 f4), (0.866 f4, fa, -0.5 f4), (0, fa, f4). fa and f4 are random in the ranges 5..25 and 1..3, shortened when craftCount is small (divided by 20 / (min(count,50)/50)).
- Smooth shading on for the halo, off after.

Model is item-less; no item form.

## 5. Jars (liquid, label, brace)

### ModelJar (texture sheet 64 x 32; file models/jar.png, 1148 bytes)
| part | texture origin | pivot | box origin | box size | notes |
|---|---|---|---|---|---|
| Core | 0,0 | 0,0,0 | -5,-12,-5 | 10,12,10 | glass shell, blended |
| Brine | 0,0 | 0,0,0 | -4,-11,-4 | 8,10,8 | liquid column, inset 1 px; drawn with normal alpha blend in renderBrine |
| Lid | 0,24 | 0,-14,0 | -3,0,-3 | 6,2,6 | cork lid on top, drawn first in renderAll |

No moving parts. Blending on (src alpha, one minus src alpha) for shell and liquid. Lid is opaque.

### TileJarRenderer (common)
- Node jars: first draw the node item (tile renderer) lowered 0.1 blocks, then the jar.
- Main pass: pivot at block centre (+0.5, +0.01, +0.5), roll 180 about X (model upright), culling off during the draw, then re-enabled.
- Texture: tile.getTexture() (jar.png, jar_void.png or jarbrine.png depending on type).
- Liquid: if amount > 0, renderLiquid (see below).
- Label: if an aspect filter is set, rotate by facing (3: 180, 4: 270, 5: 90 about Y), then:
  - label quad at (0, -0.4, 0.315) drawn from models/label.png, 0.5 x 1.0, additive blend 771. Optional roll by a hash of the aspect tag and block position (only when the "crooked" config is on).
  - aspect tag icon drawn at (0, -0.4, 0.316), scaled 0.021, yaw 180, by the tag drawer at (-8, -8).
- Node jars animate: when animate > now, the whole jar scales by 1 + 2 * (remaining seconds). Animate is a timestamp set by the tile.

### Pillar model facts (replaces the pillar notes above where they differ)
- models/pillar.obj is 3508 bytes, one group ("Box001"), 24 vertices: a single cuboid (six quads, four vertices each).
- Vertex extents in the file's own units: X -0.5 to 0.583, Y -0.583 to 0.5, Z 0 to 2.038. Read as blocks after the 1/16-free obj scale, the pillar is about 1.08 x 1.08 wide and about 2 blocks tall, standing on the block floor.

## 6. Alembic and alchemical furnace (advanced)

### TileAlembicRenderer (model: models/alembic.obj, 11544 bytes; texture models/alembic.png; nozzle texture models/Bore.png)
- Named obj parts: TubeMain, Legs, TubeSmall, Pot, Panel. Nozzle: ModelBoreBase renderNozzle.
- Transform: translate (+0.5, 0, +0.5), roll 90 about -X.
- Facing turn about Z: 2 -> 270, 3 -> 90, 4 or other -> none, 5 -> 180.
- Parts in world: if above a furnace: TubeMain + Legs; if above another alembic: TubeMain + TubeSmall; else Legs. Pot and Panel always.
- Item (no world): translate z -0.4 and draw Legs, Pot, Panel only.
- Label: after yaw 90 and a facing yaw (2: 270, 3: 90, 5: 180 about Y), a label quad (models/label.png, 0.27 wide, centred at (0, 0.468, -0.409)), then the aspect tag at (0, 0.468, -0.41), scaled 0.013, rolled 180 about Z. Drawn only when a filter aspect is set.
- Nozzles: for each side the alembic outputs to (not a tube), draws a nozzle at block centre with side transforms: down (-0.5, +0.5 offset, roll -90 about Z), up (+0.5, +0.5, roll 90 about Z), north yaw 90, south yaw 270, west yaw 180, east yaw 0.

### TileAlchemyFurnaceAdvancedRenderer (model: models/adv_alch_furnace.obj, 11339 bytes)
- Named parts: Base (drawn once) and Tank (drawn four times, turned 0, 90, 180, 270 about Z).
- Transform: translate (+0.5, 0, +0.5), roll 90 about -X.
- Base texture: alch_furnace.png when heat <= 100; alch_furnace_on.png when heat > 100 (lit state).
- Tank texture: alch_furnace_tank.png when vis = 0; alch_furnace_tank_on.png when vis > 0.
- Vis fluid (vis > 0): a Flux Goo quad at (0.5, -0.5, 1.1) yaw 180, lightmap 190. Then four pairs of quads per tank side: block icon (scale 0.3 x 0.6, lightmap 150) and a Flux Goo overlay (lightmap 190) with alpha 1 - vis/maxVis; the second of each pair is mirrored (scale -0.3, -0.6, -1). Z offsets -0.01 and +0.01 separate them.
- Heat > 100: after translate z +1, four flame quads (vanilla fire icon, lightmap 220, alpha 1 - min(1, heat/maxPower)) each followed by a block-icon quad (lightmap 150) 0.05 in front. Quads are full-bright, unlit, flat, no spin.
- No moving parts. Item form: none drawn by code.

## 7. Node (layers, size, colours, spin)

### TileNodeRenderer (static renderNode, used by the node tile and the jar node item)
- Texture: misc/nodes.png, a 32-frame animated strip sheet. Frame i = (time/40 ms + x) mod 32.
- Visible only when the node has aspects and the render condition holds. Base condition: none. Shown when viewer holds a revealer item in slot 3 (depth ignored), or a thaumometer in hand (depth ignored, view distance 48 instead of 64), or the node is a jar node (size 0.7). Default view distance 64 blocks; beyond it nothing draws.
- Fade: alpha = (viewDistance - distance) / viewDistance. Node modifier: BRIGHT x1.5, PALE x0.66, FADING x (0.25 * sin(age/3) + 0.33).
- Aspect layers: one facing strip per aspect, in aspect order. For layer n (count = n):
  - scale = (0.25 + 2 * 0.25 + 0.25 * sin(age / (14 - n))) pulsed, then 0.2 + that * (amount/50), times node size.
  - spin angle = (time mod (5000 + 500 n)) / (5000 + 500 n) * 2 pi (one turn every 5 s + 0.5 s per layer).
  - colour: aspect colour, alpha = fade / max(1, aspectCount / 2).
  - aspects whose blend mode is 771 get alpha x1.5 for that layer.
- Core: one more facing strip at the node centre, white, scale 0.1 + average amount / 150 (times size), strip index by node type: NORMAL 1, UNSTABLE 6 (angle fixed at 0), DARK 2, TAINTED 5, PURE 4, HUNGRY 3 (scale x0.75).
- Empty node (no aspects): a single small grey strip (strip 1, scale 0.5, alpha 0.1), so the node stays visible.
- Drain: when a player is being drained by a node, a beam is drawn from the node to the player (see code past line 215; not covered here).
- Spin: nodes do not rotate by themselves; the spin is per aspect layer as above. Size comes from the tile (1.0 default).


## 8. Bellows, wand pedestal, vis relay

### TileBellowsRenderer (models/ModelBellows: parts Bag, TopPlank, BottomPlank; texture models/bellows.png)
- Orientation: translate block centre (+0.5, -0.5, +0.5), then orientation 0: (0, 1, -1) and roll 90 about X; 1: (0, 1, 1) and roll 270 about X; 2: yaw 180; 4: yaw 270; 5: yaw 90; 3 and others: no turn.
- Inflation s = tile.inflation (0 to 1). In an item (no world): s = 0.7 + 0.3 * sin(age / 8) and orientation forced to 2.
- tscale = 0.125 + 0.875 * s. Plank travel: the top plank moves by -tscale/2 + 0.5 and the bottom by +tscale/2 - 0.5 in y.
- Bag: y offset 0.5, scale x 0.5, y (s + 0.1)/2, z 0.5.
- Pump motion is all in the planks; no rotation. Bellows is a pump with a visible bag that squeezes as the planks move.

### TileWandPedestalRenderer
- Same bob and spin as the pedestal: y = block + 1.15 + 0.05 * sin(ticks / 16), yaw = ticks mod 360 per tick, item with no entity bounce, drawn once (no back pass).
- While draining (ped.draining): a floaty line goes from the pedestal top (y + 1.65 - 2h) to the drain target (block centre of drainX/Y/Z), tinted by drainColor, texture misc/wispy.png, offset -0.02, fade-in over the first 10 ticks.

### TileVisRelayRenderer (model: models/vis_relay.obj, 8277 bytes; texture models/vis_relay.png)
- Named parts: RingBase, RingFloat, Crystal.
- Transform: centre (+0.5, +0.5, +0.5); orientation 0: roll -90 about X; 1: roll 90 about X; 2: none; 3: yaw 180; 4: yaw 90; 5: yaw -90. Then roll 180 about X and 45 about Z, scaled 0.75, moved z -0.16.
- RingBase and RingFloat drawn plain. The RingFloat ring is the floating part (the ring is a separate part drawn without spin here, so the float is a static offset; animation unverified).
- Crystal glows: lightmap value = (50 if the node is valid, else 0) + 150 * (0.95 + 0.05 * sin((ticks + partial) / 2)). So a connected relay's crystal pulses between about 0.90 and 1.0 of full brightness; an unconnected one pulses dimmer.
- Crystal colour: tile colour index into the list of 16 colours (tile.color), drawn only when color >= 0.
- Facing is the tile orientation (1 when in item form).

## 9. Node stabilizer, node converter, centrifuge

### TileNodeStabilizerRenderer (model: models/node_stabilizer.obj, 3195 bytes; texture models/node_stabilizer.png, overlay node_stabilizer_over.png)
- Named parts: lock (once), piston (drawn four times).
- Transform: translate (+0.5, 0, +0.5), roll 90 about -X.
- Lock state: 1 (default, no lock) or 2 when the block metadata is 10 (set from the world; item form uses the tile's stored lock).
- Lock part: drawn once at the base.
- Pistons: four arms, each turned 90 * a about Z, then yaw 45 about Y, then slid along local Z by count / 100 (count = stored node energy, 0 to 37). So pistons extend with the stored count; at count 37 they are at full extension.
- Glow overlay: the over texture is drawn on each piston with a lightmap of 50 + 170 * (count/37 * pulse), pulse = 0.9 + 0.1 sin((ticks + 5a) / 3).
- Bubble: when count > 0, a facing quad (misc/node_bubble.png) at (x + 0.5, y + 1.5, z + 0.5), size 0.9, alpha (count/37) * (0.5 + 0.1 sin(ticks / 8)). Colour white when lock 1, red-orange (16729156) when lock 2.
- No moving parts beyond the pistons' slide.

### TileNodeConverterRenderer (model: same models/node_stabilizer.obj file; textures models/node_converter.png and node_converter_over.png)
- Named parts: lock and piston, same layout as the stabilizer (four pistons at 90 degree steps, yaw 45 about Y).
- Transform: translate (+0.5, +1.0, +0.5), roll 90 about X. Note the one-block lift compared with the stabilizer.
- Slide: v = min(50, count) / 137 (count capped at 50). Each piston slides by v along local Z.
- Status: 2 and 1 select different draws (blank in source; the status tint is unverified); default otherwise.
- Overlay pass: over texture, lightmap 50 + 170 * (v * 2.5 * pulse), pulse 0.9 + 0.1 sin((ticks + 5a) / 3).
- No bubble.

### TileCentrifugeRenderer (model: ModelCentrifuge; texture models/centrifuge.png)
- Translate (+0.5, +0.5, +0.5) (block centre, no roll).
- Static boxes drawn first (renderBoxes), then the spinning part (renderSpinnyBit) rotated by the tile's rotation value about Y (degrees, stored on the tile and advanced each tick).
- Unverified: exact box sizes (ModelCentrifuge boxes not read in this slice) and the rotation rate.

## 10. Thaumatorium and arcane bore

### TileThaumatoriumRenderer (model: models/thaumatorium.obj, 13067 bytes; texture models/thaumatorium.png)
- Whole model drawn with renderAll.
- Transform: translate (+0.5, 0, +0.5), roll 90 about -X; facing turn about Z in world: facing 2 -> 270, 3 -> 90, 4 none, 5 -> 180.
- Recipe preview: cycles through the stored crucible recipe hashes, one every 40 ticks (index = (age / 40) mod count). The current recipe output is shown as an item floating above the vat at (+0.5, +1.325, +0.5) offset one-half block toward its facing, scaled 0.75, drawn as an entity (no bounce, not doubled). Yaw by facing (2: 180, 4: 270, 5: 90).
- Nothing else animates.

### TileArcaneBoreBaseRenderer (uses ModelBoreBase; texture models/Bore.png)
- Translate (+0.5, 0, +0.5). Base drawn with render(); then the nozzle (renderNozzle) turned by facing: 2 -> yaw 90, 3 -> yaw 270, 4 -> yaw 180, 5 -> none.

### TileArcaneBoreRenderer (ModelBoreEmit, ModelBore, ModelJar; textures models/Bore.png, models/jar.png, misc/vortex.png)
- Translate block centre (+0.5, +0.5, +0.5).
- Yaw: bore.rotX - bore.vRadX + partial * bore.speedX about Y (the bore swings on its base).
- If base orientation is 0: roll 180 about Z.
- Base at -0.5 Y: renderBase.
- Second arm: roll rotZ - vRadZ + partial * speedZ about Z, then roll 90 about Z, -0.5 Y, renderNozzle.
- Head: yaw topRotation about Y, +0.5 Y, ModelBoreEmit.render(hasFocus) (emitter lit when focused).
- Vortex: three additive quads (misc/vortex.png, blend 771, lightmap 200), 0.4, 0.3 and 0.2 wide, each lowered 0.17, 0.21 and 0.25 along Y, tilted -90 about X, spun at -8 deg/tick and then +8 and -8 deg/tick on alternate layers; the 45-tick cycle is age mod 45 + partial. Alpha 1.0, 0.8, 0.8.
- Jar: jar.png, roll 180 about Z, +0.3 Y, scale 0.6, draws the jar Core box only (ModelJar.Core, same 10 x 12 x 10 box as the jar block, scaled 0.6). Holds the essentia sample.
- Unverified: ModelBore/ModelBoreEmit box sizes (not read).


## 11. Crystals and arcane lamp

### TileCrystalRenderer (ModelCrystal, a cube-like shard; texture models/crystal.png)
- Seed: random from (metadata + x + y * z) so every crystal keeps its shape.
- Main shard: colour = crystal colour table entry (metadata + 1, or entry 5 for metadata 6), size 1.1, yaw and tilt randomised by ±5 degrees.
- Five side shards (a = 1 to 5): yaw = 72 * a + rand(36), tilt = 15 + rand(15), size 0.8. Colour = table entry a (entry 6 for a = 5 when metadata is 6).
- Each shard: scale x (0.15 + 0.075 rand) * size, y (0.5 + 0.1 rand) * size, z similar; colour divided by 220 per channel; lightmap 210 * shade with shade = 0.925 + 0.075 sin((age + rand10) / (5 + rand)). So each crystal flickers slightly.
- Orientation (tile field): 0 hangs from ceiling (+1.3 Y, roll 180 about X); 1 stands on floor (-0.3 Y); 2 on north face (+1.3 Z, roll -90 about X); 3 on south face (-0.3 Z, roll 90 about X); 4 on east face (+1.3 X, roll 90 about Z); 5 on west face (-0.3 X, roll -90 about Z).
- Item form: none drawn by code.

### TileArcaneLampRenderer (lamps: arcane lamp, growth lamp, fertility lamp; model: ModelBoreBase nozzles; texture models/Bore.png)
- Facing dir: the lamp's facing (default DOWN when none).
- Neighbour nozzle: when the block in the facing direction is also a lamp-class tile, a nozzle is drawn at that neighbour's offset, turned by the opposite of the facing (down: -0.5, 0.5, roll -90 about Z; up: +0.5, 0.5, roll 90 about Z; north yaw 90; south yaw 270; west yaw 180; east yaw 0).
- Own nozzle: same turn table, drawn at block centre for the lamp's own facing.
- Lamp body: the lamp itself has no separate box here; the lamp model is the nozzle (ModelBoreBase) only.
- No moving parts, no glow in this renderer.

## 12. Banner, hungry chest, essentia crystalizer

### TileBannerRenderer (ModelBanner: parts pole, beam, tabs, Banner; textures models/banner_cultist.png when no aspect and no colour, else models/banner_blank.png)
- Translate (+0.5, +1.5, +0.5), roll 180 about X.
- Standing banner (not on a wall): yaw 180, then facing yaw = facing * 360 / 16 degrees about Y, then the pole drawn. Wall banner: moved back 0.4125 on Z, no pole.
- Beam (renderBeam) always drawn; tabs (renderTabs) drawn; colour tint from the banner colour table when set.
- Cloth sway: x-tilt rx = (0.005 + 0.005 cos(phase * pi * 0.02)) * pi, phase = x*7 + y*9 + z*13 + world time + partial. Applied to the Banner part's pitch, then renderBanner. A slight, position-seeded flutter.
- Aspect tag on the cloth: scale 0.0375, yaw 180, pitch -rx*2 degrees, tag drawn at (-8, 4), blend 771, alpha 0.75.

### TileChestHungryRenderer (ModelChest; texture models/chesthungry.png)
- Same chest layout as the vanilla chest model (single chest body and lid). Translate (0, +1, +1), flip Y and Z (scale 1, -1, -1), centre pivot.
- Facing yaw: metadata 2 -> 180, 3 -> 0, 4 -> 90, 5 -> -90.
- Lid: angle = prev + (lid - prev) * partial; eased with 1 - (1 - a)^3 style curve (lid = 1 - (1 - a)^3 after reversing), pitch -(a * pi/2) on the lid part. So the lid opens to 90 degrees.
- No extra parts; the lid is the only moving part.

### TileEssentiaCrystalizerRenderer (models: models/crystalizer.obj main body, models/vis_relay.obj for the four crystals; textures models/crystalizer.png and models/vis_relay.png)
- Facing transform as the vis relay (orientation 0 roll -90 about X, 1 roll 90, 2 none, 3 yaw 180, 4 yaw 90, 5 yaw -90), then translate -0.5 on Z.
- Body: renderAll, crystalizer.png.
- Four crystals: for q = 0..3, scale 0.75, yaw 90*q about Z, offset (0.34, 0, 1.2125), then yaw by tile.spin + spinInc * partial about Z, then the vis_relay Crystal part.
- Crystal glow: per crystal, brightness pulse 0.95 + 0.05 sin((ticks + partial + 10q) / 2). Spin speed comes from the tile (spinInc per tick).
- No item form.

## Status
- Not covered by this slice: TileMirrorRenderer (668 lines), TileHoleRenderer, TileEldritch* renderers, magic box (BlockStoneDevice/BlockWoodenDevice renderers), TileJarRenderer renderBrain model details, golem fetter, block/ renderers (BlockTubeRenderer, BlockGasRenderer, BlockMetalDeviceRenderer, BlockStoneDeviceRenderer, BlockWoodenDeviceRenderer, BlockCandleRenderer, BlockCrystalRenderer, BlockCustomOreRenderer, BlockEssentiaReservoirRenderer, BlockLifterRenderer, BlockTableRenderer), tile tube renderers, deconstruction and focal manipulator item detail, and ModelBore/ModelBoreEmit/ModelCentrifuge box sizes.
- Unverified: the crucible body model, centrifuge box sizes, the bore model boxes, and the exact pulse pattern of the vis relay ring.
