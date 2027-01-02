# tconstruct, part other6 (recipe tables, partial)

Source: TConstruct 1.7.10 build 991 (decompiled tree, one version only). Read this pass: the drying rack registration, the smeltery melting, alloy and casting registrations, the smeltery and tool crafting grids, the part builder and chisel registrations, the material table, the modifier registrations and the alloy config defaults. The world-class list (ore berries, strange food, world renderers, spawn egg, mining explosion) is not read in this pass and is listed at the end.

Values are game-behaviour facts. Ids are snake_case. Unconfirmed vanilla items and blocks are written as `vanilla <role> (srg field_xxx, name not confirmed)`.

## 1. Drying rack (7 entries, all 6000 ticks)

| input | time (ticks) | result |
|---|---|---|
| vanilla raw beef (srg field_151082_bd) | 6000 | jerky meta 0 |
| vanilla raw chicken (srg field_151076_bf) | 6000 | jerky meta 1 |
| vanilla raw meat, meta 2 (srg field_151147_al, name not confirmed) | 6000 | jerky meta 2 |
| vanilla raw fish (srg field_151115_aP) | 6000 | jerky meta 4 |
| vanilla rotten flesh (srg field_151078_bh) | 6000 | jerky meta 5 |
| strange_food meta 0 | 6000 | jerky meta 6 |
| strange_food meta 1 | 6000 | jerky meta 7 |

Jerky is the drying rack's output item, metas 0-7 used by these entries.

## 2. Smeltery melting (entry counts in brackets)

Temperature is the melting point in degrees as the smeltery reads it. Entries given as `base + N` use the fluid's base temperature, which is not found (FluidType not read).

### Explicit items
| item | fluid | mB | temperature |
|---|---|---|---|
| vanilla rotten flesh (field_151078_bh, block form of meat) | blood | 5 | 200 |
| strange_food meta 1 | blood | 160 | 80 |
| tool shard meta 1 (stone) | stone | 4 | base stone + 0 |
| tool shard meta 2 (iron) | iron | 72 | base iron + 0 |
| tool shard meta 6 (obsidian) | obsidian | 72 | base obsidian + 0 |
| tool shard meta 10 (cobalt) | cobalt | 72 | base cobalt + 0 |
| tool shard meta 11 (ardite) | ardite | 72 | base ardite + 0 |
| tool shard meta 12 (manyullyn) | manyullyn | 72 | base manyullyn + 0 |
| tool shard meta 13 (copper) | copper | 72 | base copper + 0 |
| tool shard meta 14 (bronze) | bronze | 72 | base bronze + 0 |
| tool shard meta 15 (alumite) | alumite | 72 | base alumite + 0 |
| tool shard meta 16 (steel) | steel | 72 | base steel + 0 |
| blank pattern meta 1 (x4) | aluminum brass | 144 | -50 |
| blank pattern meta 2 (x4) | gold | 288 | -50 |
| materials meta 36 (glue) | glue | 144 | 0 |
| vanilla ender pearl (field_151079_bi, x4) | ender | 250 | 0 |
| metal block meta 10 (ender metal) | molten ender | 1000 | 50 |
| vanilla water item (field_151126_ay, meta 0) | water | 125 | 0 |
| vanilla iron item (field_151033_d) | iron | 144 | 0 |
| vanilla iron item (field_151111_aL) | iron | 576 | 0 |
| vanilla iron item (field_151133_ar, bucket) | iron | 432 | 0 |
| vanilla iron item (field_151143_au) | iron | 720 | 0 |
| vanilla iron item (field_151108_aI) | iron | 720 | 0 |
| vanilla iron item (field_151109_aJ) | iron | 720 | 0 |
| vanilla iron item (field_151140_bW) | iron | 1440 | 50 |
| vanilla iron item (field_151139_aw) | iron | 864 | 0 |
| vanilla iron item (field_151066_bu) | iron | 1008 | 0 |
| vanilla iron item (field_151097_aZ) | iron | 288 | 0 |
| vanilla emerald (field_151166_bC) | emerald | 640 | -50 |
| materials meta 38 (ardite ingot) | ardite | 144 | 0 |
| materials meta 39 (cobalt ingot) | cobalt | 144 | 0 |
| materials meta 40 (aluminum ingot) | aluminum | 144 | 0 |
| materials meta 41 (manyullyn ingot) | manyullyn | 144 | 0 |
| materials meta 42 (aluminum brass ingot) | aluminum brass | 144 | 0 |
| vanilla iron item (field_151019_K) | iron | 288 | 0 |
| vanilla iron item (field_151040_l) | iron | 288 | 0 |
| vanilla iron item (field_151037_a) | iron | 144 | 0 |
| vanilla iron item (field_151035_b) | iron | 432 | 0 |
| vanilla iron item (field_151036_c) | iron | 432 | 0 |
| vanilla gold item (field_151013_M) | gold | 288 | 0 |
| vanilla gold item (field_151010_B) | gold | 288 | 0 |
| vanilla gold item (field_151011_C) | gold | 144 | 0 |
| vanilla gold item (field_151005_D) | gold | 432 | 0 |
| vanilla gold item (field_151006_E) | gold | 432 | 0 |
| vanilla gold item (field_151153_ao, meta 0) | gold | 1152 | 250 |
| vanilla gold item (field_151153_ao, meta 1) | gold | 10368 | 600 |
| vanilla gold item (field_151060_bw) | gold | 128 | -20 |
| vanilla gold item (field_151150_bK) | gold | 128 | -20 |

Iron and gold items on the explicit list above are the ones the code registers with a fluid type; those tagged `iron`/`gold` take the fluid's base temperature plus the listed offset where the code uses the fluid type form, otherwise the fixed value shown.

### Blocks (explicit)
| block | fluid | mB | temperature |
|---|---|---|---|
| vanilla iron ore (field_150366_p, name inferred) | iron | 288 | 600 |
| vanilla gold ore (field_150352_o, name inferred) | gold | 288 | 400 |
| gravel ore meta 0 | iron | 288 | 600 |
| gravel ore meta 1 | gold | 288 | 400 |
| vanilla iron block (field_150339_S, name inferred) | iron | 1296 | 600 |
| vanilla gold block (field_150340_R, name inferred) | gold | 1296 | 400 |
| vanilla obsidian (field_150343_Z) | obsidian | 288 | 800 |
| vanilla ice (field_150432_aD) | water | 1000 | 75 |
| vanilla packed ice (field_150433_aE) | water | 500 | 75 |
| vanilla snow block (field_150431_aC) | water | 250 | 75 |
| vanilla glass (field_150354_m) | glass | 1000 | 625 |
| vanilla glass (field_150359_w, pane-type block) | glass | 1000 | 625 |
| vanilla glass pane (field_150410_aZ) | glass | 250 | 625 |
| vanilla cobblestone (field_150348_b) | stone | 18 | 800 |
| vanilla cobblestone variant (field_150347_e, compressed cobblestone) | stone | 18 | 800 |
| vanilla emerald block (field_150475_bE) | emerald | 5760 | 800 |
| vanilla emerald-like block (field_150412_bA) | emerald | 1280 | 800 |
| glue block | glue | 1296 | 250 |
| craft soil meta 1 (sand) | stone | 36 | 600 |
| clear glass | glass | 1000 | 500 |
| glass pane | glass | 250 | 350 |
| multi brick meta 4 (iron brick) | iron | 144 | 600 |
| multi brick fancy meta 4 | iron | 144 | 600 |
| multi brick meta 5 (gold brick) | gold | 144 | 400 |
| multi brick fancy meta 5 | gold | 144 | 400 |
| multi brick meta 0 (obsidian brick) | obsidian | 288 | 800 |
| multi brick fancy meta 0 | obsidian | 288 | 800 |
| vanilla ore block (field_150411_aY) | iron | 54 | 0 |
| vanilla block (field_150443_bT) | iron | 288 | 0 |
| vanilla block (field_150445_bS, x4) | gold | 288 | 0 |
| vanilla block (field_150448_aq) | iron | 54 | 0 |
| vanilla block (field_150318_D) | gold | 144 | 0 |
| vanilla block (field_150319_E) | iron | 144 | 0 |
| vanilla block (field_150408_cc) | iron | 144 | 0 |
| vanilla block (field_150381_bn) | obsidian | 576 | 0 |
| vanilla dispenser-type block meta 0-2 (field_150467_bQ) | iron | 4464 | 200 |
| vanilla block (field_150438_bZ) | iron | 720 | 0 |

### Stained glass and glass panes (loops)
- stained clear glass, metas 0-15 (16 entries): gives molten glass 1000 mB at 500 degrees.
- stained clear glass pane, metas 0-15 (16 entries): molten glass 250 mB at 350 degrees.

### Pattern and block items (loops)
- patterns whose cost is set: each pattern output meta 1 melts to stone with temperature `base stone + 8 * pattern cost / 2`, not found: base stone temperature.

Counts are approximate for this pass: the explicit melting list above plus 32 loop expansions (stained glass 16 + 16 panes). The pattern-cost melt to stone is a loop over the pattern outputs and is not expanded.

## 3. Casting table and casting basin

The cooling time is in ticks. `kept` means the cast is reusable; `used` means the cast is spent. `not found` means the overload default was not read.

### Table casting (fixed entries)
| output | fluid | mB | cast | cast kept or used | cooling |
|---|---|---|---|---|---|
| blank pattern meta 1 | aluminum brass | 144 | none | not found | 80 |
| blank pattern meta 2 | gold | 288 | none | not found | 80 |
| emerald (gem cast 26) | aluminum brass | 144 | emerald | kept (gem cast) | 80 |
| emerald (gem cast 26) | gold | 288 | emerald | kept (gem cast) | 80 |
| materials meta 2 (seared brick) | stone | 36 | ingot cast 0 | kept | 80 |
| emerald | molten emerald | 640 | gem cast 26 | kept | 80 |
| materials meta 36 (glue) | glue | 144 | none | not found | 50 |
| strange_food meta 1 | blood | 160 | none | not found | 50 |
| glass pane | molten glass | 250 | none | not found | 80 |
| ender pearl | molten ender | 250 | metal pattern 10 | kept | 50 |
| ender pearl | molten ender | 250 | metal pattern 26 | kept | 50 |

### Table casting: buckets
- one bucket per fluid type (metas 0-25 of the fluid list) from molten fluid 1000 mB, with the bucket as cast, cast used, cooling 10. The ender fluid uses a thermal-foundation bucket (meta 2) when that mod is loaded.
- water bucket: water 1000 mB, bucket cast used, cooling 10.
- lava bucket: lava 1000 mB, bucket cast used, cooling 10.

### Table casting: part casts (metal pattern meta 1 to outputs)
- for each part output meta: the cast is metal pattern meta (index + 1); aluminum brass 144 mB and gold 288 mB fill it, cast kept, cooling 50. Output is the part with meta 32767.
- for each of 10 metal liquids: the metal part output with per-metal damage value gets `pattern cost * 144 / 2` mB of that fluid, cast kept (cast is input cast), cooling 50. The melting entry gets the same amount at temperature 0.
- full guard (metal pattern 22): aluminum brass 144 and gold 288 fill it; output is the full-guard part (meta 32767); cast kept (false), cooling 50.

### Table casting: ingot and nugget casts
- ingot cast (metal pattern 0): aluminum brass 144 or gold 288 onto each ingot shape (4 shapes: 2 items vanilla, seared brick meta 2, materials meta 37): cast kept, cooling 50.
- ingot output from the ingot cast: each ore-dictionary ingot takes ingot cast + aluminum brass 144 / gold 288 (kept, cooling 50), and molten fluid 144 mB back into the ingot with the cast used, cooling 80.
- nugget cast (metal pattern 27): each nugget ore entry takes aluminum brass 144 / gold 288 (kept, cooling 50), and molten fluid 16 mB back into the nugget with the cast used, cooling 40. Oreberry items are excluded.
- gold nugget (field_151150_bK) from gold 128 mB with a vanilla nugget cast: used, cooling 50. Gold ingot (field_151060_bw) gets the same with gold 128 mB onto cast field_151127_ba, used, cooling 50. Gold block (field_151153_ao) gets gold 1152 mB onto vanilla cast field_151034_e, used, cooling 50. Gold head (if loaded) gets gold 1152 mB, used, cooling 50.
- tool materials meta 9-16 are cast from molten fluids 144 mB each with the ingot cast, kept (false), cooling 50, only when the tcon-first config is on: copper (9), tin (10), aluminum (11), cobalt (3), ardite (4), manyullyn (5), bronze (13), aluminum brass (14), alumite (15), steel (16).

### Casting basin (fixed entries, all cooling 100, cast used)
| output | fluid | mB | cast |
|---|---|---|---|
| vanilla iron block (field_150339_S) | iron | 1296 | none |
| vanilla gold block (field_150340_R) | gold | 1296 | none |
| metal block meta 3 (copper) | copper | 1296 | none |
| metal block meta 5 (tin) | tin | 1296 | none |
| metal block meta 6 (aluminum) | aluminum | 1296 | none |
| metal block meta 0 (cobalt) | cobalt | 1296 | none |
| metal block meta 1 (ardite) | ardite | 1296 | none |
| metal block meta 4 (bronze) | bronze | 1296 | none |
| metal block meta 7 (aluminum brass) | aluminum brass | 1296 | none |
| metal block meta 2 (manyullyn) | manyullyn | 1296 | none |
| metal block meta 8 (alumite) | alumite | 1296 | none |
| metal block meta 9 (steel) | steel | 1296 | none |
| vanilla obsidian (field_150343_Z) | obsidian | 288 | none |
| clear glass meta 0 | molten glass | 1000 | none |
| smeltery meta 4 | stone | 144 | none |
| smeltery meta 5 | stone | 72 | vanilla cobblestone (field_150347_e) |
| vanilla emerald block (field_150475_bE) | emerald | 5760 | none |
| speed block meta 0 | tin | 16 | vanilla sand-type block (field_150351_n) |
| vanilla end stone (field_150377_bs) | ender | 50 | obsidian (craft endstone on) |
| vanilla end stone (field_150377_bs) | ender | 250 | vanilla stone (field_150322_A) (craft endstone on) |
| metal block meta 10 (ender) | molten ender | 1000 | none |
| glue block | glue | 1296 | none |

The metal block list in the basin is conditional on the tcon-first config; the iron and gold block entries are not.

### Casting table and basin counts
- table fixed entries: 11; bucket entries: 26 fluids + water + lava (28 lines); part casts: 2 pattern families (2 + 10 metal liquids per part) plus full guard; ingot/nugget casts: 4 ingot shapes plus ore-dictionary expansion.
- basin fixed entries: 21 (12 metals, 9 others including conditional end stone).

## 4. Alloys

The config value multiplies the output amount. Defaults are from the smeltery output config.

| output | output mB | inputs (mB) | config value and default |
|---|---|---|---|
| bronze | 16 x bronze ingot return (default 4) = 64 | copper 48, tin 16 | bronze ingot return = 4 |
| aluminum brass | 16 x aluminum-brass ingot return (default 4) = 64 | aluminum 48, copper 16 | aluminum-brass ingot return = 4 |
| alumite | 16 x alumite ingot return (default 3) = 48 | aluminum 80, iron 32, molten obsidian 32 | alumite ingot return = 3 |
| manyullyn | 16 x manyullyn ingot return (default 1) = 16 | cobalt 16, ardite 16 | manyullyn ingot return = 1 |
| pig iron | 144 x pig-iron ingot return (default 1) = 144 | iron 144, molten emerald 640, blood 80 | pig-iron ingot return = 1 |
| obsidian | 288 (fixed) | lava 1000, water 1000 | none |

Each alloy mixes its inputs in a fixed ratio; the output amount is the ratio's total scaled by the config.

## 5. Crafting grids of the mod's own blocks and items

Grids are written as rows, `.` for empty. `#` is the item listed for that letter. Items in the grids that are other mods' or vanilla names are described by role, not by name.

| item | grid | ingredients |
|---|---|---|
| tool forge (meta 0-13, one per metal block) | `bbb / msm / m m` | b = smeltery meta 2 (seared block of the smeltery), s = tool station wood meta 0, m = the matching metal block |
| crafting slab meta 5 (tool forge slab) | `bbb / msm / m m` | b = smeltery meta 2, s = crafting slab wood meta 1, m = the matching metal block |
| tool station wood (meta 0) | `p / w` | p = blank pattern, w = crafting station wood or crafting slab wood or any wood crafting table (ore-dictionary) |
| tool station wood (meta 2, 3, 4) | `p / w` | p = blank pattern, w = vanilla log meta 1, 2, 3 |
| tool station wood (meta 5) | `p / w` | p = blank pattern, w = chest wood (ore-dictionary) |
| tool station wood (meta 1) | `p / w` | p = blank pattern, w = log wood (ore-dictionary) |
| tool station wood (meta 10-13) | `p / w` | p = blank pattern, w = vanilla planks meta 0-3 (meta 10 also accepts any plank wood) |
| furnace slab meta 0 | `### / # # / ###` | # = vanilla stone slab meta 3 |
| blank pattern (x4) | `ps / sp` | p = plank wood (ore-dictionary), s = stick wood (ore-dictionary) |
| manual book | `wp` | w = blank pattern, p = vanilla book |
| manual book shapeless variants | (shapeless) | manual book with the paper or feather (per pair) |
| seared smeltery meta 0 | `bbb / b b / bbb` | b = seared brick (materials meta 2) |
| seared smeltery meta 1 | `b b / b b / b b` | b = seared brick |
| seared smeltery meta 2 | `bb / bb` | b = seared brick |
| lava tank meta 0 | ring of 8 around a centre (patSurround) | ring = seared brick (#), centre = blockGlass (m, ore-dictionary) |
| lava tank meta 1 | `bgb / ggg / bgb` | b = seared brick, g = blockGlass |
| lava tank meta 2 | `bgb / bgb / bgb` | b = seared brick, g = blockGlass |
| seared block meta 0 | `bbb / b b / b b` | b = seared brick |
| seared block meta 1 | `b b /  b  ` | b = seared brick |
| seared block meta 2 | `b b / b b / bbb` | b = seared brick |
| casting channel (x4) | `b b / bbb` | b = seared brick (materials meta 2) |
| nether smeltery meta 0, 1, 2 | same shapes as seared smeltery | b = nether brick variant (materials meta 37) |
| nether lava tank meta 0-2 | same shapes as lava tank | b = nether brick variant (materials meta 37), g = blockGlass |
| nether seared block meta 0-2 | same shapes as seared block | b = nether brick variant (materials meta 37) |
| speed slab (x6, per speed block meta 0-6) | `bbb` | b = the speed block of that meta |
| seared slab (x6, metas 0-7) | `bbb` | b = seared smeltery meta 2, 4, 5, 6, 8, 9, 10, 11 (one per slab) |
| stained clear glass (x8 per colour, 16 colours) | `ddd / d# d / ddd` style: patSurround with dye as m, clear glass as # | m = dye (ore-dictionary per colour), # = clear glass |
| stained clear glass (shapeless, x1 per colour) | (shapeless) | dye + clear glass, or dye + stained glass meta 32767 |
| stained clear glass pane (x8 per colour) | patSurround with dye as m, glass pane as # | m = dye, # = glass pane |
| stained clear glass pane (shapeless, x1 per colour) | (shapeless) | dye + glass pane, or dye + stained pane meta 32767 |
| glass pane (x16) | `GGG / GGG` | G = clear glass |
| block (srg field_150461_bJ, name not confirmed) | `GGG / GSG / OOO` | G = clear glass, S = vanilla item field_151156_bN (not confirmed), O = obsidian block |
| glass-ring block (quartz-style) | `GGG / QQQ / WWW` | G = ore-dictionary blockGlass, Q = gemQuartz, W = slabWood |
| blank pattern (vanilla items part) | shapeless 6 | paper x3, vanilla item field_151007_F, blank pattern x2 (makes the paper item in shapeless form) |
| paper (materials meta 0) | `pp / pp` | p = vanilla paper item |
| materials meta 6 (mossy stone) | 3x3 full | stone mossy (ore-dictionary) |
| materials meta 7 (vanilla reagent) | `xcx / cbc / xcx` | b = vanilla item field_151129_at, c and x = field_151059_bz and field_151072_bj (both orders) |
| crafted soil meta 0 | shapeless | vanilla item field_151123_aH x4, clear glass, vanilla dirt-type block (field_150346_d) |
| crafted soil meta 2 | shapeless | strange_food x4, clear glass, dirt-type block |
| crafted soil meta 1 (x2) | shapeless | vanilla item field_151119_aD, clear glass, sand-type block (field_150351_n) |
| crafted soil meta 1 (x8) | shapeless | block field_150435_aG meta 32767 plus 4 clear glass and 4 sand-type |
| crafted soil meta 6 (x2) | shapeless | vanilla item field_151075_bm, vanilla block field_150425_aM, sand-type block |
| crafted soil meta 3 | shapeless | dirt-type block, rotten flesh, vanilla item field_151100_aR meta 15 |
| materials meta 25 (gold ring) | `patSurround` ring | m = materials meta 24, # = vanilla item field_151007_F; alt with gold nugget ore-dictionary |
| materials meta 26 (gem cast) | `" c " / "cec" / " c "` | c = materials meta 25, e = gemEmerald |
| crafting station wood (meta 0) | `b` | b = crafter wood or crafting table wood (ore-dictionary) |
| crafting slab wood (x6) | `bbb` | b = crafter wood or crafting table wood |
| crafting slab wood (meta 0) | `b` | b = crafting station wood meta 0 |
| crafting slab wood (meta 1-5) | `b` | b = tool station wood meta 0, 1, 2, 5, 10, 11, 12, 13, forge meta 32767 (per slab meta) |
| materials meta 41 (manyullyn dust) | shapeless | dust ardite, dust cobalt |
| materials meta 42 (aluminum brass dust) | shapeless x4 | dust aluminium x3, dust copper |

Gaps in this table: the stencil table, the pattern chest, the grout, the drying rack (its own grid), the landmine, the travel gear, the strange food and the armour grids beyond the wood and heart canisters. The wood armour grid (helmet, chest, legs, boots) and the heart canister grid were read at `TinkerArmor#craftingTableRecipes` but not transcribed here.

## 6. Tool classes

### Tool materials (19 metas 0-18)
Columns: id, name, harvest level, durability, mining speed, attack, handle modifier, reinforced, stonebound.

| id | name | harvest level | durability | mining speed | attack | handle | reinforced | stonebound |
|---|---|---|---|---|---|---|---|---|
| 0 | wood | 1 | 97 | 350 | 0 | 1.0 | 0 | 0.0 |
| 1 | stone | 1 | 131 | 400 | 1 | 0.5 | 0 | 1.0 |
| 2 | iron | 2 | 250 | 600 | 2 | 1.3 | 1 | 0.0 |
| 3 | flint | 1 | 171 | 525 | 2 | 0.7 | 0 | 0.0 |
| 4 | cactus | 1 | 150 | 500 | 2 | 1.0 | 0 | -1.0 |
| 5 | bone | 1 | 200 | 400 | 1 | 1.0 | 0 | 0.0 |
| 6 | obsidian | 3 | 89 | 700 | 2 | 0.8 | 3 | 0.0 |
| 7 | netherrack | 2 | 131 | 400 | 1 | 1.2 | 0 | 1.0 |
| 8 | slime | 0 | 500 | 150 | 0 | 1.5 | 0 | 0.0 |
| 9 | paper | 0 | 30 | 200 | 0 | 0.3 | 0 | 0.0 |
| 10 | cobalt | 4 | 800 | 1400 | 3 | 1.75 | 2 | 0.0 |
| 11 | ardite | 4 | 500 | 800 | 3 | 2.0 | 0 | 2.0 |
| 12 | manyullyn | 5 | 1200 | 900 | 4 | 2.5 | 0 | 0.0 |
| 13 | copper | 1 | 180 | 500 | 2 | 1.15 | 0 | 0.0 |
| 14 | bronze | 2 | 550 | 800 | 2 | 1.3 | 1 | 0.0 |
| 15 | alumite | 4 | 700 | 800 | 3 | 1.3 | 2 | 0.0 |
| 16 | steel | 4 | 750 | 1000 | 4 | 1.3 | 2 | 0.0 |
| 17 | blue slime | 0 | 1200 | 150 | 0 | 2.0 | 0 | 0.0 |
| 18 | pig iron | 3 | 250 | 600 | 2 | 1.3 | 1 | 0.0 |

Durability here is the material's base durability; the tool's total is built from head and handle parts (`ToolBuilder`, `buildTool`, not read). Speed multipliers per tool class, the longsword charge, which blocks each harvest tool affects and the area rules: not found (the tool core classes under `tconstruct/library/tools` were not read; an outline grep returned only renderer classes).

### Tool recipes (head, handle, accessory, extra; tool station assembly)
| tool | head | handle | accessory | extra |
|---|---|---|---|---|
| pickaxe | pickaxe head | tool rod | binding | |
| broadsword | sword blade | tool rod | wide guard | |
| hatchet | hatchet head | tool rod | | |
| shovel | shovel head | tool rod | | |
| longsword | sword blade | tool rod | hand guard | |
| rapier | sword blade | tool rod | crossbar | |
| frypan | frypan head | tool rod | | |
| battlesign | sign head | tool rod | | |
| mattock | hatchet head | tool rod | shovel head | |
| dagger | knife blade | tool rod | crossbar | |
| cutlass | sword blade | tool rod | full guard | |
| chisel | chisel head | tool rod | | |
| scythe | scythe blade | tough rod | tough binding | tough rod |
| lumberaxe | broad axe head | tough rod | large plate | tough binding |
| cleaver | large sword blade | tough rod | large plate | tough rod |
| excavator | excavator head | tough rod | large plate | tough binding |
| hammer | hammer head | tough rod | large plate | large plate |
| battleaxe | broad axe head | tough rod | broad axe head | tough binding |

### Tool modifiers (registered in the tool builder)
- repair (any tool), diamond (durability +500, tier 3 ... see code, amounts not transcribed), emerald (durability 0.5 multiplier, tier 2), redstone (tier 2, item and block), moss (4, tier 3), blaze powder (7), lava (auto-smelt, tier 6), necrotic (8, tier 1), tier-1/1.5/2 free slots from diamond, gold block, gold/diamond-type items, creative modifier, silk jewel (butter-touch, 12), piston (3), beheading (13), smite (14), anti-spider (15), reinforced from large obsidian plate (16, 1 level), and the omni active tool mod.

Remaining in this part: ToolCore speed multipliers, harvest sets and area rules, the longsword charge, and the full modifier amounts.

## Not read in this pass

- The world item and world model classes (ore berries, strange food, barricade, crystal, oreberry, punji, landmine, slime channel, slime pad, slime and slime model), the spawn-egg dispenser behaviour, the world and world-event classes and the mining explosion. Each needs its own pass; the spawn egg and the mining explosion are hazards and need a line in the Hazards section.
- The stencil table, pattern chest, grout, drying rack grid, landmine, travel gear and strange food grids.
- FluidType base temperatures (needed for the `base + N` melting entries).
- Overload defaults of the 4-argument casting recipe (whether the cast is kept or used).

## Second pass: resolved values

### Fluid base temperatures and the `base + N` rule
Source: TinkerSmeltery (FluidType.registerFluidType calls). Smeltery.addMelting(type, input, N, mB) sets the melting temperature to `base + N`. The code computes a clamp (if the sum is 20 or less, use base) into a local variable, but the value passed on is always `base + N`, so the clamp has no effect. Final temperature = base + N, always.

| fluid | base (degrees) | source |
|---|---|---|
| water | 20 | TinkerSmeltery (packed ice block) |
| iron | 600 | TinkerSmeltery |
| gold | 400 | TinkerSmeltery |
| tin | 400 | TinkerSmeltery |
| copper | 550 | TinkerSmeltery |
| aluminum (and natural aluminum) | 350 | TinkerSmeltery |
| cobalt | 650 | TinkerSmeltery |
| ardite | 650 | TinkerSmeltery |
| aluminum brass | 350 | TinkerSmeltery |
| alumite | 800 | TinkerSmeltery |
| manyullyn | 750 | TinkerSmeltery |
| bronze | 500 | TinkerSmeltery |
| steel | 700 | TinkerSmeltery |
| obsidian | 750 | TinkerSmeltery |
| ender | 500 | TinkerSmeltery |
| glass | 625 | TinkerSmeltery |
| stone | 800 | TinkerSmeltery |
| emerald | 575 | TinkerSmeltery |
| pig iron | 610 | TinkerSmeltery |
| glue | 125 | TinkerSmeltery |
| slime | 250 | TinkerWorld |
| nickel, lead, silver, platinum, invar, electrum | 400 | TinkerThermalFoundation (only when that mod is loaded) |
| lumium | 370 | TinkerThermalFoundation (conditional) |
| signalum | 450 | TinkerThermalFoundation (conditional) |
| mithril | 800 | TinkerThermalFoundation (conditional) |
| enderium | 1000 | TinkerThermalFoundation (conditional) |

Resolved `base + N` entries (from section 2, with the offsets as written there):
- tool shards: stone 800, iron 600, obsidian 750, cobalt 650, ardite 650, manyullyn 750, copper 550, bronze 500, alumite 800, steel 700 (each `+ 0`).
- blank patterns: aluminum brass 350 + (-50) = 300 for meta 1; gold 400 + (-50) = 350 for meta 2.
- ender metal block (meta 10): ender 500 + 50 = 550 (molten ender 1000 mB).
- vanilla iron item at 1440 mB: iron 600 + 50 = 650.
- vanilla emerald item: emerald 575 + (-50) = 525.
- vanilla gold item meta 0 (1152 mB) at 250 and meta 1 (10368 mB) at 600: fixed values, not base-relative (kept as written in section 2).
- smeltery/water and glass entries with fixed temperatures above: fixed.
Entries whose temperature in section 2 is already a plain number are fixed, not base-relative.

### Casting default (kept or used)
LiquidCasting.addCastingRecipe: the overloads without a `consume` argument pass consume = false. So the 4-argument form (output, metal, cast, delay) and the 3-argument form (output, metal, delay) keep the cast (cast reused). Only the explicit 5-argument form with `consume = true` uses the cast up. The bucket and the gold nugget/ingot casts in section 3 were written as `used` from the explicit form, so they stay as written there. Entries in section 3 marked `not found` for kept/used are kept (cast not used up) by this default, except the 3-argument no-cast entries, which have no cast to consume.

### Casting table and basin: cooling unit
All cooling values are in ticks. Delay values in section 3 are the `delay` argument as written.

### Alloy config
Output = config value x base ratio, as section 4 states. Defaults: bronze 4, aluminum brass 4, alumite 3, manyullyn 1, pig iron 1 (config defaults only; the obsidian alloy is fixed at 288).

### Tool mining speed (HarvestTool, AbilityHelper)
- Speed for a block the tool is effective on: trueSpeed = (sum of MiningSpeed of the parts present) / (heads x 100) x breakSpeedModifier, plus the stonebound bonus. heads = number of parts counted (head always; +1 for each of the second head, handle and extra part present).
- Broken tool: speed 0.1. Tool harvest level below the block's required level: speed 0.1. Not effective: the vanilla speed.
- Harvest level for a tool: the material's harvest level (table in section 6); broken tool gives level 0.
- breakSpeedModifier (base value 1.0): Excavator 0.4, Lumber axe 0.4, Hammer 0.4; all other tools 1.0 (the base class default). Pickaxe, shovel, hatchet, mattock, scythe, battleaxe, rapier, dagger and the others: 1.0.
- Durability: the Hammer uses 4 parts (getPartAmount 4) with durability type 2 for the accessory and extra parts. Other tools' durability multipliers: not found (ToolCore durability code not read).

### Harvest tool classes (per tool: harvest type, base damage, area, speed modifier, effective materials)
Base damage is the constructor int. Area is breakRadius x breakDepth from AOEHarvestTool (ctor args: base damage, radius, depth).

| tool | class base | harvest type | base damage | area (radius, depth) | breakSpeedModifier | effective materials |
|---|---|---|---|---|---|---|
| pickaxe | HarvestTool | pickaxe | 1 | none | 1.0 | 7 materials (below) |
| shovel | HarvestTool | shovel | 2 | none | 1.0 | 6 materials (below) |
| hatchet | HarvestTool | axe | 3 | none | 1.0 | 6 materials (below) |
| hammer | AOEHarvestTool | pickaxe | 2 | 1, 0 | 0.4 | 6 materials (below) |
| excavator | AOEHarvestTool | shovel | 2 | 1, 0 | 0.4 | 6 materials (same as shovel) |
| lumber axe | AOEHarvestTool | axe | 0 | 1, 1 | 0.4 | 5 materials (below) |
| battleaxe | AOEHarvestTool | axe | 4 | 1, 1 | 1.0 | 5 materials (below) |
| mattock | DualHarvestTool | axe (primary), shovel (secondary) | 3 | none | 1.0 | axe: 5 materials; shovel: 3 materials |
| scythe | Weapon | none (weapon) | 4 | none | not found | 6 materials (below) |

Area rule (AOEHarvestTool.onBlockStartBreak): when the struck block is effective for the tool and the tool is not broken, a box is broken around it. The box is radius wide and radius tall, and depth deep, oriented by the face that was hit: hit on the top or bottom face gives depth on Y and radius on Z; hit on the north or south face gives depth on Z; hit on the east or west face gives depth on X. The ray length to find the face is 4.5 blocks. Extra blocks are broken only when the tool is effective on them; the struck block is broken last. Material per face is per block, not per tool, and no extra damage is added in that loop.

Effective material sets (srg field ids; names not confirmed unless marked):
- pickaxe: field_151576_e, field_151573_f, field_151588_w, field_151592_s, field_76233_E, field_151574_g, field_151594_q.
- shovel and excavator: field_151577_b, field_151578_c, field_151595_p, field_151597_y, field_151596_z, field_151571_B.
- hatchet: field_151575_d, field_151584_j, field_151582_l, field_151594_q, field_151570_A, field_151572_C.
- hammer: pickaxe set without field_151594_q (6 materials: field_151576_e, field_151573_f, field_151588_w, field_151592_s, field_76233_E, field_151574_g).
- lumber axe and battleaxe: field_151575_d, field_151582_l, field_151594_q, field_151570_A, field_151572_C (battleaxe adds nothing else).
- mattock axe: field_151575_d, field_151570_A, field_151585_k, field_151582_l, field_151572_C; mattock shovel: field_151577_b, field_151578_c, field_151571_B.
- scythe: field_151569_G, field_151570_A, field_151585_k, field_151584_j, field_151582_l, field_151572_C.

Material name inference (inferred, from the 1.7.10 material set and the tools' use): field_151576_e rock, field_151573_f iron, field_151574_g anvil, field_151592_s glass, field_151575_d wood, field_151577_b grass, field_151578_c ground, field_151595_p sand, field_151596_z snow, field_151597_y packed ice, field_151570_A cactus, field_151571_B clay, field_151584_j leaves, field_151585_k plants, field_151582_l vine, field_151569_G web, field_151594_q circuits (inferred). The rest (field_151588_w, field_76233_E, field_151572_C) are not confirmed.

### Longsword charge
Longsword extends Weapon with base damage 4, charge use action (bow-style). chargeAttack() = 1.5. While charging, the use time is counted as the max use duration minus the remaining count (`time`). Movement only while time > 5 (ticks):
- vertical: a jump boost of 0.2, and on the ground ... plus vy += min(0.56, 0.02 x time + 0.2).
- horizontal speed = min(0.925, 0.05 x time), along the player's facing, with the sprint flag set.
The max use duration (`func_77626_a`) is not read here: not found (ToolCore or Weapon base class).

### Tool modifiers (registered with ModifyBuilder; values are levels per item, the `values` array)
ItemModTypeFilter(effect, name, items, values): each item in the list adds that many levels per item (per the `values` array). Tool-stat effects are `effect` ids as written.

| modifier | effect id | items (per item levels) | max | notes |
|---|---|---|---|---|
| lapis (Luck) | 10 | lapis item meta 4 (1), lapis block (9) | 450 | |
| quartz (Sharpness, ModAttack) | 11 | quartz item (1), quartz block meta 32767 (4) | 72 (threshold 24) | |
| redstone | 2 | redstone dust (1), redstone block (9) | not found | |
| diamond (durability) | 0 | diamond (durability +500, tier 3) | not found | ModDurability, multiplier 0.0 |
| emerald (durability) | 1 | emerald (durability multiplier 0.5, tier 2) | not found | ModDurability, add 0 |
| moss | 4 | mossy stone material meta 6 (level 3) | 3 | ModInteger |
| blaze powder | 7 | blaze powder (1) | not found | |
| lava (auto-smelt) | 6 | materials meta 7 (tier 6) | not found | ModAutoSmelt |
| necrotic | 8 | materials meta 8 (level 1) | 1 | ModInteger |
| piston | 3 | piston block (1) | not found | |
| smite | 14 | holy soil (1) | not found | |
| anti-spider | 15 | spider eye (1) | not found | |
| butter-touch | 12 | silky jewel (12) | not found | ModButtertouch |
| tier-1 free slot | (extra) | diamond, gold block | | ModExtraModifier "Tier1Free" |
| tier-1.5 free slot | (extra) | sponge block, golden apple meta 1 | | "Tier1.5Free" |
| tier-2 free slot | (extra) | field_151156_bN item | | "Tier2Free" |
| repair | - | any tool | | ModToolRepair |
| creative | - | creative modifier item | | ModCreativeToolModifier |

"items (per item levels)" means the values array: for example redstone dust gives 1 level and a redstone block gives 9. "not found" in the max column means the max was not read from the modifier class.

### Crafting grids (second pass)
| item | grid | ingredients |
|---|---|---|
| drying rack (meta 0) | `bbb` (one row) | b = slabWood (ore-dictionary) |
| wood helmet | `www / w w` | w = logWood (ore-dictionary) |
| wood chestplate | `w w / www / www` | w = logWood |
| wood leggings | `www / w w / w w` | w = logWood |
| wood boots | `w w / w w` | w = logWood |
| heart canister (meta 0, from aluminum) | `## / ##` | # = ingotAluminum (or ingotAluminium) |
| heart canister (meta 0, from tin) | ` # / #B# / ` ` # ` | # = ingotTin, B = vanilla item field_151103_aS (name not confirmed) |
| diamond apple | ` d / d#d / ` ` d ` | d = gemDiamond, # = vanilla apple (field_151034_e, inferred) |
| heart canister meta 2 | shapeless | diamond apple, materials meta 8 (slime), canister meta 0, canister meta 1 |
| heart canister meta 1 | shapeless | canister meta 3 |
| heart canister meta 4 | shapeless | canister meta 2, canister meta 3, golden apple meta 1 (field_151153_ao, meta 1) |
| knapsack | `###` / `rmr` / `###` | # = vanilla item field_151116_aA (leather), r = tough rod meta 2, m = ingotGold (or aluminum brass materials meta 14) |
| travel goggles | `# #` / `q#q` / `g g` | # = leather, q = blockGlass, g = ingotGold |
| travel wings | `g g` / `i#i` / `i i` | g = ingotGold, # = ender pearl (field_151079_bi), i = ingotBronze |
| travel vest | `#w#` / `#i#` / `#w#` | # = leather, i = ingotAluminum, w = wool meta 32767 (vanilla block field_150325_L) |
| travel boots | `#s#` / `#i#` / `#s#` | # = leather, s = string (field_151007_F), i = ingotAluminum |
| travel gloves | `  #` / `###` / ` ##` | # = leather (shaped) |
| travel belt | `###` / `ici` / `###` | # = leather, c = chestWood, i = ingotAluminum |
| travel gear grid tail | see TinkerArmor#craftingTableRecipes | (rest of list after line 200 not read) |
| tool forge (meta 0-13) | `bbb / msm / m m` | b = seared smeltery meta 2, s = tool station wood meta 0, m = metal block of that meta |
| tool station wood (meta 0, four variants) | `p / w` | p = blank pattern, w = crafterWood, craftingTableWood, crafting station wood, or crafting slab wood meta 0 |
| tool station wood (meta 5) | `p / w` | w = chestWood |
| tool station wood (meta 1) | `p / w` | w = logWood |
| tool station wood (meta 10) | `p / w` | w = plankWood or planks meta 0 |
| world: metal blocks (meta 0-9) | `###/###/###` | # = matching metal ingot material (meta 3,5,6,4,7,0,1,2,8,9 mapped in order) |
| world: 16 stained glass colours (x8) | patSurround | m = dye (dyeBlack ... dyeWhite, 16 colours), # = vanilla glass (field_150325_L, meta 32767) |
| world: stone torch (x4) | `p / w` | p = vanilla item field_151044_h meta 32767, w = rodStone |
| world: stone ladder (x3) | `w w / www / w w` | w = rodStone |
| world: wooden rail (x4) | `b b / bxb / b b` | b = plankWood, x = stickWood |
| world: tool rod (x4, stone) | `c / c` | c = cobblestone (vanilla block field_150348_b) |
| world: tool rod (x2, cobblestone variant) | `c / c` | c = field_150347_e |

Not found: stencil table (ToolProxyCommon stencilTableID = 3; recipe not in TinkerTools#craftingTableRecipes lines 844-1041), pattern chest (PatternChestLogic is on CraftingSlab; its recipe not read), grout (CraftedSoil meta 1 and 7 are named Grout; recipe not read), landmine (blocks/traps/Landmine and mechworks BlockLandmine; recipe not read), strange food (no grid read; strange food meta 0 and 1 are dried and melted only). 

### Not found (second pass)
- Stencil table, pattern chest, grout, landmine, strange food grids: not found in TinkerTools#craftingTableRecipes (844-1041), TinkerWorld#craftingTableRecipes (289-375), TinkerArmor#craftingTableRecipes (139-200). Not read: the rest of TinkerWorld and TinkerTools after line 1041.
- Vanilla item and block names for field_ ids: no SRG mapping file under assets/ (searched assets depth 3 for srg, tsrg, mcp and mappings files; only mod folders). All field_ ids stay unnamed except those marked inferred.
- Tool durability multipliers per class, the max use duration for the longsword, Scythe's mining speed modifier: not found (ToolCore and Weapon base classes not read).
- Modifier max values for redstone, diamond, emerald, blaze, lava, piston, smite, anti-spider, butter-touch: not found in this pass (the modifier classes under tconstruct/modifiers/tools were not read).

## Third pass (targeted)

### Grids not found in the craftingTableRecipes methods (name search, all classes)
- stencil_table: not found: 'stencilTable' is only a boolean field of CraftingStationLogic; no recipe registration in TinkerTools, TinkerTools#addRecipesForToolBuilder or TinkerMechworks.
- pattern_chest: not found: PatternChestLogic is referenced by CraftingStationLogic only; no registration or recipe found.
- part_builder: not found as a block recipe; partBuilderID = 1 is a GUI id (ToolProxyCommon). Tool station wood meta 0 (TinkerTools#addRecipesForToolBuilder, lines 881-891) is the crafting-station-derived tool station; treat the part builder as unconfirmed.
- tool_station_wood meta 5 (TinkerTools#addRecipesForToolBuilder, line 902): blank pattern + 'w' = chest wood (ore tag chestWood), 1 pattern in the 'p' slot over 'w' stack vertically ("p" / "w").
- tool_station_wood meta 1 (line 905): blank pattern over logWood ore tag.
- tool_station_wood meta 10, 11, 12 (lines 908-914): blank pattern over vanilla log blocks meta 0, 1, 2 (srg field_150344_f).
- tool_station_wood meta 2, 3, 4 (lines 893-899): blank pattern over vanilla wood meta 1, 2, 3 (srg field_150364_r).
- craftingStationWood meta 0 (TinkerTools lines 988-989): one wood ('b') plus ore tag crafterWood, or craftingTableWood; shaped, 1 wood in the centre column. Slab: craftingSlabWood meta 0 (line 992) from one station; 6 from three wood ('bbb') (lines 990-991).
- grout: craftedSoil meta 1 (TinkerTools line 960), shapeless: clay ball (srg field_151119_aD) + sand (srg field_150354_m) + gravel (srg field_150351_n) -> 2 grout. Second grout route: craftedSoil meta 6 (line 975): srg field_151075_bm + srg field_150425_aM + gravel -> 2.
- craftedSoil meta 0 (line 950): 4 bone meal (srg field_151123_aH) + sand + dirt (srg field_150346_d) -> 1 slime sand. craftedSoil meta 2 (lines 954-959): 4 strange food + sand + dirt -> 1. craftedSoil meta 3 (line 976): dirt + rotten flesh (srg field_151078_bh) + bone meal (dye meta 15, srg field_151100_aR) -> 1.
- craftedSoil meta 4 (holy soil, TinkerTools line 717) and the smelting melt of craftedSoil into molten stone 36 mB (TinkerSmeltery line 892, 600 ticks) are in the melting section.
- strange_food: meta 0 and meta 1 are drying-rack inputs (see section 1). Meta 1 table casting: blood 160 mB, cast time 50 (TinkerSmeltery line 666, table casting, consumed null). Meta 1 melting: blood 160 mB at 80 (TinkerSmeltery line 795). Meta 2 is the output of the Blue Slime drop (BlueSlime entity returns strangeFood; ability spawn in TActiveOmniMod lines 189-191): not a grid.
- landmine (TinkerMechworks#init lines 43-72), shaped, 'mcm' / 'rpr' over blank pattern meta 1 (c), redstone dust (r), piston (p, vanilla field_150456_au): meta 0 plank wood (ore plankWood); meta 1 stone (vanilla field_150348_b); meta 2 obsidian (vanilla field_150343_Z); meta 3 srg field_151107_aW (name not confirmed). Landmine meta 0-3 each output 1.
- faucet: seared block meta 1 (TinkerSmeltery line 567): 'b b' / ' b ' of seared brick (TinkerTools.materials meta 37). Confirmed by the manual icon registration (SmelteryProxyClient line 73 maps "faucet" to seared block meta 1).
- seared brick: TinkerTools.materials meta 37 (TinkerSmeltery line 570). Seared block meta 0 (furnace-like, 3x3 with hole, line 566), meta 2 (line 568), smeltery nether variants (lines 571-579), casting channel 4 (line 569 and 580, 'b b' / 'bbb').
- casting table and basin: not found as seared-brick grids; they are fluid casting entries (section 3 in this file).

### Travel gear grids
- not found: the TinkerArmor#registerModifiers range (lines 212-250) holds modifier registrations, not grids; the travel gear grid list after the previous pass's stop line was not located by name search ('TravelMod', 'travel' in TinkerArmor).

### Modifier limits, effects and registration (tconstruct/modifiers/tools; registered in TinkerTools#addRecipesForToolBuilder area lines 683-722)
| modifier | class (base) | registration | max per stack (matching items) | effect |
|---|---|---|---|---|
| redstone | ModRedstone (ItemModTypeFilter) | effect 2, items redstone dust (1) and block (9), line 692 | 50 | +haste; mining speed += amount * boost, boost = 8 + ((current-1)/50)*2 (+2 per handle, accessory or extra durability type 2); valid for tools with traits harvest or utility, not windup |
| blaze | ModBlaze (ItemModTypeFilter) | effect 7, blaze powder (1), line 697 | 25 | fiery counter += amount; valid for traits melee or ammo |
| piston | ModPiston (ItemModTypeFilter) | effect 3, piston item (1), line 713 | 10 | knockback += 0.1 per amount; valid for traits weapon or ammo |
| smite | ModSmite (ItemModTypeFilter) | effect 14, holy soil (1), line 718 | 36 | tag 'Smite'; valid for all tools (no type filter) |
| anti_spider (bane of arthropods) | ModAntiSpider (ItemModTypeFilter) | effect 15, spider eye (1), line 720 | 4 | tag 'ModAntiSpider'; no type filter |
| butter_touch (silk touch) | ModButtertouch (ModBoolean) | effect 12, silky jewel (1), line 711 | single use (boolean) | adds enchantment silk touch level 1; -3 attack (floor 0); -300 mining speed (floor 0) on MiningSpeed and MiningSpeed2; blocked when Lava or Lapis already present; valid for traits weapon or harvest |
| lava (auto smelt) | ModAutoSmelt (ModBoolean) | effect 6, materials meta 7, line 699 | boolean | auto-smelt; tag 'Lava' |
| diamond | ModDurability | effect 0, diamond (1), line 683 | (not read) | bonus durability +500; mod durability 0.0 |
| emerald | ModDurability | effect 1, emerald item (vanilla field_151166_bC), line 687 | (not read) | bonus durability 0; mod durability +0.5; level 2 |
| necrotic | ModInteger | effect 8, materials meta 8, line 702 | (ModInteger max not read) | level 1 |
| reinforced | ModReinforced (ModInteger) | effect 16, obsidian plate, line 722, increase 1 | (ModInteger max not read) | adds to Unbreaking tag |
| repair | ModRepair (ItemModifier), no-arg ctor | not located in the registration range | n/a | repair cost per tool; repair count reduces the increase to a floor of 50% (repairCount < 0.5 -> 0.5) |
| moss | ModInteger | effect 4, materials meta 6, line 694, level 3 | (not read) | level 3 |
| windup (weaponry) | ModWindup | TinkerWeaponry line 122, effect 2, redstone items, values 1 and 9 | (not read) | valid for weapon-type tools |
| fluxed | ModFlux | TinkerTools line 492 | n/a | not read |
| lapis | ModLapis | TinkerTools line 496, effect 10, lapis item and block, values 1 and 9 | (not read) | counts as Lapis (blocks silk touch) |

Notes on the rules:
- Redstone, blaze, piston, smite, anti-spider share the same stacking rule: when no entry exists, the first modifier slot is used; a new level block opens when keyPair[0] is a multiple of max, then keyPair[1] += max and modifiers counter -1; a full entry (current == max) is accepted only with a free modifier slot.
- The reinforced, moss and necrotic maxima are the ModInteger default (not read).

### Tool classes: durability, attack and mining speed
| class | getDurabilityModifier | getDamageModifier | breakSpeedModifier | other |
|---|---|---|---|---|
| ToolCore (base, ToolCore#getDurabilityModifier line 514, #getDamageModifier line 522) | 1.0 | 1.0 | n/a | n/a |
| HarvestTool (HarvestTool#breakSpeedModifier line 69) | n/a | n/a | 1.0 (base) | n/a |
| Scythe (Scythe lines 89-91, 119-121, 94-96, 109-111) | 3.0 | 0.75 | not found in Scythe (Scythe extends Weapon, not HarvestTool) | repair cost 4.0; durabilityTypeAccessory 1; durabilityTypeExtra 1 (Scythe lines 114-116) |
| Excavator (Excavator#breakSpeedModifier) | not read | not read | 0.4 | - |
| Hammer (Hammer#breakSpeedModifier) | not read | not read | 0.4 | - |
| LumberAxe (LumberAxe#breakSpeedModifier) | not read | not read | 0.4 | - |
| Longsword (Longsword#chargeAttack line 37) | not read | not read | n/a | charge attack 1.5 |
- Longsword use action: EnumAction.bow (Longsword#func_77661_b, lines 23-25). Longsword max use duration: not found: Longsword, Weapon and ToolCore do not override func_77626_a; it is inherited from vanilla Item (value not read in this tree).
- Weapon (library/tools/Weapon.java): getDurabilityModifier and getDamageModifier not overridden in Weapon (not found by name in library/tools).

### Sponge (tier-1.5 free slot)
- Removed the guess. The 'Tier1.5Free' extra modifier (TinkerTools line 706) takes a block srg field_150484_ah (name not confirmed; not sponge: 'sponge' occurs nowhere in the tree) and enchanted golden apple (srg field_151153_ao, meta 1). Not found: any sponge reference.
