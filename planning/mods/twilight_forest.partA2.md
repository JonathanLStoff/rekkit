# Twilight Forust (1.4.7) - part A2: block details (group 1 of 3)

Scope: outline of `twilightforest/block/*` in `assets/decompiled/TwilightForest`, written in plain words. Continues `twilight_forust.partA.md`; part A is not edited. Class names are given as the port concept, not as Java identifiers.

## 1. Shared facts confirmed in this pass

- Log base (BlockTFLog): hardness 2.0 (resistance default for this base, unverified), wood material, Twilight creative tab. Log texture: top sprite 0; side sprites by wood type: oak 1, canopy 2, mangrove 3, darkwood 12. Orientation bits 12 (0, 4, 8) choose the axis: when the axis matches, the side the axis points through shows the top sprite; the other faces show the side sprite for the wood type.
- Magic log base (BlockTFMagicLog): hardness 2.0, wood material, Twilight tab. Creative list: metas 0-3 (one of each). Sprite sets per meta (same axis rule as the plain log):
  - meta 0 (Tree of Time): side 112, top 113; core face 114 (on, 115 off).
  - meta 1 (Tree of Transformation): side 116, top 117; core 118 (on, 119 off).
  - meta 2 (Miner's Tree): side 120, top 121; core 122 (on, 123 off).
  - meta 3 (Sorting Tree): side 124, top 125; core 126 (on, 127 off).
  - The base class has an empty client tick. Burn and drop: not overridden (drop returns the block itself).
- Magic leaves (BlockTFMagicLeaves): hardness 0.2, light opacity 2, grass-like leaf material (base `akt`), Twilight tab, creative list metas 0-3. Burn odds set in TFBlocks (unverified here).
  - Sprites: meta 0 = 88 (leaves) and fx 89; meta 1 = 92 (leaves) and fx 93; meta 3 = 94 (leaves) and fx 95; meta 2 = 88 by default.
  - Fixed map colour (`g_`, the map colour, not the tint): type 0 = 6986775, type 1 = 7130346, type 2 = 16576836, type 3 = 3558403.
  - Tint (`b`, per block): type 0 (Tree of Time) blends a green (106,156,23) and orange (251,108,27) by a wave of x,y,z; type 2 (miner) blends yellow (252,241,68) and orange-red (237,172,9); type 1 (transformation) blends blue (108,204,234) and a purple-blue (96,107,121). The blend weight is a triangle wave over `fade = k1*x + k2*y + k3*z`, with k = (16,16,16) for type 0, (31,33,32) for type 2, (27,63,39) for type 1. Type 3 (sorting) blends (54,76,3) and (168,199,43) with k = (63,63,63).
  - Wave rule (all leaf tints): `fade` is taken mod 512 in the sense: if bit 256 of fade is set, fade = 255 minus the low byte; then fade &= 255; spring = (255 - fade)/255; fall = fade/255; channel = spring*A + fall*B, truncated.
  - Sparkle: only type 1 (transformation) leaves, one rune particle per tick, placed on a random face that has no solid neighbour, 1/16 out from that face.
  - Drops: not overridden here; the base leaf class default applies (unverified: whether the sapling drops from the magic leaves).
- Regular leaves (BlockTFLeaves, metas 0-3): hardness 0.2, light opacity 2, grass-like leaf material, Twilight tab, creative list: meta 0 and 1 as item meta; meta 2 and 3 as their own block items.
  - Tint by type: oak (meta 0 and 3 unless below) uses the biome grass average over a 3x3 column block (9 samples) as the base colour. Type 1 (canopy) = ((base & 0xFEFEFE) + 4627046) / 2 (type 1 colour 0x46A0A6-ish, unverified exact name). Type 2 (mangrove) = ((base & 0xFEFEFE) + 12641940) / 2.
  - Type 3 (rainbow): not from grass. Three channels: red = wave(32x + 16y), blue = wave(32y + 16z) XOR 255, green = wave(16x + 32z), where wave(v) = (v & 256 ? 255 - (v & 0xFF) : v & 0xFF) (the and-256 fold, then masked). Result packed as red, blue, green (the blue and green channel positions are swapped in the packing: red << 16 | blue << 8 | green).
  - Sapling drop: on break (not on the client), roll `nextInt(40) == 0` (1 in 40) for types 0, 1, 3; `nextInt(20) == 0` (1 in 20) for type 2. One sapling of the Twilight sapling block with meta = leaf type (type 3 gives sapling meta 9). Items: sapling only.
  - Sapling meta from leaf type: `leafType == 3 ? 9 : leafType` (matches part A).
  - Sprite: side = 0-based leaf sprite from the terrain (leaves use the base leaf sprite; type 3 uses the base sprite as well, unverified index). Both use the terrain sheet.
- Hedge (BlockTFHedge): hardness 2.0, resistance 10 (Twilight tab, grass-like material, not solid cube: collision box is the full block for meta 1 and 1/16 short for meta 0 (y top = 15/16)). Light opacity 6. Flammability: 1 for meta 1 only, fire spread 0.
  - Metas: 0 = hedge (short box), 1 = hedge (full box, thorn-like), 2 = same as 0 (legacy alias, normalised to 0 on every read).
  - Damage: entities that step into, walk onto, or touch a meta-0 hedge take 3 points of generic damage (`damageDone = 3`) when `shouldDamage` allows: not for players (creative, flying or invulnerable players are skipped by the check; exact flags unverified), not for a second entity class, and not for mobs with the immune flag. Every damage tick also schedules a block tick of 10 (meta 0 to 1 on touch, unverified exact timing: the code sets the block with a 10-tick notify).
  - Meta 1 (thorn state, after a touch): on a random tick, each player within 4 blocks who is holding a look ray that hits this hedge takes 3 damage and the block is set to meta 0 after a 10-tick notify (the "thorny" flip).
  - Player right-click or break: a meta-0 hedge is replaced by its meta 1 state for 10 ticks, and the clicking player takes 3 damage.
  - Drops: meta 1 only: one sapling-type item of the Twilight sapling block, at chance 1 in 40 (the class adds `nextInt(40)==0` for drop roll; the drop id is the sapling block, meta = `b(meta)` which maps 1 to 3 and 2 to 0, unverified sapling meta). Meta 0 drops nothing.
  - Creative list: meta 0 and meta 1.
  - Textures: meta 0 = sprite 6, meta 1 = sprite 10 (terrain sheet).
- Roots (BlockTFRoots): no collision box set (default cube bounds are not used: material is the root/plant group, unverified), hardness 2.0, grass-like sound, Twilight tab, creative list metas 0 and 1.
  - Sprites: meta 0 (root) = 13; meta 1 (ore root) = 14; default = 13.
  - Drops: meta 0 drops 3 or 4 (`3 + nextInt(2)`) of the vanilla item with id `up.D` (unverified: almost certainly stick-like or the root item; the item name must be read in `up`). Meta 1 drops one live root item (`TFItems.liveRoot`) with the base quantity (1).
  - The block's meta to item-meta map: 0 and 1 map to 0; other metas keep meta | 8 (unverified use).
- Mazestone (BlockTFMazestone): hardness 100 (resistance field is set by `c(100)`), explosion resistance 5 (the `b(5.0)` call), stone-like material group, Twilight tab, creative list metas 0-7 (eight variants).
  - Tool: the stone pick path: the class's `onBlockHarvest` hook damages a non-mazebreaker tool by 16 when harvesting this block (the item must be a tool class; the mazebreaker pick is exempt). Harvest level and tool class: unverified beyond that.
  - Sprites by meta (side faces are the "side > 1" check: faces 2 and 3 are the sides, 0/1 top and bottom):
    - 0 plain: 80 all faces.
    - 1 brick: 81 all faces.
    - 2 pillar: sides 82, top/bottom 80.
    - 3 deco: sides 83, top/bottom 81.
    - 4 cracked: 84 all faces.
    - 5 mossy: 85 all faces.
    - 6 mosaic: sides 81, top/bottom 86.
    - 7 border: sides 81, top/bottom 87.
- Nagastone (BlockTFNagastone): hardness 1.5 (`c(1.5)`), explosion resistance 10 (`b(10)`), stone material, Twilight tab, creative tab set; `cl = 77` (the default texture index for the item). Custom renderer (render id from the proxy). Placement is a multi-step join (see section 2).
  - Sprites (terrain indices, part of the naga set): left face 64, right face 65, cross-section 66, front face 67, top tip 68, top long 69, bottom tip 70, bottom long 71, left-down 72, right-down 73, left-up 74, right-up 75, tip left 76, long side 77, tip right 78, turn top 79.
  - Placement (placed by player): the block reads its type from meta bits 12 (0 = single/free, 4 = lower body piece, 8 = upper body piece, 12 = connected both sides). The class tries a "perfect fit" body or head join first (joins to a neighbour that is also nagastone), else picks a direction from the player's look (pistonOrient), maps it to one of three axes (0 = x, 1 = z, 2 = y), and if a same block is below (or above) the type becomes 4 (or 8) for a vertical join. Full connection rules beyond the first 80 lines are unverified (remaining ~430 lines not read).
- Tower wood (BlockTFTowerWood): hardness 40 (`c(40)`), resistance 10 (`b(10)`), stone-like material, Twilight tab, creative list metas 0-4.
  - Sprites: meta 0 plain = 128; meta 1 encased = 129; meta 2 cracked = 132; meta 3 mossy = 133; meta 4 infested = 131.
  - Colour: metas 0, 2, 3, 4 are tinted by a grey wave of (31x + 15y + 33z) (value 128 to 255 range, mapped to grey); other metas are white.
  - Infested (meta 4): drops nothing (`quantityDropped` returns 0). Break hardness per block: 0.75 (`m()` returns 0.75, the dig speed multiplier, for meta 4 only; others use the base dig value). When it is placed or changed to meta 4 (the state-change hook), a tower termite entity spawns at the block centre (server only) and starts ticking. Port: the hook named here is read as the block-removed hook of that game version, so the creature comes out when the block is broken, not when it is placed.
  - Flammability: 1, fire spread speed 0 (all metas).
- Tower translucent (BlockTFTowerTranslucent): details unread (file is 126 lines; the call was refused by the size cap). Unverified: hardness, sound, colour, and the vanish/reappear timer (part A states it uses the translucent wall timer of 80 ticks).
- Trophy (BlockTFTrophy, block of a skull-like trophy): hardness and resistance: unverified (set in the constructor with the stone material group; the constructor sets only the bounds and a texture index 104).
  - Not opaque, not a cube, no full render (render id -1, so it uses the item render). Bounds by facing (meta low 3 bits): 1 (default, standing) = box x 0.25..0.75, y 0..0.5, z 0.25..0.75; 2 and 3 (wall, north/south) = box x 0.25..0.75, y 0.25..0.75, z 0..1 (thin in z, full in x); 4 and 5 (wall, east/west) = box x 0..1, y 0.25..0.75, z 0.25..0.75. The bounds are set from metadata at bounds-query time.
  - Placement: rotation from the player's yaw, 4 steps (rounded yaw * 4 / 360 + 2.5, masked to 3 bits), stored as the block meta.
  - Tile entity: holds a skull type (id), and an optional owner name. Its `getBlockDropped` drops the trophy item with meta = the block's meta (when `meta & 8` is 0). The owner name is written into the item's tag only when the skull type is 3 (player head) and the name is non-empty.
  - Creative break (player in creative): the block sets bit 8 (no drop) before break.
  - Creative list: not defined in this class (no `getSubBlocks`); the item is in the trophy item instead (unverified).
- Uncrafting table (BlockTFUncraftingTable): hardness 2.5 (`c(2.5)`), stone-like? No: wood-like group (`agi.d`), grass-like sound (`amq.e`), Twilight tab, creative list meta 0 only.
  - Sprites: top face (side 1) = 39; all other faces = 55.
  - Right-click: opens GUI id 1 of the mod (the uncrafting screen). Consumes no item. Returns true (handled).
  - GUI layout: unverified (in the GUI class, not this slice).

### 1b. Blocks read in group 2

- Tower translucent (BlockTFTowerTranslucent): hardness 50, resistance 2000, glass-like material group, Twilight tab, creative list empty (not placed from the creative menu). Sprites: meta 0 = 160, meta 1 = 161, meta 2 = 162, meta 3 = 163, meta 4 = 164. Hardness by hand for meta 4 is 0.3 (dig multiplier, not hardness). Tick delay 15.
  - Collision and selection: metas 0 and 1 have a small box (3/8 to 5/8 on each axis, i.e. 0.375 to 0.625); metas 2, 3, 4 are full cubes. Not opaque for light (metas 0, 1); metas 2, 3, 4 count as solid for the opaque-side test.
  - Meta 3 (built, active): when a tick runs it becomes air, plays the pop sound (volume 0.3, pitch 0.5), and calls the vanish-activation check on its six neighbours (same helper as the tower device).
  - Meta 1 (reappearing, active): becomes a tower device meta 0 (reappearing, idle) with a click (0.3, 0.5).
  - Meta 0 (reappearing, idle): on tick, sets the tower device to active meta 1 through the same change helper with argument 1.
  - Creative list: none (empty).
- Boss spawner (BlockTFBossSpawner): hardness 20, resistance 10, bedrock-like group (`agi.f`), texture index 65, not opaque. Its tile entity depends on meta: 0 = naga, 1 = lich, 2 = hydra; other metas get none. Those three spawners belong to another worker; this block drops nothing (item count 0 and item id 0).
- Firefly jar (BlockTFFireflyJar): hardness 0.3, glass-like group, grass-like sound, Twilight tab, creative list meta 0 only, light 8, not opaque, not a normal cube. Textures: top and bottom = sprite 7; all four sides = sprite 8; sprite 9 (lid) is defined but not used by the side rule.
  - Collision and selection box: x 0.1875 to 0.8125, y 0 to 1, z 0.1875 to 0.8125 (3/16 inset, full height).
  - Renders with the complex block renderer (render id from the proxy).
  - Client tick only: spawns two tiny firefly particle entities per tick at random points inside the jar (centre x and z offset by about +/-0.15, y near the bottom of the jar, plus or minus 0.2).
  - Stores nothing; there is no tile entity.
- Firefly (BlockTFFirefly, a critter): sprite 4, light 15, random tick delay 50. Tile entity: firefly (section 2). Dark behaviour: stays in the dark; goes only when its support is removed (planning/classic-bug-policy.md section 33).
- Cicada (BlockTFCicada, a critter): sprite 5. Tile entity: cicada (section 2). No light, no tick.
- Moonworm (BlockTFMoonworm, a critter): sprite 52, light 14, random tick delay 50, same dark behaviour as the firefly (stays in the dark; planning/classic-bug-policy.md section 33).
  - Shape per meta, half-width 0.25 (wide): meta 1 = x 0 to 0.25, y 0.25 to 0.75, z 0.25 to 0.75; meta 2 = x 0.75 to 1, same y and z; meta 3 = z 0 to 0.25, x 0.25 to 0.75, y 0.25 to 0.75; meta 4 = z 0.75 to 1, same x and y; meta 5 = y 0 to 0.25, x and z 0.25 to 0.75; meta 6 = y 0.75 to 1, x and z 0.25 to 0.75; any other meta (floating) = x and z 0.4 to 0.6, y 0 to 0.6.
  - Drops: none. Its `quantityDropped` returns 0, and when it cannot stay it is removed with no item (its own override does not drop anything).
  - Tile entity: moonworm (section 2).
- Antenna (BlockTFAntenna): no collision and no selection box (the selection-box method returns null), not opaque, texture index 129 on every face, Twilight tab. Placement: allowed on the top of a solid block, or on the side of a solid block (north, south, east or west). Bounds: a 1/8 wide post (0.4375 to 0.5625 on x and z), from y 0 to 1.
  - Active when meta is 8 or more (bit 8). On each neighbour change or scheduled tick (every 4 ticks, the next tick is 4), it turns on when it is transmitting or receiving and not yet active, and turns off when it is active and no transmitter is connected.
  - Signal: looking along each of the four horizontal axes, up to 7 blocks, a clear line (no solid block in the way) reaches another antenna. The link is live when that antenna is active and transmitting. Transmit and receive flags are false in this class; the subclasses (not in this slice) set them.
  - Client: draws redstone-dust particles on the antenna top (2 per tick) and along each live link (4 to 15 particles, colour 2.0, 1.0, 1.0 in the particle's own colour argument).

## 2. Tile entities read in group 2

- Critter base (TileEntityTFCritter): an empty shell. It keeps no data, and it ticks (the base update flag is on) but does nothing by itself. Subclasses add their logic.
- Firefly (TileEntityTFFirefly): ticks every game tick.
  - Yaw wobble: a yaw delay of 200 + random(0..199) ticks, then a desired yaw of random(0..14) minus random(0..14) (range -14 to 14), moved one step per tick toward it; when it arrives the desired yaw is set to 0 (the wobble is visual only).
  - Glow: intensity ramps up by 0.05 per tick while glowing until 1.0, then turns off; when not glowing it ramps down by 0.05 to 0; at 0 it starts glowing again after a glow delay of random(0..49) ticks.
  - Particles: while a player is within 16 blocks (the check is a player-in-radius test, centre of block plus 0.5), there is a 1 in 20 chance per tick to spawn one tiny firefly entity at a random point inside the block.
- Cicada (TileEntityTFCicada): ticks every game tick.
  - Yaw wobble: identical rule to the firefly (delay 200 + random(0..199), desired yaw -14..14, one step per tick).
  - Song: a sing delay of 100 + random(0..99) ticks, then it sings for 100 ticks. The sound starts once at the start of each song ("mob.tf.cicada", volume 1.0, pitch 1.0 plus a random offset of up to +/-0.2). Unless the silent-cicadas flag of the mod is set (config, unverified key name), the sound plays.
  - While singing: 1 in 5 chance per tick of one note particle at a random point inside the block.
- Moonworm (TileEntityTFMoonworm): ticks every game tick.
  - Spin: the yaw counts up by 1 each tick and wraps to 0 after 360 (so it spins a full turn about every 6 seconds, visual only). Every 200 + random(0..199) ticks it picks a new target of 0, 90, 180 or 270 degrees, which only resets the target after reaching it.
- Reverter (TileEntityTFReverter, the antibuilder's tile entity): radius 4 (a 9 x 9 x 9 cube around it, 729 cells). Active only while a player is within 16 blocks (the check is centre plus 0.5, range 16); when no player is near, it clears its snapshot.
  - Client: a redstone-dust trail every tick at a random point of the block; every 10 ticks on average, it draws 3 random outlines (lines of 16 dust particles from the block centre to a corner of the cube).
  - Server: on first activation (or after a clear) it stores a snapshot of every cell in the cube (block id and meta). Each tick (every 20 ticks while nothing has changed for more than 20 ticks, the "slow scan"), it compares each cell with the snapshot:
    - If a cell differs, with a 1 in 10 chance it is restored to the snapshot block. If the snapshot cell was air, it is cleared. If the snapshot block was not air, the cell becomes a translucent tower wall with meta 4 (the reverter replacement), not the original block. A "restore" plays the block-break effect on the old block.
    - Restore is refused (the cell is taken as the new state and not retried) when: the cell is now air and the snapshot block could be placed there; either the current or the snapshot cell is a tower device; either is a translucent tower wall unless the other side is meta 4 (the replacement state); the pair is one of the fixed id combinations in the class (ids unverified: two pairs, and one id that is always kept).
    - When a cell is reverted, the scan counts it as a change (the slow scan is turned off until the next quiet period).
  - Reverter has no items and no GUI; it drops nothing (the tower device meta 9 drops nothing, part A).
- Trophy (TileEntityTFTrophy): an empty subclass of the skull-style tile entity (it stores the skull type and optional owner name only through the parent; the trophy block reads them).
- Tower builder (TileEntityTFTowerBuilder), lines 40 to 101 read now:
  - Each tick (server side only), while making blocks: it calls findNextFacing to choose a direction and steps from the last placed block to the next cell in that direction. Cells must be inside a 32 x 32 x 32 box around the builder (strictly inside: centre minus 16 to centre plus 16, exclusive).
  - Placement: if the block count is 16 or less and the cell can be replaced (air or replaceable), it places the built block (translucent wall, meta 2) and sends the block-place event (id 1001), records the cell as last, resets the blocked counter to 0, and adds 1 to the count. Otherwise it adds 1 to the blocked counter.
  - Counting note: the test is "16 or less before the add", so the builder places 17 blocks, not 16 (see Corrections).
  - If the blocked counter is above 0 after a step, the builder stops: it is no longer making blocks, the tracked player is cleared, and the stop counter is reset to 0.
  - When not making blocks: the tracked player is cleared, and the stop counter goes up each tick. At 60 ticks, the block becomes tower device meta 8 (timed out) and a scheduled tick of 4 ticks is set.
  - Direction helper (findNextFacing, lines 71 to 96): if a player is tracked, the vertical choice is made first from the player's look pitch: the value round(pitch * 4 / 360 + 1.5) masked to 2 bits; 0 gives up (facing 1), 2 gives down (facing 0); otherwise the horizontal choice uses round(yaw * 4 / 360 + 0.5) masked to 2 bits, mapped as read: index 0 gives 3, index 1 gives 4, index 2 gives 2, index 3 gives 5 (side numbers as the class uses them; the usual mapping is 2 north, 3 south, 4 west, 5 east, so the port must check which mapping the Horizon side numbers use). The helper returns -1 when no player is tracked (the final return is at line 95; the middle lines 90 to 94 were partly seen).
  - Closest player: the tracked player is the nearest player within 16 blocks of the builder centre (the find-closest test).

## 3. Unclear points of part A, resolved or still open

- Portal light (part A 2.1, the 0.75 float): not read in this pass (BlockTFPortal not re-read). Standard engine rule: a light value of 0.75 is stored as 15 * 0.75 = 11.25, cut to 11. Unverified here; confirm against the Horizon light API.
- Rainbow oak leaf colour rule (part A 2.7, type 3): resolved in BlockTFLeaves. Not a fixed colour: the tint is built from three channels, each a triangle wave over the block position: red over (32x + 16y), blue over (32y + 16z) and inverted (XOR 255), green over (16x + 32z); the wave is v folded at bit 256 and masked to 8 bits. The packed colour is red << 16 | blue << 8 | green (blue and green are swapped in the pack). Port: use the same integer maths, not a float blend.
- Mining core ore-pull (part A 2.4, the Miner's Tree): the tree picks a random target offset of -32 to +31 per axis (exact random call order is the class code, read) and calls the magnet helper (in the item class ItemTFOreMagnet, outside this slice). If the helper moved anything, a portal sound plays at volume 0.1, pitch 1.0. The pull rule itself is unverified here (the helper is not read).
- Builder direction helper (part A 4): resolved (see section 2 above).
- Sprite sheet size (part A 3): the jar's `twilightforest/terrain.png` is 256 x 256 pixels (read from the PNG header), so it is a 16 x 16 grid of 16-pixel sprites (indices 0 to 255). Other sheets in the jar (items.png, mapicons.png, plus the magic leaves and log art) are listed by `unzip -l assets/direwolf20/mods/TwilightForest.zip`; the mob sheets are not part of this slice.

## 4. Restatement of part A's hardness and drop paragraphs (plain lines)

Portal (part A 2.1). Not re-read in this pass; the claims below come from part A and are unverified here.
- Hardness: -1, so the portal cannot be broken by hand (it is unbreakable, as with bedrock).
- Resistance: part A says 0 and also mentions a light value of 0.75. Keep these as separate facts: the light value is the 0.75 float (engine level about 11); the resistance value is unverified.
- Drops: none (returns a count of 0).

Leaves (part A 2.7). Replace the two drop paragraphs with this:
- A leaf block drops one sapling only, on a break that is not on the client side.
- Chance: 1 in 40 for oak, canopy and rainbow leaves; 1 in 20 for mangrove leaves.
- The sapling's meta is the leaf type (oak 0, canopy 1, mangrove 2), or 9 for rainbow leaves.
- The leaf itself never drops. The second "base" paragraph of part A (the 1 in 40 item of the same kind) is wrong; it is the sapling roll, stated once above.
- Magic leaves do not override the drop: the base leaf default applies (unverified).

## 5. Corrections to part A

1. Part A 2.4 (sorting tree merge): the merge is whole-stack only. Other stacks of the same item merge into the picked stack only when their count is less than (max stack size - picked count); a partial merge does not happen. The emptied stacks are cleared. Part A said "merged up to its max", which is wrong.
2. Part A 2.4 (sorting tree): the chest scan box is -16 to +15 (exclusive upper bound) on each axis. The picked stack moves only to an empty slot in the best chest, and only when that chest is not the chest it came from.
3. Part A 2.4 (miner's tree): the ore-pull rule is in the item class ItemTFOreMagnet (outside this slice); the block only supplies the random target.
4. Part A 2.7 (leaves): the drop roll is stated twice in part A; keep one, as in section 4 above.
5. Part A 4 (tower builder): the placement count is 17, not 16 (the test is "count is 16 or less before placing"; confirm the start count in lines 1-39, which part A read but did not state exactly).
6. Part A 4 (builder): the direction helper is read; the stop rule is "blocked counter above 0 stops the build at once" (not a retry), as part A oddity 15 says.
7. Part A 5, item 14 (critter base drops its item when it cannot stay, ignores fortune): the moonworm overrides this and drops nothing; the base behaviour for firefly and cicada is unverified (lines 156-181 of the critter block not re-read).
8. Part A 2.2 (tower device sparkle and tick): unchanged; not re-read in this pass.
9. Part A 2.7 (leaves tint): the tint blend for oak uses the grass 3x3 average; canopy and mangrove are averaged with fixed colours using the halved-mix form ((base and 0xFEFEFE) + fixed) / 2; this is more exact than part A's "blended toward the type colour".
10. Part A 1 (block keys): TFTowerStone key not re-read (unverified).
11. Group 1 notes on hedge (this file, section 1): the hedge's "flip to meta 0 after 10 ticks" is a scheduled block tick with delay 10, not a meta change, and it is the same for the touch and break paths. Port: schedule a 10-tick tick; do not change the meta on touch.
12. Group 1 notes on roots: the drop item for meta 0 is a vanilla item id that the class reads from another class (the name is unverified). Quantity 3 or 4 is read.
13. Group 1 notes on Nagastone: the join rules after line 80 (about 430 lines) are not read; the face table is unverified.

## 6. Still unread or unverified

- Nagastone face table and join rules after line 80.
- Critter base lines 156 to 181 (neighbour change, support check, drop-when-unsupported).
- Portal class (BlockTFPortal): not re-read; light value and resistance unverified.
- Tower translucent meta 2 or 3 check with the tower device: part A's 80-tick timer is not confirmed in this file.
- Boss spawner: the three spawner tile entities belong to another worker.
- Magic log special: the transformation and sorting code are read in part A; the miner helper's pull rule is in the item class (not read).
- Trophy block: hardness and resistance are not set in this class (unverified; the constructor sets only the bounds and texture 104).
- Uncrafting table GUI layout: unverified (in the GUI class).

## Nagastone joins

Read from the block's placement, neighbour-change and face-table methods (outline part G2 section 3 and the face table). Metadata = piece type (bits 2-3) | orientation (bits 0-1). Shape values are the 16 metadata values.

| Metadata | Piece | Joins | Face sprites (down, up, north, south, west, east) |
|---|---|---|---|
| 0-3 | head | one horizontal neighbour; the head faces away from it | tip, top, front on the facing side, sides left and right, cross section at the back |
| 4-7 | lower body | a neighbour below, plus one horizontal neighbour | cross section top and bottom; corner faces toward the neighbours |
| 8-11 | upper body | a neighbour above, plus one horizontal neighbour | tip bottom; corner faces toward the neighbours |
| 12 | middle, west-east | west and east neighbours | long sides north and south |
| 13 | middle, north-south | north and south neighbours | long sides west and east |
| 14 | middle, up-down | up and down neighbours | long sides on all four horizontal faces |
| 15 | middle, bend | two horizontal neighbours on different axes | top turn on the up face, long sides on the horizontal faces |

Placement tries, in order: (1) for a head (piece 0) the head fit: exactly one horizontal neighbour (not counting a neighbour below or above) sets the head facing away from it; otherwise (2) the facing comes from the placing player's yaw (four quarters). A head never tries the body fit on placement. Body pieces (4, 8, 12) try the body fit only on neighbour change.

Body fit: exactly two linked neighbours (any of six directions) and no third; a west-east pair gives 12, a north-south pair 13, a down-up pair 14, a down or up pair with a horizontal neighbour 4 or 8 plus that horizontal index, any other pair 15. With three or more or one neighbour, nothing changes.

Neighbour change: a head re-runs the head fit; a body piece re-runs the body fit. A failed fit keeps the current shape. A head re-facing only happens when it has exactly one horizontal neighbour.

Quirks kept: the north neighbour never counts as a head's only link (the first-link test starts above it); the single-link test for body pieces also ignores north.

Open: the body and bend states need the item's second form (item meta 13, piece 12) to be placed; the held item in this port is the head form only.
