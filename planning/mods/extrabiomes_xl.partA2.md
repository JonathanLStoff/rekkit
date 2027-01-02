# ExtrabiomesXL 3.11.0 outline, part A2 (gap fill for part A)

Working id: extrabiomes_xl (final mod id rustybiomes_xl). Source: assets/decompiled/ExtrabiomesXL-universal-1.4.7-3.11.0 and the en_US language file in the jar. Written in plain words; no Java copied. Read in this slice: BlockQuarterLog (all 586 lines), BlockHandler 38-56, 57-68, 168-309, BlockAutumnLeaves (all), BlockGreenLeaves (all), BlockCustomLog (all), BlockCustomSapling 47-56 and 186-210, BlockRedRock (all), BlockQuicksand (all), BlockLeafPile (all), ItemCatTail (all), en_US.xml (all). Not read: BlockCatTail, BlockFlower, BlockTallGrass, ItemLogTurner, ItemCustomLeaves, the module-level worldgen classes, the lang files other than en_US.

## 1. Quarter logs (BlockQuarterLog, 4 blocks)

### Blocks and metadata
- Four block instances, one per bark corner: NW, NE, SW, SE. Each block is one quarter of a two-by-two log cross-section. Placement of all four together gives a full log.
- Config ids: QUARTERLOG0 = NW 2209, QUARTERLOG1 = NE 2211, QUARTERLOG2 = SW 2212, QUARTERLOG3 = SE 2213. Created only when all four ids are above zero and the summa module is on (no zeroing family rule needed in the port).
- Texture base index 144 for all four blocks (constructor index).
- Metadata bits 0-1: type. 0 = REDWOOD, 1 = FIR, 2 = OAK. Type values above 2 are read as 0.
- Metadata bits 2-3 (value 12 mask): axis orientation, the same scheme as vanilla logs. 0 = vertical (up/down axis), 4 = east-west axis, 8 = north-south axis.
- Lang names: log.quarter.0 "Redwood Log", log.quarter.1 "Fir Log", log.quarter.2 "Oak Log". The name is the same for all four corners; the corner is not in the name.
- Hardness 2.0. Resistance = vanilla log explosion resistance x 5 (unverified: value of vanilla log resistance in 1.4.7 read as 2.0, so 10.0). Material: wood. Harvest: axe, level 0. Burn 5 / 5 (flammability 5, fire spread 5). Ore dictionary logWood. Creative tab: yes (mod tab, 3 types x 4 corners listed, no tab check in the list call).
- Unverified: meaning of the call r() in the block setup (kept as "unverified flag, probably the vanilla log default").

### Drops and pick
- Breaking any corner drops one item of the SE corner block (the drop routine always returns the SE id), count 1, no chance roll.
- Damage of the dropped item: the quarter log does not override the damage-dropped hook, so it inherits the wood-log hook. If that hook keeps type bits (vanilla logs do), the drop keeps its type. Unverified; port: drop the same type.
- Pick block: SE corner id, damage as above (sets the item id field to the SE corner).
- Port rule: every corner drops the SE item. Keep this (parity), but the port must make sure the dropped item is a quarter log of the same type.

### Texture index
Atlas cell = 144 + offset + 2 x type, where type 0..2 (0 for values above 2). Offset comes from the bark corner and the orientation, per side.
Side numbering: 0 = bottom, 1 = top, 2 = north, 3 = south, 4 = west, 5 = east.

| Corner | Orientation | bottom | top | north | south | west | east |
|---|---|---|---|---|---|---|---|
| NW | vertical (0) | 16 | 16 | 1 | 48 | 0 | 49 |
| NW | east-west (4) | 48 | 1 | 49 | 0 | 17 | 16 |
| NW | north-south (8) | 48 | 0 | 17 | 16 | 1 | 49 |
| NE | vertical (0) | 17 | 17 | 0 | 49 | 48 | 1 |
| NE | east-west (4) | 49 | 0 | 1 | 48 | 16 | 17 |
| NE | north-south (8) | 49 | 1 | 16 | 17 | 49 | 1 |
| SE | vertical (0) | 33 | 33 | 48 | 1 | 49 | 0 |
| SE | east-west (4) | 0 | 49 | 48 | 1 | 33 | 32 |
| SE | north-south (8) | 1 | 49 | 32 | 33 | 48 | 0 |
| SW | vertical (0) | 32 | 32 | 49 | 0 | 1 | 48 |
| SW | east-west (4) | 1 | 48 | 0 | 49 | 32 | 33 |
| SW | north-south (8) | 0 | 48 | 33 | 32 | 0 | 48 |

Which cells are bark and which are ring: unverified. The custom log uses +16 for ring faces, and the quarter log tables use 16/17/48/49 on several faces, so the +16 row is probably the ring row. Port: take the table as the atlas cell map and check it against the rendered result in the game.

### Shape and join
- Shape per block (the quarter cylinder boxes): the model boxes are in the renderer class, not read here. Unverified.
- Render id: set at load by the mod's renderer registration (quarter-log renderer). The renderer uses the orientation bits to pick faces (see part A render section).

### Join rule (placement only, not on neighbour change)
When a quarter log is placed, its corner is changed once, based on the four same-type, same-orientation neighbours on the plane perpendicular to its axis. The neighbour's corner decides the new corner of this block. The rule is checked in this order; the first match wins and the placement ends.

- Vertical (axis up/down): north neighbour NW -> this becomes SW; north NE -> SE. East neighbour NE -> NW; east SE -> SW. South neighbour SW -> NW; south SE -> NE. West neighbour NW -> NE; west SW -> SE.
- North-south axis: up neighbour NW -> SW; up NE -> SE. East neighbour NE -> NW; east SE -> SW. Down neighbour SW -> NW; down SE -> NE. West neighbour NW -> NE; west SW -> SE.
- East-west axis: north neighbour SW -> SE; north NE -> NW. Up neighbour NW -> SE; up NE -> SW. South neighbour SE -> SW; south NW -> NE. Down neighbour SW -> NE; down SE -> NW.

A neighbour counts only if its metadata equals this block's metadata (same type and same orientation). Only this block changes; neighbours are not updated. Port: keep the rule for placement; "same metadata" means same type and axis.

### Log turner on quarter logs
- Each corner block has its own turner handler. The turner only acts when the clicked block is that exact corner block. It then sets handled (so no other turner logic runs on it), plays the wood step sound at pitch 1.55 x the wood sound pitch, and on the server only:
- Orientation cycle: vertical -> east-west -> north-south -> vertical. Type bits are kept.
- The corner changes only on the step back to vertical (north-south -> vertical): SW -> NE -> NW -> SE -> SW. Three turns per corner change.
- No durability use. Works in creative and survival.

## 2. Custom log (BlockCustomLog) (part A section 10 checked)
- Hardness 2.0. Resistance = vanilla log resistance x 5 (same as quarter log). Material wood. Harvest axe level 0. Burn 5 / 5. Ore dictionary logWood. Creative tab: yes, fir and acacia (2 entries).
- Metadata: bits 0-1 type, FIR = 0, ACACIA = 1 (values above 1 read as 0). Bits 2-3 (value 12) orientation (vertical 0, east-west 4, north-south 8).
- Texture: ring faces are the faces along the axis (bottom and top for vertical; east and west for east-west; north and south for north-south). Ring cell = base 97 + 16 + type. Bark cell = base 97 + type. Base index 97.
- Turner: same cycle as the quarter log (vertical -> east-west -> north-south -> vertical), type bits kept, sound as above, handled. No corner change.
- Drop: the log itself (drop id is this block), count 1.
- Lang: log.0 "Fir Log", log.1 "Acacia Log".

## 3. Leaves: decay, drops, tint, enums

### Shared leaf rules (both leaf blocks)
- Metadata: bits 0-1 type (2 bits). Bit 4 (value 4) user-placed: never decays. Bit 8 (value 8) decaying.
- Material: leaves material. Hardness 0.2. Light opacity 1. Sound: grass. Fast graphics flag false (fancy graphics checked at render). Burn 30 / 60. Ore dictionary treeLeaves. Creative tab: yes (variants listed in metadata order).
- Shears: always works. Returns one leaf block with the type bits only (bits 4 and 8 cleared).
- Random tick: decay pass runs only if the block is decaying and not user-placed.
- Placement, and the break of a neighbour: a block break (or a placement of the leaf itself, for the leaf placed) sets the decay bit on the 3x3x3 neighbours. The decay pass only runs when the area is loaded: autumn checks a cube of radius 5, green a cube of radius 7 (see each leaf below).
- Decay pass (both): if the area is not loaded, nothing happens (the leaf keeps the decay bit and waits). Otherwise a wood-distance search: every block is marked 0 if it is wood (autumn: wood test; green: sustains-leaves test), -2 if leaf, -1 otherwise. Then 4 rounds: a leaf next to a cell at distance (round - 1) gets the round number. After 4 rounds, if the leaf itself has a distance (0-4), the decay bit is cleared and the leaf stays. If not, the leaf is removed: it runs the drop routine once (chance-based drops below), then becomes air.
- Port: the wood-test and the search are equal in outcome: a leaf survives if a wood block is within 4 leaf-steps.

### Autumn leaves (BlockAutumnLeaves), corrected
- Block index 3 (texture base), config 2200. Type enum, metadata: BROWN 0, ORANGE 1, PURPLE 2, YELLOW 3. Types above 3 clamp to 3.
- Texture cell = base + 2 x type + (1 if fancy graphics else 0).
- Decay search: wood cube +/-4 (9 x 9 x 9), chunk-loaded check +/-5, 4 rounds. Survives within 4 leaf-steps of wood.
- Harvest and decay drops (one routine, run once when a leaf is broken or removed by decay):
  - Sapling: 1 in 20 chance. Item = the variant sapling (id from the sapling element, which is the mod's sapling block) with damage = sapling metadata of this variant (brown 0, orange 1, purple 2, yellow 3 in the sapling enum, i.e. the same numbers).
  - Apple: 1 in 200 chance, count 1, damage 0. Item id: an int constant from the item class (the name of the apple item is unverified; it is the Item-class apple entry, probably the red apple, not confirmed).
- No other drop. Breaking a leaf does not drop the leaf block itself (the item id returned is the sapling). Unverified: whether the base "quantity" hook (1 in 20 count) also runs; it is overridden by the drop routine, so assume it does not.
- Shears: returns the leaf block with type bits (unmarked).
- Tint: this class defines no colour method. Colour is whatever the base leaf class gives (unverified). Part A said "fixed colour per type": that was not in the code; corrected here.
- Texture cell 1 cycle per type (two cells per type: plain and fancy).

### Green leaves (BlockGreenLeaves), corrected
- Block index 80 (texture base), config 2204. Type enum, metadata: FIR = 0, REDWOOD = 1, ACACIA = 2. Types above 2 read as 0.
- Texture cell = base + 2 x type + fancy flag.
- Decay search: wood cube +/-6 (13 cube), chunk-loaded check +/-7, 4 rounds. Survives within 4 leaf-steps of a sustain block (the sustain test). Correction: part A said distance 6; the rounds are 4.
- Drops: sapling 1 in 20 chance (type sapling: FIR -> fir sapling, REDWOOD -> redwood sapling, ACACIA -> acacia sapling; sapling damage: fir 4, redwood 5, acacia 6). No apple, no other drop.
- Shears: leaf block with type bits.
- Tint (corrected):
  - FIR: fixed default foliage colour (no biome lookup).
  - ACACIA: fixed arid colour ramp at temperature 0.9, humidity 0.1 (the foliage colour map lookup).
  - REDWOOD: biome foliage colour smoothed over the 3x3 block-column around the block (average of nine foliage colours).
  Part A had fir and acacia swapped and fir described as cold: both wrong.
- Item colour: type bits only (no biome lookup).

## 4. Cat tail item and leaf pile

- Cat tail item: stack size 95 is the value passed in the item constructor. The call is the item's max-stack setter (most likely, unverified; the other setter with the same letter is the durability setter). Decision for the port: stack size 95 (parity), recorded as unverified; if the contract says durability, switch.
- Leaf pile (BlockLeafPile), corrected:
  - Box: full width and depth, height 0.015625 (1/64 block, i.e. 0.25 pixel at 16-pixel scale). Thinner than a pixel.
  - Material: 'agi.l' (the plant/ground-cover material). Hardness 0.0. Resistance not set (default). Sound grass. Burn 30 / 60. Texture index 64. Block id config 2205. Creative tab: yes.
  - Placement: replaceable (yes), not opaque, no collision (collision box returns null), not a normal cube.
  - Ground: the block below must be grass or dirt; checked on the neighbour update and on random tick; if not, the leaf pile breaks (drops nothing extra, sets air).
  - Tint: biome colour at (x, z) from the biome lookup (the same value the grass uses; exact map unverified). Item colour: fixed constant (unverified value).
  - Worldgen: a leaf pile generator is registered on the block id (class not read).

## 5. Red rock (BlockRedRock), corrected

- Block index 2 (atlas base for stone-like), config 254 (terrain gen, must be below 256).
- Metadata: RED_ROCK 0, RED_COBBLE 1, RED_ROCK_BRICK 2. Types above 2 read as 2.
- Atlas: red rock = 2, red cobble = 12, red rock brick = 11.
- Hardness: 1.5 for all three (corrected; part A said cobble 2.0 and others default). Resistance: 2.0 for all three (the cobble value is set explicitly to 2.0; the others use the same 2.0 field). Material: stone. Harvest: pickaxe, level 0. Sound: default stone.
- Drops: the brick drops brick meta; red rock AND red cobble both drop the red cobble item (meta 1). Breaking red rock gives red cobble, not red rock (parity; note this as an oddity).
- Creative tab: all three. Item: a multi-item block item with names clamped to 2.
- Biome: added as a terrain block to the mountain ridge biome (terrain gen).
- Lang: redrock.0 "Red Rock", redrock.1 "Red Cobblestone", redrock.2 "Red Rock Brick".
- Slab and stairs names: redrockslab.redrock "Red Rock Slab", redrockslab.redcobble "Red Cobblestone Slab", redrockslab.redrockbrick "Red Rock Brick Slab"; stairs.redcobble "Red Cobblestone Stairs", stairs.redrockbrick "Red Rock Brick Stairs"; wall.0 "Red Cobblestone Wall". Shapes of slab/stairs/wall are in the fabrica module (not read).

## 6. Sapling enum (checked, matches part A)
- BlockCustomSapling type enum: BROWN 0, ORANGE 1, PURPLE 2, YELLOW 3, FIR 4, REDWOOD 5, ACACIA 6. Metadata bits 0-2 (mask 7), bit 8 marked.
- Creation: block index 16, config 2207, hardness 0.0, sound grass, material plant, not opaque, creative tab all seven, ore dictionary treeSapling for all subblocks, fuel 100 (per sapling id), bonemeal handler.
- Growth check: needs light above the sapling, then 1 in 7 per random tick: first pass sets the mark bit, second pass grows a tree.
- Element names for the saplings (lang): sapling.0 "Brown Autumn Sapling", .1 "Orange Autumn Sapling", .2 "Purple Autumn Sapling", .3 "Yellow Autumn Sapling", .4 "Fir Sapling", .5 "Redwood Sapling", .6 "Acacia Sapling".

## 7. Quicksand (module cautia), corrected

- Config 2214. Material: the sand-like material (agi.p). Hardness 4.0. Resistance not set (default). Sound: sand. Texture index 1. Creative tab: mod tab.
- No collision box (returns null): walking into it does not stop the player by the block shape.
- Opaque: yes (the block reports solid, so the face next to it is hidden).
- Entity collision: each tick the entity inside the block calls its web-type slowdown routine. The slow factor is the entity routine's value, not read here (unverified). Port: use the same slowdown as the cobweb in the port's engine; record the factor as unverified.
- Lang: quicksand "Quicksand".

## 8. Flower, tall grass, cracked sand, cat tail: names only (lang)
- Flower lang: flower.0 "Autumn Shrub", .1 "Hydrangea", .2 "Buttercups" (not "orange flower" as in part A), .3 "Purple Flower", .4 "Tiny Cactus", .5 "Root", .6 "Toad Stool", .7 "Cala Lilies".
- Tall grass lang: tallgrass.0 "Brown Grass", .1 "Short Brown Grass", .2 "Dead Grass", .3 "Tall Dead Grass", .4 "Dead Yellow Grass".
- Cracked sand: "Cracked Sand". Cat tail: "Cattail". Leaf pile: "Leaf Pile".
- Autumn leaves: "Brown Autumn Leaves", "Orange Autumn Leaves", "Purple Autumn Leaves", "Yellow Autumn Leaves".
- Green leaves: "Fir Leaves", "Redwood Leaves", "Acacia Leaves".
- Planks: "Redwood Planks", "Fir Wood Planks", "Acacia Wood Planks". Wood slab: "Acacia Wood Slab", "Fir Wood Slab", "Redwood Slab". Wood stairs: "Acacia Wood Stairs", "Fir Wood Stairs", "Redwood Stairs".
- Items: "Log Turner" (logturner), "Cactus Paste" (paste), "Scarecrow" (scarecrow).

## 9. Full names table (en_US; other locales exist in the jar: de_DE, fr_FR, it_IT, pt_BR, pt_PT, ru_RU; not read)
Keys follow the pattern tile.extrabiomes.<name>.<meta>.name. Names above are the complete en_US set for blocks and items.

## 10. Corrections to part A

1. Green leaves type order is wrong in part A: FIR = 0, REDWOOD = 1, ACACIA = 2 (not acacia 0, fir 1, redwood 2).
2. Green leaves tint is wrong in part A: fir is the default fixed foliage colour, acacia is the arid ramp (0.9, 0.1), redwood is biome-smoothed. Part A said fir cold and acacia default.
3. Green leaves decay distance is wrong in part A: 4 rounds (not 6). Wood cube is +/-6, chunk check +/-7.
4. Autumn leaves decay chunk check is +/-5 (part A's "1 chunk ring" is not right). Autumn wood cube is +/-4, 4 rounds (part A correct on 4).
5. Autumn leaves have no colour method (part A said fixed per type). Colour is the base class default (unverified).
6. Autumn leaves drop: only sapling (1 in 20, with damage) and apple (1 in 200). The harvest does not drop the leaf block; part A's "second harvest drop" line is wrong.
7. Red rock hardness is wrong in part A: 1.5 for all three types. Resistance is 2.0 for all. Breaking red rock drops red cobble (part A was right about the drop).
8. Quarter log drop is always the SE corner block (part A had it right); the join rule and the full orientation table are now given (part A said not read).
9. Custom log hardness: 2.0 and resistance vanilla log x 5 (part A said unverified).
10. Leaf pile height 0.015625 is right (1/64 block). Part A's "1 px = 0.25 px" wording is muddled: 1/64 block is 0.25 pixel.
11. Quicksand: no collision (null box) and opaque (true) are right; hardness 4.0 right. Slow factor still unverified.
12. Cat tail stack size 95: the value is set in the item constructor; setter meaning unverified (see section 4). Keep 95 for parity.
13. Flower name for meta 2 is "Buttercups", not "orange flower".
14. Autumn decay trigger: a block break marks the 3x3x3 neighbours; placement of a leaf also marks it. Part A said any block update: narrower than that.

## Unverified (could not confirm in this slice)
- Apple item id (the constant on the item class): probably the red apple, not confirmed.
- Quarter log damage on drop (whether the wood-log hook keeps type bits).
- Meaning of the r() calls in block setup (quarter, custom log, leaves) and of b(true) on leaves and leaf pile.
- Bark versus ring cell of each quarter-log face (table given, mapping unverified).
- Quicksand slowdown factor; the cobweb-like routine it calls.
- Biome lookup maps used by the leaf pile tint and by the redwood tint (the exact colour map).
- Cat tail item setter meaning (max stack vs durability).
- Autumn leaves colour from the base class.
- Log turner item behaviour for vanilla logs (part A oddity 1): the item class was not read.
- BlockCatTail, BlockFlower, BlockTallGrass, worldgen classes: not read in this slice.
