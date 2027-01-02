# ExtrabiomesXL 3.11.0 outline, part A (blocks, items, sapling/leaf handlers, creative tab, quicksand)

Working id: extrabiomes_xl (final mod id rustybiomes_xl). Source: assets/decompiled/ExtrabiomesXL-universal-1.4.7-3.11.0. Written in plain words; no Java copied. Status: PARTIAL. Not yet read: BlockQuarterLog (586 lines, its join rule and the log-turner target bark logic are only partly known), the tail of BlockCustomSapling's enum, the tail of BlockGreenLeaves (decay body), BlockAutumnLeaves decay body after line 212, BlockHandler lines 200-310 (quarter logs, wood slabs, stairs, red rock, quicksand, creative tab wiring), lang/name data, item icons. Those are listed under "Missing".

## Shared rules

- Every block below is only created when the SUMMA module is enabled and its config id is above zero. Config id keys are `<NAME>.id`, default ids listed in the table.
- Block ids (config): AUTUMNLEAVES 2200, CATTAIL 2201, CRACKEDSAND 255 (terrain gen), FLOWER 2202, GRASS 2203, GREENLEAVES 2204, LEAFPILE 2205, REDROCK 254 (terrain gen), SAPLING 2207, CUSTOMLOG 2208, QUARTERLOG0..3 2209, 2211, 2212, 2213, QUICKSAND 2214, PLANKS 2215, WOODSLAB 2216, DOUBLEWOODSLAB 2217, REDWOODSTAIRS 2218, FIRSTAIRS 2219, ACACIASTAIRS 2220, REDROCKSLAB 2206, DOUBLEREDROCKSLAB 2222, REDCOBBLESTAIRS 2223, REDROCKBRICKSTAIRS 2221, WALL 2210.
- Config load rule: if a quarter log id loads as 0, all four quarter logs are reset to 0 once (shared flag). Planks at 0 zeroes wood slab, double slab and three stair ids. Red rock at 0 zeroes red rock slab and wall. Wood slab and double wood slab zero together once; red rock slab and double red rock slab likewise. Port rule: keep this as a "disable the family together" switch, but the port has no config id clash, so use fixed ids.
- Item ids (config): LOGTURNER 12870, SCARECROW 12871, PASTE 12872 (key `<name>.id`, lowercase).
- Creative tab: one tab named for the mod (Extrabiomes.tabsEBXL). Its icon is the scarecrow item if registered (Stuff.scarecrow), otherwise the tab's default item slot. Every block/item above adds its own variants to this tab via the same check (tab equals the mod tab). Order = order of the enum values and of the registration calls in BlockHandler.createBlocks: autumn leaves, cat tail, cracked sand, flower, grass, green leaves, leaf pile, red rock, sapling, logs (custom log wood, then quarter logs), then the log turner item.
- Element registry (Element.*): every block sets its stacks there for other code to use. Port: keep a named stack table, not an Element enum.
- Forestry integration (ForestryModHelper: leaves registered as leaves, flower registered as basic flower, backpack entries) and Buildcraft facade (FacadeHelper) are optional modules. Port: mark as "soft optional, skip unless forestry present".

## Shared material/sound terms

- Material codes are game-internal; the port picks: leaves = leaves material (autumn and green use the leaf-type material with fast-graphics flag false), flower/grass/cattail/leaf pile = plant material, quicksand = sand-like material (agi.p), cracked sand = sand material. Sound: leaves/grass/plants use the grass sound; cracked sand uses the sand sound; quicksand uses the sand sound (value amq.l).

## Blocks

### 1. Autumn leaves (BlockAutumnLeaves)
- Original key: extrabiomes.autumnleaves. Proposed id: autumn_leaves. Config 2200. Shown name: unverified (lang not read).
- Metadata: low 2 bits = type (0 brown, 1 orange, 2 purple, 3 yellow), bit 4 (value 4) = user-placed (never decays), bit 8 (value 8) = decaying. Types above 3 clamp to 3.
- Hardness: 0.2 (`c(0.2F)`). Resistance: default, leaves-like. Light opacity 1 (`h(1)`). Sound: grass. Burn: flammable 30 (encouragement), fire spread 60.
- Opaque: no (leaves are see-through; isLeaves returns true, leaves can be shear-cut).
- Shape: full cube 16x16x16 (leaves), not a hollow model.
- Tint: fixed per variant? No: returns a fixed colour per type from the leaf colour helper (type 0 and 1 use the default leaf colour, the rest fixed). Unverified details; treat as fixed per type in port.
- Creative tab: yes, all four variants in metadata order.
- Drops (on each random tick chance of decay pass): sapling drop with chance 1/20 (nextInt(20) == 0), the sapling id is the one for that variant, count 1, damage = the variant's sapling metadata. Apple-like item (the `up.j` item, unverified name, probably apple) with chance 1/200 (nextInt(200) == 0), count 1, damage 0.
- Harvest drop with no shears: the leaves themselves drop metadata-unmarked item via the standard leaf drop (count 0 or 1, chance 1/20 for a second harvest drop, uses the tool-less drop roll `nextInt(20) == 0 ? 1 : 0`).
- Shears: yes (IShearable). Shears always work. Drop = one leaf block with unmarked metadata (type only).
- Silk touch: unverified (not read).
- Leaf decay: when neighbour trees exist in a 9x9x9 area, the block is marked decaying (random tick or block update, leaves-decay pass). Decay check: wood search radius 4 (4 blocks along each axis), search cube 9x9x9 around; leaves get a distance value (wood = 0, leaves neighbours = 1..4); blocks with distance above the limit (value 4+) are removed. Leaves that are user-placed never decay. Chance: one random tick per block.
- Wood-type check: a log counts as wood; the search pass uses the wood/leaves helpers of each neighbour.
- Plant rule: not a plant; sits on any block.
- Sapling metadata for each variant: via the variant's sapling mapping (brown -> brown sapling, orange -> orange, purple -> purple, yellow -> yellow; mapping in BlockType enum, unverified tail).
- Placement and beginLeavesDecay: any block update of a neighbour marks leaves decaying; leaf placement from player sets user-placed bit.
- Fuel value: no separate fuel handler; burn properties as above.

### 2. Green leaves (BlockGreenLeaves)
- Original key: extrabiomes.greenleaves. Proposed id: green_leaves. Config 2204.
- Metadata: low 2 bits: 0 = acacia, 1 = fir, 2 = redwood (values above 2 clamp to 0). Bit 4 user-placed, bit 8 decaying.
- Hardness 0.2, light opacity 1, sound grass, fast-graphics flag false, burn 30 / 60.
- Tint: acacia uses the fixed default (plains-style) colour; fir uses fixed colour (value from the fixed colour ramp at 0.9/0.1 temperature-humidity); redwood uses a biome-smoothed foliage colour (3x3 average of neighbour biome foliage colours, per block position). So: acacia fixed, fir fixed-cold, redwood biome-tinted.
- Shape: full cube.
- Creative tab: all three variants.
- Drops: sapling drop chance 1/20 per decay drop (`nextInt(20) == 0`), sapling id by variant, damage = variant sapling meta. Harvest drop: leaf block with type metadata (count 1 with chance 1/20 as the leaves roll).
- Shears: yes, returns one leaf block with its type meta.
- Decay: same rule as autumn but wider: wood search radius 6, search cube 15x15x15 (x-7..x+7), distance up to 6; leaves farther than the limit are removed. User-placed never decay.
- Sapling mapping per variant: acacia -> acacia sapling, fir -> fir sapling, redwood -> redwood sapling (BlockType enum tail unverified).

### 3. Cat tail (BlockCatTail)
- Original key: extrabiomes.cattail. Proposed id: cattail. Config 2201. Name: unverified.
- Hardness 0.0. Sound grass. Light: none. Opaque no.
- Shape: box x 2..14 px (0.125 to 0.875), y 0..16 px (full height), z 2..14 px. Thin reed.
- Placement: only on dirt-like or grass-like ground (ids amq.x and amq.y: grass and dirt), and needs an adjacent water block on the horizontal plane (fluid check on the two-offset neighbours at the ground level). Otherwise breaks.
- Breaks when ground or water rule fails (neighbour update check).
- Drops: item "cattail" (ItemCatTail, stack max 95? - the item sets `c(95)`, that is the max stack / or durability, unverified; treat as stack size 95 per the port guide `c(95)` meaning max stack unverified).
- Burn/fuel: none set.
- Creative tab: yes.
- Ore dictionary: reedTypha.
- Worldgen: CatTailGenerator (summa worldgen; not read).
- Plant type: none set; flower-like behaviour, but not a plant for IPlantable.

### 4. Cracked sand (GenericTerrainBlock, BlockHandler.createCrackedSand)
- Original key: extrabiomes.crackedsand. Proposed id: cracked_sand. Config 255 (terrain gen key).
- Material: sand material (agi.e). Hardness 1.2. Resistance: default. Sound: sand (amq.h). Harvest: pickaxe, level 0 (wood tier).
- Ore dictionary: sandCracked.
- Terrain generation: added to the Wasteland biome as surface and filler block.
- Creative tab: default (placed via tab).
- Buildcraft facade: optional.
- No tile logic; a plain generic block.

### 5. Flower (BlockCustomFlower)
- Original key: extrabiomes.flower. Proposed id: flower. Config 2202.
- Metadata (8 types): 0 autumn shrub, 1 hydrangea, 2 orange flower, 3 purple flower, 4 tiny cactus, 5 root, 6 toadstool, 7 white flower. Values above 7 clamp to 7.
- Hardness 0.0, sound grass, bounds: box x 4.8..11.2 px (0.3 to 0.7), y 0..9.6 px (0.6 tall), z 4.8..11.2 px. Tiny cactus uses full-block selection box instead.
- Growth rule: needs grass, dirt, one other natural ground id (amq.aD, probably sand? unverified) or the mountain-ridge biome top block; and light level 8 or higher or sky-exposed.
- Tiny cactus: Desert plant type, others Plains.
- Breaks when ground fails.
- Bonemeal: none set in this class.
- Shears: no.
- Drops: the block itself (ItemFlower, 8 subtypes).
- Creative tab: all 8.
- Terrain: flower generator (not read), grass-plant registration: autumn shrub and hydrangea weight 2, orange, purple and white weight 5 (the proxy's grass-plant list, weights are relative spawn weights).
- Forestry: hydrangea, orange, purple, white registered as basic flowers.
- Not opaque, no collision.

### 6. Tall grass (BlockCustomTallGrass)
- Original key: extrabiomes.tallgrass. Proposed id: tall_grass. Config 2203.
- Metadata (5 types): 0 brown, 1 short brown, 2 dead, 3 dead tall, 4 dead yellow. Values above 4 clamp to 4.
- Hardness 0.0, sound grass, box x 1.6..14.4 px (0.1 to 0.9) and y 0..12.8 px (0.8 tall), z same. Replaceable.
- Ground: grass or dirt (default), plus mountain-ridge and wasteland top blocks (they are added as valid ground).
- Burn: flammable 60, fire spread 100.
- Shears: yes, drops one grass item with same meta.
- Drop on break (no shears): grass seed from the proxy seed item, chance 1/8 for brown/short brown (`nextInt(8) == 0`), 1/16 for dead types (rarity doubled). Count: 1 seed.
- Bonemeal: no bonemeal growth in this class.
- Creative tab: all 5.
- Biome weights (grass generation): mountain ridge brown 100 and short brown 100; wasteland dead 90, dead yellow 90, dead tall 35.
- Tint: fixed colour, no biome tint (`o()` returns a fixed biome colour at temperature 0.5, humidity 1.0, the lookup of the colour map).

### 7. Leaf pile (BlockLeafPile)
- Original key: extrabiomes.leafpile. Proposed id: leaf_pile. Config 2205.
- Metadata: none (single type).
- Hardness 0.0, sound grass, opaque no, light none, burn 30 / 60.
- Shape: box full width and length, height 0.015625 = 1/64 of a block (1 px thick at 16 px scale is 0.25 px, so 1/64 block = 0.25 px). Very flat.
- Ground: grass or dirt only (amq.x or amq.y), checked on placement and on neighbour update and on random tick.
- Replaceable: yes (player can place over it).
- Tint: colour from the biome grass/foliage colour map at the position (biome-tinted).
- Renders via special 'no collision'; no drop item beyond the block itself.
- Creative tab: yes, single entry.
- Worldgen: LeafPileGenerator (not read).

### 8. Red rock (BlockRedRock)
- Original key: extrabiomes.redrock (not read in BlockHandler lines 200+; unverified exact key). Proposed id: red_rock. Config 254 (terrain gen).
- Metadata: 0 red rock, 1 red cobble, 2 red rock brick. Values above 2 clamp to 2.
- Drops/`b(int)`: red rock brick drops brick meta, every other meta drops red cobble meta (cobble variant drop).
- Hardness: red cobble 2.0 (resistance equals hardness for this variant); other variants use the block default.
- Texture slot indices in the terrain atlas: brick 11, cobble 12, other metas default atlas slot.
- Creative tab: all three.
- Item: ItemRedRock with 3 subtypes (clamped to 2).
- Slab, wall, stairs (redrock slab, double redrock slab, red cobble stairs, red rock brick stairs, wall): config ids 2206, 2222, 2223, 2221, 2210. Shape rules not read (missing).

### 9. Sapling (BlockCustomSapling)
- Original key: extrabiomes.sapling (unverified; key used in BlockHandler lines 200+ not read). Proposed id: sapling. Config 2207.
- Metadata: low 3 bits type (0 brown, 1 orange, 2 purple, 3 yellow, 4 fir, 5 redwood, 6 acacia). Bit 8 = marked (first growth step done). Values above 6 clamp to 0.
- Shape: box x 1.6..14.4 px (0.099999994 to 0.9), y 0..12.8 px (0.8 tall), z same.
- Ground: TreeSoilRegistry (see below): grass, dirt, and the mountain-ridge top block (amq.aD) are valid. Forestry soil id can be set; if a forestry soil is under it, the tree leaves a grass-level block behind (the farmed-soil rule).
- Growth tick: needs light level 9 or more above the sapling, chance 1/7 per random tick. First successful roll sets the marked bit; second roll grows a tree.
- Bonemeal: a bonemeal event on this sapling runs growTree immediately and cancels the default result (always grows).
- Burn/fuel: fuel handler gives 100 burn time (furnace) for this sapling id. Flammability: none set in BlockHandler lines read.
- Creative tab: all 7.
- Shears: none.
- Drops: the sapling itself (harvest is standard).
- Trees (growTree):
  - Brown: chance 1/20 for a big autumn tree (type BROWN), else a normal autumn tree (type BROWN). Both 1x1.
  - Orange, purple, yellow: same pattern, 1/20 big, otherwise normal, type per colour.
  - Acacia: one acacia tree (1x1). No big form.
  - Fir: if a 2x2 square of fir saplings (same metadata) is present, a huge fir tree (2x2, 4 saplings removed). Else a normal fir tree (1x1).
  - Redwood: if a 2x2 square of redwood saplings is present, a huge redwood tree (2x2). Else no tree (a redwood 1x1 is not generated; the check picks redwood tree only in the 2x2 case; the 1x1 fallback is a plain redwood generator call: unverified, the code path for a lone redwood sapling sets tree to a redwood tree only via the 2x2 branch, so a lone redwood sapling does not grow).
  - Note: the 2x2 search loops from offsets 0 to -1 (the search corners), picks the first full square.
- Tree generation on failure: sapling is restored (1x1 or 2x2) with the same metadata. On success: the sapling cells are cleared first.
- Fuel: 100.
- Port guidance: keep the 2x2 huge trees for fir and redwood, 1x1 for the rest, the 1/20 big chance for the four autumn colours, and the 1/7 two-step growth.

### 10. Custom log (BlockCustomLog)
- Original key: extrabiomes.customlog (unverified key). Proposed id: custom_log. Config 2208. Woods: 2 types: 0 fir, 1 acacia.
- Metadata: low 2 bits = type (values above 1 clamp to 0). Bits 12 (orientation): 0 = axis up/down, 4 = axis east-west, 8 = axis north-south. Orientation 0 means up-down logs: side 0 and 1 (top/bottom) show ring face. Other orientations show ring on the faces that match the axis.
- Texture rule: sides with the rings (top/bottom when axis is up) use index base + 16 + type; bark sides use base + type. Port: rings face along the axis, bark on the rest.
- Hardness and sound: not read in BlockHandler lines 200+ (createWood missing). Unverified.
- Creative tab: fir and acacia.
- Log turner: right click with the log turner on this block cycles orientation: up (0) -> east-west (4) -> north-south (8) -> up (0). Type bits are kept. Plays wood sound (at pitch 1.55 times scale) and damages nothing. Also fires a custom event handled by this block, so other mods' events can be consumed first.
- Drop: the log itself (no change).
- Fuel and burn: not read.

### 11. Quarter logs (BlockQuarterLog, 4 blocks)
- Original keys: extrabiomes.log.quarter (four blocks share the key with a bark-on variant). Proposed ids: quarter_log_nw (config 2209), quarter_log_ne (2211), quarter_log_sw (2212), quarter_log_se (2213).
- Each block has one bark corner (BarkOn NW, NE, SW, SE). The block is a quarter cylinder: one quarter of a log. Four of them placed in a 2x2 square form one full log cross-section.
- Shape of each block, the sub-box, and exact model boxes: not read (BlockQuarterLog 586 lines not read). Missing.
- Render: RenderQuarterLog (see below).
- Log turner: uses the same orientation cycle as the custom log, applied per quarter-log block.
- Join rule: not read. Missing. Unverified.
- Missing for the port: exact joining rule between neighbour quarter logs and what face shows bark or rings for each orientation (see RenderQuarterLog for the render side only).

### RenderQuarterLog (rendering rule, from the renderer)
- Inventory render: rotate 90 degrees about Y, translate -0.5 on all axes, then draw all six faces with the block's face index for each side (sides 0..5 down, up, north, south, west, east). Tint: when the renderer uses colour, the block's grass/foliage colour per metadata is applied.
- World render: orientation read from the metadata's bits 12.
  - orientation 4 (east-west axis): renders the 4 side faces with a flag set (faces are forced to 'full' on the normal axis).
  - orientation 8 (north-south axis): sets two faces to be drawn with a special mode (value 2 on the flip).
  - orientation 0 (up/down): default face shapes.
  - Then uses the base renderer with the flags, and resets all flags.
- Port: four quarter logs use the three orientations exactly; test on all six facings.

## Items

- LogTurner (item id 12870 default, key logturner). Stack size 1 (`super(id, 1, ...)`), no durability set here. Max stack 1. Creative tab yes. Texture: default item texture. Icon: default in the item sheet.
  - Right click on custom log or quarter log: cycles orientation (see Log turner above). Right click elsewhere: nothing.
  - Event: first posts a log-turner event; if handled by another listener, stop. Then checks block id == the wood block (amq.M, vanilla log) and turns it. Port: turn only custom and quarter logs; vanilla log is not in this mod's contract. Unverified whether the vanilla log branch is intended; list as oddity.
  - Max durability: not set in this class (no tool damage). Port: 1 use per click? No: no damage, infinite use.
  - Does not show in the item list when using tool effects (n() returns false, d_() returns true means item has an effect).
- ItemCatTail: max stack 95 (the `c(95)` call; port: stack 95 unverified as max stack vs durability).
- ItemCustomLeaves (base for autumn leaves item): MultiItemBlock, subtypes clamp to 3. Metadata to name: unlocalized name per type. Sets user-placed bit (bit 4) on placement.
- ItemCustomGreenLeaves: subtypes clamp to 2.
- ItemFlower: subtypes clamp to 7.
- ItemGrass: subtypes clamp to 4.
- ItemRedRock: subtypes clamp to 2.
- ItemSapling: subtypes clamp to 6 (unmarked type bits).
- Scarecrow and paste item ids (12871, 12872) exist in config but their registration is not in items handler (ItemHandler creates only the log turner). Scarecrow (Stuff.scarecrow) is set elsewhere (missing, module code outside this slice). Mark: unverified.

## Quicksand (module cautia BlockQuicksand)
- Original key: not read (module cautia). Proposed id: quicksand. Config 2214 (QUICKSAND).
- Material: sand-like (agi.p). Hardness 4.0 (`c(4.0F)`). Sound: amq.l (sand). Creative tab: yes (the mod tab).
- No collision/selection box (returns null). Walking into it calls the entity's sink method (entity.am() in the original, the 'entity inside block' slow-down); port: slow-sink behaviour.
- Renders as solid (isOpaque returns true).
- Texture: the mod texture atlas.
- Quicksand generator: QuicksandGenerator and WorldGenQuicksand (not read). Missing.
- Stuff.quickSand holds the block reference for other code.

## Handlers

- SaplingBonemealEventHandler: bonemeal on the sapling id (any sapling in this block class) grows the tree immediately (only server side), result set to allow. Port: same.
- SaplingFuelHandler: 100 furnace burn ticks per sapling id.
- TreeSoilRegistry (module summa): valid soil list is grass (amq.x), dirt (amq.y), and the mountain-ridge top block (amq.aD). Saplings grow only on these. Port: keep the same three soils in the shared registry.
- CreativeTab: tab class with icon = Stuff.scarecrow item if present, else the tab's default icon item.
- Stuff (API holder): fixed set of optional references: scarecrow, paste, planks, quick sand, red rock slab and double slab, wood slab and double slab, stairs (acacia, fir, red cobble, red rock brick, redwood), wall. Port: keep as optional handles in the mod's registry.
- BlockSettings / ItemSettings: id tables described in Shared rules. Port: fixed ids allowed; the id table is the only config.

## Textures (what is known)

| File in jar | Used for | Notes |
|---|---|---|
| extrabiomes/extrabiomes.png (terrain sheet via setTextureFile) | every block above | exact size and slot grid not read (missing) |

Atlas slot indices used in code: red rock brick 11, red cobble 12. Autumn leaves, green leaves, sapling, flower, grass, cat tail, leaf pile, logs use base indices plus metadata offset (leaves: base + 2*type + (fancy ? 1 : 0); sapling: base + type; flower: base + type; grass: base + type; custom log: base + type, ring face base + 16 + type). Exact base indices: unverified (in the block constructor calls, not read).

## Oddities and bugs

1. Log turner also turns the vanilla log (amq.M) when it is not a custom log. Recommendation: only turn this mod's logs; treat vanilla as out of scope.
2. Redwood sapling grows only as a huge (2x2) tree; a lone redwood sapling never grows. Recommendation: keep it (port parity) and note it, or add a 1x1 fallback (player choice not needed; decide: keep parity).
3. Sapling growTree search loops start at 0 and decrement, so the 2x2 search checks only offsets 0 and -1. That is the intended square search (cells at -1 and 0). Harmless.
4. Leaves decay search arrays are allocated per block (32768 ints) and never freed. Recommendation: allocate once in a shared helper or use a small local buffer.
5. Cat tail stack size uses `c(95)`: this sets max stack for the item, but the same number is read as durability in other places (unverified). Recommendation: treat as stack size 95 unless the contract says otherwise.
6. Tall grass `o()` computes temperature/humidity constants and ignores them, using a fixed colour (0.5, 1.0). Recommendation: fixed colour only; no biome tint.
7. Config zeroing: the family-zeroing rules (quarter logs, planks, red rock, wood slabs) silently disable whole families when one id is 0. Recommendation: in the port, ids are fixed; no zeroing.
8. Leaves decay range differs: autumn 4 wood / 1 chunk ring, green 6 wood / 7 chunk. Recommendation: keep both as listed.
9. Red rock `m()` returns hardness 2.0 for the cobble variant and the block default otherwise; the default value was not read. Unverified.
10. Quicksand calls entity sink method on every tick inside the block; the exact slow factor is unverified.

## Missing (for the next slice)

- BlockQuarterLog full body (joins, boxes, bark/ring face per orientation, turner rule specifics for quarter logs).
- BlockAutumnLeaves decay body after line 212, and its enum tail (sapling/type mapping).
- BlockGreenLeaves decay body after line 200 and enum tail.
- BlockCustomSapling enum tail (metadata mapping for item names).
- BlockHandler lines 200-310: quarter log names, custom log wood creation (hardness/sound), stairs/slabs/walls, red rock creation, quicksand creation and creative tab wiring.
- Lang/name strings for every block and item (shown names are unverified).
- Item icons and atlas base indices.
- Worldgen classes: CatTailGenerator, FlowerGenerator, LeafPileGenerator, WorldGen trees and QuicksandGenerator.
- Hardness/resistance for custom log and quarter logs.
