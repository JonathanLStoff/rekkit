# OpenBlocks: groups and order

OpenBlocks 1.6 (1.7.10, Agrarian Skies 2) needs only its library OpenModsLib, whose helpers are not ported: `rekkit_core`, `rekkit_hooks` and `mod_api` replace them. 379 Java files, 32,500 lines. Grouped from the registry (`OpenBlocks.java`) and from which class uses which.

Each group is one agent's ground: it owns `mods/openblocks/src/<group>/`, `mods/openblocks/hooks/src/<group>/` and its blocks' and items' content files. A group starts when every group it needs is closed. Groups of one wave share no file, so they can be worked side by side.

## Wave 0: ground, one agent

| Group | What | Classes |
|---|---|---|
| `base` | Crate, hooks crate, creative tab, one module per group already registered (so no group edits another's file), the crafting materials every later group uses in recipes | `MetasGeneric`, `MetasGenericUnstackable`, `Config` |

## Wave 1: needs `base` only

| Group | Blocks and items | Why together |
|---|---|---|
| `simple` | ladder (Jaded Ladder), ropeladder, path, scaffolding, sponge, spongeonastick, heal | No block entity worth the name, no screen |
| `transport` | elevator, elevator_rotating, fan | Moves the player; the elevator's rules and events are shared |
| `redstone` | bigbutton, target, beartrap, village_highlighter | Redstone or entity in, redstone out |
| `decor` | flag, sky (and inverted), donationStation, trophy | Shown things; trophies have a behaviour a mob |
| `gadgets` | slimalyzer, pedometer, devnull, tastyClay, wrench, infoBook, cursor, sonicglasses | Hand items without a block |
| `xp` | xpJuice, filledbucket, tank, xpdrain, xpshower | The fluid, and the tank that holds it: `machines` needs both |
| `world` | blockbreaker, blockPlacer, itemDropper, cannon and its flying item | A machine acting on the block or item in front of it |
| `paint` | paintcan, paintmixer, paintBrush, squeegee, canvas, canvasglass, stencil, drawingtable | All read or write a canvas's layers |
| `imaginary` | imaginary, the crayon and pencil, pencilGlasses, crayonGlasses, technicolorGlasses, seriousGlasses, epicEraser, 3 recipes | The glasses decide who sees and touches the blocks |
| `guide` | guide, builder_guide | One block entity extends the other |
| `glider` | hangglider | An entity ridden by its player; its variometer |
| `luggage` | luggage | A mob with an inventory, its AI and screen |
| `death` | grave, the inventory store, `/ob_inventory` | Death puts the inventory into the store and the grave |
| `sleep` | sleepingBag | Patches how a player sleeps: likely an engine question |

## Wave 2

| Group | Blocks and items | Needs |
|---|---|---|
| `machines` | vacuumhopper, xpbottler, autoanvil, autoenchantmenttable, sprinkler | `xp` (xpJuice, `LiquidXpUtils`); the vacuum hopper also `world` (leaves the cannon's flying items alone) |
| `maps` | emptyMap, heightMap, cartographer, projector, 2 map recipes | `base` (map controller, map memory, assistant's base); big, so after the wave 1 groups have settled the entity shapes |
| `crane` | craneControl, craneBackpack, the magnet entities, `MagnetWhitelists` | `luggage` and `glider` for the shape of an entity bound to a player |
| `enchant` | explosive, lastStand, flimFlam, the 17 pranks, `/flimflam`, `/luck` | `gadgets` (`LoreGenerator` and the brick live beside them) |
| `eye` | goldenEye and its recharge recipe | `crane` (`EntitySmoothMove`) |

## Wave 3

| Group | Blocks and items | Needs |
|---|---|---|
| `egg` | goldenegg, the mini me | `crane` (it lifts blocks by `MagnetWhitelists`) |

## Left out

ComputerCraft turtles and adapters (`integration`), the changelog pages and the NEI plug-in: other mods' interfaces. The donation station keeps its screen but opens no address.

## Watch for

- `sleep`, `crane`, `glider` and `imaginary` may meet something the engine cannot do. Ask it first (`make hook-find`), file the gap, and go on with the rest.
- `guide`, `canvas` and `imaginary` draw what no block model can: look at `BlockEntityDrawContext` before writing them.

## Rules for every part's tickets

- **Names:** a vanilla field or method shown by code is looked up in `planning/mods/openblocks.names.md` (grep the code). Never call it by a guess.
- **Three kinds of ticket per block or item**, keys `<group>-<name>-...`: its two contract tickets (test-smith, step 2; one ticket may hold up to three small names, the same names in both), its data ticket `<group>-<name>-content` (content-author, step 3), its code ticket `<group>-<name>` (step 3). A plain item with no behaviour has no code ticket; up to six of them share one data ticket.
- **Order:** a data ticket is `after` `base-scaffold`, `base-content` and the two contract tickets; a code ticket is `after` its data ticket; then whatever it truly needs (`xp-juice`, another block of the group).
- **A data ticket's files:** the block or item file, blockstate, models, item model, loot table and its recipes, under `mods/openblocks/content/`. More than six files: say so with `*` for one name's own files.
- **Shared files belong to `base` alone:** `en_us.json`, the creative tab, the tag files under `data/minecraft/tags` (tools, swords, climbable ...), `mods/openblocks/asset-map.json` with every texture and sound. A part lists what it needs of these under a heading `## For base` in its outline (display name, tab place, tool and level, texture and sound files of the jar) and never puts them in a ticket's `files`.
- **Read the condition, not the shape of the code:** write from which cell a box starts, which call reschedules, which side (server or client) does it, and what happens at the limit.

## Decisions (conductor, 2026-12-29)

1. Each crafting material is an id of its own (`openblocks:gliderwing`, `beam`, `crane_engine`, `crane_magnet`, `line`, `map_controller`, `map_memory`, `assistant_base`, `unprepared_stencil`, `sketching_pencil`, `pointer`), not one item with metadata. `cursor` (the metadata) and `miracle_magnet` are left out.
2. The OpenBlocks API for other mods is not ported. No id dispatch for screens and no shared "block base": each group opens its own screens, as the engine does it.
3. A setting that is a formula (`trophyDropChanceFormula`, `lastStandEnchantmentFormula`): the default formula is written as Rust. Reading another formula is a follow-up, not part of the port's first version.
4. Limits that only stop a freeze: the elevator looks at most the world's height; the cursor's distance keeps its default 64 and is cut at 128.
5. `spongeStickRange` gets a key of its own.
6. A coloured block (elevator, canvas ...) keeps its colour as block state or item component, one id; the item list shows every colour the original shows.
7. The pointer's stored point is never cleared, as in the original.
8. Display names are the original's own (`assets/openblocks/lang/en_US.lang` in the jar); `base-content` copies them. No name is made up.
9. The rope ladder's column and its chain break stop where the original's do, one cell above the world's lowest cell (`y > min_y` for the original's `y > 0`). The world's height is the only depth bound; no other cap.
10. The target's strength is neither saved nor sent (the Java does neither); only its enabled state and rotation are. "Bluewire" in its outline means any redstone component beside it. A non-arrow projectile was only ever Flan's Mod's bullet: left out.
11. `/dev/null` takes the whole picked-up stack whenever a matching one is held and destroys what does not fit, as `ItemDevNull#onItemPickUp` does.
12. The big button tells its neighbours on press and on release: `SyncMap#sync` calls `onSync` on the server too, which notifies the button's own cell and the cell it hangs on. The time left of a press is saved with the pressed flag, so that a reloaded button is released (the original would stay pressed: a stall, fixed).
13. `OpenBlock` sets hardness 1.0 and stone sound for every block that sets none itself (path, target's own is 0.3, the button).
14. Scaffolding ticks at random only: nothing in the original schedules a tick for it.
15. The bear trap's 15 ticks count from the moment its block entity exists (placed or loaded), not from its last opening: only the client resets the counter. A mob still standing in a trap opened by hand is caught again at once, as in the original.
16. Names of block-state properties (`facing`, `axis`, `turn`, `color`, flags) and what each direction means: `planning/mods/openblocks.steps.md`, "Block states". Contracts, blockstate files and code all use them.
17. The village highlighter gives 15 while it stands in a village. The game no longer counts a village's doors and villagers together, so the original's "can still breed" has nothing to read: the port's one difference, kept.
18. No cap on the fan's push: at most `fanForce` a tick, falling off with distance, as in the original. Texts that ask for a cap (tickets `fan-push`, `fan-cone`) are out of date.
19. An item whose kind is its damage in the original (stencil pattern, flag and elevator colour, map number) keeps that number as the first float of `custom_model_data`: `openblocks:stencil[custom_model_data={floats:[1.0f]}]`. Not in `damage`: the engine lets no mod write a damage above 0 on an item without durability (`StackWriteError::DamageExceeded`; changed on 2026-12-30), so pick block, the drawing table and the cartographer could not make such a stack. Number 0 is the item's default component, so a plain item and one with 0 written stack together. Item models choose with `minecraft:range_dispatch` on `minecraft:custom_model_data`, index 0. One helper reads and writes it: `hooks/src/base/kind.rs`. What the original keeps in the item's tag stays in `custom_data` under its own names. Real wear (golden eye, epic eraser, brush, sponge on a stick) stays in `damage`.

## Screens

Only the projector (`textures/gui/projector.png`) and the info book (`textures/gui/bookimage.png`) have a screen texture in the jar. Every other screen (`BaseGuiContainer`) is a panel of its own size drawn from OpenModsLib's sheet `assets/openmodslib/textures/gui/components.png` (in `OpenModsLib-1.7.10-0.10.1.jar`): `BoxRenderer(0, 5)` for the corners, edges and fill, `GuiComponentPanel.normalSlot` (u 0, v 20, 18 by 18, one pixel up and left of the slot) under each slot, player slots included. The third constructor value (`openblocks.gui.<name>`) is the title's lang key, not a texture. The info book's pages also use the library's `textures/gui/book.png`.

## How a part is written

1. Read this file's rules and decisions, and the last two sections of `openblocks.names.md`; grep that file for each `field_...` or `func_...` code. Look at `openblocks.parts/simple.md`, `simple.features.json` and `openblocks.tickets/simple.json` once, as the shapes to follow.
2. Your Java files are listed in `target/fleet/parts/openblocks/<group>.txt`; the library's Java is in `assets/decompiled/OpenModsLib-1.7.10-0.10.1` under D:/Programming/rekkit. Recipes: Config.java, by `make java-find`. Settings and their defaults: the table in `openblocks.parts/base.md`; also its heading "For the other groups".
3. Write the outline after the first block and add to it piece by piece: shape and faces, slots, every number, which side does it, what redstone does, sounds and particles, what is saved, recipe, settings.
4. For each engine feature name the hook (`make hook-find`), after the list "Engine features already found". Three wordings before a gap is reported.
5. The first agent writes the outline and the features file; when it has used 350k tokens by then, it reports partial and a fresh agent writes the tickets.
6. `make fleet-tickets MOD=openblocks CHECK=1` has no problem in your lines.
