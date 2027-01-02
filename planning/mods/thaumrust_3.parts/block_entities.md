Vis cost, flux and node calls below (`AuraManager#decreaseClosestAura`, `#addFluxToClosest`) belong to the aura system; aspects are `ObjectTags`. GUI positions are from the GUI's top left, sizes in pixels. Unless said otherwise a GUI is 176x166, its background is drawn from (0, 0) of its own sheet, and it draws no gauge.

### Crucible block entity

**Port rule:** (2026-12-27, deliberate change) an item without aspects is thrown back out whole, with the pop sound (TileCrucible#attemptSmelt has a branch that throws such an item back, but getBonusTags never returns null, so it never runs and the original swallows the item; restore the whole stack, which the original has already emptied by then). Also from the Java: an arcane alembic can only be placed beside a crucible.

`TileCrucible`, `BlockCrucible:49-74`, `:161-196`. State: heat 0-200, water 0-1000 with a "full" flag, aspects (no cap; over 500 it leaks).
- Fills with a water bucket or other water container by right-click (only when not full; the container empties), or by pipes from any side: 1000 mB, nothing accepted once full; it never drains. The original takes any liquid into an empty one and counts it as water at 1000.
- Full and with lava or fire directly below: heat rises 1 + 2 per bellows each tick up to 200, and it boils above 150 (151 ticks from cold with no bellows). Without a heat source it loses 1 a tick. Without water it does not heat.
- Boiling: an item falling in is melted whole, adding its aspects times the stack size (bubble sound); an item with no aspects is thrown back up at 0.35 with a pop. A living entity (not a tallow golem) takes 1 damage (`lh.m`: confirm the type) every 10th contact, 1 in 25 of those adds 1 Flesh.
- Over 500 aspects: each tick 1 random point leaves as flux to the closest node, until 500 remain.
- When anything takes aspects (a wand recipe), or the block breaks, the rest spills: first into alembics on the four sides already holding that aspect, then into any that take it, the remainder as flux. The crucible ends empty, dry and cold.
- Output full does not apply; input runs out: it stays hot and waits. Saved: heat, water, liquid, aspects.
- Bellows on the four sides are counted on placing, neighbour change and spill. Fluid surface: 0.7 of the height (scaled by water while filling) plus up to 0.3 for aspects/500, capped at 1.0; froth, bubbles in an aspect's colour, and overflow over the rim above 500 are particles. No GUI.

### Arcane Alembic block entity

`TileAlembic`: holds one aspect, 16 at most. Takes any amount up to its room when empty or already that aspect, returns the rest. Filled by an adjacent crucible's spill, emptied by glass phials and tallow golems (`ItemEssence`, other parts). Taking more than it holds takes nothing. Broken with contents: they become flux. Full: it refuses, so the crucible's rest becomes flux. No GUI, no energy, no pipes. Saved: aspect, amount.

**Corrected from the Java (2026-12-27):** It is placed only beside a crucible, never by clicking the crucible's top or bottom, and turns to it (BlockCrucibleItem:25-91).

### Warded Jar block entity

`TileJarFillable`, `BlockJar:51-87`: holds one aspect, 64 at most, same rules as the alembic. Broken with contents it drops one Jar of Essentia carrying the aspect and amount; empty it drops itself. Fill level and the aspect's colour show through the glass. Right-click with an empty hand only wobbles it. No GUI. Saved: aspect, amount.

### Brain in a Jar block entity

`TileJarBrain`, `BlockJar:136-186`: pulls experience orbs from 6 blocks around (strength falls to nothing at 7) and eats those touching it, up to 1000 xp; at 1000 it stops pulling and eating. Right-click gives back a random 0 to min(xp, 63) xp as orbs and stops eating for 40 ticks. Broken, it drops all its xp as orbs. The brain turns to a player within 6 blocks or an orb, and sighs every 5-30 s. Saved: xp. No GUI.

**Corrected from the Java (2026-12-27, second round):** Broken, it also drops the jar itself, without xp (BlockJar#getBlockDropped:85-87).

### Arcane Bore block entity

`TileArcaneBore`, `ContainerArcaneBore`, `GuiArcaneBore`. Two slots: a Wand of Excavation (0) and a pickaxe (1).
- Digs only while redstone powers it or its base, both slots hold a tool with more than 1 durability left, and a node is in range. It mines blocks in front of its face, out to 64, in a disc of radius 2 + the wand's Potency (width shown = 1 + 2 x radius), sweeping a spiral of 2 degrees a step.
- Each block takes max(10 - speed, floor(hardness x 2) - speed x 2) ticks, speed = the pickaxe's Efficiency. It skips air, unbreakable blocks (hardness below 0) and those with no collision; a block in the way of the target is mined instead. Every third block costs 1 vis from the closest node; with no node or vis it stops finding blocks.
- Drops: Fortune = the higher of the wand's and the pickaxe's; Silk Touch gives the block; the Pickaxe of the Core turns ore into native clusters at 0.275 + 0.075 x fortune. Items lying within 1 block of the hole are collected too. Each block costs 1 damage on both tools.
- Output: into the inventory in the base's facing direction, through the side facing the base; if there is none or it is full, thrown out of the base that way.
- Self-repair, server side: a wand with Charging gains 5 durability per 50 ticks for 1 vis; a pickaxe with Repair 1 / 2 gains 1 per 40 / 20 ticks (faster above 2: 20 - min(15, 2 x (level - 2))) for 1 vis. These run without power.
- Facing: any of six, changed with a wand; the head swings to it. Right-click without a wand opens the GUI. Sides: no energy, no fluids; hoppers use the two slots from any side (the port must keep each slot to its tool).
- Saved: orientation, base side, both slots. Wrong with a 1-durability tool: idle, not broken.
- GUI: `gui_arcanebore.png`, 176x141, slots wand (26, 18), pickaxe (74, 18), player inventory below. No gauge: a 16x16 mark from (184, 0) covers a slot whose tool is nearly broken. Half-size text at (112, 8): "Width: n", "Speed: +n" (10 lower), "Other properties:" (24), then "Native Clusters", "Fortune n", "Silk Touch" as they apply.

**Corrected from the Java (2026-12-27):** Without a node in range it still digs two blocks before it stops: it asks for vis only on every third block, and 0 vis is always granted (TileArcaneBore:456, AuraManager:256). It stands only on a bore base and drops with its tools when the base goes (BlockWoodenDevice:230-243).

**Corrected from the Java (2026-12-27, third round):** Decided: when only part of a stack fits in the inventory, the rest drops as an item; the original loses it (TileArcaneBore:247-250).

### Arcane Bore Base block entity

`TileArcaneBoreBase`: stores only the horizontal direction items leave by (default north), turned with a wand. It carries redstone to the bore above or below it and has no slots or GUI. Saved: orientation.

### Infernal Furnace block entity

`TileArcaneFurnace` in the centre block (meta 0) of the built structure. 32 stacks, no GUI and no pipe or hopper access: items fall in from the top (`BlockArcaneFurnace:65-97`).
- An item that smelts is stored, stacking; one that does not is burnt with a fizz. With all 32 slots taken the item stays lying on top. A living thing in it takes 3 lava damage and burns 10 s.
- One item every 80 - 20 x bellows ticks (bellows two blocks out on the four sides, at most 3: 80, 60, 40, 20), needing no fuel. Each costs 1 vis from the closest node; without vis the item stays and is tried again next cycle.
- The result flies out of the front (toward the iron-bars block, meta 10) with the recipe's xp. Items with a smelting bonus also give nuggets: with no bellows 1 in 4 for one, else one coin flip per bellows; items on the exclusion list give none.
- Each smelt has 1 in 15 + 5 x bellows chance of 1 Fire or Evil flux to the closest node. Saved: items, cook time. Empty: idle.

**Corrected from the Java (2026-12-27):** When a checked cell is gone, every cell turns back to its own block, the lava vanishes, one Blaze appears above it and the stored items are lost (BlockArcaneFurnace:99-158).

**Corrected from the Java (2026-12-27, third round):** As in the original, the cell south of the heart and the one above it are not checked (BlockArcaneFurnace:121).

### Arcane Pressure Plate block entity

`TileArcanePressurePlate` extends `TileOwned` (owner and access list). One setting, 0-2, changed by right-click by the owner or a full-access ("1") player, others get nothing: "It will now trigger on everything.", "...everything except you.", "...just you." Setting 0 reacts to every entity, 1 to living things that are not the owner or on the list, 2 to the owner and the list. The plate's area is 2 pixels in from each side, 4 high. Emits redstone while pressed. Saved: setting, owner, list. No GUI.

**Corrected from the Java (2026-12-27):** It senses 4 pixels high, not 4 blocks (BlockWoodenDevice:453-461).

### Arcane Worktable block entity

`TileArcaneWorkbench` (on `TileMagicWorkbench`): 3x3 grid (0-8), output 9, wand 10. The output first shows the vanilla recipe for the grid; if none, the arcane recipe when the wand's charge covers its cost less the player's discount (up to 50%). Taking it uses the vis. Grid and wand stay in the block when closed.
- GUI: `gui_arcaneworkbench.png`, 176x176, output (124, 29), wand (124, 61), grid (30, 17) step 18, player inventory at (8, 94). No gauge. Half-size centred text: "n vis" the wand holds at (132, 77), the recipe's cost at (132, 49). Too little charge: the result is drawn dim at (124, 28), with "Insufficient charge" or "This wand is too weak" at (132, 82).
- A wand on it lies on the block's top.

**Corrected from the Java (2026-12-27):** It charges the wand on it from the closest node at the wand's own interval (TileMagicWorkbench:137-148). Hoppers neither fill nor empty it (0 slots on every side, :133-135). Deliberate change: breaking it drops the ingredients and wand but never the uncrafted result (Utils#dropItems:830 drops both, a dupe).

### Arcane Bellows block entity

`TileBellows`: no inventory. Speeds a crucible beside it (+2 heat a tick each) and an infernal furnace two blocks away. On a vanilla furnace it adds 1 cook tick every 3 ticks while it is cooking (progress 1-198), so a smelt takes about 150 ticks, using no more fuel. Pumps from 1.0 down to 0.35 by 0.075 and up by 0.025 a tick, wheezing at the top. Faces the thing it serves. Saved: orientation, whether it is on a vanilla furnace.

### Hungry Chest block entity

`TileChestHungry`, `BlockChestHungry:90-114`: 27 slots, the vanilla chest GUI titled "Hungry Chest" (slots from (8, 18) step 18). An item entity that touches it is stored with an eating sound and the lid snaps open; what does not fit stays outside. Never joins into a double chest. Hoppers use every slot from every side. Spills its contents when broken. Lid opens 0.1 a tick with the chest sounds. Saved: items.

### Crystal cluster block entities

`TileCrystal` (six clusters): one side, the one it hangs on. Every 300 s (the first after a random part of that) it gives 1 vis to the lowest node in range, up to 110% of its base level. Five crystals in the cluster's colour; the mixed one has one of each. No GUI. Saved: orientation. The original counts wall-clock time; the port counts game ticks (6000).

### Crystal Core block entity

`TileCrystalCore`, the node magnet's heart. Inactive until built with a wand; then spins up (speed + 0.001 + speed/100 a tick to 1.0, down 0.01 a tick) and from 0.9 on, every 20 ticks: checks its eight pillar blocks (the corners one and two below), finds the closest node within 24 blocks, and pulls it 1/20 block toward itself; every 80 ticks costs the closest node 1 vis. With a node under 0.2 blocks away it takes it in fully and stops. Broken pillars, or no node: it stops and must be built again. Shows a beam to the node, runes on the pillars, the core rising by its speed. Saved: active, speed, node.

**Corrected from the Java (2026-12-27):** It drops a nether star and 20 shards (BlockCrystal#getBlockDropped).

### Crystal Capacitor block entity

`TileCrystalCapacitor`: stores 100 vis. Every 5 s (100 ticks in the port) it takes 1 vis from the first node in range above its base level, or gives 1 to the first one below. Full: takes none. Empty: gives none. No GUI; brightness shows the amount. Saved: storedVis.

**Corrected from the Java (2026-12-27):** In range means within the node's full base level in blocks, not base / 4 (AuraManager#getAurasWithin:235-242). It keeps its vis on its item (BlockCrystal:171-187).

### Empty Space block entity

`TileHole` (on `TileMemory`), what the Portable Hole makes: remembers the block and block entity it replaced and puts them back after 120 ticks. A hole with depth left opens the 3x3 ring around itself (one deep) and the next block along its direction on its first tick, until depth or an unbreakable block ends it. No collision, unbreakable, no item. Its walls show the moving star field where they touch solid blocks, with sparkles at the edges. Saved: old block, its data, countdown, count, direction.

**Corrected from the Java (2026-12-27):** A hole never replaces a block that has a block entity, so it never holds a chest (ItemPortableHole:45, :52).

### Infusion altar screen

`GuiInfusionWorkbench`, `ContainerInfusionWorkbench`: 176x187, `gui_infusionworkbench.png`; output (132, 28), wand (132, 61), grid (36, 8) step 20, player inventory at (8, 106) and the hotbar below. Takes arcane recipes first, then infusion. For an infusion recipe its aspects are drawn in a row of 16x16 icons at (24 + 16 x n + 8 x (5 - count), 72) with their amounts, pulsing faint when the altar has not found enough; hovering names the aspect. Charge text at (140, 77), cost at (140, 49), dim result and warnings as on the worktable. No gauge.

### Research table screen

`GuiResearchTable`, `ContainerResearchTable`: 240x242, `guiresearchtable.png`; five item slots (15, 16) step 24 down, notes (75, 65), paper (75, 97), player inventory (40, 160), hotbar (40, 218). Not gauges: the research button at (76, 40), 15x15, from (241, 0) when usable, (241, 15) when not (150 ms between presses); the switch at (51, 130), 29x7, from (109, 246) "Cursory" or (87, 246) "Thorough". Button ids: 0 research, 1 switch. The five offered aspects show at (48, 32 + 16 x n) with amount and bonus, faint after 10 failures. The notes' aspects orbit (167, 76) at 15 + 40 x progress pixels, unknown below 20-30% progress, joined by shaking lines that steady with progress and boxed when finished. Hovering (103, 12) 17x17 unrolls the parchment: the research's text, in the enchanting alphabet below 50% total progress.

### Hand mirror screen

`GuiHandMirror`, `ContainerHandMirror`: 176x166, `guihandmirror.png`, one slot (80, 24). An item put in goes to the linked mirror at once; the mirror itself put in closes the screen; if it cannot be sent it stays and comes back on closing.

### Golem screens

Right-clicking a golem opens its screen (176x166, golem drawn at (51, 75) looking at the pointer); a worker pauses while it is open. The `display type` 2 (`getGolemTypeForDisplay`) is a golem with the intelligence core.
- Colour picker: arrows 8x8, minus at (139, 10), plus at (153, 10), ids 0 and 1, through none, 0-15; swatch 6x6 from (200, 0) tinted at (147, 11); the name above on hover ("Any color").
- Clay (`guigolemclay.png`): slot (142, 22); with intelligence also (129, 48), (155, 48) and an amount switch at (102, 50), 18x13, id 2 ("Precise amount" / "Any amount"). "What do you want me to keep in this container, Master?"
- Stone (`guigolemstone.png`): the same slots, no switch. "Master, should I move everything from this container, or something specific?"
- Tallow (`guigolemtallow.png`): slot (144, 22), with intelligence (144, 48); its picker is 2 further right. Text by tallow type (water or essences).
- Wood (`guigolemwood.png`): only with intelligence slots (144, 16), (144, 44).
- Iron guardian (`guigolemiron.png`): no slots; with intelligence four 13x13 checks at (124, 5 + 16 x n): Monsters, Animals, Players, Creepers, ids 0-3.
- Advanced clay and stone (`guigolemclay2.png`, `guigolemstone2.png`): six slots at (97, 17), (125, 17), (153, 17), (97, 54), (125, 54), (153, 54), each with its picker at (94 + 28 x c, 5 + 37 x r) and 14 right of it (ids 0-5 down, 6-11 up); clay also the switch at (72, 62), id 22. One of six silly lines, picked on opening.

### Thaumonomicon map screen

`GuiResearchWindow`: 256x230, `gui_research.png` over `gui_researchback.png`. A map dragged with the mouse, view 224x196 at (16, 17), one research per 24-pixel cell at its column and row, clamped to the used area; it reopens where it was closed. Frames 26x26 from row 230 by kind: normal x 0, special + 26, stub 54, lost 86. Finished: full bright; can be learnt: pulsing; not yet: nearly black; hidden ones not learnt are not drawn. Parents and siblings are joined by lines (grey finished, pulsing green when open). Hover shows name and text (unlearnt ones in the enchanting alphabet), "Research Completed!" or "Missing research". Clicking a finished one with pages opens its pages.

### Thaumonomicon recipe pages

`GuiResearchRecipe`: 256x181 drawn at 1.3, `gui_researchbook.png`, overlay `gui_researchbook_overlay.png`. Two pages at a time from `research.xml`, arrows at the bottom corners, Esc or the inventory key back to the map. Page kinds: text, crucible (result, cost "n vis", its aspects), crafting, arcanecrafting, infusioncrafting, compoundcrafting (a structure in layers). Lists of alternatives change every second. Hovering an ingredient shows its tooltip and, if another finished research makes it, "Click for research", which opens it. Warded stone, glass and door pages are stamped "NERFED" when the config turns warding off.

### Research completed popup

`GuiResearchPopup`: a 160x32 achievement-style box sliding in at the top left for 3 s: "Research Completed!", the research's name (shrunk to 125 pixels) and its icon; several queue. The Thaumonomicon then opens at the last one.

### Block entity renderers

Models are the original's `Model*` classes. Sheets under `thaumcraft/resources/`: alembic.png, Bore.png (bore, base; vortex.png in the head, jar.png on it), worktable.png, bellows.png, chesthungry.png, table.png, restable.png, crystal.png (clusters, core), crystalcapacitor.png, jar.png with jarbrine.png and brain2.png, ss_core.png (wand on a table, mirror face), the water tile for the crucible.
- Moves: the bore's turning head and spinning emitter with two beams while digging; bellows pumping; the chest lid; the core spinning and rising; jars wobbling; the brain turning and bobbing; the wand floating over the infusion altar.
- Magic mirror (linked) and empty space draw the end-portal star field (16 layers) on their faces; an unlinked mirror a flat glass.
- `TileFloatingCrystalRenderer` has no user in the original: do not port it.
- `TileTableRenderer` turns the table a quarter for meta 1; `TileResearchTableRenderer` turns four ways and lays the parchment and the inkwell on top.
