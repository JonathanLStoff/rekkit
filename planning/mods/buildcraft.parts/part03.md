# buildrust part03: core items and builders (landmarks, filler, builder, architect, library, spring)

Source: Direwolf20 3.x client build (`buildrust/builders`, `buildrust/core`), obfuscated names kept. Java read in this pass: TileMarker, TilePathMarker (outline only), TileFiller, TileBuilder, TileArchitect, TileBlueprintLibrary (outline only), FillerRegistry, FillerFillPyramid, FillerFillAll, FillerFlattener, ContainerFiller, ContainerBuilder, ContainerTemplate, GuiFiller, GuiBuilder, BlockSpring, SpringPopulate (outline only), ItemWrench (outline only), BuildRustBuilders (imports only). Not read: see the last section.

## Systems

### Marker box (builders/TileMarker, TilePathMarker)
- `tryConnection` sets the three axis vectors (`setVect` for j = 0..2) so one marker points at its neighbours; `linkTo` joins two markers into one shared `Origin` (vectO plus three `TileWrapper` vects) and rebuilds the lasers and signals.
- `maxSize` = 64 caps the box. The box (xMin..xMax, yMin..yMax, zMin..zMax) is what filler and builder read through `IAreaProvider`.
- Two markers on the same origin cannot link again (`linkTo` refuses when both are set).

### Path chain (builders/TilePathMarker)
- Two `EntityLaser` links per path marker; `searchSize` = 64 for `findNearestAvailablePathMarker`; `getPath` returns the BlockIndex list of the chain.
- Builder `initialize` finds a TilePathMarker in its 3x3x3 neighbourhood, takes its path, clears those cells and creates path lasers (`createLasersForPath`).

### Filler patterns (builders/FillerRegistry, FillerPattern, Filler*)
- Six pattern classes in the package: FillerFillAll, FillerFillPyramid, FillerFillStairs, FillerFillWalls, FillerFlattener, FillerRemover. Each `iteratePattern(tile, box, stack)` places one block per call and returns true when the pattern is finished; `fill` places the stack, `empty` removes.
- FillerFillPyramid: layers from the marker's y towards the far side; each layer shrinks by one block per side (steps while `step <= xSize/2` and `zSize/2`).
- FillerRegistry: `addRecipe(pattern, Object[])` builds a `ShapedPatternRecipe` (width, height, ItemStack[] of the shape, a Character to item map). `findMatchingRecipe` matches the 3x3 grid. The pattern id = recipe count.
- The seventh pattern is not found in the package listing (open question).

### Filler machine (builders/TileFiller, ContainerFiller, GuiFiller)
- 36 slots: slots 0..8 are the 3x3 pattern grid, slots 9..35 the 27-slot storage. `doWork` takes the first stack from slot 9 upwards into the pattern.
- Power: `useEnergy(25, 25)` per block step; while stored >= 25 it calls itself again (several steps per tick when charged).
- `initialize` takes the nearest area provider (a marker), removes that marker, creates Stripes lasers and recomputes the recipe.
- GUI: 175 x 240, pattern symbol at (125, 34). Grid slots at (31 + j*18, 16 + k*18), storage at (8 + j*18, 85 + k*18), player rows at y 153 and 211.

### Builder machine (builders/TileBuilder, ContainerBuilder, GuiBuilder)
- 28 slots: slot 0 at (80, 27) is the blueprint or template input; slots 1..27 are three rows of nine at (8 + j*18, 72 + k*18); player rows at y 140 and 198.
- Power: `useEnergy(25, 25)` per `iterateBpt` step (one step per tick at most), only when `builderRobot` is null or ready to build and the blueprint is not done.
- Walks a `PathIterator` (inner class, TileBuilder:430-521) over the path, building each `BptBuilderBase` step.
- GUI: 176 x 225, a 7 x 4 advanced slot grid at (179 + j*18, 18 + i*18) for the 28 slots.

### Architect table (builders/TileArchitect, ContainerTemplate)
- Two slots: input at (55, 35), output at (114, 35). `initializeComputing` starts a computation only when the box is initialized, slot 0 holds an `ItemBptBase` and slot 1 is empty; `computingTime` counts up, and `getComputingProgressScaled` gives the bar.
- `createBpt` / `createBptTemplate` / `createBptBlueprint` build the output. Scan details: not read (open question).
- Player rows at y 84 and 142.

### Blueprint library (builders/TileBlueprintLibrary, ContainerBlueprintLibrary, GuiBlueprintLibrary)
- Four item slots (`stack[4]`, progressIn and progressOut for the in/out slots), pages of `LIBRARY_PAGE_SIZE` = 12 names (`currentNames[12]`).
- Commands: next (1), prev (2), lock/update (3), delete (4). `getNextPage` / `getPrevPage` walk the owner's blueprint index by name.
- GUI: `GuiBlueprintLibrary` extends `GuiBuildRust`; size and slot positions not read.

### Blueprint and template items (builders/ItemBptBase, ItemBptBluePrint, ItemBptTemplate)
- Abstract `ItemBptBase` with an abstract `b(int)`; `ItemBptTemplate` and `ItemBptBluePrint` each implement it (the values are not read). The template is what the architect writes, the blueprint is what the builder consumes.

### Eternal spring (core/BlockSpring, SpringPopulate)
- `BlockSpring(id)`: texture index 17, material `agi.e`, blast resistance 6000000 (`b(float)`), not a cube (`b(true)` call not decoded). Creative tab: BuildRust core.
- `updateTick` and `neighborChanged` both call `assertSpring`: if the block above is air (`world.c(x, y+1, z)`), it places block `amq.E` (a fluid block; which one is not confirmed) at y+1.
- `SpringPopulate.populate` (world gen event) calls `doPopulate` (21-47) and `boreToSurface` (49-61) to place springs in the world. Chance and depth not read.

### Wrench (core/ItemWrench)
- `ItemWrench` extends `ItemBuildRust`, implements `IToolWrench`: `canWrench(player, x, y, z)` (lines 11-13) and `wrenchUsed` (16-17) for the wear hook; `shouldPassSneakingClickToBlock` (19-21) lets sneak-click reach the block.
- Core item shared with rustpower_2 (part01 notes).

### Gears and chipsets (core, BuildRustSilicon)
- Gears (wooden, stone, iron, gold, diamond) and the five chipsets are plain items. Their recipes are in 7.1 of the spec; the chipset assembly recipes are in part05 (7.3). Classes not read in this pass.

## Blocks

### marker: Marker (builders/BlockMarker, TileMarker)
- Placed to set one corner of a box; links to neighbours through `tryConnection`. Maxsize 64. Signals drawn as lasers.

### path_marker: Path Marker (builders/BlockPathMarker, TilePathMarker)
- Extends BlockMarker and TileMarker; two links, search radius 64, lasers `EntityLaser[2]`.

### filler: Filler (builders/BlockFiller, TileFiller)
- 36 slots, 25 MJ per block step, GUI 175 x 240, pattern grid in slots 0..8.

### builder: Builder (builders/BlockBuilder, TileBuilder)
- 28 slots, 25 MJ per step, GUI 176 x 225, walks a path from a path marker.

### architect_table: Architect Table (builders/BlockArchitect, TileArchitect)
- Two slots (input, output); computes a template or blueprint from a marker box. Textures not read (BlockArchitect has its own top and side texture fields).

### blueprint_library: Blueprint Library (builders/BlockBlueprintLibrary, TileBlueprintLibrary)
- Four item slots, 12 names per page, next/prev/lock/delete.

### eternal_spring: Eternal Spring (core/BlockSpring)
- Blast resistance 6000000, places a fluid block above when there is air; spawns in world gen.

## Items

### wrench: Wrench (core/ItemWrench)
- Right-click to rotate; `canWrench`, `wrenchUsed`, sneak pass-through.

### wooden_gear, stone_gear, iron_gear, gold_gear, diamond_gear (core)
- Crafting items; recipes in spec 7.1; class not read.

### template (builders/ItemBptTemplate)
- Output of the architect's template mode; extends `ItemBptBase`.

### blueprint (builders/ItemBptBluePrint)
- Output of the architect's blueprint mode; consumed by the builder.

### redstone_chipset, iron_chipset, golden_chipset, diamond_chipset, pulsating_chipset (BuildRustSilicon)
- Plain items; classes not read. Recipes: part05 7.3 (energy per recipe).

## Features

### filler_patterns (builders/FillerRegistry, Filler*)
- Six pattern classes, registered by 3x3 shape recipes; the pattern id is the recipe index.

### blueprints (builders/ItemBptBase, TileArchitect, TileBlueprintLibrary, TileBuilder)
- Template and blueprint items, the architect that writes them, the library that stores them in pages, and the builder that runs them.

### fake_player (builder robot, TileBuilder.builderRobot)
- The builder places and breaks through an `EntityRobot` (`readyToBuild`); the fake-player path is core's, not read.

## Hazards and hooks
- Block entity tick (filler, builder, architect), power consumer (25 MJ per step; filler and builder), item menus (filler, builder, architect, library), world generation (eternal spring, SpringPopulate), chunk events not used here.
- Unbreakable spring (blast resistance 6000000): break handling is the engine's default.

## Not read (gaps)
- BptBuilderBase (location not confirmed in core/blueprints), TileBuilder.iterateBpt (142-209), PathIterator internals.
- TileArchitect.g (tick), createBpt body, TileBlueprintLibrary getNextPage/command bodies, ContainerBlueprintLibrary and GuiTemplate and GuiBlueprintLibrary sizes and slot positions.
- FillerFillStairs, FillerFillWalls, FillerRemover, FillerFillAll and FillerFlattener bodies (only FillerFillPyramid read).
- BuildRustBuilders initialize (the seven pattern registrations, recipe shapes); the seventh pattern.
- BlockMarker, BlockArchitect, BlockBuilder, BlockFiller, BlockBlueprintLibrary textures and creative tab.
- SpringPopulate chance and depth; `amq.E` fluid identity.
- Gears and chipsets classes; ItemBptBase.b meaning.
- Wrench canWrench body (only the signature range read); sneak handling.
