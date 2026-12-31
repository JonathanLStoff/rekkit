# Thaumcraft 4 outline, part K1: research GUIs, HUD, keys, network

Source: assets/decompiled/Thaumcraft-1.7.10-4.2.3.5 (behaviour only, written in our own words). Coordinates are in GUI pixels at the normal scale; "pane" means the browser window.

## 1. Research browser (GuiResearchBrowser, a plain screen, not a container)

### Window and map
- Pane (window) is 256 x 230 px, centred on the screen: pane left = (screen width - 256) / 2, pane top = (screen height - 230) / 2. The whole texture of the pane is drawn at pane origin, sheet gui_research.png, source 0,0, 256 x 230.
- Map viewport: 224 x 196 px, starting at pane origin + (8, 17) for the drag hit test, and + (16, 17) for the drawn content (nodes are clipped to the viewport box, so only nodes whose top-left falls within -24..224 horizontally and -24..196 vertically are drawn).
- Node grid: one grid cell is 24 px. A node at (column c, row r) is drawn with its top-left at viewport origin + (c*24 - scrollX, r*24 - scrollY), and the node sprite is drawn 2 px up-left of that point (26 x 26 px box, the 11 px centre is used for lines and the forbidden mark).
- Node icon: 16 x 16 at node + (3, 3) (item icon, or a custom texture quad for a resource icon).

### Category tabs
- Tabs are 24 x 24 px. Up to 9 tabs fit in the left column; a tenth and later go to a right column. The ELDRITCH category is hidden unless the player has completed ELDRITCHMINOR.
- Left column: x = pane left - 24, tab row y = pane top + index * 24. Right column: tab x = pane left + 256 - 8 (drawn with the reversed-u helper), y as above.
- Tab art (gui_research.png):
  - Selected tab: sprite at (152, 232), 24 x 24, drawn with its icon 4 px inset (icon 16 px at tab + (4+2?), see below; exact inset: icon at tab x - 19 + 8 offset for the left column, i.e. icon at tab + (5, 4) for the left column when unselected, and tab + (4, 4) when selected).
  - Unselected tab: sprite at (176, 232) then a 24 x 24 frame at (200, 232) on top; icon drawn 2 px further in (tab + (6, 4) left column, tab + (8, 4) unselected right side).
  - Right column uses the same sprites, shifted; the selected tab is slightly wider (icon shift 14 vs 0).
- Category tab tooltip: the category name is drawn 8 px above the mouse position, white, when the mouse is over a tab.
- Highlighted tab (a category whose item is currently highlighted, from the highlighted list): a 16 x 16 particle-sprite frame, animated 16 frames at row y = 80 of the particle sheet, drawn over the tab's top-left corner (offset -27 horizontally, -4 vertically).

### Panning and scrolling
- Click and drag inside the viewport rectangle (pane + (8,17), size 224 x 196). The first frame of a press only arms the drag; from the next frame, the map moves by the mouse delta, opposite to the drag direction (grab-and-move).
- Clamping: the scroll target is kept within the category bounds: x in [top, bottom - 1], y in [left, right - 1], where for the selected category, with min/max column and row taken from its display ranges:
  - top = min column * 24 - 85, bottom = max column * 24 - 112
  - left = min row * 24 - 112, right = max row * 24 - 61
- Smoothing: each tick the displayed position moves towards the target by 85% of the remaining distance; if the squared distance is under 4, it snaps to the target.
- Backdrop scroll: the category background (its own texture) is drawn as a 112 x 98 source area, scaled 2x to fill the 224 x 196 viewport, at a source offset of (normalised x * 288 / 2, normalised y * 316 / 2), where normalised = (position - bound) / span of the bound pair. So the backdrop slides more slowly than nodes (about 288 px across the whole category range).

### Node art (gui_research.png, all 26 x 26 unless noted)
- Base frame by type, first match wins:
  - round node (fixed shape): (54, 230)
  - hidden node, when research difficulty is not -1 and (difficulty is not 0 or the node is not secondary): (86, 230); otherwise (230, 230)
  - normal node, same difficulty test: (0, 230); otherwise (110, 230)
- Special overlay: (26, 230) drawn on top of the frame for special nodes.
- Colour (tint):
  - completed: full white.
  - not completed but unlockable now (all parents completed): pulsing white, brightness = sin(time / 600 ms * 2 pi) * 0.25 + 0.75, so it blinks with a 600 ms cycle between 0.5 and 1.0.
  - not completed and not unlockable: flat 0.3 grey; the frame is then drawn at 0.1 grey and the icon at 0.2 grey.
- A node that is secondary to a locked parent and not yet unlocked, or any hidden node not revealed (no "@" mark), is not drawn at all.
- Warp (forbidden) mark: when the node has warp > 0, an animated 32-frame quad strip (80 px, scale 0.66, colour 4456533) from the node texture is drawn centred on the node (node + 11, 11), frame = (game ticks mod 32), drawn before the frame sprite.
- Highlight: when the node key is in the highlighted list, the particle sprite frame (16 x 16, row 80, column = (time/50 ms mod 16) * 16) is drawn at node - 5.

### Lines between nodes
- For every node, a line to each parent and each sibling (not virtual, same category). The line runs from the child node centre to the other node centre (both + 11 px).
- Colours and style:
  - both completed (parent edge): near-black (0.1, 0.1, 0.1); sibling edge: dark blue-black (0.1, 0.1, 0.2). Drawn solid.
  - child is unlocked (not lost, not hidden or revealed, not concealed or unlockable) and the parent is completed: green (0, 1, 0), wiggling.
  - child unlockable path and parent is revealed: blue (0, 0, 1), wiggling.
  - otherwise nothing.
- Shape: a 3 px wide line of points, from child to the other end, with one point every 2 px along the major axis. Each point is a segment of the chain; the chain tapers in step as it goes (the step size shrinks by 1 / (1.5 * segments)), so it is a slightly curved taper.
- Wiggle: the centre of each point moves by sine offsets of amplitude 5 px, with x period 7 and y period 5 (in points), scaled by (1 - phase), where phase = point index / segment count. So the wiggle is full at the child end and vanishes at the parent end. The colour is multiplied by (1 - phase) and the alpha is 0.6 * phase, so the line fades into the parent end.
- The wiggle moves with game ticks plus partial tick.

### Tooltip (hovered node)
- Drawn at mouse + (6, -4), on a black 0xC0 box with 3 px margin. Text is drawn at half scale (0.5).
- Lines, top to bottom:
  1. Node name (full size), colour: white for unlockable and not special; gold (-128 colour) for special; grey for locked.
  2. Description text (half scale, pale grey).
  3. If warp > 0: "forbidden" line with the warp level name (warp capped at 5), white.
  4. Primary node (no aspects, not yet completed): status line. "already has a note" orange if the player has a research slot for it; "can make a note" green if the player has ink and paper; otherwise "short of ink/paper" red.
  5. Secondary node (aspects, not completed): a row of aspect tags, 16 px apart, each with its amount; aspects the player has not discovered show a grey "unknown" icon. The status line is "purchase" green if the aspect pool covers all aspects, otherwise "short" red.
- Locked node (cannot unlock yet): the tooltip is only the name in grey, plus a "research missing" line in dark grey at half scale.
- Galactic font is used for locked node names.

### Clicks
- Left click on a category tab: switch category, rebuild the node list and bounds, and play the sound "thaumcraft:cameraclack" (volume 0.4, pitch 1.0).
- Left click on a node that is not completed and is unlockable:
  - Secondary node (has aspects and difficulty is -1, or 0 and secondary): buy with aspects. The click only sends the purchase when every aspect in the cost is in the player's aspect pool (amount check per aspect; pool < needed breaks the check). Packet: research key, player name, dimension, kind 0.
  - Primary node with ink and paper, and no research slot already: make a note. Packet kind 1; a popup appears for 3 s with the translated line "research popup" and the node name.
  - Primary node without ink and paper: nothing happens (tooltip shows the short status).
- Left click on a completed node: open the recipe page for that node (page 0), passing the current scroll position so it can be returned to.
- Any other click on empty map does nothing.
- Keys: the inventory key closes the screen and clears the highlighted list; Escape clears the highlighted list only (and then closes the screen through the default handler).

### Ink and paper check
- On each refresh (open, tab change, purchase), the browser checks whether the player can spend ink (consume test, no removal) and is carrying the paper item. If both, "has scribe stuff" is true, which enables note making.

### Opening position kept
- Static last-X and last-Y (start -5, -6) are remembered between openings. On open with no position, scroll = (lastX * 24 - 82, lastY * 24 - 70) (half the pane and node offsets). On close, last-X = int((scrollX + 82) / 24) and last-Y = int((scrollY + 70) / 24).
- When a research is completed, the popup sets last-X and last-Y to that node's column and row, so the next opening centres on it.
- The selected category is kept in a static field (default: first category in the registry).

### Completion popup (GuiResearchPopup, HUD toast, shown over the game)
- Queue: each completed research is queued; the newest one sets last-X and last-Y. Shown one at a time, each for 3000 ms.
- Animation: a 160 x 32 panel (sprite 96, 202 from the achievement background sheet) slides from top-left: y goes from -36 (hidden) to 0 and back, eased (square of the square of the easing), so it comes down, holds, and goes back up.
- Text: "Research Completed!" at (30, 7), yellow; the node name at (30, 18), white. Names wider than 125 px are scaled down to fit.
- Icon: item icon at (8, 8) or the custom texture quad at (8, 8).
- Depth test is off while drawing, so the toast sits above the world.

## 2. Research recipe page (GuiResearchRecipe)

### Pane and two-page layout
- Book texture (gui_researchbook.png) is drawn scaled 1.3x, centred: pane 256 x 181 at 1.3x means the drawn book is 333 x 235 px, offset by ((screen width - 256*1.3)/2, (screen height - 181*1.3)/2). The overlay texture (gui_researchbook_overlay.png) carries the craft frames and aspect slot art.
- Two pages: left page at x = pane left + 0 (side 0), right page at x = pane left + 152 (side 1). Page content is drawn with offset (x - 4, y - 8) for craft pages, and (x - 8, y - 8) for aspect pages, where (x, y) = pane left/top.
- Page header (page 0, left side only): the research name is drawn centred at x + 52, y - 6, dark grey (3158064), shrunk if wider than 130 px. Two thin rules (96 x 4 px sprites at (24,184)) sit above and below the name at y - 13 and y + 4. Content then starts 25 px lower.
- Text pages: text drawn in the book font at (x, y - 10).

### Page turning and back link
- Pages are taken two at a time: the visible page index is always even (an odd request is decremented by 1). Left page is index, right page is index + 1.
- Turn arrows (overlay sprites at (0,184) and (12,184), 12 x 8 px, drawn 0.2 px bobbing): previous arrow at pane + (-16, 190) when page > 0; next arrow at pane + (262, 190) when page < max - 2.
- Back link (return arrow): 20 x 12 px sprite at (38, 202), drawn at pane + (118, 189), only when the history list is not empty. Hovering shows "recipe.return" text under the cursor. Clicking it returns to the previously opened recipe in the history list, or the browser.
- Escape or the inventory key clears the history and opens the research browser at the saved scroll position.

### Ingredient and output tooltips, cross-links
- Hovering any ingredient or output shows its normal item tooltip, plus a dim italic "click through" line if the item has another research recipe (the link is stored when the page is drawn; clicking opens that research's recipe page).

### Page layouts (x, y are the page origin after the offsets above; all item slots are 16 x 16)
- Shared: page type title text centred at x + start + 56, y, colour 5263440 (dark). start = 0 on the left page, 152 on the right.
- Normal workbench craft (shaped or shapeless):
  - Title: "recipe.type.workbench" (shaped) or "recipe.type.workbenchshapeless".
  - Frame: 52 x 52 sprite at (60, 15) of the overlay (shaped) or (60, 15)/(20,12) for shapeless, drawn at 2x scale at (x + start + 2*2, y + 2*32) for the grid frame.
  - Output: 16 x 16 at (x + 48 + start, y + 32).
  - Shaped grid: 3 x 3 slots, slot (i, j) at (x + start + 16 + 32*i, y + 76 + 32*j); recipe width/height capped at 3.
  - Shapeless: up to 9 inputs in a 3-wide order, slot index k at (x + start + 16 + 32*(k%3), y + 76 + 32*(k/3)).
- Arcane craft (shaped or shapeless arcane recipe):
  - Title: "recipe.type.arcane". Frame: sprite (112,15) 52 x 52 at 2x at (x+start+4, y+54) and a 16 x 16 sprite (20,3) at 2x.
  - Output: at (x + 48 + start, y + 22).
  - Shaped: 3 x 3 grid with slots at (x + start + 16 + 32*i, y + 66 + 32*j).
  - Shapeless: slot k at (x + start + 16 + 32*(k%3), y + 66 + 32*(k/3)).
  - Aspect cost bar: aspect tags at (x + start + 14 + 18*n + (5 - count)*8, y + 172), 16 px each; the cost-bar background is the 12 x 12 sprite (68,76) at 2x at (x + start, y + 164).
  - A "cycle" index (changed about once a second) picks which of several recipes to show when the research has an array of recipes.
- Crucible (catalyst plus aspects): title "recipe.type.crucible".
  - Frame: 56 x 17 (sprite at (0,3)) at (x+start, y+28), 2x; then 56 x 48 (0,20) at y + 60; a small 11 x 13 flame sprite (100,84) at (x+start+21, y+52).
  - Output: at (x + 48 + start, y + 36).
  - Catalyst: at (x + 26 + start, y + 72).
  - Aspects row(s): tags at sx + 20*col + shift, sy + 20*row, where sx = x + start + 28, sy = y + 96 + 32 - 10*rows, rows = (count - 1) / 3, and the last row is centred by shifting by (3 - count%3) * 10.
- Compound craft (multi-level construct, 3D preview): title "recipe.type.construct".
  - Aspect cost tags at (x + start + 14 + 18*n + (5 - count)*8, y + 182), background sprite (68,76) at 2x at (x + start, y + 174).
  - Items drawn as a 3D stack, in layers of dx x dz per level dy, with stack offsets xoff = 64 - (dx*16 + dz*16)/2 and yoff = -dy*25; a 64 x 44 shadow sprite at (0,72) under the stack; each layer shrinks by 20% per level above 3.
- Smelting: title "recipe.type.smelting". Input 16 x 16 at (x + 48 + start, y + 64); output at (x + 48 + start, y + 144), the output being the furnace result of the input. Frame: 56 x 64 overlay sprite at (0, 192).
- Infusion (altar): title "recipe.type.infusion". Instability line at (x + start + 56 centred, y + 194): "tc.inst" plus "tc.inst.N" with N = min(5, instability / 2).
  - Output (or the central item when the output is a special tuple) 16 x 16 at (x + 48 + start, y + 28).
  - Central input at (x + 48 + start, y + 94).
  - Frame: 56 x 17 sprite at (0, 3) on top; ring frame 60 x 44 sprite at (200, 77).
  - Ring of components: count n, angle step 360 / n, starting at -90 degrees (top). Each component slot centre = (x + 56 + start, y + 102) + (cos * 40, sin * 40), the 16 px slot drawn at that point minus 8.
  - Aspects: up to 5 per row, 20 px apart, row 1 top-left at (x + start + 8, y + 164 - 10 * rows), rows = (count - 1) / 5; the last row is centred by shifting by (5 - count % 5) * 10.
- Infusion enchanting: title "recipe.type.infusionenchantment". Level shown = 1 + (whole seconds mod max level of the enchantment), so it cycles every second. Enchantment name centred at y + 24 (colour 7360656); "N levels" at y + 40 (colour 5277776), N = recipe XP * level. Instability line as infusion. Aspect amounts are multiplied by the level. Ring and aspect layout as infusion.
- Aspect cost tags in crucible and infusion pages show the name and description tooltip on hover.

### Page turning, back link, cross links (exact hit boxes, page origin = pane)
- Next page: 14 x 10 hit box at pane + (261, 189); moves to page + 2 when page < max - 2.
- Previous page: 14 x 10 at pane + (-17, 189); moves to page - 2 when page >= 2.
- Each turn resets the cycle index to -1 (so alternative recipes restart) and plays the sound "thaumcraft:page", volume 0.66, pitch 1.0, at the player position.
- Back link: 20 x 12 at pane + (118, 189). Pops the last history entry (research key, page) and reopens that recipe; same sound.
- Cross link: clicking an ingredient that has its own recipe (stored at draw time as a 16 x 16 box with the target key and page) pushes (current key, current page) to history and opens the target recipe at the same saved scroll position. Same sound.
- Text pages: text is split to 139 px wide, starting at x - 15 + side * 152, y - 10.

### Sounds
- Only "thaumcraft:page" (page turn, back link, cross link). No other sound on this screen.

- Aspect list page (ASPECTS research): aspects in a column, each row 50 px apart, 40 x 40 hit box per row. Each aspect: tag icon scaled 2x at (x + start, y + count*50), a name text centred at x + start + 16, y + 33 + count*50 (dark). Primal aspects show "tc.aspect.primal" at (x + start + 48, y + 12 + count*50). Compound aspects show their two components as tags at 1.5x (at x + start + 54 and x + start + 96, y + 4 + 50*count), with "=" at x + start + 39, y + 12 + 50*count and "+" at x + start + 83, same y. Hover over a row shows the item list for that aspect: items in a grid of 8 per row, 17 px apart, anchored at the mouse.
- Text pages with a concealed-text type are hidden from the page list unless the research is complete.


## 3. Research table (GuiResearchTable, a container screen)
- Screen uses the container's own size; the table sheet area is 150 x 150 px at container origin + (94, 8) (parchment texture parchment3.png, source 0,0).
- Hex grid: hex size 9 px (HEX_SIZE = 9). Hex centre in pixels = container origin + (169, 83) + pixel position of the hex (axial q, r converted with the hex size). Clicking converts the mouse offset from (169, 83) to a hex with size 9.
- Rune decoration: random hex cells within a 120 x 120 px window (offsets -60..60) are picked every 250 ms; each rune lives for 15000 ms plus up to 10000 ms random. Alpha rises 0 to 0.5 over the first quarter of its life and falls after half life; drawn at 0.66 of that.
- Connections: a hex of aspect type connects to neighbours when the player has discovered its aspect; the lines are drawn centre to centre.
- Aspect list (left panel): discovered aspects in a 5-row grid, each tag 16 px apart (column = index / 5, row = index % 5), top-left at container origin + (10, 40). Shows 25 at a time (5 per page step); page = scroll, lastPage = (count - 20) / 5. Aspects with zero player pool and zero bonus are drawn at 0.33 alpha.
- Combining area: two selection slots, select 1 at container + (3, 99) relative to the list origin (the left slot), select 2 at + (61, 99), each 16 px. Dragging an aspect onto slot 1 or 2 sets it; a second aspect click sets select 2. A selection is cleared when the player's pool for that aspect is zero and no bonus remains.
- Drag: pressing on the list (80 x 80 box at container + (10, 40)) starts a drag. While held, an orb (drawn 16 px, centre at the mouse - 8) follows the mouse in the aspect's colour. Releasing over the sheet on an empty hex of type 0 sends the placement packet with the hex q, r, the table position and the aspect, and plays the combine, write sounds.
- Copy box: when the sheet is complete and duplicates are on, a 24 x 24 hover area at container + (37, 5) shows a 48 x 16 copy strip at + (100, 21) with each aspect tag and count; label "tc.research.copy" at + (100, 12).
- No-ink tooltip: when the table has no ink, hovering the write slot shows two lines "tile.researchtable.noink.0/1" at container + (157, 84).
- Sounds: playButtonAspect, playButtonCombine, playButtonWrite, playButtonErase, playButtonScroll, playButtonClick (vanilla-style UI clicks; names UNVERIFIED in detail).
- Drawing of the orb and line primitives: lines are 3 px wide, drawn between hex centres.
- UNVERIFIED: exact slot x/y of the container (input, ink, note) and the scroll button positions, which are in the unread part of the class (lines 620-720 and 722-923).

## 4. HUD (client/lib)
- Wand focus radial (REHWandHandler, shown while the focus key is held): the radial menu lists the foci from the wand's focus pouches in the first 4 bauble slots (pouch index * 1000 + slot) and the 36 hotbar and inventory slots with focus items. Each entry is scaled per hover; the menu opens with the focus key and changes focus on release.
- Vis dial, focus picture, thaumometer scan view, node read-out, aspect tags on Shift and warp/research notices, runic shield bar: UNVERIFIED. The RenderEventHandler (overlay drawing) and ClientTickEventsFML files were outlined, but their member bodies are not read in this part. The thaumometer scan (startScan, 17 x 17 x 17 box, range from the item) and the aspect tags on containers (drawTagsOnContainer) are named in the outline only.
- Research completion toast: see section 1 (GuiResearchPopup), drawn over the game.
- Architect overlay (wand block highlight): the architect arrows texture is architect_arrows.png; drawn with the block highlight event.

## 5. Key bindings and network messages
- Key bindings (category "key.categories.misc"):
  - "Change Wand Focus": key code 33 (F). Opens the focus radial menu while held (see section 4).
  - "Activate Hover Harness": key code 35 (H). Toggles the hover harness.
  - "Misc Wand Toggle": key code 34 (G). Toggles a wand misc mode.
- Network (channel "thaumcraft"); the player-visible purpose of each message:
  - Client-bound (server to client): biome change (PacketBiomeChange), config sync (PacketConfig), misc events (PacketMiscEvent), wipe synced data (PacketSyncWipe), aspect discovery pool and discoveries (PacketSyncAspects, PacketAspectPool, PacketAspectDiscovery), research sync (PacketSyncResearch) and research completed toast (PacketResearchComplete), scanned items, entities and phenomena lists for the thaumometer (PacketSyncScannedItems, ...Entities, ...Phenomena), runic charge bar (PacketRunicCharge), bore dig animation (PacketBoreDig), research note content (PacketNote), warp sync and warp message (PacketSyncWarp, PacketWarpMessage), particle/visual effects for zaps, arcs, bubbles, digs, sparkles, essentia sources, infusion sources, shield, sonic and wisp effects, vis drain and beam pulses (the PacketFX* family, visual only).
  - Server-bound (client to server): scan request (PacketScannedToServer), aspect combination (PacketAspectCombinationToServer), research purchase or note (PacketPlayerCompleteToServer: kind 0 buy with aspects, kind 1 make a note), place aspect on a research sheet (PacketAspectPlaceToServer), note sync (PacketNote, server side), item key use (PacketItemKeyToServer), focus change (PacketFocusChangeToServer), fly toggle (PacketFlyToServer).
- Remaining PacketFX* registrations after index 88 were not read in this part; they are visual effects only (UNVERIFIED for the full list).

## Oddities and bugs (for the port)
- The browser's category tab offsets have a mismatch between selected and unselected sprite insets in the source (4 px vs 6 or 8 px); port with one inset per state and check visually.
- The research table's hex offsets for the combine drop use the pane's pixel origin (169, 83); keep the same origin.
- The recipe page uses a cycle index changed once per second for multi-recipe pages; keep a per-page cycle, not a global one.
- Recipe history is a static list shared across all recipe screens; a port should scope it per player session.
- Unverified: the full table container slot layout, the HUD vis dial, thaumometer scan view and runic shield bar.
