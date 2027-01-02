# Thaumcraft 4 (4.2.3.5) behaviour spec, part F2: world facts left open in part F

Scope: the open items of thaumrust_4.partF.md (sections 1.10, 1.11, 2.6, 2.7, 3.6, 4, 5). Clean-room prose; no Java identifiers beyond class names used as citations.

## 1. Trees, saplings, mana pods, beans

### 1.1 Greatwood (WorldGenGreatwoodTrees, 16 methods)
- Constructed with a flag (`false` in the biome call). Fields: trunk width 2 (a 2x2 trunk), height limit (`heightLimit`) = 11 + random(0..10), so 11 to 21; height attenuation 0.618; branch slope 0.38; scale width 1.2 (1.66 for the second pass); leaf density 0.9; leaf distance limit 4 (leaf blob depth).
- Order in `generate`: find a valid 2x2 footing (try offsets -1..1 on each axis; every cell of the footing must pass `validTreeLocation`). If none, fail. Then the whole build runs twice: once at the base, then again raised to base + `height`, with scale width 1.66 on the second pass.
- Trunk height: `height` = int(heightLimit * 0.618), capped at heightLimit - 1. The trunk is four lines of magical log (2x2), each placed as a column from base Y to base Y + height.
- Leaf nodes (`generateLeafNodeList`): the count is int(1.382 + (0.9 * heightLimit / 13)^2), at least 1, times heightLimit candidate slots. Starting at the top (Y = base + heightLimit - 4) and walking down one layer per step, each layer has `layerSize` from a circle profile (negative below 0.3 * heightLimit, so no leaves at the bottom 30 percent). Each layer tries that count of random points at radius scale_width * layerSize * (0.328 .. 1.328) at a random angle. A point is kept when the straight line to it and the line from it down to the trunk at slope 0.38 per horizontal block are clear.
- Leaf blobs (`generateLeafNode`, `genTreeLayer`): each node is a stack of 4 layers from its Y. Layer radius is 2 at the top and bottom layers and 3 in the middle two. A layer is a disc of that radius that fills only air or existing magical leaves, placing magical leaves (metadata 0).
- Branch bases (`generateLeafNodeBases`): a node whose height above base is at least 0.2 * heightLimit gets a line of magical log from the trunk to its node.
- Unverified: exact blocks used for the spider variant's trunk bases (see 1.2).

### 1.2 Greatwood spider variant (generate, `spiders` flag true)
- Places a monster spawner at base - 1 (under the trunk), set to CaveSpider.
- Spawner ring: 50 tries inside a box of x and z within 7 of the base and Y from base to base + 9; each air cell touching magical leaves or magical log becomes cobweb.
- Chest at base - 2, filled from the chest-generation hook `dungeonChest` (see part F section 4).

### 1.3 Silverwood (WorldGenSilverwoodTrees, 2 methods)
- Constructed with (flag, minimum height, random height). Biomes use (false, 7, 4), height = 7 + random(0..3), so 7 to 10. A variant uses (false, 8, 5). Requires Y >= 1 and Y + height + 1 <= 256.
- Clearance check: for Y from base to base + height + 1, the cells inside a radius that is 0 at the base, 1 in the middle, and 3 in the top two layers must be air, leaves, or replaceable. Only cells above the base Y are checked. Failure stops the build.
- Ground: the block under the base must sustain a sapling. The tree is placed only if Y < 256 - height - 1.
- Leaf crown: from Y = base + height - 5 to base + height + 3 + random(0..2), at each layer a centre at Y clamped between base + height - 3 and base + height. Cells within squared distance (10 + random(0..7)) of that centre, and which accept leaves, get magical leaves (metadata 1).
- Trunk: one magical log column (metadata 1) from base to base + height - 1, plus logs (metadata 1) on the four sides at offset 1 in x and in z. At every trunk cell the first valid roll `random(0..chance-1) == 0`, where chance starts at int(1.5 * height), places a node-bearing log (metadata 2). After such a node chance rises by height, and the next cell is a plain log. A node is created there via the node generator with the "random" flag (see part F 1.3).
- Roots: four diagonal logs at the base, plus logs at (+-2, base, 0) and (0, base, +-2) with metadata 5 and 9 (the two orientations), and logs at the base - 1 level beside them.
- Branches: on some cells (chance 1 in 3) an extra log at trunk offset (+-1, +1, +-1) for the four diagonals. Between base + height - 5 and base + height - 4 further diagonal logs and orientation-5/9 side logs, with chance 1 in 3 for the lower four.
- Flowers: only when generated as world gen (the flag is `!doBlockNotify`): a custom-flower pass (2 flowers) at the base.
- Unverified: whether metadata 5 and 9 are rendered as horizontal branch logs in the port (see the block contract for the log).

### 1.4 Big magic tree (WorldGenBigMagicTree, 15 methods)
- Used by the magical forest (`bigTree`, see part F 2.5) and the taint biome. Same skeleton as greatwood (1.1) with these constants: single-block trunk (trunk size 1, no 2x2 footing, one base column), height attenuation 0.6618, branch slope 0.381, scale width 1.0, leaf density 1.0, leaf distance limit 3 (three leaf layers per node, not four), height limit 12 + random(0..11), so 12 to 23.
- Leaf node list: same count formula and layer profile as greatwood; node base points are kept when the line checks pass.
- Leaf layers replace air and one other block class with magical leaves (metadata 0). The second class is unverified (the code names one block constant).
- Unverified: the exact per-layer radii and any branch or root pass not seen in the first 130 lines; read the remaining lines of the class before porting this tree.

### 1.5 Saplings and magical wood notes
- The big tree and the greatwood use a sapling-soil check (the block below must sustain a sapling) before building, same as silverwood (1.3).

### 1.6 Saplings and mana beans
- Sapling blocks and their growth: unverified in this slice (no class read yet).

### 1.7 Mana pod placement (WorldGenManaPods, 1 method)
- Starts at the chunk column (x, z) and scans upward from the given Y while Y < min(128, the top solid block height at that column).
- At each step, if the cell and the cell below it are both air and the mana pod block accepts placement there, it places the mana pod block with metadata 2 + random(0..4), so 2 to 6. Its tile entity runs `checkGrowth` at once. Then the scan stops. If the cell is not valid, the column moves to a random offset within (-3..3) in x and in z (two random draws each), then Y goes up one.
- The generator returns true even when no pod was placed.
- Generation count: 10 per magical forest chunk at Y 64, as stated in part F 2.7 (unverified against the caller).

### 1.8 Mana pod drops, growth stages and beans (unverified)
- Mana pod tile logic (`TileManaPod`, `checkGrowth`, growth stages by metadata, aspect and drops): not read in this slice; the metadata range 2 to 6 at placement is the only confirmed fact.
- Mana bean (`ConfigBlocks.blockManaPod` beans, see part F 2.7): unverified.

## 2. Vis network

### 2.1 Node stabilizer (TileNodeStabilizer, 5 methods)
- Tile with a counter `count` (0 to 37) and a lock. Runs on the client only (the update method checks the client world); the stabilizer's count drives a visual only.
- Each tick: if the cell directly above is the airy block (see part F 1.10 / BlockAiry) with metadata 0 or 5, and the stabilizer is not receiving redstone power, the counter rises by 1 up to 37. Otherwise it falls by 1 down to 0.
- Height limit: the check skips the top of the world (only when the cell above is inside the world height).
- Renderer: model `node_stabilizer.obj`, texture set by the renderer; no server effect.

### 2.2 Vis relay (TileVisRelay, 18 methods; extends TileVisNode, implements IWandable)
- Range: 8 blocks, `getRange` returns 8 for the relay as the vis-node source range (energised node also returns 8 and is a source).
- Attunement: a colour byte (-1 unset). Six colours from the table (`colors`): yellow 16777086, red 16727041, green 37119, orange 40960, pale 15650047, grey 5592439. The relay's orientation is a short (ForgeDirection), not the colour.
- Parent link: the relay stores an offset (px, py, pz) to its parent node; when the parent is not valid it becomes the root. Beam effects are drawn client side between the parent and the relay, with a pulse counter and a pulse colour (0.5 grey start).
- Player proximity: every 20 ticks on the server, players within 5 blocks of the relay (box grown by 5) are recorded in a shared map keyed by player id, to the nearest relay.
- Relay and amulet recharge: the amulet recharge path is not yet read in this slice (see 2.5).

### 2.3 Energised node (TileNodeEnergized, 26 methods; extends TileVisNode, implements IAspectContainer)
- Aura base: an aspect list. Entropy 20 is in the default aura base on creation (the initial aspect field).
- Node type `NORMAL` by default; a node modifier (none by default).
- Setup (`setupNode`): reduce the aura base to primal aspects, then for each aspect amount: BRIGHT x1.2, PALE x0.8, FADING x0.5 (each truncated), then the square root (truncated) of the amount. An UNSTABLE node adds random(0..4) minus 2 to each amount. Amounts below 1 are dropped.
- Each tick (server only): an UNSTABLE node has a 1 in 500 chance per tick to clear its base vis, then if the base is empty and the aura base is not empty it runs setup again. Current vis is a copy of the base each tick.
- Source: `isSource` true, range 8.
- Vis use (`consumeVis`): drains up to the requested amount from the current vis; returns the amount drained.

### 2.4 Vis drain and node range (VisNetHandler, 11 methods)
- Drain (`drainVis`): the drainer position is looked up in a cache of nearby nodes; if missing, nearby nodes are recalculated. Each node in the list is drained in order until the request is met. A visual effect is produced for each successful drain, coloured by the primal aspect index.
- Nearby nodes (`calculateNearbyNodes`): for each source in the dimension, the closest reachable node is chosen from the source and its children (children are found by a recursive walk). A node is reachable if the squared distance is not greater than the node range squared. The closest node wins.
- Visibility: `canNodeBeSeen` checks the line of sight for node linking (block check not read in this slice).

### 2.5 Still open
- TileNodeConverter, the transform of a node into an energised node and back (cost and any quality loss), BlockJar and TileJarNode (26 methods; jarring cost and quality loss), attunement colours beyond the six relay colours, and amulet recharge from a relay. Read next: TileNodeConverter and TileJarNode#addToContainer, takeFromContainer, setNodeVisBase.

## 3. Structures

### 3.1 Hilltop stones (WorldGenHilltopStones)
- Valid site: the base column must be at Y >= 85. Scan upward from the given cell to the first air cell; the air must be at most 2 blocks above the surface. The surface block must be stone, grass or dirt (the cell itself, or a flower or tall grass cell sitting on one of those), and the cell above it must be air.
- The footprint needs all five test points valid: centre, and the four corners at offset 2 (a plus-shaped set: (-2,-2), (0,0), (+2,0), (+2,+2), (0,+2)). Failure returns false with no change.
- Platform: a 7x7 square at the base Y. Edge cells (the ring of the square) and interior cells are each cosmetic solid stone (metadata 1, 50 percent) or the other solid stone block (metadata 0, 50 percent). Interior is every cell in the 7x7.
- Support: for each cell in the 7x7, down to 4 blocks under the platform (Y - 1 to Y - 4), the cell is replaced with the surface block of the biome (the block under the column) when it is air, grass, or the tall plant or flower types, and when the biome's surface block is not null.
- Pillars: on the outer ring, at alternating cells (odd offset along the edge), a cosmetic solid block (metadata 0) is stacked at Y offsets 1 to 4 above the platform. From offset 2 upward, each step has a 50 percent chance to end that pillar. A pillar that ends may get vines on each open neighbour with chance 1 in 3 (vine facing bits 8, 2, 1, 4 for the four sides), growing down up to 4 cells.
- Centre: at the centre column, offset 1 is cosmetic solid (metadata 1), offset 2 is a chest with two rolls from the dungeon chest hook (see part F section 4 loot), and offset 0 (platform level) is a mobspawner set to the wisp entity.
- Unverified: the exact condition on the column grass and flower replacement (a single conditional with mixed precedence, copied as written in the Java).

### 3.2 Eldritch ring (WorldGenEldritchRing)
- Valid site: the same surface test as hilltop (air at most 2 above, a stone, dirt, grass, sand or gravel type base, air above it) at five points: centre and the corners at offset 3. Also refused when a maze is in range (MazeHandler check for the chunk, width and height fields).
- Clearing: on the 7x7 ring cells, offsets -4..+4 in Y. Cells above the platform (offset > 0) are removed to air. Cells at or below the platform that are replaceable, not solid material, or foliage get cobweb (1 in 4) or cosmetic solid stone (metadata 1, 3 in 4).
- Ring edge: on the outer ring, alternating cells get cosmetic solid (metadata 1) at platform level and an eldritch block (metadata 3) one block above, where the cell is not on a diagonal.
- Centre (offset 0 platform, offset 1 altar): cosmetic solid (metadata 1) at platform level; eldritch block (metadata 0) at offset 1 holding an eldritch altar tile; then a column of eldritch block (metadata 1) at offset 3 and metadata 2 at offsets 4 to 7.
- Altar roll (random 0..9 per ring): 1 to 4 set the altar to spawner type 0, and place a wooden device (metadata 8) with a banner at 3 blocks out on the four sides (banner facings 8, 0, 12, 4 by side); 6 and 7 set spawner type 1; 0, 5, 8, 9 leave the altar plain.
- Unverified: the exact spawn-type meaning (the altar's spawn type names are in the altar class, not read here) and the banner facing mapping.

### 3.3 Mound (WorldGenMound, 4 methods, 2546 lines; outline and first 58 lines of the main generator)
- Site: five test points at surface Y + 9 on an 18x18 square: the origin, the three other corners, and the centre (origin + 9 on x and z). All must pass the spawn test (same shape as hilltop, using the stone, grass, dirt and gravel types).
- Layout: the main generator (lines 53 to 1559) is a list of direct block placements, written as fixed positions relative to the origin. The first block is at origin + (0, 8, 4). Materials seen: dirt (ground layer at Y+8 on the outer ring), a single cell of a second ground block row (Y+8 at z 8 to 10), grass at Y+9 around the centre, and the centre column left as air at Y+9 and Y+10 (the room). Two further block types at Y+9 form a checkered edge (not decoded further here).
- A second generator (generate2, lines 1561 to 2545) places the variant mound. Unverified: which variant is chosen and at what rate.
- Spawners, loot and the rest of the 1500 generator lines are not read; the placements repeat per Y level. Read `WorldGenMound:110-400` and the spawner and chest lines to finish.

### 3.4 Village wizard tower (ComponentWizardTower, extends Village)
- Footprint: a 5x12 tower area (x 0 to 4, z 0 to 4 in the piece box) with the average ground level set to the bounding box Y + 11 (so the tower starts 12 above ground, with the piece box rewound).
- Walls: stone bricks (type 0 of the brick block) on the four-cell ring at Y 0, 5 and 10 are planks; the room walls are plain cobblestone-style stone bricks with air inside (Y 1 to 11). Four corner pillars of stone bricks at (1 and 5) on both axes, Y 0 to 11.
- Ledges and lamp: a row of the wood-type block at x 3 from Y 1 to 9 (a ladder column), a torch block at Y 3 on the mid-column, and a wall-hung torch at (3, 5, 3).
- Chest: one chest at (2, 6, 2) with the tower chest hook `towerChestContents` (min 4 and max 9 rolls; see part F section 4).
- Top: a bookshelf (block type 2 of the shelf) at (4, 10 to 1, 3); an enchanting table at (4, 10, 3) and a cauldron-or-lectern type block at (3, 5, 3) (type is unverified from the block constant).
- Ground: foundation cells under the tower at Y -1 are stone-brick (type 0) where the ground is air; a 3-block pillar of the variant at (7, 1, 1) plus a `func_74893_a` call (villager spawn, unverified).
- Unverified: the exact mapping of the block-constant names to the port's block ids (see the block contracts for the tower).

### 3.5 Village banker house (ComponentBankerHome, extends Village)
- Box: 4 wide (x 0..3), 5 tall (Y 0..5), 5 deep (z 0..4). Air-filled room inside the box.
- Floor: stone (type 0) at Y 0 under the whole box; dirt at Y 0 inside the x 1..2, z 0..3 area.
- Walls: wood logs (block type 0 of the log block) at the corners on the full height, planks on the wall faces; the roof is at Y 4 (logs) when the house is normal, or Y 5 (logs) when `isTallHouse` is set. The roof is a set of 10 log cells on the ring plus planks (2 wide) at the front and back.
- Furniture: two wood-type blocks (the 'chest-like' type 0 at (0,2,2) and (3,2,2)) and, when `tablePosition` is above 0, a table pair at (tablePosition, 1, 3) and (tablePosition, 2, 3). Table position is random per house (from the piece NBT).
- Entrance: the door cell (1, 1, 0) and (1, 2, 0) cleared to air; a door block is placed at (1, 1, 0) (the door type constant is unverified); a torch-like block at (1, 0, -1) when the cell under is solid.
- Villager trade: the banker villager is registered through the village manager (see part F 2.7); the trade table is not read in this slice.

### 3.6 Still open
- Mound generate2 and spawner and loot lines, totem body (ThaumcraftWorldGenerator), and villager trades for the banker (VillageBankerManager). Read next.

## 4. Loot tables (unverified; to be read)
- Urns, crates, loot bags by rarity, chest additions. Not read in this slice.

## 5. Potions (unverified; to be read)
- Every custom effect with name, colour, tick interval and numbers, and the config defaults that part F marks unverified (biome ids excepted). Not read in this slice.

## 4. Loot

### 4.1 Loot generation (Utils.generateLoot, rarity 0 common, 1 uncommon, 2 rare)
- With rarity above 0 and a roll below 0.025 times rarity (so 2.5 percent at rarity 1, 5 percent at rarity 2), the result is a gear item from the gear helper; if that returns nothing it recurses once more.
- Otherwise a weighted random pick from the loot table for the rarity: `lootBagUncommon` for 1, `lootBagRare` for 2, `lootBagCommon` for anything else. The table contents are not read in this slice (unverified).
- If the item is the enchanted book item, it gets enchantments at level 5 + rarity x 0.75 x random(0..17) (truncated).
- Returns a copy of the stack.

### 4.2 Loot bag use
- Items: see part F section 4 (stack size 16, meta 0 to 2). The bag roll count (8 plus random 0 to 4) and the sound are in part F; this slice confirms the call to generateLoot per roll.

### 4.3 Dungeon chest hook
- Used by greatwood spider variant (1.2), hilltop stones (3.1) and eldritch altar rooms; the hook name is `dungeonChest` and its contents are vanilla-style weighted rolls supplied by the Thaumcraft chest-content table (not read here).
- Wizard tower chest uses the hook `towerChestContents` with min 4 and max 9 rolls (3.4).

### 4.4 Still open
- Urns, crates, loot-bag weighted tables (`lootBagCommon`, `lootBagUncommon`, `lootBagRare`), and chest additions for the loot blocks: not read in this slice.

## 5. Potions

- Flux taint (PotionFluxTaint): the constructor sets the icon to (0, 0) in this class's own call; the icon index in part F (3, 1) and the 40 >> amplifier schedule are unverified against this constructor (only the constructor was read).
- Vis exhaust (PotionVisExhaust, 5 methods): class exists; numbers not read.
- Infectious vis exhaust, blurred, thaumarhia, unnatural hunger, sun scorned, warp ward, death gaze: class names from part F only; numbers not read.
- Config defaults (Config, 10 methods, class at Config.java:71-884): not read in this slice, so part F section 5 stays unverified.

## 6. Oddities and bugs
- Greatwood's footing search uses the first valid of nine offsets, so it may shift the trunk one block, which the spec above keeps.
- Mana pod generator returns true even when no pod was placed (the loop only breaks on a successful placement).
- Vis relay range: the relay's getRange body was not read (outline only); treat 8 as unverified for the relay, confirmed only for the energised node.
- Hilltop stones and eldritch ring use the same surface test, which tests air above only from the base cell; the port should keep one shared helper.
