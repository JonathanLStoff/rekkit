# tconstruct: other4 (smeltery data, casting, crafting, tool station and forge logic, cooking, containers)

Source: the 1.7.10 build 1.8.8 build 991 registrations and logic, read as decompiled code in this pass. Amounts are millibuckets (mB), the unit of the mod's own liquid constants: ingot 144, ore 288, block 1296, nugget 16, stone 18, chunk 72. Numbers below are the values written in the registrations, not config-tuned values, unless marked.

## Smeltery heat and melting

- Fuel: lava held in a lava tank that touches the smeltery. Fuel is registered as lava with a value of 1300 and a heat of 80. Whether 1300 is burn units or millibuckets, and whether 80 is the heat, is decided by the fuel registry in the library, which this part does not read. Decision: lava is the only fuel for the smeltery; the lava tank drains as the smeltery heats.
- Heat loop: while fuel burns, each slot that holds a meltable item gains heat each tick at (internal temperature / 100), capped at ten times the internal temperature and at the item's melting point. The internal temperature is 20 when the structure is invalid, else the stored value.
- Melting point: each item's liquify temperature is multiplied by 10 when read. Items whose liquify temperature is at or below 20 never enter the heat loop (they stay at the start value and do not melt). Several registrations below use 0 or negative temperatures; under the heat loop as read they do not melt. Decision: keep the registered numbers as written and record the gap as an open question (see below); do not silently change them.
- Melt result: when an item reaches its melting point it is turned into its registered fluid and added to the molten pool if the pool has room; the slot is cleared and the pool is re-mixed (alloys below). A full pool keeps the item in its slot.
- Pool capacity: 1440 mB per smeltery block layer (seven layers maximum).
- Alloy mixing (applied when a melt is added): bronze = 16 x the bronze alloy setting from copper 48 + tin 16; alubrass = 16 x setting from aluminum 48 + copper 16; alumite = 16 x setting from aluminum 80 + iron 32 + obsidian 32; manyullyn = 16 x setting from cobalt 16 + ardite 16; pig iron = 144 x setting from iron 144 + emerald 640 + blood 80; obsidian = lava 1000 + water 1000 gives obsidian 288.
- The alloy setting values are config keys in the mod's config and are not read in this part; the default is recorded as the setting value on the item.

## Melting registrations (items and blocks, temperature, amount)

- Blood: raw meat block melts to blood at temperature 200 for 5 mB; the strange food item (meta 1) melts to blood at 80 for 160 mB (only when the meat block exists).
- Stone: pattern cast of stone (meta 1, cost-based amount), shards: stone 4 mB, iron 72, obsidian 72, cobalt 72, ardite 72, manyullyn 72, copper 72, bronze 72, alumite 72, steel 72 (all at temperature 0 for the shard meta).
- Blank patterns: alubrass at -50 for 144 (meta 1), gold at -50 for 288 (meta 2).
- Glue: glue block melts to glue fluid at 250 for 1296. Glue material item melts to glue 144 at 0.
- Ender pearl: ender at 250 for 4 pearls' worth. Ender metal block: ender 1000 at 50 (block melting into ender).
- Water: one water-type item melts into water at temperature 0 for 125 mB. Iron items and blocks (about 35 registrations) melt into iron at temperatures 0 to 200 for 54 to 4464 mB; gold items (about 10) into gold at 0 to 600 for 128 to 10368 mB. The per-item amounts are in the registrations and are the reference, not repeated here.
- Stone and glass: cobblestone 800 to 18 stone; stone bricks 800 to 18 stone; glass 625 to glass 1000; glass pane 350 to glass 250; stained glass (16 metas) 500 to glass 1000 and 350 to glass 250; end stone 800 to ender 5760.
- Obsidian: obsidian block 800 for 288 obsidian; the obsidian item 800; multi brick (metas 0, 4, 5) melt to iron, gold or obsidian at 600, 400, 800.
- Gravel ore: 600 to iron 288 (meta 0) and 400 to gold 288 (meta 1). Three ice-type blocks melt into water at temperature 75 for 1000, 500 and 250 mB.
- Crafted soil melts to stone 36 at 600.

## Casting: table

- Table casts (cast item, poured fluid, result, time): blank alubrass pattern from alubrass 144 at 80; blank gold pattern from gold 288 at 80; gem cast from alubrass 144 or gold 288 with an emerald result at 80; stone shard from stone 36 at 80 (the stone pattern as cast); emerald from emerald 640 casts into the gem cast at 80; glue from glue 144 at 50; blood from blood 160 at 50; glass pane from glass 250 at 80.
- Buckets: each molten fluid pours 1000 mB into its bucket (cast uses the empty bucket; the bucket is used up) at 10 time units. Water and lava buckets the same way. The thermal-foundation bucket is used for ender when that mod is present.
- Pattern casts: for every pattern output with a cast, alubrass 144 and gold 288 poured give the pattern item at 50 (the pattern is kept, not used up). For each of the ten liquid metals listed (iron, copper, cobalt, ardite, manyullyn, bronze, alumite, obsidian, steel, pig iron), the metal cast item is poured with fluid amount = (pattern cost x 144 / 2) at 50, and the pattern is kept. Melt-back of those items is registered at temperature 0 with the same amount.
- Ender: ender 250 cast into the ender cast (meta 10) and the gem cast (meta 26) at 50.
- Ingot shape cast: alubrass 144 or gold 288 into the ingot cast with four shapes (stick, pick-like base item, stone shard, metal rod) at 50; the ingot cast is kept.
- Full guard cast: alubrass 144 or gold 288 into the full guard cast at 50 for the full guard item.
- Gold: gold 128 casts a gold nugget-style item and gold 1152 casts a gold ingot-type item and a gold head (when the head exists) at 50; all used up (not kept) with the item's own cast (the second item in each pair is the cast, kept).
- When the first-building option is on: copper 144, tin 144, aluminum 144, cobalt 144, ardite 144, manyullyn 144, bronze 144, alubrass 144, alumite 144, steel 144 pour into the ingot cast at 50 (ingot cast kept).

## Casting: basin

- Basin recipes (result, fluid, extra item, time 100; the extra item is consumed when given):
  - iron block from iron 1296; gold block from gold 1296;
  - with the first-building option: copper, tin, aluminum, cobalt, ardite, bronze, alubrass, manyullyn, alumite, steel blocks from 1296 of each;
  - obsidian block from obsidian 288; clear glass from glass 1000; stone 144 (stone-type result); stone slab from stone 72 with cobblestone; emerald block from emerald 5760; speed block (meta 0) from tin 16 with a stone-brick item.
  - With the end-stone option: end stone from ender 50 with obsidian, and from ender 250 with sandstone.
  - Ender block from ender 1000; glue block from glue 1296.

## Crafting table recipes (smeltery and glass)

- Stained glass: 8 blocks from clear glass in a ring with one dye (16 colours); 1 block shapeless from a dye and clear glass; the same for the stained glass pane; the un-dyed glass block and pane recipes in the list.
- Glass pane: 16 panes from 9 clear glass.
- Seared bricks (material meta 2 and the nether variant meta 37) build the smeltery (three shapes: full, tower, small), the lava tank (three shapes with glass), the seared block (three shapes), and the casting channel (4 per craft).
- Speed slabs: 6 per craft from 3 of each speed block meta 0 to 6.
- Seared slabs: 6 per craft from 3 of each smeltery and seared block variant (smeltery meta 2, 4, 5, 6, 8, 9, 10, 11).
- Other: 3 glass-like item from 3 clear glass in a shape; ore block from glass blocks and quartz and wood slabs; a glass-block-with-obsidian-and-glowstone-style recipe for the crafting slab item (as listed).

## Ore dictionary melting (every metal fluid type except water, stone, emerald, ender, glass, slime and obsidian; obsidian has its own table)

- nugget: melts at -100 for 16; casts in the table: pattern cast (meta 27) with alubrass 144 or gold 288 (kept); the nugget cast from 16 mB at 40 (used up).
- ingot: melts at -50 for 144; table casts as above.
- dust: -75 for 144 (obsidian: 36).
- crystalline: -50 for 144.
- ore: 0 for 288 (ingot-per-ore setting, default 2 ingots per ore; the mod's setting is read at run time).
- nether ore: 75 for twice that; dense ore: 75 for three times; poor ore: 75 for 16 x the ore setting.
- block: melts at 100 for 1296 (obsidian block: 288); the block casts into the basin at 1296 (time 100).
- Tool-part fluid types register a pattern material for ingot (value 2) and block (value 18).
- Compressed cobblestone (1x to 4x): stone 18 x 9^n at 0. Compressed sand 1x and 2x: glass 9000 and 81000 at 175.

## Tool station: build and rename

- Output slot 0 receives the built tool when the tool slot (slot 1) holds a tool part set. Slots 2 and 3 are the extra inputs; slot 1 is the tool base.
- If slot 1 already holds a modifiable tool: with no modifiers the copy passes through; with inputs, the modifiers apply and the result replaces the output.
- The output is cleared when a built tool would duplicate the existing built marker.
- Name: a non-empty name is applied as a rename (only if the tool allows it).
- The forge variant has three modifier inputs (slots 2 to 4) and the same rules; the tool station has two (slots 2 and 3).

## Part builder (part crafter)

- Two pattern inputs (slots 0 and 1) and two material inputs (slots 2 and 3). Output slots 4 and 5 (top part) and 6 and 7 (bottom part); the top output uses the first pattern and material slots, the bottom the second.
- A part is built only when its output slots are empty; the part's material cost is the pattern's cost divided by the material's value, rounded up, and is consumed from the material slot when the part is taken.
- A top part is built from pattern 0 and material 2 when the top slots are empty; the bottom from pattern 1 and material 3.
- The flags record when a part has been crafted and not yet taken: a crafted top keeps its slots until both top outputs are empty.
- Decision: keep the cost rule as written (ceiling of cost / value), so a part never costs zero material when the pattern has a cost.

## Frypan and furnace cooking

- Frypan: cooks up to 8 items (slots 2 to 9) into the registered result; results stack into the output slots where they fit, else fill an empty slot; each craft takes one input item. Fuel burns while the frypan is active.
- Furnace: smelts the input (slot 0) into slot 2 using the furnace registry; takes one input per smelt; the result stacks up to the result's max stack size and the slot's limit. Fuel in slot 1; slot 2 is output only; slot 0 and slot 1 accept fuel and input from the sides as the furnace's side rules say.

## Containers (screen slots, from the screen code)

- Tool station: tool slot at (225, 38) (only tool items); input slots at (167, 29), (149, 38), (167, 47); player inventory 3x9 at x 118 + 18k, y 84 + 18i, hotbar at y 142.
- Tool forge: tool slot at (225, 38); inputs at (167, 29), (169, 29), (167, 47), (149, 47); player inventory at x 118 + 18k; hotbar at y 142.
- Crafting station: crafting grid 3x3 at offset + 18k, 17 + 18i; result at (94 + offset, 35); player inventory at offset x 84 + 18k as per the container; chest slots at x 8 + 18k, y 19 + 18i (chest rows).
- Furnace: input (56, 17), fuel (56, 53), output (116, 35); player inventory at x 8 + 18k, y 84 + 18i; hotbar at y 142.
- Frypan: fuel-ish slot 1 at (26, 45); slot 2 to 9 cooking grid at (70 + 18x, 27 + 18y); player inventory at x 8 + 18k, y 84 + 18i.
- Part crafter: pattern slots 0 and 1 at (40, 27), (40, 45); material slots 2 and 3 at (58, 27), (58, 45); output slots 4 to 7 at (102, 27), (120, 27), (102, 45), (120, 45); player inventory at x 8 + 18k, y 84 + 18i.
- Part crafter with chest: pattern slots (156, 27), (156, 45); material slots (174, 27), (174, 45); outputs (218, 27), (236, 27), (218, 45), (236, 45); chest of patterns 6 by 8 at x 8 + 18r, y 30 + 18c; player inventory at x 124 + 18k, y 84 + 18i.
- Pattern shaper: input at (48, 35), output at (106, 35) (take only); player inventory at x 8 + 18k, y 84 + 18i.
- Pattern chest: 10 by 4 (up to 40) pattern slots at x 8 + 18r, y 18 + 18c; player inventory at x 17 + 18k, y 86 + 18i.
- The screens' pixel positions are as the containers set them; the GUI drawings are the block entity worker's concern.

## Other

- Battlesign text, the crafting slab, furnace slab and equip block logic were not read in this pass: they are left to the block and block entity parts.

## Open questions

- Melting temperature at or below 20: the heat loop skips such items. Decision: keep the registration values, do not change them; the smelting ticket must confirm in play that registered zero-temperature items melt, and if not, raise the registered temperature to 21 and record it here.
- The alloy setting values and the ore-per-ingot setting are config keys: defaults recorded as read; the config worker owns the keys.
- The fuel value (1300) and heat value (80) meaning: decided as burn-units and heat, to be checked against the fuel registry.
- Pattern cost and material value come from the pattern builder in the library (not in this part). Part-builder cost rule uses that value as read here.
- The tool and part item classes and block classes in this range are other parts' work; this part only names what the stations and recipes consume.
