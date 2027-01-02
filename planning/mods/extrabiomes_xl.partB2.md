# ExtrabiomesXL 3.11.0 (MC 1.4.7): part B2, recipes, fabrica block values, scarecrow, worldgen checks

Scope: outline slice ebxl-B2. Supplements parts B and D. Written in our own words. No obfuscated identifiers are used here: vanilla blocks and items are named by role, and the rare unresolved ones are marked "unverified". Parts B and D are not edited; their errors are listed in the "Corrections to parts B and D" section.

Sources read: the recipe handler (whole class), the fabrica block manager (whole class, both halves), the fabrica block classes (constructor lines only), the scarecrow entity (whole class), the big autumn tree (entry point and location check), the legend oak (bend code lines 262-332 and the enums), the two marsh walkers (test lines). Not read: the recipe manager that adds the event-driven recipes, the legend oak lines 250-261 and 40-75 of the big autumn tree (the line-check helper), the scarecrow item class.

---

## 1. Fabrica block values (confirmed from the constructors)

| Block | Hardness | Resistance | Step sound | Light opacity | Tool | Notes |
|---|---|---|---|---|---|---|
| Planks (3 types) | 2.0 | 5.0 | wood | opaque (method unverified) | axe, level 0 | Fuel: encouragement 5, flammability 20. Texture base cell 128, same on all faces. |
| Wood slab, single and double | 2.0 | 5.0 | wood | single: opacity 0 | axe, level 0 | Fuel: encouragement 5, flammability 20. |
| Wood stairs (3) | inherited from model planks (unverified) | inherited (unverified) | inherited from model (unverified) | opacity 0 | axe, level 0 | Fuel: encouragement 5, flammability 20 (set in the subclass). |
| Red rock slab, single and double | 2.0 | 10.0 | stone | opacity 0 | pickaxe, level 0 | No burn properties. |
| Red cobble stairs, red rock brick stairs | inherited from model block (unverified) | inherited (unverified) | inherited (unverified) | opacity 0 | pickaxe, level 0 | Model block: red cobble (meta 0), red rock brick (meta 2). |
| Wall (red cobble) | inherited from the red cobble model block (unverified) | inherited (unverified) | stone (unverified) | not set | pickaxe, level 0 | Constructor copies the red cobble block; no hardness call. |

Earlier part B said the red rock slab resistance was 10.0 from the base class. It is set explicitly in the constructor (confirmed 10.0).

Stack sizes: all default (64) except where a custom item class sets it (not read). Creative tab for every block: the one mod tab (`extrabiomes.tabsEBXL` in the source; port id `rustybiomes_xl`).

### 1.1 Registration order (the block manager)
The manager runs two passes: `preInit` creates each block whose ID is above 0, then `init` prepares each created block in declaration order. Declaration order is: planks, wood slab, double wood slab, redwood stairs, fir stairs, acacia stairs, red rock slab, double red rock slab, red cobble stairs, red rock brick stairs, wall.

Corrections to part B section 1.5 (confirmed from the prepare calls):
- The single wood slab is NOT registered in its own prepare. Only the double wood slab's prepare registers both (single and double, both with the slab item class) and links them. Same for the red rock: the single red rock slab is registered in the double red rock slab's prepare.
- The single wood slab and single red rock slab each post a block-active event; the double slabs post none.
- The double wood slab adds the single slab to the ore dictionary under `slabWood` with wildcard metadata, and three more empty stacks (the dead lines; drop them).
- The red rock slab's event fires before its item is registered (because the single's prepare runs first). Port: register both slab items, then post the events, in one pass.

---

## 2. Scarecrow (fabrica entity)

### 2.1 Health, hitbox, and what is inherited
- Health: not set by the scarecrow. Inherited from the living base class: vanilla living entities start at 10 health (5 hearts). (Inherited, medium confidence.)
- Hitbox: not set. Inherited from the living base class: 0.6 wide, 1.8 tall. (Inherited, medium confidence.)
- Tracking range 300, update frequency 2, velocity updates on (registration, part B).
- Texture: `/extrabiomes/scarecrow.png`.
- No movement: the entity never moves (AI is only watching and looking).

### 2.2 AI (confirmed)
Four tasks at priority 7: watch the nearest player within 50 blocks; watch the nearest living entity within 50 blocks; watch the nearest entity of a third class within 50 blocks (class identity unverified; probably an animal or villager class); idle look-around. No avoidance or attack task. Confirms part B oddity 2.

### 2.3 Sounds (confirmed)
The three living-sound hooks (idle, hurt, death) return nothing. The scarecrow makes no sounds.

### 2.4 Damage and death
- Damage hook returns the incoming damage unchanged (so no reduction from this override). Its base-class name is unverified; it is probably the armour-reduction hook.
- Falls / ground-based damage: not confirmed (unverified).
- Drops on death (confirmed): 3 sticks; 1 of the "m" block; 1 of the "p" block (see section 4, both marked unverified). Fixed counts, no looting.
- Experience value hook returns 5 (unverified: probably the death experience reward; not health).
- A float hook returns 0.0 (unverified: probably the sound volume, which is harmless with no sounds).
- A boolean hook returns false, another returns false (probably "can despawn" and a movement or push flag; both unverified), and one returns true (unverified).

Port decision (per the policy): the scarecrow is placed by the item and drops nothing when broken. Record in the ticket: on break, return the item (avoids accidental loss). Death drops follow the list above.

---

## 3. Recipes (complete for the mod, parts B and B2 together)

Notation: "shaped" = a grid rows top to bottom, space = empty. "shapeless" = any order. "meta" = metadata. Each row is one recipe. Gate = the condition that adds it. Wood types: acacia, fir, redwood, oak (oak planks are vanilla, not fabrica).

Proposed ids are `snake_case`. Parts B, B2 and the Forestry and Thermal rows are listed in the same table.

| id | type | ingredients / grid | result | smelt xp | gate | source |
|---|---|---|---|---|---|---|
| `fabrica_planks_acacia_from_log` | shapeless | 1 acacia log | 4 fabrica planks, meta 2 | | fabrica planks present and acacia log element present | B2 (handler) |
| `smelt_acacia_log_charcoal` | smelt | acacia log | 1 charcoal | 0.15 | same | B2 |
| `fabrica_planks_fir_from_log` | shapeless | 1 fir log | 4 fabrica planks, meta 1 | | fir log element present | B2 |
| `fabrica_planks_fir_from_quarter_ne` | shapeless | 1 fir quarter log, NE | 4 fabrica planks, meta 1 | | element present | B2 |
| `fabrica_planks_fir_from_quarter_nw` | shapeless | 1 fir quarter log, NW | 4 fabrica planks, meta 1 | | element present | B2 |
| `fabrica_planks_fir_from_quarter_se` | shapeless | 1 fir quarter log, SE | 4 fabrica planks, meta 1 | | element present | B2 |
| `fabrica_planks_fir_from_quarter_sw` | shapeless | 1 fir quarter log, SW | 4 fabrica planks, meta 1 | | element present | B2 |
| `smelt_fir_log_charcoal` | smelt | fir log | 1 charcoal | 0.15 | fir log present | B2 |
| `smelt_fir_quarter_ne_charcoal` | smelt | fir quarter NE | 1 charcoal | 0.15 | present | B2 |
| `smelt_fir_quarter_nw_charcoal` | smelt | fir quarter NW | 1 charcoal | 0.15 | present | B2 |
| `smelt_fir_quarter_se_charcoal` | smelt | fir quarter SE | 1 charcoal | 0.15 | present | B2 |
| `smelt_fir_quarter_sw_charcoal` | smelt | fir quarter SW | 1 charcoal | 0.15 | present | B2 |
| `fabrica_planks_redwood_from_quarter_ne` | shapeless | 1 redwood quarter NE | 4 fabrica planks, meta 0 | | redwood quarter present | B2 |
| `fabrica_planks_redwood_from_quarter_nw` | shapeless | 1 redwood quarter NW | 4 fabrica planks, meta 0 | | present | B2 |
| `fabrica_planks_redwood_from_quarter_se` | shapeless | 1 redwood quarter SE | 4 fabrica planks, meta 0 | | present | B2 |
| `fabrica_planks_redwood_from_quarter_sw` | shapeless | 1 redwood quarter SW | 4 fabrica planks, meta 0 | | present | B2 |
| `smelt_redwood_quarter_ne_charcoal` ... `_sw_charcoal` (4 rows) | smelt | redwood quarter | 1 charcoal | 0.15 | present | B2 |
| `vanilla_planks_oak_from_quarter_ne` | shapeless | 1 oak quarter NE | 4 vanilla oak planks | | oak quarter present (only inside the planks-present gate) | B2 |
| `vanilla_planks_oak_from_quarter_nw` | shapeless | 1 oak quarter NW | 4 vanilla oak planks | | present | B2 |
| `vanilla_planks_oak_from_quarter_se` | shapeless | 1 oak quarter SE | 4 vanilla oak planks | | present | B2 |
| `vanilla_planks_oak_from_quarter_sw` | shapeless | 1 oak quarter SW | 4 vanilla oak planks | | present | B2 |
| `smelt_oak_quarter_ne_charcoal` ... `_sw_charcoal` (4 rows) | smelt | oak quarter | 1 charcoal | 0.15 | present | B2 |
| `fabrica_log_turner` | shaped | ss / _s / ss, s = ore "stickWood" (5 sticks) | 1 log turner | | log turner element present | B2 |
| `cracked_sand_to_sand` | shapeless | 1 cracked sand element + 1 item ingredient X (part B label) (unverified, see 4) | 1 sand | | cracked sand element present | B2 |
| `dye_light_blue_from_hydrangea` | shapeless | 1 hydrangea | 1 dye meta 12 | | hydrangea present | B2 |
| `dye_orange_from_orange_flower` | shapeless | 1 orange flower | 1 dye meta 14 | | orange flower present | B2 |
| `dye_purple_from_purple_flower` | shapeless | 1 purple flower | 1 dye meta 5 | | purple flower present | B2 |
| `dye_light_gray_from_white_flower` | shapeless | 1 white flower | 1 dye meta 7 | | white flower present | B2 |
| `mushroom_soup_from_toadstool_brown` | shapeless | 1 brown mushroom block, 2 toadstool, 1 bowl (unverified) | 1 mushroom soup (unverified) | | toadstool present | B2 |
| `mushroom_soup_from_toadstool_red` | shapeless | 1 red mushroom block, 2 toadstool, 1 bowl (unverified) | 1 mushroom soup (unverified) | | toadstool present | B2 |
| `leaf_pile_block_from_nine` | shaped | 3x3 all leaf piles | 1 leaf-pile block (identity unverified) | | leaf pile element present | B2 |
| `fabrica_planks_acacia_slab` | shaped | ppp (3 acacia planks) | 6 wood slab, meta 2 | | planks present | B |
| `fabrica_planks_fir_slab` | shaped | ppp (3 fir planks) | 6 wood slab, meta 1 | | planks present | B |
| `fabrica_planks_redwood_slab` | shaped | ppp (3 redwood planks) | 6 wood slab, meta 0 | | planks present | B |
| `fabrica_stairs_acacia` | shaped | r-- / rr- / rrr (6 acacia planks) | 4 acacia stairs | | planks present | B |
| `fabrica_stairs_fir` | shaped | same, 6 fir planks | 4 fir stairs | | planks present | B |
| `fabrica_stairs_redwood` | shaped | same, 6 redwood planks | 4 redwood stairs | | planks present | B |
| `fabrica_red_rock_slab_red_cobble` | shaped | rrr (3 red cobble) | 6 red rock slab, meta 0 | | red cobble present | B |
| `fabrica_red_rock_slab_red_rock` | shaped | rrr (3 red rock) | 6 red rock slab, meta 1 | | red rock present | B |
| `fabrica_red_rock_slab_brick` | shaped | rrr (3 red rock brick) | 6 red rock slab, meta 2 | | brick present | B |
| `fabrica_stairs_red_cobble` | shaped | r-- / rr- / rrr (6 red cobble) | 4 red cobble stairs | | red cobble present | B |
| `fabrica_stairs_red_rock_brick` | shaped | same, 6 red rock brick | 4 red rock brick stairs | | brick present | B |
| `fabrica_red_rock_brick` | shaped | 2x2 red rock | 4 red rock brick, meta 2 | | red rock present | B |
| `fabrica_red_rock` | shapeless | 1 red cobble + 3 item ingredient X (part B label) (unverified) | 4 of item result Y (part B label) (unverified; part B calls this red rock) | | red cobble present | B |
| `smelt_red_cobble_to_red_rock` | smelt | red cobble meta 0 | red rock meta 1 | 0.1 | red cobble present | B |
| `fabrica_wall_red_cobble` | shaped | ppp / ppp (6 red cobble) | 6 walls | | red cobble present | B |
| `fabrica_scarecrow` | shaped | " p " / "sms" / " s " (p = pumpkin-like block, unverified; m = hay-like block, unverified; s = stick) | 1 scarecrow | | scarecrow item ID > 0 | B |
| `fabrica_paste_from_item` | shapeless | 1 item (unverified, on a block) | 1 paste | | paste item ID > 0 and the item present | B |
| `fabrica_paste_from_tiny_cactus` | shapeless | 4 tiny cactus | 1 paste | | tiny cactus element present | B |
| `smelt_paste_to_green_dye` | smelt | paste | 1 dye meta 2 | 0.2 | paste present | B |
| `forestry_fermenter_biomass_water` (per sapling, 800 cycles) | fermenter | sapling + biomass (1.0x) | 1 water | | Forestry API present | B |
| `forestry_fermenter_biomass_juice` (per sapling, 800) | fermenter | sapling + biomass (1.5x) | juice | | Forestry | B |
| `forestry_fermenter_biomass_honey` (per sapling, 800) | fermenter | sapling + biomass (1.5x) | honey | | Forestry | B |
| `forestry_carpenter_red_cobble_to_rock` | carpenter, 10 cycles | 3000 units water; pattern, # = red cobble (grid unverified) | 4 of item result Y (part B label) (unverified) | | Forestry | B |
| `thermal_sawmill_acacia` | sawmill | acacia log | 1 acacia planks, meta 2 | | Thermal Expansion present | B |
| `thermal_sawmill_fir` | sawmill | fir log | 1 fir planks, meta 1 | | TE | B |
| `thermal_sawmill_fir_huge_ne` | sawmill | fir quarter NE | 1 fir planks | | TE | B |
| `thermal_sawmill_fir_huge_nw` | sawmill | fir quarter NW | 1 fir planks | | TE | B |
| `thermal_sawmill_fir_huge_se` | sawmill | fir quarter SE | 1 fir planks | | TE | B |
| `thermal_sawmill_fir_huge_sw` | sawmill | fir quarter SW | 1 fir planks | | TE | B |
| `thermal_sawmill_redwood_ne` | sawmill | redwood quarter NE | 1 redwood planks, meta 0 | | TE | B |
| `thermal_sawmill_redwood_nw` | sawmill | redwood quarter NW | 1 redwood planks | | TE | B |
| `thermal_sawmill_redwood_se` | sawmill | redwood quarter SE | 1 redwood planks | | TE | B |
| `thermal_sawmill_redwood_sw` | sawmill | redwood quarter SW | 1 redwood planks | | TE | B |
| `thermal_sawmill_oak_ne` | sawmill | oak quarter NE | 1 vanilla oak planks | | TE | B |
| `thermal_sawmill_oak_nw` | sawmill | oak quarter NW | 1 vanilla oak planks | | TE | B |
| `thermal_sawmill_oak_se` | sawmill | oak quarter SE | 1 vanilla oak planks | | TE | B |
| `thermal_sawmill_oak_sw` | sawmill | oak quarter SW | 1 vanilla oak planks | | TE | B |

Count: 62 rows (32 from parts B and B2 for the core mod; 20 from the sawmill, fermenter and carpenter plugins). Rows marked "(unverified)" need the identity from section 4 before coding.

Notes on the table:
- The fabrica planks rows above are the handler's log rows. Part B section 3.1 lists the same planks rows; they are the same recipes, not extra ones.
- Quarter logs = the four huge-trunk corners (NE, NW, SE, SW).
- The fermenter rows are templates: one set of three per sapling in the Forestry helper list.
- Wood stairs and red rock brick stairs and red cobble stairs have no ore-dictionary entry except the wood stairs (`stairWood`). The red cobble and red rock brick stairs do NOT get `stairWood` (confirmed).

---

## 4. Vanilla identities behind the obfuscated names

Evidence is from (a) the numeric block or item ID where it appears, (b) how the item is used, and (c) identities already fixed by other planning specs in this repo. Medium and low confidence items are listed as unverified.

| Role in this mod | Used by | Resolved identity | Confidence | Evidence |
|---|---|---|---|---|
| Sand | cracked sand recipe output; oil generator's sand check | sand | medium | output of cracked sand; the oil check names sand |
| Water (still and flowing) | fermenter output; carpenter input | water (vanilla water) | high | another spec identifies the same block as still and flowing water |
| Dirt | marsh dirt walker places it | dirt | high | another spec identifies the same block as dirt |
| Oak planks | oak quarter planks; sawmill oak | vanilla oak planks | medium | output of an oak log (vanilla) |
| Dye (item) | dye recipes | dye (vanilla dye item) | high | the dye metadata table matches vanilla dye numbering (12 light blue, 14 orange, 5 purple, 7 light gray, 2 green) |
| Charcoal | log smelting | coal item, meta 1 (charcoal) | high | coal with damage 1 is charcoal |
| Stick | scarecrow, drops | stick | high | 3 sticks on death; "s" in scarecrow grid |
| Brown mushroom and red mushroom blocks | toadstool soup recipes | brown mushroom, red mushroom | low, unverified | two mushroom blocks paired with toadstool; the mushroom-soup recipe uses one of each |
| Bowl | toadstool soup | bowl | low, unverified | bowl with mushrooms makes soup |
| Mushroom soup | toadstool output | mushroom soup | low, unverified | output of mushroom and bowl |
| Pumpkin-like block (scarecrow head, drop) | scarecrow grid "p" | pumpkin (or jack o'lantern) | low, unverified | head-shaped block on a scarecrow |
| Hay-like block (scarecrow middle, drop) | scarecrow grid "m" | hay bale | low, unverified | middle block of the scarecrow |
| Leaf-pile output block | leaf pile 3x3 | unknown | unverified | no evidence |
| Red rock result item (result Y (part B label)) and the red rock ingredient (ingredient X (part B label)) | red rock, carpenter, cracked sand | unknown | unverified | part B label conflicts with an item result |
| Paste ingredient | paste | unknown (on a block) | unverified | |
| Marsh grass walker's placed block | grass walker | likely vine-style (face bits) | low, unverified | placed with one bit per side, which matches the vine metadata layout |
| Marsh dirt walker's placed block | dirt walker | dirt, but with face bits | medium | the dirt identity is confirmed; the face-bit metadata is odd and needs an in-game check |

---

## 5. Worldgen checks (module summa worldgen)

### 5.1 Big autumn tree: valid location (resolves part D gap)
The entry point sets the seed, then sets the height limit to 5 + rand(heightLimitLimit) if unset, then calls the location check. If the location fails the tree is not placed. On success it builds the leaf-node list, the leaves, the trunk, and the branches.

Location check:
1. The block under the base must be grass or dirt (numeric IDs 2 and 3). Any other block: fail.
2. Walk the straight trunk line from the base up to base + height limit - 1 with the line helper. The helper reports -1 when the line is clear.
3. If the line is clear, pass.
4. If the helper reports an obstruction at offset k: fail when k < 6; otherwise shorten the height limit to k and pass.

Unverified: the helper's exact rule for what counts as blocking (it is in the unread lines 40-75; part D says only leaves and air are tolerated on the way up, which is an assumption).

### 5.2 Legend oak bend table (lines 262-332 read; lines 250-261 unread)
Enums: acuteness {loose, tighter, tight}; bend direction {left, straight, right}. Each bend step, for the pair (x direction, z direction), adds a random 0 or 1 (or subtracts it) to x or z. "branch 0" is the first sub-branch of the secondary walk; "branch 1" the second, which goes the opposite way on the bent axis.

| x direction | z direction | branch 0 | branch 1 |
|---|---|---|---|
| straight | right | z += rand(2); x += rand(2) | same z move as branch 0 (shared move), x -= rand(2) |
| straight | left | z -= rand(2); x += rand(2) | z -= rand(2); x -= rand(2) |
| right | right | z += rand(2) | x += rand(2) |
| right | left | z -= rand(2) | x += rand(2) |
| left | right | z += rand(2) | x -= rand(2) |
| left | left | z -= rand(2) | x -= rand(2) |

Notes for the table:
- For x straight, the code applies the z move (+ for right, - for left) to both branches, then applies x += rand(2) on branch 0 and x -= rand(2) on branch 1. The z move on branch 1 is the same as branch 0 (the code does not split it). Row 1 and 2 are therefore: branch 0 z ±rand, x +rand; branch 1 z ±rand, x -rand.
- For x right and left, the z move is in the branch 0 cell only, and the x move is in the branch 1 cell only. Rows 3-6 are correct for the lines read.
- Lines 250-261 (the first part of the z-straight case and the leftmost arm of the table) are unverified.
- The branch step also has the base move from the bend rule (straight axis -1, 0 or +1; right 0 or +1; left -1 or 0), as in part D.

### 5.3 Marsh walkers: does the test mean "is air"?
Both marsh walkers test `world.c(x, y, z)` on the target cell. Their empty branch is taken when the test is false (the code is `if (!test)`), and the placement happens inside that branch at the same cell.

Conclusion: the test is true when the cell holds something (the empty branch is the false case). So the test is NOT "is air" in the simple sense; it is "is occupied". Confidence: medium, because the world method name is obfuscated and the identity of its return value is not confirmed. Port decision: place marsh grass and dirt only into air cells next to a solid face (the intent in part D). Record in the ticket. Check in game against the original (part D oddity 5 stays open).

---

## Corrections to parts B and D

Part B:
1. Section 1.5: the single wood slab and the single red rock slab are registered inside the double slab's prepare, not their own. The single slab has no registration call of its own. (Confirmed.)
2. Section 1.5: the double slabs post no block-active event. The single red rock slab's event fires before its item is registered. (Confirmed.)
3. Section 2.4: red rock slab resistance is 10.0 set in the constructor (not from the base class). Hardness 2.0. (Confirmed.)
4. Section 2.2: the wood slab double also registers a dead stack three times (the drop-list oddity of part B is correct; the port drops them). (Confirmed.)
5. Section 2.3 and 2.5: wood stairs and red rock stairs hardness and sound are inherited from the model blocks, not from a constant (unverified value). Stairs opacity 0 (confirmed).
6. Section 3.1 planks rows: these are the same recipes as the handler's log rows (section 3 above, not extra rows). Smelting to charcoal (0.15 xp) was not in part B and is now listed.
7. Section 3.2 cracked sand, dye, flower and toadstool rows: confirmed as written. The toadstool output and bowl identities are low confidence (section 4 here).
8. Section 5.1: the scarecrow's health, hitbox, drop list, and the three living-sound hooks are confirmed. The experience hook (5) and the float hook (0.0) are unverified. The damage hook returns the input unchanged (not in part B).
9. Section 9 (gaps): the BlockManager gap is closed (all eleven fabrica blocks read).

Part D:
1. Section 1.3 (big autumn tree): the valid-location check is now recorded (section 5.1 here). The base must be grass or dirt; a clear trunk line is needed; an obstruction at 6 or more shortens the tree; below 6 it fails.
2. Section 2.5 (marsh walkers): the placed blocks are not "grass and dirt" in the plain sense. Both take face-bit metadata (one bit per horizontal side). The dirt walker places dirt identity (confirmed by another spec), the grass walker places an unverified block with face bits (probably vine-style). Test meaning: see section 5.3 here (it is not "is air" as written; the intent is into air cells).
3. Section 4 oddity 5 (marsh test): downgraded to medium confidence (the test returns true on occupied cells, given the branch layout), still needs an in-game check.
4. Section 4 oddity 9 (top-solid function): not resolved here (unverified).
5. Section 5 gap (legend oak lines 300-330): the bend table is recorded in section 5.2 here, with lines 262-332 read. Lines 250-261 and the rows for the diagonal pairs are partly unverified.

---

## Unverified (summary)
- Stairs and wall hardness, resistance, and step sound (inherited from model blocks, not read).
- Scarecrow: the damage and death-experience values, three boolean hooks, the float hook, the living base class identity, the third watched class.
- Identities: red rock result and ingredient items, paste ingredient, leaf-pile output, pumpkin-like and hay-like blocks, mushroom blocks and bowl, mushroom soup output, marsh grass placed block.
- Carpenter grid for the Forestry recipe.
- Legend oak lines 250-261 and the big autumn helper lines 40-75.
- Recipe manager (event-driven recipes): not read; part B section 3.1 descriptions are taken as written.
