# mystcraft: block entities (GUIs, inventories, sides, gauges)

Source: the 1.4.7 build (0.10.1.00), tile entity and container classes. Every number below is read from the Java.

### Writing Desk (tile entity Desk, container Writing Desk, GUI Writing Desk)
- GUI slots: exactly 8 tile slots. 4 notebook tab slots (filtered, x 37, y 14 + i*37, tile index getMainInventorySize() + i for tab i) and 4 page slots (tile indexes 0-3): index 0 at (241, 60), index 1 at (241, 8), index 2 at (385, 8), index 3 at (385, 60). Slots are filtered (`SlotFiltered`): only pages and notebooks go in. The GUI draws no side slot; the desk's notebook array holds 25 notebooks (`getMaxNotebookCount`), shown 4 tabs at a time and scrolled by `SetFirstNotebook`.
- Side inventory (pipes only, not in the GUI): each face exposes one slot (`getSizeInventorySide` returns 1), starting at `getStartInventorySide`, which returns the inventory size. Which tile index that is, and whether any face inserts or extracts, is open (the bodies of `k_()` and the side handlers are not read in this pass).
- Player inventory: 3x9 at x 241 + 18k, y 84 + 18i; hotbar at y 142. Container shift 233 px.
- Ink: a filtered liquid tank (`inkwell`) that accepts ink from every side and is drained by the page writer. A symbol write costs `Mystcraft.inkcost` of ink. Client receives ink changes via the sync packet (`SetLiquid`).
- Client messages (server-side `processMessage`): Link (links the desk to a player), TakeFromSurface (player takes a page from the surface), PlaceHeldAt (places the held page or one page at X/Y), AddToNotebook (adds held page or one to notebook slot), WriteSymbol, ResortNotebook, SetActiveNotebook, SetFirstNotebook (scroll of the notebook tabs, min 0), SetCurrentPage.
- Sync: the container diffs its slots each tick and sends the changed stack for each slot plus the ink tank state.
- No energy. Sides: `getStartInventorySide` / `getSizeInventorySide` decide what each face sees (bodies not read in this pass; see open questions).

### Page Binder (tile entity Book Binder, container Page Binder, GUI Page Binder)
- Input: tile index 1 at (241, 27), filtered (`SlotFiltered`) to the blank page item.
- Result: tile index 0 at (385, 27), crafted book (`SlotCraftCustom`); taking it consumes the inputs.
- Player inventory: 3x9 at x 241 + 18k, y 99 + 18i; hotbar at y 157. Container shift 233 px. The GUI draws its 176 px panel at its own origin with no 233 shift, so as drawn these slots (x 241 and 385) fall outside the panel; open issue, see assets.notes.txt.
- Pages list is kept in the tile entity (`pages`), pending title held in `pendingtitle`.
- Sync: custom title and page list go as NBT (write/read) and as a data packet on tile update.
- Client message `processMessageData` sets the book title and triggers build.
- No energy, no fluid.

### Notebook (container Notebook, GUI Inventory Notebook; item-held, no tile entity)
- Notes: 9 columns; the grid is 4 visible rows of 9 at (8 + 18j, 22 + 18i), each a `SlotNotebook`. Row count is the inventory size / 9 + 1 (`rowCount`); the GUI scrolls by row (`scrollTo`), so more rows than 4 are reached by scrolling.
- Player inventory: 3x9 at (8 + 18k, 99 + 18i), hotbar at (8 + 18k, 157).
- No energy, no fluid.

### Link Modifier (tile entity Link Modifier, container Link Modifier, GUI Link Modifier)
- One filtered book slot at (80, 35).
- Player inventory: 3x9 at (8 + 18k, 84 + 18i), hotbar at (8 + 18k, 142).
- Link options are booleans stored by name (`setLinkOption`), dimension UID as text (`getLinkDimensionUID`). Changing an option goes through `processMessageData`.
- No energy, no fluid.

### Book (tile entity Book, container Book, GUI Book)
- Holds one book stack (`itemstacks[1]`, title string). One inventory slot (index 0), not two: at (80, 35) while no book is held (filtered, `SlotFiltered`); when a book is held, the same slot moves to (21, 21) on the book page, where the page surface is drawn. The empty-slot frame at (79, 34) is drawn only when no slot is visible.
- Pipes can insert and extract (`ISidedInventory`): inserting uses `handlePipedItem`, ejecting uses `ejectItem`.
- No energy, no fluid.

### Book Display / Lectern / Bookstand / Book Receptacle (display family)
- Display: one book, rotation (0-3 steps via `setRotation`), synced on tile update. Right-click links the player (`link`).
- Lectern: display plus a timer (`ticks`) updated in `g()`; only books go in (`isItemValid`).
- Bookstand: display with a fixed rotation rule; title from the book.
- Receptacle: one book, yaw and pitch (shorts), portal colour from the book's dimension (`getPortalColor`). Inserting or removing a book re-targets the portal (`handleItemChange`).
- No energy, no fluid. Display blocks draw the book, no gauge.

### Star Fissure (tile entity Star Fissure)
- Behaviour only: a bounding volume (`m()`). No inventory, no sides, no gauge.

### Volcano Controller (tile entity Volcano Controller)
- Keeps `topOfPipe` and an updated pipe (`updatePipe`, `updateTop`); runs visual effects (`handleEffects`). No inventory, no sides, no gauge.

## Gauges
- Writing Desk ink tank (store, ink): a 16 x 70 px frame at window (132, 7), i.e. x = guiCenter + 176 - 44, y = window top + 7. Filled from the bottom up to (ink amount / 1000) of the inner height, capped at full, in the ink's liquid colour. Empty ink draws only the frame.
- Writing Desk tabs and page grid: tab rows are textured rectangles (58 px wide, 37 px per tab), grey when the tab is not reachable; the page preview is drawn at (guiCenter + 32, window top + 6), 37.5 x 50 px.
- Notebook, page binder, book and display GUIs: no gauge.
