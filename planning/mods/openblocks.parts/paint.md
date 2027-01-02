# OpenBlocks: group `paint` (part paint)

Paint can, paint mixer, paint brush, squeegee, canvas, canvas glass, stencil and drawing table, with their block entities, screens and models. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. The colour table is OpenModsLib's `openmods.utils.ColorUtils` (`assets/decompiled/OpenModsLib-1.7.10-0.10.1`). Vanilla field names are looked up in `planning/mods/openblocks.names.md`.

Registry (`OpenBlocks.java`, annotations, not calls): `paintmixer` 515, `canvas` 517, `paintcan` 519 (itemBlock `ItemPaintCan`, texture `paintcan_side`), `canvasglass` 521, `drawingtable` 525 (blocks); `paintBrush` 580 (texture `paintbrush`), `stencil` 582 (texture `stencilcover_full`), `squeegee` 584 (items). Client renderers are in `ClientProxy` 143 and 186-187.

No entities, no multiblocks in this group. Kinds of thing: 5 blocks, 3 items and 1 item-block (the paint can's item), 2 block entities that hold a canvas or a mixer (`TileEntityCanvas` for both canvases, `TileEntityPaintCan`, `TileEntityPaintMixer`, `TileEntityDrawingTable`: 4 block entities), 2 containers and 1 GUI each for the mixer and the table, and the `Stencil` enum with 15 patterns.

## Overview of what each part does

- **Paint can** holds up to 30 units of one colour. A paint brush dipped in it takes its colour; empty, it turns into a bucket.
- **Paint mixer** takes a paint can (or a milk bucket) and four dyes (cyan, magenta, yellow, black), and after 300 ticks makes a full can of the chosen colour.
- **Paint brush** paints the side of a block it is used on (all six sides when sneaking); a canvas takes the paint on its sides.
- **Squeegee** removes the paint from one side of a canvas (all sides when sneaking).
- **Canvas** is a block that imitates the block it was made from (`paintedBlock`) and stores paint and stencils per side. **Canvas glass** is the same over glass and is hidden from creative and NEI.
- **Stencil** is an item, one of 15 patterns, laid on a canvas side as a cover; a stencil on a side is removed with sneak-use, its rotation cycled with use.
- **Drawing table** turns an unprepared stencil (base's material, `openblocks:unprepared_stencil`) into a stencil of the pattern the player picks.

### paintcan

- Block `BlockPaintCan` (`OpenBlock`): material rock (`field_151576_e`), hardness 0.0 (`func_149711_c(0.0F)`), rotation FOUR_DIRECTIONS, placement ENTITY_ANGLE, bounds 0.25, 0.0, 0.25 to 0.7, 0.6875, 0.75. Not opaque (`func_149662_c` false), pick-block suppressed. Two render passes: pass 0 is the can body (white), pass 1 is the lid colour on the UP side only (`renderPass`, `func_149720_d`).
- Faces for a player looking north: east right, west left, north back, south front, up top, down bottom; they turn with the facing, the box does not (textures `paintcan_right/left/side/front/top/bottom`).
- Block entity `TileEntityPaintCan` (`DroppableTileEntity`): `color` and `amount` are `@StoreOnDrop` (names `color`, `amount`), so the item keeps them; `canUpdate` false.
- Right-click with a paint brush in the hand (server side, amount > 0): the brush takes the colour (`ItemPaintBrush.setColor`), its damage resets to 0, amount -1, sound `game.neutral.swim.splash` (0.1, 1.2). When amount reaches 0 the block drops a bucket (`field_151133_ar`, `bucket`) and is removed; the check runs on every right-click, so an empty can goes at the next click. Returns false (no GUI).
- Item `ItemPaintCan(Block)`: max stack 1, durability 30; damage shown = 30 - amount; tooltip `#RRGGBB`. Creative lists one stack per colour (16), each with amount 30. Its NBT: `color` (int), `amount` (int); `getColorFromStack` and `getAmountFromStack` read 0 if there is no tag.
- No crafting recipe in the Java (`Config.java`): made only by the mixer.

### paintmixer

- Block `BlockPaintMixer` (`OpenBlock`): material rock, FOUR_DIRECTIONS, bounds 0.125, 0.0, 0.125 to 0.875, 1.0, 0.875, not opaque, render mode `TESR_ONLY` (the block itself is drawn by the TE renderer).
- Block entity `TileEntityPaintMixer` (`DroppableTileEntity`, implements `IInventoryProvider`, `IHasGui`, `IInventoryCallback`, `IColorChanger`). Inventory of 6 slots (`TileEntityInventory`, name `paintmixer`, 6):
  - 0 `paint`: accepts any paint can, also a used one (`PAINT_CAN.func_77969_a` compares the raw damage, which is always 0: `ItemPaintCan` only overrides `getDamage`), or a milk bucket (`MILK_BUCKET` = `field_151117_aB`, `milk_bucket`).
  - 1 `reserved`: accepts nothing (no entry in `ALLOWED_COLORS`).
  - 2 `dyeCyan`, 3 `dyeMagenta`, 4 `dyeYellow`, 5 `dyeBlack`: accept an item in the ore dictionary `dyeCyan` / `dyeMagenta` / `dyeYellow` / `dyeBlack` (`c:dyes/cyan` and so on, see Colours).
- Sync fields: `color` (default 0xFF0000, `SyncableInt`), `canColor` (default 0xFFFFFF), `progress` (0 to 300), `flags` (`hasPaint`), `lvlCyan`, `lvlMagenta`, `lvlYellow`, `lvlBlack` (`SyncableFloat`, `@StoreOnDrop` on the four levels and on `color`).
- Ink levels: each dye is 1.0 of its level. `checkAutoConsumption` (every tick, server): a level <= 1.0 takes one dye from its slot and adds 1.0, one dye per tick per colour.
- Mixing (`updateEntity`, server): when `logic` (`WorkerLogic`, progress 300) is working: if the paint slot is not a can or milk bucket, or `hasSufficientInk()` is false, the logic resets (progress lost; `hasSufficientInk` has by then turned the dyes before the missing one into ink, which stays in the levels). Else `logic.update()` returns true at 300 ticks: `consumeInk()` takes the CYMK of `color` from the four levels, and the paint slot is overwritten with `ItemPaintCan.createStack(color, 30)`; `canColor` = `color`. The overwrite does not check the slot: see Hazards.
- `hasSufficientInk()`: for each of the four CYMK parts greater than its level, takes one dye (`tryUseInk`) and adds 1.0; false if any dye is missing (the dyes already taken stay in the levels).
- `changeColor(int)` (RPC `IColorChanger`, from the GUI's Mix button): if working and the colour is the same, nothing; if working and different, reset; set `color`, start the logic. Start does not check the input: the next tick's check does.
- `onInventoryChanged`: the colour picker follows the paint slot's can colour when the logic is idle (`getColor(can, false)`), `canColor` is the can's colour or white for milk, `hasPaint` flag set when a can or milk is present.
- Item of the mixer's inventory is saved with `writeToNBT` / `readFromNBT`.
- Pick block = its raw drop (`getRawDrop`).
- No crafting recipe besides the shaped one below.
- GUI `GuiPaintMixer` (176 x 200, title `openblocks.gui.paintmixer`), container `ContainerPaintMixer`:
  - Slots: paint (133, 22), cyan (123, 76), magenta (143, 76), yellow (123, 96), black (143, 96); player inventory at y offset 120 (the helper's argument; its meaning is not checked).
  - Four colour swatches (rects 20 x 20): (121, 74) cyan `-11821119`, (141, 74) magenta `-2393387`, (121, 94) yellow `-1579222`, (141, 94) black `-16777216`.
  - Four level gauges (`GuiComponentLevel`, 2 x 14, range 0.0 to 2.0, empty colour grey `-7829368`): cyan (118, 80), magenta (162, 80), yellow (118, 100), black (162, 100). Each shows its ink level (`getDyeSlot`); fill direction: not checked (OpenModsLib component).
  - Progress gauge `GuiComponentProgress` (125, 43), max 300, shows `progress`; direction: not checked (OpenModsLib component).
  - Mix button (`GuiComponentTextButton`, 125, 57, 30 x 13, text "Mix") calls `changeColor(selectedColor)`.
  - Hex text box (65, 90, 44 x 10), colour picker (10, 20), slider 0 to 255 (10, 75, 100 wide, the picker's tone), colour preview (10, 90, 45 x 10), palette picker (112, 25, 5-pixel cells, tooltips) with the 16 colours. Every control keeps the others in step. In the original the slider changes the shown colour but not the one Mix sends; the port mixes the shown colour (decided by the user, 2026-12-30).
  - The background texture is drawn by the base GUI class (`SyncedGuiContainer`): not checked.
- Model `ModelPaintMixer` (texture `textures/models/paintmixer.png`, 64 x 64): seven boxes (controls 10 x 4 x 1 tilted, right and left 1 x 16 x 12, back 10 x 16 x 1, top 10 x 1 x 10 tilted, bottom 10 x 1 x 12, bottom2 10 x 4 x 1).
- Renderer `TileEntityPaintMixerRenderer`: draws the model, then, when `hasPaint`, a paint can (sides in white, top in the colour): while mixing (`isEnabled`), the can jitters (`Math.random() * 0.2`) and its top colour fades from `canColor` to `color` by progress / 300 (`RGB.interpolate`).
- Crafting (`Config.java` 571-573, `ShapedOreRecipe`): `ooo` / `i i` / `iii`, `o` obsidian (`field_150343_Z`), `i` `c:ingots/iron` (`ingotIron`).

### paintbrush

- Item `ItemPaintBrush`: max stack 1, max damage 24 (`MAX_USES`), `setNoRepair`, creative tab `tabOpenBlocks`; has a second render pass: the item is drawn with its colour in pass 1 (`paintbrush_paint`).
- NBT: `color` (int). No tag = no colour (plain brush, uses do nothing but consume the click).
- Use on a block (server and client, stack damage <= 24, colour set):
  - If `PaintUtils.instance.isAllowedToReplace` (not checked: class outside this part), `BlockCanvas.replaceBlock` first (the block becomes a canvas over itself; glass becomes canvas glass).
  - Sneak: all six sides (`ForgeDirection.VALID_DIRECTIONS`), else the clicked side.
  - `tryRecolorBlock`: a block implementing `IPaintableBlock` (a canvas) is recoloured through `recolourBlockRGB` on each side; any other block gets the nearest of the 16 colours (`findNearestColor` with tolerance 16: squared distance under 3 * 16 * 16 = 768; none, nothing) and its vanilla colour id, through `Block.recolourBlock` (the vanilla colour id: `vanillaBlockId`).
  - On change: sound `mob.slime.small` (0.1, 0.8); damage +1 (Unbreaking respected, `func_96631_a`); when the stack breaks (returns true), the colour tag is removed and damage set to 0: the brush goes back to plain, it never disappears. Creative players are not charged.
  - Returns true in every case (the click is taken).
- Breaking a block with it is as bare-handed (`onBlockStartBreak` false lets the break go on).
- Creative: 1 plain brush plus one per colour (`createStackWithColor(rgb)`).
- Tooltip `#RRGGBB` when coloured.
- Crafting (`Config.java` 725-732): shaped `w  ` / ` s ` / `  s`, `w` wool (`field_150325_L`, any colour) and `s` `c:rods/wooden`; then 16 shapeless recipes: a brush of any damage (`template`, meta 32767) plus one dye (`dyeX` oredict, `c:dyes/x`) gives a brush of that colour.
- Settings: `paintBrushLoot` (default false, `Config.java` 323-324, 734-742): adds brushes of colour `0xFF0000`, `0x00FF00`, `0x0000FF` (weight 2, one) to `dungeonChest`, `villageBlacksmith`, `bonusChest`, `mineshaftCorridor`.

### squeegee

- Item `ItemSqueegee`: stack size 1 (`func_77625_d(1)`), no kinds. `func_77648_a` on a block that is a `TileEntityCanvas`: sneak removes the paint from all six sides, else from the clicked side (`removePaint`), sound `openblocks:squeegee.use` (1.0, 1.0), returns true. Otherwise returns false (default behaviour).
- Crafting (`Config.java` 754-760): shaped `sss` / ` w ` / ` w `, `s` sponge (`field_150360_v`), `w` `c:rods/wooden`; when the sponge is not registered, `slimeball` (`c:slime_balls`) instead.

### canvas

- Block `BlockCanvas` (`IPaintableBlock`): material sponge (`field_151583_m`), block entity `TileEntityCanvas` (the same for `canvasglass`). Hardness: not set in the constructor, so `OpenBlock`'s default 1.0 (names file, Facts).
- Render: `BlockCanvasRenderer` draws the canvas as a cube with each side as its own face. Per side `i` (ForgeDirection ordinals: 0 down, 1 up, 2 north, 3 south, 4 west, 5 east): the base face in the side's `baseColors[i]` multiplier and the painted block's texture on that side (`getBaseTexture`: `paintedBlock.func_149691_a(side, meta)`, or `baseIcon` `openblocks:canvas` when there is no painted block); then each layer on that side is drawn as the face again with its colour (`getColorForRender`: white for a cover layer, else its colour), its stencil texture (`stencil_<name>` for colour-less cover, `stencilcover_<name>`) and its rotation (0..3, with 2 and 3 swapped in the renderer). `layerId` -1 is the base, -2 draws nothing extra. Faces are drawn one side at a time through `setSideForRender` (only the face of that side is shown).
- Block entity `TileEntityCanvas` (`SyncedTileEntity`, `IActivateAwareTile`, `ICustomBreakDrops`, `ICustomHarvestDrops`, `canUpdate` false):
  - `paintedBlock` (`SyncableBlock`, the block copied at placement: `setPaintedBlockBlock`), `paintedBlockMeta` (`SyncableInt`, 0), `baseColors` (`SyncableIntArray` of 6, each 0xFFFFFF), and six `SyncableBlockLayers` (`stencilsDown`, `stencilsUp`, `stencilsNorth`, `stencilsSouth`, `stencilsWest`, `stencilsEast`, in that order as `allSides`).
  - Per side: an ordered list of layers (see paint layers). `getLayersForSide(side)`, `getLayerForSide(renderSide, layerId)`, `getColorForRender`, `getTextureForRender`, `getBaseTexture` are the render queries.
  - `applyPaint(color, sides...)`: a side whose top layer carries a stencil: that layer takes the colour and a new layer on top takes the stencil (`moveStencilToNextLayer`); otherwise the side's layers are cleared and its base colour set to `color`. Sends a sync on the server; returns whether anything changed.
  - `removePaint(sides...)`: for each side: if the top layer has a stencil, drops that stencil (`stencil` item with the pattern's ordinal as damage) on the side; clears the layers; base colour back to 0xFFFFFF. When every side is clean and `paintedBlock` is valid, the block is set back to the painted block with its meta. Sends a sync.
  - `useStencil(side, stencil)`: if the top layer has a stencil: the same stencil returns false; else the old stencil drops and the top layer takes the new one (`setLastLayerStencil`). Otherwise a new cover layer is pushed (`pushNewStencil`). Sync on the server; returns true.
  - `onBlockActivated` (the canvas's own click, not a tool): if the held item is a squeegee, brush or stencil, returns false (the item handles it). Else, if the side's top layer is a cover: sneak drops the stencil and removes the cover (`removeCover`), a plain click rotates the cover (`rotateCover`, 0 to 3 in steps). Returns true for a cover, false otherwise.
  - `addDrops` (used when the block breaks with a non-painted state): for each side whose top is a cover, one stencil item with the pattern as damage.
  - `suppressNormalHarvestDrops` true when `paintedBlock` is valid; `addHarvestDrops` then drops the painted block's items (`quantityDropped` with fortune, `func_149650_a`, meta damage `func_149692_a`).
- Block `BlockCanvas.replaceBlock(world, x, y, z)` (used by the brush and the stencil): sets the canvas (glass if the block's material is glass, else canvas), then `setPaintedBlockBlock(block, meta)`.
- `recolourBlockRGB` (`IPaintableBlock`): if the block entity is a canvas, `applyPaint(color, side)`; `recolourBlock` (vanilla colour id) converts the id to the 16-colour table first.
- Canvas item: a block item. The breaking drop of an unpainted canvas: the default block drop (not checked).

### canvasglass

- Block `BlockCanvasGlass extends BlockCanvas`: material glass (`field_151592_s`), sound glass (`field_149778_k`), not opaque (`func_149662_c` and `func_149686_d` false), its sides are not drawn against the same block or against vanilla glass (`func_149646_a`).
- Hidden from creative (`func_149666_a` adds nothing) and from NEI (`NEIOpenBlocksConfig` 15-16). It is only made by `replaceBlock` over a glass block, by the stencil or the brush.
- Same block entity as the canvas (`TileEntityCanvas`) and same rules; no crafting recipe.

### stencil

- Item `ItemStencil`: `hasSubtypes` (`func_77627_a(true)`), creative tab `tabOpenBlocks`, one entry per pattern (15, damage = ordinal). Icon = the pattern's cover icon (`stencilcover_<name>`), falling back to the default icon when none (`firstNonNull`). Sub-type 0 is `creeperface` like any other; `stencilcover_full` (the registry texture name) is only the default for a damage outside the 15.
- Use on a block: if `isAllowedToReplace`, `BlockCanvas.replaceBlock`; then on a canvas: the pattern from damage (`Stencil.VALUES[damage]`, out of range returns false), `useStencil(side, stencil)`; if that returns true, the stack's count -1. Returns true when the block is a canvas (even when nothing changed), false otherwise.
- Crafting: none. The drawing table makes it, the canvas drops it, the loot below gives it.
- Settings: `stencilLoot` (default false, `Config.java` 320-321, 746-752): each of the 15 patterns, weight 2, one, into `dungeonChest` and `mineshaftCorridor`.

### drawingtable

- Block `BlockDrawingTable` (`OpenBlock`): material wood (`field_151575_d`), FOUR_DIRECTIONS. Faces: up `drawingtable_top`, south (the front) `drawingtable_front`, the others the block's default icon (`field_149761_L`, not checked which texture).
- Block entity `TileEntityDrawingTable` (`OpenTileEntity`, `IHasGui`, `IInventoryProvider`, `IStencilCrafter`), `canUpdate` false. One slot (`drawingtable`, 1) that accepts an empty slot or an unprepared stencil (`MetasGeneric.unpreparedStencil`, base's material).
- RPC `craft(Stencil)` (from the GUI's Draw button): if slot 0 holds an unprepared stencil, the slot becomes `ItemStack(stencil, count of the unprepared stencil, pattern ordinal)`: the same count, the chosen pattern.
- Container `ContainerDrawingTable`: slot 0 `RestrictedSlot` at (80, 34); player inventory at y offset 90.
- GUI `GuiDrawingTable` (176 x 172, title `openblocks.gui.drawingtable`):
  - Left button (`GuiComponentIconButton`, 47, 32, 20 x 20 around a 16 x 16 icon, sheet icon 0, 82) and right button (108, 32, sheet icon 16, 82, mirrored): step the pattern index through the 15 patterns, wrapping at both ends.
  - Pattern preview `GuiComponentSprite` (80, 34), shows the chosen pattern's block icon, black overlay (`setColor` 0, 0, 0, overlay mode); enabled only while slot 0 holds an item the slot accepts (checked each tick).
  - Draw button (`GuiComponentTextButton`, 68, 57, 40 x 13, text "Draw") calls `craft(Stencil.VALUES[index])`.
- Crafting (`Config.java` 613-630, `ShapedOreRecipe`): `sks` / `pcp` / `ppp`, `p` `minecraft:planks` (`plankWood`), `c` `craftingTableWood` (the crafting table, tag not checked), `s` unprepared stencil (base), `k` sketching pencil (base, `MetasGeneric.sketchingPencil`).

## Colours (OpenModsLib `ColorUtils.ColorMeta`)

Sixteen colours in ordinal order, each with its `rgb`, `vanillaDyeId` (= ordinal), `vanillaBlockId` (= ~ordinal & 15), ore name `dye<Name>` (`dyeBlack` ... `dyeWhite`, `c:dyes/<name>`):

| ordinal | colour | rgb | vanilla block id |
|---|---|---|---|
| 0 | black | 1973019 | 15 |
| 1 | red | 11743532 | 14 |
| 2 | green | 3887386 | 13 |
| 3 | brown | 5320730 | 12 |
| 4 | blue | 2437522 | 11 |
| 5 | purple | 8073150 | 10 |
| 6 | cyan | 2651799 | 9 |
| 7 | light gray | 11250603 | 8 |
| 8 | gray | 4408131 | 7 |
| 9 | pink | 14188952 | 6 |
| 10 | lime | 4312372 | 5 |
| 11 | yellow | 14602026 | 4 |
| 12 | light blue | 6719955 | 3 |
| 13 | magenta | 12801229 | 2 |
| 14 | orange | 15435844 | 1 |
| 15 | white | 15790320 | 0 |

`findNearestColor` (tolerance 16) and `vanillaBlockToColor` use this table. The `rgb` column is the decimal `rgb` of each `ColorMeta` in OpenModsLib's `ColorUtils.java` (checked against the Java: all 16 match).

## Stencil patterns (`Stencil`, 15, ordinal = item damage)

creeperface, border, stripes, corner, corner2, corner3, hole, spiral, thickstripes, splat, storage, heart, heart2, music, balloon. Each has a block icon `openblocks:stencil_<name>` and a cover icon `openblocks:stencilcover_<name>` (the cover is what the player sees on the canvas; the block icon is the pattern itself, shown in the drawing table). `Stencil.VALUES` is `values()`.

## Paint layers (`SyncableBlockLayers`)

What one side of a canvas stores: an ordered list (bottom first) of `Layer`s, each with `color` (int), `rotation` (byte, 0 to 3, `rotate()` wraps at 4), `stencil` (`Stencil` or null) and `hasStencilCover` (bool). Only the top layer can carry a cover in normal play: a cover is a stencil on top of the colour below it.

- Writes: `writeToStream` (count byte, then per layer: colour int, rotation byte, stencil ordinal byte or -1, cover bool); `writeToNBT` (`size` and `layer_<i>` compounds with `rotation`, `stencil` name, `hasStencilCover`, `color`); reads: `readFromStream` (`Layer.createFromStream`, a bad stencil byte is caught and the layer kept without it), `readFromNBT` (`Layer.createFromNBT`, `Stencil.valueOf(name)`).
- Operations: `setLastLayerColor`, `setLastLayerStencil`, `moveStencilToNextLayer` (the cover moves to a new top layer, the old top keeps the colour, the new top keeps the rotation), `pushNewStencil`, `removeCover` (removes the top layer if it is a cover), `rotateCover`, `getTopStencil`, `clear`, `isEmpty`, `isLastLayerStencil`.
- Layer count: uncapped in the Java. Every paint onto a side that has a cover adds a layer (`moveStencilToNextLayer`), and the renderer loops over every layer of every side on each redraw. Decided: a side holds at most 127 layers (the original writes the count as a signed byte). A paint, stencil or brush use that would add a 128th layer changes nothing: the use returns false, takes no stencil and costs no brush damage.

## Settings (`Config.java`)

- `stencilLoot` (category `loot`, name `stencil`, default false): stencil loot, see stencil.
- `paintBrushLoot` (category `loot`, name `paintBrush`, default false): coloured brush loot, see paintbrush.
- No other setting for this group in `Config.java` (the recipes are not switched off per block, only by `!= null` registration guards).

## Recipes (all from `Config.java`, unless noted)

| Output | Shape | Ingredients |
|---|---|---|
| paintmixer | `ooo` / `i i` / `iii` | obsidian (`field_150343_Z`), `c:ingots/iron` |
| canvas (x9) | `ppp` / `pfp` / `ppp` | paper (`field_151121_aF`), oak fence (`field_150422_aJ`) |
| drawingtable | `sks` / `pcp` / `ppp` | `minecraft:planks`, crafting table (wood tag not checked), unprepared stencil (base), sketching pencil (base) |
| paintbrush | `w  ` / ` s ` / `  s` | wool (any colour, `minecraft:wool`), `c:rods/wooden` |
| paintbrush (16) | shapeless | any paintbrush (damage 32767), one `c:dyes/<colour>` |
| squeegee | `sss` / ` w ` / ` w ` | `openblocks:sponge` (the mod's own, Config.java 755), `c:rods/wooden`; `c:slime_balls` only when there is no sponge |
| paintcan | none | the mixer makes it |
| stencil | none | the drawing table makes it |
| canvasglass | none | made by replacing a glass block |

## Hazards (what the port must not keep, or must cap)

- **Layers uncapped (anti-freeze):** each paint on a covered side adds a layer and the renderer loops over them all. Cap: 127 layers per side (decided, see Paint layers).
- **Layer NBT load fails on a bad or missing name:** `Layer.createFromNBT` calls `Stencil.valueOf(name)`, which throws for an unknown or missing `stencil` tag, so a canvas with one bad layer does not load. Fix: on load, skip a layer whose stencil name is unknown or missing and keep the rest of the canvas (a crash fix; decided).
- **Layer NBT save fails on a null stencil:** `Layer.getNBT` calls `stencil.name()`; a layer read from a stream with stencil byte -1 has no stencil and would throw on the next save. Fix: write an empty name or skip the stencil.
- **Mixer overwrites its paint slot:** on finish, the output replaces the slot with a fresh can (`inventory.func_70299_a`) without looking at what is there. A partly used can (it matches `PAINT_CAN` by item and damage) is overwritten and its paint lost. Not a dupe, but an item wipe. Decided: the port keeps the original overwrite; the mixer refilling a used can in its slot is the original's behaviour and stays.
- **Stencil item icon out of range:** `ItemStencil.func_77617_a(damage)` indexes `Stencil.values()[dmg]` with no check; a bad damage value throws in the renderer. Fix: bounds check.
- **Stencil use index:** `ItemStencil.func_77648_a` already catches the out-of-range index (returns false). Keep that behaviour.
- **Layers lost silently:** `removePaint` and `addDrops` keep only the top stencil of a side; lower stencils and colour-only layers vanish. Not a dupe, but the stencils under the top one are lost on squeegee use. Spec decision.
- **Mixer slot check off by one:** `slotId <= values.length` (`TileEntityPaintMixer` inventory) should be `<`; unreachable with 6 slots but wrong.
- **Static item stack at class load:** `PAINT_CAN = new ItemStack(OpenBlocks.Blocks.paintCan)` and `MILK_BUCKET` are built when the class loads; a null block gives a null-item crash if the class loads before registration. Port: build them lazily.
- **Brush never breaks:** the 25th change resets a brush to plain (vanilla's damage must exceed the maximum of 24) (colour removed, damage 0). Classic behaviour; keep (no crash, no dupe).
- **Mixer progress resets on a missing input:** progress is lost (not an item loss); keep.
- **Random jitter in the mixer render:** `Math.random()` each frame; visual, keep.
- **Shared block state:** `BlockCanvas.layer` and `renderSide` are set on the shared block object while rendering (client). Port per call, not on the block.
- **Dupe check:** `useStencil` drops the old stencil and replaces it in the same tick (no dupe); the brush takes one dye per dip (no dupe); the mixer takes dyes from the slot before it adds the level (no dupe). No dupe found.

## Hooks

- Canvas: a block's face takes the painted block's texture, per side. The engine's `register_face_sprite_pickers` (hook, client, listen: a mod picks a sprite per position) gives the base texture per face; the layer overlays are drawn with `BlockEntityDrawContext::quad` (host: draws a quad textured with a sprite in a model face's order), one quad per layer per side with the layer's rotation. Found by `make hook-find` ("block face texture").
- Mixer and table screens: a TE with an inventory and a GUI (`IHasGui`, `OpenMods`-style containers) are the base's screen pattern; each GUI is the group's own (decision 2).
- Mixer render: `BlockEntityDrawContext::model_part` (host) draws the mixer's seven boxes and the can. Found by `make hook-find` ("model part").
- Mixer tick: a block entity that ticks on the server (`updateEntity`); the `WorkerLogic` progress counter is a plain counter in the port.
- Brush and squeegee: right-click handlers on the item (`func_77648_a`), item damage with Unbreaking (`func_96631_a`), `recolourBlock` on other blocks (vanilla colour id).
- Canvas glass: not opaque, side culling against same block and glass (`func_149646_a`).
- No API level beyond the block entity, item use, GUI container and sync that base and the other groups use. No engine feature missing for this group: none filed.

## For base

- **Crafting materials used:** `openblocks:unprepared_stencil` (drawing table, decision 1), `openblocks:sketching_pencil` (drawing table). Vanilla: wool (`field_150325_L`), sponge (`field_150360_v`), paper (`field_151121_aF`), oak fence (`field_150422_aJ`), obsidian (`field_150343_Z`), iron ingot (`c:ingots/iron`), planks (`minecraft:planks`), milk bucket (`field_151117_aB`), bucket (`field_151133_ar`), slimeball (`c:slime_balls`), wood rods (`c:rods/wooden`), dyes (`c:dyes/<colour>`).
- **Creative tab `tabOpenBlocks`:** paintcan (16 colour stacks, amount 30), paintmixer, paintbrush (plain + 16 colours), squeegee, canvas, stencil (15 stacks). Not canvasglass (hidden).
- **Textures (jar paths `assets/openblocks/textures/...`):** `blocks/canvas`, `blocks/wallpaper` (registered, no paint code draws it), `blocks/stencil_<name>` and `blocks/stencilcover_<name>` for the 15 names above, `blocks/paintcan_side`, `paintcan_front`, `paintcan_left`, `paintcan_right`, `paintcan_top`, `paintcan_bottom`, `blocks/drawingtable_top`, `drawingtable_front`, `items/paintbrush`, `items/paintbrush_paint`, `items/stencilcover_full`, `models/paintmixer.png`. The squeegee's item texture: not checked (its class sets none).
- **Sounds (jar):** `openblocks:squeegee.use` (`sounds` entry, not checked whether the jar has the file). Vanilla: `mob.slime.small`, `game.neutral.swim.splash`.
- **Lang keys (`en_us.json`, base's file):** `openblocks.gui.paintmixer`, `openblocks.gui.drawingtable`, the 16 `openmodslib.color.<name>` names (`ColorMeta.unlocalizedName`), the item and block names (not checked: no lang file read in this part).
- **Tags:** `c:ingots/iron`, `c:rods/wooden`, `c:dyes/<colour>` (16), `c:slime_balls`, `minecraft:planks`, `minecraft:wool`. The crafting table's wood tag (`craftingTableWood`): not checked.
- **Settings:** `stencilLoot`, `paintBrushLoot` (both `loot`, default false) belong to the loot table of base's `Config` table: base owns the keys, this group reads them.

## Open questions

1. Decided: 127 layers per side (see Paint layers).
2. Decided: keep the original overwrite of a used can in the mixer's slot (see Hazards).
3. Settled: as in the original, only the top stencil drops.
4. Settled: `openmods.utils.render.PaintUtils` lists the 16 blocks (stone, cobblestones, sandstone, iron, gold, emerald, lapis and quartz blocks, stone bricks, glass, planks, dirt, logs, end stone); the lists for other mods are left out.
5. Settled: the recipe takes the crafting table; the faces were looked at in the game.
6. Settled: levels fill upward, progress to the right.

## Conductor's answers

- Hoppers and pipes: `TileEntityPaintMixer` and `TileEntityDrawingTable` show their inventory to other blocks (`@IncludeInterface` on the inventory field): the paint mixer's six slots and the drawing table's one can be filled and emptied from every side, each slot by its own rule of what it takes.
