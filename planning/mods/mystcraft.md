# Mystcraft (mod id `mystcraft`)

Outline of the original, written from its behaviour. The per-feature ids are in `planning/mods/mystcraft.features.json`; part workers add their detail under the part headings. Java names are kept in that JSON only.

## 1. Overview & Version Target

| Version | Minecraft | Pack | Archive | Decompiled folder |
|---|---|---|---|---|
| 0.10.1.00 | 1.4.7 | Direwolf20 (client build) | `assets/direwolf20/mods/mystcraft-uni-1.4.7-0.10.1.00.zip` | `assets/decompiled/mystcraft-uni-1.4.7-0.10.1.00/` |

- Only one version is in our packs, so there is nothing to merge. Tekkit 1.2.5 does not ship it.
- Author: XCompWiz (credits in the archive's mod info: Unorthodox, SamuelWolve, Veovis, Forgecraft).
- Licence: the archive states none. **Decision:** treat as All-Rights-Reserved; write everything from gameplay behaviour. No textures, sounds or code copied.
- Mod name in Rekkit: see `planning/mod-names.json`.

## 2. Systems

One line each. Class names are in the features JSON.

- **Ages (the core fantasy).** A book holds a set of age symbols; the symbols decide terrain, sky, lighting, weather, biomes, structures and environmental hazards of a new dimension. The age is generated once from its symbols and then kept.
- **Symbols and pages.** Each symbol is a page. Pages combine into a notebook (one page per symbol). Symbols have rarity (used for loot and villager trades) and a poem/description.
- **Books and linking.** An age book binds to a new age dimension. A linkbook records a place. Linking goes through a link controller with listeners for permissions, effects, and server-side handling. Link options (colour, target, permissions) are set in the link modifier.
- **Link portal.** A frame of crystals and book receptacles opens a portal; entities that walk into it travel to the linked book's age or place. The portal needs valid tension and a linked book.
- **Star fissure.** A block that sends entities through a link when they enter it.
- **Writing desk.** A two-block desk with a notebook area (four tabs, four page slots) and an ink tank. Writing a symbol uses ink.
- **Page binder.** Blank pages go in; a bound book comes out.
- **Lectern and bookstand.** Show a book, turn to the placer, and take the book back by sneaking with an empty hand.
- **Book receptacle.** Attaches to one face of a block with a crystal behind it. A redstone pulse fires its linked book.
- **Crystal.** Frame of the link portal. The frame stays whole when the book is taken out; only the portal closes.
- **Decay (unstable blocks).** Five decay kinds (black, blue, red, purple, white) plus a base decay; each one has its own hardness, harvest tool, blast resistance and spread. Decay spreads on random ticks.
- **Myst lava.** Flowing and still lava that can turn into basalt slowly.
- **Volcano controller.** A pipe-building controller that, on random ticks, runs its pipe and its effects.
- **Instability.** A world score that rises with the symbols an age has. Above thresholds, providers add effects: potion effects, erosion, crumbling, lightning, meteors, volcanoes, decay, explosions, scorching, extra ticks. Instability can be switched off in config and by an admin command.
- **Meteors and explosions.** Meteors fall, hit, and explode; advanced explosions can break blocks or set fire, by effect.
- **Biomes and terrain.** Biome symbols (single, tiled, native, sized patches) and terrain symbols (normal, flat, void, nether-style, end-style, caves, ravines, lakes, lava lakes, skylands).
- **Structures.** Small library (scattered), archivist house (village), mineshafts, dungeons, strongholds, nether fortress, obelisks, dense ores, crystals, glowstone crystals, huge trees, villages.
- **Archivist villager.** A village profession that sells pages (one emerald each) and enchanted books at random enchantments.
- **Loot.** Mystcraft books and pages go into the dungeon, desert and jungle temple, and stronghold library chests.
- **Dimensions.** A world provider type for age dimensions; a dimension command and permission command.
- **Client.** Book and notebook screens, lectern/bookstand/star fissure/receptacle renderers, item renderers for the vial, page and lectern, link particles and effects, portal and water animated textures, sounds.
- **Config.** Options for each crafting recipe, difficulty override, instability, renderlabels, entity ids, villager id, provider id.
- **Network.** Packets for dimensions, configs, particles, messages, GUI messages, opening windows, activating items, age data, explosions and lightning.

## 3. Machines / devices

- Writing desk (two blocks): notebook tabs and ink; the desk item places it on a top face facing the player.
- Page binder (bookbinder block): blank pages into a bound book.
- Link modifier: one book slot and link options.
- Lectern and bookstand: display one book; stand turns in 4 and 8 steps.
- Book receptacle: holds one linking book on a face; redstone pulse fires it.
- Crystal: frame part of the link portal.
- Link portal: visible portal block; no collision of its own.
- Star fissure: entity sender.
- Volcano controller: builds and runs its effect pipe.
- Book holder (one-book inventory, pipe-accessible): used by desk, binder, modifier.

## 4. Tools, armor, items

- Age book: binds an age dimension; right-click opens its link screen; holds 10 uses.
- Linkbook: records the holder's place; right-click opens its link screen; holds 10 uses; a linked book sends the holder to the recorded place.
- Notebook: holds pages (inventory); right-click opens its page screen.
- Page: holds one symbol; several symbols combine into a notebook.
- Writing desk item: places the two-block desk.
- Ink vial: holds black ink for display.
- Black ink: liquid item, tinted; ink for the desk.
- Decay block item: places the decay block it stands for.
- No armor or tools.

## 5. World generation & resources

- Age symbols drive generation (no fixed world).
- Structures above, placed by the age's populate and terrain symbols.
- Ore: dense ores (age symbol) only.
- Villages: archivist house placed in villages with a desk and two lecterns.
- Stronghold library and mineshaft loot as above.

## 6. Complete registry

Rekkit id is `mystcraft:<name>`. Original id is the unlocalized name from the registration code (numeric ids are configured in the original's config and are not kept).

| Rekkit id | Kind | Original name | Default in original |
|---|---|---|---|
| `writing_desk` | block (two halves) | `myst.writingDesk` | block id 35 |
| `bookbinder` | block | `myst.bookbinder` | config |
| `linkmodder` | block | `myst.linkmodder` | config |
| `lectern` | block | `myst.lectern` | config |
| `bookstand` | block | `myst.bookstand` | config |
| `receptacle` | block | `myst.receptacle` | config |
| `crystal` | block | `myst.crystal` | config |
| `linkportal` | block | `myst.linkportal` | config |
| `starfissure` | block | `myst.starfissure` | config |
| `unstable` | block (decay, 7 metas) | `myst.unstable` | config |
| `lavaflow` | fluid block | `myst.lavaflow` | config |
| `lavastill` | fluid block | `myst.lavastill` | config |
| `volcanocontroller` | block | `myst.volcanocontroller` | config |
| `agebook` | item | `myst.descriptive_book` (age book) | config |
| `linkbook` | item | `myst.linkbook` | config |
| `notebook` | item | `myst.notebook` | config |
| `page` | item | `myst.page` | config |
| `writing_desk_item` | item | `myst.writingdesk` | config |
| `vial` | item | `myst.vial` | config |
| `liquid` (black ink) | fluid item | lang "Black Ink" | config |
| `decay_block` | item (block item for `unstable`) | block item | config |
| `black_ink` | fluid | "Liquid Black Dye" | none |

Entities: `linkbook_entity` (id 219), `falling_block` (id 218), `meteor` (id 217) — original ids from config. `lightning_bolt_adv` and `dummy` are not registered entities (visual only).

Tile entities: lectern, bookstand, star fissure, writing desk, receptacle, link modifier, bookbinder, volcano controller. The plain book holder is an abstract base, not registered.

Creative tabs: `mystcraft` (books, notebook, desk, bookstand, lectern, crystal, receptacle, binder, modifier, vial), `mystcraftSymbols` (one page per symbol).

Villager profession: archivist (config id).

Commands: agebook, dimension, permissions, meteor, time, downfall, instability toggle, tpx.

## 7. Recipes

Registered in one place (the recipe registration for the mod). Ingredients read from the Java (vanilla item ids resolved from other 1.4.7 mods that use the same fields; "plank" and "stick" are ore-dictionary names). Each recipe is gated by `options.crafting.<name>.enabled` (default on); the ink vial is always registered.

| Output | Type | Ingredients (Java pattern) | Gate |
|---|---|---|---|
| Ink vial (1) | shapeless | 2 black dye (ore name `dyeBlack`) + 1 vanilla potion (id 373) | always |
| Linkbook (1) | shapeless | 1 book (id 340) | linkbook |
| Notebook (1) | shaped | "# #" / " # " with `#` = leather (id 334): 3 leather | notebook |
| Book receptacle (1) | shaped | "###" / "# #" / "###" with `#` = crystal block (meta 0): 8 crystal | receptacle |
| Lectern (2) | shaped | "#  " / "##S" / "###", `#` = plank, `S` = stick: 6 plank + 1 stick | lectern |
| Bookstand (1) | shaped | "S S" / " # ", `S` = stick, `#` = plank: 2 stick + 1 plank | bookstand |
| Writing desk item (1) | shaped | "I F" / "###" / "# #", `I` = glass bottle (id 374), `F` = feather (id 288), `#` = plank: 1 bottle + 1 feather + 5 plank | desk |
| Book binder (1) | shaped | "III" / "###" / "# #", `I` = iron ingot (id 265), `#` = plank: 3 iron ingot + 5 plank | binder |

Machine recipe types: none (no machines).

**Decision:** the ink vial takes the potion, not paper: the same potion id is the water-bottle input of other mods' liquid containers, and the vial's empty container is the glass bottle. Feather (id 288) and the other ids are inferred from other 1.4.7 mods that use the same obfuscated fields, not from the vanilla class; the port uses the vanilla items with those ids.

## 8. Hazards

- Decay blocks spread and remove neighbours on random ticks; breaking one triggers its handler. Harmless to the player but destructive to builds.
- Meteors fall on the age and explode; advanced explosions can break blocks and set fire.
- Instability effects (erosion, crumble, lightning, volcano pipe, scorched, explosions) are set by the age's symbols and punish builds; the controller can be toggled by admin command.
- Black decay and Myst lava: lava can slowly turn to basalt.
- Link portal sends entities through the book's place; no danger, but entities lose their place if the book is gone.

## 9. Hooks needed

Hook levels from the horizon-hooks skill; this list is by kind, the ticket picks the level.

| Kind | Used by |
|---|---|
| block and item registration | all blocks and items above |
| fluid and fluid item | lavaflow, lavastill, liquid, black_ink |
| tile entities with inventories and sided access | writing desk, bookbinder, modifier, lectern, bookstand, receptacle, volcano controller |
| entities (spawned, falling, flying book, meteor) | linkbook_entity, falling_block, meteor |
| world provider (age dimension) | dimension_provider |
| terrain and structure generation hooks | age symbols, structures, villages |
| village creation and trade hooks | archivist house and trades |
| loot table additions | treasure_loot |
| per-tick / random-tick hooks | decay spread, volcano, lava basalt, instability |
| commands | commands |
| packets and network | network_packets |
| GUI screens and containers | all GUIs |
| client renderers and particles | client_rendering |
| config | config |

## 10. Uses from rekkit_core

- Inventories and slots: the book holder, notebook and desk use core inventory and filtered slots.
- Tanks: the writing desk ink tank and the black ink fluid use the core tank.
- No energy: Mystcraft uses no power; `planning/power-map.md` does not list it.
- No frequency keys, multiblock types or side config needed beyond the sided inventories.
- Core lacks: none known. Gap to check when the parts are written: a dimension-with-generated-terrain provider (age dimensions) is mod-local.

## 11. Open questions

- Recipe ingredient identities for linkbook, notebook, desk, binder and receptacle: resolved in each recipe ticket. Decision: use the vanilla item the original uses; if none is clear, the cleanest craft from paper, ink and a vanilla gem.
- Numeric ids: the original reads them from config. Decision: Rekkit uses its own registry ids; the original ids are recorded only in the table above.
- Licence: none stated. Decision recorded in section 1.
- Symbol list size: the age symbol set (about 60 symbols) is split across parts by kind (terrain, sky, biome, weather, structures, environment); each part writes its own rows.
- Malformed-book save corruption and endless chunk-load loops are fixed, not kept (classic-bug-policy item 16).
- Age instability and dense ores stay as the original (classic-bug-policy item 16).

<!-- parts:begin (make spec-merge writes this; edit the part files) -->
## Part details

### biome_gen

# Mystcraft: biome generation (part: biome_gen)

Version: 0.10.1.00 (decompiled folder `assets/decompiled/mystcraft-uni-1.4.7-0.10.1.00/`).

### Biome symbol (one per biome)
Class: `generation/symbols/symbol_Biome`. Each biome the age may use is a symbol: its identifier is the biome's own name, its display name is the name split into words plus " Biome" (for example "Desert Hills Biome"), and its words are "Nature", "Nurture", "Encourage" and the biome name. It registers a biome selector that hands the biome to the controller, and sets the age's average ground level from the biome's height and depth values: 64 plus half of (height + depth) times 128.

### Biome controllers (how biomes are laid out)
Each controller is a symbol that decides which biome each column gets. The chosen biomes come from the biome symbols in the age.
- `symbol_BiomeControllerSingle` ("BioConSingle", display "Single Biome"): one biome everywhere; it takes the first biome in the list and clamps its rainfall and temperature to 1.0. Min and max biome count 1.
- `symbol_BiomeControllerCheckers` ("BioConTiled", display "Tiled Biomes"): two biomes alternating in 16-block squares (chosen by the parity of the chunk's x plus z). Min and max biome count 2.
- `symbol_BiomeControllerNative` ("BioConNative", display "Native Biome Controller"): uses the world type's own biome layout (the vanilla chunk manager); no biomes are chosen. Min and max biome count 0.
- `symbol_BiomeControllerHuge`, `Large`, `Medium`, `Small`, `Tiny` ("BioConHuge", "BioConLarge", "BioConMedium", "BioConSmall", "BioConTiny"; display "Huge Biomes" and so on): all five register the same large-biome controller class with zoom steps 4 (Huge), 3 (Large), 2 (Medium), 1 (Small), 0 (Tiny). Huge is the largest patches, tiny the smallest. Bounds (checked in the shared class, which none of the five overrides): min 3 biomes, max 1000 biomes, for all five alike. The age-builder needs at least 3 chosen biomes for any of them.
- Sized controller layer chain (shared by all five, zoom z = 4, 3, 2, 1 or 0): a seed layer, then a zoom layer applied z + 1 times (`world/gen/layer/GenLayerZoomMyst`), then the biome layer (`world/gen/layer/GenLayerBiomeMyst`, a seeded random pick from the allowed list of chosen biomes), then z more zoom layers, then a final voronoi-style zoom (smoothing) pass. Biomes stay in fixed patches, never repeated noise. Seeds used: 1, 2000, 1000 (+ i for the i-th zoom), 200 (biome layer), 10 (voronoi).

### Biome layer
`world/gen/layer/GenLayerBiomeMyst`: for each cell, picks an index into the allowed biomes list with the layer's random source. Each allowed biome is equally likely.

### Zoom layer
`world/gen/layer/GenLayerZoomMyst` (100 lines): doubles the resolution of a layer, choosing among neighbouring cells with the seeded random, used by the large controller chain.

### Decisions
- Biome count bounds (min and max) are what the age-builder uses to ask for a valid selection; the native controller asks for none.
- Average ground from the biome's height values is kept as the original (age instability is kept as the original per planning/classic-bug-policy.md 16).

### block_entities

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

### blocks

# Mystcraft: blocks part

Source: assets/decompiled/mystcraft-uni-1.4.7-0.10.1.00, the block package. Thirteen block classes read through their registration, activation, placement, break, tick and contact methods.

### writing_desk (BlockWritingDesk)
Two-half desk along its facing (foot metadata bit 8). Right-click opens GUI 0 from either half. Breaking the head drops the desk item and stored items; the foot drops nothing. Breaking one half removes the other. Hardness 2.5.

### bookbinder (BlockBookBinder)
Full cube, sprites from terrain indices 16 top, 17 side, 18 bottom. Right-click opens GUI 5. Drops stored items. Hardness 2.0, resistance 2.0.

### linkmodder (BlockLinkModifier)
Full cube, top 252, bottom 255, east and west 253, north and south 254. Right-click opens GUI 2. Drops stored items. Hardness 2.0, resistance 2.0.

### lectern (BlockLectern)
Holds one book. Faces the placer in four steps. Empty hand with a valid book inserts one copy; sneaking with an empty hand takes it back; otherwise GUI 1. Breaking drops the book. Hardness 2.0.

### bookstand (BlockBookstand)
Holds one linking book, drawn as three boxes. Faces the placer in eight steps. Inserts a linking book from an empty hand; sneak takes it back; otherwise GUI 1. Breaking drops the book. Hardness 2.0.

### receptacle (BlockBookReceptacle)
Attaches to one face (metadata 1 to 5); the face is valid only with a crystal on the neighbour on that side. Plate 6/16 thick on that face. A redstone pulse fires its linked book. Hardness 1.0. Click (read from its activation method, the block class is a container block): with no book stored, a linking book held in the main hand is moved into the receptacle (server side only, one book from the hand), and the click is consumed; with no book stored and another item held, the click does nothing. With a book stored, a click with an empty hand returns the book to the hand and clears the receptacle; the click is consumed either way.

### crystal (BlockCrystal)
Taking the last book out of a frame clears the mark on its crystals and closes the portal; the crystals stay. Mined, it drops itself. Hardness 1.0. Blast resistance 0.5 (read as the resistance setter; not confirmed).

### linkportal (BlockLinkPortal)
No collision box; visible box grows toward neighbouring portal blocks. Walking in sends the entity through the receptacle's book, keeping momentum, no platform. Removes itself when the frame tension is lost or no book is linked. Colour from the book, default 0x3333FF. Unbreakable. Drops nothing.

### starfissure (BlockStarFissure)
No box, no drop. An entity entering it travels through a link with the fissure sound, keeping its yaw.

### unstable (BlockDecay)
Behaviour per metadata through a decay handler. Tick rate 100. Unknown metadata falls back to the black handler. Drops nothing; pick-block gives the decay item with the block's metadata. Every face uses the handler's single texture (side ignored). Light comes from a per-block light table (value not read here). A block with no age data (not a Mystcraft dimension) is removed on its first tick. Instability is read per dimension, and the handlers do nothing unless the age has instability on and the global option is on.

Handlers (metadata; texture index; hardness and blast resistance; spread rule):
- **Black** (0; 32; default hardness 0.5, blast 2.5). Each tick: 1 in 50 it decays (the four horizontal neighbours turn to decay, the block below is removed, and a falling decay block is dropped); otherwise 1 in 10 it corrupts the four horizontal neighbours into decay. Its add-hook drops an unsupported decay block below it, or above it (the above case checks the metadata of the block below; kept as written, see the quirk note).
- **Red** (1; 33; hardness 1.0, blast 10.0). Each tick spreads to the six neighbours: a neighbour that is not red decay becomes red decay with chance 1 in the difficulty, where difficulty is the neighbour's blast resistance clamped to 1 to 1000 (20 for air).
- **Blue** (3; 35; hardness 5.0, blast 2.0). Same spread, meta 3; difficulty is twice the neighbour's hardness clamped to 1 to 1000 (20 for air).
- **Purple** (4; 36; hardness 0.5, blast 100.0). Same spread, meta 4; difficulty: 8 for air, 5 for decay, 3 for a solid-material block, else (hardness x 2 + blast resistance) clamped, floored at 1, times 10.
- **White** (6; 38; hardness 50.0, blast 100.0). Same spread, meta 6; difficulty 50 for air, 1 otherwise. Touching it gives the entity a potion effect at level 1 (the effect id is not resolved in this pass).
- **Yellow** (5) is not registered; it falls back to black.

Quirk: in the black add-hook's drop-above case the metadata is read from the block below. Decided: keep it as written (behaviour, not a crash).

### lavaflow and lavastill (BlockMystLavaMoving, BlockMystLavaStill)
Lava that emits light 255. Flowing lava turns into basalt with a 1 in 200 chance per random tick. Still lava has no extra behaviour. Drop nothing.

### volcanocontroller (BlockVolcanoController)
Light 255. Each random tick calls its tile entity's pipe update and effects. Hardness 1.0. Tile entity (`TileEntityVolcanoController`, read in full): it saves one integer, the pipe top (NBT name `PipeTop`), and has a private pipe-top walk that moves the pipe top up through the controller and two lava block ids, then back down to the last matching block. Nothing calls that walk, and both the pipe update and the effects methods have empty bodies in this build. So the controller does nothing in play beyond saving the integer. Decided: port the controller as a block with the saved pipe-top integer and empty update and effect hooks (the shape stays, with no volcano behaviour from this block); the volcano effect itself is in the other part.

Open problems (decided, see the tickets): decay handlers and their spread, the volcano tile entity, the linking code, and the receptacle's click method are other parts or not read here.

### entities

# Mystcraft: entities part

Five entities from `com/xcompwiz/mystcraft/entity` (1.4.7 build 0.10.1.00), each with its renderer or none, plus one client particle that is not an entity.

### Linkbook entity (linkbook_entity)
Class `EntityLinkbook`. Spawned at the holder's feet when a linking book travels without following (`dropItemOnLink`). Holds the book item in its inventory and shows the book's age or link name. Health is the book's health (`getBookHealth`, max `getBookMaxHealth`): fire damage doubles, void damage is ignored, and at 0 health it drops the book. Renderer: the book's item sprite. Decay timer removes it when unused.

### Meteor (meteor)
Class `EntityMeteor`. Flies along its velocity with smoke and bubbles in water, and breaks blocks in its box on contact. After four ticks in the ground it explodes: one centre blast (power 5), three stacked blasts below and beside (power 10, 20, 10; the side blasts are flaming), each with break-blocks effect and, for the first and lower ones, an ore pass after (`addOresAfterExplosion`). Posts a meteor event on impact and on each explosion. A hazard: crater and fire.

### Falling block (falling_block)
Class `EntityFallingBlock`, renderer `RenderFallingBlock`. Carries a block id, metadata and optional tile entity data. Falls with gravity; on landing it places the block at the landing cell and copies its tile data (x, y, z updated), or drops the block as an item when the cell cannot take it. On its first tick it cascades: a neighbouring block of the cascade type above it drops too (`drop`), so a column falls as one. Removes itself below y -10. Sends spawn data to clients.

### Lightning bolt (lightning_bolt)
Class `EntityLightningBoltAdv`, renderer `RenderLightningBoltAdv`, packet `MPacketSpawnLightningBolt` (packet id 101, the sync packet; other pass). Spawned with a colour (default 0.45, 0.45, 0.5). Plays thunder and explosion sounds. During a thunderstorm (storm level 2 or more with sky access) it sets fire at its strike cell and around it, and it lives for 1-3 flashes. Entities within 3 blocks of the strike are struck (`a(null)`).

### Dummy (dummy)
Class `EntityDummy`, placeholder with a position, yaw and pitch and no persisted data. It removes itself on its first tick. Used by the mod to hold a fixed place; invisible.

### Link particle (not an entity, client only)
Class `EntityFXLink` (client entity-fx): a short particle that drifts along the link motion, scaled per spawn. Client effect, no server state; covered in the display pass, not here.

## Decisions
- The dummy is invisible and never saved.
- The meteor keeps its crater and ore veins (dense ores stay as the original, classic-bug-policy 16); its fire is kept.
- Lightning fire follows the original storm rule, not a server option.

### items

# Mystcraft: items part

Eight item kinds, all from `com/xcompwiz/mystcraft/item` (1.4.7 build 0.10.1.00). Icons are on the items sheet `myst/items.png` (16 wide) unless noted.

### Age Book (agebook)
Class `ItemAgebook`, extends `ItemLinking`. Sprite 0,0 (index 0). Max stack 1, durability 10 (inherited from linking books). On first update in a world it binds a new age dimension (`bindToNewDim`) and stores its id; if the bound age is missing it rebinds. Crafted from a blank link item plus three pages (`createItemstack`). Right-click opens the link GUI (container 4). Using it travels the holder when the link is permitted; a following book does not drop its link entity.

### Linkbook (linkbook)
Class `ItemLinkbook`, extends `ItemLinking`. Sprite 1,0 (index 1). Max stack 1, durability 10. On first update without link data it records the link position of the entity holding it (`initialize`). Right-click opens the link GUI; travelling drops a linking entity unless the book is following.

### Notebook (notebook)
Class `ItemNotebook`. Sprite 2,0 (index 2). Max stack 1. Right-click refreshes its page list and opens notebook GUI 6. Stores pages as an inventory; `initialize` converts old tag data into page items. Tooltip lists its pages.

### Page (page)
Class `ItemPage`. Sprite 4,0 (index 4). Max stack 16, has subtypes. Holds one symbol set; a blank page gets a default page on update. `remapItemstack`: zero symbols makes the stack empty, more than one turns it into a notebook holding each symbol as a page.

### Writing Desk item (writing_desk_item)
Class `ItemWritingDesk`. Sprite 3,0 (index 3). Max stack 64 (default). Right-click on the top face places two `BlockWritingDesk` halves along the player's facing; both spots must be replaceable and have a solid block under them. Facing comes from the player's yaw (north, east, south, west). Uses one item. Clicks on side or bottom faces do nothing. Renders with the lectern item renderer.

### Ink Vial (vial)
Class `ItemInkVial`. Sprite index 32. Max stack 16. No right-click effect. Its renderer (`ItemRendererVial`) draws a glass vial with a mini stack count and a liquid level from the stored liquid stack.

### Liquid Ink (liquid)
Class `ItemLiquid`. Sprite index 15. Max stack 64 (default). Tint by pass: meta 0 is dark grey (0x666666), any other meta is white (0xFFFFFF). Used as the fluid in the ink vial renderer.

### Decay Block item (decay_block)
Class `ItemDecayBlock`, a block item for the decay block. Uses the block's texture (meta 2 of its block), not the items sheet. Max stack 64, no durability. Display name is the decay block's name plus the handler identifier for its meta (`unknown` when none matches). Placement is the block's own (blocks part).

## Shared behaviour
Linking books (`agebook`, `linkbook`) and the notebook share the update rule: on the server side, `validate`/`initialize` run once per stack when it has no data. Stack sizes and durability come from the constructors: `d(n)` max stack, `e(n)` max damage, `c(n)` icon index, `b(x,y)` sheet position (index = y*16+x).

### ore_gen

# Mystcraft: ore and feature generation (part: ore_gen)

Version: 0.10.1.00 (decompiled folder `assets/decompiled/mystcraft-uni-1.4.7-0.10.1.00/`).

### Dense ores (symbol)
Class: `generation/symbols/symbol_DenseOres`, identifier "DenseOres", display "Dense Ores". Runs once per populated chunk, always (no chance roll). Each try: x = chunk x + nextInt(16), z = chunk z + nextInt(16), y = nextInt(top) (y from 0 up to top minus one, both ends as stated), then one vanilla-style ore vein (the vein generator, replacing stone only; that generator was not read here) at that spot. Tries run in this order:

| ore | tries | y range (inclusive) | vein size |
|---|---|---|---|
| coal ore | 10 | 0 to 127 | 16 |
| iron ore | 10 | 0 to 127 | 12 |
| gold ore | 4 | 0 to 41 | 12 |
| redstone ore | 6 | 0 to 20 | 12 |
| diamond ore | 4 | 0 to 20 | 12 |
| lapis ore | 4 | 0 to 20 | 8 |

Instability comes from the instability table (`InstabilityData.symbol.denseores`). The original fires a forge ore event after the veins; the port has no event, only the veins.
Decision (classic-bug-policy 16): dense ores stay as the original, including their density.

### Star fissure (symbol)
Class: `generation/symbols/symbol_StarFissure` and `world/gen/feature/WorldGenMystStarFissure`, identifier "StarFissure", display "Star Fissure". Runs only in the spawn chunk. One fissure per age: a 10 to 17 row, two-wide cut of the fissure block at ground level, and air above it up to y 128. Each row shifts by a random noise walk, so the cut is a jagged, bending line. The fissure block is `BlockStarFissure` (its own block, owned by the blocks part).
Decision: the original retries placement in a loop until one succeeds; the generator always succeeds on its first try, so the port places it once and never loops (classic-bug-policy 16: endless chunk-load loops are fixed).

### Crystal formations (symbols)
Classes: `symbol_Crystals` (identifier "CryFormCry", display "Crystals", block `BlockCrystal`) and `symbol_GlowStoneCrystals` (identifier "CryFormGlow", display "GlowStone Crystals", glowstone block). Both are the same routine with a different block.

Roll (per populated chunk, only when the populate flag is false): one nextInt(8); a result of 0 is a hit, 1 in 8. On a hit: spot x = chunk x + nextInt(16) + 8, z = chunk z + nextInt(16) + 8 (8 to 23 from the chunk origin). The y argument is ignored; the search starts at y 0.
Instability: 200 when the age already has more than three symbols, else 0.

Generator (`world/gen/feature/WorldGenMystCrystalFormation`, 118 lines), in order:
1. Find the base: start at y 0. While the block there is air, go up one (fail if y passes the world height). Then, while the block there is not water, not lava and not air, go up one. Base y = that y minus 2. The base is valid only if the block at base y is not air (water and lava count as valid).
2. Spoke count = 1 + nextInt(3) (1 to 3 spokes).
3. Each spoke, in order: angle (degrees) = 15 + 140 x nextFloat (15 to 155); length = 6 + nextInt(7) (6 to 12); tip x = base x + (int) (length x cos angle), tip y = base y + (int) (length x sin angle) (always upward, since the angle is 15 to 155 degrees), tip z = base z + nextInt(7) - 3 (a sideways offset of -3 to +3 in z; it is not a vertical offset). The (int) cast truncates toward zero.
4. Draw the spoke as a line from base to tip (line rule below). Each point of the line is drawn as a plus of 7 crystal (or glowstone) blocks: the point itself and one block in each of the six directions (x and z neighbours, and the blocks above and below).

Line rule (shared with the huge tree, see below): from A to B, the dominant axis is the one with the largest absolute delta (x first on a tie, then y, then z). Step s from 0 to that delta inclusive (in its sign). At step s the dominant coordinate is A + s; the other two coordinates are floor(A + s x delta_other / delta_dominant + 0.5).

Decision: crystals keep the original search and the one-to-three spokes; no other changes.

### Huge trees (symbol)
Symbol `symbol_HugeTrees` (identifier "HugeTrees", display "Huge Trees"). Runs in every populated chunk. There is no chance roll: one attempt per populated chunk. The attempt uses a new tree generator each time (so no tree height carries over between trees).
Spot: x = chunk x + nextInt(16) + 8, z = chunk z + nextInt(16) + 8 (8 to 23 from the chunk origin). y = the surface height at that column (the height map value: the first air block above the top solid block).

Generator: class `world/gen/feature/WorldGenMystBigTree` (347 lines). It places blocks through the base generator's block setter, which writes the block id and metadata unconditionally (the base class was not read; the port's setter must also write unconditionally, or the shape will differ). This symbol does not call the class's setter, so the defaults below are the ones used.

Fixed values: heightAttenuation 0.9; scaleWidth 0.2; leaf distance limit 3 (so 3 leaf layers per branch); trunk size 2 (a 2 x 2 trunk); crown branches per layer 4; height limit maximum 50. leafDensity (0.8) is set but never read by the shape code, so it is not ported. The fast square root in the class is a bit-level approximation; the port uses an exact square root (decision; not measured against the approximation).
Materials: logs are oak logs (id 17, meta 0), leaves are oak leaves (id 18, meta 0). Ground: grass (id 2) or dirt (id 3). Water (ids 8 and 9) is skipped downward.
Random: one nextLong from the chunk random seeds the tree's own random. Then, in order: height limit (one int), crown base offset (one int), two floats per crown branch, three ints per root. Ranges are uniform: nextInt(n) is 0 to n-1, nextFloat is 0 to just under 1.

Steps:
1. Height limit H = 20 + nextInt(50), so 20 to 69.
2. Ground: start at the spot's y. While the block below is water (8 or 9), move down one. The block below the final position must be grass or dirt, else the attempt fails. The walk only reads blocks in the spot's own chunk; leaving it fails. Trunk base T = the final position (the air block above the ground; the ground block is not changed).
3. Crown base B (y) = max(T_y, 128 - H - nextInt(16)). The crown top is at B + H - 1, so when the ground is low the crown top sits at about y 112 to 127.
4. Trunk height t = floor(0.9 x H). If t is below 25 (H below 28), the attempt stops here with nothing placed. Valid H is 28 to 69 (42 of the 50 values).
5. Crown nodes. First node (index 0): position (B_x, B + H - 3, B_z), trunk attach height B + t. Then for each crown layer i from H - 3 down to 0 (only layers with i at or above 0.75 x H produce nodes; the rest are skipped): R = 0.5 x H, d = |i - R|, f = 0.5 x sqrt(max(0, R^2 - d^2)) (f is the layer radius; it is widest at the bottom of the crown and narrows to the top). For each of 4 branches: a = 0.2 x f x (3 + u1), where u1 is a float; angle = u2 x 2 x 3.14159, where u2 is a float; node x = floor(a x sin(angle) + B_x + 0.5), node z = floor(a x cos(angle) + B_z + 0.5), node y = B + i, attach height = B + i - 2. A node is kept in list order. So the crown nodes sit at y from B + 0.75H up to B + H - 3, with radius up to about 0.8 f from the trunk.
6. Leaves: for every node at (x, y, z), three horizontal disks of oak leaves:
   - at y and y + 2: radius 2. A 4 x 4 square covering x-2 to x+1 and z-2 to z+1, minus its four corners: 12 leaves.
   - at y + 1: radius 3. A 6 x 6 square covering x-3 to x+2 and z-3 to z+2, minus its four corners: 32 leaves.
7. Trunk: four vertical columns of oak log at (T_x, T_z), (T_x+1, T_z), (T_x+1, T_z+1), (T_x, T_z+1), each from y T_y up to y B + t inclusive.
8. Roots: range = floor(t / 4). For c from 0 to range-1: start = (T_x + (c mod 2), T_y + 1, T_z + (1 if c >= 3 else 0)); end = (T_x + nextInt(9) - 4, T_y - nextInt(range + 1) - 3, T_z + nextInt(9) - 4). Draw a log line from start to end (line rule above, inclusive ends). Roots go down into the ground, at most 4 blocks sideways and 3 to range + 3 blocks down.
9. Branches: for every node in list order (node 0 included), draw an oak log line from (B_x, attach height, B_z) to the node's (x, y, z). The attach test (attach minus B at least 0.2 x H) always passes for these nodes, so every node gets a branch. Node 0's line runs straight up from the trunk top to B + H - 3, so the trunk reaches that height.
10. Write order: all leaves, then the trunk, then roots, then branches. Later writes overwrite earlier ones (so logs replace leaves where they cross).

Decisions:
- The crown's obstruction check in the original is a stub that always reports clear, so the port does no clearance check either: the tree writes through whatever is there (as the original does).
- Writes that land in a neighbouring chunk are kept as the original does; if Horizon cannot write into an unloaded chunk, the port skips only those blocks.
- The tree attempt is silent on failure, as the original is.

### Generic world feature symbol (API)
Class: `generation/symbols/symbol_WorldGen` (created through the symbol factory's `createSymbol(id, class)`). Runs any feature class the caller gives: 1 in 4 chunks, at a random spot, when the chunk is not already populated. Nothing in this build calls it with a feature, so the port keeps it as a dormant hook for later mods.

### Minable helper (unused)
`world/gen/feature/WorldGenMystMinable`: a blob-shaped vein of one block (replaces stone only). No symbol in this build constructs it: dead code in this version, not ported. The dense ores use the vanilla vein generator instead.

### Chunk generator lists consumed by other parts
Caves, ravines and library are in structure_gen; the layer chain in biome_gen.

### other2_a

# mystcraft: other2_a (weather symbols, instability providers and data tables)

Source: the 1.4.7 build (0.10.1.00). Symbol and instability classes from other2_half1. The main mod class and the config file are not in this list; see Open items.

## Symbol registrations (weather)

Registered in the symbol data initializer. Each symbol adds its own weather controller to the age. Instability cost of every weather symbol is 0 (no override of the instability modifier). Rarity is set in the rarity data table (default 1.0 if unset). Words are the poem words from the poem data table.

| symbol id | display name | what it does to the age | rarity | instability cost | poem words |
|---|---|---|---|---|---|
| weather_on | Eternal Weather | rain strength pinned to 1.0 (always raining) | 0.82 | 0 | Sustain, Static, Tradition, Stimulate |
| weather_off | No Weather | rain strength pinned to 0.0 (never raining) | 0.76 | 0 | Sustain, Static, Stimulate, Energy |
| weather_rain | Eternal Rain | rain strength 1.0, fixed biome set to rain biome | 0.82 | 0 | Sustain, Static, Rebirth, Growth |
| weather_storm | Eternal Storm | rain 1.0, thunder 1.0, fixed storm biome, lightning check | 0.82 | 0 | Sustain, Static, Nature, Power |
| weather_snow | Eternal Snow | rain strength 1.0, fixed snow biome, snow temperature | 0.82 | 0 | Sustain, Static, Inhibit, Energy |
| weather_cloudy | Overcast | rain strength 1.0, fixed overcast biome | 0.82 | 0 | Sustain, Static, Believe, Motion |
| weather_norm | Normal Weather | rain 12000 ticks on, 168000 cooldown; thunder 12000 on (base 3600), 168000 cooldown | 0.93 | 0 | Sustain, Dynamic, Tradition, Balance |
| weather_fast | Fast Weather | rain cooldown base 6000; thunder 6000 on (base 1800), cooldown 84000 (base 6000) | 0.89 | 0 | Sustain, Dynamic, Tradition, Spur |
| weather_slow | Slow Weather | rain 24000 ticks on, 336000 cooldown; thunder 24000 on (base 7200), 336000 cooldown | 0.89 | 0 | Sustain, Dynamic, Tradition, Inhibit |

Decisions:
- Registry id is the original's identifier in snake_case (the original's `WeatherNorm` becomes `weather_norm`; `WeatherOn` becomes `weather_on`).
- Eternal and fixed-state weather symbols set rain strength to 1.0 or 0.0 with no cooldown; the timed symbols use the duration and cooldown numbers above. Fast's rain duration is not read in this pass; use the same rule as normal weather with the cooldown above, and record it as an open item if it differs.

## Instability providers

Each provider is one instability source with a stabilization value (the stability threshold it costs), a minimum and maximum instability at which it is active, and a maximum level. Ids are the original's identifiers in snake_case.

| provider id | stabilization | minimum instability | maximum instability | max level | effect |
|---|---|---|---|---|---|
| blindness | 250 | 375 | none | 1 | blindness effect |
| confusion | 75 | 300 | none | 1 | confusion effect |
| crumble | 250 | 500 | none | 20 | crumble effect, one per level |
| erosion | 100 | 300 | none | 2 | erosion effect, one per level |
| explosion | 50 | 300 | none | 20 | explosion effect, one per level |
| decay_black | 500 | 700 | none | 1 | black decay effect |
| decay_blue | 300 | 400 | none | 1 | blue decay effect |
| decay_purple | 300 | 400 | none | 1 | purple decay effect |
| decay_red | 300 | 400 | none | 1 | red decay effect |
| decay_white | 750 | 1000 | none | 1 | white decay effect |
| enemy_regeneration | 75 | none | none | 10 | enemy regeneration effect |
| fatigue | 125 | none | none | 8 | fatigue effect |
| hunger | 150 | 150 | none | 8 | hunger effect |
| lightning | 75 | none | none | 20 | lightning effect |
| meteor | 375 | 525 | none | none | meteor effect |
| poison | 150 | 150 | none | 10 | poison effect, id `poisonedSurface` in the original |
| scorched | 150 | 225 | none | 2 | scorched effect |
| slow | 75 | none | none | 9 | slow effect |
| volcano | 225 | 375 | none | 3 | volcano effect |

Decisions:
- The decay green provider has stability and minimum values in the data table (stability 300, minimum 400) but no provider class is in this list. Its status is an open item; plan it as a provider with the same numbers if the classes are found elsewhere.
- Maximum instability is unset (none) for every provider here; a provider with no maximum stays active above its minimum.
- The meteor provider has no max level; treat it as a single active source.
- Instability values are kept as the original (classic-bug-policy item 16).

## Tuning constants (the config surface for this part)

These are the instability tuning tables. They are not a config file; values are the defaults.

| constant | default | used for |
|---|---|---|
| extra.sun | 25 * 4 = 100 | not used for a missing sun: that adds missing.sun |
| extra.moon | 25 * 4 = 100 | not used for a missing moon: that adds missing.moon |
| extra.biome | 25 * 4 = 100 | not used for a missing biome: that adds missing.biome (25); this is added for each biome over the controller's maximum |
| extra.controller | 50 * 4 = 200 | not used for a missing controller: that adds missing.controller |
| missing.* | 25 / 25 / 25 / 50 | base values behind the extra.* entries above |
| symbol.accelerated | 250 | instability cost of the accelerated environment symbol |
| symbol.denseores | 600 | instability cost of the dense ores symbol |
| symbol.charged | -(lightning stability) / 3 = -25 | instability change for the charged symbol |
| symbol.meteors | -(meteors stability) / 3 = -125 | instability change for the meteor symbol |
| symbol.explosion | -(explosion stability) / 2 = -25 | instability change for the explosion symbol |
| symbol.scorched | -(scorched stability) / 2 = -75 | instability change for the scorched symbol |

Decisions:
- Age instability and dense ores stay as the original (classic-bug-policy item 16). No other config is changed.

## Open items

- The main mod class and the config file were not in this list; they belong to another part's pass (`other2_half2` or `other`).
- Fast weather's rain duration was not read; check against its Java before the ticket's done check.
- The decay green provider class is not in this list (see above).
- The weather controller base's shared update logic (`WeatherControllerBase`, `WeatherControllerToggleable`) was outlined but its bodies were not read here.

### other2_b

# Mystcraft: instability, linking, ages (world), chunks, sky and weather (part other2_b)

Behaviour outline for the age dimension, its generated terrain, its sky and weather, the instability system that adds environmental hazards as an age grows unstable, and linking (moving players and entities between worlds). Written from the behaviour of the original, not its code. Numbers are the original's.

## Instability

An age has an instability score. Score = the age's own instability (sum of symbol and gap penalties, see Ages) + the age's base instability, scaled by the world difficulty: difficulty 0 x0.25, difficulty 1 x0.5, difficulty 2 x1.0 (default when no difficulty is set), difficulty 3 x1.75.

Each hazard is an instability provider with: a stabilization cost (score it removes per level), a minimum trigger score (no minimum = from 0), a maximum trigger score (none of the originals set one, so every hazard stays eligible once the score is high enough), a maximum level, and a weight of 1 (every provider weighs 1; none sets its own rarity).

Adding effects: while score > stabilization total, pick a random eligible provider (weight 1). Eligible = score >= its minimum. A pick is skipped and removed from the pool when its cost / 4 is greater than the deficit (score - stabilization total). A pick at its max level is removed from the pool. Otherwise add one level: stabilization total += cost, and the age records the effect's name. Effects are re-applied to the world each time levels change.

Removing effects: when score falls below stabilization total, remove the most expensive active provider first (one level) while the overflow still covers its cost, record the change, rebuild the effects. Dropping the score never adds effects.

Instability is off by default for a new age (disabled flag false). A world-wide toggle and the age's own toggle both must be on. Turning it on or off rebuilds the controller.

### Effect table

Cost = stabilization points per level. Trigger = minimum score. Weight 1 for all. Max = maximum levels (none = unlimited). Rate: the per-tick rate of each effect is set by that effect's own part; the effect bodies are not in this part's list (see Open questions).

| Effect (identifier) | Trigger (min score) | Weight | What it does (player-visible) | Cost per level | Max level |
|---|---|---|---|---|---|
| blindness | 375 | 1 | Blinds players near the age's active area | 250 | 1 |
| confusion | 300 | 1 | Confuses players (screen wobble) | 75 | 1 |
| crumble | 500 | 1 | Blocks crumble (breaks away) | 250 | 20 |
| decay_black | 700 | 1 | Black decay: spreads a corrupting block change, see Decay | 500 | unlimited |
| decay_blue | 400 | 1 | Blue decay: pulses, spreads, and grows harder to convert with distance | 300 | unlimited |
| decay_purple | 400 | 1 | Purple decay: pulses and spreads, conversion difficulty scales with the block | 300 | unlimited |
| decay_red | 400 | 1 | Red decay: pulses and spreads with a conversion difficulty | 300 | unlimited |
| decay_white | 1000 | 1 | White decay: spreads and speeds up ticking of blocks around it; hurts on contact | 750 | unlimited |
| enemy_regeneration | none (from 0) | 1 | Hostile mobs regenerate health | 75 | 10 |
| erosion | 300 | 1 | Erosion: blocks wear away on their own | 100 | 2 |
| explosion | 300 | 1 | Random small explosions | 50 | 20 |
| fatigue | none (from 0) | 1 | Players tire faster (mining fatigue) | 125 | 8 |
| hunger | 150 | 1 | Players lose food faster | 150 | 8 |
| lightning | none (from 0) | 1 | Lightning strikes | 75 | 20 |
| meteors | 525 | 1 | Meteor impacts | 375 | unlimited |
| poison | 150 | 1 | Poison on players | 150 | 10 |
| scorched | 225 | 1 | Burns the ground and the player | 150 | 2 |
| slow | none (from 0) | 1 | Slowness on players | 75 | 9 |
| volcano | 375 | 1 | Volcanic eruptions | 225 | 3 |
| weakness | none (from 0) | 1 | Weakness on players | 75 | 10 |

Not in the original's provider set: a green decay constant exists (cost 300, minimum 400) with no provider. The port does not add a green decay provider (see Open questions).

Symbol instability adjustments (fixed in the original, used when the age is built): accelerated time +250, dense ores +600 (kept as the original, see classic-bug-policy 16), charged lightning -25, meteors -125, explosion -25, scorched -75.

## Ages

An age is a world dimension keyed by its dimension id. Its data is created the first time the id is used: name "Age <id>", seed = the host world's seed + a value drawn from a random generator seeded with the id, no spawn point yet, instability 0, instability disabled, not visited, not updated. The save folder is "DIM_MYST<id>".

Age books: a book made for an age carries the dimension id, the age's name as display name, and the flag "Generate Platform" set to true. Linking to a book's age uses that id.

Building an age from its symbols (done when the age is first loaded, and again whenever its symbols change):
- Each stored symbol is looked up; unknown symbols are logged and skipped (the port skips them the same way, see Open questions).
- Biomes: if fewer biomes than the minimum count are forced, a random biome symbol is added with an instability penalty of 25 each. Biomes beyond the maximum count are dropped and add 100 instability each.
- Suns: if the age has no sun, one sun is added (second with a 1-in-8 chance, third with another 1-in-8) with a penalty of 25 for the missing sun. Sun count is 1 to 3.
- Moons: if none, 1 moon plus up to 4 extra (chances 1-in-3, 1-in-3, 1-in-8, 1-in-8), penalty 25 for the missing moon set.
- Starfield: if none, one is added (no penalty).
- Terrain, lighting and weather controllers are created if the symbols did not supply them. Leftover modifiers add their dangling instability.
- The age is marked visited.

The symbol random generator is seeded from the age seed; the biome selection generator uses the age seed + 1.

Spawn point: first read on the server. The search takes the first biome that the biome chunk manager finds near the origin within 256 blocks (seeded from the age seed). If none, try random points within +-64 blocks for up to 1000 tries until a point is valid (not a plant or bedrock-like surface block; the platform rules below). Then the spawn is set at sea level and lifted until the column is air. The client sets a placeholder (0,0,0) until the server sends the real spawn.

Saved data (per age, in the world save): name, seed, instability score, instability enabled flag, spawn point, page list, symbol list (name + its instability), active effects list, visited, updated, world time, needs-resend flag, and the weather storage (named "weather"). The save uses the same data on load.

Time: the age keeps its own world time. Each tick adds 1. When every player is asleep the time skips to the next sunrise: the smallest sunrise wait among the age's suns, or the next 24000-tick day boundary when no sun gives one.

Age data resend: changed data (weather toggles, resets) is re-sent to every player in the age every 20 ticks until sent.

## Chunk generation

Chunk generation is deterministic per chunk: the random generator is seeded from the chunk x and z (x * 341873128712 + z * 132897987541). Steps:
1. Terrain: the age's terrain controller fills the blocks and metadata of the 16x16x128 column (any height the controller sets).
2. Biomes: the chunk's biomes are read from the chunk manager and the biome replacement rules apply (surface and subsurface blocks per biome; rules are in the biome part).
3. Terrain modifiers: the age's modifiers change the column.
4. Scattered features: small library and archivist house structures are placed by the scattered-feature generator (see the structure_gen part for the structures themselves).
5. Block light is set to 0 for the whole column; the chunk is then built.

Populate (decoration), run once per chunk after neighbours exist:
- Random generator seeded from the age seed, mixed with the chunk position so the result is the same every time.
- The biome decorates the chunk; scattered features; the age's populate functions (ore, tree, plant, crystal and so on, see other parts).
- Snow and ice are placed on top of the column where the temperature allows.
- Spawn platform: if the spawn point is in this chunk, a platform block sits under the spawn point, placed before and after populating.

Creature lists: the biome's creature list for a kind is passed through the age's creature affecters. Terrain feature lookup (for locating structures) is answered by the age's controller.

Chunk existence: the provider reports every chunk as present, so the engine never asks it to unload or regenerate a chunk. Endless chunk-load loops are fixed in the port (classic-bug-policy 16).

## Sky, light and weather

- Celestial angle comes from the age's controller (the day curve) with its own time-to-sunrise rule.
- Light: a brightness table is built once from the controller (scaled lighting value).
- Sky colour: the controller's sky colour provider if any; else a blue from the biome temperature (warm biomes shift the hue), darkened by the celestial angle at night.
- Rain and storm: rain desaturates the sky colour to 0.75 of its tint and storm to 0.2 more; the same rules apply to fog colour and cloud colour.
- Fog colour: the controller's provider, else a fade from night blue to day white.
- Clouds: rendered with the controller's cloud colour and cloud height; the cloud layer renderer is off (no cloud render).
- Horizon: the controller's horizon height, and the void and horizon render flags. The sky renderer draws starfields, sky doodads (suns, moons, decorations) from the controller.
- Sky-flash: the lightning flash (a short bright sky) fades from 1 to 0 over 0.45 of the flash.
- Dimension facts: fixed height value 64 (as the original), coordinate scale 1.0, not a surface world, no cloud renderer.

Weather: the age's weather controller owns rain and storm strength. Each tick the strengths are updated (previous value kept for interpolation). Toggling precipitation or clearing weather marks the age for resend and clears the controller. Lightning is not spawned by the weather tick itself (lightning comes from the instability effect), and the chunk-ambiance tick runs in its place.

Freezing: water freezes when the biome's temperature at the height is at most 0.15 and the light level is below 10. Snow falls on the same rule.

## Linking

Linking moves a player or entity from one world to another (or to another place in the same world) using link options carried on a book.

Link options (carried by the book's NBT): dimension id, display name, spawn point (x, y, z), spawn yaw, flags, and string properties. Flags used here: Generate Platform (default true on age books), Intra Linking (allow linking to the same dimension), Disarm (mobs and link books do not go through), Maintain Momentum (keep horizontal velocity, rotated by spawn yaw), Op-TP (skip permission checks).

Permission checks (all listeners must agree; any refusal stops the link):
- Op-TP: always permitted.
- Non-players: permitted.
- Players: the player may leave their current dimension (depart list, default allowed) and enter the target (entry list; restricted entries block; permitted list, if set, must contain the dimension).
- Basic checks: the entity must be alive, in a world and not riding. Linking to the same dimension is refused unless Intra Linking is set.
- Permission lists are saved in the world under "mystcraft-linking-permissions" per player name: permit-entry, restrict-entry, permit-depart, restrict-depart, each a set of dimension ids.

Teleport steps:
1. Riding entity: dismount, teleport the rider first, then re-mount it on arrival.
2. Start events: particles and a sound at the source (effects listener), the start hook of every listener.
3. Players: a dimension-change packet; if the target is an age, its age data is sent; the player's potion effects are re-applied after arrival; experience and food sync.
4. Non-players: removed from the old world and recreated in the new world from their saved data (new entity identity in the target).
5. Position: spawn point x+0.5, z+0.5, y+2; the spawn chunk is forced loaded; the spawn is lifted one block at a time until the entity's box no longer collides with world geometry.
6. Momentum: without Maintain Momentum, velocity is zeroed. With it, horizontal velocity is rotated by -(travel direction) and then by the spawn yaw. Every link adds 0.2 upward velocity.
7. End events: end hook of every listener, then the entity is re-mounted if needed.

## Open questions

- Difficulty multiplier: decided to keep the original's four factors (0.25, 0.5, 1.0, 1.75), as classic-bug-policy 16 keeps instability as the original.
- Green decay: a stabilization constant with no provider. Decided: not registered (no effect ships in the original's list).
- Unknown symbols in an age: the original logs and continues with undefined results. Decided: log and skip the symbol (the cleanest playable default).
- Effect bodies (rates, radii, per-tick chances) for every effect in the table are in the instability effects part, not this one. This part fixes their trigger, cost, weight and max level only.
- Disarm: exact entity class set (mobs and link books) is taken from the entity classes in the linking listener; the entity part confirms the class names.
- The biome replacement rules and the populate functions are read in the chunk generator part and the biome part, not here.
- Fog, cloud and sky-doodad exact colours and curves belong to the sky part of the controller; this part fixes only the sequencing and the rain/storm tints.

### other_a

# mystcraft: other, part A (API surface, environmental effects, config and recipe toggles, admin commands, client effects and sky renders)

Source: the 1.4.7 build (0.10.1.00). Gap pass: the recipes, config keys, erosion, decay basic and black, confusion, the admin command bodies (permissions, time, toggledownfall, tpx) were read from the Java in this pass; the decay handlers, receptacle click, crystal and volcano controller are in the blocks part. This part covers the first 86 files of the `other` kind: the API package, the four core/config/data classes, the admin commands, the first seven environmental effects, and the client overlay, particle, texture, sound and sky render classes. Every number below is read from the Java. Other parts own the block and item models, the book and desk GUIs, the remaining effects (lightning, meteor, volcano, scorched, extra ticks, explosions, and the potions for fatigue, hunger, jump, poison, slow and weakness), the symbol generators and the instability providers (`other2`), and the meteor entity and falling-block renderer (`entities`).

### API surface (no features)
- The API interfaces (instability, symbol, linking, logic, words, internals) are contracts for other mods. Their behaviour is implemented by the features below, so they are not listed as features. The Horizon port keeps them as the hook points named in the Hooks section of `mystcraft.md`, not as a public API in this build.
- Two events are fired on the server and cross into other parts: `DenseOresEvent` (fired during the dense-ore pass, owned by `ore_gen`) and `MeteorEvent` with three phases (spawn, impact, explosion; owned by `entities` for the meteor and `structure_gen` for the impact area). They carry the world, the random source and the meteor. Other mods listen to them; nothing in this part fires them.

### Environmental effects (per chunk, driven by an age's instability)
All of the following run from the environmental-effect interface, which has three entry points: a chunk populate step (when the chunk first generates), a chunk tick step (every world tick for each loaded chunk). A chunk tick picks a random position in the chunk with a per-effect linear congruential step, so the rate is a constant per tick, not a per-block roll.

- **Blindness** (`EffectBlindness`). Potion effect blindness, level 0, 200 ticks (10 s). Its target check always passes, so every entity the chunk tick picks (players included) is blinded. Chunk tick: picks one random entity from one random column list of the chunk, one per tick.
- **Confusion** (`EffectConfusion`). The same random-entity potion tick as blindness, with the confusion potion (nausea), level 0, 200 ticks (10 s). Read from its `getEffect`.
- **Enemy regeneration** (`EffectEnemyRegeneration`). Regeneration at the configured level, applied to a random loaded entity that is not a player and stands where the world's standard check passes (the default check of the generic potion effect). Players are never healed by it.
- **Crumble** (`EffectCrumble`). Each chunk tick, with a 1-in-2 chance, picks a random block in the chunk and replaces it with its mapped block, if the mapping table has one for that block and metadata. Mapping table: ore and stone-family blocks (about two dozen registrations in the Java; the full table is read in the port) crumble into plain stone or cobble-like blocks. Ore-dictionary items named ore, gem or dust are registered at load time to map to stone (the event handler, see Core). No chunk populate step.
- **Erosion** (`EffectErosion`). Chunk populate: with a 1-in-4 chance, one vein of block E at a random x, z and a random height from 0 to 255; with a 1-in-8 chance, one vein of block G at a random height from 0 up to a random value between 8 and 255 (both veins are the vanilla-generator call on the block id; the ids E and G are not resolved in this pass). Chunk tick: with a 1-in-100 chance, picks a random block in the chunk at a height from 0 to 127 and skips it if it is air, a plant-like block, or a solid-material block. Otherwise, if a fluid block sits in the 3 x 2 x 3 box centred on the block's x and z (x-1 to x+1, the block's level and one above, z-1 to z+1), the block is replaced with the first fluid found in that scan.

The populate veins use block ids E and G; their ids are not resolved in this part (the ore-gen part owns them).
- **Decay basic** (`EffectDecayBasic`). On chunk populate: a roll of 1000 against the instability score (succeeds when the roll 1 to 1000 is below the score); on success it places a decay block (metadata from the effect's config) at a random x and z in the chunk. Height rule: with a configured maximum, the top is that maximum; without one, the top is the surface height at that column, and if that reads 1 or less, the world provider's ground level. If the top is not above the minimum it is forced to minimum + 1. The height is a random value from the minimum (inclusive) up to the top (exclusive), so it never places below the minimum.
- **Decay black** (`EffectDecayBlack`). On chunk populate: the same roll, then a random x, z and a random height between the minimum and the maximum. It walks down from that height while the block is one of the three passable types (air and the two fluid types, as the Java names them), then replaces the first other block with the plain decay block. Nothing happens if it reaches the minimum.

### Config (`MystConfig`)
- One Forge configuration file, one singleton read on first use. Categories: texture, entity, debug, symbol, instability (the names of the categories are the config keys' sections). The per-option values are read by the features that use them, not here.
- Recipe toggles live in the `general` section: `options.crafting.<name>.enabled`, default true, for linkbook, notebook, receptacle, lectern, bookstand, desk and binder. See Recipes.
- Keys read in the main class (`Mystcraft.java`), with defaults: `general` `options.difficultyoverride` (text, empty), `options.instability` (true), `options.renderlabels` (false), `options.providerId` (5), `villager.archivist.id` (1210950779); `entity` `entity.falling.id` (218), `entity.book.id` (219), `entity.meteor.id` (217). Item and block ids are read in their own classes: `item.vial.id` (8706), `block.unstable.id` (1282), `block.volcano.id` (210). The config package holds only the singleton, no keys of its own.

### Recipes (`RecipesMyst`)
- Ink vial: two black dye (ore name) and one vanilla potion (id 373). Always registered. Empty container is the glass bottle.
- Linkbook: one recipe, gated by the linkbook toggle.
- Notebook: shaped, three by three with the pattern "# #" over " # ", gated by the notebook toggle.
- Receptacle: shaped nine-cell ring of crystal with a hollow centre, gated by the receptacle toggle.
- Lectern (yields 2): stick and plank shape, gated by the lectern toggle.
- Bookstand: two sticks over a plank, gated by the bookstand toggle.
- Writing desk: letter-shaped pattern, gated by the desk toggle.
- Binder: three across over a plank pattern, gated by the binder toggle.
- With a toggle off, its recipe is not registered; the item and block still exist.

### Core handlers (`MystcraftEventHandler`)
- Ore register: an ore-dictionary entry whose name starts with ore, gem or dust and whose item is a block item maps that block to stone for the crumble effect. Items that are not block items are ignored.
- World load and save/unload handlers are empty. No behaviour.

### Admin commands (server, operator level)
All commands are registered as server commands. The names are the Java's command names.
- `myst-agebook`: gives the player a Descriptive Book for a Mystcraft dimension (the argument, or the player's current dimension). Refuses non-Mystcraft dimensions with an error. Puts the book in the player's inventory and reports it.
- `myst-create`: creates a new Mystcraft age for the dimension number given, through the age creation helper. Requires a dimension argument; reports an error message if no argument is given.
- `myst-permissions`: `<player> <restrict|permit> <entry|depart> <all|dimId>`. Needs four arguments (else an insufficient-arguments error); the player must be online (else a not-found error). `permit`/`restrict` set whether the player may enter (`entry`) or leave (`depart`) links, for all dimensions or one dimension; any other combination is an invalid-arguments error. Confirms the change to the sender. Tab-completion: online players, then restrict/permit, then entry/depart, then all.
- `myst-spawnmeteor`: as a player, spawns a meteor at the player's X and Z, 500 blocks up, with a downward velocity. Reports the position.
- `time`: operator level 2. `set day` (0), `set night` (12500), `set <number>`, or `add <number>`; a dimension argument or `all` (or the sender's dimension when omitted; a sender with no world gets an error). Refuses a dimension that is not loaded. Tab-completion offers set/add, then day/night, then all.
- `toggledownfall`: operator level 2. Takes a dimension (or the sender's dimension); errors if none. In that dimension it calls the world's weather flip, then sets the raining flag on, so it starts rain rather than a plain toggle (the Java's two calls, read as written).
- `myst-toggleworldinstability`: toggles the instability flag of a Mystcraft age, or sets it when the last argument is true or false. Non-players must pass a dimension.
- `tpx`: `[subject player] <target player | dimension id [x y z]>`. With one argument the sender is the subject; with two the first is the subject. A target player's current link is used when they stand in one; otherwise the target is a dimension id (its world must be loaded, else an error), with an optional spawn x, y, z. The travel is flagged as an intra-link and an operator teleport, then the subject travels. Parse errors print the usage line.

### Client effects and renders (visuals a player sees)
- **Link panel disarm** (`LinkRendererDisarm`, registered with the link panel effect manager). When a link panel opens (`onOpen` resets the effect), it draws a lightning-style branch network across the panel rectangle: a centre point with four to six endpoint branches, each drawn as a jittered line that is re-randomised on a timer.
- **Link particle** (`EntityFXLink`, `ParticleProviderLink`, registered in `ParticleHelper`). A short-lived particle with a random scale, spawned by name through the particle helper. Used by the link activation effect.
- **Liquid texture** (`TextureLiquidFX`). Animated 16 x 16 texture (per-frame colour blend of 256 cells, with a tick counter) for the Mystcraft liquid's sheet.
- **Portal texture** (`TexturePortalFX`). Animated portal texture from a 256-cell byte table with a tick counter, for the link portal sheet.
- **Sound loader** (`SoundHandler`). On the sound load event, for each name in the sound list: if the file is missing it is copied from the mod resources into the resource folder; a zero-byte copy is deleted; then it is registered with the sound manager. A failed file logs a warning and loading continues with the next.
- **Lightning bolt** (`RenderLightningBoltAdv`). Draws the advanced bolt entity from its segment list, colored from the bolt's gradient when one is set, with a glow pass.
- **Rainbow** (`RenderRainbow`). Static sky render: 50 strips of hue from 0 to 240 (HSV, saturation 255, value 200, alpha 0.5), each strip a 200-long quadratic arc, width scaled by the sky angle. Drawn only in an age that has the rainbow symbol (see the sky symbols in `other2`).
- **Star fissure** (`RenderStarFissure`). Draws a star-fissure entity as two faces (top and bottom) with randomised quads per frame. Its exact geometry is not read in this pass.

### Mobs and multiblocks
- No mobs in this part. A search of the whole decompiled tree for living-entity classes found none, so the mod adds no mob.
- No multiblocks in this part. The writing desk, the binder and the link modifier are single blocks with their own GUIs (`block_entities`).

### Open questions (decided here)
- Confusion duration and amplifier: 200 ticks at level 0 (read from the Java).
- The ink vial's ingredient: the vanilla potion (id 373), not paper. Decided; see Recipes.
- Decay black's passable block types: the port treats air and the two fluids as passable. Decided.
- The default target check ("the world's standard check"): the port uses "exposed to open sky at the entity's block", the common reading of the check. Decided.
- Classic bug policy: the erosion and crumble rates are kept as the original (no change).

### other_b1

# mystcraft: other_b1 (symbol modifiers, age data, explosions, environment effects)

Source: the 1.4.7 build (0.10.1.00). Read from the Java: every modifier's registration body, the age data's fields and NBT keys, the explosion driver (ray march, entity blast, effect loop), the explosion effect classes, the environment effect classes, the colour averaging helper, the modifier `dangling` use in the age controller, and the potion constructors. Still not read: the age NBT read/write bodies, the block-stack helper (pushBlock), the Minecraft potion table itself (not in the decompile), and the base world-explosion routine that the random blast calls.

Shared rule for the value modifiers below: a modifier pops the value that earlier symbols left under its key (`popModifier`), and sets its own value to the mean of its own default and that previous value, `(default + prev) / 2`. A value that was never set stays at the default. Order is the order of the symbols in the age; each modifier affects only the symbols after it.

## Symbol modifiers (one table)

Keys: `wavelength` = length of the sky cycle, `phase` = time of day, `angle` = compass angle, `color`, `gradient`, `sunset`. Wrap rules are applied before the mean; the final wrap is applied after it.

| Symbol (display name) | Identifier | Key | Default | Rule before the mean | Final wrap | Effect on the next symbol |
|---|---|---|---|---|---|---|
| Zero Length | ModZero | wavelength | 0.0 | none | none | sky cycle length pulled toward 0 |
| Half Length | ModHalf | wavelength | 0.5 | none | none | cycle length pulled toward 0.5 |
| Full Length | ModFull | wavelength | 1.0 | none | none | cycle length pulled toward 1.0 |
| Double Length | ModDouble | wavelength | 2.0 | none | none | cycle length pulled toward 2.0 |
| Noon | ModNoon | phase | 0.5 | none | none | time of day pulled toward noon |
| End | ModEnd | phase | 0.0 | if prev >= 0.5, value += 1 | value >= 1 then -1 | time of day pulled toward 0 (wraps) |
| Rising | ModRising | phase | 0.25 | if prev >= 0.75, value += 1 | value >= 1 then -1 | time of day pulled toward sunrise |
| Setting | ModSetting | phase | 0.75 | if prev < 0.25, value += 1 | none | time of day pulled toward sunset (no wrap) |
| North | ModNorth | angle | 0 | if prev >= 180, value += 360 | value >= 360 then -360 | compass angle pulled toward north (wraps) |
| East | ModEast | angle | 90 | if prev >= 270, value += 360 | value >= 360 then -360 | pulled toward east (wraps) |
| South | ModSouth | angle | 180 | none | none | pulled toward south |
| West | ModWest | angle | 270 | if prev < 90, value += 360 | none | pulled toward west (no wrap; the value can exceed 360) |
| Clear Modifiers | ModClear | all | none | clears every pending modifier | n/a | drops everything the symbols before it set |
| No Seas | NoSea | sea block | air | pushes an air block descriptor | n/a | sea fill becomes air (pushBlock body not read; air is the pushed value) |
| Block material (one per block) | ModMat_ + block | block descriptor | the block | pushes the block descriptor | n/a | the next block-using symbol uses this block |
| Colour (one per colour: name, r, g, b) | Mod + colour name | color | the colour | colour rule below | n/a | tints the next colour symbol |
| Gradient | ModGradient | gradient, wavelength | empty gradient, factor 1.0 | pushes the pending colour into the gradient with length factor * 12000 ticks | n/a | builds a timed colour gradient |
| Sunset Color | ColorHorizon | sunset | empty | if the gradient is empty, pushes the pending colour; appends the gradient to the sunset gradient | n/a | sets the horizon and sunset colour |

Colour rule (read from the colour helper):
- If the pending value under `color` is a colour, each channel becomes `(pending + colour's channel) / 2`, for red, green and blue separately. The pending colour object is changed in place and stored again.
- Otherwise (no pending colour, or the pending value is not a colour) the result is the colour's own r, g, b.
- So a colour modifier is a pairwise mean with its own colour, not a mean over all colours seen.

Notes on the table:
- The wrap cases (North, East, End, Rising) add a full turn to the previous value when it lies on the far side of the default, so that averaging goes the short way round. West and Setting do the same test in the other direction; they do not wrap afterwards.
- Each modifier value carries a `dangling` count (default 50). It is an instability cost, not an expiry. Full rule under "Dangling count" below.

## Dangling count (resolved)

- A modifier's `dangling` value (default 50) is added to the age's instability in two places:
  1. Each time a key that already holds a modifier is set again, the old modifier's `dangling` is added to instability (before the new one is stored).
  2. When the age finishes generating, the `dangling` of every modifier still pending (not popped) is added to instability. After that the pending modifiers move to the age's global modifiers and their values stay for the whole age.
- A leftover modifier therefore costs its `dangling` (50 by default) instability once, at generation end, and keeps its value for the age. Nothing expires it.
- Popping a value is not read to change instability; the coder should treat a pop as costing nothing.
- Block pushes also adjust `dangling` (by the block's own dangling amount, add on push and subtract on pop); the amount per block is not read. Default if needed: 0 per block.

## Age data (what an age stores)

Read from the age data class: the fields and the string keys its NBT uses. The NBT read and write bodies were not opened, so the key order and value types are not stated.

- Identity: age name, seed (long), spawn point (x, y, z), visited flag, world time (long).
- Instability: base instability (short), instability enabled (boolean).
- Content lists: pages, symbols (each symbol with its instability value), effects (one entry per environment effect, counted).
- Keys seen as strings: AgeName, AgeType, BaseIns, Biome, BiomeCount, Caves, DataCompound, Decay, Effect, Effects, EffectsCount, Instability, InstabilityEnabled, Lakes, NormalStars, Pages, Ravines, Seed, SpawnX, SpawnY, SpawnZ, Symbol, SymbolCount, Symbols, Version, Villages, Visited, WeatherNorm, WorldTime.
- The age data is stored in the world's saved data, one record per age id.

## Explosion effects

Effects are registered by an id byte and run in registration order for each blast. Ids 0 to 3 are kept so saved ages keep working.

- id 0, Basic: client only. Spawns an "explode" puff and a "smoke" particle per block, direction away from the centre. No block change.
- id 1, Break blocks and drop: on the server, for each block in the blast set, the block drops its items (with the 0.3 chance argument), the block is set to air where the world allows it, then the block's break hook runs.
- id 2, Break blocks, no drop: same as id 1 without the drops.
- id 3, Fire: on the server, where the spot is air and the block below is a solid block, with a 1 in 3 chance, fire is placed.

Blast driver (read; this is the "ExplosionAdvanced" routine, with radius `explosionSize` = R):

Step 1, block set (ray march), done once per blast before anything else:
- Use a 16 x 16 x 16 grid of cells centred on the blast point. Rays go from the centre through every cell on the outer shell of that grid (cells where one index is 0 or 15): 16^3 - 14^3 = 1352 rays.
- Direction of a ray: the cell's position mapped to -1..1 on each axis, then normalised to length 1.
- Each ray starts with strength = R * (0.7 + 0.6 * random value in [0, 1)).
- While strength > 0: look at the block at the ray's current point (floored coordinates).
  - If the block is not air: strength -= (block's explosion resistance + 0.3) * 0.3.
  - If strength is still > 0: add that point to the blast set.
  - Move the point 0.3 along the ray; strength -= 0.225.
- The blast set is the set of unique points collected. Duplicates count once.

Step 2, entities (done before any block changes):
- Damage radius D = 2 * R. Look at entities in the box of points within D + 1 of the centre on each axis.
- For each entity: ratio = distance from the centre to the entity's position / D. If ratio > 1, skip.
- Direction = normalised vector from the centre to the entity (y uses the entity's position plus its height offset; the offset method was not read, default is half its height).
- Exposure = how much of the entity is visible from the centre, 0 to 1 (vanilla line-of-sight fraction; the helper was not read, default is the same as vanilla).
- impact = (1 - ratio) * exposure.
- Damage = int((impact^2 + impact) / 2 * 8 * D + 1), with the explosion damage type.
- Knockback: add direction * impact to the entity's velocity. Players also get this knockback value sent to their client.

Step 3, effects (after step 2):
- Play the explosion sound at the centre (volume 4.0, pitch (1 + (rand - rand) * 0.2) * 0.7) and the huge-explosion particle.
- For each point in the blast set, in set order: run every registered effect (ids above) on that point, in registration order.

Random blast (the environment explosion, see below) is a normal world explosion of power 3.0 with fire and block damage on. It is not the ray march above; its rules are the standard world explosion rules, which were not read.

## Environment effects (timed, per loaded chunk)

Each effect runs once per chunk tick. Column rule used by lightning, meteors and random blasts: take the effect's LCG value: state = state * 3 + 1013904223 (32-bit), then value = state >> 2 (the state's starting value is not read; default 0); x = chunk x * 16 + (value & 15), z = chunk z * 16 + ((value >> 8) & 15).

- Random blast (rate 1 in 1000 per chunk tick): column as above; y = (value >> 16 & 255) + 1, so y is a random height from 1 to 256, not the top of the column. A world explosion of power 3.0 at that point, fire on, block damage on, no source entity.
- Meteor (rate 1 in 100000 per chunk tick): column as above, height 500. Spawns a meteor with x velocity = gaussian * 0.25, y velocity = random in [0, 1) * -2 - 2 (so -2 to -4), z velocity = gaussian * 0.25.
- Lightning: if it is raining and thundering, rate 1 in 5000 per chunk tick; otherwise, and when the storm roll fails, rate 1 in 100000. The strike is at the top surface height of the column. If the age has a colour gradient with at least one colour, the bolt colour is the gradient colour at the world's current time; otherwise the default colour.
- Extra ticks: per storage section that has blocks, three random blocks per tick get their random-tick hook, filtered by an optional block id and metadata.
- Scorched (chunk flag set): with a 1 in 10 chance per tick, pick a random section; if it has entities, pick one at random. If the block at that entity's feet can see the sky, the entity is set on fire for 4 * level seconds (level = the symbol's level).
- Potion effects (all share one driver: when the chunk flag is set, pick a random section, then a random entity in it; if the entity is a living entity and the target test passes, it gets the potion with the duration and amplifier below; the potion replaces any same potion effect):
  - Target test: the block at the entity's feet (floored x, y, z) can see the sky (top-sky flag). Mining fatigue has no test: any living entity.

| Effect class | Potion (vanilla name) | Stored amplifier (the value passed in) | Duration (ticks) | Target |
|---|---|---|---|---|
| Weakness | weakness | symbol level - 1 | 200 | sky-visible |
| Poison | poison | symbol level - 1 | 200 | sky-visible |
| Slow | slowness | symbol level | 200 | sky-visible |
| Fatigue | mining fatigue | symbol level + 1 | 200 | any living entity |
| Hunger | hunger | symbol level + 1 | 50 | sky-visible |
| Jump | jump boost | 2 | 200 | sky-visible |

Potion numeric ids (by the 1.4.7 numeric table, not read from the decompile, which has no potion class): weakness 18, poison 19, slowness 2, mining fatigue 4, hunger 17, jump boost 8. The coder must check each one against the game's potion table before use.

Stored amplifier is 0-based: amplifier 0 is potion level I. A symbol level of 1 with weakness gives amplifier 0 (level I).

## Safety caps (ours; not in the original)

The original has no caps on these per-chunk rolls. With many loaded chunks a random blast alone can fire several times a second, each one a full ray march plus block changes. These caps are ours and apply per world:

- Random blasts: at most one per 20 ticks per world. A roll that hits while the cap is active is discarded, not queued.
- Lightning strikes: at most one per 20 ticks per world. A discarded roll is simply lost.
- Meteors: at most 2 meteor entities alive per world. A roll over the cap is discarded.
- Scorched and potion effects: no cap (each touches one entity and creates nothing).

The per-chunk rates above are unchanged; the caps only drop rolls that would exceed them.

## Decisions

- The value modifiers keep the original averaging and wrap rules exactly, including West and Setting not wrapping afterwards (the original's values can exceed 360 or 1 there). This is an accuracy choice, not a bug fix.
- Explosion id numbers 0 to 3 are kept, so saved ages keep working.
- Dangling: resolved as above (instability cost, no expiry). Leftover modifiers keep their value for the age.
- Potion mapping uses the vanilla potion for each class; numeric ids as listed above; the coder checks them against the game's table.
- Safety caps on random blasts, lightning and meteors are ours, per world, as listed above.

## Open questions

- Whether the chunk flag used by scorched and potion effects is the top-sky flag or another chunk state. Default: the flag is read as-is; the coder should treat it as "chunk is loaded and has its sky state set".
- The block-stack helper (pushBlock): default is a stack push of the block descriptor, as the table shows.
- The Minecraft potion table: numeric ids above come from the 1.4.7 table, not from the decompile; check in-game before shipping.
- The base world explosion used by random blasts: standard rules assumed.

### other_b2

# mystcraft: other_b2 (age symbols and modifiers, celestial, sky, environment)

Read from the Java in pass 1: the 8 modifier classes, the sun, moon, stars, sky-background, cloud colour, rainbow and environment symbol classes (registerLogic, instabilityModifier), and the rarity and poem-word tables (SymbolRarityData, SymbolPoemData).

Read in pass 2 (this revision): the celestial drawing code (sun, moon, star field, rainbow), the sunset and horizon renderer, the sky, fog and cloud colour symbols and the age controller that combines them, the gradient and colour modifiers, the horizon-colour modifier, the block descriptor and its push and pick code, the no-sea and block modifiers, and the instability constants (InstabilityData).

Not read in pass 2: the drawing of the sun and moon textures' own pixels (they are the texture files, see the asset task), the star-brightness and rain fade calls (engine calls, taken as given), the rest of the rainbow hue function after its first sector (the sector 0 to 4 values are read), and the code that enforces the first-3 rule for env instability (taken from planning/classic-bug-policy.md 16 and the symbol classes). Effects of env symbols (lightning, meteors, scorch, explosions, extra ticks) are outside this part and stay follow-ups.

Symbols already covered by other parts: weather (other2_a), biome symbols and controllers (biome_gen), dense ores and crystals (ore_gen), caves, dungeons (structure_gen).

## Shared rules

- Modifiers pass a value to the next symbol of the same kind through the age controller under the keys "phase", "angle", "wavelength", "gradient", "color", "sunset", "blocklist". Each modifier pops what it works on and pushes its own value. A modifier with no previous value uses its own starting value. No modifier is an error.
- Averaging for angle and phase: new = (own start + previous) / 2, after first adding the full cycle to the start when the previous value is at least start + half a cycle (so the average goes the short way round). Then a value at or past the cycle end is reduced by one cycle.
- Colour averaging (colour modifiers): each channel new = (previous + own) / 2. With no previous colour the own colour is pushed as is.
- Day fraction: time is world ticks. One day = 24000 ticks.

## Systems

### Modifiers (angle, phase, wavelength)
- mod_north: angle start 0. Pop angle; if none, push 0. Otherwise average (0 with wrap rule) with the previous angle; reduce past 360. Consumes angle.
- mod_south: angle start 180, same averaging, wrap at 360. Consumes angle.
- mod_west: angle start 270, same averaging, wrap at 360. Consumes angle.
- mod_noon: phase start 0.5, averaged with previous phase. Consumes phase.
- mod_rising: phase start 0.25; if previous is at least 0.75, add 1 before averaging; reduce to below 1 after. Consumes phase.
- mod_setting: phase start 0.75; wraps down past 0.25 (mirror of mod_rising; the exact threshold lines were not re-read in pass 2, pass 1 values stand). Consumes phase.
- mod_zero: wavelength start 0, averaged with previous wavelength (so it halves a previous period each time). Consumes wavelength.
- no_sea: pushes the block descriptor for air (block 0) with the usable tag SEA. Consumes nothing. Effect: the sea fill block the age would use is air.
- mod_color (eight colour modifiers: Red 1,0,0; Yellow 1,1,0; Green 0,1,0; Cyan 0,1,1; Blue 0,0,1; Magenta 1,0,1; Black 0,0,0; White 1,1,1): rarity 0.98. Averages the colour as above. Consumes color, pushes color.
- mod_gradient: pops gradient (or starts a new one) and wavelength as a factor (default 1.0); pushes the popped colour onto the gradient with interval factor × 12000 ticks; pushes gradient. Consumes gradient, wavelength, color. A missing colour adds nothing.
- mod_horizon_colour (sunset colour): pops gradient and sunset. If the gradient has no colours, it takes the popped colour. Appends the gradient's colours (with their intervals) to the sunset gradient (or a new one) and pushes that as sunset with weight 0. Consumes gradient, sunset, color.
- mod_block (one per block in the block list): pushes its own block descriptor (see Block descriptor below). Consumes nothing.

### Block descriptor (block list push and pick)
- A descriptor has: block id (short), metadata (byte), instability factor (int, default 0), and a set of usable tags: TERRAIN, SOLID, STRUCTURE, SEA, FLUID, and BLOCK (any; always true).
- Push: append the descriptor to the "blocklist" list; the list's dangling counter rises by 50.
- Pick by type: walk the list in order and take the first descriptor whose tag for the requested type is set (BLOCK always matches). Remove it, and lower the dangling counter by 50. If none matches, no block is returned.
- The mod-material modifier and no_sea both push through this. Pick order is first-pushed, first-matched.

### Celestial period (shared by sun, moon and stars)
- Inputs: period P (ticks, from the wavelength), angle, phase offset.
- Sun and moon: P = wavelength × 24000 ticks. Stars: P = wavelength × 240000 ticks.
- Random defaults (seeded from the age seed, drawn in this order when the value is missing): wavelength = 1.8 × r + 0.2 (r uniform 0 to 1); angle = r × 360; phase = r (uniform 0 to 1). When P = 0 and phase is missing, phase = r / 2 + 0.25.
- Stored angle = −angle (degrees, rotation about the vertical axis). Stored offset = phase − 0.5 (sun and moon); stars use offset 0.
- Position for a given world time t (ticks) and partial tick p (0 to 1): if P = 0, position = offset. Else i = t mod P (integer), f = (i + p) / P + offset; if f < 0 add 1; if f > 1 subtract 1; then smooth: s = 1 − (cos(π f) + 1) / 2; position = f + (s − f) / 3. The result is a fraction of a turn (0 to 1); the object's rotation about the horizontal axis is position × 360 degrees.

### Sun (sun_normal)
- Pops wavelength, angle, phase, sunset. Rarity 0.92, instability 0.
- Drawn as a flat square in the sky at height 100, half size 30 (60 wide), texture: the sun texture (full image). Colour white, alpha = 1 − rain fade. Rotation: angle about the vertical axis, then position × 360 about the horizontal axis.
- The sunset band is drawn with it (see Sunset and horizon below), alpha factor 1.0.

### Dark sun (sun_dark): no sun drawn, consumes nothing, rarity 0.73. Keeps the sunrise timing as pass 1 recorded it (no drawn body).

### Moon (moon_normal)
- Pops wavelength, angle, phase, sunset. Rarity 0.93, instability 0.
- Drawn as a flat square at height 100, half size 20 (40 wide). Texture: a 4 by 2 atlas of 8 phases. Phase index p = (t / P) mod 8 (integer division), with P from the wavelength (P = 0 gives index 0). Column = p mod 4, row = (p / 4) mod 2. UV: u from column/4 to (column+1)/4; v from row/2 to (row+1)/2. Same rotations and rain fade as the sun.
- Sunset band drawn only when a sunset gradient is present, with alpha factor 0.3.

### Dark moon (moon_dark): no moon, consumes nothing, rarity 0.78.

### Rainbow (rainbow)
- Pops angle (missing: random 0 to 360 from the seed). Stored angle = −angle. Rarity 0.73, instability 0. Consumes angle.
- Drawn as two arcs: rotate by the angle about the vertical axis, then 45 degrees about the horizontal axis; draw the arc; then rotate 180 about the horizontal axis and draw the arc again (a rainbow arc and its opposite).
- An arc: 50 strips, each 1.0 world unit apart across x. Strip k (0 to 49) spans x from k − 26 to k − 24 (two units wide, overlapping its neighbours). Its colour: hue = (k / 50) × 240 degrees; full saturation, value 200 of 255, alpha 0.5. The arc is a half circle of radius 100 in the plane through the view axis: for z from −100 to 100 in steps of 0.5, height y = sqrt(1 − (z/100)²) × 100. Each strip is a quad between z and z + 0.5 at those heights.
- Hue to colour: hue 0 is red, 60 yellow, 120 green, 180 cyan, 240 blue (the sector walk of the standard HSV conversion; the first five sectors were read). Rain fade is computed for the rainbow but not applied in its drawing, so it does not fade in rain. Keep that as read; a rain fade is a follow-up if the playtest asks for it.

### Stars (stars_normal)
- Pops wavelength, angle, gradient, color. If the gradient is missing, a new one; if it has no colour, it takes the popped colour; if still none, white (1,1,1). Rarity 0.95, instability 0.
- Period P = wavelength × 240000, offset 0 (see Celestial period). The field is drawn with the same rotations as the sun, and its brightness = engine star brightness × (1 − rain fade).
- Colour each frame = gradient colour at world time t (full colour, alpha = brightness).
- Star field from the seed: 1500 candidate directions; each is a random point in the cube −1..1 on each axis; keep it when its squared length is between 0.01 and 1 (about half survive, roughly 785 stars). Normalise, place at distance 100. Size r = 0.15 + 0.1 × random. A random roll angle orients the square. Each star is a quad of half size r.

### Dark stars (stars_dark): no stars, consumes nothing, rarity 0.64.

### End sky (stars_end_sky)
- Pops gradient, color. Default dark grey (0.156 each) if neither. Rarity 0.26. Pushes the sky background, sets horizon to 0, turns off horizon drawing and void drawing.
- Sky background: a cube of half size 100 around the player, six faces, texture: the tunnel texture tiled 16 times per face. Colour each frame = gradient colour at time t, packed as 0 to 255 per channel (truncated), drawn with depth writes off and normal alpha blend.

### Cloud colour (color_cloud)
- Pops gradient, color; default white. Rarity 1.0. Cloud colour = gradient colour at world time t (no other factor).

### Sky colour (color_sky and color_sky_night)
- Day sky (color_sky): pops gradient (or takes the popped colour), default white. Value = gradient(t) × alpha, where alpha = clamp(2 × cos(2π × c) + 0.5, 0, 1) and c is the day fraction the engine passes.
- Night sky (color_sky_night): same gradient, value = gradient(t) × (1 − alpha) with the same alpha. Default is the popped colour, then white.
- Several sky providers combine by folding: the first value is taken; each next value is averaged in per channel (new = (old + next) / 2), so the last provider weighs one half.

### Fog colour (color_fog)
- Pops gradient, color; default (0.7529412, 0.8470588, 1.0). Fog colour = gradient colour at world time t. Several providers fold as for sky.

### Sunset and horizon (used by sun and moon)
- Band: with c the day fraction, x = cos(2π c). The band is drawn where |x| ≤ 0.4. Let u = (x / 0.4) × 0.5 + 0.5 (0 to 1 across the band). Alpha a = (1 − (1 − sin(π u)) × 0.99)². Multiply by the factor (sun 1.0, moon 0.3).
- Colour: the sunset gradient (the object's own, else the age's sunset) gives colour = gradient(t) when it has colours. With no gradient, the default colour is R = 0.3 u + 0.7, G = 0.7 u² + 0.2, B = 0.2.
- Shape: a triangle fan centred at (0, 100, 0) with the band colour at alpha a; 17 rim points at angle θ = k × 2π / 16 (k 0 to 16), at x = 120 sin θ, y = 120 cos θ... the rim point is (120 sin θ, 120 cos θ, −40 × a × cos θ) with alpha 0 (the depth term is as read). Rotation: 90 degrees about the horizontal x axis; 180 about the depth axis when sin(2π c) < 0; then −angle about the depth axis.
- Grayscale option (engine setting): when on, red becomes 0.30 R + 0.59 G + 0.11 B, green 0.30 R + 0.70 G, blue 0.30 R + 0.70 B. This is an engine option, not a symbol rule.

### Environment (instability-driven effects)
- env_accel: instability cost +250 flat (symbol.accelerated). Rarity 0.35. Effect: extra random ticks on chunks.
- env_explosions: rarity 0.46; instability −25 for the first 3 of its kind, 0 after (−50 / 2). Effect: random small explosions.
- env_lightning: rarity 0.42; instability −25 for the first 3, 0 after (−75 / 3). Consumes gradient, color. With a gradient or colour, the bolts take that colour.
- env_meteor: rarity 0.07; instability −125 for the first 3, 0 after (−375 / 3).
- env_scorch: rarity 0.4; instability −75 for the first 3, 0 after (−150 / 2).

### Instability constants (InstabilityData, read)
- Symbol costs: accelerated 250; dense ores 600; charged (lightning) −25; meteors −125; explosion −25; scorched −75.
- Per-effect stability: blindness 250, confusion 75, crumble 250, decay black 500, decay blue/green/purple/red 300 each, decay white 750, enemy regeneration 75, erosion 100, explosion 50, fatigue 125, hunger 150, lightning 75, meteors 375, poison 150, scorched 150, slow 75, weakness 75, volcano 225.
- Per-effect minimum threshold (where the effect's instability counts): blindness 375, confusion 300, crumble 500, decay black 700, decay blue/green/purple/red 400 each, decay white 1000, erosion 300, explosion 300, hunger 150, meteors 525, poison 150, scorched 225, volcano 375. No minimum (null): enemy regeneration, fatigue, lightning, slow, weakness.
- Missing-part values: sun 25, moon 25, biome 25, controller 50. The extra values are ×4: sun 100, moon 100, biome 100, controller 200. Where these apply in the score was not read in this pass (the score code is in the instability providers part).

## Decisions
- Instability for env symbols keeps the original's rule: full value for the first 3 of the same symbol in an age, 0 after (planning/classic-bug-policy.md 16). env_accel is a flat +250.
- Symbol ids are the registry names in snake_case.
- A modifier with no prior value uses its own starting value; no modifier is an error.
- Gradient colours with a null colour add nothing; an empty gradient in use falls back to the default colour of its symbol (no crash).
- Sun, moon and stars use the same period function; the stars period is ten times longer.
- Rain fade on the rainbow is not applied (as read). Moon sunset band draws only with a gradient (as read).
- Modifiers and celestial symbols are not block or item contracts; they get no block contract tickets.

### other_b3

# mystcraft: other_b3 (age symbols: colour, horizon, terrain, lighting, lakes, structures, obelisks, tendrils, skylands)

Source: the 1.4.7 build (0.10.1.00), symbol classes under the generation symbols folder, the shared terrain base, the tendril cave generator, registrations in the symbol data initializer, poem words in the poem data table, rarity in the rarity data table. Instability providers are in other2_a and are not repeated here.

Vanilla classes (the lake shape, mineshaft, stronghold and nether fortress generators, and the block table) are not in the decompiled tree. Where a row says "vanilla", the behaviour is from the 1.4.7 vanilla code as recalled, not read here; it is marked so a coder can verify it. Block fields are given by their original name where the block identity is not resolved; the identities that are resolved are marked resolved.

Skipped (already written up): symbol_Ravines and symbol_Caves (structure_gen, caves and ravines), symbol_HugeTrees and symbol_StarFissure (ore_gen), symbol_GlowStoneCrystals (ore_gen, identifier CryFormGlow), and the weather symbols (other2_a). Not in this pass: ModifierHorizonColor, the star symbols (StarsDark, StarsNormal, StarsEndSky), the moon and sun symbols, and the biome controller symbols.

Rule for every row: "Rarity" is the value in the rarity data table; a symbol with no entry there is 1.0 (the default), marked "default". Instability cost is what the symbol adds to the age's instability when the age is built; 0 when it adds none. Consumes is the modifier or block slot the symbol pops from the modifiers before it (the symbol's own setup reads it first).

Block identities resolved in this pass: the sea block default is still water (resolved); obelisk block is obsidian (resolved); lake and lava lake blocks are still water and still lava (resolved from the populator registrations and the other planning notes). Not resolved: the terrain fill default (field amq.w), the bedrock field (amq.C, presumed bedrock), the tendril default filler (field amq.M), the obelisk base-exclusion block (field aV), and the carve-allowed set used by tendrils (three fields). Each is listed under Open items.

## Colour and horizon symbols

| symbol id | display name | what the player gets in the age | rarity | instability cost | poem words | consumes from the modifiers before it |
|---|---|---|---|---|---|---|
| color_fog | Fog Color | fog colour taken from a colour gradient; with no gradient, one colour; with neither, pale blue (0.75, 0.85, 1.0) | 0.98 | 0 | Image, Entropy, Weave, Explore | gradient (else one colour modifier) |
| color_sky | Sky Color | sky colour from a gradient; with neither a gradient nor a colour, white | 0.96 | 0 | Image, Celestial, Weave, Harmony | gradient (else one colour modifier) |
| color_sky_night | Night Sky Color | night sky colour; a colour modifier is used only when no gradient is given; with neither, white | 0.92 | 0 | Image, Celestial, Weave, Contradict | gradient, else one colour modifier |
| hide_horizon | Hide Horizon | horizon set to 0, horizon not drawn, void not drawn | 0.84 | 0 | Celestial, Inhibit, Image, Void | none |

Decisions:
- The fog and sky colour symbols take a gradient first and fall back to a single colour. Fog's fallback is pale blue, sky's and night sky's fallback is white; this is kept from the original.
- Night sky does not fall back to a colour when no gradient is given (only sets a colour when the gradient is empty); the original's behaviour is kept.

## Terrain generator symbols

Every terrain generator replaces the age's ground. Terrain and sea block slots are taken from the modifiers before it. The generators share one base: per 16x16 column, a 4-block-wide noise grid is interpolated to single blocks in 8-high and 4-wide steps; each block is solid where the noise is positive, else the sea block below sea level, else air; bedrock is written at the bottom where the layer is at or below a random 0 to 4 value (for generators that keep bedrock).

| symbol id | display name | what the player gets in the age | rarity | instability cost | poem words | consumes from the modifiers before it |
|---|---|---|---|---|---|---|
| terrain_gen_normal | Normal Terrain | noise terrain with overworld-style hills and sea; bedrock layer at the bottom | 0.93 | 100 per block taken (terrain block and sea block, each times the block's instability factor) | Terrain, Form, Tradition, Flow | TERRAIN block (optional), SEA block (optional) |
| terrain_gen_flat | Flat Terrain | flat terrain: bedrock, then fill, then sea up to sea level, then air | 0.64 | 100 per block taken (times the block's instability factor) | Terrain, Form, Inhibit, Motion | TERRAIN block (optional), SEA block (optional) |
| terrain_gen_nether | Nether Terrain (display name "Cave World") | noise terrain with a ceiling and floor near the top and bottom; cloud height 200, horizon 128, sea level 32 | 0.56 | 100 per block taken (times the block's instability factor) | Terrain, Form, Constraint, Entropy | TERRAIN block (optional), SEA block (optional) |
| terrain_gen_end | End Terrain (display name "End World") | noise terrain of the end type; horizon 0, sea level 49; sea block is air when absent | 0.73 | 100 per block taken (times the block's instability factor) | Terrain, Form, Ethereal, Flow | TERRAIN block (optional), SEA block (optional) |
| terrain_gen_void | Void Terrain | no terrain at all; cloud height 0, horizon 0, horizon and void not drawn | 0.73 | 0 | Terrain, Form, Infinite, Void | none |

There is no amplified terrain generator in this build: the only generators are the five rows above.

Flat terrain, exact layer rule (read): layer 0 is bedrock; layers 1 up to (average ground level minus 1) are the TERRAIN block (default fill, see Open items); layers from average ground level up to and including sea level are the SEA block; everything above is air. Average ground level and sea level come from the age controller (the controller's own defaults are not read in this pass).

Normal, nether and end terrain: the noise and the block choice are as in the shared base; the per-generator differences are:
- Normal: noise scales 684.412 horizontal and 684.412 vertical for the two main noises, 684.412/80 and 684.412/160 for the blend noise; biome-weighted height; the top 4 layers taper to -10 over 3 layers (so the ceiling is smooth, not stepped); bedrock on. Sea level is the controller's.
- Nether: scales 684.412 horizontal and 2053.236 vertical; the column has a cosine ripple of amplitude 2 over 3 full periods, minus a cubic penalty of 10 within 4 layers of the bottom; the top 4 layers taper to -10 over 3 layers; bedrock on; cloud height 200, horizon 128, sea level 32.
- End: horizontal scale 1368.824 and vertical scale 684.412 for the main noises; the column's base height is 100 minus 8 times the distance from the origin, capped at +80 and floored at -100; from layer height/2 - 2 upward the density ramps to -3000 over 64 layers (a hard ceiling); the bottom 8 layers ramp to -30; bedrock off; horizon 0, sea level 49; sea block air when absent.

Decisions:
- Instability of a taken block is its per-block value times the block's instability factor (the factor is read from the block, not fixed here). Terrain-block and sea-block costs are the original's 100 each.
- Absent SEA block: Normal, Flat and Nether keep their default sea block, which is water (resolved), and add no instability for it. End sets the sea block to air (resolved). This is kept as the original.
- Absent TERRAIN block: the default fill (field amq.w) is used; no instability is added.

## Lighting symbols

Each lighting symbol registers one lighting controller. The brightness table is indexed by block light level 0 to 15 and is built from one curve: with f1 = 1 - level/15, base(level) = (1 - f1) / (3 f1 + 1). Values of base at levels 0, 7, 15 are 0, 0.1795, 1.

| symbol id | display name | what the player gets in the age | rarity | instability cost | poem words | consumes from the modifiers before it |
|---|---|---|---|---|---|---|
| lighting_normal | Normal Lighting | the table is base(level); the light level passes through unchanged | 0.93 | 0 | Ethereal, Dynamic, Cycle, Balance | none |
| lighting_dark | Dark Lighting | table is base(level) / 2 (max 0.5); light level is halved (integer division) before the lookup | 0.81 | 0 | Ethereal, Void, Constraint, Inhibit | none |
| lighting_bright | Bright Lighting | table is 0.25 + 0.75 * base(level) (floor 0.25, max 1); light level becomes level + (15 - level) / 2 (integer) | 0.75 | 0 | Ethereal, Power, Infinite, Spur | none |

Worked values (table value at the level after the scale step): Dark at level 15 reads table[7] = 0.0897; Bright at level 0 reads table[7] = 0.3846 and at level 15 reads table[15] = 1.0. The order in which the engine applies the scale and the table is the engine's (not changed here).

## Land, lake and structure symbols

| symbol id | display name | what the player gets in the age | rarity | instability cost | poem words | consumes from the modifiers before it |
|---|---|---|---|---|---|---|
| lakes | Lakes | water lakes placed by a populator | default 1.0 | 0 | Nature, Flow, Static, Nurture | none |
| lava_lakes | Lava Lakes | lava lakes placed by a populator | default 1.0 | 0 | Nature, Flow, Static, Energy | none |
| obelisks | Obelisks | obsidian obelisks placed by a populator | default 1.0 | 0 (100 when more than 8 obelisk symbols count, as the modifier reads) | Civilization, Resilience, Static, Form | none |
| mineshafts | Mineshafts | vanilla mineshafts: carved by a terrain modifier, populated by a populator | default 1.0 | 0 (100 when the count is above 3) | Civilization, Machine, Motion, Tradition | none |
| strongholds | Strongholds | vanilla strongholds: carved by a terrain modifier, populated, located by a feature locator for the name "Stronghold" | default 1.0 | 0 (100 when the count is above 3) | Civilization, Wisdom, Future, Honor | none |
| nether_fort | Nether Fort (display name "Nether Fortress") | vanilla nether fortresses: carved by a terrain modifier, populated, located by a feature locator for "Nether Fortress" | default 1.0 | 0 (100 when the count is above 3) | Civilization, Machine, Power, Entropy | none |
| skylands | Skylands | floating land cut from whatever terrain is below; cloud height 42.5; horizon 0 | default 1.0 | 0 | Terrain, Transform, Void, Elevate | none |
| tendrils | Tendrils | cave tunnels cut through the ground; the cave filler is the STRUCTURE block's identity and metadata when given, else the default filler | default 1.0 | 10 times the structure block's instability factor, when a structure block is taken (100 when the symbol count is above 10) | Terrain, Transform, Growth, Flow | STRUCTURE block (optional) |

Lakes (read): each chunk runs one roll: 1 in 4 chances, and only when the populator's flag is false. The lake centre is at the chunk origin plus 8 plus a random 0 to 15 on each horizontal axis (so it can fall in the next chunk), and the height is a random 0 to 255. A water lake (block: water, still) is placed there with the vanilla lake shape (vanilla, recalled: a 16 by 8 by 16 box of 4 to 7 overlapping ellipsoids, filled with the liquid up to the box's middle and the ground around it kept; the shape is the vanilla one).

Lava lakes (read): one roll per chunk: 1 in 8, only when the flag is false. Same horizontal placement as lakes. Height = random(random(248) + 8), so most lakes are low and the top is near 255. The lava lake is placed only when the height is below sea level, or on a further 1 in 10 roll otherwise. The lake block is lava, still; the shape is the vanilla lake shape (vanilla, recalled, as above).

Obelisks (read): one roll per chunk: 1 in 128 chances. The obelisk's corner is at the chunk origin plus 8 plus random 0 to 15 on each horizontal axis. Its base height is the surface height at that column (the top non-air block). The base is searched downward from surface + 1: at each level a 4 by 4 pad of obsidian is laid; the search stops at the first level where all 16 blocks directly below the pad are supported (not air, not the excluded base block, not water or lava), or at level 0. The pillar is then a 2 by 2 column of obsidian, 12 high, starting at surface + 1, at the pad's centre (offset 1 to 2 on each axis). Obsidian is the obelisk block (resolved).

Mineshafts, strongholds, nether fortresses (vanilla, recalled; the generator classes are not in the tree): each is a vanilla structure started from the chunk. The terrain modifier carves the structure in the world for the chunk, and the populator places the pieces that start in the chunk.
- Mineshaft: vanilla 1 in 100 chance per chunk, plus the vanilla minimum distance from origin. The 26.4.1 equivalent is the vanilla mineshaft structure in the age's structure set `mineshafts` (random spread, about 1 per 250 chunks on average; verify against the 26.4.1 data pack).
- Stronghold: vanilla stronghold placement: 128 candidate points on 3 rings from the origin at 32-chunk spacing, with each ring holding one part of the set. The 26.4.1 equivalent is the `strongholds` concentric-rings placement: distance 32, count 128, spread 3 (verify).
- Nether fortress: vanilla nether bridge, placed in the nether region of the age. The 26.4.1 equivalent is the `fortresses` structure in the nether-complexes set: random spread, spacing 27, separation 4, using the salt value from the vanilla data (verify).
For a 26.4.1 coder: add these as structure-set entries in the age's dimension rather than writing a generator; the feature locator returns the nearest structure of the given name.

Skylands (read): a 7-octave noise field is sampled per column (horizontal scale 2 and 1 on the vertical axis, per the call's arguments). For each column the cut height is 76 plus the noise value (truncated to an integer). Every block at or above that height is removed (air), and every water block above layer 0 is removed, so only the cut-out land of the base terrain survives. The noise amplitude is not resolved as a numeric range in this pass (open item). The constant 0.03125 defined in the class is not used by the body (dead constant; do not port it).

Tendrils (read): each chunk runs the cave generator from the chunk: the number of tunnel starts is random(random(random(40) + 1) + 1), kept only with a 1 in 15 roll, else zero. A start is at the chunk's x and z (random 0 to 15 each), and at height random(random(120) + 8) (so most starts are below 64). With a 1 in 4 roll a large node is first carved (its radius starts at 1 to 7) and 1 to 4 more tunnels are added. Each tunnel is a walk of up to (range * 16 - 16) steps (range is the vanilla base value, 8, so up to 112 steps, minus a random part), each step advancing about 1 block along a random heading and pitch, with a radius of 1.5 to about 3.5 (larger with a 1 in 10 roll); each tunnel forks in two at a random step with a 1-in-6 chance of a flat walk. A block is carved when it lies inside the tunnel ellipsoid (vertical radius 0.7 of the horizontal one at the centre). Carving: with a non-air filler, every block in the ellipsoid becomes the filler (block and metadata); with air as filler, only three ground block types are removed. The default filler is the field amq.M with metadata 0 (identity unresolved, open item).

## Open items

- Block identities not resolved in this pass: the terrain fill default (field amq.w), the bedrock block (field amq.C, presumed bedrock by use), the tendril default filler (field amq.M), the obelisk base-exclusion block (field aV), and the three carve-allowed ground types for air-filled tendrils (fields amq.w, amq.y, amq.x). Coder: take the identities from the block table, not from these names.
- Vanilla lake shape, mineshaft, stronghold and nether fortress generators are vanilla code not in the tree: values above are recalled and marked "verify".
- Skylands noise amplitude is not resolved as a numeric range.
- Average ground level and sea level defaults come from the age controller (not read here).
- Lighting: the three controllers are read exactly; the engine's order of scale and table lookup is the engine's and is not changed.
- Rarity for the lighting symbols (0.93, 0.81, 0.75) is from the rarity table.

### structure_gen

# Mystcraft: structure generation (part: structure_gen)

Version: 0.10.1.00 (single archive, decompiled folder `assets/decompiled/mystcraft-uni-1.4.7-0.10.1.00/`). Newer and older versions are merged by the map pass.

### Small library (scattered feature)
Class: `world/gen/structure/ComponentScatteredFeatureSmallLibrary` (its build method is about 725 lines of block placements; the block ids used are the vanilla planks, stone brick, bookshelf, cobblestone, stairs and a few trim blocks), start `StructureScatteredFeatureStartMyst`, placed by `MapGenScatteredFeatureMyst`.
A 10x10x10 walled room, floor built at ground level (the average of the surface under its footprint, minimum with the world sea level). Footprint is rotated one of four ways at random. Walls and floors use wood planks, stone brick and cobblestone-style blocks; the interior holds bookshelf-style shelving.
Treasure (read in the build method, checked line by line):
- One chest at local (4, 1, 2) gets a treasure roll: the `mystcraftTreasure` table (see its section below) rolls between 4 and 8 items into it.
- Five lectern spots at fixed local positions: (6,2,2), (8,2,4), (8,2,5), (8,2,6), (6,2,8). Each lectern is placed only if its spot is inside the piece's box. Each placed lectern rolls a 60% chance (one float below 0.6); on success it rolls one item from the same table and rerolls until the lectern accepts it, so it always holds a Mystcraft page or book. The lectern faces from its spot toward the paired second spot.
Spawn spacing: a grid cell of 32 chunks-blocks, with a 8-block minimum gap between features, one per cell.
Key numbers: size 10 x 10 x 10, base y 64 (before ground snapping), `distance` config key sets the maximum spacing (range 9 to 32 default).

### Archivist house (village house)
Class: `world/gen/structure/ComponentVillageArchivistHouse`, registered as a village building by `villager/VillageCreationHandlerArchivistHouse`. Piece weight 20 (the weight is the first number of the village piece entry).
Per village, the most houses is a random number rolled when the village is created, between `i` and `i+1` where `i` is the village tier argument the village passes in (the tier source was not read in this part; so one or two houses, per the random roll, not strictly one).
A 9 x 12 x 7 house, two floors worth of stair-step roof, a plank-and-stone-brick shell, a writing desk (two desk halves, facing from the placement) and two lecterns with `mystcraftTreasure` books. The house levels itself to the average ground under its footprint, and gives up if the footprint is in water.

### Villager trades (archivist)
Class: `villager/VillagerArchivist`. Trades are added to the archivist profession's list each time a villager of that profession gets its trades, in this order:
1. One trade per registered age symbol whose rarity is above zero (added at startup, one provider per symbol; each sells that symbol's page). The provider's exact price was not read in this part.
2. Buy 1 emerald, sell 1 blank page.
3. Two chance-based trades for the paper item and the book item (80% chance each, through the vanilla villager helper; the helper was not read in this part).
4. Four enchanted-book trades. Each picks an enchantment uniformly from the full enchantment list, then a level L uniformly from that enchantment's minimum to maximum level (both ends included). The trade takes 1 plain book plus P emeralds and gives one enchanted book with that enchantment at level L. P = 2 + n + 3L, where n is a uniform integer from 0 to 4 + 10L (both ends included). So P is 5 to 19 for level 1, 8 to 32 for level 2, 11 to 45 for level 3.

### Village symbol
Class: `generation/symbols/symbol_Villages`. Age symbol that turns on village generation through the same archivist-house handler. Instability: 100 when the age already has more than three symbols, 0 otherwise.

### Caves and ravines (chunk generators)
Classes: `world/gen/MapGenCavesMyst` (226 lines) and `world/gen/MapGenRavineMyst` (200 lines), both on the shared `MapGenAdvanced` base (search radius 8 chunks, per-chunk seed from world seed and chunk coords).
- Caves: each chunk rolls a 1-in-15 chance of a cave system of up to 40 tunnels, with a rarer large cave node (1-in-4 of tunnels) that branches. Tunnels carve only stone, dirt and gravel and their own block (the age's filler block and meta). The carve never removes water or lava. Their floor is at most 128 blocks.
- Ravines: each chunk rolls a 1-in-50 chance; the ravine is a long curving cut, its width profile sampled from a 128-segment table, carving stone, dirt and grass down to the water line. A ravine that finds water in its footprint is skipped. Below y 10 the carved space is filled with one fluid block (the original's lava block), above it with the age's filler block.
- Both take the age's filler block id and metadata; the port reads them from the age's terrain settings.

### Mystcraft treasure table (`mystcraftTreasure`)
Used by the small library (chest and lecterns) and the archivist house (lecterns). Registered at startup with a roll count of 4 to 8 per fill. Entries (weight in brackets; each entry is one roll pick by weight):
- Plain book, 1 to 8 items [50].
- Plain paper, 1 to 32 items [50].
- Notebook with 3 to 8 random age-symbol pages inside [100]. Pages are drawn one at a time from the age-symbol list by the weighted selector (the selector was not read; assumed to use each symbol's weight).
- Notebook with 6 to 16 random age-symbol pages inside [40].
- One page per registered age symbol whose rarity is above zero: 1 page of that symbol, weight max(1, int(rarity x 100)). The rarity defaults to 1.0, so the weight is 100 unless the symbol sets its own.
A separate sub-table, `mystcraftTreasure` wrapped as one entry of weight 10, is also added to the dungeon chest, both desert and jungle pyramid chests, and the stronghold library chest. Those chests are not part of this part's structures; they only carry the wrapper.
Port rule: every book and page is the mod's own item, so the table lists only items the mod registers; the plain book and paper are the vanilla items the original uses.

### Decisions
- The lectern reroll loop in the original retries until a valid item comes; the table always has valid Mystcraft pages and books, so the port keeps the loop but caps it at 20 rerolls and then leaves the lectern empty (decided: avoids an endless loop, classic-bug-policy 16 spirit; not a listed quirk).
- The archivist house count per village follows the original's random roll, not a strict one-per-village rule.
<!-- parts:end -->
