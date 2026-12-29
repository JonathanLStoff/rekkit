# OpenBlocks: group `guide` (part guide)

Two blocks, one block entity each, one item class, one shape system, two renderers. `builder_guide` extends `guide`. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack); OpenModsLib 1.7.10-0.10.1 for `Orientation`, `RotationHelper`, the shape generators (`openmods.shapes`, `openmods.geometry.GeometryUtils`). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. Registry in `OpenBlocks.java` 457-460: `guide` with `TileEntityGuide`, `builder_guide` with `TileEntityBuilderGuide` (texture name `guide`). Vanilla names: none used here.

The features of this group are in `openblocks.parts/guide.features.json`. Items: both blocks use `ItemGuide` as their block item (`ItemOpenBlock`, the tooltip reads the stored values).

Not checked in this part (see Open questions): the item stack size, the creative tab name, the display-name lines of `en_US.lang`, the exact axis mapping of the builder's orbit, the turn direction table of the rotation buttons.

## Shared shape and click rules (both blocks)

### guide
- Class `BlockGuide` (extends `OpenBlock`, implements `ISelectionAware`). Registry name `guide`. Tile entity `TileEntityGuide`. Block item `ItemGuide`.
- Material rock. Not opaque (`func_149662_c` false), renders as a normal cube (`func_149686_d` true), render id 1. Light level 0.6 (`setLightLevel`). Hardness and step sound: `OpenBlock` defaults (hardness 1.0, stone), not overridden here.
- Rotation: `THREE_FOUR_DIRECTIONS`, 12 valid orientations (`BlockRotationMode`). Placement on a surface (`SURFACE`). The orientation is the block's own state (not the vanilla facing).
- Centre icon (`getCenterIconName`): `guide_center_normal`.
- Textures (`func_149651_a` registers them): `openblocks:guide` (the marker texture, drawn by the shape renderer), `guide_top_new` (UP and DOWN faces), `guide_side_new` (north, south, east and west faces), `guide_center_normal` (the centre cube).
- Selection box (`func_149633_g`): the whole block cell, drawn as the selection of a clicked button (`onSelected`, client only). No selection when the buttons are inactive.
- No tick (`func_149734_b` is the display tick only): smoke and flame particles at the block's y + 0.7.
- Recipe: see Recipes.

### builder_guide
- Class `BlockBuilderGuide` (extends `BlockGuide`, 36 lines). Registry name `builder_guide`. Tile entity `TileEntityBuilderGuide`. Block item `ItemGuide`.
- Everything from `guide` above, except: centre icon `guide_center_ender`; texture set keeps `guide` as its texture name (`getCenterIconName`/`textureName guide`).
- Buttons are inactive while the held item is an `ItemBlock` (`areButtonsActive`): a player holding a block can click the guide to place it, not to change the shape.
- Display ticks: smoke at y + 0.8 and a cyan flame (colour 0, 1, 1) at y + 0.7.

### Click areas (both blocks, `BlockGuide#createNSWESide`, `#createTopBottomSide`, `#addButton`)
Texture coordinates in 1/16 units as (left, top, width, height); each side's box is 16 units wide, a button's hit box is inset by 1/16 (the overbox) and is 0.01 deep on each side of the face (`SELECTION_BOX_DEPTH`).
- North, south, east and west faces (their texture is rotated for each face):
  - top strip: (4, 1, 3, 3) decrement the POS_Y half axis; (9, 1, 3, 3) increment POS_Y; (6, 4, 4, 2) copy: NEG_Y takes POS_Y's value.
  - right: (12, 4, 3, 3) decrement the half axis on that side; (12, 9, 3, 3) increment; (10, 6, 2, 4) copy.
  - bottom: (9, 12, 3, 3) decrement NEG_Y; (4, 12, 3, 3) increment NEG_Y; (6, 10, 4, 2) copy: POS_Y takes NEG_Y's value.
  - left: (1, 9, 3, 3) decrement; (1, 4, 3, 3) increment; (4, 6, 2, 4) copy.
  - A copy sets the opposite half axis to this one (`createHalfAxisCopier`, copies the value, negated for the other half).
- Up and down faces (`createTopBottomSide`):
  - (1, 3, 4, 11): rotate around NEG_Y (`createRotationManipulator`, which calls `RotationHelper.rotateAroundAxis`).
  - (11, 3, 4, 11): rotate around POS_Y.
  - (5, 2, 6, 3): increment the mode (next shape); (5, 8, 6, 3): decrement the mode.
- A rotation whose new orientation is not valid for the mode is refused and logged; nothing changes (`RotationHelper.rotateAroundAxis`). The turn direction (which way the button turns the block) comes from the library's `Orientation.rotateAround` table: not transcribed here (open question 1).
- Hit test (`findClickBox`, the click handler `func_149727_a`): the clicked point is mapped to the block's local space through the block's orientation (`BlockSpaceTransform`). A click on a button runs its manipulator and returns its result (the server decides). Otherwise, when the held stack is not empty, `onItemUse` gives the colour (see the block entity). The click always returns true to the server.
- Dimension change (`incrementHalfAxis`, `decrementHalfAxis`): see the block entity: each change regenerates the shape and sends chat lines.

## Block entity (both blocks)

### TileEntityGuide (460 lines)
- Six sizes, one per side: `negX`, `negY`, `negZ`, `posX`, `posY`, `posZ`. Each a `SyncableVarInt` default 8.
- `mode`: a `SyncableEnum` of the shape (default `Sphere`, see Shapes).
- `colour`: a `SyncableInt`, default 16777215 (white). Stored as `colour & 0xFFFFFF`.
- `active`: a `SyncableBoolean`, default false (the redstone state, see Redstone).
- Saved and dropped (`@StoreOnDrop`): names `PosX`, `PosY`, `PosZ`, `NegX`, `NegY`, `NegZ`, `Mode`, `Color`. Breaking the block puts these into the dropped item's stored values (`ItemGuide` reads them back: the tooltip shows the box and colour). The shape itself is not stored: it is made again from the sizes and mode (see Regenerating the shape).
- Half axes: each value is a half axis. The box runs x from -negX to +posX, y from -negY to +posY, z from -negZ to +posZ, both ends included.
- Limit (new, rule 2): a half axis goes from 0 to `guide.maxHalfAxis` (setting, default 64, allowed 1 to 128). An increment at the cap does nothing and sends no message. A loaded or placed item's value above the cap is cut to it. The original has no upper cap (`incrementHalfAxis` modifies by 1 with no check): a huge box froze the server and the client when the shape was made.
- `decrementHalfAxis` stops at 0 (only when the value is above 0).
- Each size or mode change: recreate the shape, sync to clients, then chat: `openblocks.misc.change_box_size` with the six values (negX .. posZ), then `openblocks.misc.total_blocks` with the shape's cell count. A mode change sends `openblocks.misc.change_mode` (the localised shape name) and then the total.
- `setSize` (scripts): each value must be above 0 in the original (Preconditions). Port: each value is checked against its own axis (0 is allowed, as the click lets it reach 0). Original bug: the PosY and PosZ messages check negY and negZ (a typo). Port: each message names its own axis.
- Colour (`onItemUse` with a held stack): the stack is turned to a colour through the ore names of the dyes (`ColorUtils.stackToColor`: a random one when the stack gives several). The colour is set and synced. A held stack that gives no colour changes nothing. The 16 colours are the table in `openblocks.names.md` (`colour_table`).
- Animation: a sync change of any size or the mode sets `timeSinceChange` to 0 (`onSync`). On each client tick it adds 0.1 until it reaches 1.0 (10 ticks). The renderer draws the new shape at scale t and the previous one at scale 1 - t; the previous shape is deleted after its drawing.
- Render distance (`getMaxRenderDistanceSquared`): `guideRenderRangeSq`, default 65536.0 (256 blocks).
- Client only: the shape draws in the translucent pass, and only when `shouldRender` (see Redstone).

### Regenerating the shape (both blocks; once per change on each side, never per frame)
- `generateShape` calls the mode's generator with (-negX, -negY, -negZ, posX, posY, posZ), collects the unique coordinates (`canAddCoord` filter), sorts them with `COORD_COMPARATOR` (y ascending, then atan2(z, x) ascending, then radius squared descending, then x ascending, then z ascending), and rotates each one by the block's orientation (`transformX`, `transformY`, `transformZ`).
- `recreateShape` runs it on each change and when the block entity loads from its save.
- The shape is a list of cells relative to the block. Its size is the number of cells (used in the chat line).

### Redstone (`TileEntityGuide`, `updateRedstone`)
- Runs on block placement and on each neighbour change, and only when `guideRedstone != 0`. `active` = the block is powered by the world (the exact world read: open question 6).
- `shouldRender` = (guideRedstone == 0) OR ((guideRedstone < 0) XOR active). Default `guideRedstone` 1: the shape shows only while powered. 0: always shows. Below 0: shows only while not powered.
- Port decision (conductor): `guideRedstone` 0 keeps the original: the guide always shows; the builder guide places only while powered, and with 0 the powered flag is never set, so it never places. Below 0 the shape shows without power, and the builder still places with power. The setting's comment says so.

### Colour and drops
- The colour is the only thing a dye changes. Clicking with a dye on any face of the guide (not on a button) sets its colour (see Click areas).
- A dropped guide keeps its sizes, mode and colour in its item's stored values; placing that item restores them (the set-placed-by step reads the stored values).

### TileEntityBuilderGuide (107 lines)
- Its shape is the same generator output, with one change: `canAddCoord` leaves out the 3x3x3 centre (it keeps only cells where max(|x|, |y|, |z|) > 1), so the builder never places on its own block or the cells next to it.
- Placing runs only while `active` (powered). It needs a held `ItemBlock`.
- Creative mode (`player.capabilities.isCreativeMode`) AND an obsidian block directly above the guide (y + 1): every shape cell is set to the held block with its metadata (flag 3, no cost, no item used). Port: unloaded cells are skipped (the loaded-chunk rule); the original's creative path is not checked for that (open question 5). Existing blocks in the shape are replaced (kept as the original does it; open question 8).
- Survival: the shape cells are walked in sorted order. The first cell that is loaded and is air gets the held block through the player's normal click on that cell (`tryUseItemOnBlock`: vanilla placement, costs one item, the vanilla reach applies, no range check beyond the loaded-chunk check). It places one block and returns.
- After the placement the server sends a particle trigger to clients (`trigger(x, y, z, "blockdust_<blockid>_<meta>")`): a line from the guide to the cell, and per cell 5 portal particles and 5 particles of the placed block's dust, each jittered by 0.3 on each axis.
- No item is lost or doubled: survival costs exactly the one item the placement uses; creative costs none.

### Builder renderer (`TileEntityBuilderGuideRenderer`, the one under `client/renderer/tileentity/guide/`)
- Pass 0 (always drawn): three cubes, side 0.06 (half 0.03), orbit radius 0.4, colour RGB (6, 35, 32), no texture, no lighting. Each cube is put at (theta, phi) with theta = 360 * sin(a * time + b) and phi = 360 * sin(c * time + d), time = ticks + partial tick:
  - cube 1: a = 0.0413, b = 0.5423 (theta); c = 0.0765, d = 0.4241 (phi);
  - cube 2: a = 0.0543, b = 0.1295 (theta); c = 0.0914, d = 0.6532 (phi);
  - cube 3: a = 0.0624, b = 0.6243 (theta); c = 0.0351, d = 0.7635 (phi).
- The axis mapping from (theta, phi) to x, y, z and the centre of the orbit: not checked (the renderer's own method, open question 3).
- Pass 1: the shape renderer (below).
- The old `openblocks.client.renderer.tileentity.TileEntityGuideRenderer` and `TileEntityBuilderGuideRenderer` are not registered (leftovers): not ported.

### Shape renderer (both blocks; `GuideRendererSelector`)
- One path only (conductor): the batched/instanced one. `useAdvancedRenderer` is left out (no meaning in the port). The original's legacy path is the same drawing made of one display list per cell.
- Marker: a box 0.05 .. 0.95 on each axis (`renderBlocks.func_147782_a`) drawn with the six faces of the guide block using the marker texture `openblocks:guide`, light value 200 (full bright), at the cell (x + 0.5, y, z + 0.5) block offset -0.5, 0, -0.5 for each cell.
- Colour: the block's colour times the marker texture (`uColor` from the colour bytes / 255).
- Scale: the new shape at t, the previous at 1 - t (see Animation).
- Blend: additive in the original (GL blend 770 / 1, lighting off). The port's world quads are alpha-blended (open question 4).
- Drawn in the translucent pass only while `shouldRender` is true (see Redstone).

### BlockGuideRenderer (block model)
- A 3D model of the base cube with a centre cube 0.375 .. 0.625 on each axis carrying the centre icon (`guide_center_normal` for `guide`, `guide_center_ender` for `builder_guide`). In the inventory: the centre cube and the base with no bounds.
- Wrapped in `RotatedBlockRenderer` (the orientation turns the model): how the port turns the model is not checked (open question 11).

### ItemGuide (both blocks' block item)
- Class `ItemGuide` extends `ItemOpenBlock(block)`. Tooltip (`func_77624_a`): if the stored values have all six sizes, the line `openblocks.misc.box` with negX .. negZ and posX .. posZ; else the width and height lines from the stored values. Then the depth line, the colour line and the mode's name.
- Stack size and icon: not checked (open question 2).

## Shapes (`GuideShape`, 11 values; ordinal = the mode value)

Each generator takes the box (-negX, -negY, -negZ) .. (posX, posY, posZ), both ends included.

- `Sphere` (`ShapeSphereGenerator`): the ellipsoid shell over all octants. Centre (min + max) / 2, radii (max - min) / 2, plus 1 and skip-middle on an odd difference (`GeometryUtils` 49-129).
- `Cylinder` (`ShapeCylinderGenerator`): the ellipse shell in x and z over all quadrants, from y min to y max.
- `Cuboid` (`ShapeCuboidGenerator`, `Elements.EDGES`): the 8 corners and the 12 edges of the box. No walls.
- `FullCuboid` (`Elements.WALLS`): corners, edges and the 6 walls of the box.
- `Dome` (sphere, `Octant.SOUTH`): the half of the sphere with z >= 0.
- `Triangle`, `Pentagon`, `Hexagon`, `Octagon` (`ShapeEquilateral2dGenerator` with 3, 5, 6 and 8 sides): a regular polygon outline in x and z, extruded over y. Vertices round(mid + r cos, mid + r sin). Symmetry by side count: TwoFold, FourFold or EightFold (sides mod 4, mod 2); angle limit PI, PI / 2 or PI / 4; mirrored last point (`ShapeEquilateral2dGenerator` 9-175).
- `Axes` (`ShapeAxesGenerator`): the three axis lines through (0, 0, 0) across the box (`makeLine`).
- `Planes` (`ShapePlanesGenerator`): the three planes x = 0, y = 0 and z = 0 through the box (`makePlane`).
- Line and ellipse rules (`GeometryUtils` 131-189 and 236-260, `ShapeCuboidGenerator` 25-63): used by the above.

Cell counts and the symmetry (mirror in each axis) are the unit-test checks of the generator tickets; the numbers are not given here.

## Hooks and host calls (`make hook-find`)

| Need | Hook or host call | Blocks |
|---|---|---|
| Click on a button or with a dye | `use_without_item` (empty hand), `use_item_on_block` (held item, server decides) | guide, builder_guide |
| Placement orientation from the surface (12 orientations) | `state_for_placement` (block part); the orientation is the block's own state, written with the game handle | guide, builder_guide |
| Neighbour change (redstone) | `neighbor_changed` (block part, server); power read: `level_direct_signal_to` or `level_has_neighbor_signal` (open question 6) | guide, builder_guide |
| Block entity tick (server) | `block_entity_tick`, `block_entity_ticks` (block_entity part) | builder_guide (placement; trigger not checked, open question 3) |
| Client tick (animation) | `block_entity_client_tick`, `block_entity_client_ticks` (set true) | guide, builder_guide |
| Display particles | `block_animate_tick` (client) | guide, builder_guide |
| Draw the shape and the builder's cubes | `block_entity_submit` (with `BlockEntityDrawContext`) for the cubes; `render_level_stage` with `WorldDrawContext`, `quads` (alpha-blended, no additive: open question 4) for the shape | guide, builder_guide |
| Render distance 256 blocks | `block_entity_view_distance` (client) | guide, builder_guide |
| Selection of a clicked button | `block_highlight` (client; the box drawn as the selection, the add-only form not checked) | guide, builder_guide |
| Stored values on the dropped item and the tooltip | `custom_data`, `set_custom_data` (bridge); tooltip `tooltip` (item part) | guide, builder_guide |
| Creative placement | `player_is_creative` (host) | builder_guide |
| Survival placement by the player's click | `level_use_item_on_block` (host, the player's normal use on the cell) | builder_guide |
| Placement particles | a particle send from the server to the clients (name not checked) | builder_guide |
| Dye colours | colour table (`colour_table`); item tags `c:dyes/<colour>` | guide, builder_guide |
| Loaded-chunk check of a cell | not checked (the game handle's cell read) | builder_guide |

Nothing else is needed from the engine; the shape and the renderers are the mod's own code.

## Recipes (port terms)

| Output | Config.java | Inputs |
|---|---|---|
| guide x1 | 386-398 | shaped `grg / gtg / grg`: g = `c:glass_blocks` (`blockGlass`), t = `minecraft:torch`, r = `c:dusts/redstone` (`dustRedstone`) |
| builder_guide x1 | 386-398 | shaped `grg / ete / grg`: g, r as above, e = `minecraft:ender_pearl` |

Result count: not checked. Both shaped, so a glass block matches by its tag (any colour of glass if the tag holds more than one).

## Hazards

- Unbounded sizes (rule 2): the original's `incrementHalfAxis` has no cap, and a big box froze the server and the client when the shape was made. Port: `guide.maxHalfAxis` (default 64, allowed 1 to 128); an increment at the cap does nothing; a stored value above the cap is cut to it.
- Typo in `setSize`: the PosY and PosZ checks test negY and negZ. Port: each value is checked against its own axis.
- Builder with `guideRedstone` 0 never places (the original's rule, kept): the setting's comment says so.
- Placement loops over the shape for each placement: the shape is made once per change, and its cell count is bounded by the cap; the placement walks the sorted list and stops after one block (survival) or runs once (creative).
- Creative placement replaces every shape cell, existing blocks included (the original's rule, kept; open question 8).
- The shape is regenerated on each side from the stored values; a sync resets the animation only (no particle or chat storm beyond one line per change).
- No item is duplicated: survival uses one item per block placed; the drop keeps the values but the item is the only copy (the block entity is not kept).

## Settings (Config.java)

| Key (category, name) | Default | Live | Used by |
|---|---|---|---|
| guide, guideRedstone (`guide/redstoneSensitivity`) | 1 | yes | guide, builder_guide. Comment: 0 = always shows, builder never places; below 0 = shows while unpowered and builder places while powered; above 0 = shows and places while powered |
| guide, guideRenderRangeSq (`guide/renderDistanceSq`) | 65536.0 | yes | guide, builder_guide (render distance 256 blocks) |
| guide, maxHalfAxis (new; port only) | 64 (allowed 1 to 128) | yes | guide, builder_guide (the cap on each half axis) |
| guide, useAdvancedRenderer (`guide/useAdvancedRenderer`) | true | left out | no meaning in the port (one drawing path) |

## For base

Shared files that base owns (the data tickets do not edit them):
- `en_us.json` display names: `guide` "Guide", `builder_guide` "Builder Guide" (names as the features file has them; the lang value is not checked here; base copies the original's lang line).
- Creative tab: both blocks in the OpenBlocks tab as the other OpenBlocks blocks are (tab placement not checked).
- `mods/openblocks/asset-map.json`: `openblocks:guide` (marker), `guide_top_new` (UP and DOWN faces), `guide_side_new` (north, south, east and west faces), `guide_center_normal` (the centre cube of `guide`), `guide_center_ender` (the centre cube of `builder_guide`). Sounds: none found in the classes of this part (not checked for the blocks' own sounds).
- Config: the `guide` rows of the settings table above, including the new `guide.maxHalfAxis` row, in base's Config.
- No tag files: the blocks have no harvest tool in the Java (not checked for the default `OpenBlock` tool).

## Open questions

1. Turn direction of the rotation buttons: the library's `Orientation.rotateAround` table (`openmods/geometry/Orientation.java`) decides which way each button turns the block. Not transcribed here; the code ticket for the controls reads it.
2. Item stack size of `ItemGuide` (inherits `ItemOpenBlock`): not checked.
3. When the builder's placement runs (every server tick while powered, or on a rising edge) and the orbit's axis mapping and centre: not checked in `TileEntityBuilderGuide` and `TileEntityBuilderGuideRenderer`; the tickets read them.
4. Additive blend for the shape: the original blends additively (GL 770 / 1). The engine's world quads are alpha-blended (`quads`), and `make hook-find TEXT=additive` finds nothing. Port: alpha-blended with the colour; a horizon follow-up `horizon: additive blend for world quads` is needed for the exact look.
5. The creative path's loaded-chunk check: not checked in the original; the port skips unloaded cells.
6. The world power read for `active`: which host call (`level_direct_signal_to`, `level_has_neighbor_signal`, or the strongest signal) the original's world check maps to; not checked, the redstone ticket picks one and tests it.
7. The colour pick when a stack gives several colours is random in the original; the port uses the game's random source at the same place.
8. Creative placement replacing existing blocks inside the shape: kept as the original. Confirm: a player could clear a built area by accident.
9. The highlight of a clicked button uses the block's selection (`onSelected`, client); the add-only form of `block_highlight` is not checked.
10. Textures and sounds of `ItemGuide` (its icon): not checked.
11. The block model turns with the orientation (`RotatedBlockRenderer`, 12 orientations): whether the port uses 12 model variants or one rotated model: the block ticket decides; not checked.
