# Thaumcraft 4 outline, part K3: remaining container screens

Continues planning/mods/thaumcraft_4.partK2.md (its section 3 table lists the screens; this part reads the ones left open). Sources: ContainerArcaneWorkbench (19-43, 83-133), GuiArcaneWorkbench (25-31, 36-111), ContainerDeconstructionTable (24-37, 86-124), GuiDeconstructionTable (18-21, 26-86), ContainerFocusPouch (23-57), GuiFocusPouch (13-50), GuiHoverHarness (16-45), ContainerPech (27-50, 168-200), GuiPech (17-80), ContainerTravelingTrunk (15-75), GuiTravelingTrunk (17-91), ContainerGolem (18-136), GuiGolem (44-454).

Slot convention: "slot n" is the container slot index in the order the constructor adds it. Player inventory rows are listed as `main 9-35` (index, x, y) and hotbar as `hotbar`. Window size in pixels is `field_146999_f x field_147000_g`.

## 1. Arcane workbench (ContainerArcaneWorkbench / GuiArcaneWorkbench)

- Window 190 x 234. Background: sheet `textures/gui/gui_arcaneworkbench.png`, drawn once at window (0, 0) full size 190 x 234 (blend on, alpha 1). No gauges and no buttons.
- Slots:
  - 0: crafting output (SlotCraftingArcaneWorkbench) at (160, 64). Result of the matched arcane recipe.
  - 1: wand slot (SlotLimitedByWand) at (160, 24). Only accepts a wand that carries vis.
  - 2 to 10: 3 x 3 crafting grid, tile slots 0 to 8. Slot 2 + r*3 + c at (40 + c * 24, 40 + r * 24), so slot 2 at (40, 40), slot 10 at (88, 88).
  - main 11-37: player inventory at (16 + c * 18, 151 + r * 18).
  - hotbar 38-46: at (16 + c * 18, 209).
- Aspect cost tags (drawn, not slots): six primal cost tags at aspectLocs, in this order: (72, 21), (24, 43), (24, 102), (72, 124), (120, 102), (120, 43). Each is drawn at (x - 8, y - 8) with `drawTag`, blend 771. Primal i is the i-th of `Aspect.getPrimalAspects()`, skipped when its cost is 0. Amount = cost; when a wand is in the wand slot, amount = cost * wand consumption modifier for that aspect. Alpha 1.0 when the wand's vis for that aspect covers amount * 100; otherwise alpha = 0.5 + 0.2 * sin((ticks + count * 10) / 2) - 0.2 (pulsing between about 0.3 and 0.5). Only the first six primals are read (the loop stops after index 5).
- Output preview: when no wand covers the whole cost, the recipe output item is drawn at (window 160, 64) in grey (0.33 each channel, alpha 0.66), and the text "Insufficient vis" in colour 15625838 at (168, 46), scale 0.5, centred on its width.
- Foreground layer: nothing extra (`drawGuiContainerForegroundLayer` is empty).
- Shift-click (ContainerArcaneWorkbench.func_82846_b):
  - From slot 0 (output): merge to 11-46 (inventory and hotbar), then the stack is cleared.
  - From slot 11-37 (inventory): a wand that is not a staff goes to slot 1 (wand slot); everything else goes to hotbar 38-46.
  - From slot 38-46 (hotbar): a non-staff wand goes to slot 1; everything else goes to inventory 11-37.
  - Any other slot (grid 2-10, wand slot 1): merges to 11-46.
  - The move is partial-friendly: the source stack shrinks and the slot empties when all moved.

## 2. Deconstruction table (ContainerDeconstructionTable / GuiDeconstructionTable)

- Window: not set in the GUI constructor, so the size is the GuiContainer default (176 x 166); unverified, the container's own size is not set in the constructor either.
- Background: sheet `textures/gui/gui_decontable.png`, drawn at window (0, 0) with the window size (blend on).
- Slots:
  - 0: aspect input (SlotLimitedHasAspects) at (64, 16). Accepts only items with aspects.
  - main 1-27: player inventory at (8 + c * 18, 84 + r * 18).
  - hotbar 28-36: at (8 + c * 18, 142).
- Gauge (break progress): when `breaktime > 0`, `i1 = getBreakTimeScaled(46)`, then sheet `u176 v(46 - i1)`, 9 x i1 at (93, 15 + 46 - i1) (fills bottom-up over a 46 px column at x 93, y 15 to 61).
- Aspect output: when the table holds an aspect (`tableInventory.aspect`), it is drawn with `drawTag` at (64, 48), 16 x 16 hit area (x 64..79, y 48..63 in window pixels), amount 0.0, blend default.
- Hover tooltip: when the mouse is over that 16 x 16 cell, a custom tooltip with the aspect's name and its localised description, colour index 11, drawn at (mouseX, mouseY - 8).
- Click: a left click inside the 16 x 16 aspect cell, with an aspect present, sends the container's button 1 (the container handler was not read; unverified) and plays the sound `thaumcraft:hhoff` at volume 0.2, pitch 1.0 + random * 0.1, at the player position.
- Shift-click (ContainerDeconstructionTable.func_82846_b):
  - From slot 0: all of 1-37 (inventory and hotbar).
  - From a player slot with object or bonus tags (`getObjectTags` / `getBonusTags` not empty): into slot 0 only.
  - From slots 1-27 without tags: to hotbar 28-37.
  - From slots 28-36 without tags: to inventory 1-27 (the code moves 1-28, same range).
  - The stack is cleared when it fully moves; otherwise shrinks.

## 3. Focus pouch (ContainerFocusPouch / GuiFocusPouch)

- Container: 18 slots of focus items (`SlotLimitedByClass` for `ItemFocusBasic` only) in the pouch inventory (`InventoryFocusPouch`) at (37 + (a % 6) * 18, 51 + (a / 6) * 18) for a = 0 to 17: a 6 x 3 grid, x from 37 step 18, y from 51 step 18. So the grid covers x 37-127 and y 51-105.
- Slot indices: pouch 0-17 (the first 18 added slots); main 18-44 at (8 + c * 18, 151 + r * 18); hotbar 45-53 at (8 + c * 18, 209).
- Pouch contents are loaded from the pouch item's NBT (`getInventory`) on the server only (client loads through sync).
- Window and background: GuiFocusPouch (13-50) read only the class header; its draw method and window size are NOT read in this part (unverified). Expect the same window sheet family as the workbench; check with `make java-show MEMBER="GuiFocusPouch#func_146976_a"` in the next part.
- Shift-click and close: not read (ContainerFocusPouch 59-85 unread in this part).

## 4. Hover harness (ContainerHoverHarness / GuiHoverHarness)

- Window: `GuiHoverHarness` does not set a size, so the GuiContainer default applies (176 x 166; unverified against the container constructor, which was not read).
- Background: sheet `textures/gui/guihoverharness.png`, drawn full window size at window origin ((screen width - 176) / 2, (screen height - 166) / 2). Blend on, colour white.
- Closing: each draw, when the player's held-slot item (`blockSlot = currentItem` at open) is empty, the player closes the GUI (`closeScreen`).
- Slots (ContainerHoverHarness 22-41): slot 0 is the jar slot at (80, 32), a plain Slot on the harness inventory; it is loaded from the armour's `jar` NBT on the server. Player inventory via bindPlayerInventory (the harness's own copy, not read; unverified). Held-slot index = current item + 28 (container index, unverified against the layout above).
- `GuiHoverHarness.func_146983_a` (line 31-33) returns false: the GUI does not pause the game.

## 5. Pech trading (ContainerPech / GuiPech)

- Window 175 x 232 (set in the GUI constructor). Background: sheet `textures/gui/gui_pech.png`, drawn at window (0, 0), size 175 x 232.
- Slots:
  - 0: trade input (plain Slot) at (36, 29).
  - 1 to 4: trade outputs (SlotOutput, the player cannot place items in): slot 1 at (106, 20), slot 2 at (124, 20), slot 3 at (106, 38), slot 4 at (124, 38).
  - main 5-31: player inventory at (8 + c * 18, 84 + r * 18).
  - hotbar 32-40: at (8 + c * 18, 142).
- Trade-ready glow: when the input holds a valued item (`pech.isValued`), slots 1 to 4 are empty, sheet `u176 v0`, 25 x 25 at (67, 24).
- Confirm button: the same 25 x 25 cell at window (67, 24). A left click inside it, with the same conditions as the glow, sends container button 0 (the trade) and plays `playButton` (the click sound).
- Shift-click (ContainerPech.func_82846_b):
  - From slot 0 or slots 1-4: into 5-40 (player inventory and hotbar), with the stack-merge flag.
  - From slots 5-40: into slot 0 only.
- Gauges: none.

## 6. Traveling trunk (ContainerTravelingTrunk / GuiTravelingTrunk)

- Window: the GUI constructor (17-23) does not set `field_146999_f` / `field_147000_g`, so the GuiContainer default applies (176 x 166 unless the class sets it elsewhere; unverified). Trunk rows are the variable part: `numRows = trunk.getRows()`, so the window height grows with the rows unless the default is overridden (unverified).
- Background: sheet `textures/gui/guitrunkbase.png`, drawn at window origin with the window size, blend on.
- Slots:
  - trunk 0 to numRows * 9 - 1: 9 per row, at (8 + c * 18, 15 + r * 23). Note the vertical step is 23 px, not 18.
  - main (player inventory) at (8 + c * 18, 118 + r * 18), indices numRows*9 + 0..26.
  - hotbar at (8 + c * 18, 176), the last 9 indices.
- Gauges:
  - Health bar: `hp = round(health / maxHealth * 39)`, sheet `u176 v16`, hp x 6 at window (134, 2), drawn only at its current length.
  - Upgrade band: when `getUpgrade() == 1`, sheet `u0 v206`, full width x 27 at window (0, 80).
  - Stay marker: when `getStay()`, sheet `u176 v0`, 10 x 10 at window (112, 0).
- Buttons: the GUI click (func_73864_a, 56-82) is not read in this part (unverified); the container's button handler (40-47) is not read either.
- Shift-click (ContainerTravelingTrunk.func_82846_b):
  - From a trunk slot (index < numRows * 9): into the player's inventory and hotbar range (numRows*9 to end), with the merge flag.
  - From a player slot: into trunk slots 0 to numRows * 9, no merge flag.
  - The stack is cleared when it fully moves.
- Opening and closing: the trunk's `setOpen(true)` runs in the container constructor and plays `random.chestopen` (volume 0.5, pitch 0.9 to 1.0). The GUI closes when the trunk dies (`field_70128_L`).

## 7. Golem inventory (ContainerGolem / GuiGolem)

- The window size is not set in the GUI constructor (44-50) and the background draw (96-275) was not read in this part. Mark window size and sheet unverified; read `GuiGolem#func_146976_a` in the next part.
- Ghost-filter slots (up to 6 visible at a time): index a = 0 to 5 at (100 + (a / 2) * 28, 16 + (a % 2) * 31), so columns at x = 100, 128, 156 and rows at y = 16, 47. Slot `a + currentScroll * 6` of the golem's inventory.
- Filter type per core (`getCore()`):
  - core 5 (fluid core): `SlotGhostFluid` (holds fluids).
  - all other cores: `SlotGhost` with flag 1 (item filter).
  - core 0 ALSO gets a first `SlotGhost` without the flag at the same coordinates, because the first `if` is not an `else`. Two slots per position for core 0 (oddity, see below).
- Scroll: `maxScroll = slots / 6 - 1`, `currentScroll` moves the six-slot window through the inventory. Scroll buttons (`func_75140_a`, 72-111) not read.
- Player inventory after the ghost slots: main at (8 + c * 18, 84 + r * 18), hotbar at (8 + c * 18, 142).
- Shift-click (`func_82846_b`, 113-136) not read in this part (unverified).
- Golem GUI draw (lines 96-154, read): sheet `textures/gui/guigolem.png` at window origin. Per visible ghost slot a: a 24 x 24 cell at (96 + (a / 2) * 28, 12 + (a % 2) * 31) from sheet u184, v = golem type ordinal * 24. When the golem's upgrade 4 level is > 0: a 24 x 12 colour strip at (96 + .., 4 + ..) sheet u72 v168, and a 6 x 6 colour dot at (105 + .., 7 + ..) sheet u0 v176 tinted by the filter's colour. Core 5: the filter's fluid icon drawn 16 px centred at (108 + .., 24 + ..). Scroll (when more than 6 slots): left arrow 24 x 8 at (111, 68), sheet u0 v200 when `currentScroll > 0` else v208; right arrow 24 x 8 at (135, 68), sheet u24 v200 when `currentScroll < maxScroll` else v208.

## 8b. Focus pouch and hover harness shift-click (read in this part)

- ContainerFocusPouch.func_82846_b: the pouch's own held slot (`blockSlot`) cannot be moved. Slots 0-17 (pouch) move to 18 to end, and only if the item is valid for the pouch slot; slots 18+ move to pouch 0-17 only if the focus filter accepts the item.
- ContainerHoverHarness.func_82846_b: the held slot (`blockSlot`) cannot be moved. Slot 0 (the jar) moves to 1 to end with the 64-count merge; any other slot moves to slot 0 only if the jar filter accepts it (1 item max).

## 8. Oddities and bugs for the port (this part)

- Deconstruction table window size is not set in its GUI constructor (GuiContainer default); check the container before porting the layout (unverified).
- Pech and focus pouch GUIs set 175 x 232 but the hover harness GUI sets nothing: its window is the default (unverified).
- Traveling trunk slot rows step 23 px (not 18); the GUI background `guitrunkbase.png` is 176 wide and the upgrade band is 27 px tall at y 80. Port the same pixel geometry or the slots will not match the sheet.
- Golem core 0 receives duplicate ghost slots at each position (two `SlotGhost`, one with the flag, one without); this doubles the filter slot count for core 0 and the scroll maths (`maxScroll`) uses the same count. Port: one filter slot per position.
- Workbench wand slot (slot 1) is marked with `SlotLimitedByWand`; its acceptance test is in another class and was not read (unverified).
- Hover harness container, deconstruction clickButton, and the focus pouch shift-click are not fully read. Treat their slot layouts as unverified until the next part.

## 9. Window sizes checked (screen group 3)

The GUI constructor is the source. A size not set there is the GuiContainer default (176 x 166); whether a container or tile changes it was not read, so those are marked unverified.

| Screen | Set in GUI constructor | Window (w x h) | Note |
|---|---|---|---|
| Alchemy furnace (GuiAlchemyFurnace 16-19) | no | 176 x 166 default (unverified) | constructor only stores the tile |
| Thaumatorium (GuiThaumatorium 25-33) | no | 176 x 166 default (unverified) | refreshes recipes from the container |
| Hand mirror (GuiHandMirror 14-16) | no | 176 x 166 default (unverified) | only builds the container |
| Magic box (GuiMagicBox 19-28) | height only | 176 x 168 (width default) | height = (222 - 108) + 54 = 168, constant; rows only set `inventoryRows`. This corrects partK2, which said the height scales with rows. |
| Focal manipulator (GuiFocalManipulator 44-53) | yes | 192 x 233 | confirmed |
| Research table (GuiResearchTable 67-71) | yes | 255 x 255 | confirmed |

Other sizes read in this part, for reference: arcane workbench 190 x 234, focus pouch 175 x 232, pech 175 x 232, traveling trunk height 200 (width default 176), golem (GuiGolem 44-50) not set (default, unverified).

## 10. HexUtils (axial hex math, client grid and note combining)

Source: HexUtils 7-153 (`Hex`, `CubicHex`, `Pixel`). Hex = axial (q, r). Neighbour directions, index 0 to 5: (1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, 1).

- Hex to pixel, size s: x = 1.5 * s * q; y = sqrt(3) * s * (r + q / 2). Doubles, no rounding. Flat-top layout.
- Pixel to hex, size s (exact constants): qq = (2/3) * x / s; rr = ((1/3) * sqrt(3) * (-y) - (1/3) * x) / s. Then cube-round with the cube triple (qq, rr, -qq - rr).
- Cube round: round each of the three values to rx, ry, rz. Diffs dx, dy, dz = |rounded - value|. If dx is the largest, rx = -ry - rz; else if dy > dz, ry = -rx - rz; else rz = -rx - ry. The hex is (q, r) = (rx, rz). Note the pixel-to-hex call passes its second component as the cube y, so the returned r is the rounded cube z.
- Neighbour: (q + dq, r + dr) for the direction index.
- Distance between hexes a and b: (|dq| + |dr| + |dq + dr|) / 2, integer division.
- Ring of radius R: start at (0, 0), step R times in direction 4 (-1, 1), then for each of the six directions i = 0..5 add R hexes stepping in direction i. Gives 6R hexes; R = 0 gives an empty list (the loop adds only inside the walk).
- Filled area of radius R: the centre, then rings k = 0..R-1 each adding 6 * (k + 1) hexes (in the same walk). Keys are the "q:r" strings.
- `distributeRingRandomly(radius, entries, random)`: builds the ring, takes `entries` items at evenly spaced positions starting at 0 (spacing = ring size / entries, index = round(pos)). The random `start` is computed and never used (oddity).
- Port: use the same formulas in integer q, r. Use the pixel formulas as written (flat-top), not a pointy-top variant.

Oddities for the port:
- `Hex.equals(Hex)` is an overload, not `Object.equals`, so `List.contains` and `HashMap` on Hex objects ignore it. The code keys its map on the "q:r" string, which is safe; port with a proper (q, r) key.
- `distributeRingRandomly` drops its random start. Port: either use the start or drop the parameter; do not claim a random offset.
- Pixel to hex always uses floating point for `size`; a size of 9 (note grid) is consistent with partK2.

## 11. Config key showTags

- Searching the constants list for "showTags" returned no constant in the decompiled tree (the `--consts` outline found 0 matches). The key's name and default are UNVERIFIED. Its use in renderAspectsInGui (partK2) is taken on trust; the config file reader was not read.

## 12. Still open after this part

- Alchemy furnace, thaumatorium and hand mirror container constructors (slots, window overrides) not read in this part; the window sizes above are defaults, not confirmed.
- Hover harness container slots (its single input slot is at (80, 32); the player inventory calls the same bind helper as the pouch, not read) and its shift-click.
- Focus pouch GUI draw sheet (`gui_focuspouch.png`, 175 x 232 full-size background at window origin) is read; its container shift-click (59-85) is not.
- Golem GUI: draw lines 155-275 (rest of the tabs, the golem model and text) and the button handler (330-440) not read.
- Traveling trunk button handler (`func_73864_a` 56-82) and container button 40-47 not read.
- Arcane spa: no class containing "Spa" in the decompiled tree (only particle FX classes match). Not found under that name; no spa screen could be read (unverified whether the spa is in another mod or a different name).
- Golem core variants (see section 7): `ItemGolemCore.hasInventory` is true for cores 0, 1, 2, 5 and 8 and false for 3, 4, 6, 7 and any other core value. Names of the cores and the GUI's per-core tabs were not read.
