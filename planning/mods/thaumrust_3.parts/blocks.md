The blocks without a block entity of their own, and the owned ones (warded stone and glass). None has a GUI, takes or gives energy, items or fluids, or has a gauge. Every sprite is an index on `ss_core.png` or `ss_world.png`, as named. Vanilla blocks below are read from obfuscated 1.4.7 ids; the contract writers confirm them.

### Cinnabar Ore and Amber Bearing Stone

`BlockCustomOre` meta 0 and 7 (`ss_world.png` 16 and 19 on every side). Hardness 1.5, resistance 5, stone; both need an iron pickaxe (`setBlockHarvestLevel` 2).
- Cinnabar drops itself.
- Amber Bearing Stone drops 1 amber, with fortune 1 to 1 + level. Silk touch gives the block.

### Infused stones

`BlockCustomOre` meta 1-6: air, fire, water, earth, vis, dull. Hardness 1.5, resistance 5, any pickaxe.
- Looks: `ss_world.png` 17 on every side with 22 over it, tinted by `BlockCustomOreItem.colors` (air ffff7e, fire ff3c01, water 0090ff, earth 00a000, vis aa32fc, dull b0b0bc), the overlay at brightness 160. Hitting any but dull gives sparkles in its colour.
- Drops 1 or 2 shards of its own kind (dull: dull shards), up to 2 + level with fortune; never the block, silk touch does nothing. Xp 3 to 7, more with fortune.
- On a random tick, 1 in 500, it looks at the aura nodes in range, in order:
  - an element stone gives 10 vis to the first node at least 10 below its base level and turns dull;
  - else, 1 in 50, if a node is 100 or more above its base, the first plain stone touching it becomes the same infused stone, for 50 vis;
  - a dull stone takes 10 vis from the first node at least 10 above its base and gains an element: that of an infused stone touching it (air first, then fire, water, earth, vis), else 1 in 3 the biome's element, else one of five at random.

**Corrected from the Java (2026-12-27):** In range means within the node's full base level in blocks, not base / 4 (AuraManager#getAurasWithin:216-253).

### Magical saplings

`BlockCustomPlant` meta 0 and 1, `ss_world.png` 64 and 65, crossed planes, outline 0.8 wide and 0.8 high, breaks at once, drops itself.
- Soil: grass, dirt or farmland. It drops when the soil goes or when light is under 8 with no sky.
- Growth on a random tick with light 9 or more above: greatwood 1 in 25, silverwood 1 in 50. If the tree does not fit, the sapling stays. A grown greatwood is never a spider tree.
- Silverwood also costs vis: value 50-99, the closest node pays 1.5 times that; without a node that can pay it does not grow. The tree gets a new pure node of level value, one block above the sapling's place.
- Bone meal does nothing in this class. The elemental hoe grows them at once (`ItemElementalHoe:57-72`, 20 and 150 durability): `growGreatTree` and `growSilverTree` are shared functions.
- The silverwood sapling gives light 7, the greatwood none.

**Corrected from the Java (2026-12-27, second round):** The vis for a silverwood comes from all serving nodes together, nearest first, all or nothing (AuraManager:302-318): use the shared draw.

### Shimmerleaf and Cinderpearl

`BlockCustomPlant` meta 2 and 3, `ss_world.png` 66 and 67, shape and light rules as the saplings, light 7.
- Shimmerleaf stands on grass, dirt or farmland; Cinderpearl also on sand.
- Broken by hand: 1 quicksilver, or 1 blaze powder; with fortune 1 to 1 + level. Shears give the plant itself.
- Looks: pale blue-green wisps, 1 display tick in 3; smoke and flame, 1 in 2.

**Corrected from the Java (2026-12-27):** Besides the soil they need a light of 8 or open sky to stay (BlockCustomPlant:47-50).

**Corrected from the Java (2026-12-27, third round):** Decided: a player can plant cinderpearl on sand.

### Magical logs

`BlockMagicalLog`: greatwood (side 96, ends 97) and silverwood (98, 99) on `ss_world.png`. Hardness 2.5, wood, drops itself, lies along the axis of the face it is placed on (`BlockMagicalLog:51-69`).
- Both keep leaves alive and count as wood; silverwood gives light 7.
- Fuel: a greatwood log burns 400 ticks, a silverwood log does not (`Thaumcraft#getBurnTime` names meta 0 only). No burn properties are set, so fire does not spread to logs or leaves.

**Corrected from the Java (2026-12-27, third round):** Decided: both logs burn for 300, as any wooden block did in 1.4.7; the handler's 400 / none (Thaumcraft#getBurnTime:114-120) was never reached for a block of wood material (BlockMagicalLog:13).

### Magical leaves

`BlockMagicalLeaves`: greatwood 80, silverwood 82 on `ss_world.png` (81 and 83 are the opaque fast-graphics ones). Hardness 0.2, light opacity 1.
- Greatwood takes the biome's foliage colour; silverwood is always 8899aa, gives light 7 and sparkles, 1 display tick in 10.
- They decay when no log is within 4 blocks through leaves. Leaves placed by the player follow the same rule.
- Broken or decayed: a greatwood sapling 1 in 300, a silverwood sapling 1 in 500, fortune does not help. Shears give the leaves.

**Corrected from the Java (2026-12-27, second round):** Leaves placed by hand never decay (BlockMagicalLeavesItem:23-25 sets the bit that BlockMagicalLeaves:97 skips). Grown ones are checked only after a log or leaf nearby is broken (:249-251).

### Tallow candles

`BlockCandle`, 16 colours, `BlockMarkerItem.colors`. Hardness 0.1, light 14, drops itself.
- Outline 6,0,6 to 10,8,10 pixels, no collision. Stands only on a block with a solid top and drops when that goes.
- Looks: the body is `ss_core.png` 67 in the candle's colour, with 1 to 5 small drips around its foot chosen from the position; the wick is 66, uncoloured, 0.475-0.525 wide, from 0.5 to 0.625 high. Smoke and flame at 0.7 high on each display tick.

**Corrected from the Java (2026-12-27):** No collision, hardness 0.1; smoke and flame at y + 0.7; 1 to 5 drips and an uncoloured wick, sprite 66 (BlockCandle, BlockCandleRenderer).

### Arcane Wood Block

`BlockWooden`, `ss_core.png` 68 on every side. Hardness 2, resistance 10, wood, drops itself, counts for a beacon's base.

### Warded stones

`BlockWarded` with `TileOwned`, 16 colours, `ss_core.png` 96 on every side tinted by `BlockWardedItem.colors` (dye order, black 0 to white 15). All are named "Warded Stone Block" with the colour as a tooltip line. Rules in "Owned blocks"; keys have no use on them.
- With `wardedStone` on: unbreakable, resistance 999, no drops, pistons cannot push it. Whatever removes it other than a creative player or its owner's wand is undone on the next world tick, with its owner (`WorldTicker:78-98`, `WorldTicker#addBlockToRestore`).
- The owner's casting wand takes it back as an item.
- With it off: hardness 10, drops itself, any wand takes it, not in the creative tab.

### Warded Glass

`BlockCosmeticOpaque` meta 2 with `TileOwned`. As warded stone, but hardness 5 with the switch off, and no drop when broken even then: only a wand gives it back.
- Looks: `ss_world.png` 34, see-through, with a frame strip 3 pixels wide from sprite 50 along each edge where the block beside it is not warded glass, so a wall of it has one frame round the outside (`BlockCosmeticOpaqueRenderer:31-76`).

### Amber Block and Amber Bricks

`BlockCosmeticOpaque` meta 0 and 1, `ss_world.png` 32 and 33 on every side, see-through, light opacity 3. Hardness 1.5, resistance 5, stone, solid on every side, drops itself.

### Obsidian Totem and Obsidian Tile

`BlockCosmeticSolid` meta 0 and 1, hardness 35, resistance 999, stone, drops itself. Tile: `ss_world.png` 41 on every side. The totem has 41 on top and bottom; its sides (`BlockCosmeticSolid:40-51`):
- another totem above it: 46;
- none above but one below: a carving, 42 + |(side + x%4 + y%4 + z%4) % 4|, sides 2-5 being north, south, west, east, so each side differs and it changes with the position;
- alone: 47.
The node magnet's pillars are made of these (`TileCrystalCore`), which accepts either meta.

### Flux Goo

`BlockFluxGoo`, 1 to 8 layers (meta 0-7), `ss_world.png` 15, see-through. Hardness 5, resistance 10, the "gore" step sound, light 4, drops nothing, not in the creative tab, no display name in the registry classes, on the portable hole's blacklist.
- No collision. Anything in it has its speed multiplied by 1 - 0.1 x meta each tick, and its fall distance too: meta 7 leaves 0.3.
- Ticks 5 ticks after it is placed or a block beside it changes, and on random ticks. Falling: over air, fire, water, lava or goo with fewer than 8 layers it drops one layer as a falling flux goo entity ("Falling flux goo"); where the chunks around are not loaded the whole block moves down at once.
- Spreading: with 2 or more layers it picks one of the four sides and would move one layer there, if `BlockFluxGoo#b` allows the cell. That method always returns false, so goo never spreads sideways, and a falling layer that lands on bare ground is lost. The port does the same.
- Looks: a surface like a fluid's, each corner as high as the highest of the four cells round it, (meta + 1) / 8, full where goo lies above.
- Nothing in the mod places it: spilled crucibles and flux events do not use this block. Creative only.

**Corrected from the Java (2026-12-27):** The block's state property is `layers`, 1 to 8.
