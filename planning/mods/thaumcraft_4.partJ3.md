# Thaumcraft 4.2.3.5 outline, part J3 (non-device blocks, open device items)

Source: assets/decompiled/Thaumcraft-1.7.10-4.2.3.5 (Java 1.7.10). Clean-room: behaviour in plain words; no Java identifiers copied.
Continues planning/mods/thaumcraft_4.partJ1.md (section 1d and section 2 gaps).
Conventions: hardness and resistance are the constructor values (resistance = the value set by the call that sets resistance; the engine default is noted when not set). Pixels are 1/16 of a block. "Tab" is the Thaumcraft creative tab. "default" is the engine default. "unverified" means not confirmed in the Java.

## 1. Non-device block rows

Columns: block (registry), meta, shown name, material, hardness, resistance, tool, light, sound, drops, flammable, box (px), tab listing.

### 1.1 BlockCustomOre (blockCustomOre)
Material stone-like (rock). Hardness 1.5, resistance 5.0. Tool: pickaxe, level 2 (from J1). Light 0. Sound stone. Tab Thaumcraft. Not flammable. Full cube box 0-16. Not opaque-flag set (opaque flag set via the constructor). Silk touch harvests the block itself (canSilkHarvest true).
| Meta | Name | Drops (no silk touch) | Tab listed |
|---|---|---|---|
| 0 | Cinnabar Ore | itself, meta 0 | yes |
| 1-6 | Infused Stone (ore variants 1-6) | 1 + random(2 + fortune) shards of meta (md-1) | yes |
| 7 | Amber Bearing Stone | 1 + random(fortune+1) amber-resource items, resource meta 6 | yes |
| 15 | Frost shard variant (texture only) | shard path as 1-6 (drops shard meta 14 under the same formula) | no (not listed) |
Oddity: meta 15 has a texture but is not in the tab. Unverified whether reachable in survival.

### 1.2 BlockCustomPlant (blockCustomPlant)
Bush (plant-like material). Hardness and resistance: not set (default). Tool: none (default). Light 0. Sound grass. Tab Thaumcraft. Not flammable flag not set. Box: x and z from 0.1 to 0.9 (inset 0.1 block = 1.6 px each side), y 0 to 0.8 (13 px tall). Tab listing: metas 0-5, all six listed.
Drops: the block's own item of the same meta (not a seed). Ticks only if a light level of 9 or more above.
| Meta | Name | Plant type (soil) | Tile entity | Growth (per random tick) |
|---|---|---|---|---|
| 0 | Greatwood Sapling | plains | none | 1 in 25 at light 9+ grows a great tree |
| 1 | Silverwood Sapling | plains | none | 1 in 50 at light 9+ grows a silverwood tree |
| 2 | Shimmerleaf | plains | none | no growth step |
| 3 | Cinderpearl | desert | none | no growth step |
| 4 | Ethereal Bloom | cave | TileEtherealBloom | has tile entity; blank icon on the stalk face |
| 5 | Vishroom | plains | none | no growth step |
Textures are from the icon list (greatwoodsapling, silverwoodsapling, shimmerleaf, cinderpearl, purifier_seed, manashroom; leaves and stalk for the bloom). Unverified: the exact growth outputs of metas 2, 3, 5.

### 1.3 BlockMagicalLog (blockMagicalLog)
Rotated pillar, wood material. Hardness 2.5, resistance default. Tool: axe-like default (unverified). Light 0. Sound wood. Tab Thaumcraft. Box full cube. Drops: 1 of the item of the same meta. Quantity per drop: 1.
| Meta | Name | Notes |
|---|---|---|
| 0 | Greatwood Log | side and top textures "greatwoodside" / "greatwoodtop" |
| 1 | Silverwood Log | side and top "silverwoodside" / "silverwoodtop" |
| 2 | Silverwood Knot | side and top "silverwoodknotside" / "silverwoodknottop"; on break with a tile that holds essentia it drops wisp essence items (one per 10 amount; only when at least 5 of an aspect) |
Break: when breaking, it asks any valid decaying leaves within 4 blocks to decay (leaves decay on break, radius 4 block cube).

### 1.4 BlockMagicalLeaves (blockMagicalLeaves)
Not read yet (next pass).

### 1.5 BlockTable (blockTable)
Container, wood material. Hardness 2.5, resistance default. Tool: axe-like default (unverified). Light 0. Sound wood. Tab Thaumcraft. Not opaque (no full-opaque flag). Not a normal cube. Solid on the top face only. Placed facing 0 or 1 from the player yaw (rotates in four directions mapped to two stored values).
Tile entity by meta: 0-1 and 6-13 table (TileTable); 14 deconstruction table; 15 arcane workbench; 2-5 research table.
Tab listing: metas 0, 14, 15 only. Meta 1 is not listed in the tab (spec J1 said 0 and 1 are listed; the Java lists 0, 14, 15).
Break: drops the contents of its inventory tile.

### 1.6 BlockChestHungry (blockChestHungry)
Container, wood material. Hardness 2.5, resistance default. Light 0. Sound wood. Tab Thaumcraft. Not opaque, not a normal cube. Analog redstone output: a comparator reads the fullness (count of filled slots, via container fullness). Facing: placed like a piston base facing from the player. Break: spills its stacks in random small piles with random velocity.

### 1.7 Not yet read in this pass
Blocks still to read (in order): BlockCandle, BlockJar, BlockAiry, BlockCrystal, BlockCosmeticOpaque, BlockCosmeticSolid, BlockMirror, BlockTaint, BlockTaintFibres, BlockManaPod, BlockWarded, BlockMagicBox, BlockEldritch, BlockEldritchPortal, BlockEldritchNothing, BlockEssentiaReservoir, BlockCosmeticStairs, BlockCosmeticWoodSlab, BlockCosmeticStoneSlab, BlockLoot, BlockArcaneDoor, BlockLifter, BlockHole, fluids (BlockFluxGoo, BlockFluxGas, BlockFluidPure, BlockFluidDeath), BlockArcaneFurnace, BlockAlchemyFurnace.

### 1.4 (continued) BlockMagicalLeaves (blockMagicalLeaves)
Material leaves (Material of leaves). Hardness 0.2, resistance default. Light 0; filter (light opacity) 1. Sound grass. Tab Thaumcraft. Not a normal cube; render as leaves (the leaves are not opaque under fancy graphics). Shear-able (shears give the leaf block). Tick: random tick enabled (decays when not near a log). Box full cube.
| Meta | Name | Notes |
|---|---|---|
| 0 | Greatwood Leaves | texture greatwoodleaves, plain colour |
| 1 | Silverwood Leaves | texture silverwoodleaves, plain colour |
Tab listing: metas 0 and 1. Odd metas use the "slow" texture variants (bit 0 of meta). Foliage tint: fixed colour for the greatwood variant, fixed colour 8952234 for odd metas (unverified rendering detail).

### 1.6b BlockCandle (blockCandle)
Material: candle (Material of wax-like decoration, unverified name). Hardness 0.1, resistance default. Light 0.95 (about 15 of 16). Sound cloth (candle sound group). Tab Thaumcraft. Box: not set in ctor (engine default full cube is wrong for candle; unverified box). Tab listing: metas 0-15 (16 colours). Colour by meta: tint from the colour table by meta. Placement: needs a solid block below (the block below must be a solid face); breaks when support is removed.

### 1.8 BlockJar (blockJar)
Container. Material glass-like (Material of glass, unverified). Hardness 0.3, resistance default. Light 0.66 (about 10 of 16). Sound custom "jar" sound (1.0, 1.0). Tab Thaumcraft. Box: not set in ctor (unverified; a jar is a box in the Java model, see jar part). Tab listing: 0 Warded Jar, 1 Brain in a Jar, 2 Node in a Jar, 3 Void Jar (per J1).
Textures: side and top variants; metas 0-2 use the plain side and top, meta 3 uses the "void" side and top textures with a bottom texture; all other metas use the bottom texture. Liquid face uses the animated glow texture.

### 1.9 BlockAiry (blockAiry)
Container. Material: a dedicated airy material from config (unverified colour and flags). Hardness not set, resistance default. Light not set (0; generated lights are the Glimmer of Light metas per J1). Sound cloth (custom cloth step, volume 0). Tab Thaumcraft. Ticks randomly (tick-enabled flag set). Box: full cube default (unverified: airy blocks are intangible per meta).
Textures: one blank icon on every face; the visual is by meta in the renderer (unverified).

### 1.10 BlockCrystal (blockCrystal)
Container, glass-like material. Hardness 0.7, resistance 1.0. Light 0.5 (about 8 of 16). Sound custom "crystal" (1.0, 1.0). Tab Thaumcraft. Tab listing: metas 0-6 (crystal clusters; meta 6 is listed here too). Meta 7 (Strange Crystals) is not in this constructor's listing; see J1 (7 is listed as Strange Crystals). Client sparkle: spawns sparks at random for metas 0-6 (1 in 17 per tick); meta 6 uses a random colour from the table, other metas use their own colour. Implements infusion stabiliser (stabilises infusion crafting). Tile: none (container without tile). Texture: one crystal icon on every face. Tool: unverified. Box: default.

### 1.11 BlockCosmeticOpaque (blockCosmeticOpaque)
Container. Material stone-like (rock). Hardness 1.5, resistance 5.0. Tool: unverified (no harvest set). Light 0. Sound stone. Tab Thaumcraft. Box full cube 0-16. Textures: amber block (meta 0 side of face 0-1 uses the amber top texture on up/down), amber brick (meta 1), warded glass (meta 2 uses warded glass texture 1 of 47; 47 frames exist for an animated warded-glass set). Metas: 0 Amber Block, 1 Amber Bricks, 2 Warded Glass (J1 names). Renderer id: custom (not the standard cube id).

### 1.12 BlockCosmeticSolid (blockCosmeticSolid)
Solid cube, stone-like material. Hardness 2.0, resistance 10.0. Tool: unverified (not set). Light 0. Sound stone. Tab Thaumcraft. Random tick enabled. Box full cube. Texture set: 27 icons (obsidian tile, obsidian totem base and four totem faces, shaded totem base, travel and warding paving stones, thaumium block, tallow block top and side, pedestal top, arcane stone, golem stone top, side and active top, four "es" and "er" sprites, and more). Meta-to-icon map and tab list: not read (continue in the next pass).

### 1.13 BlockMirror (blockMirror)
Container, glass-like material. Hardness 1.0, resistance 10.0. Light 0. Sound custom "jar" (0.5, 2.0). Tab Thaumcraft. Tab listing: meta 0 (Magic Mirror) and meta 6 (Essentia Mirror). Box: default. Textures: frame (metas 0-5) and frame 2 (metas 6-11).
Tile by meta: metas 0-5 should be the magic mirror tile; metas 6-11 the essentia mirror tile. Oddity: the constructor path for metas 0-5 creates the magic mirror tile object but does not return it, so the tile for metas 0-5 comes from a separate tile factory (see oddities). Unverified which path the game uses.

### 1.14 BlockTaint (blockTaint)
Taint material (dedicated taint material from config, unverified flags). Hardness 2.0, resistance 10.0. Sound custom "gore" (0.5, 0.8). Light 0. Random tick enabled. Tab Thaumcraft. Tab listing: metas 0, 1, 2 (Crusted Taint, Tainted Soil, Block of Flesh). Textures: crust (meta 0), soil (meta 1), flesh (meta 2). Box full cube (unverified).

### 1.15 BlockTaintFibres (blockTaintFibres)
Taint material from config. Hardness 1.0, resistance 5.0. Sound custom "gore" (0.5, 0.8). Light 0. Random tick enabled. Tab Thaumcraft. Box: x and z from 0.3 to 0.7 (inset 0.3 block), y from 0 to 0.6 (about 9.6 px tall, plant-like). Textures: fibres (meta 0), tainted grass 1 and 2, spore stalk 1 and 2; overlay icons for passes (currentPass set to 1). Tab listing and per-meta names: not read (the J1 names are Fibrous Taint, Tainted Grass, Tainted Plant, Spore Stalk, Mature Spore Stalk; the pass mapping is unverified).

### 1.16 BlockManaPod (blockManaPod)
Plant material. Hardness 0.5, resistance default. Light 0. No creative tab set (not in the tab; unverified). Random tick enabled. Render type 1 (cross plant). Textures: stem 0, 1, 2 for metas 0, 1, 2 and above. Growth speed: the random-tick speed scales with the meta (8 minus meta divides the base), so the pod ripens over metas 0-7 (unverified exact outputs). Tile: none. Box: default cross.

### 1.17 BlockWarded (blockWarded)
Container, stone-like material. Unbreakable setter applied (hardness -1 means not breakable in survival; unverified which setter), resistance 999.0. Sound stone. Tab: none set in the ctor (unverified). Not opaque (opaque flag off). Not a normal cube. Textures: blank face and rune border overlay. Tile: a container tile (see J1 for the warded stone block; behaviour not read in this pass).

### 1.18 BlockMagicBox (blockMagicBox)
Container, wood material. Hardness 2.5, resistance default. Light 0. Sound wood. Tab Thaumcraft set, but the tab listing adds no items (empty list; not shown in the tab). Not opaque; renders as a normal cube (render-as-normal true). Break: drops its inventory. Right click opens its GUI (GuiMagicBox, see J1 device gap). Box: full cube.

### 1.19 BlockEldritch (blockEldritch)
Container, stone-like material. Hardness 50.0, resistance 20000.0. Light 0; light opacity 0. Sound stone. Random tick enabled. Tab Thaumcraft. Box full cube 0-16. Textures: obsidian tile (base), and eight inset sprites (es_i_1, es_i_2, deco_1 to deco_3, es_5 to es_8) for metas 4 to 10. Metas and names per J1 (0 Eldritch Altar, 1-2 Obelisk, 3 Capstone, 4 Glowing Crusted Stone, 5 Glyphed Stone, 7 Ancient Doorway, 8 Locking Mechanism, 9 Crusted Opening, 10 Runed Stone). Tab listing: not read (next pass).

### 1.20 BlockEldritchPortal (blockEldritchPortal)
Portal, airy material (Config). Hardness -1 (cannot be broken by the engine; the hardness query returns -1). Explosion resistance 200000. Light 15. Not replaceable; cannot be replaced by leaves. Box: none set (portal bounds are the engine default; unverified). Tab: none (not in the tab). Texture: blank on every face.

### 1.21 BlockEldritchNothing (blockEldritchNothing)
Invisible space. Stone-like material with the unbreakable setter applied (hardness -1 per engine rules; unverified which setter). Resistance 6000000. Sound: cloth-like (the cloth sound group). Light 0.2. Box: zero-size (no collision or selection). Pick block: none (cannot be picked). Not opaque. Random tick enabled. Tab: none set.

### 1.22 BlockEssentiaReservoir (blockEssentiaReservoir)
Container, glass-like sound group (glass sound). Hardness 2.0, resistance 17.0 (values from J1; constructor line not shown in this pass). Light 0. Box full cube 0-16. Tab Thaumcraft. Not opaque; not render-as-normal. Texture: essentiareservoir on every face. Meta 0 only; metadata passes through as the drop meta. Harvest tool: unverified. Tile: essentia reservoir tile (behaviour in the essentia part, not read here).

### 1.23 BlockCosmeticStairs (blockCosmeticStairs, four registrations)
Stair shape. The side texture comes from the reference block (a stored base block and meta). Hardness and resistance copy the base block (per J1). Stair textures: for a base of the cosmetic solid block at meta 11, the side uses a separate face index (unverified). Stair names: Arcane Stone Stairs, Greatwood Stairs, Silverwood Stairs, Ancient Stone Stairs (J1). Tab and drops: unverified (not read this pass).

## 1.x Remaining in the non-device list (not read yet, next pass)
BlockCosmeticWoodSlab, BlockCosmeticStoneSlab, BlockLoot (urn and crate), BlockArcaneDoor, BlockLifter, BlockHole, fluids (BlockFluxGoo, BlockFluxGas, BlockFluidPure, BlockFluidDeath), BlockArcaneFurnace, BlockAlchemyFurnace, BlockCosmeticSolid metas 22 to 26, BlockCustomPlant tab and BlockCandle box.

### 1.24 BlockCosmeticWoodSlab (blockCosmeticWoodSlab, plus double slab)
Slab, wood material (Greatwood, Silverwood). Hardness and resistance: from the slab base (J1 values 2.0 and 5.0; base constructor not shown in this pass). Light opacity 0. Tab Thaumcraft. Tab listing: metas 0 and 1 (single slabs; the double slab item is not listed). Face textures copy the wooden device planks (wooden device metas 6 and 7). Single-slab drop: one slab item of the same meta (meta & 7). Double-slab drop: two items of the same meta. Oddity: the drop item is always the single-slab item, so a double slab broken without silk touch also gives single slabs by the drop path (unverified).

### 1.25 BlockCosmeticStoneSlab (blockCosmeticStoneSlab, plus double slab)
Slab, stone material (Arcane Stone, Ancient Stone). Hardness and resistance: from the slab base (J1 values 2.0 and 10.0). Light opacity 0. Tab Thaumcraft. Tab listing: metas 0 and 1. Face textures: meta 0 (Arcane Stone Slab) uses the cosmetic solid sprite 7 (travel paving stone); meta 1 (Ancient Stone Slab) uses the cosmetic solid sprite 11 (tallow block top). Single-slab drop: one slab item of the same meta (meta & 7). Double-slab drop: two items.

### 1.26 BlockLoot (blockLootUrn, blockLootCrate)
Loot container block with a constructor taking material, icon prefix and render type. Hardness 0.15, resistance 0.0. Tab Thaumcraft. Light 0. Not opaque; not render-as-normal. Textures: top sprite and three side sprites (side 0-2 used for metas 0-2; meta 0 side = side_0). Urn: prefix "urn", render type 1, box x and z from 2 to 14 px, y from 1 to 13 px. Crate: prefix per crate, render type 2, box x and z from 1 to 15 px, y from 0 to 14 px. Tab listing: not read (no creative list seen in the ctor; unverified). Sound: urn sound for the urn, crate sound for the crate (per J1; not confirmed here).

### 1.27 BlockArcaneDoor (blockArcaneDoor)
Container, metal-like material (ctor material). Unbreakable setter applied; resistance 999.0. Hardness: -1 when the warded stone config is on (unbreakable), else 15.0. Sound: the glass-like sound group (per the sound field used). Tab: none set (no tab line in the ctor; unverified). Light 0. Box: the ctor sets the full cube 0 to 1 on x, y and z (the door's full bounds; the open or closed shape is set by its tile). Textures: door bottom and top sprites with flipped copies for the mirror side. Side texture uses the top sprite on all sides. Drops: unverified.

### 1.28 BlockLifter (blockLifter, Arcane Levitator)
Container, wood material. Hardness 2.5, resistance 15.0. Light 0. Sound wood. Tab Thaumcraft. Render: not normal (renderAsNormal false), custom render id. Textures: top (liftertop), bottom (arcaneearbottom), side (lifterside), glow (animatedglow, drawn by the client random tick). Face choice: bottom face uses the bottom sprite, top face the top sprite, sides the side sprite. Tile and effect: not read in this pass.

### 1.29 BlockHole (blockHole, Empty Space)
Invisible space. Stone-like material with the unbreakable setter (hardness -1 per engine rules). Resistance 6000000. Sound: the sound group from the hole constructor (unverified). Light 0.7. Box full cube 0-16. Random tick enabled. Tab: none (the tab listing adds nothing). Pick block: none. Texture: blank on all faces; meta 15 uses the empty texture. Solid-side check: custom (not read in full).

### 1.30 Fluids (blockFluxGoo, blockFluxGas, blockFluidPure, blockFluidDeath)
- Flux Goo: finite fluid (flux goo fluid and flux goo material from config). Sound: custom "gore" (1.0, 1.0). Tab Thaumcraft. Light 0. Entity effect: thaumic slime inside it can grow up to a size equal to the block meta (random chance per tick). Rendering: fluid, one still sprite (fluxgoo) on all faces.
- Flux Gas: finite fluid with density direction 1 (rises). Tab Thaumcraft. Render: custom render id. Texture: fluxgas (still and flow). No sound set.
- Purifying Fluid: classic fluid (water-like material). Tab Thaumcraft. Source blocks only apply an effect to a player: the player's warp is reduced by a divisor based on the square root of the stored permanent warp (minimum divisor 1), unless the player has the warp-ward effect. Texture: fluidpure.
- Liquid Death: classic fluid (water-like material), quanta per block 4 (fluid level 4). Tab Thaumcraft. Living entities standing in it take a dissolve-type damage each tick, the amount is the block meta plus 1. Texture: fluiddeath.
Unverified: fluid density, flow rate and bucket items for these four (not read in this pass).

### 1.31 BlockArcaneFurnace (Infernal Furnace, blockArcaneFurnace)
Container, stone-like material. Hardness 10.0, resistance 500.0. Light 0.2 (about 3 of 16). Tab: not set in the ctor (unverified). Box full cube 0-16. Textures: 25 furnace sprites (indices 8 and 24 skipped), chosen by a calculated texture index based on the neighbour level and facing (the "level" from the furnace structure). Render: standard (not custom). Tile and burn behaviour: furnace part (not in this pass).

### 1.32 BlockAlchemyFurnace (Advanced Alchemical Furnace, blockAlchemyFurnace)
Container, metal-like material. Hardness 3.0, resistance 17.0. Light 0. Sound: glass-like sound group (as for the reservoir). Box full cube 0-16. Tab listing: meta 0 only. Texture: metal base on all faces. Render type -1 (no standard block render; drawn by the tile renderer). Not opaque; not render-as-normal. Tile and burn behaviour: furnace part (not in this pass).

### 1b. Remaining stub
- Still unread in section 1: BlockCosmeticSolid metas 22 to 26 (texture only; names not read), BlockCustomPlant tab (fully listed in the constructor 0 to 5; no extra), BlockFluidDeath flow and render details.

## 2. Device gaps (section 2 continued)

### 2b. Arcane Ear (BlockWoodenDevice meta 1, TileSensor) (completes J1 2b)
- Tile state saved: note (byte, 0 to 24; loaded values clamped to that range) and tone (byte). Redstone output counter (not saved).
- Tone: set from the material of the block directly below the ear. Stone-like gives tone 1, sand-like gives tone 2, glass-like gives tone 3, wood gives tone 4, anything else tone 0.
- Note: 25 pitches. Changing the pitch (right click with the tool) adds 1 and wraps 24 to 0, then marks the tile changed.
- Sensing range: the ear reacts to a note-block sound event within a radius of 64 blocks (squared distance of 4096 or less from the ear). The event must match both the ear's tone and the ear's note.
- Pulse: when it hears a match, it triggers its own note sound (no sound on the ear itself: triggerNote with sound false), sets the redstone pulse counter to 10 ticks, and tells the ear block and the block below to update (neighbour update, redstone output on). The pulse ends after 10 ticks (on the 10th tick it updates the same two blocks again).
- Ticks: every tick on the server (tile ticks). Client: no update.
- Break: the note-block event list is a static weak map per world (events are recorded by the note-block hook; the recording side is not read).
- Unverified: exact sound and particle output of triggerNote (the rest of the method was past the read range).
- Oddities: the ear's pulse uses the wooden device block for its neighbour updates (fine); the 64-block range is squared distance 4096 (not a per-axis box).

### 2h. Item Grate (BlockMetalDevice meta 5 open, meta 6 closed, TileGrate) (completes J1 2h)
- Inventory: one slot, not stored (the slot always reads empty; inserting drops the stack into the world).
- Insert rule: accepted only when the block is open (meta 5) and the insertion comes from the top face. Closed (meta 6) accepts nothing. Extraction from any side: never.
- Effect of an insert: spawns an item entity at the grate's top-centre, 0.6 blocks above the block base, with a fixed downward speed of -0.1 and no sideways motion (it falls through). The item stack is copied, so the grate keeps nothing.
- Stack limit: 64.
- Filter: none. Any item type is accepted when open; the grate is a pass-through, not a filter. Unverified: whether the redstone state switches the open or closed meta (block-side, not in the tile).
- Ticks: never (no tick). GUI: none. Name: an internal name (not shown; no custom name).

### 2i. Arcane Spa (BlockStoneDevice meta 12, TileSpa) (completes J1 2i)
- Slots: one input slot (the only slot; read and write by slot index 0). Stack size per the slot default (64 for normal items).
- Fluid: one fluid tank, capacity 5000 units (5 buckets). The tank is saved with the tile; the tile accepts fluid through the fluid-handler interface.
- Mix flag: a boolean "mix" (default on). Toggled by the block interaction (it flips the flag and marks the block for a redraw and a save).
- Saved data: mix flag, the tank contents, the item slot (list "Items" with slot byte). Custom name: stored, optional.
- Counter: an internal int counter (saved? no; reset to 0 on load).
- Timing: the tile is a ticking tile (per the update base; the update routine and the recipe timing were past this read; unverified).
- GUI: ContainerSpa and GuiSpa (a fluid gauge and one button for the mix toggle). Slot coordinates: not read in this pass.
- Unverified: the spa's crafting or washing recipes and the exact tick period (update method not read yet).

### 2d-2. Arcane Lamp family (growth and fertility; completes the gap in J1 2g)
Common: lamps are essentia-fed. Each lamp has a facing (0-5, saved). Input only from its facing side (connectable and input from that face; output never). Each lamp draws one plant-aspect essentia unit from the tile behind its facing side, at most once every 5 ticks (a delay counter). It has a reserve: one extra unit can be held when the charge is empty. Light: 15 while charges are above 0, else 8 (J1).

- Lamp of Growth (meta 8, TileArcaneLampGrowth): one draw gives 100 charges. Charges start at -1 (empty). Each tick with charges above 0, it scans a 13 by 13 horizontal grid 6 blocks above the lamp, going down to 6 blocks below the lamp level, for one plant-like block at random order: a plant or growable block (not grass; not a fully grown crop; and the crop-lamp check passes) within a sphere of radius 6 from the lamp. A hit costs 1 charge and sends a growth pulse (scheduled block event) to that block. It sends a sparkle packet to players within 32 blocks when the watched block changes. Range: radius 6. Rate: one growth pulse per tick at most while charged (each hit costs one charge; the scan is one grid cell per tick).
- Lamp of Fertility (meta 13, TileArcaneLampFertility): capacity 4 charges (draws only while below 4, one charge per draw). Every 300 ticks while charges are above 1, it looks for animals in a 7-block box around the lamp. If there are 7 or fewer of the same kind in that box and two adult unmated animals of that kind, it costs 2 charges and sets both into breeding (love mode). Range: 7 blocks. Rate: one breeding attempt every 300 ticks while charged.
- Saved data (both): facing, charges, and (growth only) the reserve flag.
- GUI: none.
- Unverified: exact light and sparkle behaviour of the fertility lamp (no sparkle code read); the plant-draw helper for the fertility lamp (same pattern as growth assumed, not read).

### 2i-2. Arcane Spa timing and fluid rules (adds to 2i)
- Timing: a server tick check every 40 ticks. It does nothing while the block is redstone-powered (world indirect power check), and only runs when the ingredients are present.
- Mix mode (flag on): needs at least 1000 units of water in the tank and one bath-salts item in the slot. It looks at the block above, which must be a water source (meta 0); then it scans a 5 by 5 layer above the spa (offsets -2 to 2) for the first valid air spot and places the purifying fluid there. One bath-salts item is consumed.
- Non-mix mode: the tank fluid must be placeable in the world and hold at least 1000 units. The block above must be the same fluid as the tank fluid (source, meta 0), and the fluid is placed at the spa's above-centre position only.
- After placing a fluid block, its level is set from its quanta percentage (level 0 to 15 by fraction; capped at 16 levels).
- Slot rule: the slot accepts only bath-salts items (insert and extract from the sides: the side mapping exposes slot 0 on all sides except the top, and the top accepts nothing).
- Stack limit 64. Tank 5000 units.
- Unverified: the fluid consumption amount per placed block (the consume helper's fluid branch was past the read range).

### 2j-2. Flux Scrubber (BlockStoneDevice meta 14, TileFluxScrubber) (completes J1 2j)
- Saved data: charges (count of flux hits since the last essentia), power (0 to 5 stored units), essentia (0 to 4 stored units), facing (0-5).
- Input: vis (air aspect) from the vis network. Each tick, while the power is below 5, it drains up to 10 air-aspect vis from the network and adds the drained amount to power.
- Scan: at power 5 or more, it checks a 33 by 33 by 33 cube around itself (radius 16; a sphere of radius 16 is the accepted zone), 16 candidate cells per tick in a shuffled list. A hit is a flux-goo material block inside the sphere. Each hit costs 5 power; the block's meta is lowered by 1 (or the block is removed at meta 0); it sends a white sparkle effect to players within 32 blocks; and it adds 1 to charges.
- Output: every 4 charges, 1 in 4 chance to add 1 essentia (the stored essentia caps at 4). Charges are spent 4 at a time when at least 4 are present.
- Essentia side: connects and outputs only on its facing side. Inputs from any side: none.
- Range: radius 16 (sphere). Rate: up to 16 cells checked per tick; one flux hit per tick at most.
- GUI: none.
- Unverified: the exact drain behaviour of the vis helper (its return value is assumed to be the drained amount, as used).

### 2j-3. Brain Box / Mnemonic Matrix (BlockMetalDevice meta 12, TileBrainbox) (completes J1 2j)
- Saved data: facing, one byte, default value unknown (the engine's unknown direction at placement until set; the orientation loads as an unknown direction when the byte is outside 0-5).
- Ticking: never (no update). GUI: none in this tile (the item effects and any container are outside this tile; unverified).
- Port note: the tile needs only the facing byte; any extra behaviour is in the item and block code, not read in this pass.

## Oddities added in this pass
6. Block table: the wooden creative listing for the table block lists metas 0, 14 and 15; meta 1 is not listed (J1 had it listed). Recommendation: keep the Java list (0, 14, 15) and record meta 1 as a hidden tile variant.
7. Mirror: the constructor path for metas 0 to 5 creates a tile object without returning it. Recommendation: port the magic mirror tile for metas 0 to 5 explicitly and do not copy the dead path.
8. Arcane Ear: the 64-block range is a squared distance test (4096), not a box. Recommendation: use the same squared distance test.
9. Spa: the tile's redstone check uses the world's indirect power check. Recommendation: keep the pause on power.
10. Cosmetic stone slab: the face mapping uses cosmetic solid sprites 7 and 11, not the slab's own sprites. Recommendation: keep the mapping.
11. Taint fibres, mana pod, warded, eldritch nothing and hole use the unbreakable setter (hardness -1) with resistance set by each class. Recommendation: confirm the setter's exact effect before porting.

## Unverified or not finished (this pass)
- Section 1 rows for BlockMagicalLeaves (box and tab per class), BlockCandle (box), BlockJar (box), BlockAiry (box), BlockCrystal (tool), BlockCustomPlant (tab), BlockWarded (tab), BlockArcaneDoor (drops), BlockEssentiaReservoir (constructor top lines), BlockLoot (tab), BlockCosmeticSolid metas 22 to 26, fluid densities and buckets.
- Not read: BlockCosmeticStairs constructor (the base block copy); the magic box GUI; the warded stone tile; the fertility lamp plant-draw helper; the arcane ear's triggerNote sound and particle half; the spa's fluid consumption amount; the scrubber vis drain helper.
- Stone device meta 4, 6, 7 (no tile entity, lang name Infusion Pillar): unchanged from J1.
