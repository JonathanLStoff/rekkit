# tconstruct: structure generation (village smeltery, village tool house, the tinker villager)

Source: TConstruct 1.7.10 build 991 (decompiled). Block-by-block layouts are read from the village piece code, coordinates are relative to the piece's bounding box (x, y up, z). Where a block's name is not resolved in this pass it is marked "(name to confirm)": the test-smith contract resolves it against the registry, the port must not guess.

Registration: villages get the tinker villager (profession id 78943), its trade handler, the tool house piece and the smeltery piece. Both pieces are registered only when the village option is on (config key: add to villages). The smeltery piece is registered only when the Tinkers' Smeltery pulse is loaded; in this single-mod port that pulse is always on, so the smeltery piece is always registered. Decision: register it (cleanest default, no config branch).

## Village smeltery (piece, 9 x 3 x 7)

Placement: village creation weight 9, at most 1 per village. It is set down at ground level: the piece sinks until its floor sits on the average ground height of the footprint (2 blocks of headroom above it). If the footprint is not clear of other pieces or its ground is unsafe, the piece is dropped.

Layout (x 0-8, y 0-2 inside the box, z 0-6):
- Floor: a plain floor block (name to confirm) covers the 7 x 7 footprint at x 1-7, z 0-6, at y 0. Two 1-wide floor strips run along x 0 and x 8 (z 1-5). Under the floor, the ground fill runs down to the foundation line.
- Air: the whole 9 x 3 x 7 box is cleared to air first.
- Smeltery body: a 5 x 3 x 5 block of the smeltery controller block (the Tinkers' smeltery, metadata 2), x 2-6, y 0-2, z 1-5. Inside it a 3 x 2 x 3 cavity of air at x 3-5, y 1-2, z 2-4 is carved out, so the bottom row (y 0) is solid and the walls are 1 block thick.
- Seared bricks (the seared-stone block, the smeltery's base brick) at the four corners of the 3 x 3 interior ring, all at y 1: meta 0 at (1,1,2) and (7,1,2); meta 2 at (1,1,4) and (7,1,4).
- Walls and roof: the outer ring at x 0 and x 8 and z 0 and z 8 is cleared, then the perimeter gets the ground fill and the air above is cleared for y 1 to 5 (the walls are open air above the body). No chest, no villager inside the smeltery.
- Result: a small walled smelter block with a visible 3 x 3 cavity and its seared corners, open on the sides.

Loot: none.

## Village tool house (piece, 7 x 6 x 7)

Placement: village creation weight 30, cap per village is the village's size index plus rand(0-3) (the source's third weight argument). Set down at ground level, headroom 4 blocks.

Layout (x 0-6, y 0-5, z 0-6):
- Foundation: cobblestone (vanilla block) fills the full 7 x 7 at y 0, and the ground fill runs below it.
- Upper floor: a wood-plank floor (planks, metadata 0) at y 0 in the inner 5 x 5 (x 1-5, z 1-5). A 3 x 3 wool block (wool, colour not set in the source; default white) sits at x 2-4, z 2-4 on y 0.
- Corner pillars: logs (wood logs, metadata 0) at the four corners, x 0 and x 6 and z 0 and z 6, from y 1 to y 4.
- Walls: the outer ring at x 0, x 6, z 0, z 6, y 1 to 4, is planks at y 1, 3 and logs at the corners and along y 4, with planks between. Windows (pane blocks, name to confirm) sit at y 2 on each wall, one or two per face.
- Roof: a 7 x 7 layer at y 5 of a roof block (name to confirm) over the whole footprint, plank infill at y 4 on the inside ring.
- Interior air: x 1-5, y 1-5, z 1-5 is cleared to air, except the furnishings below.
- Door: a wooden door (name to confirm) placed at (3, 1, 0), the south wall.
- Stairs or ladder column: a four-block column at (3, 1-4, 5), the ladder block (name to confirm), metadata 3 (facing into the room).
- Workstations (all at y 1, floor level):
  - Tool station (wood tool station, metadata 0) at (1,1,1).
  - Pattern chest (tool station, metadata 5, a chest of wood patterns) at (1,1,2), loot: the house pattern table below.
  - Tool station, metadata 1, at (1,1,3).
  - Crafting station (wood crafting station, metadata 5) at (1,1,4), loot: the house chest table below.
  - Tool station, metadata 10, at (1,1,5).
  - Chest (vanilla chest, facing 3) at (4,1,5), loot: the house chest table below.
  - A workstation-type block (name to confirm, metadata 3) at (5,1,5).
- Clearing: the box above the footprint is cleared to air up to y 9, and the ground fill under the foundation is cobblestone down to the ground line.

Villager: a single tinker villager (profession 78943) spawns at (3,1,3) (the middle of the room), with the trade table below.

Loot tables (the two house tables, defined at mod load):
- House chest table: 3 to 27 picks per chest. Entries: one heart canister (armour item, metadata 1), weight 1, 1 to 1 count; and 12 tool-part types (pickaxe head, shovel head, hatchet head, binding, sword blade, wide guard, hand guard, crossbar, knife blade, frypan head, sign head, chisel head) each in 12 material metadata values (0, 1, 2, 3, 4, 5, 6, 8, 9, 13, 14, 17), each weight 15, 1 to 1 count. Total 144 part entries plus the canister.
- House pattern table: 5 to 30 picks per pattern chest. Entries: wood patterns (metadata 1 to 13, weight 20, count 1 to 3 each) and wood pattern metadata 22 (weight 40, count 1 to 3).

## Tinker villager (profession id 78943)

Registered as a villager profession only when the village option is on. Trades are added only when the trading option is on (decision: both on by default).

On each new villager of this profession, 5 trades are added:
- Four trades, for result metadata 8, 9, 10, 11 of the oreberry item: each takes a random ingredient count in [7, 17] from the ingredient list and an optional second ingredient (only if the first is under 13); the result count is round((total - 5) / 4), at least 1.
- A fifth trade, with the same kind of input, for the second oreberry item (metadata 8).

Ingredient list (one random entry per trade, count capped by the entry's stack size): 64 of the workstation-type block (name to confirm, ladder-like), 64 of a 3-stack block (name to confirm), 64 each of the four barricade blocks (birch, jungle, oak, spruce), 64 of the punji block, 3 each of the wood tool station (metadata 0, 1, 5, 10), 64 each of the landmine (metadata 0 to 3).

Open question (decided): trade result metadata 8-11 is the oreberry item's metadata, not the bush block's metadata (12-15) used in the world generation part. Decision: keep the item metadata as given; the blocks part maps item to block.

## Attributes (what the mod must do)

- The smeltery piece appears at weight 9, one per village, sits on ground, and shows the 5 x 3 x 5 smeltery body with its 3 x 2 x 3 cavity and four seared corners. It has no chest.
- The tool house appears at weight 30 with the cap above, sits on ground, and shows the 7 x 6 x 7 box with the layout above: six workstations at floor level, one door, two chests at (1,1,2) and (1,1,4) and (4,1,5), and one villager at (3,1,3).
- Each house chest rolls 3 to 27 picks from the house chest table, and each pattern chest rolls 5 to 30 picks from the pattern table.
- The tinker villager sells the five berry trades above once per villager, and the ingredient list is the list above.
- Villages with both options off add nothing of this part.

## Open questions

- Several vanilla block names are not resolved in this pass (floor, roof, window pane, door, ladder, workstation-type block, the 3-stack ingredient, the punji block, the barricade names). Decision: the test-smith contract confirms each name against the registry; the blocks part owns the block.
- The wool colour for the tool house centre is not set in the source (default white). Decision: white.
