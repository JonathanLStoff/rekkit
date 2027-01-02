# TubeStuff: outline and port design

This file: the binding design (D), then the original's behaviour, part A (blocks, items, recipes, buffer, incinerator, duplicator) and part B (crafting table, retrievulator, black hole chest). Where D differs from A or B, D wins.

## D. Port design and decisions (binding for every worker)

Mod id `tubestuff`, licence MIT for our own work, credit immibis (TubeStuff) as the original's author. Ids (`tubestuff:`) and English names: buffer "Buffer", automatic_crafting_table "Automatic Crafting Table Mk. II", black_hole_chest "Black Hole Chest", incinerator "Incinerator", duplicator "Duplicator", retrievulator "Retrievulator"; item retriever_jammer "Retriever Jammer" (max stack 1).

Not ported: the CNC Machine (part B, section 2): no block of the original's six ever makes one, so no player could have it.

Decisions:
- Hardness 2.0, resistance 6, sound of stone (black hole chest: of metal), mined with a pickaxe, always drops. Every block drops what it really holds; the duplicator drops only itself (its template is a copy).
- Duplicator: op only (placing and opening), creative tab only. Handing out copies without end is what it is for: kept. Pipes take copies, nothing can be inserted by a pipe.
- Buffer: `moveItems` really moves; `emitStack` refuses a slot outside 0-17 with "Slot number out of range". Pipes: any neighbour with the shared `ItemConduit` (rekkit_hooks::conduit) that accepts the stack takes the whole stack; with no conduit neighbour the redstone pulse is sent instead, as in the original. Two rows of nine slots.
- Crafting table: a container item that fits neither its cell nor the overflow is dropped on top of the table (never lost). Ingredients match by item, and by damage when the item can take damage; what the recipe gives back for a tool (a worn tool) goes back like a container item. Ghost cells never hold real items and are never taken by a player, a pipe or a break.
- Black hole chest: pages of 13 x 6, pages = floor(used / 78) + 1, at most 16 pages (1248 stacks); a slot keeps its place across a reload. All sides in and out. The engine caps a mod container at 256 slots, so the container is one page of 78 (slots 0-77, the page shown, the same for everyone looking) and the other pages rest in the block entity's `pages` list. While nobody looks, a full page moves its last stack to a page with room and an empty page turns to the first page with items, so pipes reach everything. Shift-click fills the shown page first, then the others. Breaking the chest drops every page.
- Buffer and computers: `setNotify` / `getNotify` and `emitStack`'s token work, but the two events (`...notify`, `...emitStackDone`) are not sent: the shared `Peripheral` trait has no way to queue an event, and adding one breaks the released ComputerCraft, CC sensors and ICBM packages until all are released again. Programs read the slots instead.
- Black hole chest recipe: off in the original by default; shipped off, so no recipe file; it is in the creative tab.
- Retrievulator: the retriever is `rustpower_2:retriever`; the original's "nothing" placeholder item is the retriever jammer. Faces: `facing` (six ways) = the output face.
- Config (`tubestuff` common config): `black_hole_animation = true`, `black_hole_particles = true`.

Block states: buffer, incinerator, duplicator, automatic_crafting_table, black_hole_chest: none except buffer and retrievulator `powered` (`true`/`false`, redstone out; both look the same). retrievulator also `facing` (down, up, north, south, west, east).
Textures (`textures/block/`): buffer; automatic_crafting_table_top, _bottom, _side; black_hole_chest; black_hole (32x32, swirl for the inside); incinerator_top, _bottom, _side; duplicator; retrievulator_output, _input, _side; `textures/item/retriever_jammer`. Screens (256x256 sheets, the screen at the top left): `textures/gui/buffer` (176x150), `automatic_crafting_table` (186x249), `black_hole_chest` (242x203), `duplicator` (190x147), `retrievulator` (186x180).
Slot positions (the item's 16x16 corner, inside the screen): buffer 9x2 at (8+18c, 18+18r), player inventory (8, 68), hotbar (8, 126). All others as part B / part A give them.

Container slot numbers: buffer 0-17; automatic_crafting_table 0 output, 1-9 ghosts, 10-54 input (46-54 overflow); black_hole_chest 0-77 (the shown page); duplicator 0; retrievulator 0-8 setup, 9-17 target, 18 buffer; incinerator 9 inputs that are emptied at once.

Rules crate `mods/tubestuff/src` (edition 2021, no engine types, pure functions): `lib.rs` (`pub const ID`), and one file per block, written by the worker of that block and declared by the scaffold worker: `buffer.rs`, `table.rs`, `retriever.rs`, `hole.rs`. Hooks crate `mods/tubestuff/hooks/src` (edition 2024): `lib.rs` (Hooks impl, scaffold worker), `options.rs`, `buffer.rs` + `buffer_peripheral.rs`, `table.rs`, `retrievulator.rs`, `hole.rs` (storage and screen) + `hole_look.rs` (drawing), `plain.rs` (incinerator, duplicator). Each file but options, lib and hole_look has `pub fn register(r: &mut dyn Registrar)`. A worker who needs another hook of the Hooks trait (a click, a scroll, a client tick) writes a `pub fn` for it and names the call in the final reply; the conductor wires lib.rs.

# Part A: TubeStuff 49.1.2 (Tekkit Classic, MC 1.2.5): behaviour spec, part A

Scope of this part: the block and item set, every recipe, config keys, and the buffer, incinerator and duplicator blocks. The crafting table, logic crafter, retrievulator and infinite (black hole) chest tiles are owned by part B. Their recipes are listed here only where they share the block id.

Dependencies: ImmibisCore (block/tile/item base classes, config and ID registration, basic inventory, container, op checks). Optional: RedPower 2 (filter, timer, logic parts, machine and logic block ids read from its config), BuildCraft Transport (wooden pipe; buffer output into pipes), BuildCraft Energy (redstone engine recipe ingredient), BuildCraft Factory (automatic workbench as crafting-table ingredient), ComputerCraft (buffer peripheral).

## 1. Blocks and items

One block, id from the ImmibisCore registration for the name "tubestuff" (default not in this part). Metadata 0-5:

| meta | English name | tile | hardness | notes |
|---|---|---|---|---|
| 0 | Buffer | buffer | 2.0 | 18-slot storage, item router, ComputerCraft peripheral |
| 1 | Automatic Crafting Table MkII | crafting table (part B) | 2.0 | |
| 2 | Black Hole Chest | infinite chest (part B) | 2.0 | craftable only if config enabled |
| 3 | Incinerator | incinerator | 2.0 | 9 slots, void |
| 4 | Duplicator | duplicator | 2.0 | op-only, template stack |
| 5 | Retrievulator | retrievulator (part B) | 2.0 | |

Block material: iron (hardness 2.0 set twice, no explicit tool; see Not certain). No light value (light 0). Redstone: every variant is a power source; the power output is the tile's redstone_output flag (strong and weak power identical). Only the buffer changes this flag (see section 3); the incinerator and duplicator never set it.

Creative tab: all six metas, including Black Hole Chest even when its recipe is disabled.

Item: one item class with the same six names at metas 0-5 (names are localised; metas 6-15 have no name). Item max stack 64, no durability. Block drops keep their meta.

Item "Retriever jammer" (separate item, not part of the block): default item id 7614 (config key `tubestuff.uselessItem`), stack size 1, texture is cell 5 of the block sheet. No recipe in this mod; creative/give only.

Block texture sheet is the mod's blocks sheet (path under the mod's own art folder). Cell indexes below are layout references only.

Face cells by meta (side: 0 bottom, 1 top, 2 north, 3 south, 4 west, 5 east):
- Buffer (meta 0): cell 3 on all six faces.
- Crafting table (meta 1): bottom 1, top 0, all sides 2 (part B).
- Black Hole Chest (meta 2): cell 4 on all faces (its own animated renderer is part B).
- Incinerator (meta 3): top 7, bottom 1, all four sides 6.
- Duplicator (meta 4): cell 8 on all faces.
- Retrievulator (meta 5): part B.

No facing: buffer, incinerator and duplicator ignore the placement direction. Their texture is the same on every side (incinerator differs only top/bottom). Placement stores nothing for these three.

Rendering: normal cube for all six metas except the Black Hole Chest (part B). Inventory icon: the block rendered as an item with the normal cube model.

Client-only: the block sets random ticking on the client; the BHC particle effect (part B) is the only use.

## 2. Recipes and config

Recipes are registered once on the first in-game tick (the in-game hook returns false, so it is removed afterwards; see Not certain). Items used below: "chest", "planks", "workbench", "cobblestone", "gold ingot", "lava bucket", "obsidian", "diamond block", "wooden pipe" (BC transport), "redstone engine" (BC energy), "automatic workbench" (BC factory), RP2 filter = RP2 machine block meta 3, RP2 timer = RP2 logic block meta 0.

Buffer (meta 0), shapeless, two alternative recipes (both registered when their mod is present):
- RP2 present: filter + chest, plus timer if the RP2 logic block is present.
- BC Transport present: wooden pipe + chest, plus redstone engine if BC Energy is present.
The buffer has no recipe if neither RP2 machine nor BC Transport is present.

Automatic Crafting Table MkII (meta 1):
- RP2 machine present, shaped: row1 `GFG`, row2 `WCW`, row3 `WcW`. F = filter, G = gold ingot, C = workbench, c = chest, W = planks.
- RP2 machine absent, shaped: `GGG` / `WCW` / `WcW` with G gold, C workbench, c chest, W planks.
- BC Transport present, shaped (second recipe, also registered): `PWP` / `WCW` / `PcP`. P = planks, W = wooden pipe, C = automatic workbench if BC Factory is present else workbench, c = chest, G unused.

Black Hole Chest (meta 2): only if `tubestuff.enableBlackHoleChest` (default false). Shaped `ODO` / `OCO` / `ODO`, O obsidian, C chest, D diamond block.

Incinerator (meta 3): only if `tubestuff.enableCraftingIncinerator` (default true). Shaped `CCC` / `CLC` / `CCC`, C cobblestone, L lava bucket. Output 1.

Duplicator (meta 4): no recipe. Creative only.

Retrievulator (meta 5), needs the RP2 machine block, shaped `WWW` / `R T` / `WWW`: W = any planks, R = retriever (left), T = transposer (right), middle empty. Output 1.

Config keys (ImmibisCore Config and RedPower config file):
- `tubestuff.uselessItem` = 7614 (item id)
- `tubestuff.enableBlackHoleChest` = false
- `tubestuff.enableBHCAnim` = true (client)
- `tubestuff.enableBHCParticles` = true (client)
- `tubestuff.enableCraftingIncinerator` = true
- RedPower file `redpower/redpower.cfg`: `blocks.machine.machine.id`, `blocks.logic.logic.id`, `items.logic.parts.id`. A value is used only when the block at that id has the expected RP2 class; otherwise treated as absent.

## 3. Buffer, incinerator, duplicator

### Buffer (meta 0)
Inventory: 18 slots, stack limit 64 (per-item limit applies), name "Buffer". GUI: the stock 3-row chest layout with the player inventory below (no custom art). Right click (not sneaking) opens it for any player; no op or creative limit. Sneak-click places blocks instead.

Saved (NBT): the 18 slots and the `override` flag. Not saved: notify list, pending emit, delay, out-pipe reference, empty latch.

Drops when broken: the block item (meta kept) plus every non-empty stack in the 18 slots.

Redstone: the tile's output flag drives the block's power. It is pulsed by the router below.

Sides: no side restrictions. Any side accepts insertion and extraction through the inventory interface. Sides are not otherwise distinguished.

Router tick (runs server-side only, once per tick, counter-driven):
- Every `delay` ticks, a cycle runs; between cycles, if redstone is on and the counter is over 2, the output turns off and the neighbours are notified.
- `delay` = 100 - 5 x (number of non-empty slots), so 100 ticks empty and 10 ticks with all 18 slots used.
- If no slots have items, the tile sets an empty latch and does nothing until a slot is set again (a slot write clears the latch).
- Normal mode: pick the slot with the largest count (it moves to slot 0, the output slot) unless it holds less than half its max stack, in which case the slot with the smallest count moves to slot 0. Swap if needed.
- Output: if a wooden, gold or basic-logistics BuildCraft pipe is one of the six neighbours (found when neighbours change), slot 0's whole stack is pushed onto that pipe, pointing away from the buffer; on success slot 0 is emptied. With no pipe, redstone pulses high on every cycle regardless of contents.
- Override mode (below): the cycle does nothing until an emit request is pending; then it swaps the requested slot into slot 0 and outputs as above.

ComputerCraft peripheral: type "immibis.tubestuff.buffer", attachable on any side. Method list in index order, arguments are numbers (lua numbers, as Double) unless noted:
- `getItemID(slot)` returns (true, item id) or (true, 0) for empty.
- `getQuantity(slot)` returns (true, count) or (true, 0).
- `getDamage(slot)` returns (true, damage) or (true, 0).
- Error for the three above: wrong argument types -> (false, "Wrong arguments"); slot outside 0-17 -> (false, "Slot number out of range").
- `moveItems(from, to, count)` needs override mode, else (false, "Not in override mode"); wrong types -> "Wrong arguments"; out of range -> "Slot number out of range"; same slot -> "Source and destination are the same"; source count below count -> "Insufficient items in source slot"; different items in target -> "Cannot stack different items"; target overflow -> "Would exceed maximum stack size". On success it returns (true) but moves nothing (see bugs).
- `emitStack(slot)` needs override mode; returns (false, "busy") if an emit is pending; otherwise sets the pending slot, resets delay to 20 and returns (true, token). Token is a global counter.
- `setOverride(bool)`: sets override; turning it off sets the counter to the delay. Returns (true).
- `getOverride()` returns (true, override flag).
- `setNotify(bool)`: adds or removes the calling computer from the notify list. Returns (true).
- `getNotify()` returns (true, whether the caller is in the list).
- Unknown index: (false, "Invalid method index").
- Events: "immibis.tubestuff.buffer.notify" with (item id, count, damage) of slot 0 after each swap that changed it, sent to notify computers. "immibis.tubestuff.buffer.emitStackDone" with the token, sent once when an emit's redstone pulse ends.
- Detach removes the computer from notify; when the list is empty, override is cleared.

### Incinerator (meta 3)
Nine slots that always read empty and discard everything written to them. Accepts any item from pipes, hoppers or other inventory users; the item is destroyed. Stack limit 64. Not openable: right click does nothing (the block is placed normally). Not extractable (every extract gives nothing). No tick, no redstone output, saves nothing, drops only its block item.

### Duplicator (meta 4)
One template slot; stored as a single stack in NBT key `item`. Placement: if placed by a non-op player, or by anything that is not a player (a dispenser), the block is removed immediately and the player gets "Only ops can place duplicators." Ops keep it.

Right click: client does nothing; server, non-op gets "Only ops can open this GUI." and nothing else; op opens the one-slot GUI (title "Duplicator", 190 x 147, slot at x 86 y 24, player inventory and hotbar below, no shift-click). The GUI container checks op each time and reach 8 blocks (squared distance at most 64).

GUI: the op can place a stack into the template and take stacks out; taking reduces the template. Inventory interface for other inventory users (pipes, hoppers): reads return a copy of the template, and extraction returns a copy of the requested count without reducing the template. Inserts are ignored (only the GUI can set it).

No tick, no redstone output, no pipe output.

Drops when broken: the block item only. The template is lost (it is not in the inventory list).

## 4. Bugs and quirks

1. Duplication: extracting from the duplicator through an inventory interface (pipe, hopper, any inventory consumer) copies the template and does not reduce it, so an unlimited supply comes out. Intended behaviour is a finite template (GUI extraction reduces it). The port must reduce the template on every external extraction if it keeps the copy semantics, or drop the external extraction path.
2. Template void: breaking a duplicator loses the template stack. Port: drop the template.
3. moveItems is a dry run: it validates and returns true, but never moves items. Port: move the stack (or return false) and document the chosen behaviour in the ticket.
4. emitStack does not range-check the slot number. A number outside 0-17 (other than -1, which means idle) makes the next router tick index past the slot array and throw. Port: reject with "Slot number out of range".
5. Placement check for non-player placers removes the block; whether the placed item is refunded is not certain (see below).

## 5. Not certain

- Harvest tool: no tool is set for the block; the material is iron. Whether a pickaxe is required for drops follows the base material rules and was not confirmed.
- The base block reports itself as not a normal cube (the base-class override returns false). The render effect (opaque cube lighting, face culling) was not checked.
- The first-tick recipe hook: it is assumed the in-game hook returning false removes itself so recipes register once. Confirm against the loader before porting.
- Whether the duplicator placement refund returns the item to a non-op placer. Not checked.
- Block id default (registered with the ImmibisCore id helper) is outside this part.
- The "auto-pulse only when no pipe" rule assumes the redstone pulse is independent of slot contents; read from the tick branch, not tested in play.
- The one-slot GUI texture and the chest GUI layout are stock-sized; exact art not checked (art is to be drawn fresh).


# Part B: TubeStuff 49.1.2 (Minecraft 1.2.5) - part B behaviour spec

Scope: Automatic Crafting Table Mk II, CNC Machine (logic crafter), Retrievulator, Black Hole Chest. Written in our own words from the original's behaviour; no Java identifiers are used as names. Pixel positions are GUI-local (origin = top-left of the screen texture). Stack limits are vanilla 1.2.5 unless noted.

## 1. Automatic Crafting Table Mk II (tile name "ACT Mk II")

Storage: 55 slots.
- Slot 0: output (one stack).
- Slots 1-9: recipe grid, 3x3, ghost (fake) slots.
- Slots 10-54: input, 5 rows x 9 (45 real slots).
- Slots 46-54 are also the "overflow" area (9 slots, see container items below). Input and overflow overlap in index only in the sense that overflow is the last 9 of the 45 input-range indices; treat them as the same 9-slot range 46-54 used for overflow.

Screen: 186 x 249. Title/tile name "ACT Mk II".
- Output slot: (134, 124).
- Recipe ghost grid: x = 31 + 18*col, y = 107 + 18*row (cols/rows 0-2): x 31/49/67, y 107/125/143.
- Input rows: x = 13 + 18*col (col 0-8), y = 6 + 19*row (row 0-4): y 6/25/44/63/82.
- Player inventory 3x9 at x = 13 + 18*col, y = 168/186/204; hotbar at y = 226.
- Right click opens the table GUI (GUI id 1) and consumes the click.

Ghost slots: recipe slots 1-9 are ghosts. Clicking with an item on the cursor stores a copy of that item with count 0 (it shows as a template, it is not real stock). Clicking with an empty cursor clears the ghost. Ghosts never take items from the player's cursor.

Quick move (shift-click) out of any table slot (output, recipe, input, overflow) moves into the player's inventory 0-35. Shift-click from the player moves into the table range 10-54 only (never output, never recipe). The shift-click path for ghost slots is not verified; see Not certain.

Sides (ISidedInventory; Minecraft side indices: 0 bottom, 1 top, 2 north, 3 south, 4 west, 5 east):
- Side 0 (bottom): range 46-54 (overflow), 9 slots.
- Side 1 (top): range 0-0 (output only) while the output holds an item; nothing otherwise. So tubes pull only the finished output from the top.
- Sides 2, 3, 4, 5: input rows. Side 2 -> slots 10-18, side 3 -> 19-27, side 4 -> 28-36, side 5 -> 37-45. Each 9 slots. Insert and extract both use these ranges (tubes can also pull raw ingredients out of those rows).
- Tubes that insert into the top (side 1) or into the output are refused.

Tick: the table checks every game tick, no interval. Per tick it does at most one craft:
1. If the output is empty and the recipe grid changed since the last check, it finds the first matching recipe in the game's crafting list (shape-sensitive 3x3 match, vanilla list order). If none matches, no recipe is cached.
2. If a recipe is cached, the output is empty, and the last attempt did not fail for lack of input, it tries to craft.
3. Failed attempt: sets an "insufficient input" flag that blocks retries until any table slot changes (a click, a tube insert/extract, a recipe edit). So a stalled table restarts only on a slot change, not every tick.
4. Successful craft: output = recipe result; ingredients consumed as below; the slot-change flag is set.
Redstone output is cleared (set to off and neighbours notified) on ticks where the output is empty and the redstone flag is on. This class never turns the redstone flag on, so its redstone output is not established in this file (see Not certain).

Ingredient matching: for each of the 9 recipe grid cells (ghost template item), the table searches the input range 10-54 in slot order for an item with the same item ID. If the item is damageable (tool-like), the damage value must match too; NBT is not compared. Each input slot can supply up to its own stack count across all cells in one craft (a per-slot usage counter). A cell that finds no source makes the craft fail.

Consumption: one item per filled cell, taken from the matched input slot. Result = the recipe's output. Each consumed item that is a container item (for example, an empty bucket left behind) is returned: if the cell is empty after the take, the container goes back into that cell; otherwise it goes into overflow 46-54 (merged into existing stacks first). If overflow is full, the container item is lost silently (no drop, no error). Quirk; see Dupes and quirks.

Full output: while the output slot holds an item, no crafting happens at all. The table does not overwrite it. Only taking the output frees it (and clears the output-full flag, which is otherwise unused).

Crafting hook: on each craft the table calls the loader's crafting-taken hooks with a fake player at the table's position. If a hook throws, the table disables the hook for the rest of the session and logs a warning. Gameplay effect: none beyond logs; the craft still completes.

Data saved: all 55 slots, using the standard item list in the tile's NBT. Recipe ghosts are saved as normal stacks, so a ghost with count 0 survives a save and reload.

Drops when broken: not read in these four classes (block class is part of the block file). See Not certain.

## 2. CNC Machine (logic crafter, tile name "CNC Machine")

Storage: 24 slots, all filtered (real stacks, not ghosts). Six groups of four slots each, group base index and filter:
- Group 0-3: stone wafer.
- Group 4-7: stone wire.
- Group 8-11: stone anode.
- Group 12-15: stone cathode.
- Group 16-19: stone pointer.
- Group 20-23: silicon chip.
Each slot accepts only its group's item; a filter item with damage -1 accepts any damage, otherwise the damage must match. Filter item IDs come from the redpower item constants (stock items, not Tekkit-specific).

Screen: 186 x 249. Input slots at x = 34 + 18*col (col 0-3 = slot number within the group), y = 10, 29, 48, 67, 86, 105 for the six groups (wafer, wire, anode, cathode, pointer, chip). Output slots: 18 in a 3x6 grid at x = 115, 137, 159 and y = 10, 32, 54, 76, 98, 120. Player inventory 3x9 at (13 + 18*col, 168/186/204); hotbar at y = 226.
The GUI draws one icon of each input group at (10, 10), (10, 29), (10, 48), (10, 67), (10, 86), (10, 105) as a legend, only if the logic part item exists. No text labels.
Right click opens the CNC GUI (GUI id 3) and consumes the click.

Recipes (18 outputs, in slot order, left to right then down, the 9 ingredients are group codes 0=wafer, 4=wire, 8=anode, 12=cathode, 16=pointer, 20=chip; counts are per group, summed over the group's four slots):
- Row 1: timer (2 wafer, 3 wire, 1 pointer, 1 cathode, 2 anode); sequencer (4 wafer, 4 cathode, 1 pointer); state cell (3 wafer, 2 wire, 1 pointer, 1 chip, 1 cathode, 1 anode).
- Row 2: RS latch (1 wafer, 4 wire, 2 cathode, 2 anode); NOR (4 wafer, 3 wire, 1 cathode, 1 anode); OR (4 wafer, 3 wire, 2 cathode).
- Row 3: NAND (2 wafer, 1 wire, 3 cathode, 3 anode); AND (2 wafer, 1 wire, 4 cathode, 2 anode); XNOR (2 wire, 4 cathode, 3 anode).
- Row 4: XOR (3 wire, 3 cathode, 3 anode); pulse former (1 wafer, 2 wire, 3 cathode, 3 anode); NOT (4 wafer, 1 wire, 1 cathode, 3 anode).
- Row 5: buffer gate (2 wafer, 3 wire, 2 cathode, 2 anode); multiplexer (1 wafer, 1 wire, 4 cathode, 3 anode); repeater (3 wafer, 3 wire, 2 cathode, 1 anode).
- Row 6: synchronizer (5 wire, 1 anode, 1 cathode, 2 chip); transparent latch (1 wafer, 2 wire, 5 cathode, 1 anode); counter (4 wafer, 2 wire, 1 pointer, 2 cathode).
Each recipe's nine codes sum to 9 items. The output list matches the 18 cells named in the tile's own comment (timer, sequencer, state cell, RS latch, NOR, OR, NAND, AND, XNOR, XOR, pulse former, NOT, buffer gate, multiplexer, repeater, synchronizer, transparent latch, counter).

Check: a recipe is available when, for every ingredient group, the total stack count across its four slots is at least the number of times that group appears in the recipe. Counts are totals, not per-slot.

Output refresh: the output slots are recomputed only after a click inside this container (any slot click or drag refreshes all 18). Inventory changes made by tubes, or by other players, show up in the output only after the next click. The CNC has no tick, so nothing updates it between clicks.

Output slots: take-only. Inserting into an output is refused. Taking an output: the output is handed over (vanilla pickup hooks run), then one item is removed from the first non-empty slot of each of the recipe's nine ingredient entries (nine removals in total, one per entry, counted per entry, not per group). If the removal check fails, the game throws an error ("items removed but ingredients not available"). Then the tile is marked dirty.

Shift-click: none. Shift-clicking any CNC slot does nothing. Shift-clicking from the output does not craft.

Sides: no tube access on any side (start 0, size 0). Pipes and tubes cannot insert or extract. The TODO in the original notes pipe access was planned, not built.

Redstone: none in or out.

Data saved: all 24 input slots in the tile's NBT. The output is derived, not stored.

Drops when broken: not read (see Not certain).

## 3. Retrievulator (tile name "Retrievulator")

Storage: 19 slots.
- Slots 0-8: "setup" 3x3, real stacks, mirror of the retriever machine's own slots while it works.
- Slots 9-17: "target" 3x3, real stacks. A target stack says which item to keep in the target inventory and how many (the stack count is the required amount).
- Slot 18: buffer (single).

Screen: 186 x 180. Setup grid at x = 10 + 18*col, y = 35 + 18*row (cols/rows 0-2: x 10/28/46, y 35/53/71). Target grid at x = 67 + 18*col, y = 35 + 18*row (x 67/85/103). Buffer at (142, 53). Player inventory 3x9 at (13 + 18*col, 99/117/135); hotbar at y = 157.
Right click opens the GUI (GUI id 4) and consumes the click. Shift-click does nothing in this screen (both directions).

Placement: when placed, the tile stores the face index the game gives it (the output face). The output face is saved in NBT ("outputFace").

Neighbours: output target = the block on the output face. Retriever = the block on the opposite face, and it counts only if it is the RedPower Retriever machine (checked by class name); otherwise there is no retriever and the tile does nothing. The target must be an inventory to work at all.

Re-scan: the neighbours are re-resolved every 20 ticks, and immediately on the next tick after any neighbour change.

Sides and tubes: range 18-18 (buffer only), size 1, on every side. Tubes can insert into and extract from the buffer only.

Buffer push: if the buffer holds a stack, it is merged into the target's accessible range first. If anything is left, the tick stops there. If the target is a sided inventory, the range is that inventory's range for the face that touches the retrievulator; otherwise the whole inventory.

Cycle (runs every tick, the work step every 5 ticks, i.e. at update counter values 15, 10, 5, 0 within the 20-tick cycle):
For each of the 9 positions i:
- R = retriever slot i holds a real item (not the placeholder "nothing" item).
- S = setup slot i holds an item.
- T = target slot i holds a template stack with count c.
1. If T is empty: "busy" if S or R. Nothing else.
2. If T is set but the target inventory holds fewer than c matching items: if S and not R, return S's stack to the retriever slot i, clear S. If neither (not S or R), mark busy. Mark "unsatisfied".
3. If T is satisfied and R and not S: move the retriever's stack i into setup slot i.
4. If T is satisfied and (not S or R): mark busy.
After the 9 positions: if not busy and nothing unsatisfied, put a placeholder "nothing" item (count 1) into retriever slot 0 (tells the retriever it has nothing to do). If not busy and something is unsatisfied, on ticks where the counter is a multiple of 10 (counter 10 and 0), clear the placeholder if it is in retriever slot 0, toggle the redstone output, and notify neighbours.
Net effect: while a target request is unmet and the machine is not busy, the redstone output flips every 10 ticks (a 20-tick square wave). When all requests are met it goes quiet.

Matching for the target count: items match by item ID; damage must match for damageable items (same rule as the crafting table). NBT is not compared.

Redstone input: none read in this class. Output: as above.

Data saved: slots, plus "outputFace".

Drops when broken: not read (see Not certain).

## 4. Black Hole Chest (tile name "Black hole chest")

Storage: unbounded list of stacks. There is no fixed size. Slot indices are positions in this list.
- Page size: 78 slots = 13 columns x 6 rows.
- Pages: maxPages = max(1, floor(n / 78) + 1), where n = number of stacks after trailing empties are removed. Note: when n is an exact multiple of 78 (including 0 = one page), there is always one empty page after the last full one. For example, 77 stacks = 1 page, 78 stacks = 2 pages, 156 stacks = 3 pages. This is the original's rule; keep it.
- Tube view size: the reported inventory size is pages * 78, so tubes see a size rounded up to the next full page (with the extra empty page).

Empty slots: removing a whole stack leaves a hole (empty entry) in place; holes are not compacted during play. New stacks append at the end, or fill a named hole/index when the caller targets an index. Trailing holes are trimmed after any removal, so the list never ends with an empty entry.

Screen: 242 x 203. Title "Black hole chest".
- Page grid: 13 x 6 slots at x = 5 + 18*col (x 5..221), y = 4 + 18*row (y 4/22/40/58/76/94).
- Player inventory 3x9 at (5 + 18*col, 123/141/159); hotbar at y = 181.
- Page text "Page N of M" (N = page+1) drawn at (172, 156), dark grey.
- Previous page button: GUI region x 194-212, y 122-139 (left click only). Next page button: x 220-238, y 122-139 (left click only). These send a click with code 3 (previous) or 4 (next) to the container, which changes page only within 0 .. maxPages-1. The buttons do not affect slots.
- Right click opens the GUI (GUI id 2) and consumes the click.

Page addressing: a slot in the view at page p, position k (0-77) refers to list index p*78 + k. Changing page re-points all 78 view slots (index update), then re-syncs the client.

Shift-click: from the player into the chest, the stack merges into the list range 0 .. n (inclusive, so it can append), in slot order, filling matching or empty holes first. From the chest slot into the player, the stack merges into the player's 36 main slots (0-35, hotbar included).

Access: the chest is usable while the tile is still there and the player is within 8 blocks (squared distance 64 from the block centre).

Sides: no tube access in this file's class (the chest has no tick; tube behaviour depends on the base class, see Not certain). Tubes use the inventory interface: the reported size is pages * 78.

Data saved: list "Items", one entry per non-empty stack, saved in list order. Holes are NOT saved. On reload the list is rebuilt without holes, so every item after a hole moves down to a lower index, and the page layout shifts. Max page count is recomputed when the GUI opens (it is forced to -1 on load and recomputed on the next draw or container open).

Stack limit: stored stacks are the vanilla item max (no black-hole limit). The reported slot-stack limit is 64.

Tick: none (no per-tick logic).

Drops when broken: not read (see Not certain).

Rendering (client only; runs only when the "enable black hole animation" option is on, fancy graphics on, and anaglyph off; otherwise the chest draws only its normal block model):
- Distance cut-offs (squared distance from the viewer to the block): above 1024 (32 blocks), draws a solid black unit cube only. Below 256 (16 blocks), the background sphere is drawn. Below 576 (24 blocks), the centre cage and floor are drawn.
- Stencil silhouette: the cube's silhouette is written to the stencil buffer, then the interior is painted black inside that silhouette, so the chest reads as a black cube with a swirling interior.
- Background layer: 18 unit quads (3 x 2 x 3), texture region 0-0.75 (u) by 0-0.25 (v) of the chest's world texture ("bhc-world.png"), vertex colour 64/255 grey, scaled 2x, scrolled by the time offsets below.
- Rotation: the animation uses wall-clock time in a 24-hour day (ms). Angle A = (t/10) mod 360 about X (100 degrees per second, full turn every 3.6 s). Angle B = (t/30) mod 360 about Y (33.3 degrees per second, full turn every 10.8 s). Angle C = B + 30 * sin(A) about Z (a wobble of +-30 degrees). Texture scroll: u offset = (t mod 10000)/10000 (one full scroll every 10 s), v offset = (1 + cos(B)) mod 1.
- Centre cage: a black wire-like cage from 6 rings (step 0.325 starting at -0.8375, rings at -0.8375, -0.5125, -0.1875, 0.1375, 0.4625, 0.7875), each a square whose half-side is sqrt(2*(1 - v^2)), drawn in three orientations, scaled 0.2, black, UV in the 0.5-1 region. Drawn at the chest centre.
- Floor: a 2 x 2 block quad at y = 0, rotated by angle A about Y, vertex colours (0.25, 0.25, 1.25) at one corner fading to 0.18-0.21 grey, UV 0-1 over the quarter area.
- Outer cube: the chest's own six faces drawn last with white colour, alpha blending, and UV region 0-0.0625 of the world texture (a tiny patch), depth write off during the stencil pass and back on after.

Particles (client only, class of black hole particle): spawn at the chest centre (cx, cy, cz).
- Start: a random direction on the unit sphere (from a uniform cube sample normalised), placed at distance 2.5 from the centre.
- Initial velocity: (-dz/20, 0, dx/20) where (dx, dy, dz) is the offset from the centre to the start point, so particles start with a horizontal swirl around the Y axis.
- Colour: black (0,0,0), alpha full. Texture: random index from a list of 34 particle-sheet tiles (0-7, 16, 17, 19-22, 49, 65, 66, 97, 128-135, 144-151), chosen once at spawn.
- Motion per tick: damping 0.99 on velocity; acceleration toward the centre of magnitude 0.125 / dist (dist = distance to centre); position += velocity; previous position saved.
- Death: removed when dist < 0.5 (falls into the centre) or dist > 8 (flies away). No other lifetime cap in this class.
- Note: the dark swirl look comes from black particles plus the stencil silhouette; no brightness is applied (initial colours are zero, so colour stays black).

## Dupes and quirks
- Black Hole Chest: the page-count rule gives an extra empty page when the count is an exact multiple of 78 (kept as original).
- Black Hole Chest: holes are dropped on save/load, so the layout shifts after reload (kept as original, flagged for the port: this is a real behaviour, keep it).
- Black Hole Chest: a tube or pipe asking for a stack at a size index past the end of the list may hit an out-of-range read in the original (the removal path does not guard it). Port should return empty for out-of-range instead of erroring.
- ACT Mk II: container items that cannot fit into overflow (9 slots) are lost silently. Port: keep the loss (it is the original), or drop them on the ground. Default for us: keep the loss, record it.
- ACT Mk II: the crafting-taken hook is called with a fake player at the table position. Port: skip the hook; no gameplay effect.
- CNC: the output can show a stale result until the next click. Port: refresh every tick (the cleaner default; it does not change the recipe rules).
- CNC: taking an output with missing ingredients throws. Port: refuse the pickup instead of throwing.
- Retrievulator: the 20-tick re-scan means a neighbour change may be seen up to 20 ticks late unless the neighbour-change flag is raised; the flag forces an immediate re-scan.

## Not certain
- ACT Mk II: where redstone output is turned on (this file only turns it off). The base tile class may set it; not read.
- ACT Mk II: shift-click out of the recipe ghost slots moves whatever stack the ghost holds (count 0). Not verified in the container's move path.
- Drops when broken, for all four blocks: the block classes (not in this part) decide this. Not read. Black Hole Chest: unknown whether stored items drop as a stack or are lost.
- Tube access to the Black Hole Chest: the chest's base class decides whether tubes may insert or extract; not read.
- Black hole particle spawn point and rate: the spawner is outside these classes; not read.
- Retrievulator placeholder item: the exact effect on the retriever machine is inferred from how it is used here; the retriever's own code is outside this part.
- Exact item-match rule for damageable items: the damage comparison is taken from the item-equality helper; NBT is assumed not compared.
- Shift-click behaviour of ghost slots and any hidden extra state in the base container classes (ImmibisCore FakeSlotContainer and the fake slot): read only enough to confirm that a click on a ghost slot calls the ghost setter; the base container's merge rules were not read in full.
