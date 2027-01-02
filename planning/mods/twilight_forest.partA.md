# Twilight Forust (1.4.7) - part A: blocks and block tile entities

Scope: `twilightforest/block/*` and `twilightforest/tileentity/*` of `assets/decompiled/TwilightForest`. Clean-room prose; obfuscated identifiers are described, not copied.

Status: PARTIAL. Read in this pass: TFBlocks (registration), BlockTFPortal, BlockTFTowerDevice, BlockTFFireJet, BlockTFMagicLogSpecial, BlockTFPlant, BlockTFSapling, BlockTFLeaves, BlockTFCritter (base), TileEntityTFFlameJet, TileEntityTFSmoker, TileEntityTFPoppingJet, TileEntityTFTowerBuilder (first 90 lines; the rest of the builder's direction helper is unread).

NOT read yet (missing, next pass): BlockTFLog, BlockTFMagicLog (base), BlockTFMagicLeaves, BlockTFHedge, BlockTFRoots, BlockTFMazestone, BlockTFNagastone (506 lines), BlockTFTowerWood, BlockTFTowerTranslucent, BlockTFTrophy, BlockTFBossSpawner, BlockTFAntenna, BlockTFFireflyJar, BlockTFFirefly, BlockTFCicada, BlockTFMoonworm, BlockTFUncraftingTable (block only), StepSoundTFInsect, the TileEntity classes TFCicada, TFCritter, TFFirefly, TFMoonworm, TFHydraSpawner, TFLichSpawner, TFNagaSpawner, TFReverter, TFTrophy, and the rest of TileEntityTFTowerBuilder (direction choice, stop test). Hardness, resistance, sound and tool for every block not listed under "Read" below are missing.

## 1. Registration and shared facts

- Block registry keys (the `TFBlocks` constructor and `registerBlocks`): TFLog, TFLeaves, TFFirefly, TFCicada, TFPortal, TFMazestone, TFHedge, TFBossSpawner, TFFireflyJar, TFPlant, TFRoots, TFUncraftingTable, TFFireJet, TFNagastone, TFSapling, TFMagicLog, TFMagicLogSpecial, TFMagicLeaves, TFMoonworm, TFTowerStone (the tower wood block; its key is the name "TFTowerStone", not "TFTowerWood"), TFTowerDevice, TFTowerTranslucent, TFTrophy.
- Item classes: the default item class for most blocks is the meta-aware block item. Firefly, cicada, portal, firefly jar, moonworm and uncraft table use the plain block-item class. Plant uses its own block-item. Leaves and log use their own block-item classes (not read).
- Harvest tool: log, magic log, magic log special and roots are axe-harvestable at level 0 (`setBlockHarvestLevel(..., "axe", 0)`). Tool for everything else: unverified (not set in this file).
- Burn odds: log burns with encouragement 5, flammability 5. Leaves: encouragement 30, flammability 60.
- All blocks in this slice carry the Twilight creative tab (TFItems.creativeTab), except where noted otherwise.
- The tower block (TFTowerDevice) and fire jet share a sound "stone-like" (the step sound class used by the stone group) and a "stone" material group; exact material names are unverified.
- Texture file for all blocks here: `/twilightforest/terrain.png` (single sheet; the sprite index is the number below).

## 2. Blocks read in full

### 2.1 Portal (TFPortal, meta 0 only)

- Hardness -1 (unbreakable by hand), resistance 0 (explosion-proof: unverified; `c(-1)` sets hardness only, the resistance call sets 0.75 as the "light/tick" number, see below). Sound: the glass-like step sound. Light emitted: 0.75 (the float the class passes; engine maps it to a light level, expect ~11; unverified).
- Shape: 16 wide, 12 tall (box 0..1 x 0..0.75 x 0..1). Not opaque, not a cube, no collision shape (`null` collision box so you walk through the portal; it does not block vision of water beside it).
- Drops: none (drop count 0; the class returns 0 quantity).
- Texture: none listed in the class; the portal face art comes from the renderer (unverified).
- Making a portal: the click handler `tryToCreatePortal` checks a 3x3 set of positions around the clicked water cell. If any one of them passes the strict test, the 2x2 water pool is replaced by four portal blocks in the lower corner of the pool (the lower corner is shifted -x / -z when the neighbour is water). A visual effect entity is spawned at the pool (unverified: likely a lightning-like effect).
- Strict pool test (all must be true):
  - The 2x2 pool at ground level is water source blocks only (the four cells x 0..1, z 0..1).
  - A ring of 12 cells around the pool at the same level (the 4x4 minus the pool, corners included) is grass or dirt.
  - The four cells directly under the pool are solid (opaque for support; unverified exact test).
  - The 12 ring cells one level up are "nature" blocks: plant, leaf or vine-like material (material groups unverified; leaves and plants count).
- Stay test (neighbour change): each portal cell must have a portal neighbour on the x axis or the z axis, and grass or dirt on the far side of that axis. If the test fails the portal cell is removed (set to air) instantly, so breaking the frame or the ring removes the portal.
- Entering: only players (not mounted, not carrying a rider) trigger it. If the player's portal timer is running (above 0), it is reset to 10 and nothing else happens (anti-bounce). Otherwise:
  - If the player is outside the Twilight dimension: unlock the "Twilight portal" and "Twilight arrival" achievements, move them to the Twilight dimension with the Twilight teleporter (which builds the arrival spot), reset their portal timer, unlock the two achievements again.
  - If the player is already in the Twilight dimension: move them to the overworld (dimension 0) with the same teleporter, reset the portal timer.
- Random tick: no scheduled tick. Client only: a 1-in-100 chance per frame of the portal ambience sound; four "portal" particles per tick at random positions inside the cell, drifting along the open axis.

### 2.2 Tower device (TFTowerDevice, metas 0-13)

Hardness 10, resistance 35 (the "explosion" number is overridden per meta below), sound: stone-like. Tool: unverified. Light: meta 1, 3, 7 emit 4; meta 9 (antibuilder) emits 10; the rest emit 0. Creative tab: yes. Tile entities: meta 7 = builder, meta 9 = reverter (antibuilder). Every other meta has none. `r_` (tick delay for placement) is 15 for the normal ticks described below.

Meta table (sprite index = texture in terrain.png; the class returns these for each meta):

| meta | name | sprite | state and what it does |
|---|---|---|---|
| 0 | reappearing, idle | 144 | Right click: if no locked device is within 2 blocks (5x5x5 cube), it becomes meta 1 (active) and plays a click (volume 1, pitch 0.3). If a lock is near, only the click sound plays. Neighbour powered: becomes meta 1. |
| 1 | reappearing, active | 145 | Sparkles (client). On its scheduled tick (2 to 6 ticks, random): it turns into translucent tower wall (meta 0) and that wall is scheduled to change back after 80 ticks. Light 4. Mining hardness -1 (unbreakable by hand). |
| 2 | vanish, idle | 146 | Right click: same rule as meta 0 but goes to meta 3. Explosion resistance 6000. Neighbour powered: becomes meta 3 (if no lock nearby). |
| 3 | vanish, active | 147 | Scheduled tick (2 to 6 ticks, random): the block is removed (air). Adjacent idle vanish blocks (meta 2 or 5 unlocked) and idle translucent walls (meta 2) are activated (to meta 3); adjacent meta 0 becomes meta 1. Light 4. Sparkles (client). Hardness -1 by hand. |
| 4 | vanish, locked | 148 | Explosion resistance 6,000,000. Hardness -1 by hand. Its presence makes every vanish block within a 5x5x5 cube (radius 2) refuse to activate. |
| 5 | vanish, unlocked | 149 | Result of unlock: plays click (volume 0.3, pitch 0.6). Behaves like meta 2 when activated. Hardness -1 by hand. |
| 6 | builder, idle | 150 | Powered (indirect redstone): becomes meta 7 (click 0.3/0.6), and is scheduled for a 4-tick follow-up. Adjacent vanish blocks are checked each tick. |
| 7 | builder, active | 151 | Each scheduled tick while powered: starts the builder tile entity (if it is not already making blocks). Unpowered (on the neighbour check): back to meta 6 after 4 ticks. Light 4. Tile entity: builder. |
| 8 | builder, timed out | 153 | Set when the builder finishes or stops (4 ticks after). Unpowered: back to meta 6. Adjacent vanish blocks checked. |
| 9 | antibuilder | 152 | Tile entity: reverter. Light 10. Drops nothing when broken (item count 0). |
| 10 | ghast trap, idle | 154 | Texture only in this class. Behaviour: in another class (unverified). |
| 11 | ghast trap, active | 155 | As above (unverified). |
| 12 | carminite reactor, idle | 156 | Texture only in this class. Behaviour: unverified. |
| 13 | carminite reactor, active | 157 | As above (unverified). |

Drops when broken: meta 0-8 and 10-13 drop one tower device with the inactive meta (1 to 0, 3 to 2, 7 and 8 to 6, 11 to 10, 13 to 12; others keep their meta). Meta 9 drops nothing.

Creative list (what the creative menu shows): metas 0, 2, 4, 5, 6, 9.

Sparkle effect (client only): active metas 1, 3 and 7 spawn one dust-like particle per tick on any face that is not covered by a solid block, placed on a 1/16 offset outside that face.

Activation ticks (`getTickRateFor`): a vanish or reappearing device going active schedules its tick after 2 + random(0..4) ticks. A translucent tower wall going to vanish-active schedules 10 ticks. Anything else 15.

Lock and unlock: `unlockBlock` changes a locked device (meta 4) to unlocked (meta 5). Note the class checks "block id is the device OR meta is 4"; the logic is inconsistent (see Oddities).

Explosion resistance: meta 2 = 6000, meta 4 = 6,000,000, others default to the block's resistance (35).

Mining: metas 1 through 5 return hardness -1 (cannot be mined by hand); others use the default.

### 2.3 Fire jet (TFFireJet, metas 0, 8, 9, 10)

- Hardness 1.5, resistance 10, stone sound, Twilight creative tab. Random tick enabled (the block asks for random ticks).
- Textures: top face = sprite 48 (on the top face only), all other faces = sprite 49.
- Light: meta 10 emits 15, others 0.
- Creative list: metas 0 (smoker) and 8 (idle jet).
- Tile entities: meta 0 = smoker, meta 9 = popping jet, meta 10 = flame jet.
- Random tick, meta 8 only: looks at the block below. It checks the cell directly below, then three random cells within the 3x3 square below (tries two more random ones). If it finds a lava source (lava at meta 0, the source block), it removes that lava and becomes meta 9 (popping jet). Otherwise nothing.
- Popping jet tile entity: every 20 ticks in its 80-tick cycle it spawns a "lava" particle 1.5 blocks up and a lava-pop sound (volume 0.2 to 0.4, pitch 0.9 to 1.05). At 80 ticks it becomes meta 10 (flame jet) and removes its tile entity.
- Flame jet tile entity: 60-tick cycle. Every 2 ticks: a large smoke puff at the top and five large flame particles around the top face. Every 4 ticks: a fireball sound (volume 1.0 to 2.0, pitch 0.3 to 1.0). At tick 1: an ignite sound. Every 5 ticks: all living entities in the box x +-2, y to y+4, z +-2 (5 wide by 5 tall by 5 deep, offset a little) take 2 fire damage (half a heart... 2 points) and are set alight for 15 seconds (fire-immunity respected: unverified). At 60 ticks it resets to meta 8 (idle) and removes its tile entity.
- Smoker tile entity: every 4 ticks spawns a "hugesmoke" particle 0.95 above the block, moving up at 0.25 and drifting in a slow circle (radius 0.05). Purely visual; no damage, no items.

### 2.4 Magic log special (TFMagicLogSpecial, metas 0-3; subclass of the magic log base)

- Light 15 (all four metas). Scheduled tick every 20 ticks (`r_` = 20; each tick it reschedules itself). Creative tab: Twilight. Creative list: metas 0, 1, 2, 3. Axe harvest level 0 (set in TFBlocks).
- Texture: each meta has a core face sprite and a top sprite. The side faces are the core sprite on the middle band, and the "top" sprite on top and bottom in the orientation that the meta's block placement gives. (Orientation bits are the high two bits of the meta, 0, 4, 8: each orientation shows the top sprite on its axis.) Sprite numbers are set by the class in its `a(side, meta)` method: see table in section 3.
- Effects, all on the scheduled tick, and none when the world is a client:
  - Meta 0, Tree of Time: 480 random samples (24 x 20) in a 32x32x32 cube centred on the block (each axis random in -16..+15). For each sample that is a random-tickable block (plants, saplings, crops, etc.) its random tick is run once. Click sound (volume 0.1, pitch 0.5) on each tick. Net effect: fast growth of nearby crops, saplings and similar, about 480 random ticks per second within 16 blocks.
  - Meta 1, Tree of Transformation: one attempt per second. Random column (dx, dz in -16..+15) inside a circle of radius 16 (distance under 16). The biome of that column is changed to the Enchanted Forest biome, the chunk is marked for resend to watching clients. Click sound (volume 0.1, pitch 0.5) per attempt.
  - Meta 2, Miner's Tree: one attempt per second. Random target offset in -32..+31 on each axis. Calls the ore-magnet helper, which pulls ore-like blocks toward the tree (exact pull rule: unverified; helper not read). If anything moved, an enderman-portal sound plays (volume 0.1, pitch 1.0).
  - Meta 3, Sorting Tree: one attempt per second. Scans a 32x32x32 cube (-16..+15 each axis) for chests. Collects every non-empty chest (counts item stacks). If there are no items, stop. Picks one random item stack among all chests (uniform over stacks). Finds the chest that already holds the most items of the same creative tab category as that item (ties keep the first). If that is a different chest and it has an empty slot, moves the picked stack there. Then merges: every other stack of the same item in any chest, if the picked stack is not full, is merged into the picked stack up to its max, and the emptied stacks are cleared. Debug prints (to the console) run on each attempt; they are not game behaviour.
- The "Oddities" section covers the sorting and transformation bugs.

### 2.5 Plant (TFPlant, metas 0-15 with 13, 14, 15 special)

- Stone-like? No: material is the plant material (ground cover). Hardness 0, shape: 0.1 inset box 0.8 tall (x and z from 0.1 to 0.9, y 0 to 0.8). Meta 15 (wall plant) uses a 1/16 inset cube (no collision). Not opaque, not a cube, passes light.
- Sound: grass. Creative tab: Twilight. Creative list: metas 8, 9, 13, 14.
- Texture: sprite = 16 + meta (in terrain.png). Rotten textures used by the decay variants: sprite 31 (right side) and 47 (left side) (unverified which metas use them).
- Tint: metas 8 and 11 take the biome grass colour (the rest use white, no tint). Tint for the leaves-like "3" uses the same rule.
- Light emitted per meta: meta 9 = 3, meta 10 = 8, meta 11 = 5, meta 13 = 8, all other metas 0.
- Placement / support: metas 0 through 12 need grass, dirt or the material 'aD' (unverified name, probably mycelium-like; check the decompile) under them. Metas 13 (torchberries) and 14 (root strand) hang: the support is the block ABOVE the plant (y+1), which must be a root block (`roots` meta 0), a root strand (plant 14), or grass or dirt. Metas 0 through 12 and 8/9 need grass, dirt or farmland directly below. Meta 15 (wall plant) needs a log of the Twilight log block on any of the six faces.
- Random tick: if the light level at the block is below its light value (above table), the block breaks (set to air) and a sound/effect plays. Each plant is scheduled once when placed: after 20 + random(0..49) ticks.
- Drops: meta 13 drops one torchberry item (`TFItems.torchberries`); meta 14 drops nothing; every other meta drops itself (one, with the same meta).
- Shears: always shearable. Gives its own item (meta kept) and removes the block.

### 2.6 Sapling (TFSapling, metas 0-9)

- Light: none. Shape: 0.4 radius around the centre, 0.8 tall (x and z from 0.1 to 0.9, y 0 to 0.8). Not solid. Creative tab: Twilight. Creative list: metas 0-9 all listed.
- Texture: sprite = 96 + meta.
- Growth: on a random tick, if the light level above is 9 or more, 1 in 7 chance to try to grow (client does nothing).
- Tree per meta:

| meta | tree |
|---|---|
| 0 | small Twilight oak (default for any other meta) |
| 1 | canopy tree |
| 2 | mangrove tree |
| 3 | dark canopy tree |
| 4 | hollow tree |
| 5 | tree of time |
| 6 | tree of transformation |
| 7 | miner's tree |
| 8 | sorting tree |
| 9 | rainboak: 1 in 7 large rainboak, otherwise small rainboak |

- Growth step: removes the sapling (air), tries to place the tree at the same position with the tree generator (a 2x2 footprint is not used for these metas: the `largeTree` branch is never set). If the generator fails, the sapling is restored with the same meta.

### 2.7 Leaves (TFLeaves, metas 0-3)

- Hardness 0.2. Sound: grass. Opacity: uses the normal leaf opacity (light opacity 2). Creative tab: Twilight. Creative list: metas 0, 1 (as item meta) and 2, 3 (as block meta with self item).
- Leaf type = meta and 3: 0 = oak (colour 0x48B518-like, the default, `4764952`), 1 = canopy (`6330464`), 2 = mangrove (`8431445`), 3 = "rainbow" (colour is a function of the block's x, y, z, computed in the class; not a fixed colour).
- Colour: the tint is the biome grass average over the 3x3 area blended toward the type colour (types 1 and 2 are averaged with a fixed colour; type 3 uses coordinates).
- Sapling drop: on a leaf break, the drop roll is 1 in 40 (1 in 20 for mangrove, type 2). Drops one sapling of the Twilight sapling block with meta = leaf type (type 3 becomes sapling meta 9).
- Leaf break drop (base): the normal leaf drop: 1 in 40 chance of one item of the same kind (`random.nextInt(40) == 0`); the item dropped is the sapling. Items dropped: the sapling only.
- Decay: no random tick or decay logic in this class (leaves stay until broken). Decay behaviour: none (leaves do not disappear).
- Burn odds: encouragement 30, flammability 60 (set in TFBlocks).

### 2.8 Critter base (BlockTFCritter, the abstract base of firefly, cicada, moonworm)

- Hardness 0. Sound: the custom insect step sound with squish name, volume 0.25, pitch 0.6. Not opaque, no collision, not a cube. Creative tab: Twilight. Creative list: meta 0 only (the item).
- Shape by meta (the face it is stuck on):
  - meta 0 (floating, no support): a 0.2 by 0.6 by 0.2 box in the centre (0.1 each way from the middle).
  - meta 1 (against the east face? the face at -x side of the block is solid): box x 0..0.3, y 0.2..0.8, z 0.35..0.65.
  - meta 2 (x+ side): box x 0.7..1, y 0.2..0.8, z 0.35..0.65.
  - meta 3 (z- side): box x 0.35..0.65, y 0.2..0.8, z 0..0.3.
  - meta 4 (z+ side): box x 0.35..0.65, y 0.2..0.8, z 0.7..1.
  - meta 5 (floor-attached, ceiling side): box x 0.35..0.65, y 0..0.3, z 0.2..0.8.
  - meta 6 (ceiling-attached): box x 0.35..0.65, y 0.7..1, z 0.2..0.8.
- Placement: the meta follows the side clicked on the solid neighbour (the critter attaches to the face it was placed against). If the critter's attachment has no solid neighbour on that face, the placement is refused.
- Support (`canPlaceAt`): needs a solid face (full face) or a material in the "plant or leaf" group on the attached side.
- Neighbour change: meta 0 (floating) searches the six neighbours in the order -x, +x, -z, +z, -y, +y and attaches to the first valid one. Attached critters whose support is gone are dropped (the block is removed and its tile entity item drops).
- Tile entity: every critter has a tile entity (`hasTileEntity` is always true). Subclasses supply it (not read).
- Renders via the critter block renderer id (proxy).
- Uses the terrain texture sheet.

## 3. Textures (terrain sheet, `/twilightforest/terrain.png`)

Sprite size and sheet size: unverified in this pass (the classes index sprites, they do not state the image size; check the sheet in the jar with extract-jar-assets).

| sprite | used by | shows |
|---|---|---|
| 16 + meta (16 to 31) | plant, metas 0-15 | the plant sprites, one per meta |
| 31 | plant rotten texture (right) | rotten plant, right side (unverified which metas) |
| 47 | plant rotten texture (left) | rotten plant, left side (unverified) |
| 48 | fire jet top | the jet's top face |
| 49 | fire jet sides | the jet's side faces |
| 96 + meta (96 to 105) | sapling, metas 0-9 | one sapling per tree type |
| 144 | tower device meta 0 | reappearing, idle |
| 145 | tower device meta 1 | reappearing, active |
| 146 | tower device meta 2 | vanish, idle |
| 147 | tower device meta 3 | vanish, active |
| 148 | tower device meta 4 | vanish, locked |
| 149 | tower device meta 5 | vanish, unlocked |
| 150 | tower device meta 6 | builder, idle |
| 151 | tower device meta 7 | builder, active |
| 152 | tower device meta 9 | antibuilder |
| 153 | tower device meta 8 | builder, timed out |
| 154 | tower device meta 10 | ghast trap, idle |
| 155 | tower device meta 11 | ghast trap, active |
| 156 | tower device meta 12 | carminite reactor, idle |
| 157 | tower device meta 13 | carminite reactor, active |

Sprites used by the magic log special (section 2.4) come from the log sprite set (SPR_* constants): core sprites SPR_TIMECLOCK, SPR_TRANSHEART, SPR_MINEGEM, SPR_SORTEYE; top sprites SPR_TIMETOP, SPR_TRANSTOP, SPR_MINETOP, SPR_SORTTOP. Their index numbers are not in this file (defined elsewhere; unverified).

The portal face, leaves, log, hedge, roots, nagastone, mazestone, tower wood, tower translucent and critter sprites (other than the terrain sheet above) are not read in this pass.

## 4. Tile entities read

| tile entity | meta it belongs to | cycle | effect |
|---|---|---|---|
| Smoker | fire jet 0 | 4 ticks | visual smoke only |
| Popping jet | fire jet 9 | 80 ticks; lava effect every 20 | at 80 ticks becomes flame jet (10) |
| Flame jet | fire jet 10 | 60 ticks; fire every 5 ticks, flames every 2, sound every 4 | fire damage and ignition in 5x5x5 box, then back to idle jet (8) |
| Tower builder | tower device 7 | every tick | places up to 16 translucent tower blocks (meta 2) in a chain, one per 10 ticks, toward the nearest player (direction choice in unread helper); 60 ticks after it stops, becomes timed-out (8) |

Builder details read: the chain is limited to a 32x32x32 box around the builder (16 each side); it stops when the next cell is not replaceable (sets a blocked counter; the first block that is blocked halts the build) or when it has placed 16 blocks; each placement plays the block-place event (id 1001). When it stops it becomes tower device meta 8 (timed out) and the scheduled follow-up is 4 ticks. The direction choice and the closest-player radius are in the unread part (missing).

## 5. Oddities and bugs (with port recommendation)

1. Tower device unlock logic: `unlockBlock` and `changeToBlockMeta` test "block is device OR meta is 4"; the second clause checks the meta of the same block, not the neighbour. Port: check the block is a tower device with meta 4 before unlocking.
2. Tower device `changeToBlockMeta` removes (air) the vanish block using a neighbour update call; port as a plain set-and-notify.
3. Vanish block (meta 3) becomes air after 2 to 6 ticks; the adjacency propagation runs in the same tick. Port: keep the chain reaction, with a visited set so a loop of vanish blocks cannot run forever.
4. The sparkle loop runs once per tick (`for i < 1`): a leftover of a loop meant to run more. Port: one sparkle per tick is intended.
5. Fire jet random tick checks the lava at the cell under the jet; lava source meta 0 only. Port: keep, with the 3x3 search and its random misses (recommend the full 3x3 search instead of random samples).
6. Magic log special sorting: uses the creative tab of the item's block; items with no creative tab (tab 0) match each other only by accident. Port: sort by the same category key the port uses, and ignore items with no category.
7. Magic log special prints to the console on every attempt. Port: drop the prints (no behaviour).
8. Magic log special transformation: the biome is changed for a column with no check of the chunk being loaded (it may change unloaded chunks). Port: only change loaded chunks.
9. Portal stay test checks only the nearest neighbours; a 2x2 ring of plants works, but breaking a single portal cell does not always destroy the portal if the neighbours are still portal. Port: keep the two-axis test.
10. Portal entry resets the portal timer twice (once before the transfer, once after). Port: once is enough.
11. Plant random tick: breaks when light is below the table value, even for plants not meant to need light (metas 0-8 table value 0; safe). Port: keep the table.
12. Plant decay uses the rotten sprites 31 and 47 but no class code picks them. Port: unverified; leave the decay art unused or ask the art slice.
13. Leaves sapling drop roll is 1 in 40 for oak, canopy and rainbow, 1 in 20 for mangrove. Keep as listed.
14. Critter base drops its tile-entity item when it cannot stay; the drop call ignores fortune. Port: drop one item, no fortune.
15. The builder's blocked counter stops the build on the first blocked cell, not after a retry. Port: keep as the classic rule.

Unverified in this pass: all hardness and sound values for blocks not read; the portal's light level as a number; the sapling growth tree count per meta for metas beyond the table (all covered); the ore-magnet pull rule; the rotten plant metas; the sheet size.
