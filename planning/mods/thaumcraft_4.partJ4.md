# Thaumcraft 4.2.3.5 (1.7.10) outline, part J4

Scope: the rest of part J2's open list (infernal/arcane furnace, pure and death fluids and buckets, cosmetic blocks, wood and plants, airy and table kinds, warded body, lifter, hole, hand mirror). Behaviour is written in our own words. Section numbers follow J2's list.

## 1. Arcane (infernal) furnace

### Structure (the build check, from the wand's fit routine)
- A 3 by 3 by 3 cube whose minimum corner is the clicked position (x, y, z); y is the bottom layer. Layers, bottom up:
  - Bottom (y): nether brick at the four corners, obsidian everywhere else, including the centre.
  - Middle (y+1): nether brick at the corners, obsidian on the four edges, lava in the centre. Exactly one edge cell may be iron bars instead of obsidian (corners and the centre never accept bars).
  - Top (y+2): nether brick at the corners, obsidian on the edges, centre empty (air). This opening is where items are dropped in.
- The check fails if any cell differs or there is no bars cell. Air is accepted only where the blueprint wants air.
- Creating it (the wand's replace step): every non-air cell of the 27 becomes the furnace block with a role metadata:
  - Lava (and flowing lava) becomes metadata 0. Only the middle centre is lava, so it is the core.
  - Iron bars become metadata 10 (the front marker).
  - All other cells get metadata 1 to 9, numbered in order (bottom layer first, row by row). Their drop is decided by parity (see drops).
  - Air cells stay air. Each replaced cell gets a block update; a place sound plays at the centre. The routine's success flag is never set, so it always reports false (callers do not use it).
- Facing: the core checks its four horizontal neighbours; a metadata-10 furnace cell on one side sets the front to that side. If none is found, the front defaults to the positive-z side.

### Blocks (BlockArcaneFurnace, a container block, 27 icons)
- Tiles: metadata 0 holds the furnace tile (the core). Metadata 2, 4, 5, 6 and 8 hold the nozzle tile. Every other metadata holds no tile.
- Neighbour rule, core only: when a neighbour of the core changes, if any of the 26 surrounding cells (the 3 by 3 by 3 minus the core) is not this block, the whole structure is restored to its original blocks (core to lava, the rest to obsidian, nether brick or iron bars by metadata) and the core is removed. Other cells ignore neighbour changes except through the base class.
- Breaking the core restores the whole structure (same restore).
- Drops by metadata: 0 drops nothing; 10 drops iron bars; odd metadata except 5 drops nether brick; all others (even, and 5) drop obsidian.
- Opacity: not opaque, not a normal cube. Side solidity: every cell is solid on a side except the core (metadata 0 is never side solid).
- Random display, core only: when the cell above the core is air and not a full block, 3 large-smoke particles per random tick, from the core's top (x 0 to 1, y 1 to 1.5, z 0 to 1).
- Entity contact, core only: a small push (0.0001 per tick) towards the core's centre when the entity is off-centre; items are lifted slowly (0.025 per tick up) and, when an item lies on the core, it is passed to the furnace's addition routine and removed from the world if accepted. Living entities that are not fire-immune take 3 damage and are set on fire for 10 seconds.
- Block event 1 (on the core) plays a sparkle with an orange colour (16736256) and 5 particles on the client; other events go to the base class.

### Tile, core only (TileArcaneFurnace)
- Inventory: 32 slots, each up to 64. Saved: the slot list (each slot with its index) and "CookTime" as a short. Cook maximum, speed counter and facing are not saved; they are rebuilt (facing from the neighbours, speed from the nozzle or vis).
- Fields: cook timer (0 at start), cook maximum (0 at start, set on first cycle), speed counter (the boost left, in ticks), facing (sentinel -5 until first tick, then the front as x/z steps).
- Per server tick:
  1. Compute facing once if still the sentinel.
  2. If the cook timer is above 0, it counts down and this tick counts as cooking. While cooking and the speed counter is above 0, the speed counter also counts down.
  3. If the speed counter is 0 or less, it tries to draw 5 fire vis from the vis network at the core. The drawn amount becomes the new speed counter (the amount returned is unverified). This is attempted every tick while the counter is 0, including when idle.
  4. If the cook maximum is 0, set it from the cook-time formula.
  5. Clamp the timer to the maximum.
  6. If the timer reached 0 on a cooking tick: the first slot whose item has a smelting result ejects the result (see ejection), sends block event 3 (client plays lava-pop sounds and 5 lava particles, per the client path), and removes one item from that slot. Only one item finishes per cycle.
  7. If the timer is 0 and no cooking happened: the first slot holding a smeltable item starts a cycle; the maximum and the timer are both set to the cook-time formula.
- Cook time: 140 ticks (7 seconds) normally, 80 ticks while the speed counter is above 0. Each usable bellows subtracts 20 ticks; bellows count is capped at 3. Range 20 to 140 ticks.
- Bellows: each horizontal side (not up) is checked at two blocks out from the core. A bellows tile whose orientation points back at the core and that is not receiving redstone power counts as one. (The bellows tile body is not read in this part.)
- Insertion (called by the core's contact rule): for each slot in order, a stack of the same item merges if the sum does not exceed the item's max stack; otherwise the first empty slot takes it. If the new stack has no smelting result, that slot is destroyed at once (the item is voided). Returns true when placed, so the item entity is removed; false only when no slot is free. Non-smeltable items are therefore consumed and voided, not rejected (oddity).
- Ejection (each finished cycle): the result spawns as an item entity at the top-front: x = core + 0.5 + 1.2 times the front's x step, z likewise, y = core + 0.4, with horizontal speed 0.13 along a non-zero front axis (random ±0.03 along the other). Bonus: if the smelting-bonus registry gives an extra stack for the input, with no bellows, it gains +1 with chance 1 in 4; with bellows, each bellows adds +1 with chance 0.44. A bonus stack above 0 spawns as its own item entity the same way. The smelting experience value (the vanilla per-item XP) is spawned as XP orbs (split into orbs by the standard orb size rule), at the same point.
- Smelting: the standard vanilla smelting table; any input with a result is accepted. No extra recipe list.
- Client lid/fx: block event 3 plays 5 lava-pop sounds and 5 lava particles per event.

### Nozzle (TileArcaneFurnaceNozzle, essentia transport end)
- On the first tick, it finds the adjacent furnace core in the six directions and stores that direction as its facing (it attaches to the core, not the tube network).
- Each server tick, while the core's speed counter is below 60, every 5th tick it takes 1 fire essentia from the tube network on its facing (the tube must allow output and have suction above the nozzle's suction). A successful take adds 600 ticks to the core's speed counter. The nozzle is the intended speed source; the vis draw is a fallback.
- Implements essentia transport: connectable, can input and output on faces, reports suction of 0 minimum and the type/amount rules in the transport interface (interface details not read here).

## Oddities and bugs (section 1, furnace)
- The core prefetches 5 fire vis every idle tick until it succeeds, so an idle furnace drains the vis network. Recommendation for the port: prefetch only while a cook cycle is active.
- Non-smeltable items touching the core are voided, not rejected. Recommendation: reject non-smeltable items so they stay on the ground (no silent loss).
- The replace routine always reports false. Recommendation: return success from the port's create action.
- A boost that ends mid-cycle keeps the old cycle length (it is only re-read at cycle start). Recommendation: keep it and document.
- Drop parity (odd except 5) is an arbitrary rule. Recommendation: keep it as a data table per metadata.
- Unverified: the vis draw's returned amount, the bellows tile body, the transport interface's exact suction values.


## 2. Pure and death fluids, and their buckets

### Common
- Both fluids are fluid blocks from the shared fluid table: pure luminosity 10, viscosity 1000, rarity rare, not gaseous; death luminosity 8, viscosity 1500, rarity rare, not gaseous. Flow is the standard fluid flow (the pure fluid is a source-and-flow block of the classic kind; the death fluid is a finite-quanta fluid with a set quanta per block, which the flow code reads from its quanta count).
- Both use two icons per fluid (still and flowing), registered in the block icon pass.

### BlockFluidPure (pure fluid)
- Entity contact, server only, a source block only (a non-source cell does nothing): an entity that is a player and does not already have the warp-ward effect gets the warp-ward effect for min(32000, 200000 / d) ticks, where d is the square root of the player's permanent warp value (d at least 1; 200000 if no warp). The source block is then removed (the fluid is consumed).
- Ambient effect (client): a white bubble per random tick at the cell (height scaled by the quanta: 0.125 times (8 minus metadata)), size 0.25; and a lava-pop sound at 1 in 25 chance per random tick.
- Flow and flow height: the standard fluid flow; no extra rules.

### BlockFluidDeath (death fluid)
- Entity contact, server only: any living entity takes a "dissolve" damage of (metadata plus 1) per contact tick (metadata 0 gives 1 damage, metadata 7 gives 8). The damage type is the mod's own dissolve source (not vanilla).
- Quanta: its per-block quanta equals the fluid's quanta setting (read from the block, not the fluid table here).
- Ambient effect (client): a slimy bubble per random tick, height 0.1 plus 0.225 times metadata, colour near purple-green (0.3 to 0.2 red, 0.4 to 0.5 blue), size about 0.8; and a lava-pop sound at 1 in 50 chance.

### ItemBucketPure and ItemBucketDeath (buckets)
- Both are plain items with a creative tab entry (the Thaumcraft tab), max stack size 1, no sub-types, and a single icon from "thaumcraft:bucket_pure" and "thaumcraft:bucket_death" respectively. Icon names are the texture file names.
- Use (right-click): ray-trace the player's aim (the block hit, not fluids). The cell adjacent to the hit face is the target (face down moves to the cell below, face up above, and so on for the four sides). The player must be allowed to build there (the protection check). If the target cell is replaceable or air (not a solid), the fluid block is placed there.
- The placed block is the matching fluid block (pure bucket: pure fluid; death bucket: death fluid). The exact place call is UNVERIFIED (the tail of the place routine, after the replaceable check, was not read).
- On success, the item becomes an empty bucket (the vanilla empty bucket), unless the player is in creative mode (then the bucket stays).
- Crafting and where the buckets are made: not read in this part (recipe and research are in the recipe pass, not this slice). UNVERIFIED here.

### Oddities and bugs (section 2)
- The pure fluid's warp ward is granted by contact and the source is removed on each contact, so the fluid is one-use per player-contact. Recommendation for the port: keep the one-use rule (it is the design) and make the source removal happen once per contact, not per tick.
- The death fluid's damage scales with the flow metadata, so a thin flow hurts less than a source block. Recommendation: keep the scale (it is the design) and document the 1 to 8 range.
- Buckets do not check the target's fluid type before placing over a fluid; placing a bucket into a fluid of another type replaces it. Recommendation: block placing over a different fluid.
- Unverified: the exact place call in the bucket (tail of the place routine), recipes for the buckets, and the fluid's flow speed.


## 3. Cosmetic solid, opaque, stairs, slabs, wood, leaves, plants

### BlockCosmeticSolid (solid cosmetic, metadata 0 to 15)
- Look by metadata (the icon group; the sides use the same icon unless the side function says otherwise):
  - 0, 1, 8: "obsidian tile" (plain dark tile). Creative list has 0 and 1 only from this group; 8 is hidden and shares the look of 1 in pickup (pick-block returns 1).
  - 2: travel paving stone. 3: warding paving stone. 10 is pick-block 9 (see below).
  - 4: thaumium block (metal). 5: tallow block (side) with tallow top. 6: pedestal top. 7: arcane stone.
  - 9 and 10: golem stone pair (top, side, and an active top for 10). Metadata 9 is the idle form and 10 the "powered" form.
  - 11 and 13: "es" block (es_1 face). 12: "er" block (er_1 face). 14: crust. 15: es_p on the side faces, er/es_1 on top and bottom.
  - Creative list (in order): 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 14, 15 (hidden: 10 and 13 are not listed).
- Totem: the obsidian totem pieces (base, four totem sections, shaded base) are icons 1 to 6; they are not picked by the item-side table above, so the side function is what places them (side mapping read in the side function, not in this part; UNVERIFIED which metadata gets which piece).
- Warding paving stone (metadata 3): when powered by redstone, two blue rune particles per random tick (rune colour near 0.2 to 0.6 red, 0 to 0.3 green, 0.8 to 1 blue, 20 frames) at the stone's top. When not powered and the cell above is not a warding air block and the cell above is not solid for the next cell, orange (red) runes appear, three per random tick, at an upper height. Otherwise, a non-player living entity inside its 1-block reach (plus 1) gets a purple-blue rune column at its height. Client-side particles only.
- Golem stone pair (9 and 10): a neighbour change on 9 with redstone power switches it to 10; 10 without power switches back to 9. Both use the same block update (no tile).
- Travel paving stone (metadata 2): look only in this part; the travel behaviour (teleport) is not in this class.
- Stairs and slabs: BlockCosmeticStairs and the slab classes were not read in this pass. UNVERIFIED (shape and orientation for the stair and slab variants).
- Pick-block mapping: metadata 8 gives 1; metadata 10 gives 9; others the same.

### BlockCosmeticOpaque (opaque cosmetic, container, 3 icons)
- Metadata-to-look: three icons, the opaque variant of the cosmetic family. Full icon set and side mapping not read in this pass (side function is long). UNVERIFIED.
- Light opacity is read from its own function (opacity value not read). The block has a tile (container with a tile per the create-tile routine; tile body not read).
- UNVERIFIED: which metadata is the warded-glass look and which is the plain look (the J2 note's 47-icon count was for the glass variant of a different block).

### BlockMagicalLog (eldritch-style logs, rotated pillar, 4 wood types)
- Wood types: a list of wood types; each has side and top icons (the icon name is the type name plus "side" or "top"). Metadata low bits select the wood type (up to 4 types in the icon loop; exact name list not read here).
- Metadata bit 2 (value 2) gives light 7 (about 7 of 15 light), so a log with that bit glows. The light check in the code returns 7 for the bit and the else branch is equivalent.
- Creative list: one entry per wood type (the list function not expanded here).
- Pillar rotation keeps the rotated-pillar base behaviour (axis in metadata high bits).
- Item form: BlockMagicalLogItem (the item is the same block; not read further).

### BlockMagicalLeaves (greatwood and silverwood leaves)
- Two types: metadata bit 1 (value 1) selects silverwood (1) or greatwood (0). Icons: greatwood leaves and greatwood "slow" (the fast-graphics variant) for type 0; silverwood leaves and silverwood "slow" for type 1; the "slow" icon is used when the leaves are not opaque (the fancy/fast graphics switch).
- Creative list: metadata 0 (greatwood) and 1 (silverwood).
- Light: its light value function (not expanded) gives the leaves their glow; UNVERIFIED value.
- Decay (server, random tick): leaves flagged for decay (bit 8 set, bit 4 clear) run a distance scan of log-type blocks within a 4-block radius (a 9 by 9 by 9 box). Leaves within 4 steps of a log keep (their flag is cleared); leaves with no log in reach are removed through the leaves-removal routine (drop of a sapling-type item is not in this path). Leaves with a log in reach just clear the flag.
- Drops: no block drop (item for metadata 0 and 1 is air; the base drops with a chance of 0 are not used). Shears: the class implements shearable, so shears give the leaves (the shearing drop is from the base class, not read).
- Harvest: the harvest hook is the base one. The leaves are removed with no item. UNVERIFIED whether the shear drop is the leaves block itself.

### BlockCustomPlant (saplings, shimmerleaf, cinderpearl, purifier, manashroom)
- Metadata to look:
  - 0: greatwood sapling. 1: silverwood sapling.
  - 2: shimmerleaf. 3: cinderpearl. 4: purifier seed (the purifier has leaves and stalk icons, not in the behaviour set read). 5: manashroom (the "bloom" and "vishroom" names are not in this block; the mushroom here is the manashroom).
- Growth (server, random tick, only when the cell above has light at least 9):
  - Greatwood sapling (0): 1 in 25 per random tick, turns into a greatwood tree (the generator runs; on failure the sapling returns).
  - Silverwood sapling (1): 1 in 50 per random tick, turns into a silverwood tree of 7 by 5 size (on failure the sapling returns).
- Drops: each plant drops itself (metadata kept), and the plant is a bush (breaks on bad ground).
- Effects:
  - Manashroom (5): on contact with a living entity, it gives confusion (nausea) for 200 ticks, level 0.
  - Shimmerleaf (2): client, 1 in 3 per random tick, a light-blue wisp (colour about 0.3 to 0.6 red, 0.7 to 1 green, 0.7 to 1 blue; size 0.2) from a small spread around the cell centre.
  - Cinderpearl (3): client, 1 in 2 per random tick, a smoke and a flame particle at the cell's centre.
  - Manashroom (5): client, 1 in 3 per random tick, a violet wisp (0.5, 0.3, 0.8) with shrink and light gravity (0.015) rising from the cell.
- Purifier seed (4): no behaviour in the read range. UNVERIFIED.

### Oddities and bugs (section 3)
- The leaves' decay scan creates a 32-cube scratch array on each decay tick (allocated once per block instance, then reused). Recommendation: keep the scan but size it to the radius (9 by 9 by 9) and allocate once.
- Cosmetic solid's golem stone pair flips with a block update on every neighbour change, so one redstone pulse can toggle it twice. Recommendation: keep it, and debounce in the port by checking the power state only.
- The plant's growth check reads light above only, not the sapling's own light. Recommendation: keep it (the design), and document.
- Unverified in this pass: the totem side mapping, the stairs and slab shapes, the opaque cosmetic icon set, the purifier behaviour, the leaves light value, and the log wood-type list.


## 4. Airy kinds, tables, warded body, lifter tile, hole, hand mirror

### BlockAiry (airy kinds by metadata, one blank icon for all sides)
- Metadata kinds, from the light, collision and tile rules:
  - 0: node host (tile: node). Light 8. Used as the node's air cell.
  - 1: nitor (tile: nitor, the light block). Light 15.
  - 2, 3: light 15, no tile. Names not in this pass (UNVERIFIED; the ward air used by the warding stone is kind 3 in J2's note, and the light is 15 here).
  - 4: warding air (tile: warding stone fence). Light 0. Non-player living entities collide with it (a full cube) only while the warding stone's redstone power is off (the stone is looked up 1 or 2 blocks below; if the warding stone there is powered, the cell is open). Its can-replace-by-leaves answer was not read (UNVERIFIED).
  - 5: energized node (tile: energized node). Light 8.
  - 10, 11: light 8, no tile. Kind 10 shows a cyan-white spark (colour 0.65 to 0.75 red, full green and blue, size 0.8) on the client; kind 11 is the same light without the cyan colour.
  - 12: invisible full cube, light 0, collision for all entities (a barrier). Used as a blocking cell.
  - 6 to 9, 13 to 15: no light, no tile (the base class).
- Client particles: for the node and nitor-like kinds, a rune spark per random tick at a random point in the cell (height about 0.15 plus half a cell height), colour purple-blue (0.3 to 0.2 red, 0 green, 0.5 to 0.7 blue); with a 1 in 50 chance a jacob's sound plays at the cell (volume 0.5, pitch about 1.0 plus a small random spread).
- Not opaque; the warding rule on kind 4 is the only replace or block rule read here.
- UNVERIFIED: the names of kinds 2, 3, 10, 11 and the energized node's visuals.

### BlockTable (table family, one wood icon, a quill icon for the research desk)
- Metadata kinds and tiles:
  - 0 and 1: plain table (tile: the table tile, no GUI). Right-click does nothing (it returns without opening, and the same happens when sneaking).
  - 2 to 5: research table (tile: research table). Right-click opens the research GUI (id 10). If the table is not a research table, the four horizontal neighbours are checked; a research table found there opens its GUI instead.
  - 6 to 13: table tile (plain, no GUI).
  - 14: deconstruction table (tile: deconstruction table). Right-click opens GUI id 8.
  - 15: arcane workbench (tile: arcane workbench). Right-click opens GUI id 13.
- Placement: the metadata is set from the player's yaw as a quarter turn: 0 for facing 0 and 2, 1 for facing 1 and 3 (metadata below 14 only).
- Creative list: 0 (plain table), 14 (deconstruction table), 15 (arcane workbench).
- Solidity: solid on every side; opaque: no (not a full opaque cube).
- UNVERIFIED: the table tile's contents (6 to 13 variants), the exact GUI slot layouts (ids 8, 10, 13), and the neighbour-search order.

### BlockWarded (warded block, a container that stands in for a stored block)
- Tile: the warded tile holds one real block (a block and its metadata). The warded block reports that stored block for its bounds and render; if no tile or the tile is gone, it reports stone, and it counts a small internal counter so the stone fallback is used on every sixth lookup.
- Look: one blank icon and a rune-border icon (the border is drawn over the stored block in the renderer).
- Drops: none (the drop returns air).
- Rules: not a full opaque cube. Creature spawn, leaf replacement and entity destruction are answered by three small routines whose return values were not read (UNVERIFIED; do not assume they block).
- UNVERIFIED: the warded tile body (its save fields and how the stored block and metadata are set), and the exact render of the rune border.

### TileLifter (the lifter's tile; confirms the earlier partJ2 notes)
- Clock: a counter that rises each server tick. Every 100 ticks, or when a redstone update flags it, the lifter recomputes its reach.
- Reach: a max of 10 blocks, plus 10 for each stacked lifter below it that is not powered (the scan walks down while the cell is a lifter and not powered). The reach upward counts the non-solid cells above, up to that max; the first solid cell stops it.
- Push (each tick, only when the reach is above 0 and the lifter is not powered): every item entity, every living entity, and every horse in the column above (height 1 to 1 plus reach) is affected. If the player is sneaking, a downward speed is multiplied by 0.9 (slowed fall); otherwise, the upward speed grows by 0.1 per tick up to 0.35. The entity's fall distance is reset to 0.
- Redstone: "powered" means the lifter cell or the cell above it is receiving redstone power. Powered stops the push and the reach update uses the powered state.
- Speed and height: the push speed is the 0.1 per tick growth to a 0.35 cap; the height is the reach computed above.
- UNVERIFIED: the exact non-solid test in the reach scan (the cell test is a shortened call in this read).

### BlockHole and TileHole
- Read in J2 (not repeated here). J2's notes stand: a hole spreads a 3 by 3 ring, lasts 120 ticks, restores the old block, and cannot be broken by players.

### ItemHandMirror (hand mirror: link, open, transport)
- Link: right-click on a mirror block (the mirror tile) with the hand mirror stores the link on the stack: linkX, linkY, linkZ, linkDim and the dimension name. Client: a swing; server: a jar sound (pitch 2.0), a chat line "linked", and the inventory is refreshed. The mirror block itself is not changed.
- Use in air: if the stack has a link, the server checks the target tile. If it is missing or not a mirror, the link is cleared, a zap sound plays (pitch 0.8), and a chat error is shown. If it is valid, the mirror GUI (id 16) opens for the player.
- Transport (static): given a mirror stack with a valid link and an item stack, the item is spawned as an item entity at the target mirror, 0.3 blocks in front of the mirror's facing (the facing is the target mirror's metadata direction), with a velocity of 0.15 along that facing and a pickup delay of 20 ticks. The source plays an endermen portal sound (volume 0.1, pitch 1.0); the target mirror receives block event 1 (its animation). Returns true when the item is sent. If the target is gone, the link is cleared, a zap sound plays, and the error chat line is shown (returns false).
- Slots: the mirror GUI (id 16) is the hand mirror's container. Its slot count and positions are not read in this pass. UNVERIFIED.

### Oddities and bugs (section 4)
- The lifter's reach scan keeps stacking +10 for every powered-free lifter below, so a long column of lifters reaches very high in one update. Recommendation: keep the rule and cap the stack at the number of lifters actually placed.
- The hand mirror clears a link on a single failed lookup (when the target chunk is not loaded, the link is lost). Recommendation: check the chunk is loaded before clearing, and keep the link if it is only unloaded.
- The warded block reports stone every sixth lookup as a fallback, so its shape flickers on lookups if the tile is missing. Recommendation: return the stored block or air only, with no counter.
- Airy kind 4 relies on a warding stone 1 or 2 blocks below; if the stone is removed the barrier stays until its next check. Recommendation: clear the barrier on neighbour change.
- Unverified in this pass: airy kinds 2, 3, 10, 11 and the energized node's visuals, table tile variants 6 to 13, the warded tile body, the lifter's non-solid test, and the hand mirror's slot layout.

