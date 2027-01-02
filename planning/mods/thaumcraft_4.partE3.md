# Thaumcraft 4 (4.2.3.5) - Part E3: stations left open by Part E

## 1. Arcane worktable (TileArcaneWorkbench, ContainerArcaneWorkbench, GuiArcaneWorkbench)

Block and tile
- It is metadata 15 of the table block (the same block as the plain table, research table and deconstruction table). Tile entity: a magic workbench with 11 item slots (tile indices 0-10), stack limit 64, ticks (no per-tick work in the base class), saved as an "Inventory" list of slot-tagged stacks. Name "container.arcaneworkbench".
- Block: wood material, hardness 2.5, wood sound, not opaque, not a normal cube (rendered by a custom model of a top plus four legs). Creative tab is the Thaumcraft tab. Drops: block item of meta 15. Breaking it drops every stack in the inventory (InventoryUtils.dropItems), the wand included.
- Made from a plain table: right-click with a casting wand on a plain table (meta 0 or 1; any other meta is refused). The block is replaced with meta 15 and a new arcane workbench tile; the held wand (if it is not a staff) moves into tile slot 10 and is cleared from the player's held hotbar slot. The wand is not dropped. Click sound "random.click" at volume 0.15, pitch 0.5. Right-clicking a workbench with no wand opens the GUI (GUI id 13).
- Plain table and research table placement and facing are described in sections 2 and the table outline of Part E; this section only covers meta 15.

Slots (tile index to container index to x,y in the 190 x 234 GUI)
- Tile 0-8: 3 x 3 crafting grid, tile index = column + row * 3. Position x = 40 + col * 24, y = 40 + row * 24 (rows at y 40, 64, 88).
- Tile 9: result slot. Container slot 0 (a crafting-type slot, cannot be placed into). Position x 160, y 64.
- Tile 10: wand slot. Container slot 1. Position x 160, y 24. Accepts only a casting wand that is not a staff (staffs are refused in both insert checks). It is the only tile slot that sided automation can touch (see below).
- Player main inventory: 3 rows of 9, x = 16 + col * 18, y = 151 + row * 18 (y 151, 169, 187).
- Player hotbar: 9 slots, x = 16 + col * 18, y 209.
- Container slot indices: result 0, wand 1, grid 2-10 (the grid is added after the wand), main inventory 11-37, hotbar 38-46. The GUI texture is gui_arcaneworkbench.png, drawn at the full 190 x 234 size, centred.

Choosing the recipe (the result slot)
- Refresh runs on every grid or wand change. First the vanilla crafting recipe for the 3 x 3 grid is looked up; its result goes into the result slot.
- Only when the result slot is still empty and a wand is in the wand slot is the arcane recipe tried. The arcane path first asks the wand whether it can pay the recipe's vis cost (a simulated consume, no vis taken). If it can, the first arcane recipe in the global Thaumcraft recipe list whose matches() accepts the grid (checked in list order, first match wins) provides the result.
- If there is no wand, or the wand cannot pay, the result stays empty. An arcane recipe with no wand in the slot never produces a result.
- The cost of a recipe is its aspect list (fixed aspects, or aspects computed from the grid when the recipe does not fix them). No matching recipe gives an empty cost list.
- Vanilla recipes never need vis. Arcane recipes always take vis from the wand.

Vis display (GUI, drawn each frame)
- Shows the cost of the currently matched arcane recipe, one tag per primal aspect with a non-zero cost, at most 6 tags, in the primal aspect order. Tag positions (centre minus 8 px, relative to the GUI top-left): Aspect 1 (72,21), 2 (24,43), 3 (24,102), 4 (72,124), 5 (120,102), 6 (120,43). The amount shown is the cost times the wand's consumption modifier for that aspect (a discount on wand use).
- A tag pulses in alpha (0.3 + 0.2 * sine of the world time, so 0.1 to 0.5) while the wand has too little vis for that aspect; once the wand can pay it is drawn at full alpha.
- If the wand cannot pay the whole recipe, the ghost of the arcane result is drawn at (160,64) at 33% grey, and the text "Insufficient vis" (scale 0.5, colour constant 15625838) is drawn at about (168,46) in the GUI.
- The GUI shows no text for an empty grid. Foreground layer is empty.

Taking the result
- Shift-clicking or clicking the result slot takes one result. The vanilla path: the grid stacks each lose one item, and container items (buckets and the like) are returned to their grid slot or the player's inventory, dropped if neither works and the item is broken if it is over its durability.
- The arcane path: the wand pays the aspect cost for real (the wand's consumption modifier applies, it is an actual consume with the player as the user), then the grid is consumed as above. The taking slot is refreshed so the next result is computed.
- Shift-click (quick move) as coded: result (container 0) goes to player slots 11-47; a non-staff wand in main inventory (11-37) goes to the wand slot (1), other items go to hotbar 38-47; a wand in the hotbar (38-46) goes to the wand slot (1), other items go to main inventory 11-38; grid and wand slots go to player slots 11-47.

Sided automation (ISidedInventory)
- All six sides expose only tile slot 10, for insert and extract. Insert accepts only a non-staff casting wand. The grid and the result slot cannot be filled or emptied by pipes or hoppers.

Oddities and recommendation
- The arcane result is only shown when the wand can pay (a simulated check), but the same check is repeated at take time; the take-time consume is the real one. Recommend the port do the simulated check on refresh and the real consume on take, as here.
- The shift-click branch in the container is written for a slot numbering that does not match the layout above; the result and grid branches are taken as read. Unverified: quick-move results for grid slots. Recommend the port use explicit slot ranges (result 0, wand 1, grid 2-10, main 11-37, hotbar 38-46) and test each source.
- Unverified: the exact per-aspect pulse curve (the sine term and its constants are read from the GUI draw code only).

## 2. Research table (BlockTable meta 2-9, TileResearchTable, ContainerResearchTable)

Block, item and shape
- One block (the table block) carries the research table in metadata 2 to 9. Metadata 2-5 is the main half (tile TileResearchTable, 2 inventory slots). Metadata 6-9 is the partner half (tile TileTable, a plain table tile with no inventory). The numbers 2-9 are the item's metadata; the item name shows ".research" for them.
- Block: same as the plain table (wood, hardness 2.5, wood sound, not opaque, not a cube). Sided collision boxes per metadata: 2 and 6 extend one block to the negative Z side of the origin, 3 and 7 to positive Z, 4 and 8 to negative X, 5 and 9 to positive X (the box is 1 block longer on the side it faces). Breaking drops all stored stacks.
- Redstone: metadata 2-9 reports a signal level of 2 (the value read from the block's signal method, unverified for what the caller expects).
- Creative tab: the Thaumcraft tab.

Pairing and breaking (neighbour update, runs when a neighbour changes)
- Main half (2-5): looks at the block one step in its facing direction. If that block is not a partner half (metadata 6-9), the main half drops its stacks and turns into a plain table (metadata 0, new TileTable).
- Partner half (6-9): looks at the tile one step in the direction of (metadata minus 4). If that tile is not a TileResearchTable, the partner half turns into a plain table (metadata 0).
- Result: the two halves stand or fall together. Removing either half leaves the other as a plain table or a table with items dropped.
- Placement: the block's placement hook sets the metadata to 0 or 1 from the player's facing for any metadata below 14, so the pairing does not come from that hook. How a pair is created from the item is not confirmed (unverified; the item's use path was not read). Recommendation: the port creates the pair in one action (main at the clicked block, partner one block away in the facing direction, both placed together, one item consumed) and drops the pair on break.

Right-click (open GUI)
- The GUI opens (GUI id 10) on the main half. Clicking the partner half opens the GUI from the main half at the offset of its facing direction. Clicking a plain table next to a research table (side 2-5) opens the GUI from that neighbour. Shift-click (sneak) does not open it.

Tile (TileResearchTable)
- 2 item slots, stack limit 64. Slot 0 is the ink/tool slot (scribe tools), slot 1 is the research notes slot.
- Ticks: once every 601 ticks on the server it recomputes bonusAspects (a per-table bag of aspect counts used by the research GUI). The sources are: sky-open height above the sea level (entropy, air, fire, water, earth, order chances of 1 in 10 or 1 in 20 per try, one of each at a time, so each bag holds at most 1 per aspect), plus nearby blocks (crystals, ore, water, grass-like blocks, and jars and mobs' spawn-related plants are not counted). Only one bonus aspect is added per block scan step; the bag is saved as a list of aspect tags.
- Notes data: when slot 1 holds research notes, the table loads its note data each time the inventory changes. Writing into the notes (placing an aspect hex) takes ink from slot 0 (one use, by the ink-consume call) and writes the hex entry into the note data. The note puzzle itself is not specified here (skipped per the task).

Container (ContainerResearchTable)
- Slot 0: scribe tools only (accepts the scribe-tools interface items), at x 14, y 10.
- Slot 1: research notes only, at x 70, y 10.
- Player main inventory: 3 rows of 9 at x = 48 + col * 18, y = 175 + row * 18 (y 175, 193, 211).
- Player hotbar: 9 slots at x = 48 + col * 18, y 233.
- Shift-click: from slots 0-1 to the player inventory (all of it, last to first); from the player inventory into slot 0 or 1 whichever accepts it.
- Button ids sent by the GUI: button 1 is accepted, button 5 runs the duplicate action on the tile (copies the notes, unverified details).
- The container is valid while the tile is at its place and the player is within 64 blocks squared.

GUI (GuiResearchTable, frame only)
- Window 255 x 255. Background texture guiresearchtable2.png: 255 x 167 main panel at the top-left, plus a 184 x 88 strip at (40, 167). Page arrows at (51,121) and (27,121) (24 x 8 each). An orb button at (35,139), 32 x 16. An extra "dupe" icon at (37,5) appears when the research-dupe flag is set and the note is complete. The aspect palette is drawn at (10,40) with the aspect orbs in one long list (the full aspect list in order).
- Flags read from the player's research progress: RESEARCHER1, RESEARCHER2 and RESEARCHDUPE. RESEARCHER1 gives a 25% orb chance per written aspect, RESEARCHER2 gives a 10% chance of a sound and 50% for the bonus. Both are inside the notes logic (detail not carried over; the note puzzle is skipped).

Oddities and recommendation
- Slot 0 and slot 1 accept only their item classes. Keep that in the port.
- Research table tile is only the main half; the partner's TileTable has no items, so items sit only in the main half. The port should keep both halves in one block entity or make the partner a pure pointer.
- The placement hook overwrites the table metadata with 0 or 1 for any metadata below 14, which would turn a research-table item into a plain table if it went through that hook unchanged. Unverified how the original avoids it. Recommendation: place the pair explicitly, do not rely on the hook.
- The bonus recalculation (every 601 ticks) scans a 17 x 17 x 17 box. Cheap enough, but the port should cache it per chunk or per 600 ticks and keep the same chances.

## 3. Deconstruction table (TileDeconstructionTable, ContainerDeconstructionTable, GuiDeconstructionTable)

Block and recipe
- Table block metadata 14 (tile TileDeconstructionTable). Creative tab: Thaumcraft. Breaking drops its one stack and the tile's stored aspect is lost.
- Recipe (arcane crafting, name "DECONSTRUCTOR", result the table at metadata 14, cost 20 Entropy): the pattern is " S " over "ATP" (2 rows). Ingredients: T = a plain table (metadata 0), S = a thaumometer, P and A = two vanilla items (their field names read; the item names are unverified). It is an arcane recipe, so it uses the wand flow of section 1.

Tile
- 1 item slot (tile index 0), stack limit 64. Slot accepts a stack only if the item has object or bonus aspect tags (the same check as the deconstruction work below).
- Saved fields: "Items" (slot list), "Aspect" (tag of the aspect waiting to be claimed, optional), custom display name (defaults to "container.decontable").
- Work cycle (server only, each tick): if the slot holds an item with tags and no aspect is stored, the break timer starts at 40 ticks and counts down one per tick. The timer pauses at 0 if the item or the state changes (it resets to 0 when the condition fails). At 0 the tile breaks one item: the stack loses one (the whole stack when it was one).
- Chance and aspect: the item's tags (object tags plus bonus tags) are reduced to primal aspects. With probability visSize / 80 (visSize = total vis in the primal reduction, a number taken from the reduction, so a value of 80 or more always succeeds) one primal aspect is chosen at random from the reduced list and stored in the tile. Otherwise nothing is gained but the item is still used up.
- Only one aspect is stored at a time. While an aspect is stored the tile does not work (canBreak is false), so the item is not used up until the aspect is claimed.
- Claiming: clicking the stored aspect's tag in the GUI sends button 1. The server adds 1 point of that aspect to the player's research aspect pool (pool entries are the player's per-aspect research currency, the same pool used by the research table) and clears the stored aspect. No item is given; the aspect goes to the pool. Button 1 is accepted only while an aspect is stored.
- Sided: one slot (index 0) on all six sides, insertion allowed on all sides for items with tags, extraction allowed on all sides. Nothing is exposed as an output slot.
- Block-entity sync: the break timer is sent to the open container as value 0 (for the progress bar). Client reads it back for drawing.
- The tile is valid for a player within 64 blocks (squared distance check).

Container (ContainerDeconstructionTable)
- Slot 0 (the input): x 64, y 16. Accepts only items with tags (SlotLimitedHasAspects).
- Player main inventory: 3 rows of 9 at x = 8 + col * 18, y = 84 + row * 18 (y 84, 102, 120).
- Player hotbar: 9 slots at x = 8 + col * 18, y 142.
- Shift-click: from the input slot to the player inventory (main first; the range 1-37). From the player inventory, an item with aspect tags goes to the input slot (slot 0). Items without tags move between the main inventory (1-27) and the hotbar (28-36) as coded: main to hotbar, hotbar to main.

GUI (GuiDeconstructionTable)
- Background texture gui_decontable.png, drawn at the window size of the container (the GUI sets no size itself, so the base container window size applies; the bar art sits at texture x 176, so the texture is at least 185 pixels wide; exact window size unverified).
- Progress bar: 9 px wide, 46 px tall, drawn at (93, 15) on the window, filled from the bottom as the break timer counts down (height = timer * 46 / 40). Texture source (176, 46 - height).
- Stored aspect tag: 16 x 16 tag at (64, 48) with the aspect name and description as a tooltip on hover. Clicking the tag while it is inside that box plays the aspect button sound and sends button 1 to the server.
- No text labels are drawn by the GUI.

Oddities and recommendation
- Break chance is visSize / 80 and the timer is fixed at 40 ticks per item (2 seconds). Keep both numbers.
- The stored aspect is a single slot of data: while it waits, the machine stops. The port should do the same (the machine must not keep consuming items with an aspect waiting) and should never drop the stored aspect on item removal.
- The ARCANE recipe result is the table at metadata 14, not a new block.
- Unverified: the vanilla item names for P and A, and the window size.

## 4. Focal manipulator (TileFocalManipulator, ContainerFocalManipulator, GuiFocalManipulator)

Block, tile and input
- Its own block with a tile entity (TileFocalManipulator, a tile with one item slot, ticks every tick). Block, texture and placement details are in the block outline of Part E, not repeated here.
- Tile state: one slot (index 0) that takes only focus items (the focus base item). Saved fields: "aspects" (the remaining vis per primal aspect), "size" (total vis of the running job, 0 when idle), "upgrade" (id of the upgrade being applied, -1 when none), "rank" (-1 idle, 0 on reset, 1-5 when a rank is chosen).
- Changing the focus in the slot clears the running job on the server (aspects reset). The GUI sets its reset flag on item change and clears its selection.

Ranks and upgrades
- The rank of the focus is 1 plus the number of upgrades already applied to it, counting up through its applied list while rank is 5 or less. A focus with 5 upgrades has no rank left, and the job is refused.
- The GUI lists the upgrades possible at that rank (from the focus's rank table) in a row, each 16 x 16 icon at x = 48 + index * 16, y = 104. Clicking an icon selects it (click it again to deselect); the GUI shows its cost preview immediately.
- Cost per upgrade, in vis: each aspect of the upgrade type is set to 200 times 2 to the power (rank - 1), then the whole set is reduced to primal aspects. The total of the primal amounts is the job size (vis total).
- Cost in XP: rank times 8 experience levels. Charged once at start, not charged in creative mode. The GUI draws the XP number at (125, 64): red when the player has too little XP, grey otherwise.
- The start is refused if the player has too little XP, the upgrade is not in the rank's list, the focus cannot take it (the focus's own check), or a job is already running (size above 0).

Starting and running
- Start: clicking the progress bar at (48, 88), 96 x 8, while idle and XP is enough, sends the selected upgrade id to the server. The server sets rank, job aspects and job size, takes the XP, and plays the craft-start sound (0.25 volume).
- Vis draw: every 5 ticks the tile drains, for each aspect in the job (largest first), up to 100 units from the vis network at the tile. Each aspect is reduced by what was drained. A full drain for a 100-unit aspect is one step (5 ticks); a 1000-unit aspect takes 10 steps (50 ticks) in parallel with the others, so the job time is about 5 ticks per 100 units of the largest aspect. No vis from the wand or the player.
- The bar fills left to right by aspect colour (96 px wide, 8 px high, colour of each aspect at 0.9 alpha), so it shows what is still needed.
- Completion: when the remaining vis reaches zero and the focus is still in the slot, the focus gets the upgrade (applied with the selected type and rank) and the craft-finish sound "thaumcraft:wand" plays at full volume. The tile then clears its job (size 0, rank -1).
- Failure: if the focus is removed or the job's vis is lost, the job is cancelled with the "craftfail" sound (0.33 volume). Vis already drained is lost and the XP is not refunded. The tile clears its job.
- While a job runs the client shows a particle stream from the tile (a colour that follows the job, about 1 particle per tick with random size and life).

GUI and container
- Texture gui_wandtable.png, window 0 to the field sizes set by the GUI (exact window size unverified). Background drawn at the window origin.
- Focus slot: x 88, y 60. Accepts only focus items.
- Player main inventory: 3 rows of 9 at x = 16 + col * 18, y = 151 + row * 18.
- Player hotbar: 9 slots at x = 16 + col * 18, y 209.
- Shift-click: from the focus slot to the player inventory (1-37); a focus item from the player inventory goes into the focus slot (0); other items move between the main inventory (1-27) and the hotbar (28-36) as coded (same pattern as the deconstruction table).
- The container's button handler: a button id 0 or higher calls the tile's start; if the start fails, the "craftfail" sound plays (0.33 volume). The button id is the upgrade id.

Oddities and recommendation
- The start routine sets the tile's rank before it checks XP and the upgrade. A refused start leaves the rank changed on the server (the GUI resets it on its next draw). Recommendation: compute the rank into a local and store it only when the start succeeds.
- Each upgrade's vis is 200 times 2 to the power (rank - 1) per type aspect, so a rank 5 upgrade costs 3200 per aspect before the primal reduction. Keep the numbers; the reduction makes the total depend on the upgrade type.
- Unverified: the exact window size (the GUI sets its own width and height, not read here) and the exact particle colour formula.

## 5. Arcane bore (TileArcaneBoreBase, TileArcaneBore, ContainerArcaneBore, GuiArcaneBore)

Two blocks
- The bore head (TileArcaneBore) sits on top of the base (TileArcaneBoreBase). The base is directly below the head in the head's base direction. The base has no ticking (its update is off), it stores its orientation (the direction items come out, default side 2), and it is the link for essentia and for item output.
- Turning: right-clicking the base with a wand sets its orientation to the clicked side and plays "thaumcraft:tool" (0.3 volume). Right-clicking the head with a wand sets the head's orientation to the clicked side (0.5 volume). Both call a mark-dirty and the client re-renders.

Base essentia side (TileArcaneBoreBase)
- Accepts entropy suction: every side except its orientation side has suction 128 for entropy. It never outputs or stores essentia (canOutputTo false, takeEssentia and addEssentia return 0).
- drawEssentia(): asks each connected neighbour for 1 entropy (only when that neighbour can output toward the base and has less suction than the base). Used by the head to top up its speed (see below).

Vis and speed
- Every server tick the head drains up to 100 entropy from the vis network at its position and adds drained / 5 to a speed buffer (cap 20). If the buffer is below 20 and the base can draw one entropy essentia from a neighbour, the buffer gets +20 more.
- Digging is allowed only while the head is powered (see redstone) and its items are valid (focus and pickaxe present, pickaxe not near breaking).
- The buffer is spent: each block dug costs 1 from the buffer, and each target choice while the buffer is below 1 makes the dig 4 times slower. In practice: vis or essentia keeps the bore at full speed; with no fuel it works at a quarter speed.
- Vis is the only fuel. No power from the wand, the player or the GUI.

Redstone
- The bore digs only while it is receiving redstone power at its own block, or at the position under it (the base side). A powered bore lowers its dig pause; an unpowered bore does nothing and does not move.

Range and dig pattern
- Width shown in GUI: 1 + (area + maxRadius) * 2, where maxRadius is 2 and area is the focus's "enlarge" upgrade level. The bore sweeps a spiral of radius up to maxRadius + area around the line in its orientation direction, stepping 2 degrees per search.
- Depth: each search walks up to 64 blocks along the orientation line; the first block that is not air, can be harvested, and has hardness of 0 or more is the target. Blocks with hardness below 0 stop the search (unbreakable). A line trace from the bore's front to the target can move the target to the first block actually hit.
- Target timing: the count before breaking = max(10 - speed, hardness * 2 - speed * 2), times 4 when the buffer is empty. Pause between targets (maxPause) = 10 + max(10 - speed, hardness * 2 - speed * 2), times 4 when the buffer is empty; with no target the pause is 20.
- The head's arm moves smoothly to the target direction (about six steps per move, rotation speed grows then shrinks as it reaches the target). The head's visual rumble sound plays about every 1.2 to 1.3 seconds while the arm is moving.
- Speed: the focus's potency upgrade level plus the pickaxe's efficiency enchantment level. Used in the timing formula above.
- Fortune: the focus's treasure upgrade level, or the pickaxe's fortune level if higher. Used as the loot-table fortune.
- Silk touch: the pickaxe's silk touch enchantment, or the focus's silk touch upgrade, if the block can be harvested with silk touch. Silk touch gives the block itself, with fortune 0.
- Dowsing (native clusters): the elemental pickaxe, or the focus's dowsing upgrade. For non-silk digs, the drop is replaced by the special mining result with chance 0.2 + fortune * 0.075.
- Each dig: the block is replaced by a crack-effect marker, then set to air. Drops come from the block's loot table; dropped items on the top of the target are collected too. One point of the pickaxe's durability is used per dig (the pickaxe is removed at 0).
- Lamps: if a tile of the arcane lamp type sits next to the base, each dig also tries to clear a dark tunnel cell at a random offset along the bore line, only where the light level is below 15.

Items out and in
- Drops go into the inventory block one step from the base in its orientation (IInventory; the item is placed into that inventory from the base's side). Whatever does not fit is dropped as an item entity next to the base, pushed a little along the orientation.
- Nothing is stored in the bore for output.

Pickaxe repair (pickaxe in slot 1 with the Repair enchantment, level capped at 2)
- Every 40 ticks it tries to repair the pickaxe. The repair cost per aspect is the item's primal cost times the square root of 2 * amount, times the level. The aspect vis is drained from the network every 5 ticks until the cost is covered, then one durability point is restored per repair (the item class can veto).

Slots and GUI
- Focus slot (container 0): x 26, y 18. Accepts only excavation focus items.
- Pickaxe slot (container 1): x 74, y 18. Accepts only pickaxes.
- Player main inventory: 3 rows of 9 at x = 8 + col * 18, y = 59 + row * 18 (y 59, 77, 95).
- Player hotbar: 9 slots at x 8 + col * 18, y 117.
- Window 176 x 141, background gui_arcanebore.png. Warning icon (16 x 16, texture 184,0) at (74,18) when the pickaxe is one use from breaking.
- Text at half scale, top right: "Width: N" at (112,8), "Speed: +N" at (112,18), "Other properties:" at (112,24), then lines for "Native Clusters" (dowsing), "Fortune N", "Silk Touch" (9 px apart). Text colours: white, grey, and light red, plain text.
- Shift-click: from the slots 0-1 to the player inventory; from the player inventory a focus goes to slot 0, a pickaxe to slot 1, others to the player's own slots 2-38.
- The container is valid while the head is in place and the player within 64 blocks squared.

Oddities and recommendation
- The arm and timing use the same count for speed and pause, so faster focus upgrades make both shorter. Keep the formulas.
- Item output is not capped: the bore can drop items on the ground when the target inventory is full. Keep that.
- Unverified: the exact sizes of the head's drawn arm and the lamp tunnel rules beyond the code above; the TileArcaneBore inventory sides (IInventory sided rules were not read).

## 6. Pedestal, infusion pillar, stabilisers, infusion matrix timing

Pedestal (TilePedestal)
- Tile with one item slot (index 0), stack limit from the base (not read, unverified). Saved slot list and optional custom name ("container.pedestal" style fallback not read). Block render box 1 x 2 blocks tall. No GUI.
- Sided: the one slot is the only slot for all six sides, insert and extract (sided rules not fully read; unverified for the exact extract check).
- Removing its item clears the slot without a world update for the item removal path (only the set path updates).

Infusion pillar (TileInfusionPillar)
- Tile with one saved byte "orientation" (0 by default), no ticking. Render box spans 3 blocks in X and Z (one each way) and 3 in Y (one below, two above). It is a decorative and structural block for the matrix (its use in the stabiliser check was not confirmed; it is not in the stabiliser calls found).

Stabilisers (what counts around the matrix)
- The matrix scans a box of 25 by 25 blocks horizontally (offsets -12 to +12) and 16 vertically (offsets from +5 above to -10 below). Pedestals are only found below the matrix (1 to 10 blocks down) and within 8 blocks horizontally of its centre.
- A stabiliser is any block counted by the scan: one vanilla block (identified by a field reference in the matrix, unverified name), or any block that implements the stabiliser interface and says yes to canStabaliseInfusion. Two blocks in the mod implement it: the candle block and the crystal block (their exact yes-rules were not read).
- Symmetry (the number the recipe gets, stored as an integer): for each pedestal: +2 if a pedestal is at that spot, +1 more if it has an item; for the mirror spot across the matrix: -2 for a pedestal, and -1 more if both hold items. For each stabiliser: +0.1 when it stands, -0.2 when its mirror across the matrix also holds a stabiliser (the sum is added and truncated to an integer).
- Stabiliser detail: the sum counts stabilisers and their mirrors only, not the pedestals. The whole calculation runs once, when the matrix starts its scan (checkSurroundings flag), inside a catch-all.

Matrix tick timing (TileInfusionMatrix)
- Each tick: the counter increases by 1. The scan runs once at the first tick (and again when the flag is set).
- Validity check: every 100 ticks while idle, every 20 ticks while crafting. If the check fails, the matrix deactivates and stops.
- Craft cycle: while active and crafting, one craft cycle runs every countDelay ticks (countDelay is 10 by default, so one cycle per 10 ticks). The number of cycles per craft (craftCount) is set when the craft starts; its value was not read (unverified).
- Each cycle: the pedestal two blocks below the matrix centre must hold an item equal to the recipe input (wildcard metadata allowed when the recipe input uses the wildcard). If it does, the cycle is valid. If it is not valid, or when the instability roll hits (instability above zero and a random 0-499 roll at or below the instability value), one random event happens from a list of 21 weighted outcomes (eject an item in one of the directions, zap nearby, harm nearby entities, and others). The outcomes are only partly read here (unverified for the full list).
- Client side: effects (particles, halo) run each tick, no game changes.

Infusing enchantments (InfusionEnchantmentRecipe)
- A recipe is for one enchantment on one input item, with a research key, essentia cost (aspects), a list of component items (checked with the fuzzy stack comparison), a recipe XP value, and an instability value.
- The matching function checks the input stack for the enchantment and the components in the items list; the same stack-equality helper as the other infusion recipes is used.
- XP and instability are computed from the input stack (calcXP and calcInstability take the input); the essentia cost is scaled by a per-stack multiplier (getEssentiaMod), so cost depends on the input item. The exact formulas were not read (unverified).
- Oddities: the pedestal and the stabiliser checks rely on the block identities found in the scan; a block that gains the stabiliser interface later changes the symmetry without a tile update. Recommendation: recompute on a block change, not only at start.
